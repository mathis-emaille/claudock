//! Lifetime usage statistics, read from the transcripts of every instance.
//!
//! Each `projects/**/*.jsonl` transcript is scanned once and summarised into a
//! small per-file record (API calls with their token usage, active time per
//! hour). Summaries are kept in `stats-cache.json` in the app config folder and
//! transcripts are read again only from where they grew, so a refresh after the
//! first one is cheap even with gigabytes of history.
//!
//! The UI gets hourly buckets (UTC epoch hours) and does the rest: local time,
//! periods, prices and filters.

use crate::discovery::{discover, Instance};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::UNIX_EPOCH;
use tauri::{AppHandle, Manager, State};

/// Gaps longer than this between two transcript entries count as a pause, not work.
const IDLE_GAP_MS: i64 = 5 * 60 * 1000;
const HOUR_MS: i64 = 3_600_000;
const CACHE_VERSION: u32 = 1;

/// One API call (an assistant message), deduplicated by message id.
#[derive(Serialize, Deserialize, Clone, Default)]
struct Call {
    id: u64,
    ts: i64,
    /// Index into the file's `models`.
    m: u16,
    i: u64,
    o: u64,
    /// Cache writes (5 min and 1 h) and cache reads.
    c5: u64,
    c1: u64,
    cr: u64,
}

#[derive(Serialize, Deserialize, Clone, Default)]
struct FileSummary {
    size: u64,
    mtime: u64,
    /// Bytes read so far (always at a line end).
    offset: u64,
    cwd: Option<String>,
    first_ts: i64,
    last_ts: i64,
    models: Vec<String>,
    calls: Vec<Call>,
    /// Active milliseconds per epoch hour.
    active: BTreeMap<i64, u64>,
    /// Instance label and path under `projects/`: kept so the summary still
    /// counts once Claude Code has deleted the transcript.
    #[serde(default)]
    profile: String,
    #[serde(default)]
    rel: String,
}

#[derive(Serialize, Deserialize, Default)]
struct Cache {
    version: u32,
    files: HashMap<String, FileSummary>,
    /// Prompts from each instance's `history.jsonl`, by id. Claude Code keeps this
    /// file when it cleans up transcripts, so it dates sessions whose transcript is gone.
    #[serde(default)]
    prompts: HashMap<u64, Prompt>,
    /// Bytes of each `history.jsonl` already read.
    #[serde(default)]
    history: HashMap<String, u64>,
}

#[derive(Serialize, Deserialize, Clone)]
struct Prompt {
    ts: i64,
    session: String,
    project: String,
    profile: String,
}

#[derive(Default)]
pub struct StatsState(Mutex<Option<Cache>>);

/// Compact payload for the UI. Rows are arrays to keep it small.
#[derive(Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Stats {
    pub profiles: Vec<String>,
    pub projects: Vec<String>,
    pub models: Vec<String>,
    /// `[profile, project, hour, model, calls, input, output, cacheWrite5m, cacheWrite1h, cacheRead]`
    pub usage: Vec<[u64; 10]>,
    /// `[profile, project, hour, activeMs]`
    pub active: Vec<[u64; 4]>,
    /// `[profile, project, startHour, activeMs]`, one per session.
    pub sessions: Vec<[u64; 4]>,
    /// `[profile, project, hour, prompts]`, from the prompt history.
    pub prompts: Vec<[u64; 4]>,
    pub files: usize,
}

// ---------- parsing ----------

/// FNV-1a: a stable hash, so cached ids stay comparable across app versions.
fn hash(s: &str) -> u64 {
    s.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| {
        (h ^ b as u64).wrapping_mul(0x0100_0000_01b3)
    })
}

/// Days since 1970-01-01 for a civil date (Howard Hinnant's algorithm).
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// `2026-11-18T21:17:02.777Z` -> epoch ms. Only the UTC form Claude Code writes.
fn parse_iso(s: &str) -> Option<i64> {
    let b = s.as_bytes();
    if b.len() < 19 || b[4] != b'-' || b[10] != b'T' {
        return None;
    }
    let n = |r: std::ops::Range<usize>| s.get(r)?.parse::<i64>().ok();
    let days = days_from_civil(n(0..4)?, n(5..7)?, n(8..10)?);
    let mut ms = ((days * 24 + n(11..13)?) * 60 + n(14..16)?) * 60_000 + n(17..19)? * 1000;
    if b.get(19) == Some(&b'.') {
        let frac: String = s[20..]
            .chars()
            .take_while(char::is_ascii_digit)
            .take(3)
            .collect();
        if let Ok(f) = frac.parse::<i64>() {
            ms += f * 10i64.pow(3 - frac.len() as u32);
        }
    }
    Some(ms)
}

