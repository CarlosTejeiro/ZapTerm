use std::collections::HashMap;

use tauri::State;

use core_persistence::ColorScheme;

use crate::error::AppError;
use crate::state::AppState;

#[tauri::command]
pub async fn get_settings(state: State<'_, AppState>) -> Result<HashMap<String, String>, AppError> {
    state
        .db
        .get_all_settings()
        .map_err(|e| AppError::Internal(e.to_string()))
}

#[tauri::command]
pub async fn get_setting(
    state: State<'_, AppState>,
    key: String,
) -> Result<Option<String>, AppError> {
    state
        .db
        .get_setting(&key)
        .map_err(|e| AppError::Internal(e.to_string()))
}

#[tauri::command]
pub async fn set_setting(
    state: State<'_, AppState>,
    key: String,
    value: String,
) -> Result<(), AppError> {
    // The vault's own rows (wrapped key, id) are written only by
    // `crate::master`; a stray write would lock the vault for good.
    if key.starts_with("vault.") {
        return Err(AppError::Internal(format!(
            "{key} is not a setting that can be changed"
        )));
    }
    state
        .db
        .set_setting(&key, &value)
        .map_err(|e| AppError::Internal(e.to_string()))
}

/// Settings key for the SSH keepalive interval (seconds; "0" disables).
pub const SSH_KEEPALIVE_KEY: &str = "ssh.keepalive_secs";
/// Default keepalive when the setting is absent — sends a server-alive probe
/// every 60s so idle sessions aren't dropped by firewalls/servers.
pub const SSH_KEEPALIVE_DEFAULT: u64 = 60;

/// Persist the SSH keepalive interval AND apply it live (affects sessions
/// opened afterwards). Clamped to a sane range.
#[tauri::command]
pub async fn set_ssh_keepalive(state: State<'_, AppState>, secs: u64) -> Result<(), AppError> {
    let secs = secs.min(3600);
    state
        .db
        .set_setting(SSH_KEEPALIVE_KEY, &secs.to_string())
        .map_err(|e| AppError::Internal(e.to_string()))?;
    core_transport::set_keepalive_secs(secs);
    Ok(())
}

/// Read the persisted keepalive interval (falling back to the default) and push
/// it into core-transport. Called once at startup.
pub fn apply_persisted_keepalive(db: &core_persistence::Database) {
    let secs = db
        .get_setting(SSH_KEEPALIVE_KEY)
        .ok()
        .flatten()
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(SSH_KEEPALIVE_DEFAULT);
    core_transport::set_keepalive_secs(secs);
}

/// Where the frontend keeps the chosen theme.
const THEME_KEY: &str = "ui.theme";
/// The default theme: `defaultTheme` in the frontend's `themes/index.ts`.
const THEME_DEFAULT: &str = "midnight";
/// The default theme up to 1.9.6.
const THEME_BEFORE_MIDNIGHT: &str = "parchment";

/// Write down the theme of an install that has none stored, so that changing
/// the default never repaints an app already in use: an install that was
/// there before this launch was showing the old default and keeps it, a brand
/// new one gets the current default. Called once at startup, before the
/// frontend reads its settings; `existing_install` is whether the database
/// was there before this launch.
pub fn settle_theme(db: &core_persistence::Database, existing_install: bool) {
    if matches!(db.get_setting(THEME_KEY), Ok(Some(_)) | Err(_)) {
        return;
    }
    let theme = if existing_install {
        THEME_BEFORE_MIDNIGHT
    } else {
        THEME_DEFAULT
    };
    if let Err(e) = db.set_setting(THEME_KEY, theme) {
        tracing::warn!("couldn't store the theme: {e}");
    }
}

#[tauri::command]
pub async fn list_color_schemes(state: State<'_, AppState>) -> Result<Vec<ColorScheme>, AppError> {
    state
        .db
        .list_color_schemes()
        .map_err(|e| AppError::Internal(e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use core_persistence::Database;

    fn temp_db(tag: &str) -> (Database, std::path::PathBuf) {
        let path = std::env::temp_dir().join(format!(
            "zapterm-settings-{tag}-{}-{}.db",
            std::process::id(),
            uuid::Uuid::new_v4()
        ));
        (Database::open(&path).expect("open temp db"), path)
    }

    fn theme(db: &Database) -> Option<String> {
        db.get_setting(THEME_KEY).unwrap()
    }

    #[test]
    fn an_install_in_use_keeps_the_old_default_theme() {
        let (db, path) = temp_db("existing");
        settle_theme(&db, true);
        assert_eq!(theme(&db).as_deref(), Some("parchment"));
        let _ = std::fs::remove_file(path);
    }

    /// The second launch of a new install finds a database and no choice made
    /// by the user: it must not be mistaken for an install from before.
    #[test]
    fn a_new_install_gets_the_current_default_and_keeps_it() {
        let (db, path) = temp_db("new");
        settle_theme(&db, false);
        assert_eq!(theme(&db).as_deref(), Some("midnight"));
        settle_theme(&db, true);
        assert_eq!(theme(&db).as_deref(), Some("midnight"));
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn a_chosen_theme_is_never_overwritten() {
        let (db, path) = temp_db("chosen");
        db.set_setting(THEME_KEY, "obsidian").unwrap();
        settle_theme(&db, true);
        assert_eq!(theme(&db).as_deref(), Some("obsidian"));
        settle_theme(&db, false);
        assert_eq!(theme(&db).as_deref(), Some("obsidian"));
        let _ = std::fs::remove_file(path);
    }
}
