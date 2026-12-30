use std::collections::HashMap;
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use sha2::{Digest, Sha256};
use zip::ZipArchive;

use crate::apf::{self, Formats};
use crate::apl::{self, LayoutKind, LayoutNode};
use crate::app_icon::{AppIcon, MAX_ICON_BYTES};
use crate::manifest::{self, Manifest};
use crate::script::{Function, Runtime, Script, Value};

pub const MAX_MANIFEST_BYTES: u64 = 64 * 1024;
pub const MAX_TEXT_BYTES: u64 = 1024 * 1024;
const MAX_SUPPORT_IMAGES: usize = 16;
const MAX_SUPPORT_IMAGE_BYTES: u64 = 2 * 1024 * 1024;

#[derive(Debug, Clone)]
pub struct LoadedApp {
    pub manifest: Manifest,
    pub layout: LayoutNode,
    pub formats: Formats,
    pub runtime: Runtime,
    pub source: PathBuf,
    pub icon: Option<AppIcon>,
    /// SHA-256 of the complete APX archive, or of every file in a source folder.
    pub fingerprint: String,
}

/// Load a prototype APX.
///
/// A path may point to either:
/// - a zip APX archive (the shipping-like form), or
/// - a source directory containing `manifest.json` and its referenced files.
pub fn load_path(path: &Path) -> Result<LoadedApp> {
    let source = fs::canonicalize(path)
        .with_context(|| format!("could not find app package {}", path.display()))?;
    let fingerprint = package_fingerprint(&source)?;

    let manifest_bytes = read_package_file(&source, "manifest.json", MAX_MANIFEST_BYTES)
        .context("reading manifest.json")?;
    let manifest = Manifest::parse(&manifest_bytes)?;
    let icon = match &manifest.icon {
        Some(path) => {
            let bytes = read_package_file(&source, path, MAX_ICON_BYTES)
                .with_context(|| format!("reading app icon `{path}`"))?;
            Some(AppIcon::from_png(&bytes).with_context(|| format!("invalid app icon `{path}`"))?)
        }
        None => None,
    };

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
    let mut formats =
        apf::parse(format_text).with_context(|| format!("parsing {}", manifest.entry.format))?;
    if let Some(library) = &manifest.theme_library {
        formats
            .apply_shared_theme(library)
            .with_context(|| format!("applying themeLibrary `{library}`"))?;
    }

    let mut script = match &manifest.entry.script {
        Some(path) => {
            let script_bytes = read_package_file(&source, path, MAX_TEXT_BYTES)
                .with_context(|| format!("reading {path}"))?;
            let script_text = std::str::from_utf8(&script_bytes)
                .with_context(|| format!("{path} is not valid UTF-8"))?;
            Some(Script::parse(script_text).with_context(|| format!("parsing {path}"))?)
        }
        None => None,
    };
    if let Some(script) = &mut script {
        resolve_module_imports(&manifest, &source, script)?;
    }
    let support_images = read_support_images(&source, &manifest.id)?;
    crate::support_resources::install(&manifest.id, &support_images)?;
    let runtime = Runtime::from_script(script.as_ref()).context("initializing app state")?;

    for name in layout.referenced_formats() {
        if !formats.contains(name) {
            bail!("layout references undefined format `{name}`");
        }
    }
    for binding in layout.referenced_bindings() {
        if runtime.value(binding).is_none() {
            bail!("layout binds to unknown state variable `{binding}`");
        }
    }
    for action in layout.referenced_actions() {
        if !runtime.has_action(action) && !crate::view::is_reserved_action(action) {
            let hint = crate::script::apex_suggestion(action)
                .map(|candidate| format!("; did you mean `{candidate}`?"))
                .unwrap_or_default();
            bail!("layout references unknown action `{action}`{hint}");
        }
    }
    validate_binding_types(&layout, &runtime)?;

    Ok(LoadedApp {
        manifest,
        layout,
        formats,
        runtime,
        source,
        icon,
        fingerprint,
    })
}

