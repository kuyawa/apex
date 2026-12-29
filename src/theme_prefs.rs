use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::PathBuf;

use anyhow::{Context, Result};

fn store_path() -> Option<PathBuf> {
    if let Some(path) = env::var_os("APEX_THEME_PREFS") {
        return Some(PathBuf::from(path));
    }
    let root = if cfg!(target_os = "macos") {
        env::var_os("HOME").map(|home| PathBuf::from(home).join("Library/Application Support/APEX"))
    } else if cfg!(target_os = "windows") {
        env::var_os("APPDATA").map(|app_data| PathBuf::from(app_data).join("APEX"))
    } else {
        env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share")))
            .map(|base| base.join("APEX"))
    }?;
    Some(root.join("theme-preferences.json"))
}

fn high_contrast_path() -> Option<PathBuf> {
    store_path().map(|path| path.with_file_name("high-contrast.txt"))
}

pub fn load_high_contrast() -> bool {
    high_contrast_path()
        .and_then(|path| fs::read_to_string(path).ok())
        .is_some_and(|value| value.trim() == "on")
}

pub fn save_high_contrast(enabled: bool) -> Result<()> {
    let Some(path) = high_contrast_path() else {
        return Ok(());
    };
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("creating theme preference directory {}", parent.display()))?;
    }
    fs::write(&path, if enabled { "on\n" } else { "off\n" })
        .with_context(|| format!("writing {}", path.display()))
}

fn parse_preferences(data: &[u8]) -> HashMap<String, String> {
    serde_json::from_slice::<HashMap<String, String>>(data)
        .unwrap_or_default()
        .into_iter()
        .filter(|(_, preference)| matches!(preference.as_str(), "light" | "dark" | "system"))
        .collect()
}

pub fn load() -> HashMap<String, String> {
    let Some(path) = store_path() else {
        return HashMap::new();
    };
    fs::read(path)
        .map(|data| parse_preferences(&data))
        .unwrap_or_default()
}

pub fn save(preferences: &HashMap<String, String>) -> Result<()> {
    let Some(path) = store_path() else {
        return Ok(());
    };
    if preferences.is_empty() {
        match fs::remove_file(&path) {
            Ok(()) => return Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(error) => {
                return Err(error).with_context(|| format!("removing {}", path.display()));
            }
        }
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("creating theme preference directory {}", parent.display()))?;
    }
    let mut json =
        serde_json::to_string_pretty(preferences).context("serializing theme preferences")?;
    json.push('\n');
    fs::write(&path, json).with_context(|| format!("writing {}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_light_dark_and_explicit_system_entries_survive_a_load() {
        let parsed = parse_preferences(
            br#"{"net.kuyawa.todo":"light","net.kuyawa.counter":"dark","other":"system","bad":"blue"}"#,
        );
        assert_eq!(parsed.len(), 3);
        assert_eq!(
            parsed.get("net.kuyawa.todo").map(String::as_str),
            Some("light")
        );
        assert_eq!(
            parsed.get("net.kuyawa.counter").map(String::as_str),
            Some("dark")
        );
        assert_eq!(parsed.get("other").map(String::as_str), Some("system"));
    }

    #[test]
    fn high_contrast_round_trips_through_its_override_path() {
        let path = std::env::temp_dir().join(format!(
            "apex-high-contrast-{}-{}.txt",
            std::process::id(),
            std::thread::current().name().unwrap_or("test")
        ));
        // This test is the only one that sets the override.
        unsafe {
            std::env::set_var("APEX_THEME_PREFS", &path);
        }
        assert!(!load_high_contrast());
        save_high_contrast(true).unwrap();
        assert!(load_high_contrast());
        save_high_contrast(false).unwrap();
        assert!(!load_high_contrast());
        let actual = path.with_file_name("high-contrast.txt");
        let _ = fs::remove_file(actual);
        unsafe {
            std::env::remove_var("APEX_THEME_PREFS");
        }
    }
}
