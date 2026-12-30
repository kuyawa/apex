# Prototype 9 — Android AppBrowser

**Status:** Prototype implementation — not an APEX standard  
**Recorded:** 2026-12-27  
**Implementation:** `platforms/android/` (Kotlin + Jetpack Compose)  
**Previous:** [Prototype 8 — App Review, icons, and installation](prototype-8.md)  
**Prompt:** [Android port agent prompt](prompt-android.md)

## Why Kotlin

Rust can target Android, but this repository's eframe/egui host has no Android
entry point and no NDK is installed in the working environment. The Android
port is therefore a **Kotlin + Jetpack Compose** host. It reads the same ZIP
packages and implements the same APL/APF/APS semantics independently; it does
not change the APX format or run apps as native Android code.

The Android project lives under `platforms/android/`: Gradle 8.9, Android Gradle Plugin
8.7.3, Kotlin 2.0.21, Compose BOM 2024.10.01, compileSdk/targetSdk 35,
minSdk 30. It requests only Android's Internet permission.

## AppBrowser icon

The AppBrowser identity comes from the blue rounded-square A source artwork
[appicon2.jpg](images/appicon2.jpg). The macOS bundle's
`platforms/macos/packaging/AppIcon.png` and `.icns` and Android's
`res/drawable/apex_icon.png` are derived from it, with the white corners made
transparent. This replaces the earlier eframe placeholder icon; app icons
inside individual APXs are separate and unchanged.

![AppBrowser launcher icon from appicon2](images/prototype-9-android-appbrowser-icon.png)

## What works

- **Responsive Home** with an address field, Go, shorthand explanation, the
  `app://` alias note, a local-APX picker, and inline loading/error states.
- **HTTPS fetch** of APX packages, including five redirects, a 15-second
  timeout, and an 8 MiB limit. `app://host/path` is still only a visible
  alias for `https://host/path`.
- **Address shorthand:** `kuyawa.net/apex/todo` expands to
  `app://kuyawa.net/apex/todo.apx` before the request. The fetch never sends
  an `app://` URL.
- **Kotlin APX loader:** ZIP reading, manifest validation, safe relative
  paths, safe app IDs, permission validation, and PNG icon checks. APL, APF,
  and APS are parsed and interpreted by Kotlin code under `platforms/android/`.
- **App Review:** app name, manifest ID, version, source, icon, requested
  capabilities, and Cancel/Open app. Apps with no permissions show the green
  “No permissions requested” panel; ToDo 2 shows one yellow BASIC
  **App storage** switch.
- **All four apps run:** Hello, Counter, ToDo, and ToDo 2. Their declarative
  layouts and scripts come from the same APX files served by kuyawa.net.
- **ToDo 2 storage:** the same
  `{"version":1,"tasks":[{"text":...,"done":...,"priority":...}]}` document is
  stored in the app-private Android data directory. Storage OFF opens an
  empty, view-only-until-closed state and never reads or writes that file.
- **Responsive app rendering:** below 600 dp width, rows stack vertically;
  ToDo rows become readable cards with priority, title, and Mark done/Reopen;
  the whole app page scrolls so the footer's remaining count, Clear
  completed, and Delete selected are reachable. Hello and Counter remain
  centered in portrait and landscape.
- **Native app link entry:** an `app://` VIEW intent opens Home with the
  address prefilled; the user presses Go. No `app://` request is sent.

![Android AppBrowser Home](images/prototype-9-android-home.png)

![Android App Review for Hello](images/prototype-9-android-review.png)

![Hello rendered by the Android interpreter](images/prototype-9-android-hello.png)

![Counter in landscape with the horizontal action row](images/prototype-9-android-counter-landscape.png)

![ToDo on Android with responsive task cards](images/prototype-9-android-todo.png)

![ToDo footer is reachable by scrolling](images/prototype-9-android-todo-bottom.png)

![ToDo 2 App Review with the storage switch](images/prototype-9-android-todo2-review.png)

## Android implementation map

- `platforms/android/app/src/main/java/net/kuyawa/apex/ApexLanguage.kt` — values, APL and
  APF parsing, the APS lexer/parser/interpreter, and the Compose-state runtime.
- `platforms/android/app/src/main/java/net/kuyawa/apex/Apx.kt` — address shorthand,
  HTTPS fetch, ZIP reader, manifest validation, and PNG checks.
- `platforms/android/app/src/main/java/net/kuyawa/apex/BrowserUi.kt` — Home, App Review,
  App run screen, and the responsive APL renderer including ToDo cards.
- `platforms/android/app/src/main/java/net/kuyawa/apex/Todo2Store.kt` — ToDo 2 JSON load
  and save.
- `platforms/android/app/src/test/java/net/kuyawa/apex/ApexCoreTest.kt` — JVM tests.

## Verified on the phone

Device: Xiaomi M2101K7BL, Android 11 / API 30, MIUI 12.5, arm64-v8a,
1080×2400 at density 440 (about 393×873 dp). The APK was installed with adb.
On MIUI, adb installation required the user to enable Developer options →
**Install via USB** and **USB debugging (Security settings)**; other Android
builds may not need these.

1. Home rendered without clipping; typed shorthand fetched Hello over HTTPS;
   App Review showed `net.kuyawa.hello`, its icon, source URL, and green
   no-permissions state.
2. Hello opened with “Hello, World!” centered in portrait and landscape.
3. Counter opened; +1 → 1, Reset → 0, −1 → −1. The narrow layout stacks the
   buttons centered; landscape uses the horizontal row.
4. ToDo loaded the six baked tasks. Added tasks, selection/current-task text,
   priority cycle High→Low, toggle (remaining 5→4), Delete selected, and
   Clear completed all worked. Scrolling reached the footer actions.
5. ToDo 2's Storage switch started ON; the empty state appeared on first run.
   Added “Persistme”; the on-device tasks.json contained that task. After a
   force-stop and URL reopen with Storage ON, the task restored.
6. Turned Storage OFF, reopened ToDo 2: the saved task did not appear. Added
   a temporary task; the on-device tasks.json still contained only
   “Persistme”. The storage gate works without touching the file.
7. A malformed `kuyawa.net` entry stayed on Home with “The address needs a
   package path”. An `app://` VIEW intent prefilled Home's address.

`./gradlew testDebugUnitTest` passes 5 JVM tests covering loading all four
packs, IDs/icons, Counter actions, ToDo actions, shorthand, and ToDo 2 JSON
round-trip. `./gradlew assembleDebug` produces
`platforms/android/app/build/outputs/apk/debug/app-debug.apk`.

## Known limits

- The Android host has no in-app APK install action, launcher shortcut, or
  per-app home-screen icon. This first port fetches and runs apps; install
  is still a desktop feature.
- Android lifecycle and process death are not persisted beyond app data:
  the current screen/UI state resets when the process is killed. Only ToDo 2
  task data is persisted, and only with Storage ON.
- The local `.apx` file picker is implemented but was not part of the final
  on-device verification pass.
- No code signing/identity verification, OS app sandbox, telemetry, or new
  capabilities were added. Android's only manifest permission is Internet.
- Camera/microphone or other capabilities do not exist in APEX yet.
- The renderer covers the layout/format/script surface used by the current
  four apps, not every future APL feature.
