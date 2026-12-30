# APEX — Architecture Record

**Status:** Living document  
**Last updated:** 2026-12-30  
**Source brief:** [apex.txt](apex.txt)  
**Piece documents:** [docs/README.md](docs/README.md)

This is the running record of APEX's architecture. It exists so later work builds on decisions already taken and can see why they were taken.

## Reading this record

- **Accepted** — agreed in discussion and is the current direction.
- **Working proposal** — consistent with accepted decisions but not yet confirmed.
- **Open** — a decision still to be made.

Decisions have stable IDs. If a decision changes, add a new entry that supersedes the old one and keep the original for history. Update the date when adding an entry.

**Evaluating proposals.** The absence of an established precedent is not an automatic condemnation. `ws://` and `wss://` are precedent for adding a protocol where HTTP did not fit the need while still building on web infrastructure. Equally, a new protocol is not justified merely by being new: it must be judged by the need it addresses. Both "ordinary HTTPS is enough" and "a dedicated `app://` protocol is needed" are hypotheses to explore, not conclusions to assume.

**General record and piece documents.** This file is the general record of cross-cutting architecture decisions. Each piece of the platform has its own descriptive document in [docs/](docs/README.md) where its responsibilities, vocabulary, requirements, and open questions grow. A piece document does not create an architecture decision by itself: when piece-level work settles something, record an ADR here and update the piece document. If a piece document and an accepted ADR disagree, the ADR wins until it is superseded.

## Product statement

APEX is a universal app platform. It applies the browser's model — one runtime, uniform rendering, addresses, instant access, sandboxing, permissions — to **apps rather than documents**. Apps use an app-native object model: windows and scenes, controls with behavior, focus, selection, actions, lifecycle, state, and capabilities. A single signed APX is the unit of identity, delivery, installation, and execution.

Its north star: **web-like delivery, app-native behavior, uniform everywhere, explicit permissions.**

The web is the model, not the target. APEX borrows what browsers proved — reach, engine-owned rendering, URLs, delivery, safety — and designs the substrate for apps instead of documents. Existing web infrastructure is an asset, not something to discard.

## Components and artifacts

| Name | Role |
|---|---|
| **[AppBrowser](docs/AppBrowser.md)** | Host container and entry point. Runs in Navigator mode (home) or App mode (a running app window). Resolves `app://`, loads packages, shows identity and permissions, manages installed and temporary apps. |
| **[AppView](docs/AppView.md)** | Runtime app engine and control system. Owns rendering, control behavior, focus, selection, actions, events, text, and accessibility. Provides the app-native surface. |
| **[AppLayout (APL)](docs/AppLayout.md)** | Layout and structure of scenes and AppView controls. |
| **[AppFormat (APF)](docs/AppFormat.md)** | Appearance: themes, states, design tokens, formatting. |
| **[AppScript (APS)](docs/AppScript.md)** | Application logic: state, actions, handlers. |
| **[AppModule (APM)](docs/AppModules.md)** | A module: loading and composition unit in an app's module graph. |
| **[APX](docs/AppPackage.md)** | The app package and executable unit: manifest, identity, signature, permission declarations, entry point, module graph. The single installable, distributable, addressable unit. |
| **[AppProtocol](docs/AppProtocol.md)** | `app://` addressing and delivery of packages, modules, and resources. Ordinary web hosting is the baseline; an app-aware protocol is open research. |
| **[Capability layer](docs/AppCapabilities.md)** | Runtime broker that mediates all access to files, network, devices, clipboard, notifications, OS services, and data. |
| **[AppInfo](docs/AppInfo.md)** | Runtime-owned trust surface: pre-open card, trust chip, and the full App Info view. |

APEX is an open standard, not a single browser. The specification and conformance suite are the durable contract; our AppBrowser is the reference implementation, and any party may build another conforming AppBrowser. See [docs/standards.md](docs/standards.md) and ADR-013.

