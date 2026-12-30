# AppScript — APS

**Status:** Working draft — a prototype language exists; the final syntax and execution model are not settled  
**Artifact:** AppScript (`.aps`)  
**General record:** [ARCHITECTURE.md](../ARCHITECTURE.md) — ADR-001, ADR-004, ADR-005, ADR-010  
**Related:** [APEX API reference](apex-api.md) · [AppView](AppView.md) · [AppLayout](AppLayout.md) · [AppFormat](AppFormat.md) · [AppModules](AppModules.md) · [AppCapabilities](AppCapabilities.md) · [AppPackage](AppPackage.md)

**Prototype specifications:** [Prototype 1 — state and actions](prototype-1.md) · [Prototype 2 — text, lists, conditionals](prototype-2.md)

## Purpose

AppScript is the app's **logic**: state, actions, and handlers. App code expresses what the app does, not how to manipulate a control tree or document.

The boundary is deliberate:

- **AppView** owns focus, selection, actions, events, menus, and shortcuts as runtime services.
- **AppLayout** describes structure and references state and actions.
- **AppFormat** describes appearance.
- **AppScript** owns application state, action implementations, and domain logic.
- All access to files, network, devices, clipboard, notifications, OS services, and other capabilities is mediated by the capability layer.
- APS lives in APX modules. The entry module can provide the landing view's logic; later code arrives in further APMs.
- The language syntax and execution representation remain open. The current implementation is a provisional Rust interpreter, not a final definition.

Host-provided functions and button actions use the reserved lowercase `apex.` namespace. The
[machine-readable registry](apex-api.json) is the canonical list; [APEX API reference](apex-api.md)
is generated from it. Dots are allowed only for the `apex.` namespace: app-defined state,
functions, and actions remain flat `snake_case`. There is no `system.` or `global.` namespace.

## What AppScript is not

- It is not DOM scripting or document-event handling.
- It does not directly manipulate widgets, focus, or selection. It changes state and implements named Actions; AppView presents and dispatches them.
- It is not a layout language. Expressions of structure belong to APL.
- It should not receive ambient authority to the OS. Capabilities must be explicit and mediated.
- It is not yet a universal server or general-purpose language. That direction belongs to APEX's wider language story.

## Accepted direction

- **Action-oriented.** AppView invokes a named Action; AppScript implements what that Action does to app state. Standard actions such as `selectAll`, `copy`, `paste`, and `undo` are supplied by the runtime where applicable; apps add domain actions.
- **State changes, not control mutation.** The expected programming surface is state, actions, and handlers, not direct widget mutation.
- **Runtime-owned UI mechanics.** App code does not listen to low-level button events or reimplement menus, focus, selection, and shortcuts.
- **Capability-mediated.** File, network, device, clipboard, notification, background, and OS access goes through the capability model.
- **Module-aware.** APS is packaged in APX modules; later APMs can add logic as they load.
- **One named Action, many presentations.** The same Action can eventually appear in a button, menu, shortcut, or context menu. Prototype 1 first proved button references; menus and shortcuts are still future AppView work.
- **Typed bindings at the boundary.** AppView knows whether it is binding text, a number, a list, or a selection, and invalid packages fail before the window opens.

## Current prototype snapshot — 2026-12-27

AppScript has been exercised in three prototype steps:

### Prototype 1 — Counter

Introduced:

- a `state { ... }` block with integer variables;
- named `action "name" { ... }` blocks;
- assignments and integer expressions with `+`, `-`, `*`, `/`, parentheses, and unary minus;
- an AppView button referencing an Action by name;
- a label bound to integer state; and
- transactional action evaluation: assignments run against a state copy and commit only if all succeed.

### Prototype 2 — ToDo

Added:

- **Value types in the prototype:** integer, text, bool, and list;
- **Statements:** assignment and `if` / `else`;
- **Expressions:** `==`, `!=`, `<`, `<=`, `>`, `>=`, list literals, booleans `true`/`false`, and string literals;
- **Built-ins:** `len`, `append`, and `remove`;
- `textfield` bindings to mutable text state, with Enter dispatching a named submit Action;
- `list` bindings to text lists, with a separate integer state variable for selection; and
- load-time binding type validation.

