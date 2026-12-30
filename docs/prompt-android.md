# Prompt for an Android port agent

This file is the brief for the Android AppBrowser implementation. It is also a
prompt a contributor can give an AI coding agent. Fork
[kuyawa/apex](https://github.com/kuyawa/apex) and use a branch such as
`port/android`; do not push to upstream `main`.

The reference Android implementation lives in `platforms/android/`; its verified results
are recorded in [Prototype 9](prototype-9-android.md).

---

You are building **APEX AppBrowser for Android**, a native Android port of the
existing APEX prototype. The current reference host is the macOS Rust/egui
build. Rust can target Android, but this repository's eframe/egui host has no
Android entry point and there is no NDK in the target environment. **Kotlin
with Jetpack Compose is the chosen, recommended path for this port** because
the Android UI, networking, file picker, and lifecycle are first-class there.
Other languages and UI stacks are welcome if they satisfy the same contracts.

## Context to read first

Read `README.md`, `ARCHITECTURE.md`, and `what-happens.md`, then:

- `docs/AppBrowser.md`, `docs/AppCapabilities.md`, `docs/AppInfo.md`
- `docs/AppPackage.md`, `docs/AppProtocol.md`
- `docs/prototype-3.md` (OS entry points and app window behavior)
- `docs/prototype-6.md` (address bar and HTTPS delivery)
- `docs/prototype-7.md` (App Review and storage gate)
- `docs/prototype-8.md` (App Review naming, icons, install)

Read the existing Rust code for semantics, especially `crates/apex-core/src/apx.rs`,
`crates/apex-core/src/manifest.rs`, `crates/apex-core/src/apl.rs`, `crates/apex-core/src/apf.rs`, `crates/apex-core/src/script.rs`,
`crates/apex-core/src/capabilities.rs`, `crates/apex-core/src/remote_app.rs`, `crates/apex-core/src/todo_store.rs`,
`crates/apex-core/src/install.rs`, and the four apps under `apps/<name>/source/`.

## Mission

Deliver a native Android AppBrowser that can be installed on a real Android
phone and can fetch and run the existing APX apps from kuyawa.net:

- Navigator with a responsive address field and Go action.
- HTTPS fetch of `.apx` packages, `app://` alias display, address shorthand.
- App Review with app name, ID, version, source, icon, requested permissions,
  and per-permission switches.
- The same interpretative runtime: an APX is a ZIP containing `manifest.json`,
  `layout.apl`, `format.apf`, optional `script.aps`, and optional icon/source
  data. It is **not** a native executable.
- The four current apps work with the same functionality: Hello, Counter,
  ToDo, and ToDo 2 (with the Storage permission gate and local persistence).
- The UI is readable and usable in phone portrait and landscape; no hard-coded
  desktop pixel width, clipped controls, or off-screen essential actions.

Test device in this session: a connected Android 11 (API 30) arm64 phone at
1080×2400, density 440 (about 393×873 dp). The build uses Android SDK 35,
build-tools 35.0.0 and Gradle 8.9. Target Android 11+.

## Implementation freedom

Kotlin + Jetpack Compose is recommended and is what the reference Android
implementation uses. You may choose another Android language or UI toolkit if
the acceptance behavior still matches. Do not turn `.apx` into Android native
code; the host interprets the package. Do not change the APX format, `app://`
alias, `net.kuyawa.*` IDs, permission names/defaults, or the App Review/Storage
rules to make Android easier.

The macOS host must keep working. A new Android directory must not require
changing macOS code. Suggested location: `platforms/android/` (Gradle project, app module
and tests), with all build outputs ignored by git.

## Android constraints and details

- Declare only the capabilities the host itself needs: currently Internet for
  HTTPS. Do not request storage, camera, microphone, contacts, or accessibility
  permissions. App permission grants are runtime-owned APEX permissions, not
  Android manifest grants.
- Remote fetch uses HTTPS only. Enforce a timeout and response-size limit
  matching the prototype spirit (15 s, 8 MiB). Do not add cleartext traffic.
- Interpret manifest, layout, format, and script files from the ZIP. The
  current apps use APL nodes `scene`, `screen`, `header`, `footer`, `center`,
  `stack`, `row`, `sides`, `label`, `button`, `textfield`, and `table`, APF
  `background`, `color`, `size`, and the APS subset in the four scripts.
- Parse and validate safe package paths (no absolute paths or `..`), manifest
  fields, icon PNGs, and limits. App IDs are not filenames until validated.
- Host surfaces are runtime-owned: Home, App Review, permission switches, and
  errors. App content cannot draw over them.
- App Review list shows only requested capabilities. Hello requests none and
  shows the green no-permissions state. ToDo 2 declares `storage` and shows
  the yellow BASIC switch; OFF must not read or write its tasks file, ON may.
  Preserve the exact ToDo 2 JSON shape:
  `{"version":1,"tasks":[{"text":...,"done":...,"priority":...}]}`.
- No “Loaded from …” success toast and no Install keyboard shortcut; those are
  desktop prototype decisions. If Install is implemented on Android, keep it
  as an explicit button in App Review with an honest installed state.
- Do not add code signing/identity validation, telemetry, automatic updates,
  new capabilities, new distribution protocols, or a WebView page that
  replaces the APX interpreter.
- The AppBrowser icon source is [appicon2.jpg](images/appicon2.jpg); the Android
  launcher drawable is derived from it. App icons still come from each APX
  manifest.

## Responsive behavior

- Design against the phone's available width in dp, not the reference desktop
  window sizes. Use safe-area/window insets so content is not under the status
  bar or nav bar.
- A wide desktop `row` or `sides` must wrap or stack on a narrow phone without
  losing actions. For ToDo, the task field and Add action, row actions,
  remaining count, and footer actions must all remain reachable; use vertical
  scrolling within the task list and for the page where needed.
- Table/list rows may become cards on mobile: each row must still expose
  priority, task text, done state, select, toggle, cycle, and delete behavior.
  Preserve the same operations, not pixel-identical geometry.
- Text should use density-independent sizes and scale gracefully; no clipped
  labels or inaccessible tiny text. Control touch targets should be at least
  about 48 dp.
- Test portrait and landscape. `adb shell settings put system accelerometer_rotation 0`
  and `adb shell settings put system user_rotation 1` can rotate during tests;
  restore the user's rotation setting afterward.

## Delivery steps

1. Scaffold a minimal Kotlin/Compose Android project under `platforms/android/`, with
   Gradle 8.9, a compatible Android Gradle Plugin (8.7.x was verified
   available), compileSdk 35, minSdk 30, and internet permission. Build a
   debug APK.
2. Implement the APX ZIP loader + manifest validator. Test against the local
   packages `apps/v2/hello/hello.apx`, `apps/v2/counter/counter.apx`,
   `apps/v2/todo/todo.apx`, and `apps/v2/todo2/todo2.apx`.
3. Implement the Kotlin APL/APF/APS parser and runtime for the current apps.
   Show App Review before execution.
4. Implement the responsive host and app renderer, including the ToDo table
   and all actions.
5. Fetch from `https://kuyawa.net/apex/hello.apx` (and the other three) on the
   phone. Verify no request is sent to an `app://` URL; it is an alias only.
6. Install with adb and exercise the acceptance list on the real phone.
7. Document prerequisites, build/install commands, what was tested, and known
   limitations in a short Android doc linked from the docs index. Do not claim
   untested behavior.

## Acceptance tests on the phone

- `cd platforms/android && ./gradlew testDebugUnitTest assembleDebug` succeeds; the APK
  installs with `adb install -r platforms/android/app/build/outputs/apk/debug/app-debug.apk`.
- Home appears in portrait with readable text and the address field.
- Type `kuyawa.net/apex/hello` (no scheme, no extension) and press Go: the
  field expands it to `app://kuyawa.net/apex/hello.apx`, fetches HTTPS, shows
  App Review with Hello's icon, `net.kuyawa.hello`, version, source, green
  “No permissions requested”, and Cancel/Open.
- Open Hello: render “Hello, World!” centered in the app window. Rotate the
  phone and confirm it stays readable and centered.
- Fetch/open Counter: +1, −1, and Reset change the number. The layout fits in
  portrait and landscape without clipped buttons.
- Fetch/open ToDo: six baked fixtures render; add, select, cycle priority,
  mark done/reopen, delete selected, and clear completed work. The table/list
  is scrollable and all footer actions are reachable on a phone.
- Fetch/open ToDo 2: show the yellow BASIC `App storage` switch. With Storage
  OFF, it opens empty and must not read/write the store. With Storage ON,
  tasks add/toggle/priority/delete/clear work and persist after closing and
  reopening the app/browser within the same Android app data.
- Check malformed URL and malformed/oversized download errors stay on Home or
  App Review with a visible message; no crash.
- Check address bar text is usable with the Android keyboard and copy/paste
  if available. Check Back closes/returns as documented.

## Report back

Include the APK path, phone model/Android version, exact build and install
commands, screenshots for portrait/landscape acceptance, the tests run, and any
behavior that is explicitly deferred (for example Android home-screen launcher
shortcuts or per-app icons). Keep the repo's code and docs honest about what
the prototype does not yet enforce.
