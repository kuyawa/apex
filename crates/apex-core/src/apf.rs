use std::collections::{HashMap, HashSet};

use anyhow::{Context, Result, bail};

use crate::lexer::{Cursor, TokenKind, lex};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub const fn from_u24(value: u32) -> Self {
        Self {
            r: ((value >> 16) & 0xff) as u8,
            g: ((value >> 8) & 0xff) as u8,
            b: (value & 0xff) as u8,
        }
    }

    pub fn parse_hex(value: &str) -> Result<Self> {
        let hex = value
            .strip_prefix('#')
            .with_context(|| format!("color {value:?} must begin with `#`"))?;
        if hex.len() != 6 || !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            bail!("color {value:?} must be a six-digit hex color like `#rrggbb`");
        }
        Ok(Self {
            r: u8::from_str_radix(&hex[0..2], 16)?,
            g: u8::from_str_radix(&hex[2..4], 16)?,
            b: u8::from_str_radix(&hex[4..6], 16)?,
        })
    }
}

/// A color written directly in the format file, or a reference to a semantic
/// theme token such as `"text"` or `"accent-subtle"`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ColorSpec {
    Hex(Rgb),
    Token(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ThemeMode {
    Light,
    Dark,
}

impl ThemeMode {
    pub fn name(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }

    fn index(self) -> usize {
        match self {
            Self::Light => 0,
            Self::Dark => 1,
        }
    }
}

/// Control roles own their rest and interaction colors. An app picks the role;
/// the runtime supplies the full state recipe from the active palette.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ControlRole {
    Primary,
    Secondary,
    Quiet,
    Destructive,
}

impl ControlRole {
    pub fn name(self) -> &'static str {
        match self {
            Self::Primary => "primary",
            Self::Secondary => "secondary",
            Self::Quiet => "quiet",
            Self::Destructive => "destructive",
        }
    }

    fn parse(value: &str) -> Result<Self> {
        match value {
            "primary" => Ok(Self::Primary),
            "secondary" => Ok(Self::Secondary),
            "quiet" => Ok(Self::Quiet),
            "destructive" | "danger" => Ok(Self::Destructive),
            other => bail!(
                "unknown control role `{other}`; expected `primary`, `secondary`, `quiet`, or `destructive`"
            ),
        }
    }
}

/// Compact controls are for dense, secondary toolbars. Regular stays the
/// default button and text-field measure.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ControlDensity {
    Regular,
    Compact,
}

impl ControlDensity {
    fn parse(value: &str) -> Result<Self> {
        match value {
            "regular" => Ok(Self::Regular),
            "compact" => Ok(Self::Compact),
            other => bail!("unknown control density `{other}`; expected `regular` or `compact`"),
        }
    }
}

/// Built-in semantic color tokens. These two palettes are the default visual
/// identity for APEX; app theme blocks can override individual tokens.
pub const TOKEN_NAMES: &[&str] = &[
    "background",
    "surface",
    "surface-raised",
    "surface-muted",
    "text",
    "text-muted",
    "border",
    "border-strong",
    "accent",
    "accent-hover",
    "accent-pressed",
    "accent-subtle",
    "accent-text",
    "on-accent",
    "danger",
    "danger-solid",
    "danger-hover",
    "danger-pressed",
    "danger-subtle",
    "on-danger",
    "warning",
    "warning-subtle",
    "on-warning",
    "success",
    "success-subtle",
    "on-success",
    "focus-ring",
    "selection",
    "selection-text",
    "disabled-surface",
    "disabled-text",
];