/// Value of a top-level string field without parsing the whole line.
fn str_field<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    let pat = format!("\"{key}\":\"");
    let start = line.find(&pat)? + pat.len();
    let end = line[start..].find('"')?;
    Some(&line[start..start + end])
}

impl FileSummary {
    fn model_index(&mut self, name: &str) -> u16 {
        match self.models.iter().position(|m| m == name) {
            Some(i) => i as u16,
            None => {
                self.models.push(name.to_string());
                (self.models.len() - 1) as u16
            }
        }
    }

    /// Adds the lines of `text` (complete lines only) to the summary.
    fn ingest(&mut self, text: &str, track_active: bool) {
        let mut index: HashMap<u64, usize> = self
            .calls
            .iter()
            .enumerate()
            .map(|(i, c)| (c.id, i))
            .collect();
        for line in text.lines() {
            let Some(ts) = str_field(line, "timestamp").and_then(parse_iso) else {
                continue;
            };
            if self.first_ts == 0 || ts < self.first_ts {
                self.first_ts = ts;
            }
            if track_active && self.last_ts > 0 {
                let gap = ts - self.last_ts;
                if gap > 0 && gap <= IDLE_GAP_MS {
                    *self.active.entry(ts.div_euclid(HOUR_MS)).or_default() += gap as u64;
                }
            }
            self.last_ts = self.last_ts.max(ts);
            if self.cwd.is_none() {
                self.cwd = str_field(line, "cwd").map(|c| c.replace("\\\\", "\\"));
            }
            if !line.contains("\"usage\"") || !line.contains("\"type\":\"assistant\"") {
                continue;
            }
            let Ok(v) = serde_json::from_str::<serde_json::Value>(line) else {
                continue;
            };
            let msg = &v["message"];
            let (Some(model), Some(usage)) = (msg["model"].as_str(), msg.get("usage")) else {
                continue;
            };
            if model.starts_with('<') {
                continue; // "<synthetic>": local messages, not API calls
            }
            let key = msg["id"]
                .as_str()
                .or(v["uuid"].as_str())
                .unwrap_or_default();
            let u = |k: &str| usage[k].as_u64().unwrap_or(0);
            let (c5, c1) = match usage.get("cache_creation") {
                Some(c) if c.is_object() => (
                    c["ephemeral_5m_input_tokens"].as_u64().unwrap_or(0),
                    c["ephemeral_1h_input_tokens"].as_u64().unwrap_or(0),
                ),
                _ => (u("cache_creation_input_tokens"), 0),
            };
            let name = if usage["speed"].as_str() == Some("fast") {
                format!("{model}-fast")
            } else {
                model.to_string()
            };
            let call = Call {
                id: hash(key),
                ts,
                m: self.model_index(&name),
                i: u("input_tokens"),
                o: u("output_tokens"),
                c5,
                c1,
                cr: u("cache_read_input_tokens"),
            };
            // A message is written once per content block: keep the latest usage.
            match index.get(&call.id) {
                Some(&i) => self.calls[i] = call,
                None => {
                    index.insert(call.id, self.calls.len());
                    self.calls.push(call);
                }
            }
        }
    }
}

fn mtime(meta: &fs::Metadata) -> u64 {
    meta.modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_secs())
}

/// Brings a file's summary up to date, reading only what was appended.
fn refresh_file(path: &Path, old: Option<FileSummary>, track_active: bool) -> Option<FileSummary> {
    let meta = fs::metadata(path).ok()?;
    let (size, mt) = (meta.len(), mtime(&meta));
    let mut sum = match old {
        Some(s) if s.size == size && s.mtime == mt => return Some(s),
        Some(s) if size >= s.offset => s,
        _ => FileSummary::default(),
    };
    let mut f = fs::File::open(path).ok()?;
    f.seek(SeekFrom::Start(sum.offset)).ok()?;
    let mut buf = Vec::with_capacity((size - sum.offset) as usize);
    f.read_to_end(&mut buf).ok()?;
    // Stop at the last full line: a line being written is read next time.
    let end = buf.iter().rposition(|&b| b == b'\n').map_or(0, |p| p + 1);
    sum.ingest(&String::from_utf8_lossy(&buf[..end]), track_active);
    sum.offset += end as u64;
    sum.size = size;
    sum.mtime = mt;
    Some(sum)
}

