use std::collections::HashMap;

use anyhow::{Context, Result, bail};

use crate::lexer::{Cursor, TokenKind, lex};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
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

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FormatDef {
    pub background: Option<Rgb>,
    pub color: Option<Rgb>,
    pub size: Option<u32>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Formats {
    defs: HashMap<String, FormatDef>,
}

impl Formats {
    pub fn get(&self, name: &str) -> Option<&FormatDef> {
        self.defs.get(name)
    }

    pub fn contains(&self, name: &str) -> bool {
        self.defs.contains_key(name)
    }
}

/// Parse prototype-0 AppFormat definitions.
///
/// ```text
/// format "page" { background "#0b1220" }
/// format "title" { color "#f8fafc" size 44 }
/// ```
pub fn parse(source: &str) -> Result<Formats> {
    let mut cursor = Cursor::new(lex(source)?);
    let mut defs = HashMap::new();

    while !cursor.is_eof() {
        let line = cursor.peek().map(|token| token.line).unwrap_or(0);
        let (keyword, _) = cursor.expect_ident("a `format` block")?;
        if keyword != "format" {
            bail!("line {line}: expected `format`, found `{keyword}`");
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
                            def.background = Some(Rgb::parse_hex(&value).with_context(|| {
                                format!(
                                    "line {property_line}: invalid `background` in format `{name}`"
                                )
                            })?);
                        }
                        "color" => {
                            if def.color.is_some() {
                                bail!("line {property_line}: duplicate `color` in format `{name}`");
                            }
                            let (value, _) = cursor.expect_string("a color for `color`")?;
                            def.color = Some(Rgb::parse_hex(&value).with_context(|| {
                                format!("line {property_line}: invalid `color` in format `{name}`")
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

    Ok(Formats { defs })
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
            Some(Rgb {
                r: 0x0b,
                g: 0x12,
                b: 0x20
            })
        );
        assert_eq!(
            formats.get("title").unwrap().color,
            Some(Rgb {
                r: 0xf8,
                g: 0xfa,
                b: 0xfc
            })
        );
        assert_eq!(formats.get("title").unwrap().size, Some(44));
    }

    #[test]
    fn rejects_bad_colors() {
        let error = parse(r##"format "page" { background "blue" }"##).unwrap_err();
        assert!(format!("{error:#}").contains("color"));
    }
}
