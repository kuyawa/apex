use std::path::Path;

use apex_appbrowser::apf::{ColorSpec, ControlRole};
use apex_appbrowser::apx;
use apex_appbrowser::script::Value;

fn set_draft(app: &mut apx::LoadedApp, text: &str) {
    if let Some(Value::Text(draft)) = app.runtime.value_mut("draft") {
        *draft = text.to_owned();
    }
}

fn clear_tasks(app: &mut apx::LoadedApp) {
    for name in ["todos", "done", "priorities"] {
        if let Some(Value::List(list)) = app.runtime.value_mut(name) {
            list.clear();
        }
    }
    app.runtime.set_int("selected", -1).unwrap();
    app.runtime.set_int("remaining", 0).unwrap();
    if let Some(Value::Text(message)) = app.runtime.value_mut("selection_message") {
        *message = "No task selected".to_owned();
    }
}

#[test]
fn todo_first_release_starts_with_the_showcase_tasks_baked_in() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("apps/v2/todo/todo.apx");
    let app = apx::load_path(&path).expect("todo.apx should load");

    assert_eq!(app.manifest.id, "net.kuyawa.todo");
    assert_eq!(
        app.runtime.value("todos"),
        Some(&Value::List(
            [
                "Ship APEX",
                "Review release notes",
                "Polish demo flow",
                "Send the invite",
                "Capture app screenshots",
                "Book a demo slot",
            ]
            .into_iter()
            .map(|text| Value::Text(text.to_owned()))
            .collect()
        ))
    );
    assert_eq!(
        app.runtime.value("done"),
        Some(&Value::List(vec![
            Value::Bool(false),
            Value::Bool(true),
            Value::Bool(false),
            Value::Bool(true),
            Value::Bool(false),
            Value::Bool(true),
        ]))
    );
    assert_eq!(
        app.runtime.value("priorities"),
        Some(&Value::List(vec![
            Value::Text("High".to_owned()),
            Value::Text("High".to_owned()),
            Value::Text("Normal".to_owned()),
            Value::Text("Normal".to_owned()),
            Value::Text("Low".to_owned()),
            Value::Text("Low".to_owned()),
        ]))
    );
    assert_eq!(app.runtime.int("remaining"), Some(3));
    assert_eq!(app.runtime.int("selected"), Some(-1));
    assert_eq!(
        app.runtime.value("selection_message"),
        Some(&Value::Text("No task selected".to_owned()))
    );
}

#[test]
fn todo_package_loads_and_actions_change_todos() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("apps/v2/todo/todo.apx");
    let mut app = apx::load_path(&path).expect("todo.apx should load");

    assert_eq!(app.manifest.id, "net.kuyawa.todo");
    clear_tasks(&mut app);
    assert_eq!(app.runtime.value("todos"), Some(&Value::List(Vec::new())));

    if let Some(Value::Text(draft)) = app.runtime.value_mut("draft") {
        *draft = "Buy milk".to_owned();
    }
    app.runtime.perform("add").unwrap();

    assert_eq!(app.runtime.int("selected"), Some(0));
    assert_eq!(app.runtime.int("remaining"), Some(1));
    assert_eq!(
        app.runtime.value("todos"),
        Some(&Value::List(vec![Value::Text("Buy milk".to_owned())]))
    );
    assert_eq!(
        app.runtime.value("done"),
        Some(&Value::List(vec![Value::Bool(false)]))
    );
    assert_eq!(
        app.runtime.value("priorities"),
        Some(&Value::List(vec![Value::Text("Normal".to_owned())]))
    );
    assert_eq!(
        app.runtime.value("selection_message"),
        Some(&Value::Text("Buy milk".to_owned()))
    );

    app.runtime.perform("delete").unwrap();
    assert_eq!(app.runtime.value("todos"), Some(&Value::List(Vec::new())));
    assert_eq!(app.runtime.value("done"), Some(&Value::List(Vec::new())));
    assert_eq!(
        app.runtime.value("priorities"),
        Some(&Value::List(Vec::new()))
    );
    assert_eq!(app.runtime.int("selected"), Some(-1));
    assert_eq!(app.runtime.int("remaining"), Some(0));
    assert_eq!(
        app.runtime.value("selection_message"),
        Some(&Value::Text("No task selected".to_owned()))
    );
}

#[test]
fn todo_layout_references_expected_state_and_actions() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("apps/v2/todo/todo.apx");
    let app = apx::load_path(&path).unwrap();

    assert_eq!(
        app.layout.referenced_bindings(),
        vec![
            "draft",
            "todos",
            "selected",
            "done",
            "priorities",
            "remaining",
            "selection_message",
        ]
    );
    assert_eq!(
        app.layout.referenced_actions(),
        vec![
            "add",
            "add",
            "toggle",
            "delete",
            "cycle_priority",
            "select",
            "clear_completed",
            "delete"
        ]
    );
}

