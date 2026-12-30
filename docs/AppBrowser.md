# AppBrowser

**Status:** Seed  
**General record:** [ARCHITECTURE.md](../ARCHITECTURE.md) — ADR-002, ADR-008, ADR-009, ADR-011, ADR-015  
**Related:** [AppView](AppView.md) · [AppInfo](AppInfo.md) · [AppPackage](AppPackage.md) · [AppProtocol](AppProtocol.md) · [AppCapabilities](AppCapabilities.md)

## Purpose

AppBrowser is the single host application for APEX and the entry point to installed and remote apps. It owns the two product modes: **Navigator**, the home surface, and **App mode**, the chrome-less window that presents a running app. It resolves `app://` addresses, loads APX packages, manages installed and temporary apps, and shows the runtime-owned identity and permission UI.

## Host version

The current host is **AppBrowser 0.2.0**. The version is shown in the empty
window title (`AppBrowser 0.2.0`) and by `apex-appbrowser --version`; the
Android debug APK has `versionName 0.2.0`. The Home surface keeps a compact
header without a runtime-version subtitle or address-shorthand hints.

The macOS bundle's `CFBundleShortVersionString` and Android `versionName` must
match the workspace `Cargo.toml`; a version consistency test enforces the three sources.

![AppBrowser 0.2.0 home](images/appbrowser-0.2.0-home.png)

The Android home:

![AppBrowser 0.2.0 Android home](images/appbrowser-0.2.0-android-home.png)

Check the installed macOS copy from a shell:

```sh
~/Applications/AppBrowser.app/Contents/MacOS/apex-appbrowser --version
plutil -p ~/Applications/AppBrowser.app/Contents/Info.plist | grep CFBundleShortVersionString
```

**Opening Control Sheet v2 requires AppBrowser 0.2.0 or later.** AppBrowser
0.1.0 predates semantic token parsing. Rebuild and install the current bundle
with `./platforms/macos/build_appbrowser_macos.sh --install`.

## Accepted direction

### Two modes

- **Navigator** — launched with no app. Shows installed apps, bookmarked local and remote apps, recent apps, and a prominent app URL field. It is modeled on the browser's new-tab page and address bar, rebuilt as an app launcher.
- **App mode** — the chrome-less OS window hosting an app through AppView. No tabs, no address bar, no browser chrome. The app occupies the window, with the runtime-owned trust surface.

### Independent windows

- Every opened app has its own AppBrowser window. Opening another package from an app window creates a new window; it never navigates over the current app.
- Activating AppBrowser itself — from the Dock or Applications — opens a **new empty AppBrowser window** while existing app windows stay open.
- App windows do not provide browser-style Cmd+T or Cmd+N shortcuts. The apps are independent windows, not tabs.
- App-owned menus are rendered by AppView inside the app window and headed by the app's name. The OS application menu remains **AppBrowser** for host-level commands. See [ADR-015](../ARCHITECTURE.md#adr-015--app-owned-menus-are-appview-rendered-inside-the-window).

The first concrete local OS integration is the macOS prototype in [Prototype 3](prototype-3.md): `AppBrowser.app` registers `.apx` documents and the `app://` scheme. [Prototype 6](prototype-6.md) adds a prototype Navigator address bar and ordinary-HTTPS delivery: for now, typing an `app://host/path` address rewrites it to `https://host/path` for the request and says so in the UI. [Prototype 7](prototype-7.md) puts a host-owned Permission Request between loading and App mode: the manifest's requested capabilities appear as switches, and ToDo 2 receives its task store only when the `storage` switch is on. [Prototype 8](prototype-8.md) names that common stop App Review, adds manifest icons and `net.kuyawa.*` IDs, and adds per-user Install into `~/Applications/APEX/<app-id>/` with a Finder icon. [Prototype 9](prototype-9-android.md) adds a Kotlin/Compose Android AppBrowser with HTTPS fetch, App Review, responsive app rendering, and the same ToDo 2 storage gate. Opening another package from an app window opens another AppBrowser window; the current macOS cut uses one worker process per window. Signing/identity binding, the full capability catalogue, App Info, OS-level sandboxing, and Windows/Linux ports remain future work.

The term "headless AppBrowser" refers to App mode.

### How an app is opened

| Starting point | What happens |
|---|---|
| Installed `.apx` from an OS file association, shortcut, or tile | Opens directly into App mode. |
| An `app://` address entered in Navigator | AppBrowser resolves the package; App Info shows identity and permissions before opening; the app opens in App mode. |
| A bookmarked local or remote app | Same path as the equivalent URL or local package. |
| A temporary app the user chooses to install | The package is pinned locally and added to Navigator and OS surfaces. |

