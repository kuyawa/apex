# Prototype 2 — ToDo and typed AppScript

**Status:** Prototype specification — not an APEX standard  
**Recorded:** 2026-12-26  
**Implementation:** root crate `apex-appbrowser`  
**Related:** [Prototype 0](prototype-0.md) · [Prototype 1](prototype-1.md) · [ARCHITECTURE.md](../ARCHITECTURE.md) · [AppView](AppView.md) · [AppLayout](AppLayout.md) · [AppFormat](AppFormat.md) · [AppScript](AppScript.md) · [AppPackage](AppPackage.md)

**Next:** [Prototype 3 — AppBrowser.app](prototype-3.md) → [Prototype 4 — Checklist and full ToDo](prototype-4.md)

## Goal

The first interactive list APEX app. ToDo introduces text input, a list bound to app state, list selection, conditional AppScript, and text/list values.

![ToDo — initial empty state](images/prototype-2-todo-empty.png)

After adding three tasks, selecting the last row, and using Add:

![ToDo — three tasks with the last one selected](images/prototype-2-todo.png)

The second capture is the 640 × 520 content area. The app window includes the normal OS title bar.

## Scope added in prototype 2

- AppLayout node `textfield`: bound text input, placeholder, and a Submit action for Enter;
- AppLayout node `list`: bound text-list display with a selectable integer state variable;
- AppScript values: integer, text, bool, and list;
- AppScript statements: `if` / `else` in addition to assignments;
- comparisons (`==`, `!=`, `<`, `<=`, `>`, `>=`), list literals, and the built-ins `len`, `append`, and `remove`;
- typed binding validation before a window opens;
- live editing, Enter submission, row selection, and action-based deletion.

The manifest schema stays `apx-proto-1`; no manifest fields were added for this prototype.

## AppLayout additions

```apl
textfield {
    bind "draft"
    placeholder "What needs doing?"
    submit "add"
    format "input"
}

list {
    bind "todos"
    select "selected"
    format "list"
}
```

| Construct | Rule |
|---|---|
| `textfield { ... }` | Requires `bind` to a text state variable. Allowed properties: `bind`, optional `submit` action, optional `placeholder`, optional `format`. No children, text literal, `action`, or `select`. |
| `list { ... }` | Requires `bind` to a list-of-text state variable. Allowed properties: `bind`, optional `select` integer state variable, optional `format`. No children, text literal, `action`, `submit`, or `placeholder`. |
| `label { bind "name" }` | A bound label now requires a displayable value (integer, text, or bool). Binding a list is a load error. |

`select` names a state variable that AppView updates when the user clicks a row. The bound list itself is read-only from the scene's point of view: rows are rendered from state, and clicking a row sets the selection state variable. The script decides what selection means.

A text field remains an editable state binding: editing the field changes the text state, and an action can clear it. Pressing Enter in the focused field dispatches its `submit` action and keeps focus for the next entry.

The input row and list share a width so they align inside the centered stack. TextField layout is explicit in the view for now; the general layout engine is still future work.

## AppFormat

No APF syntax changed. The same `background`, `color`, and `size` properties style the new controls:

```apf
format "input" {
    background "#111c2e"
    color "#f8fafc"
    size 20
}

format "list" {
    color "#e2e8f0"
    size 20
}
```

The list uses the temporary egui backend's selection highlight; selection color is not yet an APF property. Button and input states (hover, focus, disabled) are likewise still backend defaults.

## AppScript prototype 2

```aps
state {
    draft = ""
    todos = []
    selected = -1
}

action "add" {
    if draft != "" {
        todos = append(todos, draft)
        draft = ""
        selected = len(todos) - 1
    }
}

action "delete" {
    if selected >= 0 {
        if selected < len(todos) {
            todos = remove(todos, selected)
            selected = -1
        }
    }
}
```

The language is still deliberately small:

- `state` must be the first block; state variables take inferred types from their initial values.
- Values are 64-bit integers, text, booleans, and lists (lists may contain mixed values, though this app uses text lists).
- Arithmetic `+`, `-`, `*`, `/` works on integers. `/` is integer division and division by zero or overflow fails the action.
- `==` and `!=` compare any values. `<`, `<=`, `>`, and `>=` compare integers.
- `if condition { ... } else { ... }` requires a bool condition. `else` is optional; `else if` is not implemented yet.
- Literals: integers, double-quoted text, `true`/`false`, and `[...]` lists.
- Built-ins:
  - `len(list | text)` returns the item count or character count;
  - `append(list, value)` returns a new list with the value added;
  - `remove(list, index)` returns a new list without the item at `index`; an invalid index is an error.
- Actions remain transactional: they evaluate against a copy of state and commit only if every statement succeeds.
- APL and APS can reference each other's names only through bindings and actions. The script has no access to widgets, focus, or events other than the state and actions AppView invokes.

Not yet: booleans beyond comparisons, `&&`/`||`/`!`, `else if`, string functions other than `len`, looping constructs, user-defined functions, maps/records, floating point, async work, or modules.

## Load-time checks and runtime behavior

- A `textfield` binding must be text.
- A `list` binding must be a list containing only text.
- A `list` selection binding must be an integer.
- A `label` binding must not be a list; AppView can display integer, text, or bool values.
- Actions in buttons and `textfield.submit` must exist; format and state references are checked too.
- Clicking a row writes its index into the selection state variable.
- `Add`, Enter in the TextField, and any future menu or shortcut carrying the same Action all call the same named `add` action.
- The task list is in memory only; closing the app resets it. Persistence is not implemented.

## Verified in the live window

- Empty state shows `No tasks yet.`.
- Typed `Buy milk` and pressed Enter; the draft cleared, focus stayed in the field, and one selected row appeared.
- Added `Walk dog` and `Ship APEX` with Enter; the newest row became selected.
- Clicked `Buy milk`; selection moved to that row.
- Clicked **Delete selected**; `Buy milk` was removed and selection returned to none.
- Typed `Read docs` and clicked **Add** (instead of Enter); the row was appended and selected.

The visible list in the screenshot is `Walk dog`, `Ship APEX`, and `Read docs` (selected).

17 tests pass: 11 unit tests, 2 Hello package tests, 2 Counter package tests, and 2 ToDo package tests. `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` are clean.

## Prototype limitations / next

- List rows are currently rendered with the backend's selectable-button primitive. Its accessibility role is checkbox-like; the final AppView List must expose proper list/row semantics.
- No completion/check-off state for tasks yet.
- No Delete keyboard action; deletion is via the button. Focus navigation and keyboard list selection are future work.
- No persistence, undo/redo, reordering, scrolling tests with large lists, or virtualized lists.
- Input widget behavior, selection color, and focus styling come from egui until the real AppView engine replaces it.

Prototype 4 adds the task completion state, checklist keyboard selection, Delete, and a remaining count.
