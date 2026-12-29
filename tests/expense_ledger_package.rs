use std::path::Path;

use apex_appbrowser::apx;
use apex_appbrowser::script::{Runtime, Value};
use apex_appbrowser::view;

fn package_path() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("apps/v2/expense-ledger/expense-ledger.apx")
}

fn text(runtime: &Runtime, name: &str) -> String {
    match runtime.value(name) {
        Some(Value::Text(value)) => value.clone(),
        other => panic!("{name} is not text: {other:?}"),
    }
}

fn ints(runtime: &Runtime, name: &str) -> Vec<i64> {
    match runtime.value(name) {
        Some(Value::List(values)) => values
            .iter()
            .map(|value| match value {
                Value::Int(value) => *value,
                other => panic!("{name} has non-integer item: {other:?}"),
            })
            .collect(),
        other => panic!("{name} is not a list: {other:?}"),
    }
}

fn texts(runtime: &Runtime, name: &str) -> Vec<String> {
    match runtime.value(name) {
        Some(Value::List(values)) => values
            .iter()
            .map(|value| match value {
                Value::Text(value) => value.clone(),
                other => panic!("{name} has non-text item: {other:?}"),
            })
            .collect(),
        other => panic!("{name} is not a list: {other:?}"),
    }
}

fn flag(runtime: &Runtime, name: &str) -> bool {
    match runtime.value(name) {
        Some(Value::Bool(value)) => *value,
        other => panic!("{name} is not bool: {other:?}"),
    }
}

fn set_text(runtime: &mut Runtime, name: &str, value: &str) {
    *runtime.value_mut(name).expect("state exists") = Value::Text(value.to_string());
}

#[test]
fn expense_ledger_loads_zero_permission_with_all_rows_newest_first() {
    let mut app = apx::load_path(&package_path()).expect("expense-ledger.apx should load");
    assert_eq!(app.manifest.id, "net.kuyawa.expenseledger");
    assert!(app.manifest.permissions.is_empty());
    assert!(app.icon.is_some());
    let runtime = &mut app.runtime;
    assert_eq!(
        view::active_scene(&app.layout, runtime).and_then(|scene| scene.text.as_deref()),
        Some("expense-list")
    );
    assert_eq!(ints(runtime, "view_ids"), vec![0, 1, 2, 3, 4, 5]);
    assert_eq!(ints(runtime, "view_ids").len(), 6);
    assert_eq!(texts(runtime, "view_dates")[0], "2026-12-15");
    assert_eq!(
        text(runtime, "list_summary"),
        "6  records  ·  $63.20  total"
    );
    assert!(!flag(runtime, "has_selection"));

    runtime.perform("refresh_view").unwrap();
    assert_eq!(ints(runtime, "view_ids"), vec![0, 1, 2, 3, 4, 5]);
    assert_eq!(
        text(runtime, "list_summary"),
        "6  records  ·  $63.20  total"
    );
}