```
app://example.com/todo.apx
   -> AppBrowser resolves the APX and reads its manifest
      -> identity and permission card
         -> App mode
            AppView renders AppLayout + AppFormat
            AppScript runs with runtime services
            the entry APM provides the landing view
            further APMs load on demand
               -> all external access goes through the capability layer
```

## Decision log

### ADR-001 — The app is the primitive, not the document

**Status:** Accepted

**Decision.** APEX is an app-native platform. It does not use HTML, the DOM, or the document model as its substrate. Document defaults — document-wide selection, page-oriented navigation and history, DOM-style events, cascading document styling, tab lifecycle — are not inherited. The runtime defines defaults for apps: focus-scoped selection and commands, scenes and windows, semantic controls, actions, and app lifecycle.

**Why.** PWAs and Electron keep the document underneath; apps then fight or reimplement document defaults. APEX exists to supply app-native behavior once, by design.

**Consequences.** The app semantics in ADR-004 are foundational. HTML is not accepted as an implementation shortcut; the APEX formats are separate, app-native formats.

### ADR-002 — Use the browser as the model

**Status:** Accepted

**Decision.** APEX follows the browser model for reach and uniformity: one runtime installed on a platform, an engine that renders all apps, a URL for every app, instant opening, incremental loading, local/remote parity, sandboxing, and permission prompts. Product surfaces such as Navigator are modeled on the browser's navigator and address-bar experience, rebuilt for apps.

**Why.** The browser is the most successful universal software delivery and presentation system we have. Its model is worth keeping; its attachment to documents is not.

**Consequences.** APEX should feel familiar to anyone who uses a browser, while none of the browser's document defaults apply to the app surface. Existing web standards and infrastructure are reused where they serve the app model.

### ADR-003 — One APEX-owned UI engine, uniform across platforms

**Status:** Accepted

**Decision.** AppView owns rendering and control behavior. Apps look and behave the same on every supported platform. APEX does not depend on mapping AppView controls to the host OS's native widget toolkit. "Native" means apps run natively in the APEX runtime with app-native semantics and performance, not that they use native OS controls.

The platform host supplies what a browser also uses from the OS: window surfaces, GPU, input sources, text input and IME services, accessibility integration, file dialogs, notifications, clipboard, and similar services. The runtime owns the UI tree, layout, styling, control behavior, and app semantics above those services.

**Why.** A browser renders every website uniformly without asking each OS to supply the widgets. APEX applies the same approach to app controls, extended for app behavior.

**Consequences.** Uniformity and app behavior are runtime responsibilities. Per-platform work is concentrated in the host layer.

### ADR-004 — Runtime-owned focus, selection, actions, and semantic events

**Status:** Accepted

**Decision.** AppView controls are semantic controls with defined behavior — Button, TextField, List, Table, Toolbar, Menu, and others — not generic boxes each app assembles. The runtime owns focus scopes, selection (typed per control), standard commands and actions, keyboard shortcuts, menus, clipboard semantics, and control-specific behavior.

Actions are first-class: one Action definition can appear in a toolbar, a menu, a keyboard shortcut, and a context menu, with one enabled state and one implementation. Input is surfaced as semantic events; raw pointer and keyboard input remain available for custom controls and canvases.

`Select All` resolves against the focused scope: text in a focused text field, items in a focused list, or objects in a focused canvas.

**Why.** These are the app behaviors users expect and app developers currently reimplement. Making them runtime defaults removes the document defaults at the root.

**Consequences.** A control's contract — its actions, events, selection model, keyboard behavior, and accessibility role — is defined before its visual styling.

### ADR-005 — One app unit: APX

**Status:** Accepted

**Decision.** APX is the one signed, installable, launchable, addressable unit. APL describes layout, APF describes formatting, APS describes script, and APM describes modules. Authors work with these artifacts; the runtime executes and distributes an APX.

An APM is a loading and composition unit in the app's module graph — for example a feature module, a library, or a bundle. It is not necessarily one source file. The app never consists of several independently installed or trusted units.

