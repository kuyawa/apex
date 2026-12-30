//! Built-in gallery of finished APX apps hosted at kuyawa.net/apex.

use std::sync::OnceLock;

use serde::Deserialize;

use crate::app_icon::AppIcon;

#[derive(Debug, Clone)]
pub struct CatalogApp {
    pub slug: String,
    pub app_id: String,
    pub name: String,
    pub version: String,
    pub url: String,
    pub icon: Option<AppIcon>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CatalogRecord {
    slug: String,
    app_id: String,
    name: String,
    version: String,
    url: String,
    icon: String,
}

/// The curated list in `gallery/apps.json`, with icons compiled into the host.
pub fn apps() -> &'static [CatalogApp] {
    static APPS: OnceLock<Vec<CatalogApp>> = OnceLock::new();
    APPS.get_or_init(|| {
        let records: Vec<CatalogRecord> =
            serde_json::from_str(include_str!("../../../gallery/apps.json"))
                .expect("gallery/apps.json must be valid");
        records
            .into_iter()
            .map(|record| CatalogApp {
                icon: icon_png(&record.icon).and_then(|bytes| AppIcon::from_png(bytes).ok()),
                slug: record.slug,
                app_id: record.app_id,
                name: record.name,
                version: record.version,
                url: record.url,
            })
            .collect()
    })
}

fn icon_png(icon: &str) -> Option<&'static [u8]> {
    Some(match icon {
        "icons/control-sheet.png" => include_bytes!("../../../gallery/icons/control-sheet.png"),
        "icons/counter.png" => include_bytes!("../../../gallery/icons/counter.png"),
        "icons/expenses.png" => include_bytes!("../../../gallery/icons/expenses.png"),
        "icons/feed-reader.png" => include_bytes!("../../../gallery/icons/feed-reader.png"),
        "icons/gallery.png" => include_bytes!("../../../gallery/icons/gallery.png"),
        "icons/hello.png" => include_bytes!("../../../gallery/icons/hello.png"),
        "icons/messenger.png" => include_bytes!("../../../gallery/icons/messenger.png"),
        "icons/qr-scanner.png" => include_bytes!("../../../gallery/icons/qr-scanner.png"),
        "icons/selfie-booth.png" => include_bytes!("../../../gallery/icons/selfie-booth.png"),
        "icons/tetris.png" => include_bytes!("../../../gallery/icons/tetris.png"),
        "icons/theme-lab.png" => include_bytes!("../../../gallery/icons/theme-lab.png"),
        "icons/tic-tac-toe.png" => include_bytes!("../../../gallery/icons/tic-tac-toe.png"),
        "icons/todo.png" => include_bytes!("../../../gallery/icons/todo.png"),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    #[test]
    fn catalog_matches_the_v2_manifests_and_has_icons() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join("apps/v2");
        let mut expected: Vec<String> = std::fs::read_dir(&root)
            .unwrap()
            .filter_map(|entry| entry.ok())
            .filter(|entry| entry.path().join("source/manifest.json").is_file())
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .collect();
        expected.sort();
        let mut actual: Vec<String> = apps().iter().map(|app| app.slug.clone()).collect();
        actual.sort();
        assert_eq!(actual, expected);

        for app in apps() {
            let manifest: serde_json::Value = serde_json::from_slice(
                &std::fs::read(root.join(&app.slug).join("source/manifest.json")).unwrap(),
            )
            .unwrap();
            assert_eq!(app.app_id, manifest["id"].as_str().unwrap());
            assert_eq!(app.name, manifest["name"].as_str().unwrap());
            assert_eq!(app.version, manifest["version"].as_str().unwrap());
            assert_eq!(app.url, format!("app://kuyawa.net/apex/{}.apx", app.slug));
            assert!(app.icon.is_some(), "icon for {}", app.slug);
        }
    }
}
