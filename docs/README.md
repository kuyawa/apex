# APEX Knowledge Base

[ARCHITECTURE.md](../ARCHITECTURE.md) is the general record: the product thesis, cross-cutting architecture decisions (ADRs), and the questions that remain open across the platform. The documents in this folder each describe **one piece** of APEX in more detail.

For the narrative product overview, see the root [README.md](../README.md).

A piece document collects its responsibilities, vocabulary, accepted boundaries, working ideas, requirements, and open questions. It is where the knowledge about that piece grows. An accepted ADR remains the authority for architecture decisions: if a piece document and an ADR disagree, the ADR wins until a new ADR supersedes it. When piece-level research settles a cross-cutting decision, record the decision in [ARCHITECTURE.md](../ARCHITECTURE.md) and link it from the piece document.

## Documents

| Document | Piece / artifact | What it covers | Status |
|---|---|---|---|
| [AppBrowser](AppBrowser.md) | AppBrowser | Host container, Navigator mode, App mode, launch paths | Seed |
| [AppView](AppView.md) | AppView | Runtime UI engine, controls, focus, selection, actions, events | Seed |
| [WebView](WebView.md) | Embedded web page control | Native web rectangle, permission gate, URL-only first slice | Implemented — macOS + Android |
| [AppLayout](AppLayout.md) | AppLayout / APL (`.apl`) | Scene and control layout structure | Seed |
| [AppFormat](AppFormat.md) | AppFormat / APF (`.apf`) | Themes, states, design tokens, appearance | Seed |
| [Default design system](DesignSystem.md) | APEX design baseline | Typography, spacing, color roles, control states, theme architecture | Agreed — Control Sheet, Counter, and ToDo v2 |
| [Semantic design tokens](DesignTokens.md) | APF token contract | Built-in light/dark palettes, roles, state recipes, data-table contract | Implemented first slice |
| [Counter v2](counter.md) | Counter — second themed app | Live integer on the default tokens, role hierarchy, equal-width action row | Implemented — macOS + Android |
| [ToDo v2](todo.md) | ToDo — persistent styled workspace | Default text, field, table, selection, priorities, JSON task store | Implemented — macOS + Android |
| [Feed Reader](feed-reader.md) | Feed Reader — internet reader | Three fixed RSS/Atom sources, refresh, headlines, article summaries | Implemented — macOS + Android |
| [Theme Lab](theme-lab.md) | Theme Lab — state matrix | Roles, field states, disabled rows, thumbnails, theme hint | Implemented — macOS + Android |
| [Selfie Booth](selfie-booth.md) | Selfie Booth — camera photo probe | Front viewfinder → review → session gallery | Android live camera; macOS no-camera |
| [QR Scanner](qr-scanner.md) | QR Scanner — camera QR probe | Live scan → result → safe browser open; sample/file fallback | Android live preview; macOS fallback |
| [Messenger](messenger.md) | Messenger — LAN group chat | First-run name, bubble chat, inline theme/contrast icons | Implemented — Mac↔Android LAN |
| [Tetris](tetris.md) | Tetris — APX-owned rules and Canvas commands | Generic scripted Canvas child; keyboard + touch | Implemented — macOS + Android |
| [Canvas](canvas.md) | Generic scripted Canvas | Frame commands, events, ticks, Android Back gate | Implemented — macOS + Android |
| [macOS sign-off](macos-signoff.md) | Final v2 app sign-off | All ten apps opened and validated on macOS | Passed — 2026-12-29 |
| [AppScript](AppScript.md) | AppScript / APS (`.aps`) | State, logic, action handlers, AI-first language direction | Working draft |
| [APEX API reference](apex-api.md) | Host APIs (`apex.*`) | Generated from the machine-readable registry; functions, actions, permissions, examples | Current |
| [AppModules](AppModules.md) | AppModule / APM (`.apm`) | Loading, composition, module graph | Seed |
| [AppPackage](AppPackage.md) | APX (`.apx`) | App package, identity, signature, manifest | Seed |
| [AppCapabilities](AppCapabilities.md) | Capability layer | Sandbox, permissions, capability brokerage | Seed |
| [AppInfo](AppInfo.md) | Trust surface / App Info | Pre-open card, trust chip, App Info | Working draft |
| [AppProtocol](AppProtocol.md) | `app://` | Address resolution and app-aware delivery | Research notes |

## Cross-cutting documents

| Document | Covers | Status |
|---|---|---|
| [Standards](standards.md) | The APEX open standard, conformance, multiple AppBrowsers, governance | Working draft |
| [AppResources](AppResources.md) | Resource limits, quotas, consent, untrusted sizes, download and storage safeguards | Working draft |
| [Presentation change workflow](ChangeWorkflow.md) | Where presentation fixes belong: APL/APF, reusable engine primitives, and host updates | Working rule — [ADR-016](../ARCHITECTURE.md) |

