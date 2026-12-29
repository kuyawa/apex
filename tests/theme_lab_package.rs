use std::path::Path;

use apex_appbrowser::apf::{Rgb, ThemeMode};
use apex_appbrowser::apl::{LayoutKind, LayoutNode};
use apex_appbrowser::apx;
use apex_appbrowser::manifest::ThemeHint;
use apex_appbrowser::script::Value;

fn package_path() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("apps/v2/theme-lab/theme-lab.apx")
}

fn has_kind(node: &apex_appbrowser::apl::LayoutNode, kind: LayoutKind) -> bool {
    node.kind == kind || node.children.iter().any(|child| has_kind(child, kind))
}

fn input_field(node: &LayoutNode) -> Option<&LayoutNode> {
    if node.kind == LayoutKind::TextField && node.bind.as_deref() == Some("input") {
        return Some(node);
    }
    node.children.iter().find_map(input_field)
}

#[test]
fn theme_lab_is_the_complete_state_matrix_and_packs_support_images() {
    let mut app = apx::load_path(&package_path()).expect("load Theme Lab");
    assert_eq!(app.manifest.id, "net.kuyawa.themelab");
    assert_eq!(app.manifest.theme_hint, Some(ThemeHint::Dark));
    assert!(app.formats.is_themed());
    assert_eq!(
        app.formats
            .palette(ThemeMode::Light)
            .get("theme-lab.eyebrow.foreground"),
        Some(Rgb::from_u24(0x1D4ED8))
    );
    assert_eq!(
        app.formats
            .palette(ThemeMode::Dark)
            .get("theme-lab.eyebrow.foreground"),
        Some(Rgb::from_u24(0x60A5FA))
    );
    for kind in [
        LayoutKind::Button,
        LayoutKind::TextField,
        LayoutKind::List,
        LayoutKind::Checklist,
        LayoutKind::Table,
        LayoutKind::DataTable,
        LayoutKind::Thumbnails,
        LayoutKind::Image,
    ] {
        assert!(has_kind(&app.layout, kind), "Theme Lab lacks {kind:?}");
    }
    let paths = match app.runtime.value("photo_paths") {
        Some(Value::List(items)) => items.len(),
        other => panic!("photo_paths is not a list: {other:?}"),
    };
    assert_eq!(paths, 4);

    app.runtime.set_int("photo_selected", 2).unwrap();
    app.runtime.perform("select_photo").unwrap();
    assert!(
        matches!(app.runtime.value("photo_path"), Some(Value::Text(path)) if path.contains("03-expenses-database.png"))
    );
}

#[test]
fn theme_lab_input_exercises_helper_and_warning_states() {
    let mut app = apx::load_path(&package_path()).expect("load Theme Lab");
    let field = input_field(&app.layout).expect("Theme Lab input field");
    assert_eq!(field.helper.as_deref(), Some("input_helper"));
    assert_eq!(field.warning.as_deref(), Some("input_warning"));
    assert!(matches!(
        app.runtime.value("input_warning"),
        Some(Value::Bool(true))
    ));
    assert!(matches!(
        app.runtime.value("input_helper"),
        Some(Value::Text(text)) if text.contains("Empty submit")
    ));

    app.runtime.perform("submit_input").unwrap();
    assert!(matches!(
        app.runtime.value("input_invalid"),
        Some(Value::Bool(true))
    ));
    assert!(matches!(
        app.runtime.value("input_warning"),
        Some(Value::Bool(false))
    ));
    assert!(matches!(
        app.runtime.value("input_helper"),
        Some(Value::Text(text)) if text.contains("Error")
    ));

    *app.runtime.value_mut("input").unwrap() = Value::Text("Hello".to_owned());
    app.runtime.perform("submit_input").unwrap();
    assert!(matches!(
        app.runtime.value("input_invalid"),
        Some(Value::Bool(false))
    ));
    assert!(matches!(
        app.runtime.value("input_warning"),
        Some(Value::Bool(false))
    ));
    assert!(matches!(
        app.runtime.value("input_helper"),
        Some(Value::Text(text)) if text.contains("Value accepted")
    ));
}
