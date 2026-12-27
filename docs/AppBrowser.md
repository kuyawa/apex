# AppBrowser

**Status:** Seed  
**General record:** [ARCHITECTURE.md](../ARCHITECTURE.md) — ADR-002, ADR-008, ADR-009, ADR-011, ADR-015  
**Related:** [AppView](AppView.md) · [AppInfo](AppInfo.md) · [AppPackage](AppPackage.md) · [AppProtocol](AppProtocol.md) · [AppCapabilities](AppCapabilities.md)

## Purpose

AppBrowser is the single host application for APEX and the entry point to installed and remote apps. It owns the two product modes: **Navigator**, the home surface, and **App mode**, the chrome-less window that presents a running app. It resolves `app://` addresses, loads APX packages, manages installed and temporary apps, and shows the runtime-owned identity and permission UI.

## Accepted direction

### Two modes

- **Navigator** — launched with no app. Shows installed apps, bookmarked local and remote apps, recent apps, and a prominent app URL field. It is modeled on the browser's new-tab page and address bar, rebuilt as an app launcher.
- **App mode** — the chrome-less OS window hosting an app through AppView. No tabs, no address bar, no browser chrome. The app occupies the window, with the runtime-owned trust surface.

### Independent windows

- Every opened app has its own AppBrowser window. Opening another package from an app window creates a new window; it never navigates over the current app.
- Activating AppBrowser itself — from the Dock or Applications — opens a **new empty AppBrowser window** while existing app windows stay open.
- App windows do not provide browser-style Cmd+T or Cmd+N shortcuts. The apps are independent windows, not tabs.
- App-owned menus are rendered by AppView inside the app window and headed by the app's name. The OS application menu remains **AppBrowser** for host-level commands. See [ADR-015](../ARCHITECTURE.md#adr-015--app-owned-menus-are-appview-rendered-inside-the-window).

The first concrete local OS integration is the macOS prototype in [Prototype 3](prototype-3.md): `AppBrowser.app` registers `.apx` documents and the `app://` scheme, launches a local package directly in App mode, and accepts `app://` into a local-only notice. Opening another package from an app window opens another AppBrowser window; the current macOS cut uses one worker process per window. Navigator, remote delivery, permissions, and other operating systems remain future work.

The term "headless AppBrowser" refers to App mode.

### How an app is opened

| Starting point | What happens |
|---|---|
| Installed `.apx` from an OS file association, shortcut, or tile | Opens directly into App mode. |
| An `app://` address entered in Navigator | AppBrowser resolves the package; App Info shows identity and permissions before opening; the app opens in App mode. |
| A bookmarked local or remote app | Same path as the equivalent URL or local package. |
| A temporary app the user chooses to install | The package is pinned locally and added to Navigator and OS surfaces. |

Navigator and OS entry points reach the same package model through the same loader.

### Open, install, discard

- A remote app can be **opened temporarily** without being installed. Temporary runs use a temporary package cache, a temporary data store, and session-scoped permissions, and are visibly temporary.
- **Install** pins the APX locally, adds the app to Navigator and OS surfaces, enables offline launch, and gives it persistent storage and persistent grants subject to user consent.
- **Discard** removes the temporary package and its data; only optional recents metadata may remain.

### Trust UI

Before opening, Navigator shows the pre-open identity and permission card. In App mode, a runtime-owned trust chip is always available and opens App Info. App content cannot draw, cover, or imitate this UI. See [AppInfo](AppInfo.md).

## Working notes — not settled

- Host-level view zoom (Cmd +/−/0 on macOS, Ctrl on other desktop keyboards)
  currently comes from egui's default keyboard zoom, not AppBrowser code. It is
  per-window for the life of the window. Treat it as a prototype placeholder
  and a likely AppBrowser command: AppView should apply the scale, and a future
  backend must not silently drop it.
- Navigator's exact layout and organization of installed, bookmarked, and recent apps.
- Whether Navigator itself is built with AppView as a trusted, built-in APEX interface.
- Window policy per platform: whether Navigator stays behind, opens a separate app window, or becomes the app window.
- How local `.apx` files and the `app://` scheme are registered with each operating system.
- Window grouping, restoration, and the process/session architecture beyond independent windows.
- The details of temporary recents and install promotion UX.

## Open questions

- What information and actions belong in the Navigator's pre-open card beyond what [AppInfo](AppInfo.md) specifies?
- How does the user manage multiple running apps and windows on each platform?
- What OS integrations are required first: file association, shortcuts/tiles, notifications, protocol handling, recent apps?
- How are app updates surfaced and applied from the user's point of view?
- Where does the trust chip live on platforms whose window chrome is limited?
