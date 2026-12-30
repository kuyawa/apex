use std::path::Path;

use apex_appbrowser::apl::{LayoutKind, LayoutNode};
use apex_appbrowser::apx;

fn package_path() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("apps/v2/tetris/tetris.apx")
}

fn kinds(node: &LayoutNode, found: &mut Vec<LayoutKind>) {
    found.push(node.kind);
    for child in &node.children {
        kinds(child, found);
    }
}

#[test]
fn tetris_is_a_single_custom_drawn_canvas_with_no_widgets() {
    let app = apx::load_path(&package_path()).expect("load Tetris");
    assert_eq!(app.manifest.id, "net.kuyawa.tetris");
    assert!(app.manifest.permissions.is_empty());
    let mut found = Vec::new();
    kinds(&app.layout, &mut found);
    assert!(found.contains(&LayoutKind::Canvas));
    assert!(!found.contains(&LayoutKind::Label));
    assert!(!found.contains(&LayoutKind::Button));
    assert!(!found.contains(&LayoutKind::Image));
    let canvas = app
        .layout
        .children
        .iter()
        .find(|node| node.kind == LayoutKind::Canvas)
        .expect("Tetris canvas");
    assert_eq!(canvas.text.as_deref(), Some("tetris"));
    assert!(canvas.children.is_empty());
}
