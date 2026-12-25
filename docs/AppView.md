# AppView

**Status:** Seed  
**General record:** [ARCHITECTURE.md](../ARCHITECTURE.md) — ADR-001, ADR-003, ADR-004, ADR-006, ADR-011  
**Related:** [AppLayout](AppLayout.md) · [AppFormat](AppFormat.md) · [AppScript](AppScript.md) · [AppInfo](AppInfo.md) · [AppCapabilities](AppCapabilities.md)

## Purpose

AppView is the runtime's app engine and semantic control system. It is the piece that makes the substrate app-native rather than document-native, and uniform across platforms. The runtime, not the host OS's widget toolkit, owns AppView rendering and control behavior.

## Accepted direction

- **Uniform engine.** AppView renders all apps the same way on every supported platform, as a browser engine does for sites. "Native" means native execution and app-native semantics, not native OS controls.
- **Semantic controls.** Controls have behavior — Button, TextField, List, Table, Toolbar, Menu, and others — not generic boxes each app assembles. Each control has a contract: actions it provides or accepts, events it emits, selection type, keyboard behavior, accessibility role, and its fixed versus styleable parts.
- **Runtime-owned focus and selection.** Focus scopes and selection models are part of the runtime. `Select All` resolves against the focused scope: text in a focused text field, items in a focused list, or objects in a focused canvas.
- **Actions are first-class.** One Action definition can appear in a toolbar, menu, shortcut, and context menu with one enabled state and one implementation. The runtime owns standard commands such as copy, paste, undo, and select all where applicable.
- **Semantic events.** Controls emit meaningful events such as activation, value change, selection change, and submit. Raw pointer and keyboard input remain available for custom controls and canvases.
- **Runtime-owned text and accessibility semantics.** The platform host supplies window surfaces, GPU, input sources, text input and IME services, accessibility integration, file dialogs, notifications, clipboard, and similar services. AppView owns the UI tree, layout, styling, control behavior, and accessibility semantics built on those services.
- **Controls first, visuals second.** A control's behavior contract is defined before its visual styling. Appearance belongs to [AppFormat](AppFormat.md); layout and structure belong to [AppLayout](AppLayout.md); logic belongs to [AppScript](AppScript.md).

## Control vocabulary mentioned so far

These are candidates from the design discussion, not a final control catalogue: Scene, Stack, Pane, Text, Button, TextField, List, Table, Toolbar, Menu, Dialog, Canvas.

`Canvas` is the deliberate escape hatch for custom drawing and low-level input.

## Open questions

- Rendering technology and the architecture of the engine.
- The base control catalogue, and the complete contract for each control.
- Layout system and layout primitives — split panes, sidebars, inspectors, toolbars, grids, virtualized lists, and so on.
- Text editing, IME, fonts, high-DPI behavior, accessibility tree, automation, and how those are integrated.
- The custom drawing and custom control API, and the boundary between engine behavior and app code.
- How themes from APF attach to control roles and states without changing behavior.
- Input focus across windows and overlays, platform keyboard differences, and global shortcuts.
- Performance targets for rendering, input latency, and large lists.
- Whether AppView can be embedded in another host app, and what that contract would be.
- Conformance tests that prove the same control behaves the same way on every platform.
