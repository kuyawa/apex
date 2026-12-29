use std::path::Path;

use apex_appbrowser::apf::{ColorSpec, ControlRole, ThemeMode};
use apex_appbrowser::apl::{LayoutKind, LayoutNode};
use apex_appbrowser::apx;
use apex_appbrowser::script::Value;

fn package_path() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("apps/v2/control-sheet/control-sheet.apx")
}

fn collect_kinds(node: &LayoutNode, kinds: &mut Vec<LayoutKind>) {
    if !kinds.contains(&node.kind) {
        kinds.push(node.kind);
    }
    for child in &node.children {
        collect_kinds(child, kinds);
    }
}

fn text_list(runtime: &apex_appbrowser::script::Runtime, name: &str) -> Vec<String> {
    match runtime.value(name) {
        Some(Value::List(values)) => values
            .iter()
            .map(|value| match value {
                Value::Text(text) => text.clone(),
                other => panic!("{name} contains non-text {other:?}"),
            })
            .collect(),
        other => panic!("{name} is not a list: {other:?}"),
    }
}

fn bool_list(runtime: &apex_appbrowser::script::Runtime, name: &str) -> Vec<bool> {
    match runtime.value(name) {
        Some(Value::List(values)) => values
            .iter()
            .map(|value| match value {
                Value::Bool(flag) => *flag,
                other => panic!("{name} contains non-bool {other:?}"),
            })
            .collect(),
        other => panic!("{name} is not a list: {other:?}"),
    }
}

#[test]
fn control_sheet_loads_with_no_permissions_and_every_portable_node() {
    let app = apx::load_path(&package_path()).expect("control-sheet.apx should load");

    assert_eq!(app.manifest.id, "net.kuyawa.controlsheet");
    assert_eq!(app.manifest.name, "Control Sheet");
    assert!(app.manifest.permissions.is_empty());
    assert!(app.icon.is_some());

    let mut kinds = Vec::new();
    collect_kinds(&app.layout, &mut kinds);
    for expected in [
        LayoutKind::Scene,
        LayoutKind::Screen,
        LayoutKind::Header,
        LayoutKind::Footer,
        LayoutKind::Sides,
        LayoutKind::Stack,
        LayoutKind::Row,
        LayoutKind::Label,
        LayoutKind::Button,
        LayoutKind::TextField,
        LayoutKind::List,
        LayoutKind::Checklist,
        LayoutKind::Table,
        LayoutKind::DataTable,
    ] {
        assert!(
            kinds.contains(&expected),
            "missing layout node {expected:?}"
        );
    }
    assert!(
        !kinds.contains(&LayoutKind::Center),
        "center is documented as deliberately excluded until both hosts agree on its semantics"
    );

    for format in app.layout.referenced_formats() {
        assert!(app.formats.contains(format), "unknown format `{format}`");
    }

    assert!(
        app.formats.is_themed(),
        "Control Sheet v2 opts into semantic themes"
    );
    assert_eq!(
        app.formats.get("page").unwrap().background,
        Some(ColorSpec::Token("background".to_owned()))
    );
    assert_eq!(app.formats.get("title").unwrap().weight, Some(600));
    assert_eq!(
        app.formats.get("primary_button").unwrap().role,
        Some(ControlRole::Primary)
    );
    assert_eq!(
        app.formats.get("danger_button").unwrap().role,
        Some(ControlRole::Destructive)
    );
    assert_eq!(
        app.formats.palette(ThemeMode::Light).get("accent-text"),
        Some(apex_appbrowser::apf::Rgb::from_u24(0x1D4ED8))
    );
    assert_eq!(
        app.formats.palette(ThemeMode::Dark).get("accent-text"),
        Some(apex_appbrowser::apf::Rgb::from_u24(0x60A5FA))
    );
}

#[test]
fn control_sheet_data_table_reads_real_rows_and_selects_with_detail() {
    let mut app = apx::load_path(&package_path()).unwrap();
    assert_eq!(text_list(&app.runtime, "data_workstreams").len(), 8);
    assert_eq!(text_list(&app.runtime, "data_platforms").len(), 8);
    assert_eq!(text_list(&app.runtime, "data_owners").len(), 8);
    assert_eq!(text_list(&app.runtime, "data_statuses").len(), 8);
    assert_eq!(app.runtime.int("data_selected"), Some(-1));

    app.runtime.set_int("data_selected", 3).unwrap();
    app.runtime.perform("select_data").unwrap();
    assert_eq!(
        app.runtime.value("data_notice"),
        Some(&Value::Text("Buttons".to_owned()))
    );
    assert_eq!(
        app.runtime.value("data_platform_notice"),
        Some(&Value::Text("Both hosts".to_owned()))
    );
    assert_eq!(
        app.runtime.value("data_owner_notice"),
        Some(&Value::Text("Runtime".to_owned()))
    );
    assert_eq!(
        app.runtime.value("data_status_notice"),
        Some(&Value::Text("Ready".to_owned()))
    );
}