fn package_fingerprint(source: &Path) -> Result<String> {
    let mut hasher = Sha256::new();
    if source.is_dir() {
        let mut files = Vec::new();
        collect_package_files(source, source, &mut files)?;
        files.sort_by(|a, b| a.0.cmp(&b.0));
        for (relative, path) in files {
            let bytes = fs::read(&path)
                .with_context(|| format!("reading {} for its fingerprint", path.display()))?;
            hasher.update(relative.as_bytes());
            hasher.update([0]);
            hasher.update((bytes.len() as u64).to_le_bytes());
            hasher.update(bytes);
        }
    } else {
        let bytes = fs::read(source)
            .with_context(|| format!("reading {} for its fingerprint", source.display()))?;
        hasher.update(bytes);
    }
    Ok(format!("{:x}", hasher.finalize()))
}

fn collect_package_files(
    root: &Path,
    directory: &Path,
    files: &mut Vec<(String, PathBuf)>,
) -> Result<()> {
    for entry in
        fs::read_dir(directory).with_context(|| format!("reading {}", directory.display()))?
    {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            collect_package_files(root, &path, files)?;
        } else if path.is_file() {
            let relative = path
                .strip_prefix(root)
                .context("package file escaped its source directory")?;
            files.push((relative.to_string_lossy().replace('\\', "/"), path));
        }
    }
    Ok(())
}

fn resolve_module_imports(
    manifest: &manifest::Manifest,
    source: &Path,
    script: &mut Script,
) -> Result<()> {
    let mut imported: HashMap<String, Function> = HashMap::new();
    for import in &script.imports {
        let spec = manifest
            .modules
            .iter()
            .find(|module| &module.name == import)
            .with_context(|| {
                format!("imported module `{import}` is not declared in the manifest")
            })?;
        let bytes = read_package_file(source, &spec.entry, MAX_TEXT_BYTES)
            .with_context(|| format!("reading module `{}`", spec.name))?;
        let text = std::str::from_utf8(&bytes)
            .with_context(|| format!("module `{}` is not valid UTF-8", spec.name))?;
        let module = Script::parse(text)
            .with_context(|| format!("parsing module `{}` from {}", spec.name, spec.entry))?;
        if !module.imports.is_empty() {
            bail!(
                "module `{}` imports another module; nested imports are not supported",
                spec.name
            );
        }
        if !module.init.is_empty() || !module.actions.is_empty() {
            bail!(
                "module `{}` must contain functions only (no state or actions)",
                spec.name
            );
        }
        if module.functions.len() != spec.exports.len() {
            bail!("module `{}` exports must list every function", spec.name);
        }
        for export in &spec.exports {
            let function = module.functions.get(export).with_context(|| {
                format!("module `{}` exports missing function `{export}`", spec.name)
            })?;
            if imported.insert(export.clone(), function.clone()).is_some() {
                bail!("module export `{export}` is defined more than once");
            }
        }
    }
    for (name, function) in imported {
        if script.functions.contains_key(&name) {
            bail!("imported function `{name}` conflicts with an app function");
        }
        script.functions.insert(name, function);
    }
    Ok(())
}

