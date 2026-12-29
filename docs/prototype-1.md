# Prototype 1 — Counter and the first AppScript

**Status:** Prototype specification — not an APEX standard  
**Recorded:** 2026-12-26  
**Implementation:** root crate `apex-appbrowser`  
**Related:** [Prototype 0](prototype-0.md) · [Prototype 0 design notes](prototype-0-design.md) · [ARCHITECTURE.md](../ARCHITECTURE.md) · [AppView](AppView.md) · [AppLayout](AppLayout.md) · [AppFormat](AppFormat.md) · [AppScript](AppScript.md) · [AppPackage](AppPackage.md)

**Next:** [Prototype 2 — ToDo](prototype-2.md) adds text/list state, text fields, lists, selection, and conditionals.

## Goal

The first interactive APEX app: a Counter whose displayed number changes when its AppView buttons are clicked. This introduces state, named actions, and the first `.aps` script.

![Counter at its initial value of 0](images/prototype-1-counter.png)

After three `+1` clicks:

![Counter showing 3 after three +1 clicks](images/prototype-1-counter-3.png)

The second image is the content area (without the OS title bar). The counts below the control row are the app state, not a screenshot mock-up.

## Scope added in prototype 1

- `apx-proto-1` manifest schema, with optional `entry.script`;
- AppLayout nodes `stack` and `row`, and the `button` control;
- AppLayout properties `bind` on labels and `action` on buttons;
- prototype-1 AppScript: a `state` block, named actions, assignments, and integer expressions;
- runtime state, state bindings, and action dispatch from AppView button clicks;
- richer AppView drawing for centered stacks, rows, labels, and buttons.

Prototype 0's Hello app still runs unchanged.

## Manifest — `apx-proto-1`

```json
{
  "schema": "apx-proto-1",
  "id": "net.kuyawa.counter",
  "name": "Counter",
  "version": "0.1.0",
  "window": {
    "title": "Counter — APEX",
    "width": 520,
    "height": 400
  },
  "entry": {
    "layout": "layout.apl",
    "format": "format.apf",
    "script": "script.aps"
  },
  "permissions": []
}
```

The schema is versioned. `apx-proto-0` remains valid for static apps; using `entry.script` requires `apx-proto-1`. The script path is a safe relative path and the file is read like the other entry files. Permission behavior is unchanged: the manifest must have no requested permissions, because capability enforcement is still not implemented.

## AppLayout additions

```apl
scene {
    format "page"
    center {
        stack {
            label "Counter" {
                format "caption"
            }
            label {
                bind "count"
                format "number"
            }
            row {
                button "−1" {
                    action "decrement"
                    format "button"
                }
                button "Reset" {
                    action "reset"
                    format "button"
                }
                button "+1" {
                    action "increment"
                    format "button"
                }
            }
        }
    }
}
```

New node and property rules:

| Construct | Rule |
|---|---|
| `stack { ... }` | Vertical container; no text, format, bind, or action; one or more children |
| `row { ... }` | Horizontal container; no text, format, bind, or action; one or more children |
| `button "text" { ... }` | Requires a text literal and an `action` property; may have `format`; no children or bind in this prototype |
| `label { bind "name" format "name" }` | A label has either a text literal or a `bind`, never both; a bind names a state variable |
| `action "name"` (on a button) | Names an action defined in `script.aps` |

`center` still contains exactly one child. The whole stack is centered as one block in the window, and the row is centered within the stack.

## AppFormat use

AppFormat syntax is unchanged. The new button control uses the same `background`, `color`, and `size` properties as the existing formats:

```apf
format "caption" {
    color "#94a3b8"
    size 18
}

format "number" {
    color "#f8fafc"
    size 88
}

format "button" {
    background "#1e293b"
    color "#e2e8f0"
    size 20
}
```

Buttons have no focus, hover, pressed, or disabled visual states yet. Those belong to the AppView state model, not to APL.

## AppScript prototype 1

```aps
state {
    count = 0
}

action "increment" {
    count = count + 1
}

action "decrement" {
    count = count - 1
}

action "reset" {
    count = 0
}
```

The grammar is intentionally small:

```text
script     := state_block action_block*
state_block := "state" "{" assignment+ "}"
action     := "action" "string" "{" assignment+ "}"
assignment := identifier "=" expression
expression := integer | identifier | "(" expression ")"
            | "-" expression | "+" expression
            | expression ("+" | "-" | "*" | "/") expression
```

Semantics:

- `state` must be the first block and initial state is expressed as assignments. State variables are 64-bit integers for now.
- Each action is a string-named sequence of assignments. Actions are invoked by name from an AppView button's `action` property; APL contains no event code.
- Expressions use integer arithmetic with the usual precedence and parentheses. Division is integer division. Arithmetic overflow and division by zero are errors.
- Initializers and actions are evaluated against the current state; an action's assignments are applied in order to a copy of the state, and the copy is committed only if every assignment succeeds.
- Every referenced state variable must exist and every referenced action must exist; those checks happen when the package is loaded, before the window opens.
- A label with `bind "count"` displays the integer value of `count` as decimal text. After an action runs, the scene re-renders with the new value.

Not in this prototype: booleans, strings, collections, conditionals, loops, functions, async work, modules, imports, object capabilities in the language, or direct UI mutation. Those are future AppScript language decisions.

## What changed in the runtime

- `LoadedApp` now carries a `Runtime` initialized from the script.
- A button click resolves the button's named Action and calls into the runtime; the script changes state only, never the widget tree directly.
- Bound labels read the runtime state during rendering.
- AppView (through the temporary egui backend) draws `stack`, `row`, `button`, format references, and bound labels.
- Load-time validation rejects a button with an unknown action or a label bound to an unknown state variable.

This is the first small proof of the app-native action model: **one named Action is attached to a Button, and AppView dispatches it; the script does not listen to button events or manipulate controls.**

## Run and verify

```sh
cargo run -- apps/v2/counter/counter.apx
```

Click `+1`, `−1`, and `Reset` and watch the displayed value. The readable source is in [apps/v2/counter/source](../apps/v2/counter/source); rebuild the package with:

```sh
python3 scripts/pack_apx.py apps/v2/counter/source apps/v2/counter/counter.apx
```

Verified in the running window:

- the initial state is `0`;
- `+1` changed it to `1`, `2`, then `3`;
- `−1` changed it from `3` to `2`;
- `Reset` returned it to `0`;
- Hello still opens and is centered.

`cargo test` covers APL parsing, APS parsing and execution, the Counter package, and Hello; `cargo clippy --all-targets -- -D warnings` is clean.

## What to build next

- A ToDo app with TextField input, focus, selection, and keyboard actions.
- An `if` or other minimal condition in AppScript if ToDo needs it.
- AppView menu/shortcut presentation of the same Action.
- App Info and the permission card, then the capability broker.
- A real AppView layout engine rather than the temporary egui `Area` centering.

These are prototype directions, not accepted standards.
