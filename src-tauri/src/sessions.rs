//! Reads the live Claude Code sessions of every instance.
//!
//! Claude Code writes one `sessions/<pid>.json` file per session, with its
//! status (`busy`, `idle`, `waiting`, `blocked`...). Files of exited processes
//! are left behind, so each entry is checked against the running processes.
//! The transcript (`projects/<cwd-slug>/<session>.jsonl`) gives the session
//! title and the last assistant message.

use crate::discovery::{linux_to_windows, Instance};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

/// Bytes read from the end of a transcript to find the last message.
const TAIL_BYTES: u64 = 256 * 1024;
const MESSAGE_CHARS: usize = 220;

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
struct RawSession {
    pid: u32,
    session_id: String,
    cwd: String,
    name: Option<String>,
    kind: Option<String>,
    status: Option<String>,
    waiting_for: Option<String>,
    pid_domain: Option<String>,
    proc_start: Option<String>,
    updated_at: Option<u64>,
    status_updated_at: Option<u64>,
}

#[derive(Serialize, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct Session {
    pub key: String,
    pub instance: String,
    pub pid: u32,
    pub session_id: String,
    pub cwd: String,
    pub name: String,
    pub kind: String,
    pub status: String,
    pub waiting_for: Option<String>,
    pub status_updated_at: u64,
    pub last_message: Option<String>,
    pub ai_title: Option<String>,
    /// `cwd` as a path Windows can open.
    pub win_cwd: String,
    pub distro: Option<String>,
    /// Shell command that resumes the session in its own instance.
    pub resume_command: String,
}

impl Session {
    pub fn is_busy(&self) -> bool {
        self.status == "busy"
    }

    /// Claude stopped to ask something: a question, a permission or a plan approval.
    pub fn is_waiting(&self) -> bool {
        self.status == "waiting" || self.status == "blocked"
    }

    pub fn folder(&self) -> &str {
        self.cwd
            .trim_end_matches(['/', '\\'])
            .rsplit(['/', '\\'])
            .next()
            .unwrap_or(&self.cwd)
    }
}

pub struct Scanner {
    sys: sysinfo::System,
    titles: HashMap<String, Option<String>>,
}

impl Scanner {
    pub fn new() -> Self {
        Self {
            sys: sysinfo::System::new(),
            titles: HashMap::new(),
        }
    }

    /// Live sessions of all instances: questions first, then running, then idle.
    pub fn scan(&mut self, instances: &[Instance]) -> Vec<Session> {
        self.sys
            .refresh_processes(sysinfo::ProcessesToUpdate::All, true);
        let mut wsl_roots: Vec<PathBuf> = instances
            .iter()
            .filter_map(|i| i.wsl_root.clone())
            .collect();
        wsl_roots.dedup();

        // Several instances can share one sessions dir (symlinks between WSL and Windows).
        // Keep one entry per session, preferring the instance on the same side as the process.
        let mut best: HashMap<(String, u32), (bool, Session)> = HashMap::new();
        for inst in instances {
            let Ok(entries) = fs::read_dir(&inst.sessions) else {
                continue;
            };
            for e in entries.flatten() {
                let path = e.path();
                if path.extension().and_then(|x| x.to_str()) != Some("json") {
                    continue;
                }
                let Some(raw) = fs::read_to_string(&path)
                    .ok()
                    .and_then(|t| serde_json::from_str::<RawSession>(&t).ok())
                else {
                    continue;
                };
                if raw.pid == 0 || !self.is_alive(inst, &raw, &wsl_roots) {
                    continue;
                }
                let linux = raw.pid_domain.as_deref().unwrap_or("").starts_with("linux");
                let same_side = linux == (inst.wsl_root.is_some() || cfg!(not(windows)));
                let key = (raw.session_id.clone(), raw.pid);
                if best.get(&key).is_some_and(|(m, _)| *m || !same_side) {
                    continue;
                }
                let session = self.build(inst, raw, linux);
                best.insert(key, (same_side, session));
            }
        }

        let mut out: Vec<Session> = best.into_values().map(|(_, s)| s).collect();
        let rank = |s: &Session| {
            if s.is_waiting() {
                0
            } else if s.is_busy() {
                1
            } else {
                2
            }
        };
        out.sort_by_key(|s| (rank(s), std::cmp::Reverse(s.status_updated_at)));
        out
    }

