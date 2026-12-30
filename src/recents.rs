use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::app_icon::AppIcon;
use crate::apx::LoadedApp;

pub const MAX_RECENTS: usize = 6;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecentApp {
    pub source: PathBuf,
    pub app_id: String,
    pub name: String,
    pub version: String,
    pub opened_at: u64,
    pub icon_file: Option<PathBuf>,
    #[serde(skip)]
    pub icon: Option<AppIcon>,
}

fn data_root() -> Option<PathBuf> {
    if let Some(path) = env::var_os("APEX_RECENTS_DIR") {
        return Some(PathBuf::from(path));
    }
    if cfg!(target_os = "macos") {
        env::var_os("HOME").map(|home| PathBuf::from(home).join("Library/Application Support/APEX"))
    } else if cfg!(target_os = "windows") {
        env::var_os("APPDATA").map(|app_data| PathBuf::from(app_data).join("APEX"))
    } else {
        env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share")))
            .map(|base| base.join("APEX"))
    }
}

fn store_path() -> Option<PathBuf> {
    data_root().map(|root| root.join("recent-apps.json"))
}

fn icon_dir() -> Option<PathBuf> {
    data_root().map(|root| root.join("recent-icons"))
}

fn icon_filename(app_id: &str) -> String {
    let mut name: String = app_id
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || matches!(character, '.' | '-' | '_') {
                character
            } else {
                '_'
            }
        })
        .collect();
    name.push_str(".png");
    name
}

fn load_icon(path: &Path) -> Option<AppIcon> {
    fs::read(path)
        .ok()
        .and_then(|bytes| AppIcon::from_png(&bytes).ok())
}

pub fn load() -> Vec<RecentApp> {
    let Some(path) = store_path() else {
        return Vec::new();
    };
    let data = match fs::read(&path) {
        Ok(data) => data,
        Err(_) => return Vec::new(),
    };
    let mut entries: Vec<RecentApp> = serde_json::from_slice(&data).unwrap_or_default();
    entries.retain(|entry| entry.source.is_file());
    entries.truncate(MAX_RECENTS);
    for entry in &mut entries {
        entry.icon = entry.icon_file.as_deref().and_then(load_icon);
    }
    entries
}

fn save(entries: &[RecentApp]) -> Result<()> {
    let Some(path) = store_path() else {
        return Ok(());
    };
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("creating recents directory {}", parent.display()))?;
    }
    let mut json =
        serde_json::to_string_pretty(entries).context("serializing recent apps as JSON")?;
    json.push('\n');
    fs::write(&path, json).with_context(|| format!("writing {}", path.display()))
}

fn upsert_recent(entries: Vec<RecentApp>, entry: RecentApp) -> Vec<RecentApp> {
    let app_id = entry.app_id.clone();
    let mut next: Vec<RecentApp> = entries
        .into_iter()
        .filter(|existing| existing.app_id != app_id)
        .collect();
    next.insert(0, entry);
    next.truncate(MAX_RECENTS);
    next
}

pub fn remember(app: &LoadedApp, source: &Path) -> Result<Vec<RecentApp>> {
    let mut entries = load();
    let previous_icon = entries
        .iter()
        .find(|entry| entry.app_id == app.manifest.id)
        .and_then(|entry| entry.icon_file.clone());
    let icon_file = if let Some(icon) = &app.icon {
        let saved = icon_dir().map(|dir| dir.join(icon_filename(&app.manifest.id)));
        match saved {
            Some(path) => {
                if let Some(parent) = path.parent() {
                    fs::create_dir_all(parent)?;
                }
                fs::write(&path, icon.png())
                    .with_context(|| format!("writing recent icon {}", path.display()))?;
                Some(path)
            }
            None => None,
        }
    } else {
        previous_icon
    };
    let opened_at = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let entry = RecentApp {
        source: source.to_path_buf(),
        app_id: app.manifest.id.clone(),
        name: app.manifest.name.clone(),
        version: app.manifest.version.clone(),
        opened_at,
        icon_file,
        icon: app.icon.clone(),
    };
    entries = upsert_recent(entries, entry);
    save(&entries)?;
    Ok(entries)
}

pub fn clear(entries: &[RecentApp]) -> Result<()> {
    for entry in entries {
        if let Some(path) = &entry.icon_file {
            let _ = fs::remove_file(path);
        }
    }
    if let Some(path) = store_path() {
        match fs::remove_file(&path) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => {
                return Err(error).with_context(|| format!("removing {}", path.display()));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(app_id: &str) -> RecentApp {
        RecentApp {
            source: PathBuf::from(format!("/tmp/{app_id}.apx")),
            app_id: app_id.to_owned(),
            name: "App".to_owned(),
            version: "0.2.0".to_owned(),
            opened_at: 0,
            icon_file: None,
            icon: None,
        }
    }

    #[test]
    fn recents_are_newest_first_deduped_and_capped() {
        let entries = upsert_recent(vec![entry("a"), entry("b")], entry("a"));
        assert_eq!(
            entries
                .iter()
                .map(|entry| entry.app_id.as_str())
                .collect::<Vec<_>>(),
            ["a", "b"]
        );

        let mut entries = Vec::new();
        for index in 0..MAX_RECENTS + 2 {
            entries = upsert_recent(entries, entry(&format!("app-{index}")));
        }
        assert_eq!(entries.len(), MAX_RECENTS);
        assert_eq!(entries.first().unwrap().app_id, "app-7");
    }

    #[test]
    fn recents_json_ignores_the_ephemeral_icon_field() {
        let encoded = serde_json::to_string(&entry("a")).unwrap();
        assert!(!encoded.contains("icon\":"));
        let decoded: RecentApp = serde_json::from_str(&encoded).unwrap();
        assert!(decoded.icon.is_none());
        assert_eq!(decoded.app_id, "a");
    }
}
