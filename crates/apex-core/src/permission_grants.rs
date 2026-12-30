//! Host-owned remembered App Review decisions.
//!
//! A record is scoped to one app id and is valid only for the exact manifest
//! version and package SHA-256 the user approved. Changing either value brings
//! the review back. Denied permissions are remembered too (their absence from
//! `granted`), so repeating an open does not silently grant more.

use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct PermissionGrants {
    records: HashMap<String, GrantRecord>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct GrantRecord {
    version: String,
    sha256: String,
    granted: Vec<String>,
}

fn store_path() -> Option<PathBuf> {
    if let Some(path) = env::var_os("APEX_PERMISSION_GRANTS") {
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
    Some(root.join("permission-grants.json"))
}

impl PermissionGrants {
    /// Returns the saved true/false choice vector for the current package only.
    pub fn choices_for(
        &self,
        app_id: &str,
        version: &str,
        sha256: &str,
        permissions: &[String],
    ) -> Option<Vec<bool>> {
        let record = self.records.get(app_id)?;
        if record.version != version || record.sha256 != sha256 {
            return None;
        }
        Some(
            permissions
                .iter()
                .map(|permission| record.granted.contains(permission))
                .collect(),
        )
    }

    /// Replaces the prior decision for an app with the just-approved package.
    pub fn remember(
        &mut self,
        app_id: &str,
        version: &str,
        sha256: &str,
        permissions: &[String],
        choices: &[bool],
    ) {
        let granted = permissions
            .iter()
            .zip(choices)
            .filter(|(_, granted)| **granted)
            .map(|(permission, _)| permission.clone())
            .collect();
        self.records.insert(
            app_id.to_owned(),
            GrantRecord {
                version: version.to_owned(),
                sha256: sha256.to_owned(),
                granted,
            },
        );
    }
}

fn load_from(path: &Path) -> PermissionGrants {
    fs::read(path)
        .ok()
        .and_then(|data| serde_json::from_slice(&data).ok())
        .unwrap_or_default()
}

pub fn load() -> PermissionGrants {
    store_path()
        .map(|path| load_from(&path))
        .unwrap_or_default()
}

fn save_to(grants: &PermissionGrants, path: &Path) -> Result<()> {
    if grants.records.is_empty() {
        match fs::remove_file(path) {
            Ok(()) => return Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(error) => {
                return Err(error).with_context(|| format!("removing {}", path.display()));
            }
        }
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("creating permission grant directory {}", parent.display()))?;
    }
    let mut json = serde_json::to_string_pretty(grants).context("serializing permission grants")?;
    json.push('\n');
    fs::write(path, json).with_context(|| format!("writing {}", path.display()))
}

pub fn save(grants: &PermissionGrants) -> Result<()> {
    store_path()
        .map(|path| save_to(grants, &path))
        .unwrap_or(Ok(()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn perms() -> Vec<String> {
        vec!["file-picker".to_owned(), "storage".to_owned()]
    }

    #[test]
    fn unchanged_package_reuses_each_choice_including_denied_ones() {
        let mut grants = PermissionGrants::default();
        grants.remember("net.example.app", "1.0.0", "abc", &perms(), &[true, false]);
        assert_eq!(
            grants.choices_for("net.example.app", "1.0.0", "abc", &perms()),
            Some(vec![true, false])
        );
        assert_eq!(
            grants.choices_for("net.example.app", "1.0.0", "changed", &perms()),
            None
        );
        assert_eq!(
            grants.choices_for("net.example.app", "1.0.1", "abc", &perms()),
            None
        );
    }

    #[test]
    fn grants_round_trip_through_its_file() {
        let path = std::env::temp_dir().join(format!(
            "apex-permission-grants-{}-{}.json",
            std::process::id(),
            std::thread::current().name().unwrap_or("test")
        ));
        let mut grants = PermissionGrants::default();
        grants.remember("net.example.app", "1.0.0", "abc", &perms(), &[true, false]);
        save_to(&grants, &path).unwrap();
        let loaded = load_from(&path);
        assert_eq!(
            loaded.choices_for("net.example.app", "1.0.0", "abc", &perms()),
            Some(vec![true, false])
        );
        let _ = fs::remove_file(path);
    }
}
