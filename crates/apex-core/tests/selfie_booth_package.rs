use std::path::Path;

use apex_core::apl::LayoutKind;
use apex_core::apx;
use apex_core::script::{Runtime, Value};

fn package_path() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("apps/v2/selfie-booth/selfie-booth.apx")
}

fn camera(node: &apex_core::apl::LayoutNode) -> Option<&apex_core::apl::LayoutNode> {
    if node.kind == LayoutKind::Camera {
        return Some(node);
    }
    node.children.iter().find_map(camera)
}

fn text(runtime: &Runtime, name: &str) -> String {
    match runtime.value(name) {
        Some(Value::Text(value)) => value.clone(),
        Some(other) => other.display_text().unwrap_or_default(),
        None => String::new(),
    }
}

#[test]
fn selfie_booth_requests_only_camera_and_uses_a_front_photo_camera() {
    let app = apx::load_path(&package_path()).expect("load Selfie Booth");
    assert_eq!(app.manifest.id, "net.kuyawa.selfiebooth");
    assert_eq!(app.manifest.permissions, ["camera"]);
    let camera = camera(&app.layout).expect("Selfie Booth camera node");
    assert_eq!(camera.facing.as_deref(), Some("front"));
    assert_eq!(camera.mode.as_deref(), Some("photo"));
    assert_eq!(text(&app.runtime, "showing_camera"), "true");
}

#[test]
fn selfie_booth_capture_review_and_save_flow_is_scripted() {
    let mut app = apx::load_path(&package_path()).expect("load Selfie Booth");
    app.runtime.perform("take_photo").unwrap();
    assert!(text(&app.runtime, "message").contains("No photo captured"));

    *app.runtime.value_mut("shot").unwrap() = Value::Text("selfie-review.jpg".into());
    *app.runtime.value_mut("showing_camera").unwrap() = Value::Bool(false);
    *app.runtime.value_mut("showing_review").unwrap() = Value::Bool(true);
    app.runtime.perform("retake").unwrap();
    assert_eq!(text(&app.runtime, "showing_camera"), "true");

    *app.runtime.value_mut("shot").unwrap() = Value::Text("selfie-review.jpg".into());
    *app.runtime.value_mut("showing_camera").unwrap() = Value::Bool(false);
    *app.runtime.value_mut("showing_review").unwrap() = Value::Bool(true);
    app.runtime.perform("save_shot").unwrap();
    match app.runtime.value("photos").unwrap() {
        Value::List(items) => assert_eq!(items, &[Value::Text("selfie-review.jpg".into())]),
        other => panic!("photos not a list: {other:?}"),
    }
    assert_eq!(text(&app.runtime, "showing_camera"), "true");
    assert!(text(&app.runtime, "message").contains("Saved"));
}