Navigator and OS entry points reach the same package model through the same loader.

Home has a minimum outer window size of **720×520** (720×488 inner, after
the macOS title bar). App windows are not held to that minimum: opening an app
sets the viewport back to that app's manifest size, and returning to Home
reapplies the Home minimum.

### Built-in app gallery

Home starts with an **APP GALLERY** grid of the finished apps in `apps/v2`. The
shared [`gallery/apps.json`](../gallery/apps.json) catalog lists each app's
name, id, version, remote URL, and 128px icon in `gallery/icons/`. The macOS
host embeds the catalog and icons and shows four columns; Android ships them as packaged assets and shows three columns.

Each gallery tile opens its `app://kuyawa.net/apex/<slug>.apx` URL through the
normal remote-address loader, so a first open passes through App Review.
**Install** saves a local APX (`~/Applications/APEX/<app-id>/` on macOS and
app-private `filesDir/installed-apps/<app-id>/app.apx` on Android); later
gallery taps prefer that installed local copy. Fresh installs from this flow
do not require the APX to be committed inside the host. **RECENT APPS** remains
a separate list for local files once there are any.

### Local opens and recent apps

#### Android

- The Home picker remains `ActivityResultContracts.OpenDocument()` with `*/*`
  as the fallback; its folder/ordering is owned by DocumentsUI and is
  deliberately unchanged.
- After a local APK reaches App Review **Open app**, the Android host keeps a
  recent-app entry: URI, app id/name/version, a copied icon, and timestamp.
  `takePersistableUriPermission` makes the SAF grant survive restarts.
- Home shows **RECENT APPS** as an app-icon gallery (three columns, newest
  first, max 6, one entry per app id), with **Clear** to drop entries and their
  persisted grants. The view is in `docs/images/android-home-recents-gallery.png`.
- Android now accepts an external **`VIEW`** intent for a `content://` APX URI
  with MIME **`application/apex`** (also the structured alias
  `application/apex+zip`). It uses the same size check, loader, and App Review;
  the OS/file manager supplies the read grant. This is the "Open with" path.
- Debug builds accept
  `--es net.kuyawa.apex.DEBUG_APX_PATH <app-files>/debug-open/<file>.apx`
  on the MainActivity intent. The path must resolve inside that debug folder
  and is rejected in release. It lets verification push one APX with `run-as`
  and open it without driving DocumentsUI; it still goes through App Review.

#### macOS

- Local opens still come from Finder, a file path argument, or an open event.
  After App Review **Open app**, the host records the local source path, app
  name/id/version, timestamp, and a cached icon.
- Recents persist at
  `~/Library/Application Support/APEX/recent-apps.json`; icons are copied to
  `~/Library/Application Support/APEX/recent-icons/`. Newest first, max 6, one
  entry per app id. Only local opens are recorded; remote-address history is
  not included.
- Home is 760×652 and shows the same centered **RECENT APPS** gallery as
  Android (three columns, name + version under each icon). Clicking a tile
  passes its source path through the normal APX loader and App Review;
  **Clear recent apps** removes the records and cached icons.
- Capture: `docs/images/appbrowser-0.2.0-macos-recents.png`.

### Desktop Escape and Android Back

App windows keep the script-level `back` action. On Android, the system Back
gesture/button runs it first and only leaves the app when the active scene did
not change. On macOS, pressing **Escape** runs the same `back` action for any
app that defines one. Gallery uses this to leave its preview scene; apps without
a `back` action ignore Escape.

### Remembered App Review

App Review remembers the user's choice per app only for the exact package they
approved. On **Open app**, the host stores the app id, manifest version, and a
SHA-256 fingerprint of the whole APX package (archive bytes, or all sorted files
of a source directory), plus every permission switch as approved or denied.
A later open of the same id with the same version and fingerprint opens the app
directly with those saved choices; it does not show App Review again. Denied
choices stay denied. A changed version, a changed checksum, or a new app id
shows App Review again. **Cancel** never records a choice.

- macOS: `~/Library/Application Support/APEX/permission-grants.json`
  (`APEX_PERMISSION_GRANTS` overrides the path for tests).
- Android: SharedPreferences file `apex.permission-grants`, keyed by app id.
- Delete the record (or the host's app data) to make that app ask again. There
  is no separate permission-management UI yet.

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
- The persistent ToDo currently stores its task list as host-owned JSON at
  `~/Library/Application Support/APEX/net.kuyawa.todo/tasks.json`. This is a
  host-side prototype store, now attached only after the Prototype 7 `storage`
  permission is granted. It is not yet identity-bound, sandboxed, or a storage
  contract; replace it with per-app storage and consent once AppCapabilities is
  built.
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
