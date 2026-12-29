use std::path::Path;

use apex_appbrowser::apf::{ColorSpec, Rgb};
use apex_appbrowser::apl::LayoutKind;
use apex_appbrowser::apx;

#[test]
fn hello_archive_loads() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("apps/v2/hello/hello.apx");
    let app = apx::load_path(&path).expect("hello.apx should load");

    assert_eq!(app.manifest.id, "net.kuyawa.hello");
    assert_eq!(app.manifest.window.width, 640);
    assert_eq!(app.manifest.window.height, 360);
    assert_eq!(app.layout.kind, LayoutKind::Scene);

    let center = &app.layout.children[0];
    assert_eq!(center.kind, LayoutKind::Center);
    let label = &center.children[0];
    assert_eq!(label.kind, LayoutKind::Label);
    assert_eq!(label.text.as_deref(), Some("Hello, World!"));

    assert_eq!(
        app.formats.get("title").unwrap().color,
        Some(ColorSpec::Hex(Rgb {
            r: 0xf8,
            g: 0xfa,
            b: 0xfc
        }))
    );
}

#[test]
fn hello_source_directory_loads() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("apps/v2/hello/source");
    let app = apx::load_path(&path).expect("hello source should load");
    assert_eq!(app.manifest.name, "Hello");
}