fn validate_binding_types(node: &LayoutNode, runtime: &Runtime) -> Result<()> {
    match node.kind {
        LayoutKind::Scene => {
            if let Some(when) = &node.when
                && !matches!(runtime.value(when), Some(Value::Bool(_)))
            {
                bail!("scene `when` binding `{when}` must be a boolean state variable");
            }
        }
        LayoutKind::DataTable => {
            let headers = node.headers.as_deref().unwrap_or_default();
            let bindings = node.bindings.as_deref().unwrap_or_default();
            let headers: Vec<&str> = headers
                .split('|')
                .map(str::trim)
                .filter(|header| !header.is_empty())
                .collect();
            let bindings: Vec<&str> = bindings
                .split('|')
                .map(str::trim)
                .filter(|binding| !binding.is_empty())
                .collect();
            if headers.len() != bindings.len() || headers.is_empty() {
                bail!("`datatable` headers and bindings must have the same non-zero column count");
            }
            let mut row_count = None;
            for binding in bindings {
                match runtime.value(binding) {
                    Some(Value::List(items))
                        if items.iter().all(|item| matches!(item, Value::Text(_))) =>
                    {
                        if let Some(expected) = row_count
                            && items.len() != expected
                        {
                            bail!("`datatable` column `{binding}` has a different row count");
                        }
                        row_count = Some(items.len());
                    }
                    Some(other) => {
                        bail!(
                            "`datatable` column `{binding}` must be a text list, got {}",
                            other.type_name()
                        );
                    }
                    None => {}
                }
            }
            validate_disabled_mask(node, runtime, row_count)?;
            if let Some(select) = &node.select
                && !matches!(runtime.value(select), Some(Value::Int(_)))
            {
                bail!("datatable selection `{select}` must be an integer state variable");
            }
        }
        LayoutKind::Image => {
            if let Some(binding) = &node.bind
                && !matches!(runtime.value(binding), Some(Value::Text(_)))
            {
                bail!("image binding `{binding}` must be a text state variable");
            }
        }
        LayoutKind::Thumbnails => {
            let binding = node
                .bindings
                .as_deref()
                .unwrap_or_default()
                .split('|')
                .map(str::trim)
                .find(|name| !name.is_empty())
                .unwrap_or_default();
            match runtime.value(binding) {
                Some(Value::List(items))
                    if items.iter().all(|item| matches!(item, Value::Text(_))) => {}
                Some(other) => bail!(
                    "`thumbnails` binding `{binding}` must be a text list, got {}",
                    other.type_name()
                ),
                None => {}
            }
            let item_count = match runtime.value(binding) {
                Some(Value::List(items)) => Some(items.len()),
                _ => None,
            };
            validate_disabled_mask(node, runtime, item_count)?;
            if let Some(select) = &node.select
                && !matches!(runtime.value(select), Some(Value::Int(_)))
            {
                bail!("thumbnails selection `{select}` must be an integer state variable");
            }
        }
        LayoutKind::Button => {
            if let Some(binding) = &node.bind
                && !matches!(runtime.value(binding), Some(Value::Text(_)))
            {
                bail!("button caption binding `{binding}` must be a text state variable");
            }
            if let Some(enabled) = &node.enabled
                && !matches!(runtime.value(enabled), Some(Value::Bool(_)))
            {
                bail!("button enabled binding `{enabled}` must be a boolean state variable");
            }
        }
        LayoutKind::Label => {
            if let Some(binding) = &node.bind {
                match runtime.value(binding) {
                    Some(Value::List(_)) => {
                        bail!(
                            "label binding `{binding}` is a list; labels need a displayable value"
                        );
                    }
                    Some(_) => {}
                    None => {}
                }
            }
        }
        LayoutKind::TextField => {
            if let Some(binding) = &node.bind
                && !matches!(runtime.value(binding), Some(Value::Text(_)))
            {
                bail!("textfield binding `{binding}` must be a text state variable");
            }
            if let Some(binding) = &node.invalid
                && !matches!(runtime.value(binding), Some(Value::Bool(_)))
            {
                bail!("textfield invalid binding `{binding}` must be a boolean state variable");
            }
            if let Some(binding) = &node.helper
                && !matches!(runtime.value(binding), Some(Value::Text(_)))
            {
                bail!("textfield helper binding `{binding}` must be a text state variable");
            }
            if let Some(binding) = &node.warning
                && !matches!(runtime.value(binding), Some(Value::Bool(_)))
            {
                bail!("textfield warning binding `{binding}` must be a boolean state variable");
            }
        }
        LayoutKind::List => {
            if let Some(binding) = &node.bind {
                match runtime.value(binding) {
                    Some(Value::List(items))
                        if items.iter().all(|item| matches!(item, Value::Text(_))) => {}
                    Some(Value::List(_)) => {
                        bail!("list binding `{binding}` must contain only text items");
                    }
                    Some(other) => {
                        bail!(
                            "list binding `{binding}` must be a list, got {}",
                            other.type_name()
                        );
                    }
                    None => {}
                }
            }
            let item_count = match node
                .bind
                .as_deref()
                .and_then(|binding| runtime.value(binding))
            {
                Some(Value::List(items)) => Some(items.len()),
                _ => None,
            };
            validate_disabled_mask(node, runtime, item_count)?;
            if let Some(selection) = &node.select
                && !matches!(runtime.value(selection), Some(Value::Int(_)))
            {
                bail!("list selection `{selection}` must be an integer state variable");
            }
        }
        LayoutKind::Checklist => {
            let mut item_count = None;
            if let Some(binding) = &node.bind {
                match runtime.value(binding) {
                    Some(Value::List(items))
                        if items.iter().all(|item| matches!(item, Value::Text(_))) =>
                    {
                        item_count = Some(items.len());
                    }
                    Some(Value::List(_)) => {
                        bail!("checklist binding `{binding}` must contain only text items");
                    }
                    Some(other) => {
                        bail!(
                            "checklist binding `{binding}` must be a list, got {}",
                            other.type_name()
                        );
                    }
                    None => {}
                }
            }
            validate_disabled_mask(node, runtime, item_count)?;
            if let Some(checked) = &node.checked {
                match runtime.value(checked) {
                    Some(Value::List(flags))
                        if flags.iter().all(|flag| matches!(flag, Value::Bool(_))) =>
                    {
                        if let Some(count) = item_count
                            && flags.len() != count
                        {
                            bail!(
                                "checklist checked binding `{checked}` has {} flags for {count} items",
                                flags.len()
                            );
                        }
                    }
                    Some(Value::List(_)) => {
                        bail!("checklist checked binding `{checked}` must contain only booleans");
                    }
                    Some(other) => {
                        bail!(
                            "checklist checked binding `{checked}` must be a list, got {}",
                            other.type_name()
                        );
                    }
                    None => {}
                }
            }
            if let Some(selection) = &node.select
                && !matches!(runtime.value(selection), Some(Value::Int(_)))
            {
                bail!("checklist selection `{selection}` must be an integer state variable");
            }
        }
        LayoutKind::Lan => {
            let bindings: Vec<&str> = node
                .bindings
                .as_deref()
                .unwrap_or_default()
                .split('|')
                .map(str::trim)
                .filter(|name| !name.is_empty())
                .collect();
            let message_count = bindings
                .first()
                .and_then(|name| runtime.value(name))
                .and_then(|value| match value {
                    Value::List(items) => Some(items.len()),
                    _ => None,
                });
            for binding in bindings {
                match runtime.value(binding) {
                    Some(Value::List(items))
                        if items.iter().all(|item| matches!(item, Value::Text(_))) => {}
                    Some(Value::List(_)) => {
                        bail!("`lan` binding `{binding}` must contain only text items");
                    }
                    Some(other) => {
                        bail!(
                            "`lan` binding `{binding}` must be a text list, got {}",
                            other.type_name()
                        );
                    }
                    None => {}
                }
            }
            if let Some(binding) = &node.checked {
                match runtime.value(binding) {
                    Some(Value::List(items))
                        if items.iter().all(|item| matches!(item, Value::Bool(_))) =>
                    {
                        if let Some(count) = message_count
                            && items.len() != count
                        {
                            bail!(
                                "`lan` checked binding `{binding}` has {} flags for {count} messages",
                                items.len()
                            );
                        }
                    }
                    Some(Value::List(_)) => {
                        bail!("`lan` checked binding `{binding}` must contain only booleans");
                    }
                    Some(other) => {
                        bail!(
                            "`lan` checked binding `{binding}` must be a boolean list, got {}",
                            other.type_name()
                        );
                    }
                    None => {}
                }
            }
        }
        LayoutKind::Chat => {
            let message_count = if let Some(binding) = &node.bind {
                match runtime.value(binding) {
                    Some(Value::List(items))
                        if items.iter().all(|item| matches!(item, Value::Text(_))) =>
                    {
                        Some(items.len())
                    }
                    Some(Value::List(_)) => {
                        bail!("`chat` binding `{binding}` must contain only text items");
                    }
                    Some(other) => {
                        bail!(
                            "`chat` binding `{binding}` must be a text list, got {}",
                            other.type_name()
                        );
                    }
                    None => None,
                }
            } else {
                None
            };
            if let Some(binding) = &node.checked {
                match runtime.value(binding) {
                    Some(Value::List(items))
                        if items.iter().all(|item| matches!(item, Value::Bool(_))) =>
                    {
                        if let Some(count) = message_count
                            && items.len() != count
                        {
                            bail!(
                                "`chat` checked binding `{binding}` has {} flags for {count} messages",
                                items.len()
                            );
                        }
                    }
                    Some(Value::List(_)) => {
                        bail!("`chat` checked binding `{binding}` must contain only booleans");
                    }
                    Some(other) => {
                        bail!(
                            "`chat` checked binding `{binding}` must be a boolean list, got {}",
                            other.type_name()
                        );
                    }
                    None => {}
                }
            }
        }
        LayoutKind::Table => {
            let mut item_count = None;
            if let Some(binding) = &node.bind {
                match runtime.value(binding) {
                    Some(Value::List(items))
                        if items.iter().all(|item| matches!(item, Value::Text(_))) =>
                    {
                        item_count = Some(items.len());
                    }
                    Some(Value::List(_)) => {
                        bail!("table binding `{binding}` must contain only text items");
                    }
                    Some(other) => {
                        bail!(
                            "table binding `{binding}` must be a list, got {}",
                            other.type_name()
                        );
                    }
                    None => {}
                }
            }
            for (property, binding, expected) in [
                ("checked", &node.checked, "only booleans"),
                ("badge", &node.badge, "only text items"),
            ] {
                if let Some(binding) = binding {
                    match runtime.value(binding) {
                        Some(Value::List(values))
                            if if property == "checked" {
                                values.iter().all(|value| matches!(value, Value::Bool(_)))
                            } else {
                                values.iter().all(|value| matches!(value, Value::Text(_)))
                            } =>
                        {
                            if let Some(count) = item_count
                                && values.len() != count
                            {
                                bail!(
                                    "table {property} binding `{binding}` has {} values for {count} items",
                                    values.len()
                                );
                            }
                        }
                        Some(Value::List(_)) => {
                            bail!("table {property} binding `{binding}` must contain {expected}");
                        }
                        Some(other) => {
                            bail!(
                                "table {property} binding `{binding}` must be a list, got {}",
                                other.type_name()
                            );
                        }
                        None => {}
                    }
                }
            }
            validate_disabled_mask(node, runtime, item_count)?;
            if let Some(selection) = &node.select
                && !matches!(runtime.value(selection), Some(Value::Int(_)))
            {
                bail!("table selection `{selection}` must be an integer state variable");
            }
        }
        LayoutKind::WebView => {
            if let Some(binding) = &node.bind
                && !matches!(runtime.value(binding), Some(Value::Text(_)))
            {
                bail!("`webview` URL binding `{binding}` must be a text state variable");
            }
        }
        LayoutKind::Canvas => {
            if let Some(binding) = &node.bind {
                match runtime.value(binding) {
                    Some(Value::List(items))
                        if items.iter().all(|item| matches!(item, Value::List(_))) => {}
                    Some(Value::List(_)) => {
                        bail!("`canvas` frame binding `{binding}` must be a list of command lists");
                    }
                    Some(other) => {
                        bail!(
                            "`canvas` frame binding `{binding}` must be a list of command lists, got {}",
                            other.type_name()
                        );
                    }
                    None => {}
                }
            }
            for (property, binding) in [("tick", &node.tick), ("back_when", &node.back_when)] {
                if let Some(binding) = binding
                    && !matches!(runtime.value(binding), Some(Value::Bool(_)))
                {
                    bail!(
                        "`canvas` {property} binding `{binding}` must be a boolean state variable"
                    );
                }
            }
        }
        _ => {}
    }

    for child in &node.children {
        validate_binding_types(child, runtime)?;
    }
    Ok(())
}

