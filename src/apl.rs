use anyhow::{Result, bail};

use crate::lexer::{Cursor, TokenKind, lex};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayoutKind {
    Scene,
    Center,
    Label,
    Stack,
    Row,
    Button,
    TextField,
    List,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayoutNode {
    pub kind: LayoutKind,
    pub text: Option<String>,
    pub format: Option<String>,
    pub bind: Option<String>,
    pub action: Option<String>,
    pub submit: Option<String>,
    pub placeholder: Option<String>,
    pub select: Option<String>,
    pub children: Vec<LayoutNode>,
}

impl LayoutNode {
    pub fn referenced_formats(&self) -> Vec<&str> {
        let mut result = Vec::new();
        self.collect_formats(&mut result);
        result
    }

    pub fn referenced_bindings(&self) -> Vec<&str> {
        let mut result = Vec::new();
        self.collect_bindings(&mut result);
        result
    }

    pub fn referenced_actions(&self) -> Vec<&str> {
        let mut result = Vec::new();
        self.collect_actions(&mut result);
        result
    }

    fn collect_formats<'a>(&'a self, result: &mut Vec<&'a str>) {
        if let Some(name) = &self.format {
            result.push(name);
        }
        for child in &self.children {
            child.collect_formats(result);
        }
    }

    fn collect_bindings<'a>(&'a self, result: &mut Vec<&'a str>) {
        if let Some(name) = &self.bind {
            result.push(name);
        }
        if let Some(name) = &self.select {
            result.push(name);
        }
        for child in &self.children {
            child.collect_bindings(result);
        }
    }

    fn collect_actions<'a>(&'a self, result: &mut Vec<&'a str>) {
        if let Some(name) = &self.action {
            result.push(name);
        }
        if let Some(name) = &self.submit {
            result.push(name);
        }
        for child in &self.children {
            child.collect_actions(result);
        }
    }
}

/// Parse the prototype-0 AppLayout subset.
///
/// ```text
/// scene { format "page" center { label "Hello" { format "title" } } }
/// ```
///
/// (line breaks and indentation are optional; a line beginning with `#` is a comment).
pub fn parse(source: &str) -> Result<LayoutNode> {
    let mut cursor = Cursor::new(lex(source)?);
    if cursor.is_eof() {
        bail!("layout file is empty");
    }

    let root = parse_node(&mut cursor)?;
    if !cursor.is_eof() {
        let line = cursor.peek().map(|token| token.line).unwrap_or(0);
        bail!("line {line}: unexpected content after the top-level scene");
    }
    if root.kind != LayoutKind::Scene {
        bail!("layout must begin with a `scene` block");
    }
    validate_node(&root)?;
    Ok(root)
}

fn parse_node(cursor: &mut Cursor) -> Result<LayoutNode> {
    let (word, line) = cursor.expect_ident("a layout node")?;
    let kind = match word.as_str() {
        "scene" => LayoutKind::Scene,
        "center" => LayoutKind::Center,
        "label" => LayoutKind::Label,
        "stack" => LayoutKind::Stack,
        "row" => LayoutKind::Row,
        "button" => LayoutKind::Button,
        "textfield" => LayoutKind::TextField,
        "list" => LayoutKind::List,
        _ => bail!("line {line}: unknown layout node `{word}`"),
    };

    let text = if matches!(cursor.peek_kind(), Some(TokenKind::Str(_))) {
        Some(cursor.expect_string("label text")?.0)
    } else {
        None
    };

    let mut format = None;
    let mut bind = None;
    let mut action = None;
    let mut submit = None;
    let mut placeholder = None;
    let mut select = None;
    let mut children = Vec::new();
    let has_block = cursor.eat_lbrace();

    if has_block {
        loop {
            match cursor.peek_kind() {
                Some(TokenKind::RBrace) => {
                    cursor.bump();
                    break;
                }
                Some(TokenKind::Ident(current)) => {
                    let property = current.clone();
                    match property.as_str() {
                        "format" | "bind" | "action" | "submit" | "placeholder" | "select" => {
                            let (_, property_line) = cursor.expect_ident("a node property")?;
                            let (value, _) =
                                cursor.expect_string("a string value for the property")?;
                            match property.as_str() {
                                "format" => {
                                    if format.is_some() {
                                        bail!(
                                            "line {property_line}: duplicate `format` on `{word}`"
                                        );
                                    }
                                    format = Some(value);
                                }
                                "bind" => {
                                    if bind.is_some() {
                                        bail!("line {property_line}: duplicate `bind` on `{word}`");
                                    }
                                    bind = Some(value);
                                }
                                "action" => {
                                    if action.is_some() {
                                        bail!(
                                            "line {property_line}: duplicate `action` on `{word}`"
                                        );
                                    }
                                    action = Some(value);
                                }
                                "submit" => {
                                    if submit.is_some() {
                                        bail!(
                                            "line {property_line}: duplicate `submit` on `{word}`"
                                        );
                                    }
                                    submit = Some(value);
                                }
                                "placeholder" => {
                                    if placeholder.is_some() {
                                        bail!(
                                            "line {property_line}: duplicate `placeholder` on `{word}`"
                                        );
                                    }
                                    placeholder = Some(value);
                                }
                                "select" => {
                                    if select.is_some() {
                                        bail!(
                                            "line {property_line}: duplicate `select` on `{word}`"
                                        );
                                    }
                                    select = Some(value);
                                }
                                _ => unreachable!(),
                            }
                        }
                        _ => children.push(parse_node(cursor)?),
                    }
                }
                Some(_) => {
                    let line = cursor.peek().map(|token| token.line).unwrap_or(0);
                    bail!("line {line}: expected a child node or a property");
                }
                None => bail!("unclosed block for `{word}` beginning at line {line}"),
            }
        }
    }

    if kind != LayoutKind::Label && !has_block {
        bail!("line {line}: `{word}` requires a block");
    }

    Ok(LayoutNode {
        kind,
        text,
        format,
        bind,
        action,
        submit,
        placeholder,
        select,
        children,
    })
}

