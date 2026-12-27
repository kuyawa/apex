use std::path::{Component, Path};

use anyhow::{Context, Result, bail};
use serde::Deserialize;

pub const SCHEMA_0: &str = "apx-proto-0";
pub const SCHEMA_1: &str = "apx-proto-1";

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub schema: String,
    pub id: String,
    pub name: String,
    pub version: String,
    pub window: WindowSpec,
    pub entry: Entry,
    #[serde(default)]
    pub permissions: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WindowSpec {
    pub title: String,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub layout: String,
    pub format: String,
    #[serde(default)]
    pub script: Option<String>,
}

impl Manifest {
    pub fn parse(bytes: &[u8]) -> Result<Self> {
        let manifest: Manifest =
            serde_json::from_slice(bytes).context("manifest.json is not valid manifest JSON")?;
        manifest.validate()?;
        Ok(manifest)
    }

    fn validate(&self) -> Result<()> {
        if !matches!(self.schema.as_str(), SCHEMA_0 | SCHEMA_1) {
            bail!(
                "unsupported manifest schema `{}`; expected `{SCHEMA_0}` or `{SCHEMA_1}`",
                self.schema
            );
        }
        if self.id.is_empty()
            || self.id.len() > 128
            || !self
                .id
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
        {
            bail!("manifest id must be 1-128 ASCII letters, digits, `.`, `_`, or `-`");
        }
        if self.name.trim().is_empty() || self.name.chars().count() > 200 {
            bail!("manifest name must be 1-200 characters");
        }
        if self.version.trim().is_empty() || self.version.chars().count() > 64 {
            bail!("manifest version must be 1-64 characters");
        }
        if self.window.title.trim().is_empty() || self.window.title.chars().count() > 200 {
            bail!("window title must be 1-200 characters");
        }
        if !(160..=7680).contains(&self.window.width) || !(120..=4320).contains(&self.window.height)
        {
            bail!("window size is outside the prototype limit of 160x120 to 7680x4320");
        }
        validate_relative_path(&self.entry.layout)?;
        validate_relative_path(&self.entry.format)?;
        if let Some(script) = &self.entry.script {
            validate_relative_path(script)?;
            if self.schema == SCHEMA_0 {
                bail!("`entry.script` requires manifest schema `{SCHEMA_1}`");
            }
        }
        if !self.permissions.is_empty() {
            bail!(
                "prototype 0 does not implement capability enforcement and refuses apps that request permissions: {:?}",
                self.permissions
            );
        }
        Ok(())
    }
}

/// A package file name must be a relative forward-slash path with no traversal.
pub fn validate_relative_path(value: &str) -> Result<()> {
    if value.is_empty() {
        bail!("package path is empty");
    }
    if value.starts_with('/') || value.contains('\\') {
        bail!("package path must be relative and use forward slashes: {value:?}");
    }
    for component in Path::new(value).components() {
        if !matches!(component, Component::Normal(_)) {
            bail!("package path may not contain `.`, `..`, or a root: {value:?}");
        }
    }
    Ok(())
}
