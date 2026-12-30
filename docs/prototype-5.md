# Prototype 5 — The ToDo workspace

**Status:** Prototype implementation — not an APEX standard
**Recorded:** 2026-12-27
**Implementation:** shared core and macOS host, `apps/v2/todo/source`
**Previous:** [Prototype 4 — Checklist and a full ToDo app](prototype-4.md)
**Related:** [AppView](AppView.md) · [AppLayout](AppLayout.md) · [AppFormat](AppFormat.md) · [AppScript](AppScript.md)
**Apps:** [ToDo — first release](../apps/v2/todo/todo.apx) · [ToDo 2 — persistent fork](../apps/v2/todo/todo.apx)

**Next:** [Prototype 6 — Navigator address bar and web-served APX](prototype-6.md)

## Goal

Make ToDo the visual reference for APEX: a calm, confident workspace that uses
the whole window, not a centered demo form. The table is the main surface; the
header gives it identity; the footer keeps status and actions within reach.

![The Prototype 5 ToDo workspace](images/prototype-5-todo.png)

## The design

The default window is 1000 × 700 content pixels. Dark ink (`#07101d`) is the
page, `#0c192b` the table card, and mint (`#5eead4`) the single accent. The
header is a large left-aligned block with an eyebrow, the 54px title **ToDo**,
and the subtitle **A clear list for a clear mind.**

The page is a true three-part shell:

- **Header** — identity at the top, with generous air and no controls.
- **Flexible center** — a full-width add row, followed by a table card that takes
  every remaining pixel of height. Its column headers read **PRIORITY**,
  **TASK**, **STATUS**.
- **Footer** — a quiet darker bar with the remaining count and current task on
  the left, **Clear completed** and **Delete selected** on the right.

### Table anatomy

Each row is a rounded, bordered strip with three columns:

1. a **priority badge button** (104px wide): `High`, `Normal`, or `Low`. Clicking
   cycles the priority. High is rose, Normal is sky, Low is mint.
2. a **task title** that takes all the remaining width. A finished task is
   dimmed and struck through. Clicking the title selects the row.
3. a **status button** (124px wide) anchored to the right edge: **Mark done**
   changes to **Reopen** when the task is completed.

The selected row gets a deep teal fill and border. The selected task's title is
also printed in the footer under **CURRENT TASK**. The showcase state has six
tasks: one pair per priority and three completed, with **Polish demo flow**
selected and **3 REMAINING**.

The table always fills the center. A six-row list leaves only a small margin;
fewer rows keep the card height and show an empty-state message. With more rows,
the table scrolls inside its card rather than pushing the footer away.

### Action bar

The add-task text field and the Add task button share a 42px height; the field has 12px horizontal and 8px vertical inner padding so the placeholder and buttons sit on the same center line.

The footer is split left/right with the new `sides` layout:

- left: `3 REMAINING`, then `CURRENT TASK  Polish demo flow`;
- right: `Clear completed`, then `Delete selected`.

When nothing is selected the current-task text reads **No task selected**.
Adding a task selects it, clicking a title selects it, moving with Up/Down
selects the next row, and deleting or clearing resets the message.

## AppLayout additions

### `screen`, `header`, `footer`

`screen` is the full-window composition. It accepts an optional `header`,
an optional `footer`, and at least one body child. Each pinned slot can occur at
most once; the header and footer take their natural height and body children
share what is left. The implementation uses egui's
top/bottom panels only inside the screen; AppView owns the composition.

```apl
screen {
    header { ... }
    row { ... }
    table { ... }
    footer { ... }
}
```

Header and footer remain ordinary AppView containers. Header children are laid
out top-down; the footer in ToDo contains a `sides` node.

### `sides`

`sides` requires exactly two children: a left group and a right group. It lays
them out on opposite sides of the available width. ToDo uses:

```apl
footer {
    format "footer"
    sides {
        row { ...count and current task... }
        row { ...Clear completed, Delete selected... }
    }
}
```

### `table`

The first Table prototype is a bound row list with a leading badge button, a
selectable text cell, and a trailing toggle button. It needs:

