use std::path::Path;

use apex_core::apl::LayoutKind;
use apex_core::apx;
use apex_core::script::{Runtime, Value};

fn package_path() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("apps/v2/qr-scanner/qr-scanner.apx")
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
fn qr_scanner_requests_only_camera_and_wires_live_qr_scanning() {
    let app = apx::load_path(&package_path()).expect("load QR Scanner");
    assert_eq!(app.manifest.id, "net.kuyawa.qrscanner");
    assert_eq!(app.manifest.permissions, ["camera", "files"]);
    let camera = camera(&app.layout).expect("QR Scanner camera node");
    assert_eq!(camera.facing.as_deref(), Some("back"));
    assert_eq!(camera.mode.as_deref(), Some("qr"));
    assert_eq!(camera.bind.as_deref(), Some("qr_text"));
    assert_eq!(camera.action.as_deref(), Some("qr_found"));
    assert_eq!(text(&app.runtime, "showing_scanner"), "true");
}

#[test]
fn qr_result_is_not_opened_automatically_and_scan_again_resets() {
    let mut app = apx::load_path(&package_path()).expect("load QR Scanner");
    *app.runtime.value_mut("qr_text").unwrap() = Value::Text("https://example.com".into());
    app.runtime.perform("qr_found").unwrap();
    assert_eq!(text(&app.runtime, "showing_result"), "true");
    assert_eq!(text(&app.runtime, "showing_scanner"), "false");
    assert!(text(&app.runtime, "message").contains("Review"));
    app.runtime.perform("scan_again").unwrap();
    assert_eq!(text(&app.runtime, "showing_scanner"), "true");
    assert_eq!(text(&app.runtime, "qr_text"), "");
    assert!(matches!(app.runtime.value("qr_text"), Some(Value::Text(s)) if s.is_empty()));
}

#[test]
fn bundled_sample_qr_decodes_to_the_expected_url() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("apps/v2/qr-scanner/source/support/test-qr-code.png");
    assert_eq!(
        apex_core::camera::decode_qr_file(path.to_str().unwrap()).unwrap(),
        "https://example.com"
    );
}
