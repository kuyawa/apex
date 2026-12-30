# Prototype 0 — Hello World vertical slice

**Status:** Prototype specification — not an APEX standard and not a security boundary  
**Implementation:** shared core and macOS host<br>
**Related:** [ARCHITECTURE.md](../ARCHITECTURE.md) · [AppView](AppView.md) · [AppLayout](AppLayout.md) · [AppFormat](AppFormat.md) · [AppPackage](AppPackage.md) · [AppResources](AppResources.md)

**Design rationale:** [Prototype 0 — Design Notes for AppLayout and AppFormat](prototype-0-design.md)

**Next:** [Prototype 1 — Counter](prototype-1.md) adds AppScript, buttons, bindings, and state.

## Goal

The first working end-to-end APEX slice: a local `.apx` package opens in an AppBrowser window and displays one AppView label centered in the window.

This prototype exists to make the model tangible and to learn what the formats need. It is intentionally much smaller than the architecture.

![Prototype 0 — the Hello window](images/prototype-0-hello.png)

The screenshot was captured from the running prototype on 2026-12-26: a 640 × 360 content area with the APF background and a centered `Hello, World!` label.

## Scope

Implemented:

- load a local prototype APX archive, or a readable source directory, by path or `file://` URL;
- read and validate `manifest.json`, `layout.apl`, and `format.apf`;
- open a native window with the title and size from the manifest;
- render the prototype APL nodes `scene`, `center`, and `label` with APF background, color, and text size;
- show a single label centered in the window.

Not implemented yet:

- Navigator mode, `app://` addressing, and the delivery protocol;
- AppScript (APS), AppModules (APM), and dynamic loading;
- App Info, permission UI, signing, installation, temporary runs;
- the capability broker, OS sandbox, process isolation, and full quota enforcement;
- text input, IME, accessibility, text editing, custom controls, and the full AppView contract.

Do not treat this AppBrowser as safe for arbitrary untrusted packages. It runs our own local test apps.

## Run it

From the repository root:

```sh
cargo run -- apps/v2/hello/hello.apx
```

An absolute local file URL also works. It needs three slashes because it points at an absolute path:

```sh
cargo run -- 'file:///Users/mini/Developer/Dev/Apex/apps/v2/hello/hello.apx'
```

The readable source directory can be opened directly while iterating:

```sh
cargo run -- apps/v2/hello/source
```

Rebuild the single-file package after editing the source:

```sh
python3 scripts/pack_apx.py apps/v2/hello/source apps/v2/hello/hello.apx
```

`--help` prints the command usage. Only one app path is accepted; there is no Navigator yet.

## Prototype APX layout

Prototype 0 uses a zip file with these root entries:

```text
hello.apx
├── manifest.json
├── layout.apl
└── format.apf
```

The same files work as a directory (source layout) during development. The archive produced by the packer stores entries uncompressed so it is deterministic and readable without compression-library support; compression is not part of this prototype's format. `manifest.json` must be at the archive root. The layout and format paths come from the manifest and must be safe relative paths (no absolute paths, `..`, or backslashes).

Prototype limits: `manifest.json` up to 64 KiB; layout and format files up to 1 MiB each. These are small, deliberate prototype guards, not the final quota model.

## Manifest — `manifest.json`

```json
{
  "schema": "apx-proto-0",
  "id": "net.kuyawa.hello",
  "name": "Hello",
  "version": "0.1.0",
  "window": {
    "title": "Hello — APEX",
    "width": 640,
    "height": 360
  },
  "entry": {
    "layout": "layout.apl",
    "format": "format.apf"
  },
  "permissions": []
}
```

All fields are required except `permissions` (defaults to empty). Unknown fields are rejected.

| Field | Rule |
|---|---|
| `schema` | Must be `apx-proto-0` |
| `id` | 1–128 ASCII letters, digits, `.`, `_`, or `-` |
| `name` | 1–200 characters |
| `version` | 1–64 characters; semantic-version rules are not enforced yet |
| `window.title` | 1–200 characters |
| `window.width`, `window.height` | 160–7680 by 120–4320 logical pixels |
| `entry.layout` | Safe relative path to the APL file |
| `entry.format` | Safe relative path to the APF file |
| `permissions` | Must be empty in prototype 0. An app that requests permissions is refused because enforcement is not implemented. |

A missing or malformed field produces a startup error in the terminal; there is no in-window error UI yet. The app window opens only after the package reads and validates successfully.

## AppLayout prototype 0 — `layout.apl`

```apl
# AppLayout prototype 0 for the Hello app.
scene {
    format "page"

    center {
        label "Hello, World!" {
            format "title"
        }
    }
}
```

The syntax is a small block language, not markup and not XML:

- a line whose first non-whitespace character is `#` is a comment;
- braces delimit blocks; newlines and indentation are otherwise whitespace;
- a node is `type "optional text" { ... }`, where the block is optional for `label`;
- inside a block, `format "name"` selects a format from APF and may appear once;
- every other identifier inside a block starts a child node.

| Node | Rules |
|---|---|
| `scene` | Exactly one top-level root; no text literal; block required; at least one child |
| `center` | Block required; exactly one child; no text literal; no `format` property in prototype 0 |
| `label` | Text literal required; no child nodes; optional block containing only `format` |

Every referenced format name must exist in the format file. The scene's format supplies the background; the label's format supplies text color and size. Unspecified values use defaults (`#101016` background, `#f5f5f5` text, size 32). For prototype 0, `center` centers its one child within the available content area.

## AppFormat prototype 0 — `format.apf`

```apf
format page {
    background "#0b1220"
}

format title {
    color "#f8fafc"
    size 44
}
```

- One or more top-level `format "name" { ... }` blocks.
- Duplicate format names are rejected.
- `background` and `color` take a quoted six-digit hex color (`#rrggbb`).
- `size` takes a bare integer from 1 to 512 (logical pixels).
- Unknown properties are rejected. A scene uses `background`; a label uses `color` and `size`; other properties on a format are parsed but not used by the prototype.

## Rendering and implementation notes

- The window's title, width, and height come from the manifest.
- The content area is filled with the scene format's background.
- The `center` container's single child is centered in the content area; resizing the window keeps it centered.
- The renderer is `eframe`/`egui` used as a temporary drawing backend behind our AppView prototype module. The APL/APF semantics are ours; egui is not the architecture's AppView engine.
- Loading failures print a diagnostic to stderr and exit non-zero. There is no Navigator or App Info to display them yet.

Prototype 0 does not attempt to be visually identical to future AppView rendering.

## Decisions made for the prototype only

These are provisional and must not be treated as standard decisions:

- the prototype syntax and grammar of APL and APF;
- the prototype manifest fields and the zip package layout;
- `eframe`/`egui` as the temporary draw backend;
- one centered label as the complete control set;
- prototype size limits and their exact numbers;
- the `scene`/`center`/`label` node names.

The architecture record and the piece documents remain the place for accepted decisions. When this prototype teaches us something that should hold, it becomes an ADR or updates the relevant piece doc.

## What to build next

- AppInfo/permission card and basic AppBrowser Navigator;
- richer AppView control contracts: focus, selection, actions, text field, list, toolbar/menu;
- AppScript and a minimal AppModule path;
- richer AppFormat styling rather than only simple properties;
- local file open from the OS (file association) and then `app://`.

The immediate next sample should be the Counter or Todo app in [README.md](../README.md)'s first milestone — one Action, keyboard handling, focus scope, then a lazily loaded module.
