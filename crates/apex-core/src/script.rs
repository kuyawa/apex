use std::collections::{HashMap, HashSet};

use anyhow::{Context, Result, bail};

use crate::lexer::{Cursor, Token, TokenKind, lex};

/// Canonical AppScript-facing host APIs. Keep this list in sync with
/// docs/apex-api.json and the Kotlin interpreter.
pub const APEX_FUNCTIONS: &[&str] = &[
    "apex.canvas.event",
    "apex.canvas.size",
    "apex.camera.capture",
    "apex.image.decode_qr",
    "apex.feed.fetch",
    "apex.image.info",
    "apex.lan.profile_name",
    "apex.lan.profile_set",
    "apex.lan.send",
    "apex.browser.open_url",
    "apex.image.pick",
    "apex.image.picked_path",
    "apex.sqlite.exec",
    "apex.sqlite.query",
    "apex.support.image_labels",
    "apex.support.images",
];
/// Reserved action names handled by AppView itself.
pub const APEX_ACTIONS: &[&str] = &["apex.theme.toggle_contrast", "apex.theme.cycle"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    Int(i64),
    Text(String),
    Bool(bool),
    List(Vec<Value>),
}

impl Value {
    pub fn type_name(&self) -> &'static str {
        match self {
            Value::Int(_) => "integer",
            Value::Text(_) => "text",
            Value::Bool(_) => "bool",
            Value::List(_) => "list",
        }
    }

    pub fn display_text(&self) -> Option<String> {
        match self {
            Value::Int(value) => Some(value.to_string()),
            Value::Text(value) => Some(value.clone()),
            Value::Bool(value) => Some(value.to_string()),
            Value::List(_) => None,
        }
    }
}

fn expect_int(value: &Value, what: &str) -> Result<i64> {
    match value {
        Value::Int(value) => Ok(*value),
        other => bail!("{what}: expected integer, got {}", other.type_name()),
    }
}

fn expect_bool(value: &Value, what: &str) -> Result<bool> {
    match value {
        Value::Bool(value) => Ok(*value),
        other => bail!("{what}: expected bool, got {}", other.type_name()),
    }
}

fn expect_list<'a>(value: &'a Value, what: &str) -> Result<&'a [Value]> {
    match value {
        Value::List(items) => Ok(items),
        other => bail!("{what}: expected list, got {}", other.type_name()),
    }
}

fn eval_int_binary(
    left: &Expr,
    right: &Expr,
    state: &HashMap<String, Value>,
    functions: &HashMap<String, Function>,
    symbol: &str,
    operation: impl FnOnce(i64, i64) -> Option<i64>,
) -> Result<Value> {
    let left_value = expect_int(
        &left.eval(state, functions)?,
        &format!("left operand of `{symbol}`"),
    )?;
    let right_value = expect_int(
        &right.eval(state, functions)?,
        &format!("right operand of `{symbol}`"),
    )?;
    Ok(Value::Int(
        operation(left_value, right_value)
            .with_context(|| format!("integer overflow in `{symbol}`"))?,
    ))
}

