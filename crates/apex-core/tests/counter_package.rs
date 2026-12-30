use std::path::Path;

use apex_core::apf::{ColorSpec, ControlRole};
use apex_core::apl::LayoutNode;
use apex_core::apx;

#[test]
fn counter_package_loads_and_actions_change_state() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("apps/v2/counter/counter.apx");
    let mut app = apx::load_path(&path).expect("counter.apx should load");

    assert_eq!(app.manifest.id, "net.kuyawa.counter");
    assert_eq!(app.runtime.int("count"), Some(0));

    app.runtime.perform("increment").unwrap();
    app.runtime.perform("increment").unwrap();
    assert_eq!(app.runtime.int("count"), Some(2));

    app.runtime.perform("decrement").unwrap();
    assert_eq!(app.runtime.int("count"), Some(1));

    app.runtime.perform("reset").unwrap();
    assert_eq!(app.runtime.int("count"), Some(0));
}

#[test]
fn counter_layout_references_known_actions() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("apps/v2/counter/counter.apx");
    let app = apx::load_path(&path).unwrap();

    assert_eq!(app.layout.referenced_bindings(), vec!["count"]);
    assert_eq!(
        app.layout.referenced_actions(),
        vec![
            "apex.theme.cycle",
            "apex.theme.toggle_contrast",
            "decrement",
            "reset",
            "increment"
        ]
    );
}

fn has_action_row(node: &LayoutNode) -> bool {
    (node.nowrap.as_deref() == Some("true")
        && node.fill.as_deref() == Some("true")
        && node
            .children
            .iter()
            .all(|child| child.fill.as_deref() == Some("true")))
        || node.children.iter().any(has_action_row)
}

#[test]
fn counter_v2_uses_semantic_tokens_roles_and_equal_action_row() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("apps/v2/counter/counter.apx");
    let app = apx::load_path(&path).unwrap();

    assert_eq!(app.manifest.version, "0.2.0");
    assert!(app.formats.is_themed());
    assert_eq!(
        app.formats.get("page").unwrap().background,
        Some(ColorSpec::Token("background".to_owned()))
    );
    assert_eq!(app.formats.get("number").unwrap().weight, Some(600));
    assert_eq!(
        app.formats.get("increment_button").unwrap().role,
        Some(ControlRole::Primary)
    );
    assert_eq!(
        app.formats.get("decrement_button").unwrap().role,
        Some(ControlRole::Secondary)
    );
    assert_eq!(
        app.formats.get("reset_button").unwrap().role,
        Some(ControlRole::Quiet)
    );
    for name in app.layout.referenced_formats() {
        let format = app.formats.get(name).unwrap();
        assert!(
            matches!(format.background.as_ref(), None | Some(ColorSpec::Token(_))),
            "format `{name}` has a literal background"
        );
        assert!(
            matches!(format.color.as_ref(), None | Some(ColorSpec::Token(_))),
            "format `{name}` has a literal color"
        );
    }
    assert!(has_action_row(&app.layout));
}
