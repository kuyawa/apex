# Prototype 4 — Checklist and a full ToDo app

**Status:** Prototype implementation — not an APEX standard
**Recorded:** 2026-12-27
**Implementation:** root crate `apex-appbrowser`, `apps/v2/todo/source`
**Related:** [Prototype 2 — ToDo demo](prototype-2.md) · [Prototype 3 — AppBrowser.app](prototype-3.md) · [AppView](AppView.md) · [AppScript](AppScript.md) · [AppLayout](AppLayout.md) · [AppFormat](AppFormat.md)

**Next:** [Prototype 5 — The ToDo workspace](prototype-5.md)

## Goal

Turn the ToDo demo into a complete small task app and add the AppView pieces it
needs: a checkbox list with aligned done state, keyboard list focus, selection
navigation, task counts, delete, and clear-completed.

![Full ToDo: two completed tasks, two remaining, Read docs selected](images/prototype-4-todo.png)

## What works

- **Add**: type a task and press Enter, or click **Add**. The new task is
  selected and the draft clears while Enter keeps focus for the next task.
- **Complete / undo**: click a checkbox in the list. Its flag flips, the task
  text is struck through, and the `remaining` count updates.
- **Select**: click a task label to select it without toggling it. A checked
  box also selects its row before toggling.
- **Keyboard list navigation**: with the checklist focused, Up/Down move the
  selection, Space/Enter toggle the selected task, and Delete/Backspace call
  the checklist's delete Action. Arrow keys are handled by the list, not the
  text field; clicking the text field returns focus to it.
- **Delete selected**: the button and the keyboard delete path use the same
  `delete` Action.
- **Clear completed**: removes all checked tasks while keeping unchecked
  tasks in their order and resets selection.
- **Count**: shows how many unchecked tasks remain.
- **Empty state**: `No tasks yet.` appears when the list is empty.

The screenshot state is `Buy milk` and `Walk dog` completed, `Read docs`
selected, `Ship APEX` still active, with **2 remaining**.

## AppView — Checklist

`checklist` is a new AppView control. Its text items, boolean done flags, and
integer selection are three aligned state bindings:

```apl
checklist {
    bind "todos"          # text list
    checked "done"       # bool list, same length as bind
    select "selected"    # integer index, -1 for none
    toggle "toggle"      # action invoked after selecting a checkbox
    delete "delete"      # optional action invoked by Delete/Backspace
    format "list"
}
```

Rules enforced before the window opens:

- `bind` must name a list containing only text;
- `checked` must name a list containing only booleans;
- the `bind` and `checked` lists must have the same length;
- `select` must name an integer state variable;
- `toggle` and `delete` must name existing Actions;
- a checklist has no children or text literal and does not accept
  `submit`, `placeholder`, or `action`.

The control reads the bound state freshly each frame. It does not mutate the
boolean list directly: clicking a checkbox sets the selection state variable to
that row index and invokes the `toggle` Action after all rows have been drawn.
The script decides what toggling means. The same path serves the keyboard
Space/Enter toggle.

Checkbox state, selected label highlighting, and text color come from the
temporary egui backend. The checklist uses a 504 px centered column, matching
the TextField input row and footer row. Row groups remember their measured
width so `vertical_centered` can center the group as a whole.

### Focus and keyboard contract used by this prototype

- Clicking a task label or checkbox focuses the checklist. Focus survives
  across frames through a non-interactive focus anchor.
- Up/Down changes `select` within `0..len-1`; with no selection, Down selects
  the first task and Up selects the last.
- Space/Enter selects and toggles the selected row.
- Delete/Backspace invokes the checklist's delete Action when a row is
  selected.
- Clicking the TextField moves focus back to text editing.
- At present the focus anchor surfaces as an unlabeled focusable element in
  the accessibility tree, and each row currently exposes checkbox-like roles.
  Proper List / ListItem roles are future AppView work.

## AppScript — list operations added for the app

Prototype 4 adds four generic built-ins to the prototype language:

| Built-in | Result |
|---|---|
| `get(list, index)` | value at a zero-based index; out of range is an error |
| `set(list, index, value)` | new list with that index replaced; out of range is an error |
| `count_true(list)` | number of `true` items in a list of booleans |
| `where(items, flags, wanted)` | new list of items whose aligned boolean flag equals `wanted`; lengths must match |

They are functional list operations: `set` and `where` return new lists rather
than mutating. They are generic; no ToDo-specific operation is present in the
interpreter.

The ToDo state is now:

```aps
state {
    draft = ""
    todos = []
    done = []
    selected = -1
    remaining = 0
}
```

`add` appends both a task and its `false` flag, updates selection and the
remaining count. `toggle` uses `get`/`set` on `done`. `delete` removes the same
index from both lists. `clear_completed` uses `where` with both lists and a
`false` wanted flag, then resets selection. The full source is
[apps/v2/todo/source/script.aps](../apps/v2/todo/source/script.aps).

## Layout and manifest

- AppLayout adds the `checklist` node and its `checked`, `toggle`, and `delete`
  properties.
- APF adds a `count` format for the large remaining number; no APF syntax
  changed.
- The ToDo window is 640 × 560 content pixels (560 high, up from 520).
- Row centering now measures its content width and remembers it, so input and
  footer groups center under the heading.
- The `tofu` arrows in the first draft of the hint were replaced with
  `Up/Down` because the bundled font lacked those glyphs.

## Verified in the live window

- Added `Buy milk`, `Walk dog`, and `Read docs` with Enter. All three rows
  showed checkboxes, the last row was selected, and `3 remaining` appeared.
- Clicked the `Buy milk` checkbox: it became checked, its text gained a
  strikethrough, selection moved to it, and the count became `2`.
- Pressed Down: selection moved to `Walk dog` while `Buy milk` stayed checked.
- Pressed Space: `Walk dog` became checked and the count became `1`.
- Pressed Down: selection moved to `Read docs`. Pressed Delete:
  `Read docs` disappeared and the count became `0` with the two finished
  tasks remaining.
- Clicked **Clear completed**: both finished tasks disappeared and the app
  returned to `No tasks yet.` with `0 remaining`.
- Rebuilt the final four-task state, ticked two boxes, clicked the
  `Read docs` label to select it without toggling, and captured the screenshot
  above with `2 remaining`.
- The installed `~/Applications/AppBrowser.app` was rebuilt from this source
  and reopened ToDo through the `.apx` file association.

Final checks: 22 tests pass (15 unit, 2 Hello, 2 Counter, 3 ToDo), and
`cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` are clean.

## Limits and next

- State is in memory only. Closing the window resets the tasks.
- No task editing, filters (All/Active/Done), reordering, multi-select, select
  all, undo, or persistence yet.
- Single selection only. Up/Down moves one item; Space/Enter toggles it.
- Actions have no enabled/disabled metadata yet; Delete selected and Clear
  completed are no-ops when nothing applies.
- Keyboard focus lives in the temporary egui backend and is per checklist;
  proper AppView focus scopes, Tab traversal, and list semantics remain
  future work.
- Menu placement is settled (ADR-015), but no in-window menu is implemented
  yet. The OS application menu remains **AppBrowser**.

The next AppView feature after this is App Info + the runtime-owned permission
card, then the shared default font families and in-window menus.
