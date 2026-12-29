# Expense Ledger — APEX utility

App idea #3: a zero-permission, integer-cent expense ledger. The current build is **in memory only** — it deliberately does not request
storage and says so in the window. Reloading clears changes and restores the
sample ledger. It opens on a list scene; Add/Edit open a form scene and Save
pops back to the list.

## Files

- `expense-ledger.apx` — packed APEX package
- `source/manifest.json` — `net.kuyawa.expenseledger`, v0.1.0
- `source/layout.apl` — list scene and add/edit form scene
- `source/format.apf` — dark ledger palette
- `source/script.aps` — parallel-list schema, selection, totals, actions
- `source/icon.png` — ledger page and dollar-coin icon

Full record, permission rationale, and open questions:
[docs/expense-ledger.md](../../docs/expense-ledger.md).

## Run

```sh
cargo run -- apps/expense-ledger/expense-ledger.apx
```

On Android use AppBrowser's local file picker. The manifest has
`permissions: []`.

## What it does

Seed six December/November records and show them newest-first; add or edit an
expense (amount, date, category, note), and delete the selected one. The list
uses a responsive datatable: four aligned columns on wide screens and labelled
cards on narrow screens. Filter/search/sort controls and the budget were
removed. The list is immediately below the header; actions are in the footer.
Save returns to the list so the saved row is visible. On desktop, click anywhere in a row (or focus the table and use Up/Down, Home/End, PageUp/PageDown) to select it; Enter opens Edit expense.

## Repack

```sh
python3 scripts/pack_apx.py apps/expense-ledger/source apps/expense-ledger/expense-ledger.apx
```
