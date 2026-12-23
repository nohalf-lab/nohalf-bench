use serde::{Deserialize, Serialize};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Schema-tolerant model entry persisted across app & baseline updates.
/// `#[serde(default)]` ensures newer app versions never fail to load older user configs.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct SavedModelPref {
    pub id: String,
    pub visible: bool,
    pub display_name: String,
    pub custom_named: bool,
    pub tag: String,
    pub custom_tagged: bool,
    pub color: String,
    pub pricing_mode: String, // "official" | "local" | "custom"
    pub in_cost_per_1m: f64,
    pub out_cost_per_1m: f64,
    pub score: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct UserSettings {
    pub schema_version: u32,
    pub ui_mode: String, // "simple" | "advanced"
    pub theme: String,   // "white" | "black"
    pub lang: String,
    pub save_folder: String,
    pub engine: String,
    pub main_model_id: Option<String>,
    pub focus_main: bool,
    pub show_tags: bool,
    pub other_opacity: f64,
    pub column_order: Vec<String>,
    pub hidden_columns: Vec<String>,
    pub auto_crop: bool,
    pub zoom_step: i32,
    /// Exact user-ordered list of compared models (preserved across Simple/Advanced & updates).
    pub ordered_models: Vec<SavedModelPref>,
}

impl Default for UserSettings {
    fn default() -> Self {
        Self {
            schema_version: 2,
            ui_mode: "simple".into(),
            theme: "white".into(),
            lang: "ko".into(),
            save_folder: "~/Documents/NOHALF_BENCH".into(),
            engine: "Official Engine (llama.cpp)".into(),
            main_model_id: None,
            focus_main: true,
            show_tags: true,
            other_opacity: 0.28,
            column_order: vec![
                "tag".into(),
                "score".into(),
                "speed".into(),
                "ttft".into(),
                "vram".into(),
                "inCost".into(),
                "cost".into(),
                "efficiency".into(),
            ],
            hidden_columns: Vec::new(),
            // Bar / rank charts start at a 0 baseline by default: auto-cropping the axis
            // exaggerates differences, so it is an explicit opt-in.
            auto_crop: false,
            zoom_step: 0,
            ordered_models: Vec::new(),
        }
    }
}

/// Resolves OS-standard persistent config directory outside the executable folder:
/// - Windows: `%APPDATA%\nohalf-bench`
/// - macOS:   `~/Library/Application Support/nohalf-bench`
/// - Linux:   `$XDG_CONFIG_HOME/nohalf-bench` (fallback `~/.config/nohalf-bench`)
pub fn resolve_app_config_dir(app_data_dir: Option<&Path>) -> PathBuf {
    if let Some(dir) = app_data_dir {
        return dir.to_path_buf();
    }
    #[cfg(target_os = "windows")]
    if let Ok(appdata) = std::env::var("APPDATA") {
        return PathBuf::from(appdata).join("nohalf-bench");
    }
    #[cfg(target_os = "macos")]
    if let Ok(home) = std::env::var("HOME") {
        return PathBuf::from(home)
            .join("Library")
            .join("Application Support")
            .join("nohalf-bench");
    }
    if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
        if !xdg.trim().is_empty() {
            return PathBuf::from(xdg).join("nohalf-bench");
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        return PathBuf::from(home).join(".config").join("nohalf-bench");
    }
    PathBuf::from(".")
}

pub fn resolve_settings_path(app_data_dir: Option<&Path>) -> PathBuf {
    resolve_app_config_dir(app_data_dir).join("user_settings.json")
}

pub fn resolve_checkpoint_path(app_data_dir: Option<&Path>) -> PathBuf {
    resolve_app_config_dir(app_data_dir).join("run_checkpoint.json")
}

/// Sidecar path that keeps an unreadable settings file instead of silently losing it.
pub fn corrupt_settings_backup_path(path: &Path) -> PathBuf {
    let mut backup = path.as_os_str().to_os_string();
    backup.push(".corrupt.bak");
    PathBuf::from(backup)
}

pub fn load_or_migrate_settings(path: &Path) -> UserSettings {
    let Ok(raw) = fs::read_to_string(path) else {
        return UserSettings::default();
    };
    let mut cfg: UserSettings = match serde_json::from_str(&raw) {
        Ok(cfg) => cfg,
        Err(_) => {
            // Preserve the corrupted JSON next to the original before falling back to defaults.
            // The original file is left untouched; the next atomic save replaces it, the backup stays.
            let backup = corrupt_settings_backup_path(path);
            let _ = fs::write(&backup, raw.as_bytes());
            return UserSettings::default();
        }
    };
    if cfg.schema_version < 2 {
        cfg.schema_version = 2;
        if cfg.other_opacity <= 0.0 || cfg.other_opacity > 1.0 {
            cfg.other_opacity = 0.28;
        }
        let _ = save_settings_atomic(path, &cfg);
    }
    cfg
}

/// Atomic temp-file write + rename so power loss or update interruption never corrupts settings.
pub fn save_settings_atomic(path: &Path, cfg: &UserSettings) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("json.tmp");
    let body = serde_json::to_string_pretty(cfg)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    fs::write(&tmp, body)?;
    fs::rename(&tmp, path)
}

/// Non-destructive baseline update: refreshes official provider rates without touching
/// user's custom model order, custom model names, custom tags, or custom API entries.
#[allow(dead_code)]
pub fn merge_official_rates(user_cfg: &mut UserSettings, fresh_official: &[(String, f64, f64)]) {
    for item in &mut user_cfg.ordered_models {
        if item.pricing_mode == "official" {
            if let Some((_, new_in, new_out)) = fresh_official.iter().find(|(id, _, _)| id == &item.id) {
                item.in_cost_per_1m = *new_in;
                item.out_cost_per_1m = *new_out;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_auto_crop_is_false() {
        assert!(!UserSettings::default().auto_crop);
    }

    #[test]
    fn test_corrupt_settings_json_is_backed_up() {
        let dir = std::env::temp_dir().join(format!(
            "nohalf_cfg_test_{}_{}",
            std::process::id(),
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("user_settings.json");
        let broken = "{ this is not valid json ";
        fs::write(&path, broken).unwrap();

        let cfg = load_or_migrate_settings(&path);
        assert_eq!(cfg.schema_version, 2);
        // The unreadable original is preserved byte-for-byte, and a sidecar backup exists.
        assert_eq!(fs::read_to_string(&path).unwrap(), broken);
        let backup = corrupt_settings_backup_path(&path);
        assert_eq!(fs::read_to_string(&backup).unwrap(), broken);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_valid_settings_roundtrip() {
        let dir = std::env::temp_dir().join(format!(
            "nohalf_cfg_roundtrip_{}_{}",
            std::process::id(),
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("user_settings.json");
        let mut cfg = UserSettings::default();
        cfg.lang = "en".into();
        cfg.auto_crop = true;
        save_settings_atomic(&path, &cfg).unwrap();
        let loaded = load_or_migrate_settings(&path);
        assert_eq!(loaded.lang, "en");
        assert!(loaded.auto_crop);
        let _ = fs::remove_dir_all(&dir);
    }
}
