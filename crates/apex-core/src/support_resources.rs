use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::Path;
use std::sync::{Mutex, OnceLock};

use anyhow::{Context, Result, bail};

static RESOURCES: OnceLock<Mutex<HashMap<String, String>>> = OnceLock::new();

fn store() -> &'static Mutex<HashMap<String, String>> {
    RESOURCES.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Install the app's bundled support images into an app-scoped temporary
/// directory. Only files under `support/` with image extensions reach here.
pub fn install(app_id: &str, images: &[(String, Vec<u8>)]) -> Result<()> {
    if !app_id
        .chars()
        .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '-' | '_'))
    {
        bail!("invalid app id for support-resource storage");
    }
    let root = env::temp_dir().join("apex-support").join(app_id);
    fs::create_dir_all(&root)
        .with_context(|| format!("creating support cache {}", root.display()))?;
    let mut paths = HashMap::new();
    for (name, data) in images {
        let relative = name
            .strip_prefix("support/")
            .with_context(|| format!("support image `{name}` must be under support/"))?;
        crate::manifest::validate_relative_path(relative)?;
        let target = root.join(relative);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).with_context(|| format!("creating {}", parent.display()))?;
        }
        fs::write(&target, data).with_context(|| format!("writing {}", target.display()))?;
        paths.insert(name.clone(), target.to_string_lossy().into_owned());
    }
    *store()
        .lock()
        .map_err(|_| anyhow::anyhow!("support-resource lock poisoned"))? = paths;
    Ok(())
}

/// Sorted relative names for the current app's bundled support images.
pub fn names() -> Vec<String> {
    let mut names = store()
        .lock()
        .map(|paths| paths.keys().cloned().collect::<Vec<_>>())
        .unwrap_or_default();
    names.sort();
    names
}

/// The filesystem path of a specific installed support image.
pub fn path(name: &str) -> Option<String> {
    store()
        .lock()
        .ok()
        .and_then(|paths| paths.get(name).cloned())
}

/// File-name labels in the same order as `names()`.
pub fn labels() -> Vec<String> {
    names()
        .into_iter()
        .map(|name| {
            Path::new(&name)
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or(&name)
                .to_owned()
        })
        .collect()
}