| Property | Meaning |
|---|---|
| `bind` | text list of row titles |
| `checked` | equal-length bool list |
| `badge` | equal-length text list for the priority buttons |
| `select` | integer selection state (-1 for none) |
| `toggle` | Action run after the status button is clicked or Space/Enter is pressed |
| `cycle` | Action run after a badge button is clicked |
| `onselect` | optional Action run after selection changes (click or arrow) |
| `delete` | optional Action for Delete/Backspace |
| `empty` | central empty-state sentence |
| `format` | item text color/size and card background |

The table validates list types and equal lengths before the app opens.
`cycle` runs after selection and after `onselect`, so the Action can read the
selected index. The ToDo script owns the meaning of a toggle and a priority
cycle; the view never edits an array.

### `fill`

`fill "true"` is valid on `row` and `textfield`. A filling row uses all
available width instead of the remembered measured width used to center rows
inside a `stack`. A filling text field takes the row width minus the 104px
reserve for its trailing button. This makes the add row track the window at
1000px and 1920px wide. Counter's normal centered row is unchanged.

## AppView behavior added

### Focus and keyboard

Clicking a task title, a priority badge, or a status button focuses the table.
Up/Down moves selection without reaching the footer; Space/Enter toggles the
selected row; Delete/Backspace invokes its delete Action. This required an
explicit egui `EventFilter { vertical_arrows: true, .. }` on the table (and on
the older Checklist) after egui treated Down as directional focus traversal
and moved focus to **Delete selected**. The focus anchor and its arrow lock are
temporary egui implementation details.

Clicking a priority or status button first selects that row, runs `onselect`
when selection changed, then runs the action. The footer's current-task message
therefore agrees with the row the action applies to.

### Visual roles

- Selected row: teal-tinted fill and a blue-teal border.
- Done row: dark fill, dimmed title with strikethrough, **Reopen** button.
- Priority buttons: per-label tone (High rose, Normal sky, Low mint).
- Drag/scroll the table card with the pointer when the list is taller than the card.

The height and widths are visually fixed where the design calls for it:
priority 104px, status 124px, the rest of the row flexible. The footer and
header stretch with the window. The screenshot was captured at 1000×700; the
same layout was maximized to 1920×1050 and the add row, table, and footer all
filled the larger window.

## ToDo state and Actions

```aps
state {
    draft = ""
    todos = []
    done = []
    priorities = []
    selected = -1
    remaining = 0
    selection_message = "No task selected"
}
```

- `add` appends a task, a false done flag, and `Normal` priority; selects the
  new task; updates the counter and current-task text.
- `select` copies the selected task title into `selection_message`.
- `toggle` flips the selected done flag with `get`/`set`.
- `cycle_priority` moves Normal → High → Low → Normal using `get`/`set`.
- `delete` removes the selected index from all three aligned lists and resets
  selection and the footer message.
- `clear_completed` filters all three lists through `where(..., done, false)`
  and resets selection and the message.

The full source is [apps/v2/todo/source/script.aps](../apps/v2/todo/source/script.aps).

## Verification

The original workspace verification (before the fixture fork) started empty at
1000×700: header, add row, table card with column headings
  and empty state, and footer all rendered in the expected places.
- Added `Buy milk`, `Walk dog`, `Read docs`, and `Ship APEX`. Four rows appeared
  with `Normal` buttons, flexible task titles, and right-edge `Mark done`
  buttons.
- Clicked **Mark done** on Buy milk: the title struck through, the button
  became **Reopen**, selection moved to Buy milk, the count went 4 → 3, and the
  footer read Buy milk.
- Clicked its priority button: Normal → High → Low with the matching rose/sky/
  mint badges.
- Pressed Down (selection to Walk dog), then Space: Walk dog became done while
  focus stayed on the table and the footer read Walk dog. Pressed Down again
  and Delete: Read docs was removed, selection reset, count and footer showed
  the remaining Ship APEX.
- Clicked **Clear completed**: the completed rows disappeared and Ship APEX
  remained with 1 remaining.
- Clicked the Ship APEX title: it selected and the footer showed Ship APEX.
- Composed the screenshot state: six tasks, six valid priority values, three
  completed rows, one selected row, 3 remaining.
- Maximized the window: add field 1752px, the table took the full width/height,
  footer actions stayed pinned right, and the header remained left aligned.
