# AppLayout — APL

**Status:** Seed  
**Artifact:** AppLayout (`.apl`)  
**Former name:** AppMarkup (retired; see ADR-012)  
**General record:** [ARCHITECTURE.md](../ARCHITECTURE.md) — ADR-001, ADR-004, ADR-005, ADR-012  
**Related:** [AppView](AppView.md) · [AppFormat](AppFormat.md) · [AppScript](AppScript.md) · [AppModules](AppModules.md)

**Prototypes:** [0](prototype-0.md) · [0 design notes](prototype-0-design.md) · [1](prototype-1.md) · [2](prototype-2.md) · [3](prototype-3.md) · [4](prototype-4.md) · [5](prototype-5.md)

## Purpose

AppLayout describes the **layout and structure** of an app's scenes and AppView controls. It is declarative and app-native; it is not HTML and does not describe a document. The name deliberately avoids "markup": APL is not assumed to be tag-based, and its form is still open.

## Accepted direction

- APL describes scenes and semantic AppView controls, not generic boxes and not document content.
- App-native defaults apply: no document-wide selection, page navigation, DOM-style event flow, or document styling cascade.
- Control behavior comes from the AppView contract; APL chooses and arranges controls rather than defining their behavior.
- The APL lives in the app's APX and is loaded as part of its modules.
- The entry module provides the app's real landing view, not a splash document.

## Ideas raised in discussion

- Scenes and controls may be bound to app state and may refer to actions with stable names. The runtime supplies focus, selection, menu, and shortcut behavior around those controls.
- One Action may be referenced by a button, menu item, toolbar button, and shortcut. How an Action is declared and how much of that declaration lives in APL versus APS is not settled.
- A SwiftUI-like declarative UI model and a DSL designed for AI authoring have both been raised as directions to explore. Neither is chosen.
- The layout examples discussed in the design conversation were illustrative shapes only; no syntax is agreed.

## Open questions

- Syntax, grammar, authoring model, and validation rules — including SwiftUI-like and AI-authoring-friendly options; no syntax is agreed.
- The scene and window model: how scenes, overlays, and dialogs are represented.
- The control inventory and how AppView controls are named and referenced.
- Data binding, state references, conditions, and iteration.
- How Actions, event handlers, and submit behavior connect to APS.
- Composition, templates, reusable components, and sharing structure across modules.
- Localization and access to string resources.
- Hooks for AppFormat themes and states.
- Module boundaries and how APL loads or includes layout definitions from another module.
- Source format versus compiled representation inside APX.
- Tooling: formatter, type/schema checking, preview, editor support.