**Why.** Separating formats by role makes sense at authoring time. Users should never have to manage several formats or install pieces separately.

**Consequences.** Signing, identity, update, permission declaration, and discovery attach to the APX. The compiled/archive layout inside an APX remains open.

### ADR-006 — Landing view first, feature APMs on demand

**Status:** Accepted

**Decision.** An app's entry module produces a real, usable first view — not a splash page. The APX manifest provides the entry point and module graph. AppBrowser loads the entry module, the landing view appears, and remaining APMs are requested as needed or prefetched when useful. Installed copies hold the whole module graph locally for offline launch; remote apps load from the network and may be cached.

**Why.** This gives web-like startup without waiting for a whole app. It is how APM earns its place and how `app://` feels instant.

**Consequences.** Apps are designed so their landing view is functional before feature modules exist. Module boundaries are visible to the runtime and bundler.

### ADR-007 — `app://` addresses apps; ordinary web hosting is the baseline

**Status:** Accepted; optimized delivery protocol design is open

**Decision.** `app://example.com/todo.apx` identifies an app package. Hosting an app starts with serving an APX from an ordinary web server or CDN. Addressing, package format, and delivery transport are separate layers.

A dedicated APEX delivery protocol is worth exploring and may prove necessary. It should be judged by what general-purpose web transport and package serving do not cover for apps. If justified, it can negotiate optimized transfer of the same package: manifest-first responses, module graph hints, prioritized streaming of the entry module, prefetch hints, resumable transfer, integrity checks, and delta updates. It is not a precondition to publish or open an app.

**Why.** Any existing web server can participate. APEX uses the web's distribution model and infrastructure and improves where doing so has value.

**Consequences.** A static host remains a valid home for an APX. The need for a dedicated protocol is an open research question. Protocol details must not leak into package identity or into the formats.

### ADR-008 — AppBrowser has two modes: Navigator and App

**Status:** Accepted

**Decision.** AppBrowser is the single host application and has two faces:

- **Navigator** — launched with no app. Shows installed apps, bookmarked local and remote apps, recent apps, and a prominent app URL field. It is the browser's start/new-tab page modeled as an app launcher. Opening an address leads to App mode.
- **App mode** — the chrome-less window that presents a running app through AppView. No tabs, no address bar, no browser chrome; the app occupies the OS window, with the runtime-owned trust surface from ADR-011. This is what "headless AppBrowser" refers to.

An installed `.apx` opens directly into App mode through the OS file association, shortcut, or tile. Navigator and bookmarks reach the same package model through the same loader.

**Why.** Separate the act of choosing an app from the act of using it. Once the app is open, the app should be the window.

**Consequences.** Navigator remains the browser-like home and discovery surface. Whether Navigator stays behind or becomes the app window is a per-platform window policy, not a different runtime mode.

### ADR-009 — Open, install, discard

**Status:** Accepted; storage and permission mechanics are open

**Decision.** An app opened from an `app://` URL can be run without being installed. A temporary run uses a temporary package cache, a temporary data store, and session-scoped permissions, and is visibly marked as temporary. The user can then install it or discard it.

Installation pins the APX locally, adds the app to Navigator and OS surfaces, enables offline launch, and gives it persistent storage and persistent grants subject to user consent. Discard removes the temporary package and its data; only optional recents metadata may remain.

**Why.** Users can try an app with web-like zero commitment. Installation becomes an explicit choice with real value, not a gate.

**Consequences.** Temporary and installed apps share one runtime, package type, and loader. The differences are persistence, identity grants, and OS presence.

### ADR-010 — Capabilities belong to the app identity

**Status:** Accepted

**Decision.** Every APEX app runs sandboxed and restricted. Access to capabilities — files, network, devices, clipboard, notifications, background work, OS services — is denied unless granted and is mediated by the runtime capability layer. Identity and permission declarations live in the APX and are shown before opening.

