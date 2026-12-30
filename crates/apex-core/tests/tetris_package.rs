use std::path::Path;
use std::sync::Mutex;

use apex_core::apl::{LayoutKind, LayoutNode};
use apex_core::apx;

fn package_path() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("apps/v2/tetris/tetris.apx")
}

fn kinds(node: &LayoutNode, found: &mut Vec<LayoutKind>) {
    found.push(node.kind);
    for child in &node.children {
        kinds(child, found);
    }
}

#[test]
fn tetris_is_a_single_custom_drawn_canvas_with_no_widgets() {
    let app = apx::load_path(&package_path()).expect("load Tetris");
    assert_eq!(app.manifest.id, "net.kuyawa.tetris");
    assert!(app.manifest.permissions.is_empty());
    let mut found = Vec::new();
    kinds(&app.layout, &mut found);
    assert!(found.contains(&LayoutKind::Canvas));
    assert!(!found.contains(&LayoutKind::Label));
    assert!(!found.contains(&LayoutKind::Button));
    assert!(!found.contains(&LayoutKind::Image));
    let canvas = app
        .layout
        .children
        .iter()
        .find(|node| node.kind == LayoutKind::Canvas)
        .expect("Tetris canvas");
    assert_eq!(canvas.text.as_deref(), Some("Tetris"));
    assert_eq!(canvas.bind.as_deref(), Some("frame"));
    assert_eq!(canvas.action.as_deref(), Some("canvas_event"));
    assert_eq!(canvas.tick.as_deref(), Some("ticking"));
    assert_eq!(canvas.back_when.as_deref(), Some("help_on"));
    assert!(canvas.children.is_empty());
}

use apex_core::script::{Runtime, Value};

static CANVAS_TEST_LOCK: Mutex<()> = Mutex::new(());

fn send_tetris_event(runtime: &mut Runtime, event: Vec<Value>) {
    apex_core::canvas::publish_event(event, 560, 800);
    runtime
        .perform("canvas_event")
        .expect("canvas event action");
}

fn int_at(value: &Value, index: usize) -> i64 {
    match value {
        Value::List(items) => match &items[index] {
            Value::Int(value) => *value,
            other => panic!("expected int at {index}, got {other:?}"),
        },
        other => panic!("expected list, got {other:?}"),
    }
}

struct CanvasGeometry {
    bx: i64,
    by: i64,
    bw: i64,
    bh: i64,
    hs: i64,
    hx: i64,
    hy: i64,
}

fn geometry(runtime: &Runtime) -> CanvasGeometry {
    let g = runtime.value("g").expect("canvas geometry");
    CanvasGeometry {
        bx: int_at(g, 4),
        by: int_at(g, 5),
        bw: int_at(g, 6),
        bh: int_at(g, 7),
        hs: int_at(g, 8),
        hx: int_at(g, 9),
        hy: int_at(g, 10),
    }
}

fn tap(runtime: &mut Runtime, x: i64, y: i64) {
    send_tetris_event(
        runtime,
        vec![Value::Text("tap".into()), Value::Int(x), Value::Int(y)],
    );
}

fn key(runtime: &mut Runtime, name: &str) {
    send_tetris_event(
        runtime,
        vec![Value::Text("key".into()), Value::Text(name.into())],
    );
}