#[test]
fn todo_can_complete_undo_remove_and_clear_completed_tasks() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("apps/v2/todo/todo.apx");
    let mut app = apx::load_path(&path).unwrap();
    clear_tasks(&mut app);

    set_draft(&mut app, "Buy milk");
    app.runtime.perform("add").unwrap();
    set_draft(&mut app, "Walk dog");
    app.runtime.perform("add").unwrap();
    assert_eq!(app.runtime.int("remaining"), Some(2));
    assert_eq!(app.runtime.int("selected"), Some(1));

    app.runtime.perform("toggle").unwrap(); // Walk dog -> done
    assert_eq!(
        app.runtime.value("done"),
        Some(&Value::List(vec![Value::Bool(false), Value::Bool(true)]))
    );
    assert_eq!(app.runtime.int("remaining"), Some(1));

    app.runtime.perform("toggle").unwrap(); // undo
    assert_eq!(
        app.runtime.value("done"),
        Some(&Value::List(vec![Value::Bool(false), Value::Bool(false)]))
    );
    assert_eq!(app.runtime.int("remaining"), Some(2));
    assert_eq!(
        app.runtime.value("priorities"),
        Some(&Value::List(vec![
            Value::Text("Normal".to_owned()),
            Value::Text("Normal".to_owned()),
        ]))
    );

    set_draft(&mut app, "Read docs");
    app.runtime.perform("add").unwrap();
    assert_eq!(app.runtime.int("selected"), Some(2));
    app.runtime.perform("toggle").unwrap(); // Read docs -> done
    assert_eq!(app.runtime.int("remaining"), Some(2));

    app.runtime.perform("delete").unwrap(); // remove Read docs
    assert_eq!(
        app.runtime.value("todos"),
        Some(&Value::List(vec![
            Value::Text("Buy milk".to_owned()),
            Value::Text("Walk dog".to_owned()),
        ]))
    );
    assert_eq!(app.runtime.int("selected"), Some(-1));
    assert_eq!(app.runtime.int("remaining"), Some(2));

    app.runtime.set_int("selected", 0).unwrap();
    app.runtime.perform("toggle").unwrap(); // Buy milk -> done
    assert_eq!(app.runtime.int("remaining"), Some(1));
    app.runtime.perform("clear_completed").unwrap();
    assert_eq!(
        app.runtime.value("todos"),
        Some(&Value::List(vec![Value::Text("Walk dog".to_owned())]))
    );
    assert_eq!(
        app.runtime.value("done"),
        Some(&Value::List(vec![Value::Bool(false)]))
    );
    assert_eq!(
        app.runtime.value("priorities"),
        Some(&Value::List(vec![Value::Text("Normal".to_owned())]))
    );
    assert_eq!(app.runtime.int("selected"), Some(-1));
    assert_eq!(app.runtime.int("remaining"), Some(1));
    assert_eq!(
        app.runtime.value("selection_message"),
        Some(&Value::Text("No task selected".to_owned()))
    );
}

#[test]
fn todo_priorities_cycle_and_selection_message_tracks_the_selected_task() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("apps/v2/todo/todo.apx");
    let mut app = apx::load_path(&path).unwrap();
    clear_tasks(&mut app);

    set_draft(&mut app, "Buy milk");
    app.runtime.perform("add").unwrap();
    set_draft(&mut app, "Walk dog");
    app.runtime.perform("add").unwrap();

    assert_eq!(app.runtime.int("selected"), Some(1));
    assert_eq!(
        app.runtime.value("selection_message"),
        Some(&Value::Text("Walk dog".to_owned()))
    );
    for expected in ["High", "Low", "Normal"] {
        app.runtime.perform("cycle_priority").unwrap();
        assert_eq!(
            app.runtime.value("priorities"),
            Some(&Value::List(vec![
                Value::Text("Normal".to_owned()),
                Value::Text(expected.to_owned()),
            ]))
        );
    }

    app.runtime.set_int("selected", 0).unwrap();
    app.runtime.perform("select").unwrap();
    assert_eq!(
        app.runtime.value("selection_message"),
        Some(&Value::Text("Buy milk".to_owned()))
    );
}

#[test]
fn todo_v2_uses_theme_defaults_and_only_specific_formats() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("apps/v2/todo/todo.apx");
    let app = apx::load_path(&path).unwrap();

    assert_eq!(app.manifest.version, "0.2.0");
    assert!(app.formats.is_themed());
    assert!(
        app.formats.get("page").is_none(),
        "page uses the host default"
    );
    assert!(
        app.formats.get("input").is_none(),
        "field uses the host default"
    );
    assert!(
        app.formats.get("table").is_none(),
        "table uses the host default"
    );
    assert_eq!(
        app.layout
            .referenced_formats()
            .into_iter()
            .collect::<std::collections::BTreeSet<_>>(),
        [
            "button",
            "caption",
            "danger_button",
            "eyebrow",
            "footer",
            "primary_button",
            "title"
        ]
        .into_iter()
        .collect::<std::collections::BTreeSet<_>>()
    );
    assert_eq!(
        app.formats.get("primary_button").unwrap().role,
        Some(ControlRole::Primary)
    );
    assert_eq!(
        app.formats.get("danger_button").unwrap().role,
        Some(ControlRole::Destructive)
    );
    assert_eq!(app.formats.get("eyebrow").unwrap().weight, Some(600));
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
}