/// Every transcript under a `projects/` folder: `<slug>/*.jsonl` and `<slug>/<id>/subagents/*.jsonl`.
fn transcripts(dir: &Path, depth: u8, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for e in entries.flatten() {
        let p = e.path();
        let is_dir = e.file_type().map(|t| t.is_dir()).unwrap_or(false);
        if is_dir && depth < 3 {
            transcripts(&p, depth + 1, out);
        } else if !is_dir && p.extension().is_some_and(|x| x == "jsonl") {
            out.push(p);
        }
    }
}

// ---------- aggregation ----------

struct Indexer(Vec<String>, HashMap<String, u64>);
impl Indexer {
    fn new() -> Self {
        Self(Vec::new(), HashMap::new())
    }
    fn get(&mut self, s: &str) -> u64 {
        if let Some(&i) = self.1.get(s) {
            return i;
        }
        self.0.push(s.to_string());
        self.1.insert(s.to_string(), self.0.len() as u64 - 1);
        self.0.len() as u64 - 1
    }
}

/// Reads what was appended to an instance's `history.jsonl` since last time.
fn refresh_history(cache: &mut Cache, inst: &Instance) {
    let Some(dir) = inst.sessions.parent() else {
        return;
    };
    let path = dir.join("history.jsonl");
    let key = path.to_string_lossy().into_owned();
    let Ok(size) = fs::metadata(&path).map(|m| m.len()) else {
        return;
    };
    let mut offset = cache.history.get(&key).copied().unwrap_or(0);
    if size < offset {
        offset = 0; // rewritten: read again, ids drop what is already known
    }
    if size == offset {
        return;
    }
    let Ok(mut f) = fs::File::open(&path) else {
        return;
    };
    let mut buf = Vec::new();
    if f.seek(SeekFrom::Start(offset)).is_err() || f.read_to_end(&mut buf).is_err() {
        return;
    }
    let end = buf.iter().rposition(|&b| b == b'\n').map_or(0, |p| p + 1);
    for line in String::from_utf8_lossy(&buf[..end]).lines() {
        let Ok(v) = serde_json::from_str::<serde_json::Value>(line) else {
            continue;
        };
        let (Some(ts), Some(session)) = (v["timestamp"].as_i64(), v["sessionId"].as_str()) else {
            continue;
        };
        let id = hash(&format!("{session}{ts}"));
        cache.prompts.entry(id).or_insert_with(|| Prompt {
            ts,
            session: session.to_string(),
            project: v["project"].as_str().unwrap_or("?").to_string(),
            profile: inst.label.clone(),
        });
    }
    cache.history.insert(key, offset + end as u64);
}

