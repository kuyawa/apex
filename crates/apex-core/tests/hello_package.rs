use std::path::Path;

use apex_core::apf::{ColorSpec, ThemeMode};
use apex_core::apl::LayoutKind;
use apex_core::apx;

#[test]
fn hello_archive_loads() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("apps/v2/hello/hello.apx");
    let app = apx::load_path(&path).expect("hello.apx should load");

    assert_eq!(app.manifest.id, "net.kuyawa.hello");
    assert_eq!(app.manifest.window.width, 640);
    assert_eq!(app.manifest.window.height, 360);
    assert_eq!(app.layout.kind, LayoutKind::Scene);

    let center = app
        .layout
        .children
        .iter()
        .find(|child| child.kind == LayoutKind::Center)
        .expect("Hello center");
    let label = &center.children[0];
    assert_eq!(label.kind, LayoutKind::Label);
    assert_eq!(label.text.as_deref(), Some("Hello, World!"));

    assert!(app.formats.is_themed());
    assert_eq!(
        app.formats.get("page").unwrap().background,
        Some(ColorSpec::Token("background".to_owned()))
    );
    assert_eq!(
        app.formats.get("title").unwrap().color,
        Some(ColorSpec::Token("accent-text".to_owned()))
    );
    assert_eq!(app.formats.get("title").unwrap().weight, Some(600));
    assert_eq!(app.manifest.theme_library.as_deref(), Some("violet"));
    assert_eq!(
        app.formats.palette(ThemeMode::Light).get("accent-text"),
        Some(apex_core::apf::Rgb::from_u24(0x5B21B6))
    );
}

#[test]
fn hello_source_directory_loads() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("apps/v2/hello/source");
    let app = apx::load_path(&path).expect("hello source should load");
    assert_eq!(app.manifest.name, "Hello");
}
