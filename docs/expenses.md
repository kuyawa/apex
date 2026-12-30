# Expenses — SQLite-backed expense app

- **Status:** SQLite-backed app implemented and verified on macOS and Android.
- **App ID:** `net.kuyawa.expenses` · **Version:** 0.1.0
- **Source:** `apps/v2/expenses/` · **Package:** `apps/v2/expenses/expenses.apx`
- **Permission:** `["storage"]` (App storage; Basic, default-granted in App Review)
- **Started:** 2026-12-28

This is the storage/module probe. It reuses the proven list/form scene layout and
the unified full-row datatable (desktop keyboard navigation included), but its
records live in an app-private **SQLite database**. The SQLite access is a
bundled first-party AppScript module, not code in the main app script.

The Amount column in the wide desktop datatable is right-aligned, including
its header. The mobile card layout remains left-aligned. The datatable
expresses this per column with `align "left|left|left|right"`.

![Expenses on macOS](images/expenses-database-mac.png)

![Expenses on Android](images/expenses-database-android.png)

## Module boundary

`manifest.json` declares one module:

```json
{"name":"sqlite","version":"0.1.0","entry":"modules/sqlite.aps",
 "capabilities":["storage"],"exports":["sqlite_query","sqlite_exec"]}
```

`script.aps` begins `import "sqlite"`. `modules/sqlite.aps` is AppScript; its
exports are wrappers over hidden host primitives:

```
function "sqlite_query" (sql, params) { result = apex.sqlite_query(sql, params) }
function "sqlite_exec"  (sql, params) { result = apex.sqlite_exec(sql, params) }
```

- Modules are bundled inside the APX; there is no registry or remote install.
- They are AppScript functions only (no state/actions), with no nested imports.
- Module capabilities must be a subset of the app manifest's permissions and
  run under the app grant. No per-module elevated permission exists.
- Module exports are merged after parsing; conflicts are rejected.
- The engine and app-private file stay host-owned. The module is not native code.

AppScript gained the minimal pieces this needs: top-level `import "name"`,
`function "name" (params) { ... }`, callable user/module functions, and a
`result` variable as the function return value. Functions execute with a copy
of state plus their parameters; mutations to that copy are not app-state
mutations. The host primitives are `apex.sqlite_query(sql, params)` returning rows
of AppScript values and `apex.sqlite_exec(sql, params)` returning changed rows.
`column(rows, index)` extracts one column. SQL placeholders are used for all
user values.

## Host connection and schema

- Rust host uses bundled `rusqlite`; its default DB path is the app-private
  data directory under `.../APEX/net.kuyawa.expenses/expenses.sqlite`
  (`APEX_SQLITE_DB` overrides it for tests). Android uses an app-private
  SQLite file via `SQLiteDatabase`. Neither gets arbitrary filesystem access.
- On a granted `storage` review the host opens the connection and runs the app
  `on_open` action; without the grant it does not open SQLite.
- `on_open` creates:
  `expenses(id INTEGER PRIMARY KEY, amount_cents INTEGER NOT NULL CHECK (> 0), category TEXT NOT NULL, date TEXT NOT NULL, note TEXT NOT NULL DEFAULT '')`
  and `expenses_date_idx(date DESC, id DESC)`, then uses `PRAGMA user_version=1`.
- On a brand-new DB, six sample rows are inserted. With `user_version=1`, a
  later empty DB (all rows deleted) is not reseeded.
- Load: `SELECT ... ORDER BY date DESC, id DESC`; amounts are formatted to
  display text with `printf('$%d.%02d', amount_cents/100, amount_cents%100)`.
- Add: parameterized INSERT; Edit: UPDATE ... WHERE id = editing id; Delete:
  DELETE by id. All then reload arrays from SQLite; save switches to list and
  clears selection. No budget, filters, search or sort controls.
- `storage_ready=false` initially and `list_summary="NO DATABASE"`,
  `storage_status="STORAGE NOT GRANTED — DATABASE CLOSED"`. `on_open` flips it
  to SQLite ready; Add is enabled only when `storage_ready`.

## Verification

- `cargo test` passes (49 tests, including the new SQLite integration test);
  Android JVM tests pass (13, including module/function loading); Clippy/fmt
  clean. The Android JVM test cannot use native SQLite, so device verification
  covers the database path.
- Rust integration test: fresh DB creates/seeds; add; close/reopen restores
  the added row; edit; delete; without a DB the app opens with no storage.
- Android: App Review shows 1 permission requested / App storage enabled;
  open shows `APP STORAGE · SQLITE DATABASE OPEN` and 6 records · $63.20;
  add $12.50 Books → 7 records · $75.70; force-stop AppBrowser + reopen the
  same APX → the row survives from SQLite.
- macOS: App Review shows App storage checked; open shows the same SQLite
  status and 6-record list loaded through the host connection/on_open.
- Tests also cover imported-function load and a pure user-function call.

## Open questions / next steps

- The `storage` capability description still mentions “its task list”; make it
  app-neutral. No generic cross-app storage API exists yet — the host opens
  SQLite for this app/module by module-name convention.
- Only a bundled first-party SQLite module is supported; no registry, version
  ranges, transitive imports, signing or third-party modules.
- Grant/deny toggle was not manually re-exercised on both hosts; the no-DB
  script state and grant gate exist. Failure message surface needs review.
- Fixed one table/schema only. No migration beyond user_version=1, no
  concurrent windows/transactions sweep, no export/import, no server DBs.
- The host uses global current connection; opening another app closes it.
  This is a prototype seam, not a final capability broker.
