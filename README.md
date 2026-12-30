# APEX — Universal App Platform

> Architecture decisions: [ARCHITECTURE.md](ARCHITECTURE.md) · Piece documentation: [docs/](docs/README.md) · Standards: [docs/standards.md](docs/standards.md) · Resource policy: [docs/AppResources.md](docs/AppResources.md) · Prototypes: [0](docs/prototype-0.md) · [1](docs/prototype-1.md) · [2](docs/prototype-2.md) · [3](docs/prototype-3.md) · [4](docs/prototype-4.md) · [5](docs/prototype-5.md) · [6](docs/prototype-6.md) · [7](docs/prototype-7.md) · [8](docs/prototype-8.md) · [9](docs/prototype-9-android.md)

![Hello — APEX](docs/images/hello.png)

### The problem

Software delivery split into two models.

The **web** solved reach: one runtime on every machine, uniform rendering, an address for every thing, instant access, and a sandbox. But its substrate is the document, so apps inherit the wrong defaults — document-wide selection, page navigation, low-level DOM events, document styling, tab lifecycle, and permissions built around websites.

**Native platforms** solve app behavior: focus scopes, commands, menus, windows, selection, lifecycle. But they are fragmented, platform-specific, installation-heavy, and lack the web’s universal addressing and delivery.

PWAs and Electron try to join the two, but they keep the document underneath. Every app ends up rebuilding or working around the same basics. APEX starts from the other direction: **an app-native runtime that keeps everything the web proved about delivery and uniformity.**

### The thesis

A browser owns document rendering so every site gets the same engine and the same controls. APEX owns **app rendering and app behavior** the same way.

- The runtime owns rendering, focus, selection, commands, input, and control behavior — once, for every OS and every app.
- Apps are declarative scenes, styles, logic, and modules, not pages and DOM trees.
- Appearance is uniform because APEX draws it, like the browser does — not because it borrows each OS’s widget toolkit.
- Apps are signed packages with identity and declared capabilities, reachable through a URL like `app://todo.apx`.
- Packages load like the web: the landing view appears first, the rest arrives as modules on demand. Local installation is the same package, pinned for offline use.

**Web-like delivery. App-native behavior. Uniform everywhere. Explicit permissions.**

### The pieces

| Piece | What it is | Why it exists |
|---|---|---|
| **[AppBrowser](docs/AppBrowser.md)** | The host container and entry point: resolves `app://` addresses, shows identity and permissions, loads packages, manages local copies. | A single front door for remote and local apps, equivalent to the browser. |
| **[AppView](docs/AppView.md)** | The app engine and control system: scenes, windows, controls, focus, selection, actions, events, rendering, text, accessibility. | This is where “app instead of document” becomes real. It supplies the behavior apps currently reimplement. |
| **[AppLayout — APL](docs/AppLayout.md)** | Scene and control layout structure. | UI is described as app structure, not parsed as a document. |
| **[AppFormat — APF](docs/AppFormat.md)** | Themes, states, design tokens, appearance. | Uniform, themeable presentation separated from behavior. |
| **[AppScript — APS](docs/AppScript.md)** | State, logic, and handlers for actions. | App code expresses intent, not DOM manipulation or document-event plumbing. |
| **[AppModule — APM](docs/AppModules.md)** | A loading and composition unit in the app’s module graph. | Lets the landing view be small and live, with features loaded as needed. |
| **[APX](docs/AppPackage.md)** | The app package: manifest, identity, permissions, entry point, module graph, signature. | One installable, addressable, verifiable unit representing the whole app. |
| **[Capability layer](docs/AppCapabilities.md)** | The runtime broker for files, network, devices, clipboard, notifications, and OS integration. | Every capability is granted to the app and enforced by the runtime, not assumed. |

### How it fits together

