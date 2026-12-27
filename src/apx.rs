use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use zip::ZipArchive;

use crate::apf::{self, Formats};
use crate::apl::{self, LayoutNode};
use crate::manifest::{self, Manifest};

pub const MAX_MANIFEST_BYTES: u64 = 64 * 1024;
pub const MAX_TEXT_BYTES: u64 = 1024 * 1024;

#[derive(Debug, Clone)]
pub struct LoadedApp {
    pub manifest: Manifest,
    pub layout: LayoutNode,
    pub formats: Formats,
    pub source: PathBuf,
}

/// Load a prototype APX.
///
/// A path may point to either:
/// - a zip APX archive (the shipping-like form), or
/// - a source directory containing `manifest.json` and its referenced files.
pub fn load_path(path: &Path) -> Result<LoadedApp> {
    let source = fs::canonicalize(path)
        .with_context(|| format!("could not find app package {}", path.display()))?;

    let manifest_bytes = read_package_file(&source, "manifest.json", MAX_MANIFEST_BYTES)
        .context("reading manifest.json")?;
    let manifest = Manifest::parse(&manifest_bytes)?;

    let layout_bytes = read_package_file(&source, &manifest.entry.layout, MAX_TEXT_BYTES)
        .with_context(|| format!("reading {}", manifest.entry.layout))?;
    let format_bytes = read_package_file(&source, &manifest.entry.format, MAX_TEXT_BYTES)
        .with_context(|| format!("reading {}", manifest.entry.format))?;

    let layout_text = std::str::from_utf8(&layout_bytes)
        .with_context(|| format!("{} is not valid UTF-8", manifest.entry.layout))?;
    let format_text = std::str::from_utf8(&format_bytes)
        .with_context(|| format!("{} is not valid UTF-8", manifest.entry.format))?;

    let layout =
        apl::parse(layout_text).with_context(|| format!("parsing {}", manifest.entry.layout))?;
    let formats =
        apf::parse(format_text).with_context(|| format!("parsing {}", manifest.entry.format))?;

    for name in layout.referenced_formats() {
        if !formats.contains(name) {
            bail!("layout references undefined format `{name}`");
        }
    }

    Ok(LoadedApp {
        manifest,
        layout,
        formats,
        source,
    })
}

fn read_package_file(root: &Path, name: &str, limit: u64) -> Result<Vec<u8>> {
    manifest::validate_relative_path(name)?;
    if root.is_dir() {
        read_dir_file(root, name, limit)
    } else {
        read_zip_file(root, name, limit)
    }
}

fn read_dir_file(root: &Path, name: &str, limit: u64) -> Result<Vec<u8>> {
    let path = root.join(name);
    let metadata =
        fs::metadata(&path).with_context(|| format!("missing `{name}` in {}", root.display()))?;
    if !metadata.is_file() {
        bail!("`{name}` is not a regular file");
    }
    if metadata.len() > limit {
        bail!("`{name}` is larger than the prototype limit of {limit} bytes");
    }
    fs::read(&path).with_context(|| format!("reading {}", path.display()))
}

fn read_zip_file(path: &Path, name: &str, limit: u64) -> Result<Vec<u8>> {
    let file = File::open(path).with_context(|| format!("opening {}", path.display()))?;
    let mut archive = ZipArchive::new(file)
        .with_context(|| format!("{} is not a zip APX archive", path.display()))?;
    let entry = archive
        .by_name(name)
        .with_context(|| format!("missing `{name}` in {}", path.display()))?;
    if entry.size() > limit {
        bail!("`{name}` is larger than the prototype limit of {limit} bytes");
    }

    let mut data = Vec::new();
    let mut limited = entry.take(limit + 1);
    limited
        .read_to_end(&mut data)
        .with_context(|| format!("reading `{name}` from {}", path.display()))?;
    if data.len() as u64 > limit {
        bail!("`{name}` exceeds the prototype limit of {limit} bytes");
    }
    Ok(data)
}
