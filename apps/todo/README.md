# ToDo — the APEX workspace reference app

A full-window task workspace: a large title and subtitle, a wide add field,
a table that stretches to fill the center, and a footer bar with the remaining
count, the current task, and the clear/delete actions.

Each row has a priority badge button on the left (click to cycle
**Normal → High → Low → Normal**), a selectable task title, and a **Mark done**
button on the right that becomes **Reopen** for completed tasks. Completed
titles are dimmed and struck through. Selecting a task puts its title in the
footer beside **CURRENT TASK**.

## Files

- `todo.apx` — the single-file prototype package
- `source/manifest.json` — app identity, 1000×700 window, entry paths, permissions
- `source/layout.apl` — Screen, Header, Footer, Sides, add row, and Table
- `source/format.apf` — ink, mint, priority, button, and footer palette
- `source/script.aps` — aligned task/done/priority lists and all Actions

See [Prototype 5](../../docs/prototype-5.md) for the design and layout contract.

## Open and use

From the repository root:

```sh
cargo run -- apps/todo/todo.apx
```

Type a task and press **Enter** (or click **Add task**). Click a title to select
it; click the priority badge to raise or lower its priority; click **Mark done**
or **Reopen** to change its state. With the table focused, **Up/Down** moves the
selection, **Space/Enter** toggles the selected task, and **Delete/Backspace**
removes it. The footer bar also has **Clear completed** and **Delete selected**.

The list fills the available window height and scrolls inside its card if there
are more rows than fit. The state is in memory only and resets on relaunch.

## Edit and repack

```sh
cargo run -- apps/todo/source
python3 scripts/pack_apx.py apps/todo/source apps/todo/todo.apx
```
