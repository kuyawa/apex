# AppScript — APS

**Status:** Seed  
**Artifact:** AppScript (`.aps`)  
**General record:** [ARCHITECTURE.md](../ARCHITECTURE.md) — ADR-001, ADR-004, ADR-005, ADR-010  
**Related:** [AppView](AppView.md) · [AppLayout](AppLayout.md) · [AppFormat](AppFormat.md) · [AppModules](AppModules.md) · [AppCapabilities](AppCapabilities.md)

**Prototypes:** [1 — state and actions](prototype-1.md) · [2 — text, lists, conditionals](prototype-2.md)

## Purpose

AppScript is the app's **logic**: state, actions, and handlers. App code expresses what the app does rather than manipulating a document tree.

## Accepted direction

- APS code handles semantic events and Actions supplied by the runtime. It does not manage DOM-style event plumbing or implement focus, selection, menus, and shortcuts from scratch.
- App code owns application state, action implementations, and domain logic. Runtime services provide the app-facing control behavior.
- Access to files, network, devices, clipboard, notifications, OS services, and other capabilities is mediated by the capability layer.
- APS lives in APX modules. The entry module can run the landing view; later code arrives in further APMs.
- The language and execution representation are not settled. The architecture record leaves execution and package internals open.

## Ideas raised in discussion

- An Action can be declared with a label, an optional shortcut, an enabled condition, and an implementation; the same Action is referenced by controls and menus.
- Standard actions such as `selectAll`, `copy`, `paste`, and `undo` are supplied by the runtime where applicable, and apps add their own domain actions.
- State changes and actions, rather than direct control mutation, are the expected programming surface.

## Open questions

- Language syntax and semantics; whether APS is a new language or uses an existing one compiled to the runtime.
- Type system, state model, and reactivity model.
- The action and event API, including how handlers are attached and how enabled/checked states are expressed.
- Asynchronous work, concurrency, background tasks, and cancellation.
- Module imports, code splitting, and how APS interacts with APMs.
- The capability API exposed to app code.
- Error handling, logging, and crash reporting.
- Testing, debugging, and developer tooling.
- Sandbox and execution model shared with the APX execution model.
- How APS and APL share symbols, bindings, and editor tooling.