- Added 15 more rows while maximized: the table showed a scrollbar for the
  overflowing rows while the footer stayed pinned at the bottom.

### Fork — first-release ToDo and the persistent ToDo 2

File access is not a capability yet, so the app was forked instead of making
the first-release app read a file.

- [apps/v2/todo/todo.apx](../apps/v2/todo/todo.apx) remains the first-release app
  (`net.kuyawa.todo`). Its AppScript initial state hard-codes the six showcase
  tasks, their done flags, and their High/Normal/Low priorities, with
  `remaining = 3` and no selection. Adding, toggling, cycling, deleting, and
  clearing last only until the window closes; there is no file access and no
  persistence.
- [apps/v2/todo2/todo2.apx](../apps/v2/todo/todo.apx) is a fork with
  identity `net.kuyawa.todo2`, name **ToDo 2**, and window title
  **ToDo 2 — APEX**. It keeps the same layout, behavior, and visuals, starts
  empty, and adds a temporary host-owned JSON store. It has no permission gate
  yet; permissioned file read/write is the next ToDo 2 work.

The ToDo 2 store adds no AppScript syntax and does not change the picture
above.

- Tasks load when the window opens and save after an Action changes task data.
  The default file in this macOS prototype is
  `~/Library/Application Support/APEX/net.kuyawa.todo2/tasks.json`; tests and
  experiments can set `APEX_TODO_STORE` to use a different file.
- The whole list is one versioned document. Task text, done state, and priority
  travel together in display order:

```json
{
  "version": 1,
  "tasks": [
    { "text": "Ship APEX", "done": false, "priority": "High" }
  ]
}
```

- Loading validates the version, priority values, and the three aligned
  arrays. It recomputes `remaining`, clears `selected` and the draft, and resets
  the footer to **No task selected**. Selection and draft are ephemeral.
- The host compares the canonical task snapshot after each rendered frame and
  writes only when it changes. Writes create the directory, use a process-temp
  file, then rename. Selection-only changes never touch the file.
- A malformed or incompatible file logs an error and leaves that window's
  in-memory tasks empty; the store stays disabled for that window instead of
  overwriting the bad file.
- This is a prototype shortcut, not a capability: any ToDo 2 window may read and
  write that path without consent. Multiple ToDo 2 windows share the file with
  last-writer-wins semantics. A general per-app data store, permissions, and
  conflict handling remain AppCapabilities work.

Live fork verification:

- The rebuilt installed **ToDo — APEX** opened with the six baked tasks, their
  done flags, three remaining, and no selection.
- **ToDo 2 — APEX** opened and loaded the migrated six-task JSON from
  `net.kuyawa.todo2` with the same priorities, done flags, and three remaining.
- Adding `First-release only` to the first-release window raised it to four
  remaining; ToDo 2's task-file hash and timestamp stayed unchanged and no
  `net.kuyawa.todo` data directory was re-created. Closing and reopening
  first-release ToDo restored the six fixtures.

At the fork milestone, 29 tests passed (17 unit, 2 Hello, 2 Counter, 5 ToDo,
3 ToDo persistence), and
`cargo fmt --check` plus `cargo clippy --all-targets -- -D warnings` are clean.
Prototype 6 adds three remote-URL tests; see that document for the current
suite count.

## Limits and next

- Task persistence is the temporary ToDo 2-specific JSON file above; the first
  release ToDo records no file access. There is no general AppStorage API or
  capability gate yet.
- No task editing, sorting by priority, filters, reordering, or undo.
- Priorities have three hard-coded labels and tones. They are app state, not a
  general tag/status system; the table's badges, colors, and column headings
  are prototype-specific.
- The table currently has one text cell, one badge button, and one toggle
  button per row. A general multi-column table/cell contract is still open.
- Column widths are fixed pixel values; only the task column and the page
  itself stretch. A narrow window will clip before a compact layout exists.
- Focus is still a temporary egui anchor with an unlabeled focusable node in the
  accessibility tree. Table rows expose a text-action label and named buttons,
  not proper table/list semantics.
- Actions have no enabled/disabled states yet; Clear completed and Delete
  selected are safe no-ops when nothing applies.
- App-owned menus (ADR-015) are still not implemented; the OS menu remains
  AppBrowser and the window title remains `ToDo — APEX`.
