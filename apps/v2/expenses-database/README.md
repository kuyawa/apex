# Expenses Database — SQLite module probe

A SQLite-backed expense app and the first bundled **AppScript module**. It uses
the proven list/form scenes and responsive datatable from Expense Ledger but
gets persistence through the host `storage` capability.

- `expenses-database.apx` — packed APX (app + bundled sqlite module)
- `source/manifest.json` — app id `net.kuyawa.expensesdb`, permission `storage`, module `sqlite`
- `source/modules/sqlite.aps` — AppScript wrappers over host SQLite primitives
- `source/layout.apl`, `format.apf`, `icon.png`, `script.aps`
- Full record: [docs/expenses-database.md](../../docs/expenses-database.md)

Run locally:

```sh
cargo run -- apps/expenses-database/expenses-database.apx
```

On open, App Review requests App storage. With the grant the host opens an
app-private SQLite database and runs `on_open`; without it the app stays visible
without a database and Add is disabled. The database has an `expenses` table
with integer-cent amounts, category, ISO date and note, a versioned first-run
seed, and parameterized add/edit/delete queries. Changes persist across app
browser restarts.

The module exposes `sqlite_query(sql, params)` and `sqlite_exec(sql, params)`;
the engine and database path stay host-owned. Repack/unpack with:

```sh
python3 scripts/pack_apx.py apps/expenses-database/source apps/expenses-database/expenses-database.apx
```
