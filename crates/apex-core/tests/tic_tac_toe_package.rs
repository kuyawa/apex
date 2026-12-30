use std::path::Path;

use apex_core::apl::{LayoutKind, LayoutNode};
use apex_core::apx;
use apex_core::script::{Runtime, Value};

fn package_path() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("apps/v2/tic-tac-toe/tic-tac-toe.apx")
}

fn text(runtime: &Runtime, name: &str) -> String {
    match runtime.value(name) {
        Some(Value::Text(value)) => value.clone(),
        other => panic!("{name} is not text: {other:?}"),
    }
}

fn flag(runtime: &Runtime, name: &str) -> bool {
    match runtime.value(name) {
        Some(Value::Bool(value)) => *value,
        other => panic!("{name} is not bool: {other:?}"),
    }
}

fn walk<'a>(node: &'a LayoutNode, out: &mut Vec<&'a LayoutNode>) {
    out.push(node);
    for child in &node.children {
        walk(child, out);
    }
}

#[test]
fn tic_tac_toe_loads_without_permissions_and_a_square_grid() {
    let app = apx::load_path(&package_path()).expect("tic-tac-toe.apx should load");
    assert_eq!(app.manifest.id, "net.kuyawa.tictactoe");
    assert!(app.manifest.permissions.is_empty());
    assert!(app.icon.is_some());

    let mut nodes = Vec::new();
    walk(&app.layout, &mut nodes);
    let cells: Vec<_> = nodes
        .iter()
        .filter(|node| node.kind == LayoutKind::Button && node.bind.is_some())
        .collect();
    assert_eq!(cells.len(), 9);
    for (index, cell) in cells.iter().enumerate() {
        assert_eq!(cell.bind.as_deref(), Some(format!("c{index}").as_str()));
        assert_eq!(cell.enabled.as_deref(), Some(format!("e{index}").as_str()));
        assert_eq!(
            cell.action.as_deref(),
            Some(format!("play{index}").as_str())
        );
        assert_eq!(cell.fill.as_deref(), Some("true"));
        assert_eq!(cell.square.as_deref(), Some("true"));
    }
    let nowrap_rows = nodes
        .iter()
        .filter(|node| node.kind == LayoutKind::Row && node.nowrap.as_deref() == Some("true"))
        .count();
    assert!(nowrap_rows >= 3, "three board rows must stay horizontal");
}

#[test]
fn tic_tac_toe_x_wins_and_locked_cells_stay_locked() {
    let mut app = apx::load_path(&package_path()).unwrap();
    assert_eq!(text(&app.runtime, "status"), "X to move");
    assert_eq!(app.runtime.int("moves"), Some(0));
    for index in 0..9 {
        assert_eq!(text(&app.runtime, &format!("c{index}")), "·");
        assert!(flag(&app.runtime, &format!("e{index}")));
    }

    app.runtime.perform("play0").unwrap(); // X
    assert_eq!(text(&app.runtime, "c0"), "X");
    assert!(!flag(&app.runtime, "e0"));
    assert!(!flag(&app.runtime, "x_turn"));
    assert_eq!(text(&app.runtime, "status"), "O to move");

    app.runtime.perform("play0").unwrap(); // occupied: guarded by e0
    assert_eq!(text(&app.runtime, "c0"), "X");
    assert_eq!(app.runtime.int("moves"), Some(1));
    assert_eq!(text(&app.runtime, "status"), "O to move");

    app.runtime.perform("play4").unwrap(); // O
    app.runtime.perform("play1").unwrap(); // X
    app.runtime.perform("play5").unwrap(); // O
    app.runtime.perform("play2").unwrap(); // X wins top row
    assert_eq!(text(&app.runtime, "outcome"), "X");
    assert_eq!(text(&app.runtime, "status"), "X wins!");
    assert_eq!(app.runtime.int("x_wins"), Some(1));
    assert_eq!(app.runtime.int("o_wins"), Some(0));
    for index in 0..9 {
        assert!(!flag(&app.runtime, &format!("e{index}")), "e{index}");
    }

    app.runtime.perform("play6").unwrap(); // no-op after a win
    assert_eq!(text(&app.runtime, "c6"), "·");
    assert_eq!(app.runtime.int("moves"), Some(5));

    app.runtime.perform("new_round").unwrap();
    assert_eq!(text(&app.runtime, "status"), "X to move");
    assert_eq!(app.runtime.int("moves"), Some(0));
    assert_eq!(app.runtime.int("x_wins"), Some(1));
    for index in 0..9 {
        assert_eq!(text(&app.runtime, &format!("c{index}")), "·");
        assert!(flag(&app.runtime, &format!("e{index}")));
    }
}

#[test]
fn tic_tac_toe_o_can_win_and_draw_counts() {
    let mut app = apx::load_path(&package_path()).unwrap();

    // X0 O3 X1 O4 X8 O5 -> O wins column 3,4,5.
    for action in ["play0", "play3", "play1", "play4", "play8", "play5"] {
        app.runtime.perform(action).unwrap();
    }
    assert_eq!(text(&app.runtime, "status"), "O wins!");
    assert_eq!(app.runtime.int("o_wins"), Some(1));

    app.runtime.perform("new_round").unwrap();
    // X O X O O X O X X → full board, no three in a row.
    for action in [
        "play0", "play3", "play1", "play4", "play5", "play8", "play6", "play2", "play7",
    ] {
        app.runtime.perform(action).unwrap();
    }
    assert_eq!(text(&app.runtime, "status"), "Draw game!");
    assert_eq!(app.runtime.int("draws"), Some(1));
    assert_eq!(app.runtime.int("o_wins"), Some(1));

    app.runtime.perform("reset_scores").unwrap();
    assert_eq!(app.runtime.int("x_wins"), Some(0));
    assert_eq!(app.runtime.int("o_wins"), Some(0));
    assert_eq!(app.runtime.int("draws"), Some(0));
}

#[test]
fn tic_tac_toe_uses_semantic_tokens_roles_and_weights() {
    use apex_core::apf::{ColorSpec, ControlRole};

    let app = apx::load_path(&package_path()).expect("tic-tac-toe.apx should load");
    assert!(app.formats.is_themed());
    assert_eq!(
        app.formats.get("page").unwrap().background,
        Some(ColorSpec::Token("background".to_owned()))
    );
    assert_eq!(
        app.formats.get("title").unwrap().color,
        Some(ColorSpec::Token("text".to_owned()))
    );
    assert_eq!(app.formats.get("title").unwrap().weight, Some(600));
    assert_eq!(
        app.formats.get("cell").unwrap().role,
        Some(ControlRole::Secondary)
    );
    assert_eq!(
        app.formats.get("control").unwrap().role,
        Some(ControlRole::Primary)
    );
    assert_eq!(
        app.formats.get("x_mark").unwrap().color,
        Some(ColorSpec::Token("accent-text".to_owned()))
    );
}
