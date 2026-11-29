//! Finds every Claude Code config directory ("instance") on the machine.
//!
//! An instance is any `~/.claude` or `~/.claude-<name>` directory that has a
//! `sessions/` folder, on the native system and, on Windows, inside every WSL
//! distro. WSL directories are listed by the distro itself so that symlinks
//! (for example `~/.claude/sessions -> /mnt/c/...`) are resolved correctly.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub struct Instance {
    /// Short name shown in the UI: `pro` for `.claude-pro`, `wsl`/`windows`/`default` for `.claude`.
    pub label: String,
    /// The directory as its own OS sees it, for `CLAUDE_CONFIG_DIR`. `None` for the default `~/.claude`.
    pub config_dir: Option<String>,
    /// Resolved `sessions/` and `projects/` directories, readable from this process.
    pub sessions: PathBuf,
    pub projects: PathBuf,
    /// UNC root of the WSL distro (`\\wsl.localhost\Ubuntu`) when the instance lives in WSL.
    pub wsl_root: Option<PathBuf>,
}

#[derive(serde::Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct InstanceInfo {
    pub label: String,
    pub path: String,
    pub wsl: bool,
}

impl Instance {
    pub fn info(&self) -> InstanceInfo {
        InstanceInfo {
            label: self.label.clone(),
            path: self
                .sessions
                .parent()
                .unwrap_or(&self.sessions)
                .to_string_lossy()
                .into_owned(),
            wsl: self.wsl_root.is_some(),
        }
    }

    pub fn distro(&self) -> Option<String> {
        self.wsl_root
            .as_ref()
            .and_then(|r| r.file_name())
            .map(|d| d.to_string_lossy().into_owned())
    }
}

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[cfg(windows)]
fn hidden(cmd: &str) -> std::process::Command {
    use std::os::windows::process::CommandExt;
    let mut c = std::process::Command::new(cmd);
    c.creation_flags(CREATE_NO_WINDOW);
    c
}

fn wsl_distros() -> Vec<String> {
    #[cfg(windows)]
    if let Ok(out) = hidden("wsl.exe").args(["-l", "-q"]).output() {
        // wsl.exe prints UTF-16LE
        let wide: Vec<u16> = out
            .stdout
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        return String::from_utf16_lossy(&wide)
            .lines()
            .map(|l| l.trim().trim_matches('\0').to_string())
            .filter(|l| !l.is_empty() && !l.starts_with("docker-desktop"))
            .collect();
    }
    Vec::new()
}

/// `<dir>|<sessions realpath>|<projects realpath>` for every `~/.claude*` of every user of a distro.
fn wsl_list(distro: &str) -> Vec<String> {
    #[cfg(windows)]
    {
        let script = r#"for d in /home/*/.claude /home/*/.claude-* /root/.claude /root/.claude-*; do [ -d "$d/sessions" ] && echo "$d|$(readlink -f "$d/sessions")|$(readlink -f "$d/projects")"; done 2>/dev/null; true"#;
        if let Ok(out) = hidden("wsl.exe")
            .args(["-d", distro, "-e", "sh", "-c", script])
            .output()
        {
            return String::from_utf8_lossy(&out.stdout)
                .lines()
                .map(|l| l.trim().to_string())
                .collect();
        }
    }
    let _ = distro;
    Vec::new()
}

/// Maps a Linux path to one Windows can open: `/mnt/c/x` -> `C:\x`, `/home/x` -> `\\wsl.localhost\<distro>\home\x`.
pub fn linux_to_windows(root: &Path, p: &str) -> PathBuf {
    let parts: Vec<&str> = p.trim_start_matches('/').split('/').collect();
    if parts.len() >= 2 && parts[0] == "mnt" && parts[1].len() == 1 {
        let mut pb = PathBuf::from(format!("{}:\\", parts[1].to_uppercase()));
        pb.extend(&parts[2..]);
        return pb;
    }
    let mut pb = root.to_path_buf();
    pb.extend(parts);
    pb
}

fn label_for(dir_name: &str, default_label: &str) -> String {
    match dir_name.strip_prefix(".claude-") {
        Some(rest) if !rest.is_empty() => rest.to_string(),
        _ => default_label.to_string(),
    }
}

fn scan_native_home(home: &Path, default_label: &str, out: &mut Vec<Instance>) {
    let Ok(entries) = fs::read_dir(home) else {
        return;
    };
    for e in entries.flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        if (name == ".claude" || name.starts_with(".claude-")) && e.path().join("sessions").is_dir()
        {
            out.push(Instance {
                label: label_for(&name, default_label),
                config_dir: (name != ".claude").then(|| e.path().to_string_lossy().into_owned()),
                sessions: e.path().join("sessions"),
                projects: e.path().join("projects"),
                wsl_root: None,
            });
        }
    }
}

pub fn discover() -> Vec<Instance> {
    let mut out = Vec::new();
    if let Some(home) = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")) {
        scan_native_home(
            Path::new(&home),
            if cfg!(windows) { "windows" } else { "default" },
            &mut out,
        );
    }
    for distro in wsl_distros() {
        let root = PathBuf::from(format!(r"\\wsl.localhost\{distro}"));
        for line in wsl_list(&distro) {
            let [dir, sessions, projects] = line.split('|').collect::<Vec<_>>()[..] else {
                continue;
            };
            let sessions = linux_to_windows(&root, sessions);
            if !sessions.is_dir() {
                continue;
            }
            let name = dir.rsplit('/').next().unwrap_or("");
            out.push(Instance {
                label: label_for(name, "wsl"),
                config_dir: (name != ".claude").then(|| dir.to_string()),
                sessions,
                projects: linux_to_windows(&root, projects),
                wsl_root: Some(root.clone()),
            });
        }
    }
    // Two instances with the same label (several distros or users): suffix them.
    let mut seen: HashMap<String, usize> = HashMap::new();
    for i in out.iter_mut() {
        let n = seen.entry(i.label.clone()).or_insert(0);
        *n += 1;
        if *n > 1 {
            i.label = format!("{}-{}", i.label, n);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_mounted_drives_and_wsl_paths() {
        let root = PathBuf::from(r"\\wsl.localhost\Ubuntu");
        assert_eq!(
            linux_to_windows(&root, "/mnt/c/Users/me"),
            PathBuf::from(r"C:\Users\me")
        );
        assert_eq!(
            linux_to_windows(&root, "/home/me/.claude"),
            root.join("home").join("me").join(".claude")
        );
    }

    #[test]
    fn labels_from_dir_names() {
        assert_eq!(label_for(".claude-pro", "wsl"), "pro");
        assert_eq!(label_for(".claude", "wsl"), "wsl");
        assert_eq!(label_for(".claude-", "wsl"), "wsl");
    }
}
