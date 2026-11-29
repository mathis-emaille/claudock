//! Small usage ping, on by default, can be turned off in the settings.
//! Sends only `app`, `id` (random, generated at install), `version` and `lang`.
//! One ping 20 s after launch, then every 12 h. Errors are ignored.

use serde::{Deserialize, Serialize};
use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::Duration;
use tauri::{AppHandle, Manager, State};

const URL: &str = "https://youtube-music-desktop-telemetry.mathis-emaille.workers.dev/ping";
const APP: &str = "claudock";

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
struct Stored {
    install_id: String,
    enabled: bool,
}

pub struct Telemetry {
    path: Option<PathBuf>,
    data: Mutex<Stored>,
}

impl Telemetry {
    pub fn load(app: &AppHandle) -> Self {
        let path = app
            .path()
            .app_config_dir()
            .ok()
            .map(|d| d.join("telemetry.json"));
        let stored = path
            .as_ref()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|t| serde_json::from_str::<Stored>(&t).ok())
            .filter(|s| !s.install_id.is_empty());
        let t = Self {
            path,
            data: Mutex::new(stored.clone().unwrap_or(Stored {
                install_id: new_install_id(),
                enabled: true,
            })),
        };
        if stored.is_none() {
            t.save();
        }
        t
    }

    fn save(&self) {
        let Some(path) = &self.path else { return };
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::write(
            path,
            serde_json::to_string_pretty(&*self.data.lock().unwrap()).unwrap_or_default(),
        );
    }
}

/// UUID v4 from `RandomState` (system randomness), without an extra crate.
fn new_install_id() -> String {
    let mut b = [0u8; 16];
    for chunk in b.chunks_mut(8) {
        let mut h = RandomState::new().build_hasher();
        h.write_u64(std::process::id() as u64);
        chunk.copy_from_slice(&h.finish().to_le_bytes());
    }
    b[6] = (b[6] & 0x0f) | 0x40;
    b[8] = (b[8] & 0x3f) | 0x80;
    let h: String = b.iter().map(|x| format!("{x:02x}")).collect();
    format!(
        "{}-{}-{}-{}-{}",
        &h[0..8],
        &h[8..12],
        &h[12..16],
        &h[16..20],
        &h[20..32]
    )
}

pub fn spawn(app: AppHandle) {
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(20));
        loop {
            let data = app.state::<Telemetry>().data.lock().unwrap().clone();
            if data.enabled {
                let lang = app
                    .state::<crate::AppState>()
                    .settings
                    .lock()
                    .unwrap()
                    .language
                    .clone();
                let body = serde_json::json!({ "app": APP, "id": data.install_id, "version": env!("CARGO_PKG_VERSION"), "lang": lang });
                let _ = ureq::post(URL)
                    .timeout(Duration::from_secs(10))
                    .send_json(body);
            }
            std::thread::sleep(Duration::from_secs(12 * 3600));
        }
    });
}

#[tauri::command]
pub fn get_telemetry(t: State<Telemetry>) -> bool {
    t.data.lock().unwrap().enabled
}

#[tauri::command]
pub fn set_telemetry(t: State<Telemetry>, enabled: bool) {
    t.data.lock().unwrap().enabled = enabled;
    t.save();
}

#[cfg(test)]
mod tests {
    #[test]
    fn install_id_is_uuid_v4() {
        let a = super::new_install_id();
        assert_eq!(a.len(), 36);
        assert_eq!(&a[14..15], "4");
        assert_ne!(a, super::new_install_id());
    }
}