fn eval_int_comparison(
    left: &Expr,
    right: &Expr,
    state: &HashMap<String, Value>,
    functions: &HashMap<String, Function>,
    symbol: &str,
    comparison: impl FnOnce(i64, i64) -> bool,
) -> Result<Value> {
    let left_value = expect_int(
        &left.eval(state, functions)?,
        &format!("left operand of `{symbol}`"),
    )?;
    let right_value = expect_int(
        &right.eval(state, functions)?,
        &format!("right operand of `{symbol}`"),
    )?;
    Ok(Value::Bool(comparison(left_value, right_value)))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expr {
    Int(i64),
    Text(String),
    Bool(bool),
    List(Vec<Expr>),
    Var(String),
    Neg(Box<Expr>),
    Add(Box<Expr>, Box<Expr>),
    Sub(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    Div(Box<Expr>, Box<Expr>),
    Eq(Box<Expr>, Box<Expr>),
    Ne(Box<Expr>, Box<Expr>),
    Lt(Box<Expr>, Box<Expr>),
    Le(Box<Expr>, Box<Expr>),
    Gt(Box<Expr>, Box<Expr>),
    Ge(Box<Expr>, Box<Expr>),
    Call { name: String, args: Vec<Expr> },
}

impl Expr {
    fn eval(
        &self,
        state: &HashMap<String, Value>,
        functions: &HashMap<String, Function>,
    ) -> Result<Value> {
        match self {
            Expr::Int(value) => Ok(Value::Int(*value)),
            Expr::Text(value) => Ok(Value::Text(value.clone())),
            Expr::Bool(value) => Ok(Value::Bool(*value)),
            Expr::List(items) => {
                let values = items
                    .iter()
                    .map(|item| item.eval(state, functions))
                    .collect::<Result<Vec<_>>>()?;
                Ok(Value::List(values))
            }
            Expr::Var(name) => state
                .get(name)
                .cloned()
                .with_context(|| format!("unknown state variable `{name}`")),
            Expr::Neg(inner) => {
                let value = expect_int(&inner.eval(state, functions)?, "negation")?;
                Ok(Value::Int(
                    value
                        .checked_neg()
                        .context("integer overflow in negation")?,
                ))
            }
            Expr::Add(left, right) => {
                eval_int_binary(left, right, state, functions, "+", i64::checked_add)
            }
            Expr::Sub(left, right) => {
                eval_int_binary(left, right, state, functions, "-", i64::checked_sub)
            }
            Expr::Mul(left, right) => {
                eval_int_binary(left, right, state, functions, "*", i64::checked_mul)
            }
            Expr::Div(left, right) => {
                let left_value = expect_int(&left.eval(state, functions)?, "left operand of `/`")?;
                let right_value =
                    expect_int(&right.eval(state, functions)?, "right operand of `/`")?;
                if right_value == 0 {
                    bail!("division by zero");
                }
                Ok(Value::Int(
                    left_value
                        .checked_div(right_value)
                        .context("integer overflow in `/`")?,
                ))
            }
            Expr::Eq(left, right) => Ok(Value::Bool(
                left.eval(state, functions)? == right.eval(state, functions)?,
            )),
            Expr::Ne(left, right) => Ok(Value::Bool(
                left.eval(state, functions)? != right.eval(state, functions)?,
            )),
            Expr::Lt(left, right) => {
                eval_int_comparison(left, right, state, functions, "<", |a, b| a < b)
            }
            Expr::Le(left, right) => {
                eval_int_comparison(left, right, state, functions, "<=", |a, b| a <= b)
            }
            Expr::Gt(left, right) => {
                eval_int_comparison(left, right, state, functions, ">", |a, b| a > b)
            }
            Expr::Ge(left, right) => {
                eval_int_comparison(left, right, state, functions, ">=", |a, b| a >= b)
            }
            Expr::Call { name, args } => {
                let values = args
                    .iter()
                    .map(|argument| argument.eval(state, functions))
                    .collect::<Result<Vec<_>>>()?;
                if let Some(function) = functions.get(name) {
                    call_function(function, &values, state, functions)
                } else {
                    eval_call(name, &values)
                }
            }
        }
    }

    fn collect_vars(&self, vars: &mut HashSet<String>) {
        match self {
            Expr::Int(_) | Expr::Text(_) | Expr::Bool(_) => {}
            Expr::List(items) => {
                for item in items {
                    item.collect_vars(vars);
                }
            }
            Expr::Var(name) => {
                vars.insert(name.clone());
            }
            Expr::Neg(inner) => inner.collect_vars(vars),
            Expr::Add(left, right)
            | Expr::Sub(left, right)
            | Expr::Mul(left, right)
            | Expr::Div(left, right)
            | Expr::Eq(left, right)
            | Expr::Ne(left, right)
            | Expr::Lt(left, right)
            | Expr::Le(left, right)
            | Expr::Gt(left, right)
            | Expr::Ge(left, right) => {
                left.collect_vars(vars);
                right.collect_vars(vars);
            }
            Expr::Call { args, .. } => {
                for argument in args {
                    argument.collect_vars(vars);
                }
            }
        }
    }
}

fn call_function(
    function: &Function,
    args: &[Value],
    state: &HashMap<String, Value>,
    functions: &HashMap<String, Function>,
) -> Result<Value> {
    if args.len() != function.params.len() {
        bail!(
            "function expects {} argument(s), got {}",
            function.params.len(),
            args.len()
        );
    }
    let mut locals = state.clone();
    for (name, value) in function.params.iter().zip(args) {
        locals.insert(name.clone(), value.clone());
    }
    for statement in &function.body {
        execute_statement(statement, &mut locals, functions)?;
    }
    locals
        .get("result")
        .cloned()
        .context("function did not assign `result`")
}

fn eval_call(name: &str, args: &[Value]) -> Result<Value> {
    match name {
        "len" => {
            if args.len() != 1 {
                bail!("`len` expects 1 argument, got {}", args.len());
            }
            let length = match &args[0] {
                Value::List(items) => items.len(),
                Value::Text(text) => text.chars().count(),
                other => bail!("`len` expects a list or text, got {}", other.type_name()),
            };
            Ok(Value::Int(length as i64))
        }
        "append" => {
            if args.len() != 2 {
                bail!("`append` expects 2 arguments, got {}", args.len());
            }
            let items = expect_list(&args[0], "`append` first argument")?;
            let mut result = items.to_vec();
            result.push(args[1].clone());
            Ok(Value::List(result))
        }
        "remove" => {
            if args.len() != 2 {
                bail!("`remove` expects 2 arguments, got {}", args.len());
            }
            let items = expect_list(&args[0], "`remove` first argument")?;
            let index = expect_int(&args[1], "`remove` index")?;
            if index < 0 || index as usize >= items.len() {
                bail!(
                    "`remove` index {index} is out of range for a list of length {}",
                    items.len()
                );
            }
            let mut result = items.to_vec();
            result.remove(index as usize);
            Ok(Value::List(result))
        }
        "get" => {
            if args.len() != 2 {
                bail!("`get` expects 2 arguments, got {}", args.len());
            }
            let items = expect_list(&args[0], "`get` first argument")?;
            let index = expect_int(&args[1], "`get` index")?;
            if index < 0 || index as usize >= items.len() {
                bail!(
                    "`get` index {index} is out of range for a list of length {}",
                    items.len()
                );
            }
            Ok(items[index as usize].clone())
        }
        "set" => {
            if args.len() != 3 {
                bail!("`set` expects 3 arguments, got {}", args.len());
            }
            let items = expect_list(&args[0], "`set` first argument")?;
            let index = expect_int(&args[1], "`set` index")?;
            if index < 0 || index as usize >= items.len() {
                bail!(
                    "`set` index {index} is out of range for a list of length {}",
                    items.len()
                );
            }
            let mut result = items.to_vec();
            result[index as usize] = args[2].clone();
            Ok(Value::List(result))
        }
        "count_true" => {
            if args.len() != 1 {
                bail!("`count_true` expects 1 argument, got {}", args.len());
            }
            let items = expect_list(&args[0], "`count_true` argument")?;
            let mut count = 0i64;
            for item in items {
                match item {
                    Value::Bool(true) => count += 1,
                    Value::Bool(false) => {}
                    other => bail!(
                        "`count_true` expects a list of booleans, got {}",
                        other.type_name()
                    ),
                }
            }
            Ok(Value::Int(count))
        }
        "where" => {
            if args.len() != 3 {
                bail!("`where` expects 3 arguments, got {}", args.len());
            }
            let items = expect_list(&args[0], "`where` first argument")?;
            let flags = expect_list(&args[1], "`where` second argument")?;
            let wanted = expect_bool(&args[2], "`where` third argument")?;
            if items.len() != flags.len() {
                bail!(
                    "`where` arguments 1 and 2 must have the same length, got {} and {}",
                    items.len(),
                    flags.len()
                );
            }
            let mut result = Vec::new();
            for (item, flag) in items.iter().zip(flags.iter()) {
                match flag {
                    Value::Bool(flag) => {
                        if *flag == wanted {
                            result.push(item.clone());
                        }
                    }
                    other => bail!(
                        "`where` second argument must be a list of booleans, got {}",
                        other.type_name()
                    ),
                }
            }
            Ok(Value::List(result))
        }
        "sum" => {
            if args.len() != 1 {
                bail!("`sum` expects 1 argument, got {}", args.len());
            }
            let items = expect_list(&args[0], "`sum` argument")?;
            let mut total = 0i64;
            for item in items {
                total = total
                    .checked_add(expect_int(item, "`sum` item")?)
                    .context("integer overflow in `sum`")?;
            }
            Ok(Value::Int(total))
        }
        "matches" => {
            if args.len() != 2 {
                bail!("`matches` expects 2 arguments, got {}", args.len());
            }
            let items = expect_list(&args[0], "`matches` first argument")?;
            let needle = match &args[1] {
                Value::Text(text) => text.to_lowercase(),
                other => bail!("`matches` needle must be text, got {}", other.type_name()),
            };
            let mut flags = Vec::with_capacity(items.len());
            for item in items {
                match item {
                    Value::Text(text) => {
                        flags.push(Value::Bool(text.to_lowercase().contains(&needle)))
                    }
                    other => {
                        bail!(
                            "`matches` expects a text list, got {} item",
                            other.type_name()
                        )
                    }
                }
            }
            Ok(Value::List(flags))
        }
        "flags_and" => {
            if args.len() != 2 {
                bail!("`flags_and` expects 2 arguments, got {}", args.len());
            }
            let first = expect_list(&args[0], "`flags_and` first argument")?;
            let second = expect_list(&args[1], "`flags_and` second argument")?;
            if first.len() != second.len() {
                bail!(
                    "`flags_and` lists differ in length: {} and {}",
                    first.len(),
                    second.len()
                );
            }
            let mut result = Vec::with_capacity(first.len());
            for (a, b) in first.iter().zip(second) {
                result.push(Value::Bool(
                    expect_bool(a, "`flags_and` first item")?
                        && expect_bool(b, "`flags_and` second item")?,
                ));
            }
            Ok(Value::List(result))
        }
        "join" => {
            if args.len() != 2 {
                bail!("`join` expects 2 arguments, got {}", args.len());
            }
            let items = expect_list(&args[0], "`join` first argument")?;
            let separator = match &args[1] {
                Value::Text(text) => text,
                other => bail!("`join` separator must be text, got {}", other.type_name()),
            };
            let mut parts = Vec::with_capacity(items.len());
            for (index, item) in items.iter().enumerate() {
                let text = item
                    .display_text()
                    .with_context(|| format!("`join` item {index} is not displayable"))?;
                parts.push(text);
            }
            Ok(Value::Text(parts.join(separator)))
        }
        "pick" => {
            if args.len() != 2 {
                bail!("`pick` expects 2 arguments, got {}", args.len());
            }
            let items = expect_list(&args[0], "`pick` first argument")?;
            let indexes = expect_list(&args[1], "`pick` second argument")?;
            let mut result = Vec::with_capacity(indexes.len());
            for index in indexes {
                let index = expect_int(index, "`pick` index")?;
                if index < 0 || index as usize >= items.len() {
                    bail!(
                        "`pick` index {index} is out of range for a list of length {}",
                        items.len()
                    );
                }
                result.push(items[index as usize].clone());
            }
            Ok(Value::List(result))
        }
        "sort_indices" => {
            if args.len() != 2 {
                bail!("`sort_indices` expects 2 arguments, got {}", args.len());
            }
            let keys = expect_list(&args[0], "`sort_indices` keys")?;
            let descending = expect_bool(&args[1], "`sort_indices` descending")?;
            let all_ints = keys.iter().all(|key| matches!(key, Value::Int(_)));
            let all_texts = keys.iter().all(|key| matches!(key, Value::Text(_)));
            let mut order: Vec<usize> = (0..keys.len()).collect();
            if all_ints {
                order.sort_by(|&a, &b| {
                    let left = match &keys[a] {
                        Value::Int(value) => *value,
                        _ => unreachable!(),
                    };
                    let right = match &keys[b] {
                        Value::Int(value) => *value,
                        _ => unreachable!(),
                    };
                    let ordering = left.cmp(&right);
                    if descending {
                        ordering.reverse()
                    } else {
                        ordering
                    }
                });
            } else if all_texts {
                order.sort_by(|&a, &b| {
                    let left = match &keys[a] {
                        Value::Text(value) => value.to_lowercase(),
                        _ => unreachable!(),
                    };
                    let right = match &keys[b] {
                        Value::Text(value) => value.to_lowercase(),
                        _ => unreachable!(),
                    };
                    let ordering = left.cmp(&right);
                    if descending {
                        ordering.reverse()
                    } else {
                        ordering
                    }
                });
            } else if !keys.is_empty() {
                bail!("`sort_indices` keys must be all integers or all text");
            }
            Ok(Value::List(
                order
                    .into_iter()
                    .map(|index| Value::Int(index as i64))
                    .collect(),
            ))
        }
        "is_cents" => {
            if args.len() != 1 {
                bail!("`is_cents` expects 1 argument, got {}", args.len());
            }
            let text = match &args[0] {
                Value::Text(text) => text,
                other => bail!("`is_cents` expects text, got {}", other.type_name()),
            };
            Ok(Value::Bool(parse_cents_text(text).is_some()))
        }
        "parse_cents" => {
            if args.len() != 1 {
                bail!("`parse_cents` expects 1 argument, got {}", args.len());
            }
            let text = match &args[0] {
                Value::Text(text) => text,
                other => bail!("`parse_cents` expects text, got {}", other.type_name()),
            };
            let Some(cents) = parse_cents_text(text) else {
                bail!("`parse_cents` could not read money text `{text}`");
            };
            Ok(Value::Int(cents))
        }
        "format_cents" => {
            if args.len() != 1 {
                bail!("`format_cents` expects 1 argument, got {}", args.len());
            }
            let cents = expect_int(&args[0], "`format_cents` argument")?;
            let negative = cents < 0;
            let absolute = cents.unsigned_abs();
            Ok(Value::Text(format!(
                "{}${}.{:02}",
                if negative { "-" } else { "" },
                absolute / 100,
                absolute % 100
            )))
        }
        "is_date" => {
            if args.len() != 1 {
                bail!("`is_date` expects 1 argument, got {}", args.len());
            }
            let text = match &args[0] {
                Value::Text(text) => text,
                other => bail!("`is_date` expects text, got {}", other.type_name()),
            };
            Ok(Value::Bool(is_iso_date(text)))
        }
        "column" => {
            if args.len() != 2 {
                bail!("`column` expects 2 arguments, got {}", args.len());
            }
            let rows = expect_list(&args[0], "`column` rows")?;
            let index = expect_int(&args[1], "`column` index")?;
            if index < 0 {
                bail!("`column` index cannot be negative");
            }
            let mut result = Vec::with_capacity(rows.len());
            for row in rows {
                let cells = expect_list(row, "`column` row")?;
                let cell = cells.get(index as usize).with_context(|| {
                    format!(
                        "`column` index {index} is out of range for a row of length {}",
                        cells.len()
                    )
                })?;
                result.push(cell.clone());
            }
            Ok(Value::List(result))
        }
        "apex.canvas.event" => {
            if !args.is_empty() {
                bail!(
                    "`apex.canvas.event` expects 0 arguments, got {}",
                    args.len()
                );
            }
            Ok(crate::canvas::event())
        }
        "apex.canvas.size" => {
            if !args.is_empty() {
                bail!("`apex.canvas.size` expects 0 arguments, got {}", args.len());
            }
            Ok(crate::canvas::size())
        }
        "apex.support.images" => {
            if !args.is_empty() {
                bail!(
                    "`apex.support.images` expects 0 arguments, got {}",
                    args.len()
                );
            }
            Ok(Value::List(
                crate::support_resources::names()
                    .into_iter()
                    .filter_map(|name| crate::support_resources::path(&name))
                    .map(Value::Text)
                    .collect(),
            ))
        }
        "apex.support.image_labels" => {
            if !args.is_empty() {
                bail!(
                    "`apex.support.image_labels` expects 0 arguments, got {}",
                    args.len()
                );
            }
            Ok(Value::List(
                crate::support_resources::labels()
                    .into_iter()
                    .map(Value::Text)
                    .collect(),
            ))
        }
        "apex.image.pick" => {
            if !args.is_empty() {
                bail!("`apex.image.pick` expects 0 arguments, got {}", args.len());
            }
            let selected =
                crate::file_picker::pick_image().context("opening the system image picker")?;
            Ok(Value::Text(selected.unwrap_or_default()))
        }
        "apex.image.picked_path" => {
            if !args.is_empty() {
                bail!(
                    "`apex.image.picked_path` expects 0 arguments, got {}",
                    args.len()
                );
            }
            Ok(Value::Text(crate::file_picker::picked_image_path()))
        }
        "apex.camera.capture" => {
            if !args.is_empty() {
                bail!(
                    "`apex.camera.capture` expects 0 arguments, got {}",
                    args.len()
                );
            }
            Ok(Value::Bool(crate::camera::capture_still()?.is_some()))
        }
        "apex.image.decode_qr" => {
            if args.len() != 1 {
                bail!(
                    "`apex.image.decode_qr` expects 1 argument, got {}",
                    args.len()
                );
            }
            let path = match &args[0] {
                Value::Text(path) if !path.is_empty() => path,
                _ => bail!("`apex.image.decode_qr` needs a non-empty image path"),
            };
            Ok(Value::Text(
                crate::camera::decode_qr_file(path).unwrap_or_default(),
            ))
        }
        "apex.lan.send" => {
            if args.len() != 1 {
                bail!("`apex.lan.send` expects 1 argument, got {}", args.len());
            }
            let text = match &args[0] {
                Value::Text(text) => text,
                other => bail!(
                    "`apex.lan.send` message must be text, got {}",
                    other.type_name()
                ),
            };
            Ok(Value::Bool(crate::lan::send_message(text)))
        }
        "apex.lan.profile_name" => {
            if !args.is_empty() {
                bail!(
                    "`apex.lan.profile_name` expects 0 arguments, got {}",
                    args.len()
                );
            }
            Ok(Value::Text(crate::lan::profile_name()))
        }
        "apex.lan.profile_set" => {
            if args.len() != 1 {
                bail!(
                    "`apex.lan.profile_set` expects 1 argument, got {}",
                    args.len()
                );
            }
            let text = match &args[0] {
                Value::Text(text) => text,
                other => bail!(
                    "`apex.lan.profile_set` name must be text, got {}",
                    other.type_name()
                ),
            };
            Ok(Value::Bool(crate::lan::save_profile_name(text)))
        }
        "apex.browser.open_url" => {
            if args.len() != 1 {
                bail!(
                    "`apex.browser.open_url` expects 1 argument, got {}",
                    args.len()
                );
            }
            let text = match &args[0] {
                Value::Text(text) => text,
                other => bail!(
                    "`apex.browser.open_url` expects text, got {}",
                    other.type_name()
                ),
            };
            Ok(Value::Bool(crate::camera::open_browser(text)?))
        }

        "apex.feed.fetch" => {
            if args.len() != 1 {
                bail!("`apex.feed.fetch` expects 1 argument, got {}", args.len());
            }
            let url = match &args[0] {
                Value::Text(url) if !url.is_empty() => url,
                _ => bail!("`apex.feed.fetch` needs a non-empty URL"),
            };
            Ok(crate::feeds::fetch_for_script(url))
        }

        "apex.image.info" => {
            if args.len() != 1 {
                bail!("`apex.image.info` expects 1 argument, got {}", args.len());
            }
            let path = match &args[0] {
                Value::Text(path) => path,
                other => bail!(
                    "`apex.image.info` path must be text, got {}",
                    other.type_name()
                ),
            };
            let (width, height) = image::image_dimensions(path)
                .with_context(|| format!("reading image dimensions for {path}"))?;
            let size = std::fs::metadata(path).map(|meta| meta.len()).unwrap_or(0);
            let name = std::path::Path::new(path)
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("image");
            Ok(Value::List(vec![
                Value::Text(name.to_owned()),
                Value::Int(width as i64),
                Value::Int(height as i64),
                Value::Int(size as i64),
            ]))
        }
        "apex.sqlite.query" => {
            if args.len() != 2 {
                bail!(
                    "`apex.sqlite.query` expects 2 arguments, got {}",
                    args.len()
                );
            }
            let sql = match &args[0] {
                Value::Text(sql) => sql,
                other => bail!(
                    "`apex.sqlite.query` SQL must be text, got {}",
                    other.type_name()
                ),
            };
            let params = expect_list(&args[1], "`apex.sqlite.query` params")?;
            let rows = crate::sqlite_storage::query(sql, params)
                .context("querying app-private SQLite storage")?;
            Ok(Value::List(rows.into_iter().map(Value::List).collect()))
        }
        "apex.sqlite.exec" => {
            if args.len() != 2 {
                bail!("`apex.sqlite.exec` expects 2 arguments, got {}", args.len());
            }
            let sql = match &args[0] {
                Value::Text(sql) => sql,
                other => bail!(
                    "`apex.sqlite.exec` SQL must be text, got {}",
                    other.type_name()
                ),
            };
            let params = expect_list(&args[1], "`apex.sqlite.exec` params")?;
            let changed = crate::sqlite_storage::execute(sql, params)
                .context("executing app-private SQLite statement")?;
            Ok(Value::Int(changed))
        }
        other => {
            let hint = apex_suggestion(other)
                .map(|candidate| format!("; did you mean `{candidate}`?"))
                .unwrap_or_default();
            bail!("unknown function `{other}`{hint}")
        }
    }
}

fn parse_cents_text(input: &str) -> Option<i64> {
    let mut text = input.trim();
    let negative = if let Some(rest) = text.strip_prefix('-') {
        text = rest;
        true
    } else {
        text = text.strip_prefix('+').unwrap_or(text);
        false
    };
    text = text.trim_start();
    if let Some(rest) = text.strip_prefix('$') {
        text = rest.trim();
    }
    let mut parts = text.split('.');
    let dollars = parts.next()?;
    if dollars.is_empty()
        || !dollars
            .chars()
            .all(|character| character.is_ascii_digit() || character == ',')
    {
        return None;
    }
    let dollars: String = dollars
        .chars()
        .filter(|character| *character != ',')
        .collect();
    let dollars: i64 = dollars.parse().ok()?;
    let fraction = match parts.next() {
        None => 0,
        Some("") => 0,
        Some(fraction) if fraction.len() == 1 => {
            let digit = fraction.chars().next()?.to_digit(10)? as i64;
            digit * 10
        }
        Some(fraction) if fraction.len() == 2 => fraction.parse().ok()?,
        Some(_) => return None,
    };
    if parts.next().is_some() {
        return None;
    }
    let total = dollars.checked_mul(100)?.checked_add(fraction)?;
    Some(if negative { -total } else { total })
}

fn is_iso_date(text: &str) -> bool {
    let bytes = text.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return false;
    }
    if bytes
        .iter()
        .enumerate()
        .any(|(index, byte)| index != 4 && index != 7 && !byte.is_ascii_digit())
    {
        return false;
    }
    let (Ok(year), Ok(month), Ok(day)) = (
        text[0..4].parse::<u32>(),
        text[5..7].parse::<u32>(),
        text[8..10].parse::<u32>(),
    ) else {
        return false;
    };
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return false,
    };
    (1..=days).contains(&day)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Assignment {
    pub target: String,
    pub expr: Expr,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Statement {
    Assign(Assignment),
    If {
        condition: Expr,
        then_body: Vec<Statement>,
        else_body: Vec<Statement>,
    },
    While {
        condition: Expr,
        body: Vec<Statement>,
    },
}

#[derive(Debug, Clone)]
pub struct Function {
    pub params: Vec<String>,
    pub body: Vec<Statement>,
}

#[derive(Debug, Clone)]
pub struct Script {
    pub(crate) init: Vec<Assignment>,
    pub(crate) actions: HashMap<String, Vec<Statement>>,
    pub(crate) functions: HashMap<String, Function>,
    pub(crate) imports: Vec<String>,
}

impl Script {
    /// Parse prototype AppScript.
    ///
    /// ```text
    /// state {
    ///     count = 0
    /// }
    ///
    /// action "increment" {
    ///     count = count + 1
    /// }
    /// ```
    ///
    /// The script starts with exactly one `state` block, followed by zero or
    /// more `action` blocks. Statements are assignments and `if` blocks.
    /// Values are 64-bit integers, text, booleans, and lists. Expressions use
    /// unary `-`, parentheses, arithmetic `+ - * /`, comparisons
    /// `== != < <= > >=`, and the built-ins `len`, `append`, `remove`, `get`,
    /// `set`, `count_true`, and `where`.
    /// A line beginning with `#` is a comment; newlines are otherwise
    /// whitespace.
    pub fn parse(source: &str) -> Result<Self> {
        let mut cursor = Cursor::new(lex(source)?);
        if cursor.is_eof() {
            bail!("script file is empty");
        }

        let mut imports = Vec::new();
        while matches!(cursor.peek_kind(), Some(TokenKind::Ident(word)) if word == "import") {
            cursor.bump();
            let (name, line) = cursor.expect_string("a module name")?;
            if name.trim().is_empty() {
                bail!("line {line}: import name cannot be empty");
            }
            if imports.contains(&name) {
                bail!("line {line}: duplicate import `{name}`");
            }
            imports.push(name);
        }
        let (keyword, line) = cursor.expect_ident("a `state` block")?;
        if keyword != "state" {
            bail!("line {line}: AppScript must begin with a `state` block after imports");
        }
        cursor.expect_lbrace("after `state`")?;

        let mut init = Vec::new();
        let mut state_names = HashSet::new();
        loop {
            if cursor.eat_rbrace() {
                break;
            }
            if cursor.is_eof() {
                bail!("unclosed `state` block");
            }
            let assignment = parse_assignment(&mut cursor)?;
            if assignment.target.starts_with("apex.") {
                bail!(
                    "state variable `{}` uses the reserved `apex.` namespace",
                    assignment.target
                );
            }
            if !state_names.insert(assignment.target.clone()) {
                bail!("duplicate state variable `{}`", assignment.target);
            }
            init.push(assignment);
        }
        let mut actions: HashMap<String, Vec<Statement>> = HashMap::new();
        let mut functions: HashMap<String, Function> = HashMap::new();
        while !cursor.is_eof() {
            let (keyword, line) = cursor.expect_ident("an `action` or `function` block")?;
            if keyword == "function" {
                let (name, _) = cursor.expect_string("a function name")?;
                if name.trim().is_empty() {
                    bail!("function name cannot be empty");
                }
                if name.starts_with("apex.") {
                    bail!("function `{name}` uses the reserved `apex.` namespace");
                }
                if functions.contains_key(&name) || actions.contains_key(&name) {
                    bail!("duplicate function `{name}`");
                }
                let lparen = cursor.bump();
                if !matches!(lparen, Some(token) if token.kind == TokenKind::LParen) {
                    bail!("function `{name}` needs a parenthesized parameter list");
                }
                let mut params = Vec::new();
                while !matches!(cursor.peek_kind(), Some(TokenKind::RParen)) {
                    let (param, _) = cursor.expect_ident("a parameter name")?;
                    if !is_state_name(&param) {
                        bail!("`{param}` is not a valid parameter name");
                    }
                    if param == "result" || params.contains(&param) {
                        bail!("duplicate or reserved parameter `{param}` in `{name}`");
                    }
                    params.push(param);
                    match cursor.peek_kind() {
                        Some(TokenKind::Comma) => {
                            cursor.bump();
                        }
                        Some(TokenKind::RParen) => {}
                        _ => bail!("expected `,` or `)` in function `{name}`"),
                    }
                }
                cursor.bump();
                let body = parse_block(&mut cursor)?;
                if body.is_empty() {
                    bail!("function `{name}` has no statements");
                }
                functions.insert(name, Function { params, body });
                continue;
            }
            if keyword != "action" {
                bail!("line {line}: expected `action` or `function`, found `{keyword}`");
            }
            let (name, _) = cursor.expect_string("an action name")?;
            if name.trim().is_empty() {
                bail!("action name cannot be empty");
            }
            if name.starts_with("apex.") {
                bail!("action `{name}` uses the reserved `apex.` namespace");
            }
            if actions.contains_key(&name) {
                bail!("duplicate action `{name}`");
            }

            let body = parse_block(&mut cursor)?;
            if body.is_empty() {
                bail!("action `{name}` has no statements");
            }
            actions.insert(name, body);
        }

        let mut references = HashSet::new();
        for assignment in &init {
            assignment.expr.collect_vars(&mut references);
        }
        for body in actions.values() {
            for statement in body {
                collect_statement_vars(statement, &mut references);
            }
        }
        for name in &references {
            if !state_names.contains(name) {
                bail!("reference to unknown state variable `{name}`");
            }
        }
        for (name, function) in &functions {
            let mut function_refs = HashSet::new();
            for statement in &function.body {
                collect_statement_vars(statement, &mut function_refs);
            }
            for variable in &function_refs {
                if !state_names.contains(variable)
                    && !function.params.contains(variable)
                    && variable != "result"
                {
                    bail!("function `{name}` references unknown variable `{variable}`");
                }
            }
        }

        Ok(Self {
            init,
            actions,
            functions,
            imports,
        })
    }

    pub fn has_action(&self, name: &str) -> bool {
        self.actions.contains_key(name)
    }
}

fn collect_statement_vars(statement: &Statement, vars: &mut HashSet<String>) {
    match statement {
        Statement::Assign(assignment) => assignment.expr.collect_vars(vars),
        Statement::If {
            condition,
            then_body,
            else_body,
        } => {
            condition.collect_vars(vars);
            for statement in then_body {
                collect_statement_vars(statement, vars);
            }
            for statement in else_body {
                collect_statement_vars(statement, vars);
            }
        }
        Statement::While { condition, body } => {
            condition.collect_vars(vars);
            for statement in body {
                collect_statement_vars(statement, vars);
            }
        }
    }
}

fn parse_block(cursor: &mut Cursor) -> Result<Vec<Statement>> {
    cursor.expect_lbrace("a block")?;
    let mut statements = Vec::new();
    loop {
        if cursor.eat_rbrace() {
            break;
        }
        if cursor.is_eof() {
            bail!("unclosed block");
        }
        statements.push(parse_statement(cursor)?);
    }
    Ok(statements)
}

fn parse_statement(cursor: &mut Cursor) -> Result<Statement> {
    if matches!(cursor.peek_kind(), Some(TokenKind::Ident(word)) if word == "while") {
        cursor.bump();
        let condition = parse_expr(cursor)?;
        let body = parse_block(cursor)?;
        return Ok(Statement::While { condition, body });
    }
    let is_if = matches!(cursor.peek_kind(), Some(TokenKind::Ident(word)) if word == "if");
    if is_if {
        cursor.bump();
        let condition = parse_expr(cursor)?;
        let then_body = parse_block(cursor)?;
        let else_body = if matches!(
            cursor.peek_kind(),
            Some(TokenKind::Ident(word)) if word == "else"
        ) {
            cursor.bump();
            parse_block(cursor)?
        } else {
            Vec::new()
        };
        Ok(Statement::If {
            condition,
            then_body,
            else_body,
        })
    } else {
        Ok(Statement::Assign(parse_assignment(cursor)?))
    }
}

fn parse_assignment(cursor: &mut Cursor) -> Result<Assignment> {
    let (target, line) = cursor.expect_ident("a state variable")?;
    if target.starts_with("apex.") {
        bail!("line {line}: state variable `{target}` uses the reserved `apex.` namespace");
    }
    if !is_state_name(&target) {
        bail!("line {line}: `{target}` is not a valid state variable name");
    }
    expect_equals(cursor)?;
    let expr = parse_expr(cursor)?;
    Ok(Assignment { target, expr })
}

fn parse_expr(cursor: &mut Cursor) -> Result<Expr> {
    parse_comparison(cursor)
}

fn parse_comparison(cursor: &mut Cursor) -> Result<Expr> {
    let mut expr = parse_additive(cursor)?;
    loop {
        let operator = match cursor.peek_kind() {
            Some(TokenKind::EqEq) => "==",
            Some(TokenKind::Ne) => "!=",
            Some(TokenKind::Lt) => "<",
            Some(TokenKind::Le) => "<=",
            Some(TokenKind::Gt) => ">",
            Some(TokenKind::Ge) => ">=",
            _ => break,
        };
        cursor.bump();
        let right = parse_additive(cursor)?;
        expr = match operator {
            "==" => Expr::Eq(Box::new(expr), Box::new(right)),
            "!=" => Expr::Ne(Box::new(expr), Box::new(right)),
            "<" => Expr::Lt(Box::new(expr), Box::new(right)),
            "<=" => Expr::Le(Box::new(expr), Box::new(right)),
            ">" => Expr::Gt(Box::new(expr), Box::new(right)),
            ">=" => Expr::Ge(Box::new(expr), Box::new(right)),
            _ => unreachable!(),
        };
    }
    Ok(expr)
}

fn parse_additive(cursor: &mut Cursor) -> Result<Expr> {
    let mut expr = parse_multiplicative(cursor)?;
    loop {
        let add = match cursor.peek_kind() {
            Some(TokenKind::Plus) => true,
            Some(TokenKind::Minus) => false,
            _ => break,
        };
        cursor.bump();
        let right = parse_multiplicative(cursor)?;
        expr = if add {
            Expr::Add(Box::new(expr), Box::new(right))
        } else {
            Expr::Sub(Box::new(expr), Box::new(right))
        };
    }
    Ok(expr)
}

fn parse_multiplicative(cursor: &mut Cursor) -> Result<Expr> {
    let mut expr = parse_unary(cursor)?;
    loop {
        let multiply = match cursor.peek_kind() {
            Some(TokenKind::Star) => true,
            Some(TokenKind::Slash) => false,
            _ => break,
        };
        cursor.bump();
        let right = parse_unary(cursor)?;
        expr = if multiply {
            Expr::Mul(Box::new(expr), Box::new(right))
        } else {
            Expr::Div(Box::new(expr), Box::new(right))
        };
    }
    Ok(expr)
}

fn parse_unary(cursor: &mut Cursor) -> Result<Expr> {
    match cursor.peek_kind() {
        Some(TokenKind::Minus) => {
            cursor.bump();
            Ok(Expr::Neg(Box::new(parse_unary(cursor)?)))
        }
        Some(TokenKind::Plus) => {
            cursor.bump();
            parse_unary(cursor)
        }
        _ => parse_primary(cursor),
    }
}

fn parse_primary(cursor: &mut Cursor) -> Result<Expr> {
    let line = cursor.peek().map(|token| token.line).unwrap_or(0);
    match cursor.peek_kind() {
        Some(TokenKind::Ident(word)) => {
            let word = word.clone();
            if word.chars().all(|character| character.is_ascii_digit()) {
                cursor.bump();
                let value = word
                    .parse::<i64>()
                    .with_context(|| format!("line {line}: invalid integer `{word}`"))?;
                Ok(Expr::Int(value))
            } else if word == "true" {
                cursor.bump();
                Ok(Expr::Bool(true))
            } else if word == "false" {
                cursor.bump();
                Ok(Expr::Bool(false))
            } else if word.starts_with("apex.") {
                cursor.bump();
                if !matches!(cursor.peek_kind(), Some(TokenKind::LParen)) {
                    bail!("line {line}: Apex API `{word}` must be called with parentheses");
                }
                parse_call(word, cursor)
            } else if is_state_name(&word) {
                cursor.bump();
                if matches!(cursor.peek_kind(), Some(TokenKind::LParen)) {
                    parse_call(word, cursor)
                } else {
                    Ok(Expr::Var(word))
                }
            } else {
                bail!("line {line}: invalid value `{word}` in expression");
            }
        }
        Some(TokenKind::Str(_)) => Ok(Expr::Text(cursor.expect_string("a text literal")?.0)),
        Some(TokenKind::LBracket) => parse_list_literal(cursor),
        Some(TokenKind::LParen) => {
            cursor.bump();
            let expr = parse_expr(cursor)?;
            expect_rparen(cursor)?;
            Ok(expr)
        }
        Some(_) => bail!("line {line}: expected an expression"),
        None => bail!("unexpected end of file; expected an expression"),
    }
}

fn parse_list_literal(cursor: &mut Cursor) -> Result<Expr> {
    cursor.bump(); // [
    let mut items = Vec::new();
    if matches!(cursor.peek_kind(), Some(TokenKind::RBracket)) {
        cursor.bump();
        return Ok(Expr::List(items));
    }
    items.push(parse_expr(cursor)?);
    while matches!(cursor.peek_kind(), Some(TokenKind::Comma)) {
        cursor.bump();
        items.push(parse_expr(cursor)?);
    }
    expect_rbracket(cursor)?;
    Ok(Expr::List(items))
}

fn parse_call(name: String, cursor: &mut Cursor) -> Result<Expr> {
    cursor.bump(); // (
    let mut args = Vec::new();
    if !matches!(cursor.peek_kind(), Some(TokenKind::RParen)) {
        args.push(parse_expr(cursor)?);
        while matches!(cursor.peek_kind(), Some(TokenKind::Comma)) {
            cursor.bump();
            args.push(parse_expr(cursor)?);
        }
    }
    expect_rparen(cursor)?;
    Ok(Expr::Call { name, args })
}

fn expect_equals(cursor: &mut Cursor) -> Result<()> {
    match cursor.bump() {
        Some(Token {
            kind: TokenKind::Equals,
            ..
        }) => Ok(()),
        Some(token) => bail!("line {}: expected `=`", token.line),
        None => bail!("unexpected end of file; expected `=`"),
    }
}

fn expect_rparen(cursor: &mut Cursor) -> Result<()> {
    match cursor.bump() {
        Some(Token {
            kind: TokenKind::RParen,
            ..
        }) => Ok(()),
        Some(token) => bail!("line {}: expected `)`", token.line),
        None => bail!("unexpected end of file; expected `)`"),
    }
}

fn expect_rbracket(cursor: &mut Cursor) -> Result<()> {
    match cursor.bump() {
        Some(Token {
            kind: TokenKind::RBracket,
            ..
        }) => Ok(()),
        Some(token) => bail!("line {}: expected `]`", token.line),
        None => bail!("unexpected end of file; expected `]`"),
    }
}

fn is_state_name(name: &str) -> bool {
    if matches!(name, "if" | "else" | "true" | "false" | "state" | "action") {
        return false;
    }
    let mut chars = name.chars();
    match chars.next() {
        Some(first) if first.is_ascii_alphabetic() || first == '_' => {}
        _ => return false,
    }
    chars.all(|character| character.is_ascii_alphanumeric() || character == '_')
}

#[derive(Debug, Clone, Default)]
pub struct Runtime {
    values: HashMap<String, Value>,
    actions: HashMap<String, Vec<Statement>>,
    functions: HashMap<String, Function>,
}

impl Runtime {
    pub fn from_script(script: Option<&Script>) -> Result<Self> {
        let Some(script) = script else {
            return Ok(Self::default());
        };

        let mut values = HashMap::new();
        for assignment in &script.init {
            let value = assignment
                .expr
                .eval(&values, &script.functions)
                .with_context(|| format!("initializing state `{}`", assignment.target))?;
            values.insert(assignment.target.clone(), value);
        }

        Ok(Self {
            values,
            actions: script.actions.clone(),
            functions: script.functions.clone(),
        })
    }

    pub fn value(&self, name: &str) -> Option<&Value> {
        self.values.get(name)
    }

    pub fn value_mut(&mut self, name: &str) -> Option<&mut Value> {
        self.values.get_mut(name)
    }

    pub fn int(&self, name: &str) -> Option<i64> {
        match self.values.get(name) {
            Some(Value::Int(value)) => Some(*value),
            _ => None,
        }
    }

    pub fn has_action(&self, name: &str) -> bool {
        self.actions.contains_key(name)
    }

    pub fn set_int(&mut self, name: &str, value: i64) -> Result<()> {
        match self.values.get_mut(name) {
            Some(Value::Int(slot)) => {
                *slot = value;
                Ok(())
            }
            Some(other) => bail!(
                "state variable `{name}` is {}, not an integer",
                other.type_name()
            ),
            None => bail!("unknown state variable `{name}`"),
        }
    }

    pub fn perform(&mut self, name: &str) -> Result<()> {
        let Some(statements) = self.actions.get(name).cloned() else {
            bail!("unknown action `{name}`");
        };

        let mut next = self.values.clone();
        for statement in &statements {
            execute_statement(statement, &mut next, &self.functions)
                .with_context(|| format!("action `{name}`"))?;
        }
        self.values = next;
        Ok(())
    }
}

fn execute_statement(
    statement: &Statement,
    state: &mut HashMap<String, Value>,
    functions: &HashMap<String, Function>,
) -> Result<()> {
    match statement {
        Statement::Assign(assignment) => {
            let value = assignment.expr.eval(state, functions)?;
            state.insert(assignment.target.clone(), value);
            Ok(())
        }
        Statement::If {
            condition,
            then_body,
            else_body,
        } => {
            let condition = expect_bool(&condition.eval(state, functions)?, "`if` condition")?;
            let branch = if condition { then_body } else { else_body };
            for statement in branch {
                execute_statement(statement, state, functions)?;
            }
            Ok(())
        }
        Statement::While { condition, body } => {
            let mut iterations = 0usize;
            while expect_bool(&condition.eval(state, functions)?, "`while` condition")? {
                iterations += 1;
                if iterations > 100_000 {
                    bail!("`while` exceeded 100,000 iterations");
                }
                for statement in body {
                    execute_statement(statement, state, functions)?;
                }
            }
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const COUNTER: &str = r#"
        state {
            count = 0
        }

        action "increment" {
            count = count + 1
        }

        action "decrement" {
            count = count - 1
        }

        action "reset" {
            count = 0
        }
    "#;

    const TODO: &str = r#"
        state {
            draft = ""
            todos = []
            selected = -1
        }

        action "add" {
            if draft != "" {
                todos = append(todos, draft)
                draft = ""
                selected = len(todos) - 1
            }
        }

        action "delete" {
            if selected >= 0 {
                if selected < len(todos) {
                    todos = remove(todos, selected)
                    selected = -1
                }
            }
        }
    "#;

    #[test]
    fn parses_and_runs_counter_actions() {
        let script = Script::parse(COUNTER).unwrap();
        assert!(script.has_action("increment"));
        assert!(script.has_action("decrement"));
        assert!(script.has_action("reset"));

        let mut runtime = Runtime::from_script(Some(&script)).unwrap();
        assert_eq!(runtime.int("count"), Some(0));
        runtime.perform("increment").unwrap();
        runtime.perform("increment").unwrap();
        assert_eq!(runtime.int("count"), Some(2));
        runtime.perform("decrement").unwrap();
        assert_eq!(runtime.int("count"), Some(1));
        runtime.perform("reset").unwrap();
        assert_eq!(runtime.int("count"), Some(0));
    }

    #[test]
    fn arithmetic_uses_precedence_and_parentheses() {
        let script = Script::parse(
            r#"
                state {
                    result = 2 + 3 * 4
                    grouped = (2 + 3) * 4
                }
                action "noop" {
                    result = result
                }
            "#,
        )
        .unwrap();
        let runtime = Runtime::from_script(Some(&script)).unwrap();
        assert_eq!(runtime.int("result"), Some(14));
        assert_eq!(runtime.int("grouped"), Some(20));
    }

    #[test]
    fn list_builtins_index_update_count_and_filter() {
        let script = Script::parse(
            r#"
                state {
                    values = [10, 20, 30]
                    flags = [true, false, true]
                    second = get(values, 1)
                    changed = set(values, 1, 99)
                    unfinished = where(values, flags, false)
                    finished = where(values, flags, true)
                    done_count = count_true(flags)
                }
            "#,
        )
        .unwrap();
        let runtime = Runtime::from_script(Some(&script)).unwrap();

        assert_eq!(runtime.int("second"), Some(20));
        assert_eq!(
            runtime.value("changed"),
            Some(&Value::List(vec![
                Value::Int(10),
                Value::Int(99),
                Value::Int(30)
            ]))
        );
        assert_eq!(
            runtime.value("unfinished"),
            Some(&Value::List(vec![Value::Int(20)]))
        );
        assert_eq!(
            runtime.value("finished"),
            Some(&Value::List(vec![Value::Int(10), Value::Int(30)]))
        );
        assert_eq!(runtime.int("done_count"), Some(2));
    }

    #[test]
    fn list_builtins_reject_bad_shapes() {
        let out_of_range = Script::parse(
            r#"
                state {
                    values = [1, 2]
                    bad = get(values, 2)
                }
            "#,
        )
        .unwrap();
        assert!(
            format!(
                "{:#}",
                Runtime::from_script(Some(&out_of_range)).unwrap_err()
            )
            .contains("out of range")
        );

        let mismatched = Script::parse(
            r#"
                state {
                    values = [1, 2]
                    flags = [true]
                    bad = where(values, flags, true)
                }
            "#,
        )
        .unwrap();
        assert!(
            format!("{:#}", Runtime::from_script(Some(&mismatched)).unwrap_err())
                .contains("same length")
        );
    }

    #[test]
    fn rejects_unknown_state_variables() {
        let error = Script::parse(
            r#"
                state {
                    count = missing + 1
                }
            "#,
        )
        .unwrap_err();
        assert!(error.to_string().contains("unknown state variable"));
    }

    #[test]
    fn todo_script_adds_and_deletes_text_items() {
        let script = Script::parse(TODO).unwrap();
        let mut runtime = Runtime::from_script(Some(&script)).unwrap();

        if let Some(Value::Text(draft)) = runtime.value_mut("draft") {
            *draft = "Buy milk".to_owned();
        }
        runtime.perform("add").unwrap();
        assert_eq!(
            runtime.value("todos"),
            Some(&Value::List(vec![Value::Text("Buy milk".into())]))
        );
        assert_eq!(runtime.int("selected"), Some(0));

        runtime.perform("add").unwrap(); // empty draft is ignored
        assert_eq!(
            runtime.value("todos"),
            Some(&Value::List(vec![Value::Text("Buy milk".into())]))
        );

        if let Some(Value::Text(draft)) = runtime.value_mut("draft") {
            *draft = "Walk dog".to_owned();
        }
        runtime.perform("add").unwrap();
        assert_eq!(runtime.int("selected"), Some(1));
        assert_eq!(runtime.value("todos").unwrap().type_name(), "list");

        runtime.perform("delete").unwrap();
        assert_eq!(
            runtime.value("todos"),
            Some(&Value::List(vec![Value::Text("Buy milk".into())]))
        );
        assert_eq!(runtime.int("selected"), Some(-1));
    }

    #[test]
    fn while_loop_accumulates_and_is_bounded() {
        let source = r#"
            state { total = 0 i = 0 }
            action "sum" {
                while i < 5 {
                    total = total + i
                    i = i + 1
                }
            }
        "#;
        let script = Script::parse(source).unwrap();
        let mut runtime = Runtime::from_script(Some(&script)).unwrap();
        runtime.perform("sum").unwrap();
        assert_eq!(runtime.int("total"), Some(10));

        let endless =
            Script::parse(r#"state { i = 0 } action "spin" { while true { i = i + 1 } }"#).unwrap();
        let mut runtime = Runtime::from_script(Some(&endless)).unwrap();
        let error = runtime.perform("spin").unwrap_err();
        assert!(format!("{error:#}").contains("100,000"), "{error:#}");
    }
}

fn edit_distance(a: &str, b: &str) -> usize {
    let a = a.chars().collect::<Vec<_>>();
    let b = b.chars().collect::<Vec<_>>();
    let mut previous = (0..=b.len()).collect::<Vec<_>>();
    for (i, ca) in a.iter().enumerate() {
        let mut current = vec![i + 1; b.len() + 1];
        for (j, cb) in b.iter().enumerate() {
            let substitution = previous[j] + usize::from(ca != cb);
            current[j + 1] = (current[j] + 1).min(previous[j + 1] + 1).min(substitution);
        }
        previous = current;
    }
    previous[b.len()]
}

/// Suggest a close valid apex API name for a mistyped unknown call.
pub fn apex_suggestion(name: &str) -> Option<&'static str> {
    let normalized = name.replace('_', "").to_ascii_lowercase();
    APEX_FUNCTIONS
        .iter()
        .chain(APEX_ACTIONS.iter())
        .copied()
        .min_by_key(|candidate| {
            edit_distance(
                &normalized,
                &candidate.replace('_', "").to_ascii_lowercase(),
            )
        })
        .filter(|candidate| {
            edit_distance(
                &normalized,
                &candidate.replace('_', "").to_ascii_lowercase(),
            ) <= 3
        })
}

#[cfg(test)]
mod apex_api_tests {
    use super::*;

    #[test]
    fn apex_registry_matches_host_functions_and_actions() {
        let registry: serde_json::Value =
            serde_json::from_str(include_str!("../../../docs/apex-api.json")).unwrap();
        let mut functions = registry["functions"]
            .as_array()
            .unwrap()
            .iter()
            .map(|entry| entry["name"].as_str().unwrap().to_owned())
            .collect::<Vec<_>>();
        let mut actions = registry["actions"]
            .as_array()
            .unwrap()
            .iter()
            .map(|entry| entry["name"].as_str().unwrap().to_owned())
            .collect::<Vec<_>>();
        functions.sort();
        actions.sort();
        let mut expected_functions = APEX_FUNCTIONS
            .iter()
            .map(|name| (*name).to_owned())
            .collect::<Vec<_>>();
        expected_functions.sort();
        let mut expected_actions = APEX_ACTIONS
            .iter()
            .map(|name| (*name).to_owned())
            .collect::<Vec<_>>();
        expected_actions.sort();
        assert_eq!(functions, expected_functions);
        assert_eq!(actions, expected_actions);
        assert!(
            APEX_FUNCTIONS
                .iter()
                .all(|name| name.matches('.').count() >= 2)
        );
        assert!(
            APEX_ACTIONS
                .iter()
                .all(|name| name.matches('.').count() >= 2)
        );
    }

    #[test]
    fn apex_namespace_is_reserved_and_unknown_calls_get_a_suggestion() {
        let state = Script::parse("state { apex.foo = 1 }")
            .unwrap_err()
            .to_string();
        assert!(state.contains("reserved `apex.`"), "{state}");
        let action = Script::parse("state { x = 1 } action \"apex.custom\" { x = 2 }")
            .unwrap_err()
            .to_string();
        assert!(action.contains("reserved `apex.`"), "{action}");
        assert_eq!(apex_suggestion("apex.feed.fetchh"), Some("apex.feed.fetch"));
        let script = Script::parse(r#"state { value = apex.feed.fetchh("x") }"#).unwrap();
        let error = format!("{:#}", Runtime::from_script(Some(&script)).unwrap_err());
        assert!(error.contains("did you mean `apex.feed.fetch`?"), "{error}");
    }
}
