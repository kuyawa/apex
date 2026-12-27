# ToDo — the first interactive list APEX prototype app

ToDo adds text input, a live text/list state model, click selection, and
actionable keyboard submit. It uses AppScript prototype 2: text, bool, list
values; comparisons; `if`; and the built-ins `len`, `append`, and `remove`.

## Files

- `todo.apx` — the single-file prototype package
- `source/manifest.json` — app identity, window, entry paths, permissions
- `source/layout.apl` — TextField, a button row, and a bound List
- `source/format.apf` — background, text, input, button, and list appearance
- `source/script.aps` — `draft`, `todos`, and `selected` state and two actions

The formats are documented in [the prototype 2 spec](../../docs/prototype-2.md).

## Open the app

From the repository root:

```sh
cargo run -- apps/todo/todo.apx
```

Type a task and press **Enter** (or click **Add**). Click a task to select it,
then click **Delete selected**.

## Edit and repack

```sh
cargo run -- apps/todo/source
python3 scripts/pack_apx.py apps/todo/source apps/todo/todo.apx
```
