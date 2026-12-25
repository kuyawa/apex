# AppBrowser

**Status:** Seed  
**General record:** [ARCHITECTURE.md](../ARCHITECTURE.md) — ADR-002, ADR-008, ADR-009, ADR-011  
**Related:** [AppView](AppView.md) · [AppInfo](AppInfo.md) · [AppPackage](AppPackage.md) · [AppProtocol](AppProtocol.md) · [AppCapabilities](AppCapabilities.md)

## Purpose

AppBrowser is the single host application for APEX and the entry point to installed and remote apps. It owns the two product modes: **Navigator**, the home surface, and **App mode**, the chrome-less window that presents a running app. It resolves `app://` addresses, loads APX packages, manages installed and temporary apps, and shows the runtime-owned identity and permission UI.

## Accepted direction

### Two modes

- **Navigator** — launched with no app. Shows installed apps, bookmarked local and remote apps, recent apps, and a prominent app URL field. It is modeled on the browser's new-tab page and address bar, rebuilt as an app launcher.
- **App mode** — the chrome-less OS window hosting an app through AppView. No tabs, no address bar, no browser chrome. The app occupies the window, with the runtime-owned trust surface.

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

- Navigator's exact layout and organization of installed, bookmarked, and recent apps.
- Whether Navigator itself is built with AppView as a trusted, built-in APEX interface.
- Window policy per platform: whether Navigator stays behind, opens a separate app window, or becomes the app window.
- How local `.apx` files and the `app://` scheme are registered with each operating system.
- Multi-window and multi-instance behavior.
- The details of temporary recents and install promotion UX.

## Open questions

- What information and actions belong in the Navigator's pre-open card beyond what [AppInfo](AppInfo.md) specifies?
- How does the user manage multiple running apps and windows on each platform?
- What OS integrations are required first: file association, shortcuts/tiles, notifications, protocol handling, recent apps?
- How are app updates surfaced and applied from the user's point of view?
- Where does the trust chip live on platforms whose window chrome is limited?
