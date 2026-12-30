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

pub const SPACE_XS: f32 = 4.0;
pub const SPACE_SM: f32 = 8.0;
pub const SPACE_MD: f32 = 12.0;
pub const SPACE_LG: f32 = 16.0;
pub const SPACE_XL: f32 = 24.0;
pub const SPACE_2XL: f32 = 32.0;

pub const ELEVATION_FLAT: u8 = 0;
pub const ELEVATION_RAISED: u8 = 1;
pub const ELEVATION_OVERLAY: u8 = 2;

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    #[test]
    fn geometry_constants_match_the_shared_json_contract() {
        let json: Value =
            serde_json::from_str(include_str!("../../../design/geometry.json")).unwrap();
        assert_eq!(json["controlRadius"], CONTROL_RADIUS);
        assert_eq!(json["cardRadius"], CARD_RADIUS);
        assert_eq!(json["desktopControlHeight"], DESKTOP_CONTROL_HEIGHT);
        assert_eq!(
            json["desktopActionButtonHeight"],
            DESKTOP_ACTION_BUTTON_HEIGHT
        );
        assert_eq!(json["androidTouchTarget"], ANDROID_TOUCH_TARGET);
        assert_eq!(json["desktopTableRowHeight"], DESKTOP_TABLE_ROW_HEIGHT);
        assert_eq!(json["spaceXs"], SPACE_XS);
        assert_eq!(json["spaceSm"], SPACE_SM);
        assert_eq!(json["spaceMd"], SPACE_MD);
        assert_eq!(json["spaceLg"], SPACE_LG);
        assert_eq!(json["spaceXl"], SPACE_XL);
        assert_eq!(json["space2xl"], SPACE_2XL);
        assert_eq!(json["elevationFlat"], ELEVATION_FLAT);
        assert_eq!(json["elevationRaised"], ELEVATION_RAISED);
        assert_eq!(json["elevationOverlay"], ELEVATION_OVERLAY);
    }
}
