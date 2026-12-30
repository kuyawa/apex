use anyhow::{Result, bail};

use crate::lexer::{Cursor, TokenKind, lex};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayoutKind {
    Scene,
    Center,
    Screen,
    Header,
    Footer,
    Sides,
    Label,
    Image,
    Thumbnails,
    Stack,
    Row,
    Button,
    TextField,
    List,
    Checklist,
    Table,
    DataTable,
    Camera,
    Lan,
    Chat,
    Canvas,
    WebView,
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
    pub checked: Option<String>,
    pub toggle: Option<String>,
    pub delete: Option<String>,
    pub badge: Option<String>,
    pub cycle: Option<String>,
    pub onselect: Option<String>,
    pub empty: Option<String>,
    pub fill: Option<String>,
    pub enabled: Option<String>,
    pub invalid: Option<String>,
    pub helper: Option<String>,
    pub warning: Option<String>,
    pub disabled: Option<String>,
    pub nowrap: Option<String>,
    pub square: Option<String>,
    pub icon: Option<String>,
    pub fit: Option<String>,
    pub when: Option<String>,
    pub headers: Option<String>,
    pub bindings: Option<String>,
    pub align: Option<String>,
    pub facing: Option<String>,
    pub mode: Option<String>,
    pub tick: Option<String>,
    pub back_when: Option<String>,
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
        if let Some(name) = &self.checked {
            result.push(name);
        }
        if let Some(name) = &self.badge {
            result.push(name);
        }
        if let Some(name) = &self.enabled {
            result.push(name);
        }
        if let Some(name) = &self.invalid {
            result.push(name);
        }
        if let Some(name) = &self.helper {
            result.push(name);
        }
        if let Some(name) = &self.warning {
            result.push(name);
        }
        if let Some(name) = &self.disabled {
            result.push(name);
        }
        if let Some(name) = &self.when {
            result.push(name);
        }
        if let Some(list) = &self.bindings {
            for name in list.split('|') {
                let name = name.trim();
                if !name.is_empty() {
                    result.push(name);
                }
            }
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
        if let Some(name) = &self.toggle {
            result.push(name);
        }
        if let Some(name) = &self.delete {
            result.push(name);
        }
        if let Some(name) = &self.cycle {
            result.push(name);
        }
        if let Some(name) = &self.onselect {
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
        "screen" => LayoutKind::Screen,
        "header" => LayoutKind::Header,
        "footer" => LayoutKind::Footer,
        "sides" => LayoutKind::Sides,
        "label" => LayoutKind::Label,
        "image" => LayoutKind::Image,
        "thumbnails" => LayoutKind::Thumbnails,
        "stack" => LayoutKind::Stack,
        "row" => LayoutKind::Row,
        "button" => LayoutKind::Button,
        "textfield" => LayoutKind::TextField,
        "list" => LayoutKind::List,
        "checklist" => LayoutKind::Checklist,
        "table" => LayoutKind::Table,
        "datatable" => LayoutKind::DataTable,
        "camera" => LayoutKind::Camera,
        "lan" => LayoutKind::Lan,
        "chat" => LayoutKind::Chat,
        "canvas" => LayoutKind::Canvas,
        "webview" => LayoutKind::WebView,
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
    let mut checked = None;
    let mut toggle = None;
    let mut delete = None;
    let mut badge = None;
    let mut cycle = None;
    let mut onselect = None;
    let mut empty = None;
    let mut fill = None;
    let mut enabled = None;
    let mut invalid = None;
    let mut helper = None;
    let mut warning = None;
    let mut disabled = None;
    let mut nowrap = None;
    let mut square = None;
    let mut icon = None;
    let mut fit = None;
    let mut when = None;
    let mut headers = None;
    let mut bindings = None;
    let mut align = None;
    let mut facing = None;
    let mut mode = None;
    let mut tick = None;
    let mut back_when = None;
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
                        "format" | "bind" | "action" | "submit" | "placeholder" | "select"
                        | "checked" | "toggle" | "delete" | "badge" | "cycle" | "onselect"
                        | "empty" | "fill" | "enabled" | "invalid" | "helper" | "warning"
                        | "disabled" | "nowrap" | "square" | "when" | "headers" | "bindings"
                        | "align" | "facing" | "mode" | "tick" | "back_when" | "icon" | "fit" => {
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
                                "checked" => {
                                    if checked.is_some() {
                                        bail!(
                                            "line {property_line}: duplicate `checked` on `{word}`"
                                        );
                                    }
                                    checked = Some(value);
                                }
                                "toggle" => {
                                    if toggle.is_some() {
                                        bail!(
                                            "line {property_line}: duplicate `toggle` on `{word}`"
                                        );
                                    }
                                    toggle = Some(value);
                                }
                                "delete" => {
                                    if delete.is_some() {
                                        bail!(
                                            "line {property_line}: duplicate `delete` on `{word}`"
                                        );
                                    }
                                    delete = Some(value);
                                }
                                "badge" => {
                                    if badge.is_some() {
                                        bail!(
                                            "line {property_line}: duplicate `badge` on `{word}`"
                                        );
                                    }
                                    badge = Some(value);
                                }
                                "cycle" => {
                                    if cycle.is_some() {
                                        bail!(
                                            "line {property_line}: duplicate `cycle` on `{word}`"
                                        );
                                    }
                                    cycle = Some(value);
                                }
                                "onselect" => {
                                    if onselect.is_some() {
                                        bail!(
                                            "line {property_line}: duplicate `onselect` on `{word}`"
                                        );
                                    }
                                    onselect = Some(value);
                                }
                                "empty" => {
                                    if empty.is_some() {
                                        bail!(
                                            "line {property_line}: duplicate `empty` on `{word}`"
                                        );
                                    }
                                    empty = Some(value);
                                }
                                "fill" => {
                                    if fill.is_some() {
                                        bail!("line {property_line}: duplicate `fill` on `{word}`");
                                    }
                                    fill = Some(value);
                                }
                                "enabled" => {
                                    if enabled.is_some() {
                                        bail!(
                                            "line {property_line}: duplicate `enabled` on `{word}`"
                                        );
                                    }
                                    enabled = Some(value);
                                }
                                "invalid" => {
                                    if invalid.is_some() {
                                        bail!(
                                            "line {property_line}: duplicate `invalid` on `{word}`"
                                        );
                                    }
                                    invalid = Some(value);
                                }
                                "helper" => {
                                    if helper.is_some() {
                                        bail!(
                                            "line {property_line}: duplicate `helper` on `{word}`"
                                        );
                                    }
                                    helper = Some(value);
                                }
                                "warning" => {
                                    if warning.is_some() {
                                        bail!(
                                            "line {property_line}: duplicate `warning` on `{word}`"
                                        );
                                    }
                                    warning = Some(value);
                                }
                                "disabled" => {
                                    if disabled.is_some() {
                                        bail!(
                                            "line {property_line}: duplicate `disabled` on `{word}`"
                                        );
                                    }
                                    disabled = Some(value);
                                }
                                "nowrap" => {
                                    if nowrap.is_some() {
                                        bail!(
                                            "line {property_line}: duplicate `nowrap` on `{word}`"
                                        );
                                    }
                                    nowrap = Some(value);
                                }
                                "square" => {
                                    if square.is_some() {
                                        bail!(
                                            "line {property_line}: duplicate `square` on `{word}`"
                                        );
                                    }
                                    square = Some(value);
                                }
                                "icon" => {
                                    if icon.is_some() {
                                        bail!("line {property_line}: duplicate `icon` on `{word}`");
                                    }
                                    icon = Some(value);
                                }
                                "fit" => {
                                    if fit.is_some() {
                                        bail!("line {property_line}: duplicate `fit` on `{word}`");
                                    }
                                    fit = Some(value);
                                }
                                "when" => {
                                    if when.is_some() {
                                        bail!("line {property_line}: duplicate `when` on `{word}`");
                                    }
                                    when = Some(value);
                                }
                                "headers" => {
                                    if headers.is_some() {
                                        bail!(
                                            "line {property_line}: duplicate `headers` on `{word}`"
                                        );
                                    }
                                    headers = Some(value);
                                }
                                "bindings" => {
                                    if bindings.is_some() {
                                        bail!(
                                            "line {property_line}: duplicate `bindings` on `{word}`"
                                        );
                                    }
                                    bindings = Some(value);
                                }
                                "align" => {
                                    if align.is_some() {
                                        bail!(
                                            "line {property_line}: duplicate `align` on `{word}`"
                                        );
                                    }
                                    align = Some(value);
                                }
                                "facing" => {
                                    if facing.is_some() {
                                        bail!(
                                            "line {property_line}: duplicate `facing` on `{word}`"
                                        );
                                    }
                                    facing = Some(value);
                                }
                                "mode" => {
                                    if mode.is_some() {
                                        bail!("line {property_line}: duplicate `mode` on `{word}`");
                                    }
                                    mode = Some(value);
                                }
                                "tick" => {
                                    if tick.is_some() {
                                        bail!("line {property_line}: duplicate `tick` on `{word}`");
                                    }
                                    tick = Some(value);
                                }
                                "back_when" => {
                                    if back_when.is_some() {
                                        bail!(
                                            "line {property_line}: duplicate `back_when` on `{word}`"
                                        );
                                    }
                                    back_when = Some(value);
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
        checked,
        toggle,
        delete,
        badge,
        cycle,
        onselect,
        empty,
        fill,
        enabled,
        invalid,
        helper,
        warning,
        disabled,
        nowrap,
        square,
        icon,
        fit,
        when,
        headers,
        bindings,
        align,
        facing,
        mode,
        tick,
        back_when,
        children,
    })
}

fn validate_node(node: &LayoutNode) -> Result<()> {
    if node.when.is_some() && node.kind != LayoutKind::Scene {
        bail!("`when` is only valid on `scene` nodes");
    }
    if node.align.is_some() && node.kind != LayoutKind::DataTable {
        bail!("`align` is only valid on `datatable` nodes");
    }
    if node.kind != LayoutKind::Table && (node.badge.is_some() || node.cycle.is_some()) {
        bail!("`badge` and `cycle` are only valid on `table` nodes");
    }
    if node.onselect.is_some()
        && !matches!(
            node.kind,
            LayoutKind::Table | LayoutKind::DataTable | LayoutKind::Thumbnails
        )
    {
        bail!("`onselect` is only valid on `table` and `datatable` nodes");
    }
    if node.empty.is_some()
        && !matches!(
            node.kind,
            LayoutKind::Table
                | LayoutKind::List
                | LayoutKind::DataTable
                | LayoutKind::Thumbnails
                | LayoutKind::Chat
        )
    {
        bail!(
            "`empty` is only valid on `table`, `list`, `datatable`, `thumbnails` and `chat` nodes"
        );
    }
    if node.fill.is_some()
        && !matches!(
            node.kind,
            LayoutKind::Row
                | LayoutKind::TextField
                | LayoutKind::Button
                | LayoutKind::Image
                | LayoutKind::Screen
                | LayoutKind::WebView
        )
    {
        bail!(
            "`fill` is only valid on `screen`, `row`, `textfield`, `button`, `image` and `webview` nodes"
        );
    }
    if node
        .fill
        .as_deref()
        .is_some_and(|value| !matches!(value, "true" | "false"))
    {
        bail!("`fill` must be `\"true\"` or `\"false\"`");
    }
    if node.enabled.is_some() && !matches!(node.kind, LayoutKind::Button | LayoutKind::TextField) {
        bail!("`enabled` is only valid on `button` and `textfield` nodes");
    }
    if node.invalid.is_some() && node.kind != LayoutKind::TextField {
        bail!("`invalid` is only valid on `textfield` nodes");
    }
    if node.facing.is_some() && node.kind != LayoutKind::Camera {
        bail!("`facing` is only valid on `camera` nodes");
    }
    if node.mode.is_some() && node.kind != LayoutKind::Camera {
        bail!("`mode` is only valid on `camera` nodes");
    }
    if node.kind == LayoutKind::Camera {
        if !matches!(node.facing.as_deref(), None | Some("front") | Some("back")) {
            bail!("`facing` must be `front` or `back`");
        }
        let mode = node.mode.as_deref().unwrap_or("photo");
        if !matches!(mode, "photo" | "qr") {
            bail!("`mode` must be `photo` or `qr`");
        }
        if mode == "qr" && node.bind.is_none() {
            bail!("a `camera` in `qr` mode needs a `bind` text state variable");
        }
    }
    if node.helper.is_some() && node.kind != LayoutKind::TextField {
        bail!("`helper` is only valid on `textfield` nodes");
    }
    if node.warning.is_some() && node.kind != LayoutKind::TextField {
        bail!("`warning` is only valid on `textfield` nodes");
    }
    if node.disabled.is_some()
        && !matches!(
            node.kind,
            LayoutKind::List
                | LayoutKind::Checklist
                | LayoutKind::Table
                | LayoutKind::DataTable
                | LayoutKind::Thumbnails
        )
    {
        bail!(
            "`disabled` is only valid on `list`, `checklist`, `table`, `datatable` and `thumbnails` nodes"
        );
    }
    if node.nowrap.is_some() && !matches!(node.kind, LayoutKind::Row | LayoutKind::Sides) {
        bail!("`nowrap` is only valid on `row` and `sides` nodes");
    }
    if node.square.is_some() && node.kind != LayoutKind::Button {
        bail!("`square` is only valid on `button` nodes");
    }
    if node.icon.is_some() && node.kind != LayoutKind::Button {
        bail!("`icon` is only valid on `button` nodes");
    }
    if node.fit.is_some() && node.kind != LayoutKind::Row {
        bail!("`fit` is only valid on `row` nodes");
    }
    if node
        .fit
        .as_deref()
        .is_some_and(|fit| !matches!(fit, "true" | "false"))
    {
        bail!("`fit` must be `\"true\"` or `\"false\"`");
    }
    if node.fill.as_deref() == Some("true") && node.fit.as_deref() == Some("true") {
        bail!("a `row` cannot be both `fill` and `fit`");
    }
    if node
        .icon
        .as_deref()
        .is_some_and(|icon| !matches!(icon, "theme" | "contrast"))
    {
        bail!("`icon` must be `\"theme\"` or `\"contrast\"`");
    }
    for (name, value) in [("nowrap", &node.nowrap), ("square", &node.square)] {
        if value
            .as_deref()
            .is_some_and(|value| !matches!(value, "true" | "false"))
        {
            bail!("`{name}` must be `\"true\"` or `\"false\"`");
        }
    }

    match node.kind {
        LayoutKind::Scene => {
            if node
                .text
                .as_deref()
                .is_some_and(|name| name.trim().is_empty())
            {
                bail!("`scene` cannot have an empty name");
            }
            if node.bind.is_some()
                || node.action.is_some()
                || node.submit.is_some()
                || node.placeholder.is_some()
                || node.select.is_some()
                || node.checked.is_some()
                || node.toggle.is_some()
                || node.delete.is_some()
                || node.badge.is_some()
                || node.cycle.is_some()
                || node.onselect.is_some()
                || node.empty.is_some()
                || node.fill.is_some()
                || node.enabled.is_some()
                || node.nowrap.is_some()
                || node.square.is_some()
                || node.headers.is_some()
                || node.bindings.is_some()
            {
                bail!("`scene` accepts only its name, `format`, `when`, and children");
            }
            if node.children.is_empty() {
                bail!("`scene` has no children");
            }
        }
        LayoutKind::DataTable => {
            if node.text.is_some() {
                bail!("`datatable` does not take a text literal");
            }
            if node.headers.is_none() || node.bindings.is_none() {
                bail!("`datatable` needs `headers` and `bindings`");
            }
            if node.select.is_none() {
                bail!("`datatable` needs a `select` binding");
            }
            if let Some(align) = &node.align {
                let header_count = node
                    .headers
                    .as_deref()
                    .unwrap_or_default()
                    .split('|')
                    .map(str::trim)
                    .filter(|header| !header.is_empty())
                    .count();
                let values: Vec<&str> = align.split('|').map(str::trim).collect();
                if values.len() != header_count {
                    bail!("`datatable` align needs one value per column");
                }
                if !values
                    .iter()
                    .all(|value| matches!(*value, "left" | "right"))
                {
                    bail!("`datatable` align must use `left` or `right`");
                }
            }
            if node.bind.is_some()
                || node.checked.is_some()
                || node.toggle.is_some()
                || node.delete.is_some()
                || node.badge.is_some()
                || node.cycle.is_some()
                || node.submit.is_some()
                || node.placeholder.is_some()
            {
                bail!("`datatable` does not accept ToDo table properties");
            }
        }
        LayoutKind::Thumbnails => {
            if node.text.is_some() {
                bail!("`thumbnails` does not take a text literal");
            }
            let bindings: Vec<&str> = node
                .bindings
                .as_deref()
                .unwrap_or_default()
                .split('|')
                .map(str::trim)
                .filter(|name| !name.is_empty())
                .collect();
            if bindings.len() != 1 {
                bail!("`thumbnails` needs one path-list binding in `bindings`");
            }
            if node.select.is_none() {
                bail!("`thumbnails` needs a `select` binding");
            }
            if node.onselect.is_none() {
                bail!("`thumbnails` needs an `onselect` action");
            }
            if node.bind.is_some()
                || node.action.is_some()
                || node.submit.is_some()
                || node.placeholder.is_some()
                || node.checked.is_some()
                || node.toggle.is_some()
                || node.delete.is_some()
                || node.badge.is_some()
                || node.cycle.is_some()
                || node.headers.is_some()
            {
                bail!(
                    "`thumbnails` accepts only `bindings`, `select`, `onselect`, `empty` and `format`"
                );
            }
        }
        LayoutKind::Lan => {
            if node
                .text
                .as_deref()
                .is_none_or(|room| room.trim().is_empty())
            {
                bail!("`lan` requires a room name");
            }
            let bindings: Vec<&str> = node
                .bindings
                .as_deref()
                .unwrap_or_default()
                .split('|')
                .map(str::trim)
                .filter(|name| !name.is_empty())
                .collect();
            if bindings.len() != 2 {
                bail!("`lan` needs exactly two list bindings in `bindings`: messages|peers");
            }
            if node.action.is_none() {
                bail!("`lan` needs an `action`");
            }
            if node
                .checked
                .as_deref()
                .is_none_or(|name| name.trim().is_empty())
            {
                bail!("`lan` needs a `checked` mine-flags state variable");
            }
            if node.format.is_some()
                || node.bind.is_some()
                || node.submit.is_some()
                || node.placeholder.is_some()
                || node.select.is_some()
                || node.toggle.is_some()
                || node.delete.is_some()
                || node.badge.is_some()
                || node.cycle.is_some()
                || node.onselect.is_some()
                || node.empty.is_some()
                || node.fill.is_some()
                || node.enabled.is_some()
                || node.invalid.is_some()
                || node.helper.is_some()
                || node.warning.is_some()
                || node.disabled.is_some()
                || node.nowrap.is_some()
                || node.square.is_some()
                || node.when.is_some()
                || node.headers.is_some()
                || node.facing.is_some()
                || node.mode.is_some()
            {
                bail!("`lan` accepts only its room name, `bindings`, `checked`, and `action`");
            }
            if !node.children.is_empty() {
                bail!("`lan` cannot contain child nodes");
            }
        }
        LayoutKind::Camera => {
            if node.text.is_some() {
                bail!("`camera` does not take a text literal");
            }
            if node.submit.is_some()
                || node.placeholder.is_some()
                || node.select.is_some()
                || node.checked.is_some()
                || node.toggle.is_some()
                || node.delete.is_some()
                || node.badge.is_some()
                || node.cycle.is_some()
                || node.onselect.is_some()
                || node.enabled.is_some()
            {
                bail!(
                    "`camera` accepts only `facing`, `mode`, `bind`, `action`, `format`, and `when`"
                );
            }
            if !node.children.is_empty() {
                bail!("`camera` cannot contain child nodes");
            }
        }
        LayoutKind::Canvas => {
            if node.bind.is_none() {
                bail!("`canvas` needs a `bind` frame command-list state variable");
            }
            if node.action.is_none() {
                bail!("`canvas` needs an `action` event handler");
            }
            if node.format.is_some()
                || node.submit.is_some()
                || node.placeholder.is_some()
                || node.select.is_some()
                || node.checked.is_some()
                || node.toggle.is_some()
                || node.delete.is_some()
                || node.badge.is_some()
                || node.cycle.is_some()
                || node.onselect.is_some()
                || node.empty.is_some()
                || node.fill.is_some()
                || node.enabled.is_some()
                || node.invalid.is_some()
                || node.helper.is_some()
                || node.warning.is_some()
                || node.disabled.is_some()
                || node.nowrap.is_some()
                || node.square.is_some()
                || node.headers.is_some()
                || node.facing.is_some()
                || node.mode.is_some()
            {
                bail!(
                    "`canvas` accepts only `bind`, `action`, `tick`, `back_when`, and optional label text"
                );
            }
            if !node.children.is_empty() {
                bail!("`canvas` cannot contain child nodes");
            }
        }
        LayoutKind::WebView => {
            if node.bind.is_none() {
                bail!("`webview` needs a `bind` URL state variable");
            }
            if node.text.is_some()
                || node.action.is_some()
                || node.submit.is_some()
                || node.placeholder.is_some()
                || node.select.is_some()
                || node.checked.is_some()
                || node.toggle.is_some()
                || node.delete.is_some()
                || node.badge.is_some()
                || node.cycle.is_some()
                || node.onselect.is_some()
                || node.empty.is_some()
                || node.enabled.is_some()
                || node.invalid.is_some()
                || node.helper.is_some()
                || node.warning.is_some()
                || node.disabled.is_some()
                || node.nowrap.is_some()
                || node.square.is_some()
                || node.headers.is_some()
                || node.align.is_some()
                || node.facing.is_some()
                || node.mode.is_some()
                || node.tick.is_some()
                || node.back_when.is_some()
            {
                bail!("`webview` accepts only `bind`, `fill`, `format`, and `when`");
            }
            if !node.children.is_empty() {
                bail!("`webview` cannot contain child nodes");
            }
        }
        LayoutKind::Chat => {
            if node.text.is_some() {
                bail!("`chat` does not take a text literal");
            }
            if node.bind.is_none() {
                bail!("`chat` requires a `bind` text-list state variable");
            }
            if node.action.is_some()
                || node.submit.is_some()
                || node.placeholder.is_some()
                || node.select.is_some()
                || node.toggle.is_some()
                || node.delete.is_some()
                || node.badge.is_some()
                || node.cycle.is_some()
                || node.onselect.is_some()
                || node.enabled.is_some()
                || node.invalid.is_some()
                || node.helper.is_some()
                || node.warning.is_some()
                || node.disabled.is_some()
            {
                bail!("`chat` accepts only `bind`, `checked`, `empty` and `format`");
            }
            if !node.children.is_empty() {
                bail!("`chat` cannot contain child nodes");
            }
        }
        LayoutKind::Image => {
            if node.text.is_some() {
                bail!("`image` does not take a text literal");
            }
            if node.bind.is_none() {
                bail!("`image` requires a `bind` text state variable");
            }
            if node.action.is_some()
                || node.submit.is_some()
                || node.placeholder.is_some()
                || node.select.is_some()
                || node.checked.is_some()
                || node.toggle.is_some()
                || node.delete.is_some()
                || node.badge.is_some()
                || node.cycle.is_some()
                || node.onselect.is_some()
                || node.enabled.is_some()
            {
                bail!("`image` accepts only `bind` and `format`");
            }
            if !node.children.is_empty() {
                bail!("`image` cannot contain child nodes");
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
        LayoutKind::Screen => {
            if node.text.is_some() {
                bail!("`screen` does not take a text literal");
            }
            if node.format.is_some() {
                bail!("`screen` does not accept a `format` property");
            }
            if has_binding_or_action_properties(node) {
                bail!("`screen` cannot have binding or action properties");
            }
            let headers = node
                .children
                .iter()
                .filter(|child| child.kind == LayoutKind::Header)
                .count();
            let footers = node
                .children
                .iter()
                .filter(|child| child.kind == LayoutKind::Footer)
                .count();
            if headers > 1 {
                bail!("`screen` accepts at most one `header` child");
            }
            if footers > 1 {
                bail!("`screen` accepts at most one `footer` child");
            }
            let body_count = node
                .children
                .iter()
                .filter(|child| !matches!(child.kind, LayoutKind::Header | LayoutKind::Footer))
                .count();
            if body_count == 0 {
                bail!("`screen` needs at least one body child between its header and footer");
            }
        }
        LayoutKind::Header | LayoutKind::Footer => {
            if node.text.is_some() {
                bail!("`header` and `footer` do not take a text literal");
            }
            if has_binding_or_action_properties(node) {
                bail!("`header` and `footer` cannot have binding or action properties");
            }
            if node.children.is_empty() {
                bail!("`header` and `footer` need at least one child");
            }
        }
        LayoutKind::Sides => {
            if node.text.is_some() {
                bail!("`sides` does not take a text literal");
            }
            if node.format.is_some() {
                bail!("`sides` does not accept a `format` property");
            }
            if has_binding_or_action_properties(node) {
                bail!("`sides` cannot have binding or action properties");
            }
            if node.children.len() != 2 {
                bail!("`sides` requires exactly two children: left and right");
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
            if node.submit.is_some()
                || node.placeholder.is_some()
                || node.select.is_some()
                || node.checked.is_some()
                || node.toggle.is_some()
                || node.delete.is_some()
            {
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
            if node.text.is_none() == node.bind.is_none() {
                bail!("`button` needs exactly one of a text literal or a `bind` property");
            }
            if node
                .bind
                .as_deref()
                .is_some_and(|binding| binding.trim().is_empty())
            {
                bail!("`button` cannot bind to an empty state name");
            }
            if node.submit.is_some()
                || node.placeholder.is_some()
                || node.select.is_some()
                || node.checked.is_some()
                || node.toggle.is_some()
                || node.delete.is_some()
            {
                bail!(
                    "`button` only accepts `format`, `action`, `bind`, `enabled`, `fill`, `square` and `icon` properties"
                );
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
            if node
                .enabled
                .as_deref()
                .is_some_and(|binding| binding.trim().is_empty())
            {
                bail!("`button` cannot use an empty `enabled` state name");
            }
        }
        LayoutKind::TextField => {
            if node.text.is_some() {
                bail!("`textfield` does not take a text literal");
            }
            if !node.children.is_empty() {
                bail!("`textfield` cannot contain child nodes");
            }
            if node.action.is_some()
                || node.select.is_some()
                || node.checked.is_some()
                || node.toggle.is_some()
                || node.delete.is_some()
            {
                bail!(
                    "`textfield` does not accept `action`, `select`, `checked`, `toggle`, or `delete` properties"
                );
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
            if node.action.is_some()
                || node.submit.is_some()
                || node.placeholder.is_some()
                || node.checked.is_some()
                || node.toggle.is_some()
                || node.delete.is_some()
            {
                bail!(
                    "`list` does not accept `action`, `submit`, `placeholder`, `checked`, `toggle`, or `delete` properties"
                );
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
        LayoutKind::Checklist => {
            if node.text.is_some() {
                bail!("`checklist` does not take a text literal");
            }
            if !node.children.is_empty() {
                bail!("`checklist` cannot contain child nodes");
            }
            if node.action.is_some() || node.submit.is_some() || node.placeholder.is_some() {
                bail!(
                    "`checklist` does not accept `action`, `submit`, or `placeholder` properties"
                );
            }
            for (property, value, required) in [
                ("bind", &node.bind, true),
                ("checked", &node.checked, true),
                ("select", &node.select, true),
                ("toggle", &node.toggle, true),
                ("delete", &node.delete, false),
            ] {
                if required && value.is_none() {
                    bail!("`checklist` requires a `{property}` state property or action");
                }
                if value.as_deref().is_some_and(|name| name.trim().is_empty()) {
                    bail!("`checklist` cannot use an empty `{property}` name");
                }
            }
        }
        LayoutKind::Table => {
            if node.text.is_some() {
                bail!("`table` does not take a text literal");
            }
            if !node.children.is_empty() {
                bail!("`table` cannot contain child nodes");
            }
            if node.action.is_some() || node.submit.is_some() || node.placeholder.is_some() {
                bail!("`table` does not accept `action`, `submit`, or `placeholder` properties");
            }
            for (property, value, required) in [
                ("bind", &node.bind, true),
                ("checked", &node.checked, true),
                ("badge", &node.badge, true),
                ("select", &node.select, true),
                ("toggle", &node.toggle, true),
                ("cycle", &node.cycle, true),
                ("delete", &node.delete, false),
                ("onselect", &node.onselect, false),
            ] {
                if required && value.is_none() {
                    bail!("`table` requires a `{property}` state property or action");
                }
                if value.as_deref().is_some_and(|name| name.trim().is_empty()) {
                    bail!("`table` cannot use an empty `{property}` name");
                }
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
        || node.checked.is_some()
        || node.toggle.is_some()
        || node.delete.is_some()
        || node.enabled.is_some()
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

    #[test]
    fn parses_a_checklist_with_its_state_and_actions() {
        let root = parse(
            r#"
                scene {
                    checklist {
                        bind "todos"
                        checked "done"
                        select "selected"
                        toggle "toggle"
                        delete "delete"
                        format "list"
                    }
                }
            "#,
        )
        .unwrap();
        let node = &root.children[0];
        assert_eq!(node.kind, LayoutKind::Checklist);
        assert_eq!(node.bind.as_deref(), Some("todos"));
        assert_eq!(node.checked.as_deref(), Some("done"));
        assert_eq!(node.select.as_deref(), Some("selected"));
        assert_eq!(node.toggle.as_deref(), Some("toggle"));
        assert_eq!(node.delete.as_deref(), Some("delete"));
        assert_eq!(node.format.as_deref(), Some("list"));
        assert_eq!(
            root.referenced_bindings(),
            vec!["todos", "selected", "done"]
        );
        assert_eq!(root.referenced_actions(), vec!["toggle", "delete"]);
    }

    #[test]
    fn checklist_requires_checked_select_and_toggle() {
        for (missing, source) in [
            (
                "checked",
                r#"scene { checklist { bind "todos" select "selected" toggle "toggle" } }"#,
            ),
            (
                "select",
                r#"scene { checklist { bind "todos" checked "done" toggle "toggle" } }"#,
            ),
            (
                "toggle",
                r#"scene { checklist { bind "todos" checked "done" select "selected" } }"#,
            ),
        ] {
            let error = parse(source).unwrap_err().to_string();
            assert!(error.contains(missing), "{missing}: {error}");
        }
    }

    #[test]
    fn parses_screen_sides_table_and_fill_properties() {
        let root = parse(
            r#"
                scene {
                    screen {
                        header { label "Title" }
                        row {
                            fill "true"
                            textfield { bind "draft" fill "true" submit "add" }
                            button "Add" { action "add" }
                        }
                        table {
                            bind "todos"
                            checked "done"
                            badge "priorities"
                            select "selected"
                            toggle "toggle"
                            cycle "cycle"
                            onselect "select"
                            delete "delete"
                            empty "Nothing here."
                        }
                        footer {
                            sides {
                                row { label "left" }
                                row { button "Clear" { action "clear" } }
                            }
                        }
                    }
                }
            "#,
        )
        .unwrap();
        let screen = &root.children[0];
        assert_eq!(screen.kind, LayoutKind::Screen);
        assert_eq!(screen.children[0].kind, LayoutKind::Header);
        assert_eq!(screen.children[1].kind, LayoutKind::Row);
        assert_eq!(screen.children[1].fill.as_deref(), Some("true"));
        assert_eq!(screen.children[1].children[0].fill.as_deref(), Some("true"));
        let table = &screen.children[2];
        assert_eq!(table.kind, LayoutKind::Table);
        assert_eq!(table.badge.as_deref(), Some("priorities"));
        assert_eq!(table.cycle.as_deref(), Some("cycle"));
        assert_eq!(table.onselect.as_deref(), Some("select"));
        assert_eq!(table.empty.as_deref(), Some("Nothing here."));
        assert_eq!(screen.children[3].kind, LayoutKind::Footer);
        assert_eq!(screen.children[3].children[0].kind, LayoutKind::Sides);
        assert_eq!(
            root.referenced_bindings(),
            vec!["draft", "todos", "selected", "done", "priorities"]
        );
        assert_eq!(
            root.referenced_actions(),
            vec!["add", "add", "toggle", "delete", "cycle", "select", "clear"]
        );
    }

    #[test]
    fn screen_allows_an_optional_header_and_footer_but_requires_a_body() {
        assert!(parse(r#"scene { screen { footer { label "f" } label "body" } }"#).is_ok());
        assert!(parse(r#"scene { screen { header { label "h" } label "body" } }"#).is_ok());
        let empty = parse(r#"scene { screen { } }"#).unwrap_err().to_string();
        assert!(empty.contains("body child"), "{empty}");
        let headers =
            parse(r#"scene { screen { header { label "a" } header { label "b" } label "body" } }"#)
                .unwrap_err()
                .to_string();
        assert!(headers.contains("at most one `header`"), "{headers}");
        let footers =
            parse(r#"scene { screen { footer { label "a" } footer { label "b" } label "body" } }"#)
                .unwrap_err()
                .to_string();
        assert!(footers.contains("at most one `footer`"), "{footers}");

        let bad_sides = parse(r#"scene { sides { label "only one side" } }"#)
            .unwrap_err()
            .to_string();
        assert!(bad_sides.contains("exactly two"), "{bad_sides}");

        let bad_fill = parse(r#"scene { label "nope" { fill "true" } }"#)
            .unwrap_err()
            .to_string();
        assert!(bad_fill.contains("fill"), "{bad_fill}");
    }

    #[test]
    fn datatable_align_takes_one_left_or_right_value_per_column() {
        let root = parse(
            r#"scene { datatable { headers "A|B" bindings "aa|bb" select "sel" align "left|right" } }"#,
        )
        .unwrap();
        assert_eq!(root.children[0].align.as_deref(), Some("left|right"));

        for (layout, expected) in [
            (
                r#"scene { datatable { headers "A|B" bindings "aa|bb" select "sel" align "right" } }"#,
                "one value per column",
            ),
            (
                r#"scene { datatable { headers "A|B" bindings "aa|bb" select "sel" align "left|middle" } }"#,
                "left` or `right",
            ),
            (
                r#"scene { label "no" { align "right" } }"#,
                "only valid on `datatable`",
            ),
        ] {
            let error = parse(layout).unwrap_err().to_string();
            assert!(error.contains(expected), "{error}");
        }
    }

    #[test]
    fn icon_is_a_button_only_theme_or_contrast_property() {
        let root = parse(r#"scene { button "Theme" { action "go" icon "theme" } }"#).unwrap();
        assert_eq!(root.children[0].icon.as_deref(), Some("theme"));

        let invalid = parse(r#"scene { button "Theme" { action "go" icon "sun" } }"#)
            .unwrap_err()
            .to_string();
        assert!(
            invalid.contains("theme") && invalid.contains("contrast"),
            "{invalid}"
        );

        let wrong_kind = parse(r#"scene { label "Theme" { icon "theme" } }"#)
            .unwrap_err()
            .to_string();
        assert!(
            wrong_kind.contains("only valid on `button`"),
            "{wrong_kind}"
        );

        let fit_row = parse(r#"scene { row { fit "true" label "x" } }"#).unwrap();
        assert_eq!(fit_row.children[0].fit.as_deref(), Some("true"));
        let bad_fit = parse(r#"scene { label "x" { fit "true" } }"#)
            .unwrap_err()
            .to_string();
        assert!(bad_fit.contains("only valid on `row`"), "{bad_fit}");
    }

    #[test]
    fn webview_requires_a_url_binding_and_is_a_leaf() {
        let root = parse(r#"scene { webview { bind "page_url" fill "true" } }"#).unwrap();
        assert_eq!(root.children[0].kind, LayoutKind::WebView);
        assert_eq!(root.children[0].bind.as_deref(), Some("page_url"));

        let missing = parse(r#"scene { webview { fill "true" } }"#)
            .unwrap_err()
            .to_string();
        assert!(missing.contains("needs a `bind` URL"), "{missing}");
        let child = parse(r#"scene { webview { bind "url" label "no" } }"#)
            .unwrap_err()
            .to_string();
        assert!(child.contains("cannot contain child"), "{child}");
    }

    #[test]
    fn disabled_is_a_row_mask_on_row_widgets_only() {
        let root = parse(
            r#"scene { datatable { headers "A" bindings "rows" select "sel" disabled "off" } }"#,
        )
        .unwrap();
        let table = &root.children[0];
        assert_eq!(table.disabled.as_deref(), Some("off"));
        assert_eq!(root.referenced_bindings(), vec!["sel", "off", "rows"]);

        let thumbs = parse(
            r#"scene { thumbnails { bindings "photos" select "sel" onselect "pick" disabled "off" } }"#,
        )
        .unwrap();
        assert_eq!(thumbs.children[0].disabled.as_deref(), Some("off"));

        let error = parse(r#"scene { textfield { bind "name" disabled "off" } }"#)
            .unwrap_err()
            .to_string();
        assert!(error.contains("disabled"), "{error}");
    }

    #[test]
    fn invalid_is_a_textfield_binding_and_rejects_other_nodes() {
        let root = parse(r#"scene { textfield { bind "name" invalid "name_bad" } }"#).unwrap();
        let field = &root.children[0];
        assert_eq!(field.invalid.as_deref(), Some("name_bad"));
        assert_eq!(root.referenced_bindings(), vec!["name", "name_bad"]);

        let error = parse(r#"scene { label "No" { invalid "bad" } }"#)
            .unwrap_err()
            .to_string();
        assert!(error.contains("invalid"), "{error}");
    }

    #[test]
    fn helper_and_warning_are_textfield_metadata_bindings() {
        let root = parse(
            r#"scene { textfield { bind "name" helper "name_helper" warning "name_warning" } }"#,
        )
        .unwrap();
        let field = &root.children[0];
        assert_eq!(field.helper.as_deref(), Some("name_helper"));
        assert_eq!(field.warning.as_deref(), Some("name_warning"));
        assert_eq!(
            root.referenced_bindings(),
            vec!["name", "name_helper", "name_warning"]
        );

        let error = parse(r#"scene { label "No" { helper "hint" } }"#)
            .unwrap_err()
            .to_string();
        assert!(error.contains("helper"), "{error}");
        let error = parse(r#"scene { table { warning "warn" } }"#)
            .unwrap_err()
            .to_string();
        assert!(error.contains("warning"), "{error}");
    }

    #[test]
    fn camera_node_requires_valid_facing_mode_and_binding() {
        let ok = parse(r##"scene { camera { facing "front" mode "photo" } }"##).unwrap();
        assert_eq!(ok.children[0].facing.as_deref(), Some("front"));
        let bad = parse(r##"scene { camera { facing "side" } }"##)
            .unwrap_err()
            .to_string();
        assert!(bad.contains("facing"), "{bad}");
        let missing = parse(r##"scene { camera { mode "qr" } }"##)
            .unwrap_err()
            .to_string();
        assert!(missing.contains("bind"), "{missing}");
    }
}