fn validate_node(node: &LayoutNode) -> Result<()> {
    match node.kind {
        LayoutKind::Scene => {
            if node.text.is_some() {
                bail!("`scene` does not take a text literal");
            }
            if has_binding_or_action_properties(node) {
                bail!("`scene` cannot have binding or action properties");
            }
            if node.children.is_empty() {
                bail!("`scene` has no children");
            }
        }
        LayoutKind::Center => {
            if node.text.is_some() {
                bail!("`center` does not take a text literal");
            }
            if node.format.is_some() {
                bail!("`center` does not accept a `format` property");
            }
            if has_binding_or_action_properties(node) {
                bail!("`center` cannot have binding or action properties");
            }
            if node.children.len() != 1 {
                bail!("`center` must contain exactly one child");
            }
        }
        LayoutKind::Stack | LayoutKind::Row => {
            let name = if node.kind == LayoutKind::Stack {
                "stack"
            } else {
                "row"
            };
            if node.text.is_some() {
                bail!("`{name}` does not take a text literal");
            }
            if node.format.is_some() {
                bail!("`{name}` does not accept a `format` property");
            }
            if has_binding_or_action_properties(node) {
                bail!("`{name}` cannot have binding or action properties");
            }
            if node.children.is_empty() {
                bail!("`{name}` needs at least one child");
            }
        }
        LayoutKind::Label => {
            if !node.children.is_empty() {
                bail!("`label` cannot contain child nodes");
            }
            if node.action.is_some() {
                bail!("`label` cannot have an `action` property");
            }
            if node.submit.is_some() || node.placeholder.is_some() || node.select.is_some() {
                bail!("`label` only accepts `format` and `bind` properties");
            }
            if node.text.is_none() == node.bind.is_none() {
                bail!("`label` needs exactly one of a text literal or a `bind` property");
            }
            if let Some(binding) = &node.bind
                && binding.trim().is_empty()
            {
                bail!("`label` cannot bind to an empty state name");
            }
        }
        LayoutKind::Button => {
            if node.text.is_none() {
                bail!("`button` requires a text literal");
            }
            if node.bind.is_some() {
                bail!("`button` cannot bind its caption in this prototype");
            }
            if node.submit.is_some() || node.placeholder.is_some() || node.select.is_some() {
                bail!("`button` only accepts `format` and `action` properties");
            }
            if !node.children.is_empty() {
                bail!("`button` cannot contain child nodes");
            }
            if let Some(action) = &node.action {
                if action.trim().is_empty() {
                    bail!("`button` cannot use an empty action name");
                }
            } else {
                bail!("`button` requires an `action` property");
            }
        }
        LayoutKind::TextField => {
            if node.text.is_some() {
                bail!("`textfield` does not take a text literal");
            }
            if !node.children.is_empty() {
                bail!("`textfield` cannot contain child nodes");
            }
            if node.action.is_some() || node.select.is_some() {
                bail!("`textfield` does not accept `action` or `select` properties");
            }
            if node
                .bind
                .as_deref()
                .is_none_or(|name| name.trim().is_empty())
            {
                bail!("`textfield` requires a `bind` state property");
            }
            if node
                .submit
                .as_deref()
                .is_some_and(|name| name.trim().is_empty())
            {
                bail!("`textfield` cannot submit an empty action name");
            }
        }
        LayoutKind::List => {
            if node.text.is_some() {
                bail!("`list` does not take a text literal");
            }
            if !node.children.is_empty() {
                bail!("`list` cannot contain child nodes");
            }
            if node.action.is_some() || node.submit.is_some() || node.placeholder.is_some() {
                bail!("`list` does not accept `action`, `submit`, or `placeholder` properties");
            }
            if node
                .bind
                .as_deref()
                .is_none_or(|name| name.trim().is_empty())
            {
                bail!("`list` requires a `bind` state property");
            }
            if node
                .select
                .as_deref()
                .is_some_and(|name| name.trim().is_empty())
            {
                bail!("`list` cannot select an empty state name");
            }
        }
    }
    for child in &node.children {
        validate_node(child)?;
    }
    Ok(())
}