    fn build(&mut self, inst: &Instance, raw: RawSession, linux: bool) -> Session {
        let transcript = inst
            .projects
            .join(project_slug(&raw.cwd))
            .join(format!("{}.jsonl", raw.session_id));
        let tail = read_tail(&transcript);
        let ai_title = self.title(&raw.session_id, &transcript, &tail);
        let win_cwd = match &inst.wsl_root {
            Some(root) if raw.cwd.starts_with('/') => linux_to_windows(root, &raw.cwd)
                .to_string_lossy()
                .into_owned(),
            _ => raw.cwd.clone(),
        };
        let short_id: String = raw.session_id.chars().take(8).collect();
        Session {
            key: format!("{}:{}", inst.label, raw.session_id),
            instance: inst.label.clone(),
            pid: raw.pid,
            name: raw.name.unwrap_or(short_id),
            kind: raw.kind.unwrap_or_default(),
            status: raw.status.unwrap_or_else(|| "unknown".into()),
            waiting_for: raw.waiting_for.filter(|w| !w.trim().is_empty()),
            status_updated_at: raw.status_updated_at.or(raw.updated_at).unwrap_or(0),
            last_message: last_assistant_text(&tail),
            ai_title,
            win_cwd,
            distro: inst.distro(),
            resume_command: resume_command(
                &raw.cwd,
                inst.config_dir.as_deref(),
                &raw.session_id,
                linux,
            ),
            session_id: raw.session_id,
            cwd: raw.cwd,
        }
    }

    fn is_alive(&self, inst: &Instance, raw: &RawSession, wsl_roots: &[PathBuf]) -> bool {
        let domain = raw.pid_domain.as_deref().unwrap_or("");
        let start = raw.proc_start.as_deref();
        if domain.starts_with("win32") {
            return self.sys.process(sysinfo::Pid::from_u32(raw.pid)).is_some();
        }
        if !domain.starts_with("linux") {
            return false;
        }
        if cfg!(not(windows)) {
            return linux_alive(Path::new("/"), raw.pid, start);
        }
        match &inst.wsl_root {
            Some(root) => linux_alive(root, raw.pid, start),
            None => wsl_roots.iter().any(|r| linux_alive(r, raw.pid, start)),
        }
    }

    /// The session title (also the terminal tab title). Read from the tail when
    /// present, otherwise from the whole transcript once, then cached.
    fn title(&mut self, id: &str, transcript: &Path, tail: &str) -> Option<String> {
        if let Some(t) = tail.lines().rev().find_map(extract_title) {
            self.titles.insert(id.to_string(), Some(t.clone()));
            return Some(t);
        }
        self.titles
            .entry(id.to_string())
            .or_insert_with(|| {
                fs::read_to_string(transcript)
                    .ok()
                    .and_then(|all| all.lines().rev().find_map(extract_title))
            })
            .clone()
    }
}

/// A pid is alive if `/proc/<pid>/stat` exists and its start time matches the
/// one Claude recorded, which rules out a recycled pid.
fn linux_alive(root: &Path, pid: u32, proc_start: Option<&str>) -> bool {
    let Ok(stat) = fs::read_to_string(root.join("proc").join(pid.to_string()).join("stat")) else {
        return false;
    };
    let Some(start) = proc_start else { return true };
    // Fields after "(comm)": state is field 3, starttime is field 22.
    stat.rsplit_once(')')
        .and_then(|(_, rest)| rest.split_whitespace().nth(19))
        == Some(start)
}

