# Presentation change workflow

**Status:** Working rule, recorded in [ADR-016](../ARCHITECTURE.md)

This applies to formatting, layout, and other presentation changes in APEX
apps. The goal is to keep app-specific changes in app packages while the
renderer grows only for genuinely reusable capabilities.

## Decide where the change belongs

1. **Can APL/APF express it today?**
   Change the app's APL/APF source, repack its APX, and deploy it. No host
   recompile or reinstall is required.
2. **Is it a reusable presentation primitive the engine does not have yet?**
   Add the smallest general-purpose property/semantic to the APL/APF model,
   implement it consistently in both hosts (Rust and Kotlin/Android), and add
   parser/renderer tests. Then use it in the app's APL/APF, repack, and deploy.
   State clearly that a one-time engine capability change is required.
3. **Is it an app-specific rendering bug?**
   Fix the shared renderer if the rule is general, or the app's script/spec if
   it is app state. Never select styling by app name, app ID, catalog entry, or
   another app-specific condition.

## Guardrails

- Reuse existing formats, tokens, and controls first.
- APF owns reusable appearance (color, type, spacing, fonts, state styles).
  APL owns layout structure and per-control/per-column presentation choices
  such as datatable column alignment.
- If a primitive is added for one app, it must be generic enough for any app to
  use. If it is not, do not add it to the shared language.
- Every new APL/APF property needs the same semantics in every host that
  implements the standard, plus validation and test coverage.
- When practical, separate the engine-capability change from the app-spec
  change in the commit history and report. The app-specific diff should be
  recognizable as spec-only.
- App-only formatting fixes do not bump AppBrowser versions or require
  recompiling/reinstalling the browser; rebuild only the APX and update its
  host.

## Check before closing a presentation fix

- Did the app-specific change stay in APL/APF (and app data), with no app-name
  special case in host code?
- If the engine changed, did both hosts and their tests change consistently?
- Did the APX get repacked and the served copy updated when it changed?
- Does the report distinguish an app-spec redeploy from a host capability
  rebuild?
