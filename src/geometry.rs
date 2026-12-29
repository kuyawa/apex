//! Canonical control geometry shared by the Rust and Kotlin hosts.
//!
//! The values live in `design/geometry.json`; both hosts have a test that
//! compares its constants against that file so they cannot drift silently.

pub const CONTROL_RADIUS: u8 = 6;
pub const CARD_RADIUS: u8 = 12;
pub const DESKTOP_CONTROL_HEIGHT: f32 = 44.0;
pub const DESKTOP_ACTION_BUTTON_HEIGHT: f32 = 40.0;
pub const ANDROID_TOUCH_TARGET: u32 = 48;
pub const DESKTOP_TABLE_ROW_HEIGHT: f32 = 42.0;

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    #[test]
    fn geometry_constants_match_the_shared_json_contract() {
        let json: Value = serde_json::from_str(include_str!("../design/geometry.json")).unwrap();
        assert_eq!(json["controlRadius"], CONTROL_RADIUS);
        assert_eq!(json["cardRadius"], CARD_RADIUS);
        assert_eq!(json["desktopControlHeight"], DESKTOP_CONTROL_HEIGHT);
        assert_eq!(
            json["desktopActionButtonHeight"],
            DESKTOP_ACTION_BUTTON_HEIGHT
        );
        assert_eq!(json["androidTouchTarget"], ANDROID_TOUCH_TARGET);
        assert_eq!(json["desktopTableRowHeight"], DESKTOP_TABLE_ROW_HEIGHT);
    }
}
