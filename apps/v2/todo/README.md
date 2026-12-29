# ToDo — the first-release workspace reference app

A full-window task workspace: a large title and subtitle, a wide add field,
a table that stretches to fill the center, and a footer bar with the remaining
count, the current task, and the clear/delete actions.

Each row has a priority badge button on the left (click to cycle
**Normal → High → Low → Normal**), a selectable task title, and a **Mark done**
button on the right that becomes **Reopen** for completed tasks. Completed
titles are dimmed and struck through. Selecting a task puts its title in the
footer beside **CURRENT TASK**.

This is the first-release ToDo. It has **no file access or persistence**: the
six showcase tasks are constants in the AppScript state and come back whenever
the window opens. A file-backed fork lives in [ToDo 2](../todo2/README.md).

## Files

- `todo.apx` — the single-file first-release package (`net.kuyawa.todo`)
- `source/manifest.json` — app identity, 1000×700 window, entry paths, permissions
- `source/icon.png` — the 1024 px app icon shown in App Review
- `source/layout.apl` — Screen, Header, Footer, Sides, add row, and Table
- `source/format.apf` — ink, mint, priority, button, and footer palette
- `source/script.aps` — aligned task/done/priority lists, the six fixture tasks, and all Actions

See [Prototype 5](../../docs/prototype-5.md) for the design and layout contract.

## Baked showcase tasks

The initial state is six constants:

| Task | Priority | Done |
|---|---|---|
| Ship APEX | High | no |
| Review release notes | High | yes |
| Polish demo flow | Normal | no |
| Send the invite | Normal | yes |
| Capture app screenshots | Low | no |
| Book a demo slot | Low | yes |

They start with **3 remaining** and no selected task. Adding, toggling,
cycling priority, deleting, or clearing affects the running window only;
closing and reopening resets the list to these fixtures.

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
are more rows than fit.

## Edit and repack

```sh
cargo run -- apps/todo/source
python3 scripts/pack_apx.py apps/todo/source apps/todo/todo.apx
```