For an installed app, grants attach to the app identity. For a temporary run they are session-scoped. Modules declare the capabilities they use but cannot exceed the app's grant. Revocation applies to the whole app and its modules.

**Why.** The security model belongs to the runtime, the user sees what an app may do before it runs, and modules cannot become a back door around app-level consent.

**Consequences.** Effective module access is bounded by both the app grant and the module declaration. Capability names, granularity, and per-platform enforcement remain open.

### ADR-011 — Runtime-owned trust surface and App Info

**Status:** Accepted

**Decision.** Identity, provenance, install state, and permissions are displayed by the runtime, outside the app's AppView tree. App content cannot draw, cover, or imitate this UI. Navigator shows identity and permissions before opening. App mode carries a minimal trust chip. Opening the chip (or the corresponding OS surface) gives the full App Info view.

**Why.** In a chrome-less app window, this is the browser's lock and site-settings surface. It is how APEX's permission promise stays visible and trustworthy.

**Consequences.** App Info is a runtime facility, not an app feature. Its working specification is in [docs/AppInfo.md](docs/AppInfo.md).

### ADR-012 — AppLayout replaces AppMarkup

**Status:** Accepted

**Decision.** The APL piece is named **AppLayout**. AppMarkup is retired as current terminology. The `.apl` extension and the role of APL — describing the layout and structure of scenes and AppView controls — are unchanged. The name does not imply markup in the HTML/XML sense, and it does not settle the form of APL. A SwiftUI-like declarative UI model and a DSL designed for AI authoring are both directions to explore.

**Why.** APL is about laying out app views, not marking up a document. AppLayout fits the app-native model and avoids implying a tag-based or document-lineage format.

**Consequences.** Current architecture and piece documentation use AppLayout and [docs/AppLayout.md](docs/AppLayout.md). AppMarkup remains only as historical terminology in this ADR and the piece document's former-name note. APL syntax and authoring model remain open.

### ADR-013 — APEX is an open standard with independent AppBrowser implementations

**Status:** Accepted

**Decision.** APEX is defined by a public specification and conformance suite, not by our AppBrowser. Any party may build an AppBrowser that implements the standard. Our AppBrowser is the reference implementation. App identity and behavior belong to the APX and the APEX contracts, not to a storefront or one runtime implementation. Independent implementations are not required to use our engine or runtime code.

The standard covers APX/APM packaging and identity, APL/APF/APS semantics, AppView behavior and control contracts, capability semantics, `app://` addressing and delivery, and compatibility versioning. Implementation language, rendering technology, window chrome, Navigator UI, tooling, and storefront experience remain implementation freedom.

**Why.** The web's openness comes from a public, testable contract that multiple independent engines can implement. If APEX is to be universal in the same sense, its app contract must outlive any one implementation, storefront, or platform host. Third parties can then reach platforms we have not, and apps can keep running through changes of implementation or distribution.

**Consequences.** Specifications and conformance tests are first-class deliverables from day one, not documentation written after the code. "APEX-compatible" must be testable through a fair process. Compatibility and security trust are separate signals. Governance should move toward a neutral process as adoption grows. Details and open questions are in [docs/standards.md](docs/standards.md).

### ADR-014 — Resource limits are quotas and consent, not capabilities

**Status:** Accepted

**Decision.** APEX separates security capabilities from resource limits. Capabilities grant authority over protected resources. Quotas are hard runtime and platform limits on resources — package and manifest size, module and resource counts, decompressed size, downloaded bytes, storage, memory, CPU, network bandwidth, background work, and related costs. One-off consent confirms a specific costly operation, such as a large download, but cannot waive hard quotas or capability rules.

All size and count declarations are untrusted. The runtime enforces limits on actual bytes and operations: it rejects over-limit transfers, validates package structures and hashes, reserves storage, cleans up failed or cancelled downloads, and prevents an app from raising its own quota. The standard defines mandatory baseline limits and enforcement points; hosts may be stricter. A host or user may choose a larger allowance for a particular package as host policy, never as an APX permission.