Prototype 2's ToDo script demonstrated the shape:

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

### Prototype 4 — full ToDo

Added four generic list built-ins:

- `get(list, index)` — read a value at an index;
- `set(list, index, value)` — return a new list with that index replaced;
- `count_true(list)` — count `true` items in a boolean list;
- `where(items, flags, wanted)` — filter items by an equal-length boolean flag list.

The ToDo app now keeps aligned `todos` and `done` lists plus `selected` and
`remaining` state. `clear_completed` uses `where`; `toggle` uses `get` and
`set`. The full script and the control contract are in
[docs/prototype-4.md](prototype-4.md).

The complete prototype-2 grammar and semantics are in [docs/prototype-2.md](prototype-2.md). None of this syntax is settled as the final AppScript; it is the current executable subset.

### Prototype 5 — ToDo workspace

No new language syntax. The redesigned ToDo adds the aligned `priorities` text
list and `selection_message` state, a `select` Action called by the table when
selection changes, and a `cycle_priority` Action. It uses the same list
built-ins, including `where` to filter the task, done-flag, and priority lists
together. The design and the script are in [docs/prototype-5.md](prototype-5.md).

### Expense Ledger helpers

The Expense Ledger prototype added `matches`, `flags_and`, `sum`,
`format_cents`, `is_cents`, `parse_cents`, `is_date`, `join`, `pick`, and
`sort_indices` on both runtimes, plus list `empty` text. See the
[Expense Ledger](expense-ledger.md) record for semantics and tests.

### Current limitations

The prototype interpreter does **not** yet have:

- maps/records, floating point, a static type system, or loops beyond the bounded `while`;
- logical operators (`&&`, `||`, `!`), `else if`, or richer string operations;
- asynchronous work, concurrency, background tasks, cancellation, or timers;
- modules/imports, capability APIs, error recovery/logging, or persistence APIs;
- metadata for Actions (label, shortcut, enabled/checked state) in the language itself;
- a formatter, language server, debugger, test framework, or standard library;
- a final execution representation (the prototype is a tree-walking Rust interpreter; a portable bytecode/Wasm target remains a candidate, not a decision).

## AI-first authoring principles

The working thesis is that **AI is the primary author** of APEX software. Human-readable source remains as the audit, learning, and trust surface — not an obsolete layer. AppScript should be designed first for what makes AI effective, then for human inspection.

From the design discussion:

- **Small, strict grammar.** Unknown nodes and properties fail before the app opens. Strictness gives a model immediate feedback rather than silent nonsense.
- **Explicit references.** State bindings and Action names are checked rather than inferred through hidden conventions.
- **State as data.** A model can inspect and change state without painting or mutating widgets.
- **Readable is not a cost.** Readable source gives models good examples, compact diffs, error locations, and an audit path.
- **Token efficiency is a measured goal, not character golf.** The relevant cost is tokens generated, context read, failed attempts, and repair, not bytes alone. AppScript has not been formally token-benchmarked yet.
- **Tooling is the multiplier.** A canonical AST, formatter, structured edit/diff operations, a compact grammar summary, fast diagnostics, and a reliable preview/test loop matter more than a tiny abbreviation.
- **Do not make the format AI-only.** Compiled binary IR is appropriate for runtime delivery; source should remain inspectable and versioned.

This means AppScript will evolve on the run: every syntax version must earn its place through actual app authoring, and AI authoring quality and token cost should be measured once enough sample apps exist.

## Runtime and security shape

- A script is parsed and its state initialized before AppView opens the app window.
- Actions are invoked by AppView when a bound control triggers them.
- The interpreter cannot read files, open sockets, or call the OS directly. Those operations will exist only as capability-brokered APIs.
- Action evaluation is transactional; failures do not commit partial state.
- Resource limits (CPU, memory, network, storage) are quotas enforced by the runtime. They are not app permissions (see [AppResources](AppResources.md)).
- The prototype parses and runs entire scripts from the APX. Module-level loading and concurrency are future work.

## Directions worth exploring

These are ideas, not accepted language decisions:

- compile AppScript to WebAssembly or another portable target, while keeping a readable source form;
- a gradual/static type system with explicit capabilities;
- first-class Action declarations with label, shortcut, enabled condition, and handler;
- modules that declare capability needs and are loaded by the runtime;
- functions, records, patterns, and a small standard library designed for AI generation;
- deterministic testing hooks and machine-readable diagnostics;
- a language server and canonical AST editing API for AI tools;
- conformance and token-efficiency benchmarks across models.

## Long-term horizon

The broader APEX ambition discussed is a universal language and model spanning the stack — from the app, through the server and script, to the layout. AppScript is the first implemented language layer and a possible seed for that direction, not its final scope. The separate working name "Aether" was dropped in discussion: the long-term language is simply APEX.

That horizon is a direction for exploration, not a settled architecture decision, and it does not change how prototype 1 or 2 work today. Server execution, shared layout semantics, and a self-hosted language are future work.

## Open questions

- What is the final syntax and semantics — a new language or existing syntax compiled to the runtime?
- What is the execution representation: bytecode, Wasm, native slices, or a mix?
- Type system and state model; whether variables are typed explicitly or inferred.
- How Actions declare metadata (label, shortcut, enabled/checked state) and how AppView presents them.
- How asynchronous work, concurrency, background tasks, cancellation, and timers behave.
- Module imports, code splitting, and how APS interacts with APMs.
- The capability API exposed to app code and how effects are declared or checked.
- Error handling, logging, crash reporting, persistence, and recovery.
- Testing, debugging, profiling, and developer/AI tooling.
- The source-versus-compiled representation inside APX.
- How AI authoring accuracy and token efficiency are measured and improved.

## Change log

