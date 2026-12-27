use std::path::Path;

use apex_appbrowser::apx;

#[test]
fn counter_package_loads_and_actions_change_state() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("apps/counter/counter.apx");
    let mut app = apx::load_path(&path).expect("counter.apx should load");

    assert_eq!(app.manifest.id, "dev.apex.counter");
    assert_eq!(app.runtime.value("count"), Some(0));

    app.runtime.perform("increment").unwrap();
    app.runtime.perform("increment").unwrap();
    assert_eq!(app.runtime.value("count"), Some(2));

    app.runtime.perform("decrement").unwrap();
    assert_eq!(app.runtime.value("count"), Some(1));

    app.runtime.perform("reset").unwrap();
    assert_eq!(app.runtime.value("count"), Some(0));
}

#[test]
fn counter_layout_references_known_actions() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("apps/counter/counter.apx");
    let app = apx::load_path(&path).unwrap();

    assert_eq!(app.layout.referenced_bindings(), vec!["count"]);
    assert_eq!(
        app.layout.referenced_actions(),
        vec!["decrement", "reset", "increment"]
    );
}
