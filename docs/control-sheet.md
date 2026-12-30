# Control Sheet v2 — APEX design-system reference

- **Status:** Implemented and visually verified on macOS, an Android API 35
  emulator, and a physical Android 11 / MIUI phone. First vertical slice of
  the design baseline; further state work remains.
- **App ID:** `net.kuyawa.controlsheet` · **Version:** 0.2.0
- **Requires:** AppBrowser 0.2.0 or later (the host version is shown on the
  home surface; 0.1.0 predates token parsing and reports an error for v2).
- **Source:** `apps/v2/control-sheet/` · **Package:**
  `apps/v2/control-sheet/control-sheet.apx`
- **Frozen baseline:** [Control Sheet v1](control-sheet-v1.md) in
  `apps/v1/control-sheet/`
- **Contract:** [DesignTokens](DesignTokens.md)
- **Idea:** [#1 — Control Sheet](app-ideas.md#1-control-sheet--the-regression-app)
- **Started:** 2026-12-29 · **Last updated:** 2026-12-29

Control Sheet is a coverage probe, not a product. V2 is its first
design-system consumer and the surface where the shared defaults are settled
before the rest of the suite is migrated. It still requests **no permissions**.

The [v1 record](control-sheet-v1.md) and its screenshots are retained as
history. V1 packages live unchanged in `apps/v1/`.

## What v2 covers

- **Theme tokens:** every format color in Control Sheet v2 is a semantic token
  from [DesignTokens](DesignTokens.md); no literal palette remains.
- **Both modes:** built-in light and dark palettes, with a host-owned
  System / Light / Dark switch. Switching keeps runtime state, selection, and
  scroll position.
- **Typography:** system sans-serif on both hosts; title 30, section 20, body
  16, data table 14, caption 12. Weight 600 is used for title, section, table
  header, and button labels; 400 for body and captions.
- **Host-owned theming:** the Android host theme sets
  `android:forceDarkAllowed=false`. MIUI 12.5 on the phone otherwise rewrote
  label colors after a theme switch; the semantic palette, not platform
  force-dark, now owns text color in both modes.
- **Buttons:** primary, secondary, quiet and destructive roles; rest, hover,
  pressed, keyboard focus, and disabled. Disabled uses explicit
  `disabled-surface` / `disabled-text`, not whole-control opacity.
- **Fields:** empty, filled, focused, disabled, and invalid text field. The
  disabled field is readable and the APL `enabled` property applies to text
  fields too. An empty Submit sets `invalid "input_invalid"` (danger border +
  `danger-subtle`); a valid submit clears it. Evidence:
  `images/control-sheet-v2-invalid-macos.png` and
  `images/control-sheet-v2-invalid-android.png`.
- **High contrast:** both hosts have a persisted host-level High contrast
  toggle. Control Sheet verifies the stronger palette; Android screenshot:
  `images/control-sheet-v2-high-contrast-android.png`.
- **Disabled rows:** Control Sheet declares disabled masks for list
  (`Delta`), checklist (`Script`), task table (`Script passes`), and datatable
  (`List` and `Checklist`). Disabled rows use disabled tokens and are inert;
  keyboard navigation skips them. Captures:
  `images/control-sheet-v2-disabled-macos.png` and
  `images/control-sheet-v2-disabled-android.png`.
- **Lists:** six selectable rows, Clear/Restore actions, selected row, empty
  state, and the checklist with checked/selected/empty states. Both scroll
  areas now have explicit unique IDs.
- **Data table:** the new `datatable` is the lead section. It shows eight real
  four-column records, `onselect` detail state, selection, desktop keyboard
  navigation and focus, hover state layer, internal scroll, and sticky
  header area (header above the row ScrollArea).
- **Data table, narrow:** each record becomes a labelled card below 640dp
  (Android portrait). Touch rows allow at least 48dp height.
- **Specialized task table:** the older `table` remains as a coverage node
  with priority badge/cycle, done/reopen, delete, selection, and empty state.
- **Existing probes:** counter, text submit and message, list clear/restore,
  checklist toggle, big integer, bool, omitted/partial formats, and the
  rolled-back invalid-index action remain.
- **Zero permissions:** manifest still has `permissions: []`.

The [v1 coverage record](control-sheet-v1.md) remains the historical home for
the original exhaustive interaction log. In v2 the data table and button
states move above the other coverage sections.

## Control shape — 6px default

2026-12-29: the themed control radius moved **8 → 4 → 6** on both hosts.
Cards stay at 12; the data-table and task-table outer containers are
unchanged. Buttons, fields, list/checklist rows, data-table rows and
task-table row controls share the control token. The final 4 → 6 move was
two host-token edits; full details and the simplicity assessment are in
[DesignTokens](DesignTokens.md#control-shape--6px-default).

| macOS Light controls | macOS Dark controls |
|---|---|
| ![6px buttons and field in Light](images/control-sheet-v2-round6-light-buttons.png) | ![6px buttons and field in Dark](images/control-sheet-v2-round6-dark-buttons.png) |

| Android Dark controls | Android Light controls |
|---|---|
| ![6px buttons on the phone in Dark](images/control-sheet-v2-round6-android-dark.png) | ![6px buttons on the phone in Light](images/control-sheet-v2-round6-android-light.png) |

The round-4 captures (`control-sheet-v2-round4-*.png`) remain as the previous
trial set. Screens and state evidence later on this page predate the shape
trial and show the earlier 8px control baseline where applicable.

## Button density trial — 2px vertical trim

2026-12-29 follow-up: the action buttons (Count +1, Reset count, Restore list,
Clear list, Invalid index, Disabled, Submit) use 2px less padding on top and
bottom. Left/right padding is unchanged. The host-owned Appearance choices and
the task-table buttons were already compact and are untouched.

| macOS Light — before, 44px | macOS Light — after, 40px |
|---|---|
| ![Action buttons at 44px high](images/control-sheet-v2-round4-light-buttons.png) | ![Action buttons at 40px high](images/control-sheet-v2-trim-light-buttons.png) |

| Android Light — before | Android Light — after |
|---|---|
| ![Action buttons before the padding trim](images/control-sheet-v2-round4-android-controls-light.png) | ![Action buttons after the padding trim](images/control-sheet-v2-trim-android-light.png) |

These density captures are from the 4px-radius iteration; the button heights
and paddings are unchanged by the later control-radius setting of 6.

Measured: macOS action buttons `44 → 40` high with equal width; Appearance and
task-table buttons stay at 30pt high. Android vertical padding `12dp → 10dp`;
the primary button's measured fill is `142 → 132px` (51.6dp → 48dp) at 440dpi,
width unchanged at 304px, and the 48dp minimum height stays. Documentation:
[DesignTokens](DesignTokens.md#button-density-trial--action-buttons-only).

## Screens

macOS 1100 × 800 (opt + title bar), macOS system sans:

| Light | Dark |
|---|---|
| ![Control Sheet v2 in Light](images/control-sheet-v2-light-top.png) | ![Control Sheet v2 in Dark](images/control-sheet-v2-dark-top.png) |

State evidence:

- [Light, selected data row + table focus ring](images/control-sheet-v2-light-selected.png)
- [Dark, keyboard focus ring on the Count +1 button](images/control-sheet-v2-dark-focus.png)
- [Light, button roles and disabled field](images/control-sheet-v2-light-controls.png)
- [Light, list selection after the token visuals override](images/control-sheet-v2-light-list.png)

Android 15 / API 35 emulator, 1080 × 1920 at 420dpi (411dp wide):

| Light | Dark |
|---|---|
| ![Control Sheet v2 on Android in Light](images/control-sheet-v2-android-light.png) | ![Control Sheet v2 on Android in Dark](images/control-sheet-v2-android-dark.png) |

- [Android Dark, fields and status messages](images/control-sheet-v2-android-controls.png)

Physical phone — Xiaomi M2101K7BL, Android 11 / API 30, MIUI 12.5,
1080 × 2400 at 440dpi:

| Light | Dark |
|---|---|
| ![Control Sheet v2 on the physical phone in Light](images/control-sheet-v2-phone-light.png) | ![Control Sheet v2 on the physical phone in Dark](images/control-sheet-v2-phone-dark.png) |

- [Phone Dark, selected data row](images/control-sheet-v2-phone-selected.png)
- [Phone Dark, button roles and preserved counter](images/control-sheet-v2-phone-controls.png)

## Verification — 2026-12-29

### macOS — AppBrowser, 1100 × 800

| Probe | Observed result |
|---|---|
| App Review | Control Sheet icon, `net.kuyawa.controlsheet · v0.2.0`, green **No permissions requested** |
| System / Light / Dark | The host Appearance bar changes the palette in place; both top-of-sheet states shown above |
| Selected row across theme switch | Selected “Buttons” row, detail line, and focus ring survive switching Dark ↔ Light |
| Data table | Four columns and eight rows; click/AX selection; Down moved selection from Buttons to Text field and Enter fired the row action; focus ring around the card; selected row uses `selection` + accent lead mark. Home/End/Page keys use the same tested navigation path |
| Button roles | Primary blue, secondary outlined surface, quiet accent text, destructive red, disabled gray; `Count +1` increments; Reset returns count to zero |
| Text field | Placeholder/hint, initial status message, and disabled “Archived record” field render with theme colors; submit path is covered by package tests |
| Lists | Alpha selected row and list counters; checklist selection and checked visuals render; no duplicate ScrollArea ID warning |
| Keyboard focus | Tab puts a visible ring on an Appearance choice; activating Count +1 shows its focus ring; Enter increments the count from 1 to 2 |
| Row hit target (follow-up) | Clicked an empty cell area in the first data row → `Semantic tokens` selected. In the task table, clicked an empty spot in the first row → `Format passes`; clicked a low-priority badge on an unselected row → `Script passes` selected and Low→Normal cycled exactly once |
| Overflow | Body scroll and pinned header/footer work; no horizontal overflow at 1100 wide. The data table's internal scroll was not separately exercised with all eight rows visible |

Mouse hover and pointer-down were implemented but not separately captured in
this run. Real trackpad nested scrolling was not re-run.

### Android — API 35 emulator, 1080 × 1920, 420dpi

| Probe | Observed result |
|---|---|
| Open | Document picker opened `Download/control-sheet-v2.apx`; App Review shows v0.2.0, zero permissions |
| Theme | System resolved to Light; tapped Dark; THEME bar selection updated, status-bar icons followed the mode |
| State across switch | Scrolled to buttons, tapped Count +1 twice → BUTTON PRESSES 2; tapped Dark; count stayed 2 and scroll stayed at the same place |
| Data table | Eight labelled record cards; tapping a row highlights it in `selection` with the `selection` text and accent outline |
| Button roles | Primary / secondary / quiet / destructive / disabled visibly distinct; tap executed `increment` |
| Fields and messages | Filled/disabled field styling and success/warning text use light/dark tokens; success/warning copy remained readable |
| List | Alpha selected in `selection`; six rows visible with 48dp touch heights |
| Layout | No horizontal overflow at 411dp; narrow rows stack; page scroll works |
| Not covered | Control Sheet has no image/thumbnail nodes; their shared state recipe is covered by the gallery/Theme Lab work |

### Android physical phone — Xiaomi M2101K7BL, Android 11 / API 30, MIUI 12.5

| Probe | Observed result |
|---|---|
| Install | Current debug APK installed with `adb install -r` over v0.1.0; v2 APX pushed to `Download/control-sheet-v2.apx` |
| Open | Typed Tab focus found the first file card in DocumentsUI; Enter returned v2.0.0 to App Review with **No permissions requested** |
| Theme switch | Started from System (dark); tapped Light and it repaints fully; tapped Dark and it repaints fully; System default remained available |
| State across switch | Tapped Count +1 twice → BUTTON PRESSES 2; switched to Dark; count stayed 2 and the same scroll position remained |
| Data table | Tapped the first card; selected row used `selection` background, `selection` text and accent outline |
| Row hit target (follow-up) | Tapped empty padding in the first data-table card → selected `Semantic tokens`; shared task-table rows verified on ToDo Android (blank area, priority badge, Mark done) |
| Controls | Primary/secondary/quiet/destructive/disabled roles rendered; light and dark both readable |
| Force-dark regression | MIUI 12.5 force-dark originally rewrote label colors after a switch; fixed by disabling platform force-dark for the host theme, then confirmed in both directions. Phone night mode was restored to **yes** afterwards |
| Not covered | Control Sheet has no image/thumbnail nodes; no automation loop for phone screenshots yet |

### Automated checks

| Check | Result |
|---|---|
| `cargo test --quiet` | **100 passed** — 56 unit tests plus package/version/Counter/ToDo/ThemeLab/Hello/TicTacToe/recents/theme-preference/invalid-field/disabled-row/hint/high-contrast tests |
| `cargo clippy --all-targets -- -D warnings` | clean |
| `cargo fmt --check` | clean |
| `./gradlew testDebugUnitTest` | **38 passed** |
| `./gradlew assembleDebug` | success (debug APK installed on emulator) |
| Rust token tests | every named token has both palette values; core AA text pairs ≥ 4.5:1; focus ring and strong border against page/surface ≥ 3:1; parse errors for unknown tokens/roles/weights |

## Files

- [App README](../apps/v2/control-sheet/README.md)
- `apps/v2/control-sheet/source/{manifest.json,layout.apl,format.apf,script.aps,icon.png}`
- `apps/v2/control-sheet/control-sheet.apx`
- [DesignTokens](DesignTokens.md) — contract + palette
- [DesignSystem](DesignSystem.md) — direction and first-slice status
- `android/app/src/main/res/values/themes.xml` — host theme with MIUI
  force-dark disabled
- `tests/control_sheet_package.rs`
- `android/app/src/test/java/net/kuyawa/apex/ApexCoreTest.kt`
- `docs/images/control-sheet-v2-*.png`
- `apps/v1/` — untouched v1 app snapshot; `apps/v2/` — working suite

## Next

1. Create the Theme Lab as the full matrix; cover the remaining image/thumbnail
   selection states.
2. Text-field validation now uses the APL `invalid "state"` boolean binding
   (`docs/DesignTokens.md`). Bound helper text and warning-field states are
   implemented; automatic constraint validation remains open.
3. Add automated screenshot capture per platform/theme (the current PNGs are
   visual evidence from this pass, not a regression harness).
4. Get sign-off on Control Sheet v2, then migrate the other apps one at a time
   from `apps/v2/` and retire their literal colors only after each comparison.
