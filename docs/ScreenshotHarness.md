# Screenshot and evidence harness

The repeatable capture tool is [`scripts/capture_evidence.sh`](../scripts/capture_evidence.sh).
It captures the **actual current application state**; it does not invent or
re-render UI state.

## macOS

```sh
scripts/capture_evidence.sh mac-list "Theme Lab"
scripts/capture_evidence.sh mac "Theme Lab" docs/images/theme-lab-macos-dark-states.png
```

The helper (`scripts/macos_window.swift`) finds an on-screen CGWindow owned by
AppBrowser whose title contains the supplied text. `screencapture -l <id> -x -o
-t png` writes a shadowless window capture. Use distinct window titles and one
window per desired state; macOS may need Screen Recording permission for the
shell that invokes `screencapture`.

## Android

```sh
ANDROID_SERIAL=45Q8TSR4ZLSCOVPV scripts/capture_evidence.sh android docs/images/theme-lab-android-states.png
```

It uses the installed `adb` (or `$ADB` / the standard macOS SDK path) and writes
`adb exec-out screencap -p` verbatim. The physical phone capture is 1080×2400.
Open the state first, keep the screen awake, then run the command.

## Evidence hygiene

- Put evidence under `docs/images/` and keep the descriptive source name.
- Use the screen's natural dimensions; a macOS Content-only capture here is
  1100×932 for Theme Lab and 1100×832 for Control Sheet.
- Theme/mode changes can be captured in sequence without renaming the app.
- The harness requires the state to already be on screen; use the interactive
  review process (or the debug APK path on Android) to reach it.
