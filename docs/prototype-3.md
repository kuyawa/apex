# Prototype 3 — AppBrowser.app and macOS local integration

**Status:** Prototype implementation — local macOS packaging; not an APEX standard  
**Recorded:** 2026-12-27  
**Implementation:** shared core and macOS host, `platforms/macos/packaging/`, `platforms/macos/build_appbrowser_macos.sh`<br>
**Related:** [Prototype 2](prototype-2.md) · [AppBrowser](AppBrowser.md) · [AppPackage](AppPackage.md) · [ARCHITECTURE.md](../ARCHITECTURE.md)

**Next:** [Prototype 4 — Checklist and a full ToDo app](prototype-4.md)

## Goal

Make AppBrowser a real macOS application: launch it from Finder or an icon, double-click a local `.apx` to open it in App mode, and register the `app://` scheme. This is **local only** — no remote loading, Navigator, permissions, or App Info.

![AppBrowser home window, launched with no document](images/prototype-3-home.png)

The registered `app://` scheme is accepted and explained, but not yet fetched:

![AppBrowser showing the local-only app:// notice](images/prototype-3-app-url.png)

After double-clicking `apps/v2/todo/todo.apx` in Finder:

![ToDo opened directly from a .apx file association](images/prototype-3-todo.png)

## What works

- `AppBrowser.app` is a standard macOS application bundle with an icon and `Info.plist`.
- Launching it with no input opens the AppBrowser home window.
- Finder shows `.apx` files as **APEX App Package** documents. Double-clicking one starts or reuses AppBrowser and opens the package in App mode.
- The bundle declares `app` as a URL scheme. `open 'app://…'` launches AppBrowser (or reaches the running instance) and displays a clearly labeled local-only notice; it does not fetch anything.
- Existing command-line use still works: `cargo run -- apps/v2/todo/todo.apx`, or the built executable with a path / `file://` URL.
- Opening another local `.apx` while an app window is active opens it in a **new AppBrowser window**. The original window and its state stay intact. If the current window is the AppBrowser home, it is used for the first app instead.
- Activating AppBrowser from the Dock or Applications while app windows are open creates a **new empty AppBrowser window**. Existing app windows are not raised or replaced.
- App windows are independent: there are no Cmd+T / Cmd+N shortcuts inside them. Creating a window is an AppBrowser/Dock/Applications action, not an app command.
- The macOS app menu stays **AppBrowser** rather than changing to the current app's window title.

Hello and Counter after opening them one after the other:

![Hello and Counter in two separate AppBrowser windows](images/prototype-3-multi-window.png)

## Bundle

The offline build/install helper is:

```sh
./platforms/macos/build_appbrowser_macos.sh --install
```

It:

1. runs `cargo build --release --locked`;
2. compiles the small Swift bootstrap in `platforms/macos/packaging/AppBrowserLauncher.swift`;
3. assembles `target/macos/AppBrowser.app` with the Rust worker, launcher, `Info.plist`, and `AppIcon.icns`;
4. ad-hoc signs and verifies the bundle;
5. copies it to `~/Applications/AppBrowser.app` when `--install` is used; and
6. registers that installed copy with Launch Services.

Without `--install` it builds `target/macos/AppBrowser.app` and registers that copy instead.

The build is **ad hoc signed for local use**. It is not a Developer ID build, not notarized, and not a distribution package.

### Info.plist declarations

| Key | Value |
|---|---|
| Bundle identifier | `dev.apex.appbrowser` |
| Bundle executable | `AppBrowserLauncher` |
| Worker executable | `apex-appbrowser` in `Contents/MacOS/` |
| Document UTI | `dev.apex.apx` (conforms to `public.data`, `public.archive`) |
| Document extension | `apx` |
| Document role / rank | Viewer / Owner |
| Document icon | `AppIcon` |
| URL scheme | `app` |
| Minimum macOS | 13.0 |

The bundle also contains `Contents/Resources/AppIcon.icns`, derived from the source artwork
[appicon2.jpg](images/appicon2.jpg) via the checked-in `platforms/macos/packaging/AppIcon.png`. The
blue rounded-square A is the current AppBrowser identity; the earlier placeholder icons
were discarded.

The Rust host also sets `ViewportBuilder::with_icon(IconData::default())` at startup.
This disables eframe 0.38.1's runtime application-icon override, which otherwise
installs its default egui icon: Finder and the Dock show the bundle icon, but Cmd+Tab
keeps showing the old one. Passing the raw PNG directly also looks wrong in Cmd+Tab —
macOS draws it without the padding and mask it applies to the bundle icon. Letting
AppKit render `AppIcon.icns` keeps Dock and the task switcher consistent.

## How the launch events reach Rust

macOS does not hand a double-clicked document to an app as a normal command-line argument. It sends AppKit `application:openURLs:` events. Custom URL schemes arrive as the `GURL` Apple Event.

Two issues had to be handled for this prototype:

1. **winit owns the NSApplication delegate.** Replacing the delegate breaks winit's event dispatch. AppBrowser therefore adds an `application:openURLs:` method to winit's existing delegate class at runtime (`class_addMethod`). The method only enqueues URL strings; the eframe app polls the queue on the main thread and performs the load.
2. **A cold-launch open event arrives before eframe's app creator runs.** The bundle's executable is therefore a small Swift `AppBrowserLauncher` bootstrap. It catches the initial open URLs, waits briefly (currently 0.25 s) for all URLs in the launch, spawns the Rust worker with the first captured URL as a normal argument, and exits. The Rust app then starts in App mode directly.

For the already-running app, `application:openURLs:` handles document opens. The `app://` URL path is captured by an `NSAppleEventManager` handler for `GURL`/`GURL`, because AppKit's default GURL handler did not reliably reach the dynamically added delegate method.

App activation from the Dock or Applications comes through AppKit's `applicationShouldHandleReopen:hasVisibleWindows:`. AppBrowser adds that method to the winit delegate as well. It enqueues a reopen request and returns `false` to suppress AppKit's default raise behavior; the UI loop then spawns a no-argument worker for a new empty AppBrowser window. Existing app windows are never selected or replaced.

This is prototype glue around the current eframe/winit hosting. When AppBrowser owns its event loop or uses a more capable macOS shell, the bootstrap and runtime method additions should be replaced by an explicit integration layer.

## Verified in the real application

- `NSWorkspace.urlForApplication(toOpen:)` resolves both the `dev.apex.apx` UTI and `app://todo.apx` to `~/Applications/AppBrowser.app`.
- Cold `open -g apps/v2/todo/todo.apx`: the launcher started the worker with the file URL and the **ToDo — APEX** window opened directly.
- Hot `open apps/v2/counter/counter.apx` after `open apps/v2/hello/hello.apx`: Hello stayed in its own window and Counter opened in a second AppBrowser window at 520 × 432. The new Counter worker was frontmost.
- While ToDo held the task `Keep me`, opening Counter through the file association created a second window and left `Keep me` in the ToDo window.
- Cold and hot `open -g 'app://todo.apx'` / `app://example.com/todo.apx`: the AppBrowser home shows the local-only notice with the received URL.
- Launching the bundle directly (no input): the AppBrowser home window opens.
- Revealing `todo.apx` in Finder and double-clicking its file icon: ToDo opened in the installed AppBrowser.
- Activating AppBrowser while its windows are open (verified with an isolated bundle copy so the live test windows were not disturbed): each activation adds a new empty Home window. With ToDo loaded in that copy, activation left ToDo intact and opened an additional empty window. The installed app's two live windows were untouched.

The final check set is: 17 tests pass, `cargo clippy --all-targets -- -D warnings` is clean, and `cargo fmt --check` is clean. The prototype apps and their previews remain the same under App mode.

## Known limitations and next steps

- Multi-window in this prototype means **one AppBrowser worker process per window**. Each window has its own runtime, event handler, menu, and state. There is no central window manager or shared session; true single-process multi-window remains future work. An open request that reaches a Home window still uses that window.
- Multi-file launch: the bootstrap currently passes only the first URL from a launch; later URLs can be opened again from Finder.
- Opening an `app://` URL while an app window is active creates a new AppBrowser home/notice window; it also leaves the active app window untouched.
- `app://` is registered but not resolved or fetched. Remote apps, Navigator, App Info, permissions, signing, installation, and updates remain unimplemented.
- The AppBrowser home is a minimal host surface drawn with the temporary egui backend, not Navigator and not built from APL.
- The 0.25 s bootstrap wait adds a small cold-launch delay. It exists only to collect all initial open URLs.
- Ad hoc signature and Launch Services registration are local-machine convenience. Distribution needs Developer ID signing/notarization and proper packaging decisions.
- No app-level persistence; each window's state lives only while that window lives and resets on relaunch.
- A future native/own event-loop implementation should remove the Swift bootstrap and runtime Objective-C method addition.

No new architecture decision is implied: this is the first concrete implementation of the OS file-association and scheme-registration paths already described as intended behavior.
