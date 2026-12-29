use std::path::Path;

use apex_appbrowser::apx;
use apex_appbrowser::script::{Runtime, Value};

fn package_path() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("apps/v2/gallery/gallery.apx")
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

#[test]
fn gallery_bundles_support_images_and_selects_a_thumbnail() {
    let mut app = apx::load_path(&package_path()).expect("load Gallery");
    let paths = texts(&app.runtime, "photo_paths");
    let labels = texts(&app.runtime, "photo_labels");
    assert_eq!(paths.len(), 4);
    assert_eq!(labels[0], "01-hello.png");
    assert!(paths.iter().all(|path| Path::new(path).is_file()));
    assert_eq!(app.runtime.int("selected"), Some(0));
    assert_eq!(text(&app.runtime, "image_path"), paths[0]);
    assert!(text(&app.runtime, "image_meta").contains("01-hello.png"));

    app.runtime.set_int("selected", 2).unwrap();
    app.runtime.perform("select_photo").unwrap();
    assert_eq!(text(&app.runtime, "image_path"), paths[2]);
    assert!(text(&app.runtime, "image_meta").contains("03-expenses-database.png"));
}
