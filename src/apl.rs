use anyhow::{Result, bail};

use crate::lexer::{Cursor, TokenKind, lex};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayoutKind {
    Scene,
    Center,
    Label,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayoutNode {
    pub kind: LayoutKind,
    pub text: Option<String>,
    pub format: Option<String>,
    pub children: Vec<LayoutNode>,
}

impl LayoutNode {
    pub fn referenced_formats(&self) -> Vec<&str> {
        let mut result = Vec::new();
        self.collect_formats(&mut result);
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
        _ => bail!("line {line}: unknown layout node `{word}`"),
    };

    let text = if matches!(cursor.peek_kind(), Some(TokenKind::Str(_))) {
        Some(cursor.expect_string("label text")?.0)
    } else {
        None
    };

    let mut format = None;
    let mut children = Vec::new();
    let has_block = cursor.eat_lbrace();

    if has_block {
        loop {
            match cursor.peek_kind() {
                Some(TokenKind::RBrace) => {
                    cursor.bump();
                    break;
                }
                Some(TokenKind::Ident(current)) if current == "format" => {
                    let (_, property_line) = cursor.expect_ident("`format`")?;
                    let (name, value_line) = cursor.expect_string("a format name")?;
                    if format.is_some() {
                        bail!("line {value_line}: duplicate `format` on `{word}`");
                    }
                    let _ = property_line;
                    format = Some(name);
                }
                Some(TokenKind::Ident(_)) => children.push(parse_node(cursor)?),
                Some(_) => {
                    let line = cursor.peek().map(|token| token.line).unwrap_or(0);
                    bail!("line {line}: expected a child node or `format` property");
                }
                None => bail!("unclosed block for `{word}` beginning at line {line}"),
            }
        }
    }

    if matches!(kind, LayoutKind::Scene | LayoutKind::Center) && !has_block {
        bail!("line {line}: `{word}` requires a block");
    }

    Ok(LayoutNode {
        kind,
        text,
        format,
        children,
    })
}

fn validate_node(node: &LayoutNode) -> Result<()> {
    match node.kind {
        LayoutKind::Scene => {
            if node.text.is_some() {
                bail!("`scene` does not take a text literal");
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
                bail!("`center` does not accept a `format` property in prototype 0");
            }
            if node.children.len() != 1 {
                bail!("prototype 0 requires `center` to contain exactly one child");
            }
        }
        LayoutKind::Label => {
            if node.text.is_none() {
                bail!("`label` requires a text literal");
            }
            if !node.children.is_empty() {
                bail!("`label` cannot contain child nodes");
            }
        }
    }
    for child in &node.children {
        validate_node(child)?;
    }
    Ok(())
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
}