Point AppBrowser at `app://todo.apx`. It reads the APX manifest, shows who made it and what it may access, then loads the entry module. AppView draws the landing view — a real, usable app shell, not a loading screen. Actions run through the runtime. Feature modules arrive when opened or when the runtime anticipates them. Local installation pins the same package; the same address works offline.

### What APEX changes in daily behavior

- **Focus and commands are runtime-owned.** Select All affects the focused control. A menu item, toolbar button, and shortcut are presentations of one Action.
- **The address names the app.** In-app screens are navigation inside the app, not browser history. Deep links exist when the app chooses to expose them.
- **Controls are semantic.** Lists, text fields, buttons, tables, and panes have built-in behavior and emit meaningful events, not box-and-click raw material.
- **Apps restore scenes and state**, not pages and scroll positions.
- **The first screen is the app**, with the rest streaming in behind it.
- **Permissions belong to the app package**, shown before opening and enforced across all its modules.

### What needs to be built

1. **The runtime contract.** The app model: focus, selection, actions, control behavior, lifecycle, capabilities. This is the foundation everything else targets.
2. **The reference runtime.** AppView rendering and core controls, AppBrowser’s package loader, and a minimal implementation of APL, APF, and APS.
3. **The delivery system.** APX resolution and signing, the APM load graph, streaming, caching, installation, permissions, and updates.
4. **Platform completeness.** Text input, IME, accessibility, menus, clipboard, drag and drop, files, windows, and developer tools — the browser-level engineering that makes the engine trustworthy.
5. **The proof.** One or two reference apps that show the difference immediately, then more operating systems, a wider control library, the SDK, and eventually embeddable AppView.

The first milestone is simple to state: **an app opens from `app://`, shows its permissions, presents a usable landing view, and behaves like an app — with a feature module arriving on demand.** Everything APEX becomes grows from that loop.

### Why it is worth doing

Users get web-like reach with native app behavior and clearer trust. Developers get one app model across systems and stop rebuilding menus, focus, shortcuts, selection, and lifecycle plumbing. The platform gets a single, portable package and runtime built specifically for apps — not a document engine asked to pretend.

That is the overview: **keep the browser’s formula, replace its substrate, and make the runtime’s defaults the behavior apps have always had to build for themselves.**

## Try AppBrowser

GitHub holds the source, not prebuilt binaries. Build the current AppBrowser 0.2.0
locally with the commands below.

Platform hosts live in [platforms/](platforms/README.md). macOS and Android are
active; Windows, Linux, iOS, Harmony, and Amiga are planned. Shared APEX
runtime and AppView code is in [crates/apex-core/](crates/apex-core/).

### macOS

Requirements: macOS, a Rust toolchain (`cargo`), and the Xcode command-line
tools (`xcrun`, `swiftc`).

```sh
git clone https://github.com/kuyawa/apex.git
cd apex
./platforms/macos/build_appbrowser_macos.sh --install
open -a "$HOME/Applications/AppBrowser.app"
```

`--install` puts the app in `~/Applications/AppBrowser.app` and registers it for
`.apx` documents and `app://` URLs. Without it, the built app is at
`target/macos/AppBrowser.app`. The bundle is ad-hoc signed for local use only;
it is not notarized and is not a distribution package.

To open a bundled sample app directly:

```sh
open -a "$HOME/Applications/AppBrowser.app" "$PWD/apps/v2/tetris/tetris.apx"
```

The App Review sheet shows the package source and requested permissions before
**Open app**.

### Android

Requirements: JDK 17 and the Android SDK (platform 35). Set `ANDROID_HOME` to
your SDK location, then:

```sh
cd platforms/android
./gradlew testDebugUnitTest
./gradlew assembleDebug
adb install -r app/build/outputs/apk/debug/app-debug.apk
```

The APK is a debug-signed development build. After installing, use AppBrowser's
home screen to open an `.apx` from the repository's `apps/v2/` folder (or an
address). No platform signing credentials are required for either development
build.