fn resume_command(cwd: &str, config_dir: Option<&str>, id: &str, linux: bool) -> String {
    let q = |s: &str| format!("'{}'", s.replace('\'', if linux { r"'\''" } else { "''" }));
    if linux {
        let env = config_dir
            .map(|d| format!("CLAUDE_CONFIG_DIR={} ", q(d)))
            .unwrap_or_default();
        format!("cd {} && {env}claude --resume {id}", q(cwd))
    } else {
        let env = config_dir
            .map(|d| format!("$env:CLAUDE_CONFIG_DIR={}; ", q(d)))
            .unwrap_or_default();
        format!("Set-Location {}; {env}claude --resume {id}", q(cwd))
    }
}

fn project_slug(cwd: &str) -> String {
    cwd.chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect()
}

fn read_tail(path: &Path) -> String {
    let Ok(mut f) = fs::File::open(path) else {
        return String::new();
    };
    let len = f.metadata().map(|m| m.len()).unwrap_or(0);
    let _ = f.seek(SeekFrom::Start(len.saturating_sub(TAIL_BYTES)));
    let mut buf = Vec::new();
    let _ = f.read_to_end(&mut buf);
    String::from_utf8_lossy(&buf).into_owned()
}

fn extract_title(line: &str) -> Option<String> {
    if !line.contains("\"ai-title\"") && !line.contains("\"custom-title\"") {
        return None;
    }
    let v: serde_json::Value = serde_json::from_str(line).ok()?;
    v.get("customTitle")
        .or_else(|| v.get("aiTitle"))?
        .as_str()
        .map(str::to_string)
}

fn last_assistant_text(tail: &str) -> Option<String> {
    tail.lines()
        .rev()
        .filter(|l| l.contains("\"type\":\"assistant\""))
        .find_map(|line| {
            let v: serde_json::Value = serde_json::from_str(line).ok()?;
            if v.get("type")?.as_str()? != "assistant" {
                return None;
            }
            let text = v
                .pointer("/message/content")?
                .as_array()?
                .iter()
                .filter(|i| i.get("type").and_then(|t| t.as_str()) == Some("text"))
                .filter_map(|i| i.get("text")?.as_str())
                .flat_map(str::split_whitespace)
                .collect::<Vec<_>>()
                .join(" ");
            (!text.is_empty()).then(|| text.chars().take(MESSAGE_CHARS).collect())
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slug_matches_claude_projects_dir() {
        assert_eq!(
            project_slug("/mnt/c/Users/me/my_app"),
            "-mnt-c-Users-me-my-app"
        );
    }

    #[test]
    fn resume_commands_per_shell() {
        assert_eq!(
            resume_command("/home/me/app", None, "abc", true),
            "cd '/home/me/app' && claude --resume abc"
        );
        assert_eq!(
            resume_command("/home/me/app", Some("/home/me/.claude-pro"), "abc", true),
            "cd '/home/me/app' && CLAUDE_CONFIG_DIR='/home/me/.claude-pro' claude --resume abc"
        );
        assert_eq!(
            resume_command(r"C:\app", None, "abc", false),
            r"Set-Location 'C:\app'; claude --resume abc"
        );
    }

    #[test]
    fn reads_title_and_last_message() {
        let tail = concat!(
            r#"{"type":"ai-title","aiTitle":"Refactor the parser"}"#,
            "\n",
            r#"{"type":"assistant","message":{"content":[{"type":"text","text":"Done,  tests   pass."}]}}"#,
            "\n",
            r#"{"type":"user","message":{"content":"ok"}}"#
        );
        assert_eq!(
            tail.lines().rev().find_map(extract_title).as_deref(),
            Some("Refactor the parser")
        );
        assert_eq!(
            last_assistant_text(tail).as_deref(),
            Some("Done, tests pass.")
        );
    }
}