**Why.** A resource-exhaustion attack is not an authorization request. Asking a user to approve "10 TB" would make safety depend on a click, while a server can lie about its size anyway. The device must be protected even when the user consents to a costly action.

**Consequences.** Resource use is not a capability named "download" or "size". App Info should surface package/download size, storage needs, and large-download confirmations. Large legitimate assets are optional signed modules/resources loaded under the same quotas. Details and open numeric limits are in [docs/AppResources.md](docs/AppResources.md).

### ADR-015 — App-owned menus are AppView-rendered inside the window

**Status:** Accepted

**Decision.** App-owned menus are rendered by AppView inside the app window and headed by the app's name. The host OS application menu is not renamed per app: on macOS it remains the host application menu (AppBrowser) for host and window commands such as Quit, Hide, and opening a new empty window. App Actions may later be mirrored into an OS-level focused-app menu as a native presentation, but that does not change host identity.

**Why.** Menus are part of the uniform app surface: AppView already owns semantic controls, Actions, menus, and shortcuts (ADR-004). The host OS menu structures differ across platforms. On macOS the application menu belongs to the process, so a single AppBrowser process hosting several independent app windows cannot truthfully rename its application menu for each one. Host commands also belong to AppBrowser, not to the open app.

**Consequences.** The first AppView-rendered app menu follows this decision. The OS menu stays host-level and retains AppBrowser's application name; app identity is carried by the in-window menu heading and the window title. Native OS menu mirroring is optional future presentation, not required for menu support.

**Platform note.** macOS has one global application menu per application; with this decision it stays AppBrowser's, not each app's. Windows and Linux do not have that macOS-style global application menu by default: a Windows app may draw a menu bar inside each window, and Linux shells vary (in-window menus are typical; KDE-style global menus are optional). APEX does not use or inject native menu bars for app menus on those platforms either — AppView renders the app's menu inside its window everywhere. Only macOS has a host application-menu surface to keep host-level. File associations and URL-scheme registration are separate OS integrations and do not change menu ownership.

### ADR-016 — Presentation changes belong to app specs; missing primitives belong to the engine

**Status:** Accepted

**Decision.** Presentation and layout changes that APL/APF and the existing
AppView semantics can express belong in the app's APX sources. Make the change
in APL/APF, rebuild the APX, and deploy it; do not add an app-specific host
branch or rebuild AppBrowser for that app-level change. When a needed
presentation primitive is missing — for example per-column alignment, a flex
layout mode, or a font property — add the smallest general-purpose capability
to the shared language and AppView model, implement the same semantics in every
host renderer, and add conformance tests. Then set that capability for the app
in its APL/APF. App names, IDs, and catalog entries must never select styling
inside a renderer.

**Why.** APEX promises uniform rendering owned by the runtime while app
presentation evolves through portable declarative specs. Recompiling every
AppBrowser for each small formatting change would make apps platform-bound and
slow app iteration. Special-casing an app in the engine breaks uniform behavior
and hides semantics that are not visible in the package.

**Consequences.** A presentation fix has one of two forms: (1) an APL/APF or
other app-data change plus an APX rebuild/redeploy, or (2) a reusable engine
feature plus conformance coverage, then the app's APL/APF change. If the second
is required, call it out as a host capability change rather than describing it
as a browser rebuild needed by the app. Prefer existing formats, tokens, and
controls; do not add a language feature for one app unless the primitive
generalizes. Keep the engine-capability change and the app's APL/APF use
separate when practical, and implement matching semantics in both the Rust
reference host and the Kotlin Android host.

## First milestone

The first proof of the architecture is one complete loop:

1. From Navigator, open an `app://` address that resolves to an APX on an ordinary web server.
2. See the App Info card with identity and permissions before opening.
3. Open App mode; the entry module renders a real, usable landing view.
4. Use runtime-owned focus, selection, and one Action exposed consistently in a button, menu, and shortcut.
5. Load a feature APM on demand.
6. Install the app or discard it, with the temporary state visible throughout.
7. Show App Info while the app is running.