fn compute(cache: &mut Cache, instances: &[Instance]) -> Stats {
    // Bring the summaries of the transcripts still on disk up to date.
    let mut live: Vec<String> = Vec::new();
    let mut live_rel: HashSet<String> = HashSet::new();
    for inst in instances {
        let mut paths = Vec::new();
        transcripts(&inst.projects, 0, &mut paths);
        paths.sort(); // main transcripts before their subagents, stable profile attribution
        for path in paths {
            // The same folder can be reached from two instances (symlinks): count it once.
            let rel = path
                .strip_prefix(&inst.projects)
                .unwrap_or(&path)
                .to_string_lossy()
                .replace('\\', "/");
            if !live_rel.insert(rel.clone()) {
                continue;
            }
            let key = path.to_string_lossy().into_owned();
            let subagent = rel.contains("/subagents/");
            let Some(mut sum) = refresh_file(&path, cache.files.remove(&key), !subagent) else {
                continue;
            };
            sum.profile = inst.label.clone();
            sum.rel = rel;
            live.push(key.clone());
            cache.files.insert(key, sum);
        }
    }
    // Transcripts Claude Code has cleaned up (`cleanupPeriodDays`) keep counting
    // from their last summary.
    let mut archived: Vec<String> = cache
        .files
        .iter()
        .filter(|(_, s)| !s.rel.is_empty() && !live_rel.contains(&s.rel))
        .map(|(k, _)| k.clone())
        .collect();
    archived.sort();
    let files = live.len();
    for inst in instances {
        refresh_history(cache, inst);
    }

    let mut seen_files: HashSet<&str> = HashSet::new();
    let mut seen_calls: HashSet<u64> = HashSet::new();
    let (mut profiles, mut projects, mut models) = (Indexer::new(), Indexer::new(), Indexer::new());
    let mut usage: HashMap<[u64; 4], [u64; 6]> = HashMap::new();
    let mut active: HashMap<[u64; 3], u64> = HashMap::new();
    let mut sessions = Vec::new();
    let mut known: HashSet<String> = HashSet::new();
    for key in live.iter().chain(&archived) {
        let sum = &cache.files[key];
        if !seen_files.insert(&sum.rel) {
            continue;
        }
        let p = profiles.get(&sum.profile);
        let proj = projects.get(sum.cwd.as_deref().unwrap_or("?"));
        for c in &sum.calls {
            if !seen_calls.insert(c.id) {
                continue; // copied into a resumed or forked session
            }
            let m = models.get(&sum.models[c.m as usize]);
            let row = usage
                .entry([p, proj, c.ts.div_euclid(HOUR_MS) as u64, m])
                .or_default();
            for (slot, v) in row.iter_mut().zip([1, c.i, c.o, c.c5, c.c1, c.cr]) {
                *slot += v;
            }
        }
        for (&h, &ms) in &sum.active {
            *active.entry([p, proj, h as u64]).or_default() += ms;
        }
        let subagent = sum.rel.contains("/subagents/");
        if !subagent {
            let name = sum.rel.rsplit('/').next().unwrap_or_default();
            known.insert(name.trim_end_matches(".jsonl").to_string());
        }
        if !subagent && sum.first_ts > 0 && (!sum.calls.is_empty() || !sum.active.is_empty()) {
            let total: u64 = sum.active.values().sum();
            sessions.push([p, proj, sum.first_ts.div_euclid(HOUR_MS) as u64, total]);
        }
    }

    // Prompt history: when the work happened, and sessions whose transcript is gone.
    let mut prompts: HashMap<[u64; 3], u64> = HashMap::new();
    let mut lost: HashMap<&str, (i64, u64, u64)> = HashMap::new();
    for pr in cache.prompts.values() {
        let p = profiles.get(&pr.profile);
        let proj = projects.get(&pr.project);
        *prompts
            .entry([p, proj, pr.ts.div_euclid(HOUR_MS) as u64])
            .or_default() += 1;
        if !known.contains(&pr.session) {
            let e = lost.entry(&pr.session).or_insert((pr.ts, p, proj));
            if pr.ts < e.0 {
                *e = (pr.ts, p, proj);
            }
        }
    }
    for (ts, p, proj) in lost.into_values() {
        sessions.push([p, proj, ts.div_euclid(HOUR_MS) as u64, 0]);
    }

    Stats {
        profiles: profiles.0,
        projects: projects.0,
        models: models.0,
        usage: usage
            .into_iter()
            .map(|(k, v)| [k[0], k[1], k[2], k[3], v[0], v[1], v[2], v[3], v[4], v[5]])
            .collect(),
        active: active
            .into_iter()
            .map(|(k, v)| [k[0], k[1], k[2], v])
            .collect(),
        sessions,
        prompts: prompts
            .into_iter()
            .map(|(k, v)| [k[0], k[1], k[2], v])
            .collect(),
        files,
    }
}

fn cache_path(app: &AppHandle) -> Option<PathBuf> {
    app.path()
        .app_config_dir()
        .ok()
        .map(|d| d.join("stats-cache.json"))
}

fn load(app: &AppHandle) -> Cache {
    cache_path(app)
        .and_then(|p| fs::read(p).ok())
        .and_then(|b| serde_json::from_slice::<Cache>(&b).ok())
        .filter(|c| c.version == CACHE_VERSION)
        .unwrap_or(Cache {
            version: CACHE_VERSION,
            ..Default::default()
        })
}

fn save(app: &AppHandle, cache: &Cache) {
    let Some(p) = cache_path(app) else { return };
    if let Some(dir) = p.parent() {
        let _ = fs::create_dir_all(dir);
    }
    if let Ok(bytes) = serde_json::to_vec(cache) {
        let tmp = p.with_extension("tmp");
        if fs::write(&tmp, bytes).is_ok() {
            let _ = fs::rename(&tmp, &p);
        }
    }
}

#[tauri::command]
pub async fn get_stats(app: AppHandle) -> Result<Stats, String> {
    tauri::async_runtime::spawn_blocking(move || refresh(&app))
        .await
        .map_err(|e| e.to_string())
}

/// Rescans every transcript and saves the summaries to disk.
fn refresh(app: &AppHandle) -> Stats {
    let state: State<StatsState> = app.state();
    let mut guard = state.0.lock().unwrap_or_else(|e| e.into_inner());
    let cache = guard.get_or_insert_with(|| load(app));
    let stats = compute(cache, &discover());
    save(app, cache);
    stats
}

