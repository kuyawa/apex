use std::path::Path;

use apex_appbrowser::apx;
use apex_appbrowser::script::{Runtime, Value};
use apex_appbrowser::sqlite_storage;

fn package_path() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("apps/v2/expenses-database/expenses-database.apx")
}

fn text(runtime: &Runtime, name: &str) -> String {
    match runtime.value(name) {
        Some(Value::Text(value)) => value.clone(),
        other => panic!("{name} is not text: {other:?}"),
    }
}

fn ints(runtime: &Runtime, name: &str) -> Vec<i64> {
    match runtime.value(name) {
        Some(Value::List(values)) => values
            .iter()
            .map(|value| match value {
                Value::Int(value) => *value,
                other => panic!("{name} has non-integer item: {other:?}"),
            })
            .collect(),
        other => panic!("{name} is not a list: {other:?}"),
    }
}

fn set_text(runtime: &mut Runtime, name: &str, value: &str) {
    *runtime.value_mut(name).expect("state exists") = Value::Text(value.to_string());
}

fn flag(runtime: &Runtime, name: &str) -> bool {
    match runtime.value(name) {
        Some(Value::Bool(value)) => *value,
        other => panic!("{name} is not bool: {other:?}"),
    }
}

#[test]
fn expenses_database_sqlite_module_persists_add_edit_delete() {
    let db = std::env::temp_dir().join(format!(
        "apex-expenses-db-test-{}.sqlite",
        std::process::id()
    ));
    let _ = std::fs::remove_file(&db);
    sqlite_storage::open_at(&db).expect("open temp SQLite database");

    let mut app = apx::load_path(&package_path()).expect("Expenses Database loads");
    assert_eq!(app.manifest.id, "net.kuyawa.expensesdb");
    assert_eq!(app.manifest.permissions, vec!["storage".to_string()]);
    assert_eq!(app.manifest.modules.len(), 1);
    assert_eq!(app.manifest.modules[0].name, "sqlite");
    assert!(
        app.manifest.modules[0]
            .capabilities
            .contains(&"storage".to_string())
    );
    let runtime = &mut app.runtime;
    assert!(!flag(runtime, "storage_ready"));
    assert!(ints(runtime, "ids").is_empty());
    assert!(text(runtime, "message").contains("Storage not granted"));

    runtime
        .perform("on_open")
        .expect("on_open creates and loads the database");
    assert!(flag(runtime, "storage_ready"));
    assert_eq!(ints(runtime, "ids").len(), 6);
    let dates = match runtime.value("dates") {
        Some(Value::List(v)) => v.clone(),
        _ => vec![],
    };
    assert_eq!(dates[0], Value::Text("2026-12-15".to_string()));
    assert_eq!(
        text(runtime, "list_summary"),
        "6  records  ·  $63.20  total"
    );

    runtime.perform("begin_add").unwrap();
    set_text(runtime, "draft_amount", "$12.50");
    set_text(runtime, "draft_category", "Books");
    set_text(runtime, "draft_date", "2026-12-20");
    set_text(runtime, "draft_note", "Notebook");
    runtime.perform("save_expense").expect("insert expense");
    assert_eq!(ints(runtime, "amounts").len(), 7);
    assert_eq!(
        text(runtime, "list_summary"),
        "7  records  ·  $75.70  total"
    );
    assert!(flag(runtime, "showing_list"));
    let new_id = ints(runtime, "ids")[0];

    sqlite_storage::close();
    sqlite_storage::open_at(&db).unwrap();
    let mut reopened = apx::load_path(&package_path()).unwrap();
    reopened.runtime.perform("on_open").unwrap();
    assert_eq!(ints(&reopened.runtime, "ids").len(), 7);
    assert_eq!(ints(&reopened.runtime, "ids")[0], new_id);
    let reopened_runtime = &mut reopened.runtime;
    reopened_runtime.set_int("selected", 0).unwrap();
    reopened_runtime.perform("row_selected").unwrap();
    reopened_runtime.perform("begin_edit").unwrap();
    assert_eq!(reopened_runtime.int("editing"), Some(new_id));
    set_text(reopened_runtime, "draft_amount", "20.00");
    set_text(reopened_runtime, "draft_category", "Office");
    reopened_runtime.perform("save_expense").unwrap();
    assert_eq!(
        text(reopened_runtime, "list_summary"),
        "7  records  ·  $83.20  total"
    );
    reopened_runtime.set_int("selected", 0).unwrap();
    reopened_runtime.perform("row_selected").unwrap();
    reopened_runtime.perform("delete_selected").unwrap();
    assert_eq!(ints(reopened_runtime, "ids").len(), 6);
    assert_eq!(
        text(reopened_runtime, "list_summary"),
        "6  records  ·  $63.20  total"
    );

    sqlite_storage::close();
    let mut denied = apx::load_path(&package_path()).unwrap();
    assert!(!flag(&denied.runtime, "storage_ready"));
    assert!(text(&denied.runtime, "message").contains("Storage not granted"));
    denied.runtime.perform("begin_add").unwrap();
    assert!(!flag(&denied.runtime, "showing_form"));
    assert!(text(&denied.runtime, "message").contains("Storage not granted"));
    sqlite_storage::close();
    let _ = std::fs::remove_file(db);
}
