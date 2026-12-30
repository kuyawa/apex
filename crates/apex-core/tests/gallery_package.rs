use std::path::Path;

use apex_core::apl::{LayoutKind, LayoutNode};
use apex_core::apx;
use apex_core::script::{Runtime, Value};
use apex_core::view::active_scene;

fn package_path() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("apps/v2/gallery/gallery.apx")
}

fn texts(runtime: &Runtime, name: &str) -> Vec<String> {
    match runtime.value(name) {
        Some(Value::List(items)) => items
            .iter()
            .map(|item| match item {
                Value::Text(value) => value.clone(),
                other => panic!("{name} has non-text item: {other:?}"),
            })
            .collect(),
        other => panic!("{name} is not a list: {other:?}"),
    }
}

fn text(runtime: &Runtime, name: &str) -> String {
    match runtime.value(name) {
        Some(Value::Text(value)) => value.clone(),
        other => panic!("{name} is not text: {other:?}"),
    }
}

fn descendants<'a>(node: &'a LayoutNode, out: &mut Vec<&'a LayoutNode>) {
    out.push(node);
    for child in &node.children {
        descendants(child, out);
    }
}

#[test]
fn gallery_bundles_support_images_and_selects_a_thumbnail() {
    let mut app = apx::load_path(&package_path()).expect("load Gallery");
    let paths = texts(&app.runtime, "photo_paths");
    let labels = texts(&app.runtime, "photo_labels");
    assert_eq!(paths.len(), 9);
    assert_eq!(
        labels,
        (1..=9)
            .map(|index| format!("image{index}.jpg"))
            .collect::<Vec<_>>()
    );
    assert!(paths.iter().all(|path| Path::new(path).is_file()));
    assert_eq!(app.runtime.int("selected"), Some(0));
    assert_eq!(text(&app.runtime, "image_path"), paths[0]);
    assert!(text(&app.runtime, "image_meta").contains("image1.jpg"));
    let scenes: Vec<_> = app
        .layout
        .children
        .iter()
        .filter(|node| node.kind == LayoutKind::Scene)
        .collect();
    assert_eq!(scenes.len(), 2);
    assert_eq!(scenes[0].text.as_deref(), Some("gallery"));
    assert_eq!(scenes[0].when.as_deref(), Some("showing_gallery"));
    assert_eq!(scenes[1].text.as_deref(), Some("preview"));
    assert_eq!(scenes[1].when.as_deref(), Some("showing_preview"));
    let mut gallery_nodes = Vec::new();
    descendants(scenes[0], &mut gallery_nodes);
    assert!(
        gallery_nodes
            .iter()
            .all(|node| node.kind != LayoutKind::Image),
        "the gallery scene should contain thumbnails only, not the preview image"
    );
    assert!(
        gallery_nodes
            .iter()
            .any(|node| node.kind == LayoutKind::Sides && node.nowrap.as_deref() == Some("true")),
        "the gallery header sides should stay horizontal on narrow screens"
    );
    let mut preview_nodes = Vec::new();
    descendants(scenes[1], &mut preview_nodes);
    let preview_image = preview_nodes
        .iter()
        .find(|node| node.kind == LayoutKind::Image)
        .expect("preview has an image node");
    assert_eq!(preview_image.bind.as_deref(), Some("image_path"));
    assert_eq!(preview_image.fill.as_deref(), Some("true"));
    assert_eq!(
        active_scene(&app.layout, &app.runtime).and_then(|scene| scene.text.as_deref()),
        Some("gallery")
    );

    app.runtime.perform("select_photo").unwrap();
    assert_eq!(
        active_scene(&app.layout, &app.runtime).and_then(|scene| scene.text.as_deref()),
        Some("preview")
    );
    app.runtime.perform("back").unwrap();
    assert_eq!(
        active_scene(&app.layout, &app.runtime).and_then(|scene| scene.text.as_deref()),
        Some("gallery")
    );
    app.runtime.set_int("selected", 2).unwrap();
    app.runtime.perform("select_photo").unwrap();
    assert_eq!(text(&app.runtime, "image_path"), paths[2]);
    assert_eq!(text(&app.runtime, "image_label"), "image3.jpg");
    assert!(text(&app.runtime, "image_meta").contains("image3.jpg"));
    assert_eq!(
        active_scene(&app.layout, &app.runtime).and_then(|scene| scene.text.as_deref()),
        Some("preview")
    );
}
