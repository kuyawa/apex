# macOS AppBrowser

**Status:** Active

The macOS host is the Rust `apex-appbrowser` binary in this directory. It uses
eframe for the window and the shared AppView, and a small Swift launcher for
the app bundle.

- `src/main.rs` — host entry point, window lifecycle, local app flows
- `src/macos.rs` — AppKit/Launch Services integration
- `packaging/` — Info.plist, app icon, and Swift launcher
- `build_appbrowser_macos.sh` — builds and optionally installs the app bundle

Shared APEX semantics and the AppView layer live in
[`../../crates/apex-core/`](../../crates/apex-core/), not in this directory.

From the repository root:

```sh
./platforms/macos/build_appbrowser_macos.sh --install
cargo test --workspace
```

Without `--install`, the built bundle is at `target/macos/AppBrowser.app`.
The bundle is ad-hoc signed for local use only.
