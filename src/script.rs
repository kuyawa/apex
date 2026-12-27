use std::collections::{HashMap, HashSet};

use anyhow::{Context, Result, bail};

use crate::lexer::{Cursor, Token, TokenKind, lex};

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
    symbol: &str,
    operation: impl FnOnce(i64, i64) -> Option<i64>,
) -> Result<Value> {
    let left_value = expect_int(&left.eval(state)?, &format!("left operand of `{symbol}`"))?;
    let right_value = expect_int(&right.eval(state)?, &format!("right operand of `{symbol}`"))?;
    Ok(Value::Int(
        operation(left_value, right_value)
            .with_context(|| format!("integer overflow in `{symbol}`"))?,
    ))
}

fn eval_int_comparison(
    left: &Expr,
    right: &Expr,
    state: &HashMap<String, Value>,
    symbol: &str,
    comparison: impl FnOnce(i64, i64) -> bool,
) -> Result<Value> {
    let left_value = expect_int(&left.eval(state)?, &format!("left operand of `{symbol}`"))?;
    let right_value = expect_int(&right.eval(state)?, &format!("right operand of `{symbol}`"))?;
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
    fn eval(&self, state: &HashMap<String, Value>) -> Result<Value> {
        match self {
            Expr::Int(value) => Ok(Value::Int(*value)),
            Expr::Text(value) => Ok(Value::Text(value.clone())),
            Expr::Bool(value) => Ok(Value::Bool(*value)),
            Expr::List(items) => {
                let values = items
                    .iter()
                    .map(|item| item.eval(state))
                    .collect::<Result<Vec<_>>>()?;
                Ok(Value::List(values))
            }
            Expr::Var(name) => state
                .get(name)
                .cloned()
                .with_context(|| format!("unknown state variable `{name}`")),
            Expr::Neg(inner) => {
                let value = expect_int(&inner.eval(state)?, "negation")?;
                Ok(Value::Int(
                    value
                        .checked_neg()
                        .context("integer overflow in negation")?,
                ))
            }
            Expr::Add(left, right) => eval_int_binary(left, right, state, "+", i64::checked_add),
            Expr::Sub(left, right) => eval_int_binary(left, right, state, "-", i64::checked_sub),
            Expr::Mul(left, right) => eval_int_binary(left, right, state, "*", i64::checked_mul),
            Expr::Div(left, right) => {
                let left_value = expect_int(&left.eval(state)?, "left operand of `/`")?;
                let right_value = expect_int(&right.eval(state)?, "right operand of `/`")?;
                if right_value == 0 {
                    bail!("division by zero");
                }
                Ok(Value::Int(
                    left_value
                        .checked_div(right_value)
                        .context("integer overflow in `/`")?,
                ))
            }
            Expr::Eq(left, right) => Ok(Value::Bool(left.eval(state)? == right.eval(state)?)),
            Expr::Ne(left, right) => Ok(Value::Bool(left.eval(state)? != right.eval(state)?)),
            Expr::Lt(left, right) => eval_int_comparison(left, right, state, "<", |a, b| a < b),
            Expr::Le(left, right) => eval_int_comparison(left, right, state, "<=", |a, b| a <= b),
            Expr::Gt(left, right) => eval_int_comparison(left, right, state, ">", |a, b| a > b),
            Expr::Ge(left, right) => eval_int_comparison(left, right, state, ">=", |a, b| a >= b),
            Expr::Call { name, args } => {
                let values = args
                    .iter()
                    .map(|argument| argument.eval(state))
                    .collect::<Result<Vec<_>>>()?;
                eval_call(name, &values)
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
        other => bail!("unknown function `{other}`"),
    }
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
}

#[derive(Debug, Clone)]
pub struct Script {
    init: Vec<Assignment>,
    actions: HashMap<String, Vec<Statement>>,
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

        let (keyword, line) = cursor.expect_ident("a `state` block")?;
        if keyword != "state" {
            bail!("line {line}: AppScript must begin with a `state` block");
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
            if !state_names.insert(assignment.target.clone()) {
                bail!("duplicate state variable `{}`", assignment.target);
            }
            init.push(assignment);
        }
        if init.is_empty() {
            bail!("`state` block needs at least one variable");
        }

        let mut actions: HashMap<String, Vec<Statement>> = HashMap::new();
        while !cursor.is_eof() {
            let (keyword, line) = cursor.expect_ident("an `action` block")?;
            if keyword != "action" {
                bail!("line {line}: expected `action`, found `{keyword}`");
            }
            let (name, _) = cursor.expect_string("an action name")?;
            if name.trim().is_empty() {
                bail!("action name cannot be empty");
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

        Ok(Self { init, actions })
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
    if !matches!(
        name.as_str(),
        "len" | "append" | "remove" | "get" | "set" | "count_true" | "where"
    ) {
        bail!("unknown function `{name}`");
    }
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
                .eval(&values)
                .with_context(|| format!("initializing state `{}`", assignment.target))?;
            values.insert(assignment.target.clone(), value);
        }

        Ok(Self {
            values,
            actions: script.actions.clone(),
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
            execute_statement(statement, &mut next).with_context(|| format!("action `{name}`"))?;
        }
        self.values = next;
        Ok(())
    }
}

fn execute_statement(statement: &Statement, state: &mut HashMap<String, Value>) -> Result<()> {
    match statement {
        Statement::Assign(assignment) => {
            let value = assignment.expr.eval(state)?;
            state.insert(assignment.target.clone(), value);
            Ok(())
        }
        Statement::If {
            condition,
            then_body,
            else_body,
        } => {
            let condition = expect_bool(&condition.eval(state)?, "`if` condition")?;
            let branch = if condition { then_body } else { else_body };
            for statement in branch {
                execute_statement(statement, state)?;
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
}