#[test]
fn control_sheet_counter_and_text_submission_actions_work() {
    let mut app = apx::load_path(&package_path()).unwrap();
    assert_eq!(app.runtime.int("presses"), Some(0));
    assert_eq!(
        app.runtime.value("input_invalid"),
        Some(&Value::Bool(false))
    );
    app.runtime.perform("increment").unwrap();
    app.runtime.perform("increment").unwrap();
    assert_eq!(app.runtime.int("presses"), Some(2));
    app.runtime.perform("reset_count").unwrap();
    assert_eq!(app.runtime.int("presses"), Some(0));

    if let Some(Value::Text(input)) = app.runtime.value_mut("input") {
        *input = "Hello, Android".to_owned();
    }
    app.runtime.perform("submit_input").unwrap();
    assert_eq!(
        app.runtime.value("echo"),
        Some(&Value::Text("Hello, Android".to_owned()))
    );
    assert_eq!(app.runtime.int("submissions"), Some(1));
    assert_eq!(
        app.runtime.value("input_invalid"),
        Some(&Value::Bool(false))
    );
    assert_eq!(
        app.runtime.value("input"),
        Some(&Value::Text(String::new()))
    );

    app.runtime.perform("submit_input").unwrap();
    assert_eq!(
        app.runtime.value("echo"),
        Some(&Value::Text("Empty input ignored.".to_owned()))
    );
    assert_eq!(app.runtime.int("submissions"), Some(1));
    assert_eq!(app.runtime.value("input_invalid"), Some(&Value::Bool(true)));
}

#[test]
fn control_sheet_list_checklist_and_table_state_work() {
    let mut app = apx::load_path(&package_path()).unwrap();

    assert_eq!(text_list(&app.runtime, "list_items").len(), 6);
    app.runtime.perform("clear_list").unwrap();
    assert!(text_list(&app.runtime, "list_items").is_empty());
    assert_eq!(app.runtime.int("list_selected"), Some(-1));
    app.runtime.perform("restore_list").unwrap();
    assert_eq!(text_list(&app.runtime, "list_items")[0], "Alpha");
    assert_eq!(app.runtime.int("list_selected"), Some(0));

    assert_eq!(
        bool_list(&app.runtime, "check_flags"),
        vec![true, false, true, false]
    );
    app.runtime.set_int("check_selected", 1).unwrap();
    app.runtime.perform("toggle_check").unwrap();
    assert_eq!(app.runtime.int("check_count"), Some(3));
    assert!(bool_list(&app.runtime, "check_flags")[1]);

    app.runtime.set_int("table_selected", 0).unwrap();
    app.runtime.perform("select_table").unwrap();
    assert_eq!(
        app.runtime.value("table_notice"),
        Some(&Value::Text("Layout passes".to_owned()))
    );
    app.runtime.perform("cycle_table").unwrap();
    assert_eq!(text_list(&app.runtime, "table_badges")[0], "Low");
    app.runtime.perform("toggle_table").unwrap();
    assert!(bool_list(&app.runtime, "table_done")[0]);
    app.runtime.perform("delete_table").unwrap();
    assert_eq!(text_list(&app.runtime, "table_items").len(), 2);
    assert_eq!(app.runtime.int("table_selected"), Some(-1));
    assert_eq!(
        app.runtime.value("table_notice"),
        Some(&Value::Text("No row selected".to_owned()))
    );
}

#[test]
fn control_sheet_invalid_index_fails_without_changing_state() {
    let mut app = apx::load_path(&package_path()).unwrap();
    let guard = app.runtime.value("guard").cloned();
    let table = app.runtime.value("table_items").cloned();
    let error = app.runtime.perform("bad_index").unwrap_err();
    assert!(format!("{error:#}").contains("out of range"));
    assert_eq!(app.runtime.value("guard").cloned(), guard);
    assert_eq!(app.runtime.value("table_items").cloned(), table);
}

#[test]
fn control_sheet_disabled_row_masks_are_declared_and_loaded() {
    let app = apx::load_path(&package_path()).unwrap();

    assert_eq!(
        bool_list(&app.runtime, "data_disabled"),
        vec![false, false, false, false, false, false, true, true]
    );
    assert_eq!(
        bool_list(&app.runtime, "list_disabled"),
        vec![false, false, false, true, false, false]
    );
    assert_eq!(
        bool_list(&app.runtime, "check_disabled"),
        vec![false, false, true, false]
    );
    assert_eq!(
        bool_list(&app.runtime, "table_disabled"),
        vec![false, false, true]
    );
}