fn has_binding_or_action_properties(node: &LayoutNode) -> bool {
    node.bind.is_some()
        || node.action.is_some()
        || node.submit.is_some()
        || node.placeholder.is_some()
        || node.select.is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIMPLE: &str = r#"
        # a tiny layout
        scene {
            format "page"
            center {
                label "Hello, World!" {
                    format "title"
                }
            }
        }
    "#;

    const COUNTER: &str = r#"
        scene {
            format "page"
            center {
                stack {
                    label "Counter" {
                        format "caption"
                    }
                    label {
                        bind "count"
                        format "number"
                    }
                    row {
                        button "−1" {
                            action "decrement"
                            format "button"
                        }
                        button "Reset" {
                            action "reset"
                            format "button"
                        }
                        button "+1" {
                            action "increment"
                            format "button"
                        }
                    }
                }
            }
        }
    "#;

    #[test]
    fn parses_scene_center_label() {
        let root = parse(SIMPLE).unwrap();
        assert_eq!(root.kind, LayoutKind::Scene);
        assert_eq!(root.format.as_deref(), Some("page"));
        assert_eq!(root.children.len(), 1);
        assert_eq!(root.children[0].kind, LayoutKind::Center);
        assert_eq!(root.children[0].children[0].kind, LayoutKind::Label);
        assert_eq!(
            root.children[0].children[0].text.as_deref(),
            Some("Hello, World!")
        );
        assert_eq!(
            root.children[0].children[0].format.as_deref(),
            Some("title")
        );
        assert_eq!(root.referenced_formats(), vec!["page", "title"]);
    }

    #[test]
    fn rejects_unknown_nodes() {
        let error = parse(r#"scene { box { label "nope" } }"#).unwrap_err();
        assert!(error.to_string().contains("unknown layout node"));
    }

    #[test]
    fn rejects_a_missing_root_scene() {
        let error = parse(r#"label "no root""#).unwrap_err();
        assert!(error.to_string().contains("scene"));
    }

    #[test]
    fn parses_counter_layout_with_bindings_and_actions() {
        let root = parse(COUNTER).unwrap();
        let stack = &root.children[0].children[0];
        assert_eq!(stack.kind, LayoutKind::Stack);
        assert_eq!(stack.children[0].text.as_deref(), Some("Counter"));
        assert_eq!(stack.children[1].bind.as_deref(), Some("count"));
        assert!(stack.children[1].text.is_none());
        let row = &stack.children[2];
        assert_eq!(row.kind, LayoutKind::Row);
        assert_eq!(row.children.len(), 3);
        assert_eq!(row.children[0].action.as_deref(), Some("decrement"));
        assert_eq!(root.referenced_bindings(), vec!["count"]);
        assert_eq!(
            root.referenced_actions(),
            vec!["decrement", "reset", "increment"]
        );
    }

    #[test]
    fn button_requires_an_action() {
        let error = parse(r#"scene { button "Click" { format "button" } }"#).unwrap_err();
        assert!(error.to_string().contains("action"));
    }
}