fn validate_disabled_mask(
    node: &LayoutNode,
    runtime: &Runtime,
    count: Option<usize>,
) -> Result<()> {
    let Some(binding) = node.disabled.as_deref() else {
        return Ok(());
    };
    match runtime.value(binding) {
        Some(Value::List(values)) if values.iter().all(|value| matches!(value, Value::Bool(_))) => {
            if let Some(count) = count
                && values.len() != count
            {
                bail!(
                    "disabled binding `{binding}` has {} flags for {count} rows",
                    values.len()
                );
            }
        }
        Some(Value::List(_)) => bail!("disabled binding `{binding}` must contain only booleans"),
        Some(other) => {
            bail!(
                "disabled binding `{binding}` must be a list, got {}",
                other.type_name()
            )
        }
        None => {}
    }
    Ok(())
}

fn is_support_image(name: &str) -> bool {
    let Some(rest) = name.strip_prefix("support/") else {
        return false;
    };
    if rest.is_empty() || rest.ends_with('/') {
        return false;
    }
    matches!(
        Path::new(rest)
            .extension()
            .and_then(|ext| ext.to_str())
            .map(str::to_ascii_lowercase)
            .as_deref(),
        Some("png" | "jpg" | "jpeg" | "webp")
    )
}

fn read_support_images(root: &Path, app_id: &str) -> Result<Vec<(String, Vec<u8>)>> {
    let mut names = Vec::new();
    if root.is_dir() {
        let support = root.join("support");
        if support.is_dir() {
            for entry in
                fs::read_dir(&support).with_context(|| format!("reading {}", support.display()))?
            {
                let entry = entry?;
                if entry.file_type()?.is_file() {
                    let name = format!("support/{}", entry.file_name().to_string_lossy());
                    if is_support_image(&name) {
                        names.push(name);
                    }
                }
            }
        }
    } else {
        let file = File::open(root).with_context(|| format!("opening {}", root.display()))?;
        let mut archive = ZipArchive::new(file)
            .with_context(|| format!("{} is not a zip APX archive", root.display()))?;
        for index in 0..archive.len() {
            let entry = archive.by_index(index)?;
            let name = entry.name()?.into_owned();
            if !entry.is_dir() && is_support_image(&name) {
                names.push(name);
            }
        }
    }
    names.sort();
    names.dedup();
    if names.len() > MAX_SUPPORT_IMAGES {
        bail!("app bundles more than {MAX_SUPPORT_IMAGES} support images");
    }
    let mut images = Vec::with_capacity(names.len());
    for name in names {
        let data = read_package_file(root, &name, MAX_SUPPORT_IMAGE_BYTES)
            .with_context(|| format!("reading support image `{name}` for {app_id}"))?;
        images.push((name, data));
    }
    Ok(images)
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

#[cfg(test)]
mod fingerprint_tests {
    use super::*;

    #[test]
    fn source_directory_fingerprint_is_stable_and_changes_with_content() {
        let root = std::env::temp_dir().join(format!(
            "apex-fingerprint-{}-{}",
            std::process::id(),
            std::thread::current().name().unwrap_or("test")
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("nested")).unwrap();
        fs::write(root.join("manifest.json"), b"one").unwrap();
        fs::write(root.join("nested/data.txt"), b"same").unwrap();

        let before = package_fingerprint(&root).unwrap();
        assert_eq!(before, package_fingerprint(&root).unwrap());
        assert_eq!(before.len(), 64);
        fs::write(root.join("nested/data.txt"), b"changed").unwrap();
        assert_ne!(before, package_fingerprint(&root).unwrap());
        let _ = fs::remove_dir_all(root);
    }
}