#[test]
fn tetris_canvas_script_handles_taps_gravity_help_back_and_pause() {
    let _guard = CANVAS_TEST_LOCK
        .lock()
        .unwrap_or_else(|error| error.into_inner());
    let mut app = apx::load_path(&package_path()).expect("load Tetris");
    send_tetris_event(&mut app.runtime, vec![Value::Text("ready".into())]);
    assert_eq!(app.runtime.int("phase"), Some(0));
    let frame_len = match app.runtime.value("frame") {
        Some(Value::List(items)) => items.len(),
        _ => 0,
    };
    assert!(frame_len > 0);

    key(&mut app.runtime, "enter");
    assert_eq!(app.runtime.int("phase"), Some(1));
    assert_eq!(app.runtime.value("ticking"), Some(&Value::Bool(true)));

    let geo = geometry(&app.runtime);
    let center_y = geo.by + geo.bh / 2;
    let start_x = app.runtime.int("px").unwrap();

    tap(&mut app.runtime, geo.bx + geo.bw / 2, center_y);
    assert_eq!(app.runtime.int("rot"), Some(1), "center tap rotates");
    tap(&mut app.runtime, geo.bx + geo.bw / 20, center_y);
    assert_eq!(
        app.runtime.int("px"),
        Some(start_x - 1),
        "left columns move left"
    );
    tap(&mut app.runtime, geo.bx + geo.bw - geo.bw / 20, center_y);
    assert_eq!(
        app.runtime.int("px"),
        Some(start_x),
        "right columns move right"
    );

    tap(
        &mut app.runtime,
        geo.bx + geo.bw / 2,
        geo.by + geo.bh - geo.bh / 40,
    );
    assert!(
        app.runtime.int("score").unwrap() > 0,
        "bottom rows hard-drop"
    );
    let board_has_blocks = match app.runtime.value("board") {
        Some(Value::List(items)) => items.iter().any(|value| value != &Value::Int(0)),
        _ => false,
    };
    assert!(board_has_blocks);

    let y_before_tick = app.runtime.int("py").unwrap();
    send_tetris_event(
        &mut app.runtime,
        vec![Value::Text("tick".into()), Value::Int(16)],
    );
    assert_eq!(
        app.runtime.int("py"),
        Some(y_before_tick),
        "short tick does not move"
    );
    send_tetris_event(
        &mut app.runtime,
        vec![Value::Text("tick".into()), Value::Int(700)],
    );
    assert_eq!(
        app.runtime.int("py"),
        Some(y_before_tick + 1),
        "gravity advances"
    );

    tap(&mut app.runtime, geo.hx + geo.hs / 2, geo.hy + geo.hs / 2);
    assert_eq!(app.runtime.value("help_on"), Some(&Value::Bool(true)));
    send_tetris_event(&mut app.runtime, vec![Value::Text("back".into())]);
    assert_eq!(app.runtime.value("help_on"), Some(&Value::Bool(false)));

    key(&mut app.runtime, "p");
    assert_eq!(app.runtime.int("phase"), Some(2));
    key(&mut app.runtime, "p");
    assert_eq!(app.runtime.int("phase"), Some(1));
}

#[test]
fn tetris_canvas_script_clears_a_full_row_for_score() {
    let _guard = CANVAS_TEST_LOCK
        .lock()
        .unwrap_or_else(|error| error.into_inner());
    let mut app = apx::load_path(&package_path()).expect("load Tetris");
    send_tetris_event(&mut app.runtime, vec![Value::Text("ready".into())]);
    key(&mut app.runtime, "enter");

    let mut cells = vec![Value::Int(0); 200];
    for x in 0..8 {
        cells[19 * 10 + x] = Value::Int(1);
    }
    *app.runtime.value_mut("board").unwrap() = Value::List(cells);
    app.runtime.set_int("piece", 1).unwrap(); // O
    app.runtime.set_int("rot", 0).unwrap();
    app.runtime.set_int("px", 8).unwrap();
    app.runtime.set_int("py", 18).unwrap();
    key(&mut app.runtime, "down");

    assert_eq!(app.runtime.int("lines"), Some(1));
    assert_eq!(app.runtime.int("score"), Some(100));
    let remaining = match app.runtime.value("board") {
        Some(Value::List(items)) => items
            .iter()
            .filter(|value| **value != Value::Int(0))
            .count(),
        _ => panic!("board"),
    };
    assert_eq!(remaining, 2, "the cleared row leaves the O top cells");
}
