use std::collections::{HashMap, HashSet};

use anyhow::{Context, Result, bail};

use crate::lexer::{Cursor, TokenKind, lex};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expr {
    Int(i64),
    Var(String),
    Neg(Box<Expr>),
    Add(Box<Expr>, Box<Expr>),
    Sub(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    Div(Box<Expr>, Box<Expr>),
}

impl Expr {
    fn eval(&self, state: &HashMap<String, i64>) -> Result<i64> {
        match self {
            Expr::Int(value) => Ok(*value),
            Expr::Var(name) => state
                .get(name)
                .copied()
                .with_context(|| format!("unknown state variable `{name}`")),
            Expr::Neg(inner) => inner
                .eval(state)?
                .checked_neg()
                .context("integer overflow in negation"),
            Expr::Add(left, right) => {
                let left = left.eval(state)?;
                let right = right.eval(state)?;
                left.checked_add(right).context("integer overflow in `+`")
            }
            Expr::Sub(left, right) => {
                let left = left.eval(state)?;
                let right = right.eval(state)?;
                left.checked_sub(right).context("integer overflow in `-`")
            }
            Expr::Mul(left, right) => {
                let left = left.eval(state)?;
                let right = right.eval(state)?;
                left.checked_mul(right).context("integer overflow in `*`")
            }
            Expr::Div(left, right) => {
                let left = left.eval(state)?;
                let right = right.eval(state)?;
                if right == 0 {
                    bail!("division by zero");
                }
                left.checked_div(right).context("integer overflow in `/`")
            }
        }
    }

    fn collect_vars(&self, vars: &mut HashSet<String>) {
        match self {
            Expr::Int(_) => {}
            Expr::Var(name) => {
                vars.insert(name.clone());
            }
            Expr::Neg(inner) => inner.collect_vars(vars),
            Expr::Add(left, right)
            | Expr::Sub(left, right)
            | Expr::Mul(left, right)
            | Expr::Div(left, right) => {
                left.collect_vars(vars);
                right.collect_vars(vars);
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Assignment {
    pub target: String,
    pub expr: Expr,
}

#[derive(Debug, Clone)]
pub struct Script {
    init: Vec<Assignment>,
    actions: HashMap<String, Vec<Assignment>>,
}

impl Script {
    /// Parse prototype-1 AppScript:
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
    /// more `action` blocks. Statements are assignments. Expressions use
    /// 64-bit integers with unary `-`, parentheses, and the operators
    /// `+`, `-`, `*`, `/` with the usual precedence. A line beginning with
    /// `#` is a comment; newlines are otherwise whitespace.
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

        let mut actions: HashMap<String, Vec<Assignment>> = HashMap::new();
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

            cursor.expect_lbrace("after the action name")?;
            let mut body = Vec::new();
            loop {
                if cursor.eat_rbrace() {
                    break;
                }
                if cursor.is_eof() {
                    bail!("unclosed action `{name}`");
                }
                body.push(parse_assignment(&mut cursor)?);
            }
            if body.is_empty() {
                bail!("action `{name}` has no assignments");
            }
            actions.insert(name, body);
        }

        let mut references = HashSet::new();
        for assignment in &init {
            assignment.expr.collect_vars(&mut references);
        }
        for body in actions.values() {
            for assignment in body {
                assignment.expr.collect_vars(&mut references);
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
    parse_additive(cursor)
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
            } else if is_state_name(&word) {
                cursor.bump();
                Ok(Expr::Var(word))
            } else {
                bail!("line {line}: invalid value `{word}` in expression");
            }
        }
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

fn expect_equals(cursor: &mut Cursor) -> Result<()> {
    match cursor.bump() {
        Some(crate::lexer::Token {
            kind: TokenKind::Equals,
            ..
        }) => Ok(()),
        Some(token) => bail!("line {}: expected `=`", token.line),
        None => bail!("unexpected end of file; expected `=`"),
    }
}

fn expect_rparen(cursor: &mut Cursor) -> Result<()> {
    match cursor.bump() {
        Some(crate::lexer::Token {
            kind: TokenKind::RParen,
            ..
        }) => Ok(()),
        Some(token) => bail!("line {}: expected `)`", token.line),
        None => bail!("unexpected end of file; expected `)`"),
    }
}

fn is_state_name(name: &str) -> bool {
    let mut chars = name.chars();
    match chars.next() {
        Some(first) if first.is_ascii_alphabetic() || first == '_' => {}
        _ => return false,
    }
    chars.all(|character| character.is_ascii_alphanumeric() || character == '_')
}

#[derive(Debug, Clone, Default)]
pub struct Runtime {
    values: HashMap<String, i64>,
    actions: HashMap<String, Vec<Assignment>>,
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

    pub fn value(&self, name: &str) -> Option<i64> {
        self.values.get(name).copied()
    }

    pub fn has_action(&self, name: &str) -> bool {
        self.actions.contains_key(name)
    }

    pub fn perform(&mut self, name: &str) -> Result<()> {
        let Some(assignments) = self.actions.get(name).cloned() else {
            bail!("unknown action `{name}`");
        };

        let mut next = self.values.clone();
        for assignment in &assignments {
            let value = assignment.expr.eval(&next).with_context(|| {
                format!("action `{name}` setting state `{}`", assignment.target)
            })?;
            next.insert(assignment.target.clone(), value);
        }
        self.values = next;
        Ok(())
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

    #[test]
    fn parses_and_runs_counter_actions() {
        let script = Script::parse(COUNTER).unwrap();
        assert!(script.has_action("increment"));
        assert!(script.has_action("decrement"));
        assert!(script.has_action("reset"));

        let mut runtime = Runtime::from_script(Some(&script)).unwrap();
        assert_eq!(runtime.value("count"), Some(0));
        runtime.perform("increment").unwrap();
        runtime.perform("increment").unwrap();
        assert_eq!(runtime.value("count"), Some(2));
        runtime.perform("decrement").unwrap();
        assert_eq!(runtime.value("count"), Some(1));
        runtime.perform("reset").unwrap();
        assert_eq!(runtime.value("count"), Some(0));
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
        assert_eq!(runtime.value("result"), Some(14));
        assert_eq!(runtime.value("grouped"), Some(20));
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
}