#[test]
fn expense_ledger_scenes_add_edit_delete_and_selection() {
    let mut app = apx::load_path(&package_path()).unwrap();
    let runtime = &mut app.runtime;
    assert!(flag(runtime, "showing_list"));
    assert!(!flag(runtime, "showing_form"));
    assert!(!flag(runtime, "has_selection"));

    runtime.perform("begin_add").unwrap();
    assert_eq!(
        view::active_scene(&app.layout, runtime).and_then(|scene| scene.text.as_deref()),
        Some("expense-form")
    );
    assert!(flag(runtime, "showing_form"));
    assert!(!flag(runtime, "showing_list"));
    assert_eq!(text(runtime, "form_title"), "Add expense");
    set_text(runtime, "draft_amount", "$12.50");
    set_text(runtime, "draft_category", "Books");
    set_text(runtime, "draft_date", "2026-12-20");
    set_text(runtime, "draft_note", "Notebook");
    runtime.perform("save_expense").unwrap();
    assert_eq!(ints(runtime, "amounts").len(), 7);
    assert_eq!(ints(runtime, "amounts")[6], 1250);
    assert_eq!(texts(runtime, "categories")[6], "Books");
    assert_eq!(ints(runtime, "view_ids").first(), Some(&6));
    assert_eq!(ints(runtime, "view_ids").len(), 7);
    assert_eq!(texts(runtime, "view_dates")[0], "2026-12-20");
    assert_eq!(
        text(runtime, "list_summary"),
        "7  records  ·  $75.70  total"
    );
    assert_eq!(runtime.int("editing"), Some(-1));
    assert!(flag(runtime, "showing_list"));
    assert!(!flag(runtime, "showing_form"));
    assert!(!flag(runtime, "has_selection"));
    assert_eq!(
        view::active_scene(&app.layout, runtime).and_then(|scene| scene.text.as_deref()),
        Some("expense-list")
    );

    runtime.set_int("selected", 0).unwrap();
    assert!(!flag(runtime, "has_selection"));
    runtime.perform("row_selected").unwrap();
    assert!(flag(runtime, "has_selection"));
    runtime.perform("begin_edit").unwrap();
    assert!(flag(runtime, "showing_form"));
    assert_eq!(runtime.int("editing"), Some(6));
    assert_eq!(text(runtime, "draft_amount"), "$12.50");
    set_text(runtime, "draft_amount", "$20.00");
    set_text(runtime, "draft_category", "Office");
    runtime.perform("save_expense").unwrap();
    assert_eq!(ints(runtime, "amounts").len(), 7);
    assert_eq!(ints(runtime, "amounts")[6], 2000);
    assert_eq!(
        text(runtime, "list_summary"),
        "7  records  ·  $83.20  total"
    );
    assert!(flag(runtime, "showing_list"));
    assert!(!flag(runtime, "has_selection"));

    runtime.set_int("selected", 0).unwrap();
    runtime.perform("row_selected").unwrap();
    runtime.perform("delete_selected").unwrap();
    assert_eq!(ints(runtime, "amounts").len(), 6);
    assert_eq!(
        text(runtime, "list_summary"),
        "6  records  ·  $63.20  total"
    );
    assert_eq!(ints(runtime, "view_ids").len(), 6);
    assert!(!flag(runtime, "has_selection"));
    assert!(flag(runtime, "showing_list"));
}

#[test]
fn expense_ledger_rejects_bad_input_and_shows_a_custom_empty_state() {
    let mut app = apx::load_path(&package_path()).unwrap();
    let runtime = &mut app.runtime;
    runtime.perform("begin_add").unwrap();
    assert!(flag(runtime, "showing_form"));
    assert_eq!(text(runtime, "draft_amount"), "");

    set_text(runtime, "draft_amount", "5");
    set_text(runtime, "draft_category", "Misc");
    set_text(runtime, "draft_date", "2026-02-30");
    runtime.perform("save_expense").unwrap();
    assert_eq!(ints(runtime, "amounts").len(), 6);
    assert!(text(runtime, "message").contains("real YYYY-MM-DD"));

    set_text(runtime, "draft_date", "2026-12-20");
    set_text(runtime, "draft_amount", "0");
    runtime.perform("save_expense").unwrap();
    assert_eq!(ints(runtime, "amounts").len(), 6);
    assert!(text(runtime, "message").contains("greater than zero"));

    set_text(runtime, "draft_amount", "not money");
    runtime.perform("save_expense").unwrap();
    assert_eq!(ints(runtime, "amounts").len(), 6);
    assert!(text(runtime, "message").contains("in dollars"));
    assert!(flag(runtime, "showing_form"));

    runtime.perform("back").unwrap();
    assert!(flag(runtime, "showing_list"));
    for _ in 0..6 {
        runtime.set_int("selected", 0).unwrap();
        runtime.perform("row_selected").unwrap();
        runtime.perform("delete_selected").unwrap();
    }
    assert!(ints(runtime, "view_ids").is_empty());
    assert_eq!(text(runtime, "list_summary"), "0  records  ·  $0.00  total");
    assert!(!flag(runtime, "has_selection"));
    assert!(flag(runtime, "showing_list"));
}
