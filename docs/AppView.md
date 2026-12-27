# AppView

**Status:** Seed  
**General record:** [ARCHITECTURE.md](../ARCHITECTURE.md) — ADR-001, ADR-003, ADR-004, ADR-006, ADR-011, ADR-015  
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

These are candidates from the design discussion, not a final control catalogue: Scene, Stack, Pane, Text, Button, TextField, List, Checklist, Table, Toolbar, Menu, Dialog, Canvas.

`Canvas` is the deliberate escape hatch for custom drawing and low-level input.

[Prototype 4](prototype-4.md) implements the first Checklist control: aligned
text items, boolean checked flags, integer selection, a toggle Action, and
keyboard list navigation.

[Prototype 5](prototype-5.md) adds the full-window **Screen** shell, the
left/right **Sides** layout, a first **Table** made of a priority badge button,
a flexible task cell, and a status button, plus keyboard focus that owns
Up/Down for list navigation. It is the visual reference for APEX for now.

### Backend note — keyboard zoom

The Prototype 5 macOS build inherits egui's default keyboard zoom:
`Cmd` + `+`/`=`, `Cmd` + `−`, and `Cmd` + `0` change egui's whole-UI zoom
factor in 10% steps (from 20% to 500%). This is egui's
`Options::zoom_with_keyboard` default, not AppView or app code. It scales
fonts, spacing, and controls together. It is a useful prototype behavior,
but **not an APEX contract**: the eventual host must own zoom as a per-window
command, apply it through AppView, and preserve it when the rendering backend
changes. On non-macOS hosts the logical Command modifier maps to Ctrl; touch
hosts will need an explicit gesture or control.

## App-owned menus — accepted direction (ADR-015)

**Settled 2026-12-27.** App-owned menus are rendered by AppView **inside the app window** and are
headed by the app's name. They do not take over or rename the host OS application menu.

On macOS the menu bar belongs to the **application**, not to a window. Its first menu is the
application menu: a normal macOS app shows its own application name there (AppBrowser in
Prototype 3), and opening a document or switching to another window does not rename it. The
window title carries the open package's title instead (`ToDo — APEX`). That is standard macOS
behavior, not a missing rename step. The OS application menu remains host-level, labelled
**AppBrowser**, and belongs to commands such as Quit, Hide, and window management.

The accepted decision:

- APEX promises uniform app presentation across platforms; macOS's global application menu,
  Windows' per-window menu bars, and Linux's varying shells have different structures.
- On macOS the application menu is process-level. A single AppBrowser process may host several
  independent app windows, so one application-menu name cannot honestly represent every app
  window. The current prototype's one-process-per-window arrangement is not a semantic basis for
  menu naming.
- Host commands such as Quit, Hide, and opening a new empty AppBrowser window belong to
  AppBrowser, not to the currently open app.
- AppView can still mirror app Actions into a focused-app OS menu later (for example a submenu
  named after the app), but that is a native host presentation, not a rename of AppBrowser's
  application menu.

No app-defined menu is implemented yet. The current macOS prototype keeps the OS application
menu labelled **AppBrowser**; the app name is shown in the window title. The first AppView-rendered
menu will follow this decision. See [ARCHITECTURE.md](../ARCHITECTURE.md#adr-015--app-owned-menus-are-appview-rendered-inside-the-window).

**Platform behavior:** macOS's top menu belongs to the active application — AppBrowser — and is
host chrome, not an app menu. Windows has no global application menu; a native Windows app may
draw its own menu bar in each window. Linux has no single convention: in-window menus are typical,
while some desktop environments expose optional global menus. APEX does not use or inject any of
those native menu bars for app-owned menus. AppView draws the app menu inside its window on every
platform. File association and URL-scheme registration are separate OS integrations; the current
prototype implements them only on macOS.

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
