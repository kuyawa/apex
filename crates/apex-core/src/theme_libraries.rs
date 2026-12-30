//! Host-shipped, cross-app theme libraries selected by manifest `themeLibrary`.
//!
//! `design/theme_libraries.json` is the canonical catalog. The constants below
//! mirror its values and tests compare them so the two hosts stay aligned.

use crate::apf::ThemeMode;

pub struct SharedTheme {
    pub name: &'static str,
    pub light: &'static [(&'static str, u32)],
    pub dark: &'static [(&'static str, u32)],
}

impl SharedTheme {
    pub fn tokens(&self, mode: ThemeMode) -> &'static [(&'static str, u32)] {
        match mode {
            ThemeMode::Light => self.light,
            ThemeMode::Dark => self.dark,
        }
    }
}

pub const LIBRARIES: &[SharedTheme] = &[SharedTheme {
    name: "violet",
    light: &[
        ("accent", 0x6D28D9),
        ("accent-hover", 0x5B21B6),
        ("accent-pressed", 0x4C1D95),
        ("accent-subtle", 0xEDE9FE),
        ("accent-text", 0x5B21B6),
        ("focus-ring", 0x6D28D9),
        ("selection", 0xE4E0FB),
        ("selection-text", 0x3B1C80),
    ],
    dark: &[
        ("accent", 0x7C3AED),
        ("accent-hover", 0x6D28D9),
        ("accent-pressed", 0x5B21B6),
        ("accent-subtle", 0x2E1D57),
        ("accent-text", 0xC4B5FD),
        ("focus-ring", 0xC4B5FD),
        ("selection", 0x372868),
        ("selection-text", 0xEEE7FF),
    ],
}];

pub fn get(name: &str) -> Option<&'static SharedTheme> {
    LIBRARIES.iter().find(|library| library.name == name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::apf::{Rgb, ThemeMode};
    use serde_json::Value;

    #[test]
    fn catalog_constants_match_the_shared_json() {
        let json: Value =
            serde_json::from_str(include_str!("../../../design/theme_libraries.json")).unwrap();
        assert_eq!(json.as_object().unwrap().len(), LIBRARIES.len());
        for library in LIBRARIES {
            for (mode, values, key) in [
                (ThemeMode::Light, library.light, "light"),
                (ThemeMode::Dark, library.dark, "dark"),
            ] {
                let expected = &json[library.name][key];
                assert_eq!(expected.as_object().unwrap().len(), values.len());
                for &(token, color) in values {
                    assert_eq!(expected[token], format!("#{color:06X}"));
                    assert_eq!(
                        library
                            .tokens(mode)
                            .iter()
                            .find(|(name, _)| *name == token)
                            .map(|(_, value)| Rgb::from_u24(*value)),
                        Some(Rgb::from_u24(color))
                    );
                }
            }
        }
    }
}
