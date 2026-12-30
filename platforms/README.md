# APEX AppBrowser platforms

Each directory under `platforms/` is a complete AppBrowser host for one
operating system. Shared language, package, runtime, and AppView code lives in
[`../crates/apex-core/`](../crates/apex-core/) and is not copied into a
platform directory.

| Platform | Status | Implementation | Build / test | Artifact |
|---|---|---|---|---|
| [macOS](macos/README.md) | Active | Rust eframe host + Swift bundle launcher | `./platforms/macos/build_appbrowser_macos.sh`; `cargo test --workspace` | `target/macos/AppBrowser.app` |
| [Android](android/README.md) | Active | Kotlin + Jetpack Compose (Gradle) | `cd platforms/android && ./gradlew testDebugUnitTest assembleDebug` | `platforms/android/app/build/outputs/apk/debug/app-debug.apk` |
| [Windows](windows/README.md) | Planned | — | — | — |
| [Linux](linux/README.md) | Planned | — | — | — |
| [iOS](ios/README.md) | Planned | — | — | — |
| [Harmony](harmony/README.md) | Planned | — | — | — |
| [Amiga](amiga/README.md) | Planned | — | — | — |

Each platform directory owns its build files, entry point, native OS
integration, packaging, and build/test instructions. APEX apps, the shared
gallery, design data, docs, and shared tooling stay outside `platforms/` at the
repository root.

When adding a host:

1. Create `platforms/<os>/README.md` with status, implementation, build, run,
   test, artifact, and known gaps; add it to the table above.
2. Keep shared APEX semantics out of the platform directory. Use the shared
   Rust crate when applicable, or implement the shared APL/APF/APS/APX contract
   in that host's language.
3. Keep platform-specific assets and scripts beside the host.
4. Run the host tests and verify at least one shared APX package before changing
   the status from Planned to Active.