/// name, light value, dark value.
const BUILTIN_TOKENS: &[(&str, u32, u32)] = &[
    ("background", 0xF4F6FA, 0x0F1218),
    ("surface", 0xFFFFFF, 0x171C26),
    ("surface-raised", 0xFFFFFF, 0x1F2633),
    ("surface-muted", 0xEEF1F7, 0x202736),
    ("text", 0x151922, 0xEEF2F8),
    ("text-muted", 0x5A6478, 0x98A4BA),
    ("border", 0xD5DCE8, 0x2E374A),
    ("border-strong", 0x7F8CA3, 0x66758E),
    ("accent", 0x2563EB, 0x2563EB),
    ("accent-hover", 0x1D4ED8, 0x1D4ED8),
    ("accent-pressed", 0x1E40AF, 0x1E40AF),
    ("accent-subtle", 0xE0EAFF, 0x172B4D),
    ("accent-text", 0x1D4ED8, 0x60A5FA),
    ("on-accent", 0xFFFFFF, 0xFFFFFF),
    ("danger", 0xB91C1C, 0xFCA5A5),
    ("danger-solid", 0xDC2626, 0xB91C1C),
    ("danger-hover", 0xB91C1C, 0x991B1B),
    ("danger-pressed", 0x991B1B, 0x7F1D1D),
    ("danger-subtle", 0xFDECEC, 0x3A1D24),
    ("on-danger", 0xFFFFFF, 0xFFFFFF),
    ("warning", 0x92400E, 0xFCD34D),
    ("warning-subtle", 0xFEF3C7, 0x35270E),
    ("on-warning", 0x422006, 0x2A1F0A),
    ("success", 0x166534, 0x86EFAC),
    ("success-subtle", 0xDCFCE7, 0x12301F),
    ("on-success", 0xFFFFFF, 0x052E16),
    ("focus-ring", 0x2563EB, 0x93C5FD),
    ("selection", 0xDBEAFE, 0x1E3A5F),
    ("selection-text", 0x1E3A8A, 0xDBEAFE),
    ("disabled-surface", 0xE8ECF3, 0x242B38),
    ("disabled-text", 0x5F687A, 0x8A98AD),
];

const HIGH_CONTRAST_TOKENS: &[(&str, u32, u32)] = &[
    ("background", 0xFFFFFF, 0x000000),
    ("surface", 0xFFFFFF, 0x0A0A0A),
    ("surface-raised", 0xFFFFFF, 0x141414),
    ("surface-muted", 0xE9ECF2, 0x232323),
    ("text", 0x000000, 0xFFFFFF),
    ("text-muted", 0x3D4758, 0xD1D5DB),
    ("border", 0x505B6E, 0x8A94A6),
    ("border-strong", 0x000000, 0xFFFFFF),
    ("focus-ring", 0x1E40AF, 0xFFFFFF),
    ("selection", 0xBBD5FF, 0x1E3A5F),
    ("selection-text", 0x000000, 0xFFFFFF),
    ("disabled-surface", 0xE1E5EC, 0x242424),
    ("disabled-text", 0x404A5A, 0xC7CDD8),
];

pub fn token_is_known(name: &str) -> bool {
    TOKEN_NAMES.contains(&name)
}

/// Custom tokens use lowercase kebab words; dots allow component-scoped
/// extension names such as `button.primary.foreground`.
fn custom_token_name_is_valid(name: &str) -> bool {
    let bytes = name.as_bytes();
    !bytes.is_empty()
        && bytes[0].is_ascii_lowercase()
        && !name.ends_with(['.', '-'])
        && !name.contains("..")
        && bytes.iter().all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(*byte, b'-' | b'.')
        })
}

/// A mode's fully resolved color tokens: built-in values plus app overrides.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Palette {
    tokens: HashMap<String, Rgb>,
}

impl Palette {
    pub fn builtin(mode: ThemeMode) -> Self {
        let mut tokens = HashMap::with_capacity(BUILTIN_TOKENS.len());
        for &(name, light, dark) in BUILTIN_TOKENS {
            let value = match mode {
                ThemeMode::Light => light,
                ThemeMode::Dark => dark,
            };
            tokens.insert(name.to_owned(), Rgb::from_u24(value));
        }
        Self { tokens }
    }

    pub fn get(&self, name: &str) -> Option<Rgb> {
        self.tokens.get(name).copied()
    }

    pub fn builtin_with_contrast(mode: ThemeMode, high_contrast: bool) -> Self {
        let mut palette = Self::builtin(mode);
        if high_contrast {
            for &(name, light, dark) in HIGH_CONTRAST_TOKENS {
                palette.tokens.insert(
                    name.to_owned(),
                    Rgb::from_u24(match mode {
                        ThemeMode::Light => light,
                        ThemeMode::Dark => dark,
                    }),
                );
            }
        }
        palette
    }

