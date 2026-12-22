use crate::models::{AppSettings, SavedSession};
use std::path::PathBuf;

pub fn config_dir() -> PathBuf {
    directories::ProjectDirs::from("com", "oxidesteam", "OxideSteam")
        .map(|d| d.config_dir().to_path_buf())
        .unwrap_or_else(|| PathBuf::from(".oxidesteam/config"))
}

pub fn cache_dir() -> PathBuf {
    directories::ProjectDirs::from("com", "oxidesteam", "OxideSteam")
        .map(|d| d.cache_dir().to_path_buf())
        .unwrap_or_else(|| PathBuf::from(".oxidesteam/cache"))
}

pub fn image_cache_dir() -> PathBuf {
    cache_dir().join("images")
}

pub fn settings_path() -> PathBuf {
    config_dir().join("settings.json")
}

pub fn session_path() -> PathBuf {
    config_dir().join("session.json")
}

pub fn load_settings() -> AppSettings {
    let path = settings_path();
    let Ok(text) = std::fs::read_to_string(&path) else {
        return AppSettings::default();
    };
    serde_json::from_str(&text).unwrap_or_default()
}

pub fn save_settings(settings: &AppSettings) -> Result<(), String> {
    let dir = config_dir();
    std::fs::create_dir_all(&dir).map_err(|e| format!("Failed creating config dir: {e}"))?;
    let json = serde_json::to_string_pretty(settings)
        .map_err(|e| format!("Failed serializing settings: {e}"))?;
    let path = settings_path();
    std::fs::write(&path, json).map_err(|e| format!("Failed writing settings: {e}"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600));
    }
    Ok(())
}

pub fn load_session() -> Option<SavedSession> {
    let text = std::fs::read_to_string(session_path()).ok()?;
    serde_json::from_str(&text).ok()
}

pub fn save_session(session: &SavedSession) -> Result<(), String> {
    let dir = config_dir();
    std::fs::create_dir_all(&dir).map_err(|e| format!("Failed creating config dir: {e}"))?;
    let path = session_path();
    let json = serde_json::to_string_pretty(session)
        .map_err(|e| format!("Failed serializing session: {e}"))?;
    std::fs::write(&path, json).map_err(|e| format!("Failed writing session: {e}"))?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600));
    }
    Ok(())
}

pub fn clear_session() {
    let _ = std::fs::remove_file(session_path());
}

pub fn dir_size_bytes(path: &std::path::Path) -> u64 {
    let mut total = 0u64;
    let Ok(entries) = std::fs::read_dir(path) else {
        return 0;
    };
    for entry in entries.flatten() {
        let Ok(meta) = entry.metadata() else {
            continue;
        };
        if meta.is_file() {
            total = total.saturating_add(meta.len());
        } else if meta.is_dir() {
            total = total.saturating_add(dir_size_bytes(&entry.path()));
        }
    }
    total
}

pub fn clear_image_cache() -> Result<u64, String> {
    let dir = image_cache_dir();
    if !dir.exists() {
        return Ok(0);
    }
    let size = dir_size_bytes(&dir);
    std::fs::remove_dir_all(&dir).map_err(|e| format!("Failed clearing image cache: {e}"))?;
    std::fs::create_dir_all(&dir).map_err(|e| format!("Failed recreating cache dir: {e}"))?;
    Ok(size)
}
