use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

use crate::apx::LoadedApp;
use crate::script::Value;

pub const TODO_APP_ID: &str = "net.kuyawa.todo";
const TODO_STORE_VERSION: u32 = 1;
const NO_TASK_SELECTED: &str = "No task selected";

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct TaskDocument {
    version: u32,
    tasks: Vec<TaskRecord>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct TaskRecord {
    text: String,
    done: bool,
    priority: String,
}

/// Temporary ToDo-specific persistence until AppCapabilities defines real
/// app storage. The path is host-owned; no app code chooses or sees it.
#[derive(Debug)]
pub struct TodoStore {
    path: PathBuf,
    last_snapshot: String,
}

impl TodoStore {
    pub fn open(app: &mut LoadedApp) -> Result<Self> {
        let path = todo_file_path(&app.manifest.id)
            .context("could not determine the ToDo task-file location")?;
        if app.manifest.id == "net.kuyawa.todo"
            && !path.exists()
            && let Some(legacy) = todo_file_path("net.kuyawa.todo2")
            && legacy.is_file()
        {
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).with_context(|| {
                    format!("creating ToDo data directory {}", parent.display())
                })?;
            }
            fs::copy(&legacy, &path).with_context(|| {
                format!(
                    "migrating ToDo tasks from {} to {}",
                    legacy.display(),
                    path.display()
                )
            })?;
        }
        Self::open_at(app, path)
    }

    pub fn open_at(app: &mut LoadedApp, path: PathBuf) -> Result<Self> {
        if path.exists() {
            let text = fs::read_to_string(&path)
                .with_context(|| format!("reading ToDo tasks from {}", path.display()))?;
            restore_from_json(app, &text)
                .with_context(|| format!("loading ToDo tasks from {}", path.display()))?;
        }

        let last_snapshot = snapshot_json(app)?;
        Ok(Self {
            path,
            last_snapshot,
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn save_if_changed(&mut self, app: &LoadedApp) -> Result<bool> {
        let json = snapshot_json(app)?;
        if json == self.last_snapshot {
            return Ok(false);
        }
        write_atomically(&self.path, &json)?;
        self.last_snapshot = json;
        Ok(true)
    }
}

fn todo_file_path(app_id: &str) -> Option<PathBuf> {
    if let Some(path) = env::var_os("APEX_TODO_STORE") {
        return Some(PathBuf::from(path));
    }
    let app_data_root = if cfg!(target_os = "macos") {
        env::var_os("HOME").map(|home| PathBuf::from(home).join("Library/Application Support/APEX"))
    } else if cfg!(target_os = "windows") {
        env::var_os("APPDATA").map(|app_data| PathBuf::from(app_data).join("APEX"))
    } else {
        env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share")))
            .map(|base| base.join("APEX"))
    }?;
    Some(app_data_root.join(app_id).join("tasks.json"))
}

fn snapshot_json(app: &LoadedApp) -> Result<String> {
    let document = TaskDocument {
        version: TODO_STORE_VERSION,
        tasks: task_records(app)?,
    };
    let mut json =
        serde_json::to_string_pretty(&document).context("serializing ToDo tasks as JSON")?;
    json.push('\n');
    Ok(json)
}

fn task_records(app: &LoadedApp) -> Result<Vec<TaskRecord>> {
    let todos = value_list(app, "todos")?;
    let done = value_list(app, "done")?;
    let priorities = value_list(app, "priorities")?;
    if done.len() != todos.len() || priorities.len() != todos.len() {
        bail!("ToDo's task lists are not aligned");
    }

    let mut tasks = Vec::with_capacity(todos.len());
    for (index, todo) in todos.iter().enumerate() {
        let text = match todo {
            Value::Text(text) => text.clone(),
            other => bail!("ToDo task {index} is {}, not text", other.type_name()),
        };
        let is_done = match &done[index] {
            Value::Bool(done) => *done,
            other => bail!("ToDo done flag {index} is {}, not bool", other.type_name()),
        };
        let priority = match &priorities[index] {
            Value::Text(priority) => priority.clone(),
            other => bail!("ToDo priority {index} is {}, not text", other.type_name()),
        };
        tasks.push(TaskRecord {
            text,
            done: is_done,
            priority,
        });
    }
    Ok(tasks)
}

fn restore_from_json(app: &mut LoadedApp, json: &str) -> Result<()> {
    let document: TaskDocument = serde_json::from_str(json).context("parsing tasks.json")?;
    if document.version != TODO_STORE_VERSION {
        bail!(
            "unsupported tasks.json version {}; expected {TODO_STORE_VERSION}",
            document.version
        );
    }

    let mut todos = Vec::with_capacity(document.tasks.len());
    let mut done = Vec::with_capacity(document.tasks.len());
    let mut priorities = Vec::with_capacity(document.tasks.len());
    let mut remaining = 0_i64;
    for (index, task) in document.tasks.into_iter().enumerate() {
        if !matches!(task.priority.as_str(), "High" | "Normal" | "Low") {
            bail!(
                "task {} has invalid priority `{}`; expected High, Normal, or Low",
                index + 1,
                task.priority
            );
        }
        todos.push(Value::Text(task.text));
        done.push(Value::Bool(task.done));
        priorities.push(Value::Text(task.priority));
        if !task.done {
            remaining += 1;
        }
    }

    replace_list(app, "todos", todos)?;
    replace_list(app, "done", done)?;
    replace_list(app, "priorities", priorities)?;
    app.runtime.set_int("remaining", remaining)?;
    app.runtime.set_int("selected", -1)?;
    replace_text(app, "selection_message", NO_TASK_SELECTED)?;
    replace_text(app, "draft", "")?;
    Ok(())
}

fn value_list<'a>(app: &'a LoadedApp, name: &str) -> Result<&'a [Value]> {
    match app.runtime.value(name) {
        Some(Value::List(values)) => Ok(values),
        Some(other) => bail!("ToDo state `{name}` is {}, not a list", other.type_name()),
        None => bail!("ToDo state `{name}` is missing"),
    }
}

fn replace_list(app: &mut LoadedApp, name: &str, values: Vec<Value>) -> Result<()> {
    match app.runtime.value_mut(name) {
        Some(Value::List(slot)) => {
            *slot = values;
            Ok(())
        }
        Some(other) => bail!("ToDo state `{name}` is {}, not a list", other.type_name()),
        None => bail!("ToDo state `{name}` is missing"),
    }
}

fn replace_text(app: &mut LoadedApp, name: &str, value: &str) -> Result<()> {
    match app.runtime.value_mut(name) {
        Some(Value::Text(slot)) => {
            slot.clear();
            slot.push_str(value);
            Ok(())
        }
        Some(other) => bail!("ToDo state `{name}` is {}, not text", other.type_name()),
        None => bail!("ToDo state `{name}` is missing"),
    }
}

fn write_atomically(path: &Path, json: &str) -> Result<()> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)
            .with_context(|| format!("creating ToDo data directory {}", parent.display()))?;
    }
    let temporary = path.with_extension(format!("{}.tmp", std::process::id()));
    fs::write(&temporary, json)
        .with_context(|| format!("writing ToDo tasks to {}", temporary.display()))?;
    if let Err(error) = fs::rename(&temporary, path) {
        let _ = fs::remove_file(&temporary);
        return Err(error).with_context(|| format!("replacing {}", path.display()));
    }
    Ok(())
}