    pub fn resolve(&self, spec: &ColorSpec) -> Option<Rgb> {
        match spec {
            ColorSpec::Hex(value) => Some(*value),
            ColorSpec::Token(name) => self.get(name),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FormatDef {
    pub background: Option<ColorSpec>,
    pub color: Option<ColorSpec>,
    pub size: Option<u32>,
    pub weight: Option<u16>,
    pub role: Option<ControlRole>,
    /// Per-format corner-radius override for controls (0..=24).
    pub radius: Option<u16>,
    /// Optional sizing hint for button controls.
    pub density: Option<ControlDensity>,
}

impl FormatDef {
    pub fn background_color(&self, palette: &Palette) -> Option<Rgb> {
        self.background
            .as_ref()
            .and_then(|spec| palette.resolve(spec))
    }

    pub fn text_color(&self, palette: &Palette) -> Option<Rgb> {
        self.color.as_ref().and_then(|spec| palette.resolve(spec))
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Formats {
    defs: HashMap<String, FormatDef>,
    overrides: [HashMap<String, Rgb>; 2],
    theme_declared: bool,
    token_referenced: bool,
}

impl Formats {
    pub fn get(&self, name: &str) -> Option<&FormatDef> {
        self.defs.get(name)
    }

    pub fn contains(&self, name: &str) -> bool {
        self.defs.contains_key(name)
    }

    /// True when the app has opted into semantic theme styling. Apps made only
    /// of literal colors keep the pre-design-system rendering untouched.
    pub fn is_themed(&self) -> bool {
        self.theme_declared || self.token_referenced
    }

    pub fn palette(&self, mode: ThemeMode) -> Palette {
        let mut palette = Palette::builtin(mode);
        for (name, color) in &self.overrides[mode.index()] {
            palette.tokens.insert(name.clone(), *color);
        }
        palette
    }

    pub fn palette_with_contrast(&self, mode: ThemeMode, high_contrast: bool) -> Palette {
        let mut palette = self.palette(mode);
        if high_contrast {
            for &(name, light, dark) in HIGH_CONTRAST_TOKENS {
                palette.tokens.insert(
                    name.to_owned(),
                    Rgb::from_u24(match mode {
                        ThemeMode::Light => light,
                        ThemeMode::Dark => dark,
                    }),
                );
            }
        }
        palette
    }

    /// Layer a host-shipped theme library below the app's own overrides.
    /// An app token override always wins over the shared library value.
    pub fn apply_shared_theme(&mut self, name: &str) -> Result<()> {
        let library = crate::theme_libraries::get(name)
            .with_context(|| format!("unknown shared theme library `{name}`"))?;
        for mode in [ThemeMode::Light, ThemeMode::Dark] {
            for &(token, color) in library.tokens(mode) {
                self.overrides[mode.index()]
                    .entry(token.to_owned())
                    .or_insert(Rgb::from_u24(color));
            }
        }
        self.theme_declared = true;
        Ok(())
    }
}

/// Parse prototype-0 AppFormat definitions.
///
/// ```text
/// format "page" { background "#0b1220" }
/// format "title" { color "#f8fafc" size 44 }
/// theme "dark" { token "accent-text" "#93c5fd" }
/// format "primary" { role "primary" }
/// ```
pub fn parse(source: &str) -> Result<Formats> {
    let mut cursor = Cursor::new(lex(source)?);
    let mut defs = HashMap::new();
    let mut overrides: [HashMap<String, Rgb>; 2] = Default::default();
    let mut declared_themes = HashSet::new();
    let mut theme_declared = false;
    let mut token_referenced = false;

    while !cursor.is_eof() {
        let line = cursor.peek().map(|token| token.line).unwrap_or(0);
        let (keyword, _) = cursor.expect_ident("a `format` or `theme` block")?;
        if keyword == "theme" {
            let (name, _) = cursor.expect_string("a theme name (`light` or `dark`)")?;
            let mode = match name.as_str() {
                "light" => ThemeMode::Light,
                "dark" => ThemeMode::Dark,
                other => bail!(
                    "line {line}: unknown theme `{other}`; built-in themes are `light` and `dark`"
                ),
            };
            if !declared_themes.insert(mode) {
                bail!("line {line}: duplicate theme `{name}`");
            }
            cursor.expect_lbrace("after the theme name")?;
            loop {
                match cursor.peek_kind() {
                    Some(TokenKind::RBrace) => {
                        cursor.bump();
                        break;
                    }
                    Some(TokenKind::Ident(_)) => {
                        let (property, property_line) =
                            cursor.expect_ident("`token` in a theme block")?;
                        if property != "token" {
                            bail!(
                                "line {property_line}: expected `token` in theme `{name}`, found `{property}`"
                            );
                        }
                        let (token, _) = cursor.expect_string("a semantic token name")?;
                        if !token_is_known(&token) && !custom_token_name_is_valid(&token) {
                            bail!(
                                "line {property_line}: invalid color token name `{token}`; use lowercase words, digits, `-`, or component-scoped `.` segments"
                            );
                        }
                        let (value, _) = cursor.expect_string("a hex color for the token")?;
                        let color = Rgb::parse_hex(&value).with_context(|| {
                            format!(
                                "line {property_line}: invalid `{token}` color in theme `{name}`"
                            )
                        })?;
                        if overrides[mode.index()]
                            .insert(token.clone(), color)
                            .is_some()
                        {
                            bail!(
                                "line {property_line}: duplicate token `{token}` in theme `{name}`"
                            );
                        }
                    }
                    Some(_) => {
                        let line = cursor.peek().map(|token| token.line).unwrap_or(0);
                        bail!("line {line}: expected `token` or `}}`");
                    }
                    None => bail!("unclosed theme block `{name}`"),
                }
            }
            theme_declared = true;
            continue;
        }
        if keyword != "format" {
            bail!("line {line}: expected `format` or `theme`, found `{keyword}`");
        }

        let (name, _) = cursor.expect_string("a format name")?;
        cursor.expect_lbrace("after the format name")?;
        let mut def = FormatDef::default();

        loop {
            match cursor.peek_kind() {
                Some(TokenKind::RBrace) => {
                    cursor.bump();
                    break;
                }
                Some(TokenKind::Ident(_)) => {
                    let (property, property_line) = cursor.expect_ident("a format property")?;
                    match property.as_str() {
                        "background" => {
                            if def.background.is_some() {
                                bail!(
                                    "line {property_line}: duplicate `background` in format `{name}`"
                                );
                            }
                            let (value, _) = cursor.expect_string("a color for `background`")?;
                            let spec = parse_color_spec(&value).with_context(|| {
                                format!(
                                    "line {property_line}: invalid `background` in format `{name}`"
                                )
                            })?;
                            token_referenced |= matches!(spec, ColorSpec::Token(_));
                            def.background = Some(spec);
                        }
                        "color" => {
                            if def.color.is_some() {
                                bail!("line {property_line}: duplicate `color` in format `{name}`");
                            }
                            let (value, _) = cursor.expect_string("a color for `color`")?;
                            let spec = parse_color_spec(&value).with_context(|| {
                                format!("line {property_line}: invalid `color` in format `{name}`")
                            })?;
                            token_referenced |= matches!(spec, ColorSpec::Token(_));
                            def.color = Some(spec);
                        }
                        "role" => {
                            if def.role.is_some() {
                                bail!("line {property_line}: duplicate `role` in format `{name}`");
                            }
                            let (value, _) = cursor.expect_string("a control role")?;
                            def.role = Some(ControlRole::parse(&value).with_context(|| {
                                format!("line {property_line}: invalid `role` in format `{name}`")
                            })?);
                        }
                        "size" => {
                            if def.size.is_some() {
                                bail!("line {property_line}: duplicate `size` in format `{name}`");
                            }
                            let (raw, _) = cursor.expect_ident("an integer for `size`")?;
                            let size: u32 = raw.parse().with_context(|| {
                                format!("line {property_line}: `size` must be an integer in format `{name}`")
                            })?;
                            if !(1..=512).contains(&size) {
                                bail!("line {property_line}: `size` must be between 1 and 512");
                            }
                            def.size = Some(size);
                        }
                        "weight" => {
                            if def.weight.is_some() {
                                bail!(
                                    "line {property_line}: duplicate `weight` in format `{name}`"
                                );
                            }
                            let (raw, _) = cursor.expect_ident("a font weight (400 or 600)")?;
                            let weight: u16 = raw.parse().with_context(|| {
                                format!(
                                    "line {property_line}: `weight` must be an integer in format `{name}`"
                                )
                            })?;
                            if !matches!(weight, 400 | 600) {
                                bail!(
                                    "line {property_line}: `weight` must be 400 or 600 in format `{name}`"
                                );
                            }
                            def.weight = Some(weight);
                        }
                        "radius" => {
                            if def.radius.is_some() {
                                bail!(
                                    "line {property_line}: duplicate `radius` in format `{name}`"
                                );
                            }
                            let (raw, _) = cursor.expect_ident("an integer radius (0-24)")?;
                            let radius: u16 = raw.parse().with_context(|| {
                                format!("line {property_line}: `radius` must be an integer in format `{name}`")
                            })?;
                            if radius > 24 {
                                bail!("line {property_line}: `radius` must be between 0 and 24");
                            }
                            def.radius = Some(radius);
                        }
                        "density" => {
                            if def.density.is_some() {
                                bail!(
                                    "line {property_line}: duplicate `density` in format `{name}`"
                                );
                            }
                            let (value, _) = cursor.expect_string("a control density")?;
                            def.density =
                                Some(ControlDensity::parse(&value).with_context(|| {
                                    format!(
                                        "line {property_line}: invalid `density` in format `{name}`"
                                    )
                                })?);
                        }
                        other => {
                            bail!("line {property_line}: unknown format property `{other}`");
                        }
                    }
                }
                Some(_) => {
                    let line = cursor.peek().map(|token| token.line).unwrap_or(0);
                    bail!("line {line}: expected a format property or `}}`");
                }
                None => bail!("unclosed format block `{name}`"),
            }
        }

        if defs.insert(name.clone(), def).is_some() {
            bail!("duplicate format `{name}`");
        }
    }

    if defs.is_empty() {
        bail!("format file contains no `format` blocks");
    }

    for def in defs.values() {
        for spec in [def.background.as_ref(), def.color.as_ref()]
            .into_iter()
            .flatten()
        {
            let ColorSpec::Token(name) = spec else {
                continue;
            };
            if token_is_known(name) {
                continue;
            }
            if !overrides[0].contains_key(name) || !overrides[1].contains_key(name) {
                bail!(
                    "semantic token color `{name}` is not built in and must be defined in both light and dark theme blocks"
                );
            }
        }
    }

    Ok(Formats {
        defs,
        overrides,
        theme_declared,
        token_referenced,
    })
}

fn parse_color_spec(value: &str) -> Result<ColorSpec> {
    if value.starts_with('#') {
        Ok(ColorSpec::Hex(Rgb::parse_hex(value)?))
    } else if token_is_known(value) || custom_token_name_is_valid(value) {
        Ok(ColorSpec::Token(value.to_owned()))
    } else {
        bail!("color {value:?} must be a hex color or a semantic token from docs/DesignSystem.md");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_hello_formats() {
        let formats = parse(
            r##"
                format "page" {
                    background "#0b1220"
                }
                format "title" {
                    color "#f8fafc"
                    size 44
                }
            "##,
        )
        .unwrap();

        assert_eq!(
            formats.get("page").unwrap().background,
            Some(ColorSpec::Hex(Rgb {
                r: 0x0b,
                g: 0x12,
                b: 0x20
            }))
        );
        assert_eq!(
            formats.get("title").unwrap().color,
            Some(ColorSpec::Hex(Rgb {
                r: 0xf8,
                g: 0xfa,
                b: 0xfc
            }))
        );
        assert_eq!(formats.get("title").unwrap().size, Some(44));
    }

    #[test]
    fn radius_is_an_optional_format_override() {
        let formats = parse(r##"format "primary" { role "primary" radius 10 }"##).unwrap();
        assert_eq!(formats.get("primary").unwrap().radius, Some(10));
        let error = parse(r##"format "primary" { role "primary" radius 25 }"##).unwrap_err();
        assert!(format!("{error:#}").contains("radius"), "{error:#}");
    }

    #[test]
    fn rejects_bad_colors() {
        let error = parse(r##"format "page" { background "blue" }"##).unwrap_err();
        assert!(format!("{error:#}").contains("color"));
    }

    #[test]
    fn density_is_an_optional_compact_format_attribute() {
        let formats =
            parse(r##"format "toolbar" { role "quiet" size 13 density "compact" }"##).unwrap();
        assert_eq!(
            formats.get("toolbar").unwrap().density,
            Some(ControlDensity::Compact)
        );
        let error = parse(r##"format "toolbar" { density "tiny" }"##).unwrap_err();
        assert!(
            format!("{error:#}").contains("control density"),
            "{error:#}"
        );
    }

    #[test]
    fn parses_semantic_colors_roles_weights_and_theme_overrides() {
        let formats = parse(
            r##"
                theme "dark" {
                    token "accent-text" "#93c5fd"
                }
                format "page" { background "surface" color "text" weight 400 }
                format "primary" { role "primary" size 16 weight 600 }
                format "quiet" { role "quiet" }
                format "danger" { role "destructive" }
            "##,
        )
        .unwrap();

        assert!(formats.is_themed());
        assert_eq!(
            formats.get("page").unwrap().background,
            Some(ColorSpec::Token("surface".to_owned()))
        );
        assert_eq!(formats.get("page").unwrap().weight, Some(400));
        assert_eq!(
            formats.get("primary").unwrap().role,
            Some(ControlRole::Primary)
        );
        assert_eq!(formats.get("primary").unwrap().weight, Some(600));
        assert_eq!(formats.get("quiet").unwrap().role, Some(ControlRole::Quiet));
        assert_eq!(
            formats.get("danger").unwrap().role,
            Some(ControlRole::Destructive)
        );
        assert_eq!(
            formats.palette(ThemeMode::Light).get("text"),
            Some(Rgb::from_u24(0x151922))
        );
        assert_eq!(
            formats.palette(ThemeMode::Dark).get("accent-text"),
            Some(Rgb::from_u24(0x93C5FD))
        );
    }

    #[test]
    fn literal_only_formats_stay_legacy_unthemed() {
        let formats = parse(r##"format "page" { background "#0b1220" }"##).unwrap();
        assert!(!formats.is_themed());
    }

    #[test]
    fn custom_and_component_scoped_tokens_resolve_in_both_themes() {
        let formats = parse(
            r##"
                theme "light" {
                    token "brand.accent" "#123456"
                    token "panel-accent" "#234567"
                }
                theme "dark" {
                    token "brand.accent" "#abcdef"
                    token "panel-accent" "#fedcba"
                }
                format "page" {
                    background "brand.accent"
                    color "panel-accent"
                }
            "##,
        )
        .unwrap();
        assert!(formats.is_themed());
        assert_eq!(
            formats.palette(ThemeMode::Light).get("brand.accent"),
            Some(Rgb::from_u24(0x123456))
        );
        assert_eq!(
            formats.palette(ThemeMode::Dark).get("brand.accent"),
            Some(Rgb::from_u24(0xABCDEF))
        );
        assert_eq!(
            formats.palette(ThemeMode::Light).get("panel-accent"),
            Some(Rgb::from_u24(0x234567))
        );
    }

    #[test]
    fn referenced_custom_tokens_need_light_and_dark_definitions() {
        let error = parse(
            r##"
                theme "light" { token "brand.accent" "#123456" }
                format "page" { background "brand.accent" }
            "##,
        )
        .unwrap_err();
        assert!(
            format!("{error:#}").contains("must be defined in both light and dark"),
            "{error:#}"
        );
    }

    #[test]
    fn shared_theme_library_layers_below_app_overrides() {
        let mut formats = parse(
            r##"
                theme "dark" { token "accent" "#010203" }
                format "page" { background "background" color "accent-text" }
            "##,
        )
        .unwrap();
        formats.apply_shared_theme("violet").unwrap();
        assert_eq!(
            formats.palette(ThemeMode::Light).get("accent"),
            Some(Rgb::from_u24(0x6D28D9))
        );
        assert_eq!(
            formats.palette(ThemeMode::Light).get("accent-text"),
            Some(Rgb::from_u24(0x5B21B6))
        );
        assert_eq!(
            formats.palette(ThemeMode::Dark).get("accent"),
            Some(Rgb::from_u24(0x010203))
        );
        assert!(formats.apply_shared_theme("missing").is_err());
    }

    #[test]
    fn rejects_unknown_tokens_roles_and_weights() {
        let error = parse(r##"format "page" { background "surfacee" }"##).unwrap_err();
        assert!(format!("{error:#}").contains("semantic token"));

        let error = parse(r##"format "primary" { role "loud" }"##).unwrap_err();
        assert!(format!("{error:#}").contains("control role"));

        let error = parse(r##"format "title" { weight 500 }"##).unwrap_err();
        assert!(format!("{error:#}").contains("400 or 600"));
    }

    fn contrast(a: Rgb, b: Rgb) -> f32 {
        fn luminance(color: Rgb) -> f32 {
            fn channel(value: u8) -> f32 {
                let value = f32::from(value) / 255.0;
                if value <= 0.04045 {
                    value / 12.92
                } else {
                    ((value + 0.055) / 1.055).powf(2.4)
                }
            }
            0.2126 * channel(color.r) + 0.7152 * channel(color.g) + 0.0722 * channel(color.b)
        }
        let a = luminance(a);
        let b = luminance(b);
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    #[test]
    fn builtin_text_and_focus_token_pairs_meet_wcag_aa() {
        let text_pairs = [
            ("text", "background"),
            ("text", "surface"),
            ("text", "surface-raised"),
            ("text", "surface-muted"),
            ("text-muted", "background"),
            ("text-muted", "surface"),
            ("text-muted", "surface-muted"),
            ("accent-text", "background"),
            ("accent-text", "surface"),
            ("accent-text", "accent-subtle"),
            ("on-accent", "accent"),
            ("on-accent", "accent-hover"),
            ("on-accent", "accent-pressed"),
            ("danger", "background"),
            ("danger", "surface"),
            ("danger", "danger-subtle"),
            ("on-danger", "danger-solid"),
            ("on-danger", "danger-hover"),
            ("on-danger", "danger-pressed"),
            ("warning", "background"),
            ("warning", "surface"),
            ("warning", "warning-subtle"),
            ("success", "background"),
            ("success", "surface"),
            ("success", "success-subtle"),
            ("selection-text", "selection"),
            ("disabled-text", "disabled-surface"),
        ];
        for mode in [ThemeMode::Light, ThemeMode::Dark] {
            let palette = Palette::builtin(mode);
            for name in TOKEN_NAMES {
                assert!(
                    palette.get(name).is_some(),
                    "{mode:?}: token `{name}` is named but has no built-in value"
                );
            }
            for (foreground, background) in text_pairs {
                let ratio = contrast(
                    palette.get(foreground).unwrap(),
                    palette.get(background).unwrap(),
                );
                assert!(
                    ratio >= 4.5,
                    "{mode:?}: {foreground} on {background} is only {ratio:.2}:1"
                );
            }
            for surface in ["background", "surface"] {
                let ratio = contrast(
                    palette.get("focus-ring").unwrap(),
                    palette.get(surface).unwrap(),
                );
                assert!(
                    ratio >= 3.0,
                    "{mode:?}: focus-ring against {surface} is only {ratio:.2}:1"
                );
                let ratio = contrast(
                    palette.get("border-strong").unwrap(),
                    palette.get(surface).unwrap(),
                );
                assert!(
                    ratio >= 3.0,
                    "{mode:?}: border-strong against {surface} is only {ratio:.2}:1"
                );
            }
        }
    }

    #[test]
    fn high_contrast_palette_strengthens_neutral_text_and_outlines() {
        for mode in [ThemeMode::Light, ThemeMode::Dark] {
            let palette = Palette::builtin_with_contrast(mode, true);
            for background in ["background", "surface", "surface-muted"] {
                for foreground in ["text", "text-muted"] {
                    let ratio = contrast(
                        palette.get(foreground).unwrap(),
                        palette.get(background).unwrap(),
                    );
                    assert!(
                        ratio >= 7.0,
                        "{mode:?}: high-contrast {foreground} on {background} is only {ratio:.2}:1"
                    );
                }
            }
            let disabled = contrast(
                palette.get("disabled-text").unwrap(),
                palette.get("disabled-surface").unwrap(),
            );
            assert!(
                disabled >= 7.0,
                "{mode:?}: disabled text is only {disabled:.2}:1"
            );
            for outline in ["focus-ring", "border-strong"] {
                let ratio = contrast(
                    palette.get(outline).unwrap(),
                    palette.get("background").unwrap(),
                );
                assert!(ratio >= 7.0, "{mode:?}: {outline} is only {ratio:.2}:1");
            }
        }
    }
}
