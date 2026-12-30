# Control Sheet v1 — historical coverage record

- **Status:** Frozen v1 record, preserved for comparison. Current work: [Control Sheet v2](control-sheet.md).
- **App ID:** `net.kuyawa.controlsheet` · **Version:** 0.1.0
- **Source:** `apps/v1/control-sheet/` · **Package:** `apps/v1/control-sheet/control-sheet.apx`
- **Idea:** [#1 — Control Sheet](app-ideas.md#1-control-sheet--the-regression-app)
- **Started:** 2026-12-28 · **Last updated:** 2026-12-28 · **Frozen:** 2026-12-29

This is the frozen v1 record of Control Sheet as a coverage probe, not a product. It exercises the current
APL, APF, APS, and AppView surface so a missing node, binding, action path,
format field, or responsive behavior is visible in a small app instead of
hiding in a larger one.

![Control Sheet at the top of its window](images/control-sheet-top.png)

![Control Sheet scrolled to the table](images/control-sheet-table.png)

Android evidence: [top](images/control-sheet-android-top.png) ·
[table](images/control-sheet-android-table.png) ·
[keyboard open](images/control-sheet-android-ime.png) ·
[invalid-index dialog](images/control-sheet-android-error.png)

## Permission ledger

| Item | State |
|---|---|
| Manifest capabilities | `permissions: []` |
| App Review on macOS | Verified: green "No permissions requested" |
| Granted capabilities | None |
| Host-owned network fetch | AppBrowser fetches the APX; this is not an app capability |
| Storage / files / camera / microphone / clipboard / notifications | Not requested |
| Android on-device App Review | Verified: green "No permissions requested" |

This app must remain zero-permission. If a future probe needs a capability, it
belongs in a separate permission app rather than here.

## What the package exercises

- **Layout nodes:** `scene`, `screen`, `header`, `footer`, `sides`, `stack`,
  `row`, `label`, `button`, `textfield`, `list`, `checklist`, `table`.
- **Labels:** literal, bound, long wrapping, big integer, bool, default style,
  color-only, size-only.
- **Formats:** all current APF fields — `background`, `color`, `size` — plus
  partial and omitted fields.
- **State types:** integer, text, bool, text list, bool list.
- **Script:** arithmetic, comparisons, conditionals, list built-ins
  (`len`, `append`-family, `get`, `set`, `remove`, `count_true`), and
  transactional failure.
- **Actions:** counter increment/reset, text submit + empty submit, list
  clear/restore, checklist row select + toggle, table select/cycle/toggle/
  delete, and an intentional out-of-range lookup.
- **Responsive behavior:** fill textfield row, narrow-screen column rows,
  footer `sides`, a body ScrollArea on desktop, and page scroll on Android.
- **Window:** 1100 × 800; the first 1100 × 1000 attempt extended below the
  1080px screen, so the height was reduced after desktop scrolling was added.

`center` is intentionally **not** used in this first sheet. macOS renders it
as a window-centred overlay while Android centres it in the flow. That
semantic difference must be resolved before a portable sample can include it
meaningfully.

## Files

- [App README](../apps/v1/control-sheet/README.md)
- `apps/v1/control-sheet/source/{manifest.json,layout.apl,format.apf,script.aps,icon.png}`
- `apps/v1/control-sheet/control-sheet.apx`
- `crates/apex-core/tests/control_sheet_package.rs`
- `platforms/android/app/src/test/java/net/kuyawa/apex/ApexCoreTest.kt` (Control Sheet tests)
- `docs/images/control-sheet-top.png`, `docs/images/control-sheet-table.png`
- `docs/images/control-sheet-android-{top,table,ime,error}.png`

## Verification

### macOS — AppBrowser, 1100 × 800

| Probe | Observed result |
|---|---|
| App Review | Control Sheet + sliders icon + `net.kuyawa.controlsheet · v0.1.0`; green **No permissions requested** |
| Top-of-sheet formatting | DEFAULT unformatted label, COLOR ONLY, SIZE ONLY, big integer `9007199254740991`, bool `true` all visible |
| Counter | Count +1 twice → BUTTON PRESSES 2; Reset count → 0 |
| Text field | Set to `Hello APEX` → Submit → echo `Hello APEX`, SUBMISSIONS 1; Submit again → `Empty input ignored.`, count stays 1 |
| List selection | Select Bravo → LIST INDEX 1 |
| List empty state | Clear list → no rows, shows `No tasks yet.`, LIST INDEX shows -1 |
| List restore | Restore list → Alpha selected again, LIST INDEX 0 |
| Checklist | Select Format → CHECKLIST INDEX 1; toggle the actual checkbox → CHECKED 2 → 3 |
| Table selection | Click row 1 badge Normal → TABLE SELECTION `Format passes`, badge becomes High |
| Table toggle | Reopen row 1 → row becomes Mark done |
| Table delete | Delete selected → Format passes row removed, table selection resets to `No row selected` |
| Table empty | Delete the last two rows → `No table rows — reload to start over.` plus a stray ToDo-specific line |
| Invalid action | Trigger invalid index → table rows intact; Guard remains `Guard: unchanged after invalid index`; no dialog on macOS |
| Scroll | The screen body scrolls to the table; header/footer stay pinned. The first 1100 × 1032 shot clipped the table before scrolling was added |

The CUA run used the macOS accessibility actions for buttons/checkboxes, and
window-directed wheel input for the screen scroll. Text field Enter was not
separately tested; Submit was invoked instead.

The existing ToDo app was opened in the same rebuilt AppBrowser as a
regression check: its header, all six task rows, and footer still rendered
correctly after the new screen-body ScrollArea was added.

### Android — Redmi M2101K7BL, Android 11 / API 30, portrait 1080 × 2400

| Probe | Observed result |
|---|---|
| Device reconnect | `adb devices -l` showed the phone as authorized; rebuilt APK installed over the existing package |
| Open local file | Android document picker selected `Download/control-sheet.apx`; Tab+Enter on the focused card returned it |
| App Review | `net.kuyawa.controlsheet · v0.1.0`, `content://…/control-sheet.apx`, green **No permissions requested** |
| Responsive top | Long label wrapped to four lines; default/color-only/size-only probes stacked; big integer, bool, field and Submit visible |
| Counter | Count +1 twice → 2; Reset count → 0 |
| Text field + IME | Tapped field, typed `Hello APEX`; field stayed visible above the keyboard; Enter → field cleared, echo `Hello APEX`, SUBMISSIONS 1; Enter again → `Empty input ignored.`, count stayed 1 |
| List | All six rows rendered (previously absent); select Bravo → LIST INDEX 1; Clear → `No tasks yet.`, index −1; Restore → six rows back |
| Checklist | Select Format → CHECKLIST INDEX 1; checkbox → CHECKED 2 → 3 |
| Table | Normal badge → selection `Format passes`, badge High; Reopen → Mark done; Delete selected removed the row and reset notice |
| Table empty | Deleting both remaining rows → `No table rows — reload to start over.` plus the stray ToDo-specific line |
| Invalid action | Android AlertDialog: **APEX** / `get index out of range` / OK; after dismissal Guard still unchanged |
| Landscape | Rotated to landscape and back; state survived; UI remained readable |

### Automated checks

- `cargo test`: **42 passed**, including 4 Control Sheet package tests.
- `cargo clippy --all-targets -- -D warnings`: clean.
- `cargo fmt --check`: clean.
- Android `./gradlew testDebugUnitTest`: **8 passed** (`ApexCoreTest`).
- Android `./gradlew assembleDebug`: success; APK 24 MB.
- Android on-device: installed and verified after the phone reconnected.

## Working log

### 2026-12-28 — Discovery

- Read `docs/app-ideas.md`, the current APL/APF/APS docs, the four existing
  apps, and both renderers.
- Confirmed the layout supports 14 node kinds; the app uses all except
  `center` for the portability reason above.
- Found Android `list` and `checklist` parsed but rendered only children
  (always none) — both were blank. Had to implement them before claiming
  cross-platform coverage.
- Found the desktop app surface had no general page scroll; the list had its
  own scroll area. This became necessary once the full sheet was rendered.
- Found action errors go to stderr on macOS but show an AlertDialog on Android.
- Found table rendering is task-specific (priority/title/status layout) and
  list empty wording is hard-coded. Recorded as design constraints.

### 2026-12-28 — Implementation

1. **Android List/Checklist renderers** added in `BrowserUi.kt`: both read their
   bound state, select rows via `select`, list selection writes the index, and
   checklist toggles run the `toggle` action with the row selected first.
   Android compile passed.
2. **Initial APX and tests** created: manifest, layout, format, script, icon,
   and `crates/apex-core/tests/control_sheet_package.rs`.
3. **Loader fix:** needed `"schema": "apx-proto-1"` for an entry script; the
   first pack with proto-0 was correctly rejected. Repacked.
4. **Parser parity fix:** the Rust parser accepts a bare `label "DEFAULT"`,
   but Kotlin requires a `{}` block on every label. The package now uses
   `label "DEFAULT" {}` so the stricter parser accepts the same source.
5. **Android tests** initially failed at load for that label; after the fix all
   8 Android JVM tests passed. The new tests cover zero-permission loading,
   all portable node kinds, state actions, and rollback.
6. **First macOS render** showed the header/footer and top sections but clipped
   the table and lower actions; the 1000px tall window also extended past the
   screen. Added a vertical ScrollArea to the desktop `screen` body
   (`crates/apex-core/src/view.rs`) with a per-screen stable id, keeping header/footer pinned.
7. Lowered Control Sheet window height to 800 after scroll made it unnecessary
   to fit every section at once. Verified the body scroll moved to the table
   and all lower controls.
8. **macOS interaction pass** (table in verification section) exercised every
   control type and action path described above.
9. **Nested scroll finding:** the list (content 212px, viewport 160px) receives
   wheel delta and momentarily reaches offset 52, then CUA's synthetic
   trackpad momentum rolls that back to 0. A scoped attempt to disable egui's
   `spacing.scroll.kinetic.rubber_band` did not visibly solve it and was
   reverted rather than left as speculative code. The list can still be
   selected through accessibility, but wheel/trackpad behavior needs a real
   pointer check and likely a runtime fix. The table's inner ScrollArea was not
   independently confirmed with wheel input.
10. **Android device check** attempted after building the updated APK: ADB
    reported no connected devices. No install or Android on-device UI test was
    performed this round.
11. **Final checks:** Rust tests 42/42, Clippy clean, fmt clean, Android unit
    tests 8/8, Android APK assembles, docs links all resolve. `target/` and the
    Android build directory from this verification were removed after checking.

### 2026-12-28 — Follow-up round

- Rechecked both USB (`adb devices -l`) and wireless ADB discovery
  (`adb mdns services`): still no phone visible, so Android on-device
  verification remains the only blocking item.
- Checked upstream egui: the nested scroll wheel-consumption fix
  ([PR #7904](https://github.com/emilk/egui/pull/7904)) is already present in
  egui 0.38.1. [PR #9295](https://github.com/emilk/egui/pull/9295) (a scroll
  offset springing back when content grows and an offset is explicitly set)
  does not apply — this app does not use `vertical_scroll_offset`. No
  matching upstream fix was found for the list momentum bounce. It stays an
  open runtime question.

### 2026-12-28 — Android on-device round (phone reconnected)

- User reconnected the Xiaomi; `adb devices -l` showed it authorized. Rebuilt
  the Android APK/test suite and installed over the existing package.
- Picked `Download/control-sheet.apx` through the Android document picker.
  Plain adb taps on the DocumentsUI card did not return it; Tab+Enter on the
  focused card did. App Review showed zero permissions.
- Verified Android counter, Reset, text entry with the IME open and Enter
  submit (including empty submit), all six List rows and selection, the
  Checklist checkbox, all Table actions, the empty state, and the error
  AlertDialog for the intentional invalid index.
- Rotated to landscape and back; state survived. Restored `user_rotation=0`.
- Updated this record and added Android screenshots.

## Open questions / needs work

- **Nested wheel scrolling:** list/trackpad momentum bounces the list back
  after it reaches offset 52. Needs real-trackpad confirmation and a runtime
  decision; don't assume the list's internal ScrollArea is usable until then.
  egui 0.38.1 already includes [PR #7904](https://github.com/emilk/egui/pull/7904)'s
  scroll-consumption fix; [PR #9295](https://github.com/emilk/egui/pull/9295)
  is unrelated (no programmatic scroll offset is used).
- **Checklist parity:** first-pass Android renderer covers select+toggle but
  not the optional `delete` binding or desktop keyboard selection. Its
  optional `delete` on desktop was not exercised by Control Sheet.
- **Table is ToDo-shaped:** columns are hard-coded PRIORITY/TASK/STATUS; empty
  state adds `Add a task above to get started.` in Control Sheet where there
  is no add-task field. Generic table and `empty` wording need redesign.
- **List/Checklist empty text is hard-coded** to `No tasks yet.`; `empty` is
  currently only valid on `table`.
- **`center` semantics differ** between macOS (window overlay) and Android
  (in-flow centre). It remains excluded from this portable sample.
- **Action errors differ:** macOS prints to stderr; Android showed the AlertDialog
  (`get index out of range`). The invalid-index probe leaves state unchanged on
  both by transaction, but macOS still gives no in-app feedback.
- **`header`/textfield format backgrounds are ignored by Android** (code
  review finding; not on-device tested). This is not shown in this app's
  visible results yet.
- **Publish:** not uploaded to kuyawa.net; the site deployment workflow is
  not in this repository. The package is built and tested locally only.

## Suggested next steps

1. Decide how nested scrolling should work and either fix the trackpad
   bounce or avoid nested scroll areas in the sample layout.
2. Fix the ToDo-specific empty-state copy (and consider generalising table).
3. Publish `control-sheet.apx` to the site when its deploy workflow is available.
4. Optionally cover the checklist's optional delete and header/format-field
   background parity next.
