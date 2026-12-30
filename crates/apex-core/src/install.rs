use std::env;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::apx::LoadedApp;

const RECORD_SCHEMA: &str = "apx-install-prototype-1";
const RECORD_FILE: &str = "install.json";
const ICON_FILE: &str = "icon.png";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InstallRecord {
    pub schema: String,
    pub id: String,
    pub name: String,
    pub version: String,
    pub source: String,
    pub package_file: String,
    pub sha256: String,
    pub installed_at: u64,
    pub permissions: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct InstalledApp {
    pub record: InstallRecord,
    pub directory: PathBuf,
    pub package: PathBuf,
}

/// The per-user macOS Applications folder, not the shared `/Applications`.
/// `APEX_INSTALL_ROOT` is a testing hook and overrides the exact APEX root.
pub fn default_install_root() -> Option<PathBuf> {
    if let Some(root) = env::var_os("APEX_INSTALL_ROOT") {
        return Some(PathBuf::from(root));
    }
    if cfg!(target_os = "macos") {
        env::var_os("HOME").map(|home| PathBuf::from(home).join("Applications/APEX"))
    } else if cfg!(target_os = "windows") {
        env::var_os("LOCALAPPDATA").map(|base| PathBuf::from(base).join("APEX/Applications"))
    } else {
        env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share/APEX/Applications"))
    }
}

pub fn install(app: &LoadedApp, source_label: &str) -> Result<InstalledApp> {
    let root = default_install_root().context("could not determine the APEX install folder")?;
    install_at(app, source_label, &root)
}

pub fn install_at(
    app: &LoadedApp,
    source_label: &str,
    install_root: &Path,
) -> Result<InstalledApp> {
    validate_id(&app.manifest.id)?;
    let metadata = fs::metadata(&app.source)
        .with_context(|| format!("could not read {}", app.source.display()))?;
    if !metadata.is_file() {
        bail!(
            "Install needs a packaged .apx file, not a source directory: {}",
            app.source.display()
        );
    }

    let bytes = fs::read(&app.source)
        .with_context(|| format!("could not read {}", app.source.display()))?;
    let sha256 = Sha256::digest(&bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    let package_file = package_file_name(app);
    let directory = install_root.join(&app.manifest.id);
    fs::create_dir_all(&directory)
        .with_context(|| format!("could not create {}", directory.display()))?;

    let package = directory.join(&package_file);
    write_atomic(&package, &bytes)
        .with_context(|| format!("could not install {}", package.display()))?;

    let record = InstallRecord {
        schema: RECORD_SCHEMA.to_owned(),
        id: app.manifest.id.clone(),
        name: app.manifest.name.clone(),
        version: app.manifest.version.clone(),
        source: source_label.to_owned(),
        package_file,
        sha256,
        installed_at: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs(),
        permissions: app.manifest.permissions.clone(),
    };
    let mut json =
        serde_json::to_string_pretty(&record).context("serializing the install record")?;
    json.push('\n');
    write_atomic(&directory.join(RECORD_FILE), json.as_bytes())
        .context("could not save the install record")?;

    Ok(InstalledApp {
        record,
        directory,
        package,
    })
}

pub fn installed_path(app_id: &str) -> Option<PathBuf> {
    if validate_id(app_id).is_err() {
        return None;
    }
    let root = default_install_root()?;
    let directory = root.join(app_id);
    let record: InstallRecord =
        serde_json::from_slice(&fs::read(directory.join(RECORD_FILE)).ok()?).ok()?;
    if record.id != app_id {
        return None;
    }
    let filename = Path::new(&record.package_file);
    if filename.components().count() != 1
        || !matches!(filename.components().next(), Some(Component::Normal(_)))
    {
        return None;
    }
    let package = directory.join(filename);
    package.is_file().then_some(package)
}

pub type FileIconInstaller = fn(&Path, &Path) -> Result<()>;

static FILE_ICON_INSTALLER: std::sync::OnceLock<FileIconInstaller> = std::sync::OnceLock::new();

/// Registers the host's native file-icon support. The shared installer writes
/// the icon file; the host decides how to attach it to a file or folder.
pub fn register_file_icon_installer(installer: FileIconInstaller) {
    let _ = FILE_ICON_INSTALLER.set(installer);
}

/// Save the manifest PNG beside the installed package and let the host's file
/// manager show it on both the app folder and the `.apx` file. The icon is
/// presentation only; a host without a registered icon installer still installs.
pub fn apply_finder_icon(installed: &InstalledApp, app: &LoadedApp) -> Result<()> {
    let Some(icon) = &app.icon else {
        return Ok(());
    };
    let icon_path = installed.directory.join(ICON_FILE);
    fs::write(&icon_path, icon.png())
        .with_context(|| format!("could not save {}", icon_path.display()))?;
    if let Some(installer) = FILE_ICON_INSTALLER.get() {
        installer(&icon_path, &installed.package)?;
        installer(&icon_path, &installed.directory)?;
    }
    Ok(())
}

fn validate_id(id: &str) -> Result<()> {
    let mut components = Path::new(id).components();
    let valid = matches!(components.next(), Some(Component::Normal(_)))
        && components.next().is_none()
        && !id.contains(['/', '\\']);
    ensure!(valid, "app id is not safe as an install directory: {id:?}");
    Ok(())
}

fn package_file_name(app: &LoadedApp) -> String {
    let replacement = |c: char| {
        if c.is_control() || matches!(c, '/' | '\\' | ':') {
            '_'
        } else {
            c
        }
    };
    let mut base: String = app.manifest.name.chars().map(replacement).collect();
    base = base.trim().trim_end_matches('.').trim().to_owned();
    if base.is_empty() || base == "." || base == ".." {
        base = app.manifest.id.clone();
    }
    if base.starts_with('.') {
        base.insert(0, '_');
    }
    while base.len() > 120 {
        base.pop();
    }
    format!("{base}.apx")
}

fn write_atomic(path: &Path, bytes: &[u8]) -> Result<()> {
    let parent = path
        .parent()
        .context("install target has no parent directory")?;
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .context("install target has no usable file name")?;
    let temporary = parent.join(format!(".{name}.{}.tmp", std::process::id()));
    let result = (|| -> Result<()> {
        fs::write(&temporary, bytes).with_context(|| format!("writing {}", temporary.display()))?;
        fs::rename(&temporary, path).with_context(|| format!("replacing {}", path.display()))?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn load_hello() -> LoadedApp {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join("apps/v2/hello/hello.apx");
        crate::apx::load_path(&path).unwrap()
    }

    struct TempRoot(PathBuf);
    impl TempRoot {
        fn new(name: &str) -> Self {
            let path = env::temp_dir().join(format!(
                "apex-install-test-{name}-{}-{}",
                std::process::id(),
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap()
                    .as_nanos()
            ));
            Self(path)
        }
    }
    impl Drop for TempRoot {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn install_copies_the_exact_package_and_records_its_hash() {
        let root = TempRoot::new("record");
        let app = load_hello();
        let installed = install_at(&app, "https://kuyawa.net/apex/hello.apx", &root.0).unwrap();
        assert_eq!(installed.package, root.0.join("net.kuyawa.hello/Hello.apx"));
        assert_eq!(
            fs::read(&installed.package).unwrap(),
            fs::read(&app.source).unwrap()
        );
        assert_eq!(installed.record.id, "net.kuyawa.hello");
        assert_eq!(installed.record.version, "0.2.0");
        let record: InstallRecord = serde_json::from_slice(
            &fs::read(root.0.join("net.kuyawa.hello/install.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(record.sha256.len(), 64);
        assert!(record.permissions.is_empty());
    }

    #[test]
    fn source_directory_is_not_installable() {
        let root = TempRoot::new("directory");
        let source = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join("apps/v2/hello/source");
        let app = crate::apx::load_path(&source).unwrap();
        let error = install_at(&app, "local source directory", &root.0).unwrap_err();
        assert!(error.to_string().contains("packaged .apx file"));
    }
}