- **2026-12-26** — Expanded from a seed note into the consolidated AppScript reference. Linked prototype 1 and prototype 2, recorded current syntax and limitations, AI-first principles, runtime/security shape, exploratory directions, and open questions.
- **2026-12-28** — Tic-Tac-Toe (app idea #2) added optional button caption
  binding, button `enabled` state, row `nowrap`, and button `fill`/`square`
  sizing. See [Tic-Tac-Toe](tic-tac-toe.md).
- **2026-12-28** — Expense Ledger added list/money/date helpers and list
  `empty`; built the first in-memory multi-column data app. Scene redesign
  added named scenes with `when`, a responsive `datatable`, and removed the
  budget. See [Expense Ledger](expense-ledger.md).


## Functions and imports — Expenses Database probe (2026-12-28)

`import "sqlite"` and `function "name" (params) { ... }` were added for the
first bundled AppScript module. A function returns by assigning `result`;
functions get a copy of state plus parameters. Modules are bundled function
libraries with manifest-declared exports and capabilities. See
[Expenses Database](expenses.md).


## Support images and thumbnails (2026-12-28)

An APX may bundle PNG/JPEG/WebP files under `support/`. At load the host copies
only those app-owned images to a scoped cache and exposes sorted paths/labels via
`apex.support.images()` and `apex.support.image_labels()`; this does not require the
`files` grant. A new `thumbnails` layout node binds the path list
(`bindings`), an integer `select` index, and an `onselect` action. The Gallery
app uses these for its bundled sample strip; see [Gallery](gallery.md).


## Camera and QR builtins (2026-12-29)

A `camera` layout node has `facing` (`front` / `back`), `mode` (`photo` /
`qr`), optional `bind` text and `action`. In QR mode the host writes the
decoded text to `bind` and calls `action`. In photo mode `apex.camera.capture()`
returns whether an asynchronous capture started; on completion the host writes
the JPEG path to the node's `bind` and calls its `action`. `apex.camera.capture`
returns false on a host without capture support (today the macOS host).

`apex.image.decode_qr(path)` returns the text payload or an empty string when no
QR is found. It backs both the picker fallback and the bundled sample.
`apex.browser.open_url(text)` returns whether it opened the system browser; only explicit
`http` and `https` URLs are accepted. See [Selfie Booth](selfie-booth.md) and
[QR Scanner](qr-scanner.md).


## Local Messenger LAN node (2026-12-29, updated v0.2)

`lan "Home" { bindings "messages|peers" checked "mine" action "lan_changed" }`
joins a host-owned LAN room while the node is in the visible scene. There is no
account or URL; hiding the node leaves the room. The host writes the two text
lists plus the parallel boolean `mine` list and calls the action when anything
changes. `apex.lan.send(text)` returns whether a message was queued; the host uses
multicast plus unicast to known peers, deduped by message id, and never queues
messages for offline devices.

`chat { bind "messages" checked "mine" empty "No messages yet." format "message" }`
renders a full-height bubble timeline: the checked boolean selects right-aligned
violet outgoing bubbles; false renders a left-aligned incoming bubble. A screen
can opt into a fixed footer and independently scrolling message area with
`screen { fill "true" ... }` (an optional header and footer are pinned; `chat`
and `webview` take the remaining height). `apex.lan.profile_name()` reads the saved Messenger display name
and `apex.lan.profile_set(text)` saves a 1–32 character name. This is a file /
shared-preferences profile used for presence, not an account API. See
[Messenger](messenger.md).

Theme and contrast controls are ordinary app-authored UI. AppView supplies two
reserved button actions and the optional icon artwork; the app chooses the
buttons, format, and layout. There is no host Appearance bar and no
`appearance` layout node.

`button "Theme" { action "apex.theme.cycle" icon "theme" format "theme_icon" }`
cycles System → Light → Dark → System. `action "apex.theme.toggle_contrast"` toggles high
contrast. `icon "theme"` draws the current System monitor, sun, or moon; `icon
"contrast"` draws the on/off contrast icon. Icon buttons are square and use the
button's text as their accessible name. The theme preference remains per-app
and high contrast remains the shared host setting; both are persisted by the
host. An app that wants no theme UI simply omits these buttons.

Example:

```apl
row {
    nowrap "true"
    button "Theme" {
        action "apex.theme.cycle"
        icon "theme"
        format "theme_icon"
    }
    button "High contrast" {
        action "apex.theme.toggle_contrast"
        icon "contrast"
        format "theme_icon"
    }
}
```

`row { fit "true" ... }` makes a row hug its content; use it for the icon row
when it is the right side of a `sides` header so it does not claim the whole
row width.


## Generic Canvas and while loops (2026-12-29)

The generic Canvas escape hatch is implemented on macOS and Android. It is
purely a drawing surface, not a control-layout replacement. A node binds a
frame command list and an event action:

`canvas "Tetris" { bind "frame" action "canvas_event" tick "ticking" back_when "help_on" }`

The host replays generic `rect`, `line`, `arc`, `polygon` and `text` commands.
`apex.canvas.size()` returns `[w,h]` in logical points;
`apex.canvas.event()` returns `ready`, `resize`, `[tap,x,y]`, `[key,name]`,
`[tick,dt_ms]` or `back`. A `tick` state variable enables the timer; `back_when`
is a boolean state gate for Android system Back. No game or control semantics
live in the host. The contract is specified in [Canvas](canvas.md), and
[Tetris](tetris.md) is now entirely an APX script that builds these commands.

AppScript also gained `while condition { ... }` for app-owned state updates.
It is the prototype's only loop and is bounded at 100,000 iterations. All other
control flow is still `if` + `else`.


## Feed fetch builtin (2026-12-30)

`apex.feed.fetch(url)` is the host fetch/parse function used by Feed Reader. It
requires the `internet` capability granted for this run. It only accepts HTTPS
URLs, uses a 20-second timeout and a 2 MB response limit, and parses RSS 2.0 or
Atom into a five-item list: `[status, titles, dates, links, summaries]`. The
four article lists are aligned text lists; empty results and fetch errors yield
the same shape with empty lists and an explanatory `status`.

The app uses `column(result, i)` or `get(result, i)` to place the lists into
state. `apex.browser.open_url(text)` remains the explicit browser-open function for an
article link. Feed Reader's three URLs are constants in its script; there is no
add-source API. See [Feed Reader](feed-reader.md).

A host also invokes an app's optional `on_open` action after its run permissions
and host services are ready. Feed Reader uses this to load Hacker News on open;
Expenses uses the same action after its SQLite database is attached.
