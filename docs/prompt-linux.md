# Prompt for a Linux port agent

This file is a prompt for an AI coding agent. Fork
[kuyawa/apex](https://github.com/kuyawa/apex), create a branch such as
`port/linux`, and give the agent the text below. Start from a checkout you
control. Do not push to upstream `main`.

---

You are the coding agent for the **Linux port of APEX AppBrowser**. You are
working in the contributor's fork of `kuyawa/apex`. Your job is to deliver a
working Linux AppBrowser that agrees with the existing APEX prototype
behavior and passes the acceptance checks below.

**Rust is the recommended path** because the reference host and its parsers
already exist. The language is not a requirement: you may implement the Linux
AppBrowser in C#, Python, or anything else, or choose another Rust UI stack.
Play, experiment, and have fun. The deliverable is a browser that works; the
implementation is yours.

The starting point is upstream commit `9cd96f8` (2026-12-27). Read the current
checkout first; if `main` has moved, state the commit you actually started
from. The macOS build has the only completed OS integration. The existing
Linux/XDG branches in the code are unverified starting points if you adapt
the Rust host. A fresh implementation can live under, for example,
`ports/linux/` in the fork with its own build instructions and tests.

## First, read

Read these before editing:

- `README.md` and `ARCHITECTURE.md`
- `what-happens.md` — what an APX contains and how the host interprets it
- `docs/AppBrowser.md`, `docs/AppCapabilities.md`, `docs/AppInfo.md`
- `docs/AppPackage.md` and `docs/AppProtocol.md`
- `docs/prototype-3.md`, `docs/prototype-6.md`, `docs/prototype-7.md`,
  and `docs/prototype-8.md`

Inspect the code boundaries in `Cargo.toml`, `platforms/macos/src/main.rs`, `platforms/macos/src/macos.rs`,
`crates/apex-core/src/install.rs`, `crates/apex-core/src/todo_store.rs`, `crates/apex-core/src/apx.rs`, `crates/apex-core/src/remote_app.rs`,
`crates/apex-core/src/capabilities.rs`, `crates/apex-core/src/view.rs`, and `crates/apex-core/tests/`. `platforms/macos/src/macos.rs` is a
reference for the behaviour the host needs, not a file to port line by line.

## Mission

Get the app working end-to-end on Linux:

- Deliver a buildable, runnable Linux implementation with documented
  prerequisites and a build command.
- Load the same APX packages unmodified.
- Open the Navigator, load local and remote APX apps, show App Review, grant
  or deny Storage, run the app, and install it for the current user.
- Integrate with the Linux desktop enough to open `.apx` files and `app://`
  URLs from the file manager, browser, or `xdg-open`.
- Keep the same APX packages, IDs, layouts, permissions, and security gates as
  the macOS host.

The prototype is not signed or sandboxed. Do not present it as more secure than
it is.

## Non-negotiables

- Do not change the APX format, the `app://`/`https://` alias, `net.kuyawa.*`
  app IDs, permission names, permission defaults, or App Review security
  decisions just to make Linux easier.
- Do not bypass App Review. Do not attach the ToDo 2 store unless the
  `storage` switch is granted. With no grant, ToDo 2 must open without reading
  or writing its JSON store.
- Do not reintroduce the removed “Loaded from …” toast or add a keyboard
  shortcut for Install. Install remains a host button in App Review.
- Do not add signing, telemetry, automatic updates, new capabilities, or a new
  app-distribution protocol. Those are separate work.
- You choose the language, UI toolkit, and process model. The host must still
  interpret APL/APF/APS from the APX rather than require apps to ship native
  executables. A WebView or other rendering layer is fine if the documented
  app behavior, layout, and security rules are preserved. If the docs are
  ambiguous about observable behavior, ask the contributor.
- Do not break macOS. If you adapt the Rust host, avoid touching
  `platforms/macos/src/macos.rs`; keep shared behavior intact and say that you could not run
  macOS tests. A separate implementation in another language must leave the
  reference host alone.
- Do not weaken safety checks. Keep package-path validation, HTTPS-only remote
  fetches, size/time limits, manifest validation, and safe install paths.
- Do not delete, skip, or weaken existing tests if you reuse the Rust host.
  Any implementation needs honest, runnable tests for its platform-specific
  behavior and the acceptance checks below.
- Keep the branch focused. If you adapt the Rust host, prefer small reviewable
  changes; a new language implementation may be a self-contained directory.
- Do not use `sudo` or write under `/usr`, `/opt`, or system-wide XDG paths.
  The prototype is per-user.

## Suggested work order

1. **Baseline audit.** On Linux, record the distro, desktop/session type (X11
   or Wayland), your language/toolchain version, and the starting commit. If
   you are adapting the Rust host, record `rustc --version` and
   `cargo --version`, run `cargo build --release`, `cargo test`, and
   `cargo clippy --all-targets -- -D warnings`, and report failures before
   fixing them. If you are writing a new implementation, record its toolchain
   and establish equivalent build and test commands. Identify every OS
   assumption with searches for `cfg`, `macos`, `HOME`, `APPDATA`,
   `LOCALAPPDATA`, `XDG_DATA_HOME`, and `/Applications`. Send the contributor
   a short plan and the risky assumptions.
2. **Build and launch.** Get your implementation to start on a real Linux
   desktop. Open `apps/v2/hello/hello.apx` by path and reach App Review. If you
   adapt the Rust host, `cargo run --release -- apps/v2/hello/hello.apx` is the
   baseline command. Record any required development packages
   (X11/Wayland, xkbcommon, graphics/Vulkan or GL libraries) for the distro
   you actually tested. A headless or WSL build does not prove the UI works.
3. **Paths and data.** Follow the XDG base-directory rules:
   `$XDG_DATA_HOME` if set, otherwise `$HOME/.local/share`. Check the existing
   code: app data goes to `<XDG_DATA_HOME>/APEX/<app-id>/tasks.json`, but the
   install root currently ignores `XDG_DATA_HOME` and uses
   `$HOME/.local/share/APEX/Applications`. Correct that if appropriate, while
   keeping `APEX_INSTALL_ROOT` and `APEX_TODO_STORE` as test overrides in the
   Rust host.
   Verify `file:///home/...` URLs, paths with spaces, and symlinked paths.
4. **Desktop integration.** Add user-scoped, reversible registration:
   - a `.desktop` entry under `$XDG_DATA_HOME/applications/` that can launch
     the browser and handle the `app://` URL scheme, including
     `MimeType=x-scheme-handler/app;` and the right URI argument in `Exec`;
   - a MIME package under `$XDG_DATA_HOME/mime/packages/` for the `.apx`
     extension (for example `application/x-apex`) and a matching desktop
     `MimeType`, with `%u`/URI handling tested per the desktop specification;
   - an icon from the AppBrowser source `docs/images/appicon2.jpg` (or its
     derived `platforms/macos/packaging/AppIcon.png`), generating the sizes and paths
     the desktop environment expects;
   - document the `update-mime-database`, `update-desktop-database`, and
     `xdg-mime`/`gio mime` steps you tested. Never require root.
   Check that a file or URL launched while AppBrowser is already open gets its
   own window/process rather than replacing the current app.
5. **Icons and install.** The application and its desktop entry should use the
   AppBrowser icon derived from `docs/images/appicon2.jpg`. App-specific icons
   from the manifest must appear
   in App Review. For installed APEX apps, use the manifest PNG for a
   per-app desktop entry where possible; do not rely on GNOME-only
   folder-metadata tricks as the general solution. Do not add a shell
   extension.
6. **Verify, document, and prepare a PR.** Add a short Linux port document
   with prerequisites, desktop registration/unregistration steps, what was
   tested on which distro and session type, and known gaps. Do not claim
   untested features.

## Linux acceptance tests

Run these on a real Linux desktop and report what actually passed:

- The build and test commands for your implementation succeed. If you adapt
  the Rust host, also run `cargo fmt --check`, `cargo test`,
  `cargo clippy --all-targets -- -D warnings`, and `cargo build --release`.
- Open `apps/v2/hello/hello.apx` by path: App Review shows the Hello icon,
  `net.kuyawa.hello`, no permissions, and Install/Open/Cancel.
- Open Counter and interact with its buttons. Open ToDo/ToDo 2.
- With no arguments, open Navigator, type `kuyawa.net/apex/todo2`, and confirm
  the expanded address, HTTPS fetch, App Review, and Storage switch.
- Set `APEX_TODO_STORE` to a temporary file. With Storage OFF, add tasks and
  reopen: the file is not written. With Storage ON, tasks load and save.
- Install a remote app: the APX, `install.json`, and `icon.png` appear under
  the per-user install root; reopening the URL shows Installed. Launch the
  installed `.apx` directly.
- After explicit registration: open an `.apx` from the file manager, and open
  `app://kuyawa.net/apex/todo.apx` from a browser or `xdg-open`. Confirm both
  reach App Review. Check again after closing and reopening the app.
- Confirm clipboard copy/paste, address shorthand, error notices, and
  Cancel-from-App-Review still behave as on macOS.
- Note which areas are Wayland-specific, X11-specific, or tested on only one
  of them.

## Report back

Commit on your fork. In the pull request, include the starting commit, distro
and desktop/session version, exact commands run, screenshots or paths for the
UI checks, installed paths, what is still broken, and any shared-code changes
that need a macOS check. Choose whatever language and libraries make you
productive; document them and their install prerequisites. Stop and ask the
contributor before changing security policy, introducing a privileged
operation, or doing a broad refactor of the shared reference host.