## Open architecture questions

These are not yet decided. Each should become an ADR when settled.

- **Execution and package internals.** Portable bytecode or WebAssembly versus per-platform native slices or install-time compilation; APX archive layout; how compiled APL/APF/APS/APM artifacts are stored; how native modules fit and how they are isolated.
- **Isolation and capability enforcement.** Process model, per-platform sandbox primitives, broker mechanism, and capability granularity.
- **Rendering, text, and input.** Engine and rendering technology; IME, accessibility, automation, fonts, and high-DPI behavior for uniform AppView controls.
- **Language and SDK.** APL, APF, and APS syntax and semantics; state model; action and focus APIs; compiler; developer tooling; the base AppView control catalogue.
- **Identity and signing.** Key management, publisher identity, the relationship between host URL and signer, verification and failure UI, key rotation, and revocation.
- **Updates.** Update channels, atomic installation, rollback, and delta updates.
- **Dedicated `app://` delivery protocol.** Whether a distinct protocol is needed, what it must carry that ordinary HTTPS cannot, and how it layers on existing web infrastructure; manifest and module-graph encoding, transport negotiation, prefetching, cache validation, and fallback behavior.
- **Temporary and installed details.** Default behavior for URL opens, data migration and permission promotion on install, recents retention, and cleanup UX.
- **Navigator implementation.** Whether Navigator is built with AppView as a trusted built-in app.
- **Platform hosts.** OS integration and window policy on each target platform, and the order in which hosts are built.
- **Standards governance and conformance.** Normative specification form, conformance-suite maintenance, rules for the APEX-compatible mark, visual determinism, security signals, and eventual neutral governance.
- **Resource limits and quotas.** Baseline numeric limits, quota accounting, confirmation thresholds, storage eviction, and how quota failures are surfaced.

### Delivery-protocol inputs already identified

These are use cases to return to when the `app://` delivery protocol is discussed; they do not settle its design.

- **Games.** Games may need persistent, bidirectional sessions and on-demand loading of large resources — maps, weapons, cars, models, and other assets. Requirements to explore include prioritizing and streaming asset loads, cancellation, predictive prefetch, caching, integrity, resource versioning, delta updates, and low-latency two-way communication. Whether these belong in the `app://` protocol itself or in a runtime network capability alongside it is part of the question.

## Change log

- **2026-12-25** — Created. Recorded ADR-001 through ADR-011 and the initial App Info design from the project's opening design discussions.
- **2026-12-25** — Added the principle that new protocols are judged by the need they serve, not by the absence of precedent. Clarified that a dedicated `app://` delivery protocol remains an open question worth exploring.
- **2026-12-25** — Noted games as a use case and requirement input for the future `app://` delivery-protocol discussion.
- **2026-12-25** — Split piece-level knowledge into [docs/](docs/README.md). Added AppProtocol research notes and the initial piece documents. Moved the detailed App Info specification to [docs/AppInfo.md](docs/AppInfo.md).
- **2026-12-25** — Renamed AppMarkup to AppLayout (ADR-012). `.apl` is unchanged; APL syntax and authoring model remain open.
- **2026-12-25** — Made APEX an open standard with independent AppBrowser implementations (ADR-013) and added the [standards](docs/standards.md) working draft.
- **2026-12-26** — Recorded resource governance as quotas and consent rather than capabilities (ADR-014) and added the [AppResources](docs/AppResources.md) working draft.
- **2026-12-27** — Settled app-owned menu placement: AppView renders them inside the app window under the app's name; the OS application menu remains host-level (ADR-015).
- **2026-12-30** — Settled the presentation-change boundary: app presentation belongs in APL/APF, and missing reusable primitives belong in the shared engine/renderers (ADR-016).
