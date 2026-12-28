//! Choices remembered between runs: manual monitor sizes and overlay colors.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    /// Manual diagonal in inches, by `Monitor::hardware_key`.
    pub diagonals: HashMap<String, f64>,
    /// The two line colors.
    pub overlay_colors: [[u8; 3]; 2],
    pub overlay_background: [u8; 3],
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            diagonals: HashMap::new(),
            overlay_colors: [[0, 229, 255], [255, 109, 0]],
            // Dark, because glare from a bright screen makes lines harder to match.
            overlay_background: [22, 25, 32],
        }
    }
}

pub struct SettingsStore {
    path: Option<PathBuf>,
    settings: Mutex<Settings>,
}

impl SettingsStore {
    /// Reads settings from `path`, starting from the defaults if there are none
    /// or they can't be read. Without a path, nothing is remembered.
    pub fn load(path: Option<PathBuf>) -> Self {
        let mut settings: Settings = path
            .as_ref()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|text| {
                serde_json::from_str(&text)
                    .map_err(|e| eprintln!("Warning: ignoring unreadable settings: {e}"))
                    .ok()
            })
            .unwrap_or_default();
        settings.diagonals.retain(|_, d| valid_diagonal(*d));
        Self { path, settings: Mutex::new(settings) }
    }

    pub fn get(&self) -> MutexGuard<'_, Settings> {
        self.settings.lock().unwrap()
    }

    /// Applies a change and writes it to disk. The change holds for this run
    /// even if it can't be written.
    pub fn update(&self, change: impl FnOnce(&mut Settings)) {
        let mut settings = self.get();
        change(&mut settings);
        if let Some(path) = &self.path {
            if let Err(e) = write(path, &settings) {
                eprintln!("Warning: could not save settings: {e}");
            }
        }
    }
}

pub fn valid_diagonal(diagonal: f64) -> bool {
    diagonal > 0.0 && diagonal <= 200.0
}

fn write(path: &std::path::Path, settings: &Settings) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let json = serde_json::to_string_pretty(settings).map_err(|e| e.to_string())?;
    std::fs::write(path, json).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_file(name: &str) -> PathBuf {
        std::env::temp_dir()
            .join(format!("spanright-calibrate-test-{}", std::process::id()))
            .join(name)
    }

    #[test]
    fn remembers_changes() {
        let path = temp_file("remembers.json");
        let store = SettingsStore::load(Some(path.clone()));
        assert_eq!(*store.get(), Settings::default());
        store.update(|s| {
            s.diagonals.insert("A".into(), 43.0);
            s.overlay_colors = [[1, 2, 3], [4, 5, 6]];
            s.overlay_background = [7, 8, 9];
        });

        let reloaded = SettingsStore::load(Some(path.clone()));
        assert_eq!(*reloaded.get(), *store.get());
        assert_eq!(reloaded.get().diagonals["A"], 43.0);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn ignores_damaged_and_partial_files() {
        let path = temp_file("damaged.json");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, "{ not json").unwrap();
        assert_eq!(*SettingsStore::load(Some(path.clone())).get(), Settings::default());

        std::fs::write(&path, r#"{"diagonals":{"A":27.0,"B":-1.0}}"#).unwrap();
        let store = SettingsStore::load(Some(path.clone()));
        assert_eq!(store.get().diagonals, HashMap::from([("A".to_string(), 27.0)]));
        assert_eq!(store.get().overlay_colors, Settings::default().overlay_colors);
        assert_eq!(store.get().overlay_background, Settings::default().overlay_background);
        std::fs::remove_file(path).unwrap();
    }
}
