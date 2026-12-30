# ToDo v2 — persistent styled workspace

- **Status:** Implemented and verified on macOS and a physical Android phone.
- **App ID:** `net.kuyawa.todo` · **Version:** 0.2.0
- **Source:** `apps/v2/todo/` · **Package:** `apps/v2/todo/todo.apx`
- **Permission:** `["storage"]`
- **Frozen baseline:** [Prototype 5 — ToDo workspace](prototype-5.md) and `apps/v1/todo/`
- **Contract:** [DesignTokens](DesignTokens.md) · [DesignSystem](DesignSystem.md)

This is the sole v2 ToDo workspace. It keeps the Prototype 5 table, priority
badges, footer, and keyboard behavior, and adds a persistent JSON task store.
Its initial task list is empty; tasks come from and return to its task file.

## Use

Type a task and press **Enter** (or click **Add task**). Click a title to select
it; click the priority badge to cycle its priority; click **Mark done** or
**Reopen**. With the table focused, **Up/Down** moves selection,
**Space/Enter** toggles the selected task, and **Delete/Backspace** removes it.
The footer has **Clear completed** and **Delete selected**.

The list fills the available window height and scrolls inside its card when
needed. App Review requests **App storage**; with it off, the app opens without
a store handle and the task file is not read or written for that run.

## Where tasks live

Tasks, completion, and priority are saved automatically as JSON after each
change:

```text
~/Library/Application Support/APEX/net.kuyawa.todo/tasks.json
```

Selection and the draft are ephemeral. `APEX_TODO_STORE=/path/file.json`
overrides the task-file location for tests. On first open after the v2
consolidation, a legacy `net.kuyawa.todo2/tasks.json` is copied to the new
identity path. Android uses app-private storage under
`files/app-data/net.kuyawa.todo/tasks.json` with the same legacy migration.

The host attaches this store only after the Prototype 7 `storage` permission is
granted; see [Prototype 7](prototype-7.md). It is host-owned prototype storage,
not a general AppStorage API yet.

## Files

- `todo.apx` — the single-file package
- `source/manifest.json` — identity, 1000×700 window, entry paths, permissions
- `source/layout.apl` — Screen, Header, Footer, Sides, add row, and Table
- `source/format.apf` — ink, mint, priority, button, and footer palette
- `source/script.aps` — aligned task/done/priority lists and actions

See [Prototype 5](prototype-5.md) for the design and [AppScript](AppScript.md)
for language details.
