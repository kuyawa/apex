use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use apex_core::apx;
use apex_core::script::Value;
use apex_core::todo_store::TodoStore;
use serde_json::json;

fn set_draft(app: &mut apx::LoadedApp, text: &str) {
    if let Some(Value::Text(draft)) = app.runtime.value_mut("draft") {
        *draft = text.to_owned();
    }
}

struct TempStore {
    path: PathBuf,
}

impl TempStore {
    fn new(name: &str) -> Self {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let directory = std::env::temp_dir().join(format!(
            "apex-todo-store-{name}-{}-{unique}",
            std::process::id()
        ));
        fs::create_dir_all(&directory).unwrap();
        Self {
            path: directory.join("tasks.json"),
        }
    }
}

impl Drop for TempStore {
    fn drop(&mut self) {
        if let Some(directory) = self.path.parent() {
            let _ = fs::remove_dir_all(directory);
        }
    }
}

fn load_todo() -> apx::LoadedApp {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("apps/v2/todo/todo.apx");
    apx::load_path(&path).unwrap()
}

#[test]
fn todo_json_store_round_trips_tasks_and_recomputes_remaining() {
    let temp = TempStore::new("roundtrip");
    let mut app = load_todo();
    assert_eq!(app.manifest.id, "net.kuyawa.todo");
    let mut store = TodoStore::open_at(&mut app, temp.path.clone()).unwrap();
    assert!(!store.save_if_changed(&app).unwrap());
    assert!(!temp.path.exists());

    set_draft(&mut app, "Buy milk");
    app.runtime.perform("add").unwrap();
    app.runtime.perform("cycle_priority").unwrap(); // High

    set_draft(&mut app, "Walk dog");
    app.runtime.perform("add").unwrap();
    app.runtime.perform("cycle_priority").unwrap(); // High
    app.runtime.perform("toggle").unwrap(); // done

    set_draft(&mut app, "Read docs");
    app.runtime.perform("add").unwrap(); // Normal

    assert!(store.save_if_changed(&app).unwrap());
    assert!(!store.save_if_changed(&app).unwrap());

    let document: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&temp.path).unwrap()).unwrap();
    assert_eq!(
        document,
        json!({
            "version": 1,
            "tasks": [
                {"text": "Buy milk", "done": false, "priority": "High"},
                {"text": "Walk dog", "done": true, "priority": "High"},
                {"text": "Read docs", "done": false, "priority": "Normal"}
            ]
        })
    );

    let mut reloaded = load_todo();
    let mut reloaded_store = TodoStore::open_at(&mut reloaded, temp.path.clone()).unwrap();
    assert_eq!(
        reloaded.runtime.value("todos"),
        Some(&Value::List(vec![
            Value::Text("Buy milk".to_owned()),
            Value::Text("Walk dog".to_owned()),
            Value::Text("Read docs".to_owned()),
        ]))
    );
    assert_eq!(
        reloaded.runtime.value("done"),
        Some(&Value::List(vec![
            Value::Bool(false),
            Value::Bool(true),
            Value::Bool(false),
        ]))
    );
    assert_eq!(
        reloaded.runtime.value("priorities"),
        Some(&Value::List(vec![
            Value::Text("High".to_owned()),
            Value::Text("High".to_owned()),
            Value::Text("Normal".to_owned()),
        ]))
    );
    assert_eq!(reloaded.runtime.int("remaining"), Some(2));
    assert_eq!(reloaded.runtime.int("selected"), Some(-1));
    assert_eq!(
        reloaded.runtime.value("selection_message"),
        Some(&Value::Text("No task selected".to_owned()))
    );
    assert!(!reloaded_store.save_if_changed(&reloaded).unwrap());
}

#[test]
fn todo_json_store_writes_only_when_task_data_changes() {
    let temp = TempStore::new("changes");
    let mut app = load_todo();
    let mut store = TodoStore::open_at(&mut app, temp.path.clone()).unwrap();
    assert_eq!(store.path(), temp.path.as_path());

    set_draft(&mut app, "One task");
    app.runtime.perform("add").unwrap();
    assert!(store.save_if_changed(&app).unwrap());
    assert!(temp.path.exists());
    assert!(!store.save_if_changed(&app).unwrap());

    // Selection and footer text are ephemeral; they do not dirty the task file.
    app.runtime.set_int("selected", -1).unwrap();
    if let Some(Value::Text(message)) = app.runtime.value_mut("selection_message") {
        message.push_str(" changed");
    }
    assert!(!store.save_if_changed(&app).unwrap());

    app.runtime.set_int("selected", 0).unwrap();
    app.runtime.perform("toggle").unwrap();
    assert!(store.save_if_changed(&app).unwrap());
    assert!(!store.save_if_changed(&app).unwrap());
    let document: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&temp.path).unwrap()).unwrap();
    assert_eq!(document["tasks"][0]["done"], true);
}

#[test]
fn todo_json_store_rejects_invalid_json_without_mutating_state() {
    let temp = TempStore::new("invalid");
    fs::write(&temp.path, "{ this is not json").unwrap();

    let mut app = load_todo();
    let result = TodoStore::open_at(&mut app, temp.path.clone());
    let error = match result {
        Ok(_) => panic!("invalid JSON should not open"),
        Err(error) => format!("{error:#}"),
    };
    assert!(error.contains("parsing tasks.json"), "{error}");
    assert_eq!(app.runtime.value("todos"), Some(&Value::List(Vec::new())));
    assert_eq!(app.runtime.int("selected"), Some(-1));
    assert_eq!(app.runtime.int("remaining"), Some(0));
}
