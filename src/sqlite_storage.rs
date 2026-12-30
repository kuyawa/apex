use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

use anyhow::{Context, Result, bail};
use rusqlite::types::ValueRef;
use rusqlite::{Connection, params_from_iter};

use crate::script::Value;

static DB: OnceLock<Mutex<Option<Connection>>> = OnceLock::new();

fn cell() -> &'static Mutex<Option<Connection>> {
    DB.get_or_init(|| Mutex::new(None))
}

pub fn is_open() -> bool {
    cell().lock().is_ok_and(|db| db.is_some())
}

pub fn close() {
    if let Ok(mut db) = cell().lock() {
        *db = None;
    }
}

pub fn open(app_id: &str) -> Result<PathBuf> {
    let path = database_path(app_id)
        .context("could not determine the app-private SQLite database location")?;
    if app_id == "net.kuyawa.expenses"
        && !path.exists()
        && let Some(legacy) = database_path("net.kuyawa.expensesdb")
        && legacy != path
        && legacy.is_file()
    {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .with_context(|| format!("creating SQLite directory {}", parent.display()))?;
        }
        fs::copy(&legacy, &path).with_context(|| {
            format!(
                "migrating Expenses database from {} to {}",
                legacy.display(),
                path.display()
            )
        })?;
    }
    open_at(&path)?;
    Ok(path)
}

pub fn open_at(path: &Path) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("creating database directory {}", parent.display()))?;
    }
    let connection = Connection::open(path)
        .with_context(|| format!("opening SQLite database {}", path.display()))?;
    connection
        .execute_batch("PRAGMA foreign_keys = ON; PRAGMA busy_timeout = 2000;")
        .context("configuring SQLite connection")?;
    *cell()
        .lock()
        .map_err(|_| anyhow::anyhow!("SQLite connection lock poisoned"))? = Some(connection);
    Ok(())
}

fn database_path(app_id: &str) -> Option<PathBuf> {
    if let Some(path) = env::var_os("APEX_SQLITE_DB") {
        return Some(PathBuf::from(path));
    }
    let root = if cfg!(target_os = "macos") {
        env::var_os("HOME").map(|home| PathBuf::from(home).join("Library/Application Support/APEX"))
    } else if cfg!(target_os = "windows") {
        env::var_os("APPDATA").map(|appdata| PathBuf::from(appdata).join("APEX"))
    } else {
        env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share")))
            .map(|base| base.join("APEX"))
    }?;
    Some(root.join(app_id).join("expenses.sqlite"))
}

fn to_rusqlite(value: &Value) -> Result<rusqlite::types::Value> {
    Ok(match value {
        Value::Int(value) => rusqlite::types::Value::Integer(*value),
        Value::Text(value) => rusqlite::types::Value::Text(value.clone()),
        Value::Bool(value) => rusqlite::types::Value::Integer(i64::from(*value)),
        Value::List(_) => bail!("SQLite parameters cannot be lists"),
    })
}

pub fn execute(sql: &str, params: &[Value]) -> Result<i64> {
    let bound: Vec<rusqlite::types::Value> =
        params.iter().map(to_rusqlite).collect::<Result<Vec<_>>>()?;
    let guard = cell()
        .lock()
        .map_err(|_| anyhow::anyhow!("SQLite connection lock poisoned"))?;
    let Some(connection) = guard.as_ref() else {
        bail!("SQLite storage is not open");
    };
    let changed = connection
        .execute(sql, params_from_iter(bound.iter()))
        .with_context(|| format!("SQLite exec failed: {sql}"))?;
    Ok(changed as i64)
}

pub fn query(sql: &str, params: &[Value]) -> Result<Vec<Vec<Value>>> {
    let bound: Vec<rusqlite::types::Value> =
        params.iter().map(to_rusqlite).collect::<Result<Vec<_>>>()?;
    let guard = cell()
        .lock()
        .map_err(|_| anyhow::anyhow!("SQLite connection lock poisoned"))?;
    let Some(connection) = guard.as_ref() else {
        bail!("SQLite storage is not open");
    };
    let mut statement = connection
        .prepare(sql)
        .with_context(|| format!("SQLite prepare failed: {sql}"))?;
    let column_count = statement.column_count();
    let mut rows = statement
        .query(params_from_iter(bound.iter()))
        .with_context(|| format!("SQLite query failed: {sql}"))?;
    let mut result = Vec::new();
    while let Some(row) = rows.next().context("reading SQLite row")? {
        let mut values = Vec::with_capacity(column_count);
        for index in 0..column_count {
            let value = match row.get_ref(index).context("reading SQLite column")? {
                ValueRef::Null => Value::Text(String::new()),
                ValueRef::Integer(value) => Value::Int(value),
                ValueRef::Real(value) => Value::Text(value.to_string()),
                ValueRef::Text(bytes) => Value::Text(
                    std::str::from_utf8(bytes)
                        .context("SQLite text is not UTF-8")?
                        .to_owned(),
                ),
                ValueRef::Blob(_) => bail!("SQLite BLOB values are not supported by AppScript"),
            };
            values.push(value);
        }
        result.push(values);
    }
    Ok(result)
}
