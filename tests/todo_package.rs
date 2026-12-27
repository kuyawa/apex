use std::path::Path;

use apex_appbrowser::apx;
use apex_appbrowser::script::Value;

#[test]
fn todo_package_loads_and_actions_change_todos() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("apps/todo/todo.apx");
    let mut app = apx::load_path(&path).expect("todo.apx should load");

    assert_eq!(app.manifest.id, "dev.apex.todo");
    assert_eq!(app.runtime.value("todos"), Some(&Value::List(Vec::new())));

    if let Some(Value::Text(draft)) = app.runtime.value_mut("draft") {
        *draft = "Buy milk".to_owned();
    }
    app.runtime.perform("add").unwrap();

    assert_eq!(app.runtime.int("selected"), Some(0));
    assert_eq!(
        app.runtime.value("todos"),
        Some(&Value::List(vec![Value::Text("Buy milk".to_owned())]))
    );

    app.runtime.perform("delete").unwrap();
    assert_eq!(app.runtime.value("todos"), Some(&Value::List(Vec::new())));
    assert_eq!(app.runtime.int("selected"), Some(-1));
}

#[test]
fn todo_layout_references_expected_state_and_actions() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("apps/todo/todo.apx");
    let app = apx::load_path(&path).unwrap();

    assert_eq!(
        app.layout.referenced_bindings(),
        vec!["draft", "todos", "selected"]
    );
    assert_eq!(
        app.layout.referenced_actions(),
        vec!["add", "add", "delete"]
    );
}