/// Keeps the summaries current without the stats page being opened, so a
/// transcript Claude Code deletes later is already archived. Runs shortly
/// after launch, then every 6 hours, on its own thread.
pub fn spawn_background(app: AppHandle) {
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_secs(60));
        loop {
            refresh(&app);
            std::thread::sleep(std::time::Duration::from_secs(6 * 3600));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_iso_timestamps() {
        assert_eq!(parse_iso("1970-01-01T00:00:00.000Z"), Some(0));
        assert_eq!(
            parse_iso("2026-11-18T21:17:02.777Z"),
            Some(1_795_036_622_777)
        );
        assert_eq!(parse_iso("2000-02-29T12:00:00Z"), Some(951_825_600_000));
        assert_eq!(parse_iso("nope"), None);
    }

    #[test]
    fn summarises_a_transcript() {
        let lines = [
            r#"{"type":"user","timestamp":"2026-01-01T10:00:00.000Z","cwd":"/home/me/app"}"#,
            r#"{"type":"assistant","timestamp":"2026-01-01T10:00:30.000Z","message":{"model":"claude-opus-5-5","id":"msg_1","usage":{"input_tokens":2,"output_tokens":10,"cache_read_input_tokens":100,"cache_creation":{"ephemeral_5m_input_tokens":0,"ephemeral_1h_input_tokens":50}}}}"#,
            r#"{"type":"assistant","timestamp":"2026-01-01T10:00:31.000Z","message":{"model":"claude-opus-5-5","id":"msg_1","usage":{"input_tokens":2,"output_tokens":40,"cache_read_input_tokens":100,"cache_creation":{"ephemeral_5m_input_tokens":0,"ephemeral_1h_input_tokens":50}}}}"#,
            r#"{"type":"user","timestamp":"2026-01-01T11:00:00.000Z"}"#,
        ];
        let mut s = FileSummary::default();
        s.ingest(&(lines.join("\n") + "\n"), true);
        assert_eq!(s.cwd.as_deref(), Some("/home/me/app"));
        assert_eq!(s.calls.len(), 1, "one message written twice is one call");
        assert_eq!((s.calls[0].o, s.calls[0].c1, s.calls[0].cr), (40, 50, 100));
        // 31 s of work, then an hour-long pause that does not count.
        assert_eq!(s.active.values().sum::<u64>(), 31_000);
    }

    #[test]
    fn deleted_transcripts_keep_counting() {
        let root = std::env::temp_dir().join(format!("claudock-stats-{}", std::process::id()));
        let dir = root.join("projects").join("-home-me-app");
        fs::create_dir_all(&dir).unwrap();
        let file = dir.join("s1.jsonl");
        fs::write(
            &file,
            concat!(
                r#"{"type":"user","timestamp":"2026-01-01T10:00:00.000Z","cwd":"/home/me/app"}"#,
                "\n",
                r#"{"type":"assistant","timestamp":"2026-01-01T10:00:30.000Z","message":{"model":"claude-opus-5-5","id":"msg_1","usage":{"input_tokens":1,"output_tokens":2}}}"#,
                "\n"
            ),
        )
        .unwrap();
        fs::write(
            root.join("history.jsonl"),
            concat!(
                r#"{"display":"hi","timestamp":1700000000000,"project":"/home/me/old","sessionId":"gone"}"#,
                "\n",
                r#"{"display":"go","timestamp":1767261600000,"project":"/home/me/app","sessionId":"s1"}"#,
                "\n"
            ),
        )
        .unwrap();
        let inst = Instance {
            label: "default".into(),
            config_dir: None,
            sessions: root.join("sessions"),
            projects: root.join("projects"),
            wsl_root: None,
        };
        let mut cache = Cache::default();
        let before = compute(&mut cache, std::slice::from_ref(&inst));
        fs::remove_file(&file).unwrap();
        let after = compute(&mut cache, std::slice::from_ref(&inst));
        let _ = fs::remove_dir_all(&root);
        assert_eq!(before.usage.len(), 1);
        assert_eq!(after.usage, before.usage);
        // s1 from its transcript, "gone" from the prompt history alone.
        assert_eq!(after.sessions.len(), 2);
        assert_eq!(after.prompts.iter().map(|r| r[3]).sum::<u64>(), 2);
        assert_eq!(after.profiles, ["default"]);
        assert_eq!(after.files, 0);
    }
}
