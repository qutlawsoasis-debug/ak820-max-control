//! Persistent user storage: app settings, named profiles, automatic timestamped backups,
//! macro display names, and Windows autostart integration.

use std::path::PathBuf;

use anyhow::{Context, Result};
use chrono::Local;
use serde::{Deserialize, Serialize};

use crate::device::RegionDump;
use crate::i18n::Lang;
use crate::theme::ThemeMode;

fn default_true() -> bool {
    true
}

fn default_rgb() -> String {
    "rgb".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub lang: Lang,
    pub theme: ThemeMode,
    pub close_to_tray: bool,
    pub auto_backup: bool,
    #[serde(default = "default_true")]
    pub check_updates: bool,
    pub start_in_demo: bool,
    pub active_profile: Option<String>,
    #[serde(default)]
    pub macro_names: Vec<String>,
    #[serde(default = "default_rgb")]
    pub color_order: String,
    #[serde(default)]
    pub dark_mode: Option<bool>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            lang: Lang::detect(),
            theme: ThemeMode::Light,
            close_to_tray: false,
            auto_backup: true,
            check_updates: true,
            start_in_demo: false,
            active_profile: None,
            macro_names: vec![],
            color_order: default_rgb(),
            dark_mode: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfileRecord {
    pub name: String,
    pub created_at: String,
    pub note: String,
    pub dump: RegionDump,
    #[serde(default)]
    pub macro_names: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupRecord {
    pub filename: String,
    pub label: String,
    pub created_at: String,
    pub path: PathBuf,
}

pub fn data_dir() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("ak820-max-control")
}

pub fn profiles_dir() -> PathBuf {
    data_dir().join("profiles")
}

pub fn backups_dir() -> PathBuf {
    data_dir().join("backups")
}

fn config_path() -> PathBuf {
    data_dir().join("config.json")
}

pub fn ensure_dirs() -> Result<()> {
    std::fs::create_dir_all(data_dir())?;
    std::fs::create_dir_all(profiles_dir())?;
    std::fs::create_dir_all(backups_dir())?;
    Ok(())
}

pub fn load_config() -> AppConfig {
    let p = config_path();
    std::fs::read_to_string(&p)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_config(cfg: &AppConfig) -> Result<()> {
    ensure_dirs()?;
    let json = serde_json::to_string_pretty(cfg)?;
    std::fs::write(config_path(), json)?;
    Ok(())
}

fn sanitize_name(name: &str) -> String {
    let s: String = name
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '-' || c == '_' || c == ' ' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let trimmed = s.trim();
    if trimmed.is_empty() {
        "profile".into()
    } else {
        trimmed.to_string()
    }
}

pub fn save_profile(profile: &ProfileRecord) -> Result<PathBuf> {
    ensure_dirs()?;
    let path = profiles_dir().join(format!("{}.json", sanitize_name(&profile.name)));
    let json = serde_json::to_string_pretty(profile)?;
    std::fs::write(&path, json).with_context(|| format!("Failed to save profile {}", profile.name))?;
    Ok(path)
}

pub fn delete_profile(name: &str) -> Result<()> {
    let path = profiles_dir().join(format!("{}.json", sanitize_name(name)));
    if path.exists() {
        std::fs::remove_file(path)?;
    }
    Ok(())
}

pub fn load_profiles() -> Vec<ProfileRecord> {
    let mut list = Vec::new();
    if let Ok(entries) = std::fs::read_dir(profiles_dir()) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.extension().and_then(|e| e.to_str()) == Some("json") {
                if let Ok(txt) = std::fs::read_to_string(&p) {
                    if let Ok(rec) = serde_json::from_str::<ProfileRecord>(&txt) {
                        list.push(rec);
                    }
                }
            }
        }
    }
    list.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    list
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct BackupPayload {
    label: String,
    created_at: String,
    vid: u16,
    pid: u16,
    dump: RegionDump,
}

pub fn create_backup(label: &str, vid: u16, pid: u16, dump: &RegionDump) -> Result<PathBuf> {
    ensure_dirs()?;
    let ts = Local::now().format("%Y%m%d_%H%M%S").to_string();
    let filename = format!("{ts}_{}.json", sanitize_name(label));
    let path = backups_dir().join(filename);
    let payload = BackupPayload {
        label: label.to_string(),
        created_at: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
        vid,
        pid,
        dump: dump.clone(),
    };
    let json = serde_json::to_string_pretty(&payload)?;
    std::fs::write(&path, json)?;
    Ok(path)
}

pub fn list_backups() -> Vec<BackupRecord> {
    let mut list = Vec::new();
    if let Ok(entries) = std::fs::read_dir(backups_dir()) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            let filename = path.file_name().and_then(|n| n.to_str()).unwrap_or("").to_string();
            let (label, created_at) = std::fs::read_to_string(&path)
                .ok()
                .and_then(|s| serde_json::from_str::<BackupPayload>(&s).ok())
                .map(|p| (p.label, p.created_at))
                .unwrap_or_else(|| (filename.clone(), String::new()));
            list.push(BackupRecord { filename, label, created_at, path });
        }
    }
    list.sort_by(|a, b| b.filename.cmp(&a.filename));
    list
}

pub fn load_backup(path: &PathBuf) -> Result<RegionDump> {
    let txt = std::fs::read_to_string(path)?;
    if let Ok(payload) = serde_json::from_str::<BackupPayload>(&txt) {
        return Ok(payload.dump);
    }
    let dump: RegionDump = serde_json::from_str(&txt)?;
    Ok(dump)
}

pub fn open_folder(path: &PathBuf) {
    #[cfg(windows)]
    {
        let _ = std::process::Command::new("explorer").arg(path).spawn();
    }
    #[cfg(target_os = "linux")]
    {
        let _ = std::process::Command::new("xdg-open").arg(path).spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open").arg(path).spawn();
    }
}

#[cfg(windows)]
pub fn is_autostart_enabled() -> bool {
    use winreg::enums::HKEY_CURRENT_USER;
    use winreg::RegKey;
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    hkcu.open_subkey(r"Software\Microsoft\Windows\CurrentVersion\Run")
        .and_then(|k| k.get_value::<String, _>("AK820Control"))
        .is_ok()
}

#[cfg(not(windows))]
pub fn is_autostart_enabled() -> bool {
    false
}

#[cfg(windows)]
pub fn set_autostart(enabled: bool) -> Result<()> {
    use winreg::enums::HKEY_CURRENT_USER;
    use winreg::RegKey;
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let (key, _) = hkcu.create_subkey(r"Software\Microsoft\Windows\CurrentVersion\Run")?;
    if enabled {
        let exe = std::env::current_exe()?;
        key.set_value("AK820Control", &format!("\"{}\" --minimized", exe.display()))?;
    } else {
        let _ = key.delete_value("AK820Control");
    }
    Ok(())
}

#[cfg(not(windows))]
pub fn set_autostart(_enabled: bool) -> Result<()> {
    Ok(())
}
