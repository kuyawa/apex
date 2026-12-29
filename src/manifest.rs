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
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default)]
    pub modules: Vec<ModuleSpec>,
    #[serde(default, rename = "themeHint")]
    pub theme_hint: Option<ThemeHint>,
    #[serde(default, rename = "themeLibrary")]
    pub theme_library: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeHint {
    Light,
    Dark,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModuleSpec {
    pub name: String,
    pub version: String,
    pub entry: String,
    #[serde(default)]
    pub capabilities: Vec<String>,
    pub exports: Vec<String>,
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
        if let Some(icon) = &self.icon {
            validate_relative_path(icon)?;
        }
        crate::capabilities::validate_manifest(&self.permissions)?;
        if !self.modules.is_empty() && self.schema == SCHEMA_0 {
            bail!("`modules` requires manifest schema `{SCHEMA_1}`");
        }
        if self.theme_hint.is_some() && self.schema == SCHEMA_0 {
            bail!("`themeHint` requires manifest schema `{SCHEMA_1}`");
        }
        if let Some(library) = &self.theme_library {
            if self.schema == SCHEMA_0 {
                bail!("`themeLibrary` requires manifest schema `{SCHEMA_1}`");
            }
            if crate::theme_libraries::get(library).is_none() {
                bail!("unknown themeLibrary `{library}`");
            }
        }
        let mut module_names = std::collections::HashSet::new();
        for module in &self.modules {
            if module.name.is_empty()
                || module.name.len() > 64
                || !module
                    .name
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
            {
                bail!("module name must be 1-64 letters, digits, `.`, `_` or `-`");
            }
            if !module_names.insert(module.name.as_str()) {
                bail!("duplicate module `{}`", module.name);
            }
            if module.version.trim().is_empty() || module.version.chars().count() > 64 {
                bail!("module `{}` has an invalid version", module.name);
            }
            validate_relative_path(&module.entry)?;
            crate::capabilities::validate_manifest(&module.capabilities)?;
            for capability in &module.capabilities {
                if !self.permissions.contains(capability) {
                    bail!(
                        "module `{}` requests capability `{capability}` that the app does not declare",
                        module.name
                    );
                }
            }
            if module.exports.is_empty() {
                bail!("module `{}` exports no functions", module.name);
            }
            let mut exports = std::collections::HashSet::new();
            for export in &module.exports {
                if export.is_empty()
                    || export.len() > 128
                    || !export
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || c == '_')
                {
                    bail!(
                        "module `{}` has an invalid export name `{export}`",
                        module.name
                    );
                }
                if !exports.insert(export.as_str()) {
                    bail!("module `{}` exports `{export}` more than once", module.name);
                }
            }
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

#[cfg(test)]
mod tests {
    use super::*;

    fn manifest(theme_hint: &str) -> Vec<u8> {
        format!(
            r#"{{
                "schema":"apx-proto-1",
                "id":"net.kuyawa.test",
                "name":"Theme Hint Test",
                "version":"0.1.0",
                "window":{{"title":"Theme Hint Test","width":640,"height":480}},
                "entry":{{"layout":"layout.apl","format":"format.apf"}},
                "themeHint":{theme_hint}
            }}"#
        )
        .into_bytes()
    }

    #[test]
    fn theme_hint_accepts_light_and_dark_only() {
        assert_eq!(
            Manifest::parse(&manifest("\"light\"")).unwrap().theme_hint,
            Some(ThemeHint::Light)
        );
        assert_eq!(
            Manifest::parse(&manifest("\"dark\"")).unwrap().theme_hint,
            Some(ThemeHint::Dark)
        );

        assert!(Manifest::parse(&manifest("\"high-contrast\"")).is_err());
        assert_eq!(Manifest::parse(&manifest("null")).unwrap().theme_hint, None);
    }
}