## Prototype specifications

| Document | Covers | Status |
|---|---|---|
| [Prototype 0 — Hello World](prototype-0.md) | The first local APX/APL/APF vertical slice and its provisional formats | Prototype |
| [Prototype 0 design notes](prototype-0-design.md) | Why the first AppLayout and AppFormat syntax was designed this way: constraints, influences, rejected alternatives | Prototype notes |
| [Prototype 1 — Counter](prototype-1.md) | State, named Actions, buttons/bindings, and the first AppScript | Prototype |
| [Prototype 2 — ToDo](prototype-2.md) | TextField, List, text/list values, conditionals, selection | Prototype |
| [Prototype 3 — AppBrowser.app](prototype-3.md) | macOS app bundle, `.apx` file association, `app://` registration, local launch-event handling | Prototype |
| [Prototype 4 — Checklist and full ToDo](prototype-4.md) | Checkbox list, keyboard selection, task actions, list built-ins | Prototype |
| [Prototype 5 — ToDo workspace](prototype-5.md) | Screen shell, Table, Sides, fill sizing, priority badges, showcase visual design; first-release ToDo with baked fixtures plus persistent ToDo 2 fork | Prototype |
| [Prototype 6 — Navigator address bar and web-served APX](prototype-6.md) | Address bar, shorthand + clipboard, temporary app:// to https:// alias, HTTPS fetch, kuyawa.net-hosted Hello, Counter, ToDo and ToDo 2 | Prototype |
| [Prototype 7 — Permission request and storage gate](prototype-7.md) | Host-owned permission request, source display, per-capability switches, first storage enforcement for ToDo 2 | Prototype |
| [Prototype 8 — App Review, icons, and installation](prototype-8.md) | Domain-based IDs, APX icons, App Review Install, per-user Applications installs, Finder icons | Prototype |
| [Prototype 9 — Android AppBrowser](prototype-9-android.md) | Kotlin/Compose Android host, HTTPS APX fetch, App Review, responsive APL renderer, Android ToDo 2 persistence | Prototype |

## Porting prompts

These are prompts for a contributor's AI coding agent. The Rust macOS host is
the original reference implementation; the Kotlin/Compose Android port is
documented in [Prototype 9](prototype-9-android.md). Windows and Linux are
still sought. Rust is the recommended starting point, but contributors are
welcome to use C#, Python, or another language and UI stack if the APEX
behavior and compatibility checks still pass.

- [Prompt for a Windows port agent](prompt-windows.md)
- [Prompt for a Linux port agent](prompt-linux.md)
- [Prompt for an Android port agent](prompt-android.md)

## App ideas

[App ideas to test and show off APEX](app-ideas.md) — a future brainstorming
memo about demo and permission-testing apps. It is not a roadmap or a spec.

## App builds

- [Control Sheet v2 — APEX design-system reference](control-sheet.md) — the
  themed first slice, verified on macOS and Android; coverage, permission
  ledger, verification log, and findings. The frozen
  [v1 record](control-sheet-v1.md) is kept for comparison.
- [Theme Lab](theme-lab.md) — the design-system state-matrix coverage app:
  roles, fields, messages, disabled rows, thumbnails, and theme hint.
- [Tic-Tac-Toe — APEX game app](tic-tac-toe.md) — a zero-permission two-player
  game; responsive square board, bound captions, enabled cells, win/draw
  detection, and the new APL fields it introduced.
- [Expenses — SQLite-backed expense app](expenses.md) — the first bundled
  AppScript module, host-owned SQLite storage, permission gate, real
  persistence, and the module/function language step.
- [Gallery — photos-first media probe](gallery.md) — thumbnail Gallery with
  bundled `support/` samples and first-image preview, verified on macOS, an Android API 35 emulator, and the Android phone.

## Status key

- **Seed** — the piece's responsibility and accepted boundaries are recorded; its detailed design has not been developed yet.
- **Research notes** — ideas, use cases, and candidate requirements are being collected; no design is settled.
- **Working draft** — a structured design exists, with open questions still listed.
- **Settled** — the description reflects accepted ADRs and is ready to guide implementation.

## Maintaining the knowledge base

- Start piece documents from accepted ADRs, not from speculation presented as settled. Label ideas as ideas.
- Link related pieces rather than duplicating their content.
- Keep the general record general: decisions and cross-cutting constraints go in [ARCHITECTURE.md](../ARCHITECTURE.md), while detail about one piece grows here.
- Record a new ADR when an idea becomes an accepted architecture decision, and update the affected piece documents.
