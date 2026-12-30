> **Historical:** the in-memory Expense Ledger was removed in the v2 consolidation; the surviving expense app is [Expenses](expenses.md).

# Expense Ledger — APEX utility + scene/data probe

- **Status:** List-first scene redesign implemented and verified on macOS and Android. In-memory prototype; storage contract open.
- **App ID:** `net.kuyawa.expenseledger` · **Version:** 0.1.0
- **Source:** `apps/v2/expense-ledger/` · **Package:** `apps/v2/expense-ledger/expense-ledger.apx`
- **Idea:** [#3 — Expense Ledger](app-ideas.md#3-expense-ledger--the-real-utility-and-storage-probe)
- **Started:** 2026-12-28

The app opens in an **expense list scene**. Add expense and Edit selected
(disabled without a selected row) open a separate **expense form scene**.
Save brings the list back; Cancel returns without writing, and Android
system Back uses the same app back action. The list is a responsive data table, not a flat string list.

![Expense Ledger list scene on macOS](images/expense-ledger-mac.png)

![Expense Ledger list scene on Android](images/expense-ledger-android.png)

![Expense Ledger Android footer actions](images/expense-ledger-android-footer.png)

## Scenes

The APL root remains a `scene` for compatibility. Its children may now be
named scenes with `when "boolean_state"`:

- `scene "expense-list" { when "showing_list" ... }` is the initial scene.
- `scene "expense-form" { when "showing_form" ... }` is the form, pushed by
  `begin_add` or by `begin_edit` when `has_selection` is true.
- The host (`view::active_scene`, Android AppSurface) draws the first scene
  whose `when` binding is true. The app keeps exactly one true.
- Android keys content by the active scene name so a scene opens at the top;
  the macOS screen scroll is per scene.
- `save_expense` writes, switches back to the list, and recalculates the
  newest-first view so the saved row is visible. The form `back` action
  discards the draft. `has_selection` comes from `row_selected` after a
  datatable row is selected and is cleared when the view refreshes.
- The list view presents the table directly after its header, at full width.
  All filter/search/sort controls are removed. The action row, feedback
  message, permission note and version meta live in the screen footer; on
  desktop the footer is pinned to the bottom. The header carries the record
  count and total (for example `6 records · $63.20 total`).

This iteration uses `when` booleans between two named scenes. It is **not yet a
host-owned multi-entry navigation stack**: there is no general `push/pop`
API, no URL/route id, and history is represented by the two booleans. Android
system Back now has a generic hook: the host runs an app's `back` action and
consumes Back only if the active scene changed; otherwise it returns to
AppBrowser Home. The ledger's `back` action closes the form; at the list it
does not change scene, so Back still leaves the app. A stack with typed route
params is the next scene design step.

## Responsive data table

A new `datatable` APL node binds a header list and parallel text-list
bindings:

```
datatable {
    headers "Date|Category|Note|Amount"
    bindings "view_dates|view_categories|view_notes|view_amounts"
    select "selected"
    onselect "row_selected"
    empty "No expenses yet. Use Add expense in the footer."
    format "ledger_table"
}
```

- **Wide (macOS, ≥640px content):** aligned column headers, selectable row
  cells, zebra/selected styling, full-width equal columns, internal vertical
  scroll. All six records are visible initially.
- **Narrow (Android):** each record is a labelled card with Date, Category,
  Note, Amount for the same four bindings. No second data model.
- The list shows all records, ordered newest-first by date; no filter, search
  or sort UI or state remains.
- Selection writes the integer view index and calls `row_selected`, which sets
  `has_selection`; both Edit selected and Delete selected use `enabled`.
- **Budget removed:** no budget field, remaining amount, set-budget action or
  budget state.

## Desktop table interaction

The wide datatable is a single application table, not a document:

- Each record is one full-width accessible `AXRow`; clicking **any** point in
  the row selects and paints the whole 896px row, not just a cell label.
- Clicking a row gives the table keyboard focus. `Arrow Up/Down` selects the
  previous/next row (first/last when nothing was selected), `Home`/`End` jump
  to the first/last row, and `PageUp`/`PageDown` move by ten rows, clamped.
- The selected row is scrolled into view with `scroll_to_me` when keyboard
  movement changes selection. With only six seed rows no scroll is needed;
  the path is shared with the existing scrollable table.
- `Enter` runs the datatable `action`, wired to `begin_edit`, opening Edit
  expense for the selected row. The buttons in the footer still set
  `has_selection` through `onselect`.
- Keyboard handling is desktop-only; Android uses the existing tap-to-select
  cards. Shift/Tab focus still lands on the table's focus anchor.

## Data/schema and permission decision

`permissions: []`; both App Reviews report **No permissions requested**.

APS has no record type, so the app uses aligned parallel lists: `amounts`
(integer cents), `amount_texts`, `categories`, `dates` (validated ISO),
`notes`, `labels` (search text), plus `view_ids` and four `view_*` columns.
Edit uses a source index (`view_ids[selected]`), not an abstract record id.
Adding appends all columns; editing uses `set` on all; deleting removes all;
view columns recompute together on refresh/save/delete.

This build does not ask for storage and is visibly **IN MEMORY ONLY — RELOAD
CLEARS THIS LEDGER**. It never says a change was saved to disk. Builtins added
earlier remain: `matches`, `flags_and`, `sum`, `format_cents`, `is_cents`,
`parse_cents`, `is_date`, `join`, `pick`, `sort_indices`; lists also accept
`empty`. This redesign added scene `when`, scene names, and datatable.

## To discuss: local database / web storage

Agreed as a discussion point, not implemented:

- **SQLite** is a good native local-database probe. Android has SQLite built in;
  macOS can host a bundled/reviewed engine. It needs a host-owned app-private
  database service, schema version/migrations, transactions, failure and
  permission-denial behavior. The app must not receive arbitrary filesystem
  access.
- Expose a **structured record/query capability**, not raw SQL, so the same app
  can become a web app later.
- **localStorage** is synchronous string key-value storage, weak for records,
  queries and transactions. **IndexedDB** is asynchronous object/transaction
  storage but web-specific. A portable storage API could use SQLite on native
  and an IndexedDB-backed adapter on web; async behavior would affect APS.
- Open questions: storage capability/permission, schema/migrations, quota,
  backup/export, concurrent windows, import of the seeded in-memory data, and
  whether SQL itself is ever an app-facing API. CSV export is not implemented.

## Verification

- Rust: **48 tests**, including 3 Expense Ledger tests and active-scene
  assertions; Clippy/fmt clean. Android: **12 tests** pass; APK builds.
- macOS: opens list with Edit/Delete disabled; click blank right side of row
  1 → whole row paints and Edit enables; Down/Up, Home/End and PageUp/PageDown
  change the selected row; End then Enter opens Edit expense for 2026-11-20
  with $9.00 / Food / November groceries. Earlier add/edit/save flow still
  returns to the list; table is full-width below the header, actions in footer.
- Android: App Review zero permissions; list first with all six cards; disabled
  Edit/Delete; row selection enabled Edit; Edit scene loaded populated fields;
  Save returned the list; Add → $12.50 Books → Save returned 7 records ·
  $75.70 total and the new 2026-12-28 Books row appeared. Footer actions were
  reachable below the list. Hardware Back from the Add form returned to the
  list; a second Back from the list returned to AppBrowser Home.
- Screenshots: [macOS wide list](images/expense-ledger-mac.png),
  [Android narrow cards](images/expense-ledger-android.png),
  [Android footer](images/expense-ledger-android-footer.png).

## Open questions / next steps

- Replace the two `when` booleans with a real host-owned scene stack, typed
  route state and system Back hook; preserve list scroll while the form is
  on the stack.
- Stable record IDs instead of source indices; a records type may eventually
  replace aligned lists.
- Persistence/SQLite contract, migrations and export per the to-discuss list.
- Delete has no confirmation/undo. Amounts are display strings separate from
  integer cents; keep them aligned on future edits.
- No CSV export, no per-month budget (budget intentionally removed).
- Build artifacts cleaned.
