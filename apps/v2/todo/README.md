# ToDo — the persistent APEX workspace

ToDo is the sole v2 workspace: it keeps the Prototype 5 table, priority badges,
footer, keyboard behavior, and adds a persistent JSON task store. It requests
the host's `storage` permission in its manifest.

Its identity is `net.kuyawa.todo` and its window title is **ToDo — APEX**. Its
initial task list is empty; tasks come from, and go back to, its task file.

## Files

- `todo.apx` — the single-file prototype package
- `source/manifest.json` — ToDo identity, 1000×700 window, entry paths, permissions
- `source/icon.png` — the 1024 px checklist app icon shown in App Review
- `source/layout.apl` — Screen, Header, Footer, Sides, add row, and Table
- `source/format.apf` — ink, mint, priority, button, and footer palette
- `source/script.aps` — aligned task/done/priority lists and all Actions

See [Prototype 5](../../../docs/prototype-5.md) for the design, layout contract,
and the temporary persistence addendum.

## Open and use

From the repository root:

```sh
cargo run -- apps/v2/todo/todo.apx
```

The App Review appears before the app. Leave **App storage** switched
on and choose **Open app** to load and save tasks. With it off, the app opens
with no store handle: the task file is not read or written for that run.

Type a task and press **Enter** (or click **Add task**). Click a title to select
it; click the priority badge to raise or lower its priority; click **Mark done**
or **Reopen** to change its state. With the table focused, **Up/Down** moves the
selection, **Space/Enter** toggles the selected task, and **Delete/Backspace**
removes it. The footer bar also has **Clear completed** and **Delete selected**.

The list fills the available window height and scrolls inside its card if there
are more rows than fit.

## Where tasks live

Tasks, completion, and priority are saved automatically as JSON after each
change, at:

```text
~/Library/Application Support/APEX/net.kuyawa.todo/tasks.json
```

The file is loaded when a ToDo window opens. Selection and the draft field
are ephemeral and reset on relaunch. For tests,
`APEX_TODO_STORE=/path/file.json` can override the task-file location.

On first open, a legacy `net.kuyawa.todo2/tasks.json` file is copied forward to
the new identity path. The host attaches this store only after the Prototype 7
`storage` permission is granted; see [Prototype 7](../../../docs/prototype-7.md).
It is still host-owned prototype storage — not identity-bound or OS-sandboxed,
and not yet a general AppStorage API. Grants are for the current window/run only.

## Edit and repack

```sh
cargo run -- apps/v2/todo/source
python3 scripts/pack_apx.py apps/v2/todo/source apps/v2/todo/todo.apx
```
