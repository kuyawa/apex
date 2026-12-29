# HANDOFF — APEX default design system

**Read this first. Start a new session with `read HANDOFF.md`.**

## Subject

Create one semantic APEX design system. All nine v2 apps now use semantic
tokens on macOS and Android: **Control Sheet**, **Counter**, **ToDo**,
**Theme Lab**, **Hello**, **Tic-Tac-Toe**, **Gallery**, **Expense Ledger**,
**Expenses Database**, and **ToDo 2**.

Agreed direction: [docs/DesignSystem.md](docs/DesignSystem.md). Concrete first
slice: [docs/DesignTokens.md](docs/DesignTokens.md).

## Current state — 2026-12-29

- Repo: `/Users/mini/Developer/Dev/Apex`; branch `design-baseline`. The
  design-system baseline is committed as `bab00ae`, with the follow-up
  Counter/ToDo migrations, row hit-target fix, Android recent-apps/VIEW flow,
  macOS recents, and docs committed together after it. Do not push without a
  request.
- **Host version is 0.2.0.** The version is aligned in `Cargo.toml`,
  `Cargo.lock`, `packaging/macos/Info.plist`, and
  `android/app/build.gradle.kts`, and enforced by
  `tests/version_consistency.rs`. It appears on the AppBrowser home
  (`APEX app runtime · v0.2.0`), in the empty windows' title
  (`AppBrowser 0.2.0`), on Android home, and via
  `~/Applications/AppBrowser.app/Contents/MacOS/apex-appbrowser --version`.
  The previous installed macOS bundle was 0.1.0 (predates tokens); rebuild with
  `./scripts/build_appbrowser_macos.sh --install` for 0.2.0. Current installed
  bundle was rebuilt and verified loading Control Sheet v2 to review and open.
- **Control-radius default (2026-12-29):** themed control corners are **6**
  on both hosts (trialled 8 → 4 → 6); cards stay 12. The final 4 → 6 move
  was exactly the two host-token edits, `THEMED_CONTROL_RADIUS` (`src/view.rs`)
  and `ControlCornerRadius` (`android/.../BrowserUi.kt`); no per-control
  edits. The tokens are still two host constants, not a shared geometry file
  or APF property. See [DesignTokens](docs/DesignTokens.md#control-shape--6px-default)
  and the round6 screenshots in `docs/images/control-sheet-v2-round6-*.png`.
- **Button-density trial (2026-12-29):** only the APL action-button role
  (Count +1 … Submit) trims 2px at top and bottom; left/right stays.
  macOS `THEMED_BUTTON_HEIGHT` is `44 → 40`; Android ThemedButton vertical
  padding is `12dp → 10dp` while the 48dp minimum stays (measured 51.6dp →
  48dp because line height had exceeded the minimum). Appearance choices and
  task-table buttons remain 30pt; fields remain 44. Screens:
  `docs/images/control-sheet-v2-trim-*.png`; detail in DesignTokens
  “Button density trial”.
- **Gallery 0.4.0 redesign (2026-12-29):** the support set is now the nine
  `image1.jpg`–`image9.jpg` files; the four old sample screenshots are removed.
  The main scene is a header row with Gallery on the left and Add photo on the
  right, then a wrapping thumbnail grid only (macOS 5+4 at 960px, Android two
  equal-width columns full width via `nowrap "true"` sides). Selecting a
  thumbnail still opens the full-width preview; Back/Escape return. Thumbnails
  are fixed 176×116 cover crops on desktop and equal-width 3:2 tiles on
  Android. Filenames are bold primary text with no gap to the `text-muted` row
  showing dimensions left and compact file size right. Docs and v0.4
  screenshots: [gallery](docs/gallery.md).
- **Remembered App Review (2026-12-29):** after **Open app**, the host stores
  the approved permission switches per app id, bound to manifest version and
  full package SHA-256. Reopening the unchanged package goes straight to App
  mode with the same granted/denied choices; changed version/checksum returns
  to App Review. macOS store: `~/Library/Application Support/APEX/permission-grants.json`;
  Android `apex.permission-grants` SharedPreferences. See
  [AppBrowser](docs/AppBrowser.md#remembered-app-review).
- All apps were snapshotted before redesign:
  - `apps/v1/` — frozen byte-for-byte pre-design-system snapshot.
  - `apps/v2/` — working suite. All apps are migrated to semantic tokens at
    0.2.0. `theme-lab` is the state matrix; the former six literal apps now
    use token-only formats (see `docs/design-system-migrations.md`).
  - `apps/README.md`, `apps/v1/README.md`, `apps/v2/README.md` explain the split.
  - Tests and active docs now point at `apps/v2/`. Tests/README inside v1 still
    use historical paths and are intentionally frozen.
- **Control Sheet v2** (`net.kuyawa.controlsheet` 0.2.0) is themed:
  - `apps/v2/control-sheet/source/{layout.apl,format.apf,script.aps}` rewritten.
  - Packed package: `apps/v2/control-sheet/control-sheet.apx`.
  - New four-column `datatable` with 8 real workstream rows, selection detail,
    desktop keyboard navigation, hover state layer, selection, focus ring, and
    sticky header area above its scroll. Old task-shaped table remains below.
  - Button roles primary/secondary/quiet/destructive, disabled colors, 40px
    desktop action buttons, 48dp Android touch buttons, focus rings, visible text
    field border/focus/disabled treatment.
  - Host Appearance bar (System/Light/Dark) appears for token-aware apps:
    macOS above the app content, Android as THEME bar. Switching keeps state
    and scroll; no remount. Android system bars follow the effective mode.
  - macOS loads SF system sans for themed apps; titles/sections/buttons use
    weight 600 via `wght` variation. Android uses Compose system font and
    SemiBold. Unthemed apps keep old font/rendering.
- **Counter v2** (`net.kuyawa.counter` 0.2.0) is the second themed app:
  - `apps/v2/counter/source/{layout.apl,format.apf}` rewritten; `script.aps`
    and its `count` / `decrement` / `reset` / `increment` names unchanged.
  - `screen` composition with eyebrow/title/subtitle, live-value stack,
    caption, and footer; window 520×500. No literal colors.
  - Three equal-width `nowrap` filled buttons: `−1` secondary, `Reset` quiet,
    `+1` primary. All three stay on one row on Android.
  - `tests/counter_package.rs` asserts the token opt-in, roles, weights, no
    literal colors, and the nowrap equal-row fields. Design record +
    screenshots: `docs/counter.md`, `docs/images/counter-v2-*.png`.
- **ToDo v2** (`net.kuyawa.todo` 0.2.0) is the third themed app and the
  default-first migration:
  - Format file cut **13 → 7**. Kept `eyebrow`, `title`, `caption`,
    `primary_button`, `button`, `danger_button`, and `footer`.
  - Dropped `page`, `subtitle`, `input`, `table`, `count`, `footer_label`,
    `selection`, `clear`, and `danger`; host defaults or the kept styles cover
    them. No literal colors remain. Layout dropped `format "page"` and the
    `format` attributes on textfield/table and selection message.
  - `screen`/header/footer/sides/table structure and all state/actions are
    unchanged. Android needs empty `{ }` blocks on unformatted labels (Rust
    allows omitted blocks; Kotlin parser currently requires them). Responsive
    `sides` stacking remains; a nowrap footer experiment was reverted.
  - `tests/todo_package.rs` pins the exact seven referenced formats, roles,
    weights, token-only colors, and missing page/input/table formats. Record +
    screenshots: `docs/todo.md`, `docs/images/todo-v2-*.png`.
- **Row hit-target fix (2026-12-29):** shared `table` rows now select from
  any empty spot, not just the task label.
  - Rust `src/view.rs` uses a non-consuming pointer hit-test against the row
    rect after drawing; do **not** add `row.response.interact(Sense::click())`
    because that steals the click from the badge/done button.
  - Android `TableNode` puts `Modifier.clickable { selectRow(index, null) }`
    on the row Surface; child Button taps still call `selectRow(index, action)`
    and were verified not to double-fire.
  - The existing `datatable` path was already whole-row and re-verified.
  - Verified both Control Sheet and ToDo on macOS + phone: blank area selected
    row; priority badge on a different row selected it and cycled once;
    Mark done on a different row selected it, toggled once, changed remaining.
- **Android open flow / recents (2026-12-29):**
  - `RecentApps.kt` holds `RecentApp` plus JSON encode/decode/dedupe by app id
    (max 6). `BrowserUi.kt` persists the list in SharedPreferences
    (`apex.recent-apps`) and copies icons to `filesDir/recent-icons`.
  - Home shows a three-column **RECENT APPS** app-icon gallery and Clear. Entries
    are recorded when App Review → Open app succeeds for local file/content
    URIs; a tap reloads via the existing content resolver → App Review path.
  - MainActivity now handles content-VIEW intents. `AndroidManifest.xml` adds
    `application/apex` (and `application/apex+zip`) content-view filters;
    `apxUriFromIntent` accepts content URIs and routes them to the same loader.
  - Debug-only direct shortcut: extra `net.kuyawa.apex.DEBUG_APX_PATH` pointing
    inside `filesDir/debug-open/`. A debug-only FileProvider
    (`net.kuyawa.appbrowser.debugfiles`) exposes those files to a real content
    VIEW test. Neither is active in release.
  - Verified on phone: MIME VIEW opened Control Sheet App Review implicitly; the
    app-private debug path opened ToDo Review directly; three Opens produced a
    persistent 3-icon gallery (Control Sheet, Counter, ToDo); tapping a recent
    opened App Review after force-stop; app-id dedupe held after the content
    VIEW path. `RecentAppsTest` adds 3 unit tests; with the later invalid-field
    parser test the Android total is **20 tests**.
- **macOS recents (2026-12-29):** `src/recents.rs` stores local recent apps in
  `~/Library/Application Support/APEX/recent-apps.json`, with icons in
  `recent-icons/` (newest first, max 6, dedupe by app id). Recorded when App
  Review → Open app succeeds for a local path. Home (now 760×652) shows a
  centered 3-column RECENT APPS grid with name/version and Clear; a tile click
  goes through the normal `BrowserState::from_input` → App Review path.
  Module tests cover ordering, dedupe, cap, and serialization. Verified three
  apps (ToDo, Counter, Control Sheet), tile click, Clear, and restore.
  Screenshot: `docs/images/appbrowser-0.2.0-macos-recents.png`.
- **Per-app theme persistence (2026-12-29):** host-selected Light/Dark is
  restored when an app enters Review/Run on both hosts; System is the default
  and removes the stored override. macOS: `theme_preferences` map in
  `~/Library/Application Support/APEX/theme-preferences.json`; Android:
  `apex.theme-preferences` SharedPreferences. `src/theme_prefs.rs` filters
  invalid values and has a parsing test. Verified ToDo Light survived
  force-stop/reopen on Mac and phone; Counter stayed System (app-keyed).
- **Text-field invalid state (2026-12-29):** APL `invalid "state"` is a
  textfield-only boolean binding in both parsers; it uses a `danger` border
  (2px desktop) plus `danger-subtle` surface and is overridden by disabled.
  Android uses the Material error colors with the same tokens. Control Sheet
  sets `input_invalid` on an empty Submit and clears it on a valid Submit.
  Evidence: `docs/images/control-sheet-v2-invalid-{macos,android}.png`; both
  empty→invalid and valid→clear paths verified on Mac and phone.
- **Disabled rows (2026-12-29):** APL `disabled "mask"` is a per-row Boolean
  list on list/checklist/table/datatable (both hosts; legacy clicks too).
  Disabled rows use disabled-surface/text, reject hover/select/toggle/cycle/
  delete/Enter, and keyboard navigation skips them. Control Sheet demonstrates
  the two disabled Next datatable rows plus list/checklist/task rows; click
  and Mac ArrowDown/Up skip verified. Evidence:
  `docs/images/control-sheet-v2-disabled-{macos,android}.png`.
- **Image/thumbnail states (2026-12-29):** thumbnails now use `border` at rest,
  `border-strong` on hover, a 2px accent ring when selected, `focus-ring` when
  focused, and accept a disabled mask with a dimmed tile. Both hosts updated.
  The preview scroll area now enforces its viewport floor (default 220px,
  Theme Lab 360px, max 520px) instead of collapsing to the last ~86px of a
  long page.
- **App theme hints (2026-12-29):** manifest `themeHint` accepts `light|dark`
  (schema 1). Precedence is explicit user choice (including stored `system`) >
  hint > System. macOS stores `system` only for hinted apps; Android uses the
  same rule. Manifest/precedence tests added. No shipped app uses a hint yet.
- **High contrast + reduced motion (2026-12-29):** both hosts have a persisted
  host-level High contrast toggle layering stronger neutral tokens over the
  active mode (macOS `high-contrast.txt`, Android `__high_contrast__`). App
  accents stay. Tests assert >=7:1 for core text and outlines; verified toggled
  and restored on macOS and phone. No animations exist; reduced motion is
  satisfied by discrete state changes.
- **Theme Lab (2026-12-29):** new zero-permission coverage app
  `net.kuyawa.themelab` 0.2.0 (`apps/v2/theme-lab`), manifest hint `dark`;
  covers button roles, fields/messages, disabled rows in all row widgets,
  four bundled thumbnails + preview, and image zoom. Docs: `docs/theme-lab.md`;
  captures: `docs/images/theme-lab-{macos-dark-states,android-states}.png`.
  Verified on macOS and phone; package test loads it and checks the matrix.
- **Screenshot harness (2026-12-29):** `scripts/capture_evidence.sh` captures a
  named on-screen macOS AppBrowser window via CGWindow id + shadowless
  `screencapture -l`, or Android via `adb exec-out screencap -p`
  (`ANDROID_SERIAL` optional). `scripts/macos_window.swift` does CGWindow
  lookup. Docs: `docs/ScreenshotHarness.md`. Smoke-tested both paths.
- **Shared geometry contract (2026-12-29):** `design/geometry.json` is the
  canonical host geometry file (control radius 6, card 12, control height 44,
  compact action height 40, touch target 48, table row 42). Rust
  `src/geometry.rs` and Kotlin `HostGeometry` have matching-constant tests.
  Host control-radius constants now reference the shared geometry modules.
- **Host implementation**:
  - Rust `src/apf.rs`: ColorSpec (hex or token), 31 built-in color tokens in
    light/dark, theme blocks, `role`, `weight` (400/600), `Formats::palette`,
    `is_themed()`. Only literal-only apps stay legacy.
  - Rust `src/view.rs`: `ViewContext`, themed visuals, themed button state
    recipes, themed data table, themed text field/list/checklist/table,
    `install_system_fonts`, `draw_theme_bar`.
  - Rust `src/main.rs`: per-window `ThemePreference`, host bar only for
    themed apps, `theme_mode` passed to view.
  - Rust `src/apl.rs`: `enabled` now allowed on textfield too (used for the
    disabled “Archived record” example).
  - Kotlin `ApexLanguage.kt`: mirrored FormatDef (ColorSpec, role, weight),
    Formats/ThemePalette, light/dark token table, theme override parser.
  - Kotlin `BrowserUi.kt`: LocalApexTheme palette, themed buttons/fields/
    list/checklist/datatable/table, Appearance bar, theme state in
    ApexBrowserApp, system-bar style follow-through, theme-aware Material
    color scheme for themed Run screens.
- **Verification passed** (see docs/control-sheet.md for dated evidence):
  - `cargo test --quiet` — **80 passed**
  - `cargo clippy --all-targets -- -D warnings` clean; `cargo fmt --check` clean
  - `cd android && ./gradlew testDebugUnitTest` — **30 passed**
    (set `ANDROID_HOME=$HOME/Library/Android/sdk` and SDK_ROOT if Gradle cannot
    find SDK; no android/local.properties is committed)
  - Android `assembleDebug` success. Verified on a temporary API 35 emulator
    (`apex-design-test`, arm64, 420dpi, 1080×1920 override) via document picker:
    light/dark, theme switch kept count 2 + scroll, row selection, buttons.
  - Physical phone checked too: Xiaomi M2101K7BL, Android 11 / API 30, MIUI
    12.5, 1080×2400 at 440dpi. Installed the current debug APK, opened v2
    through Downloads, switched Light↔Dark, selected a row, and confirmed
    Count +1 twice → 2 survived the switch with scroll position. MIUI
    force-dark had been rewriting label colors after a switch; the host theme
    now sets `android:forceDarkAllowed=false` in
    `android/app/src/main/res/values/themes.xml`. Phone night mode restored to
    yes afterwards.
  - macOS verified in rebuilt debug AppBrowser: light/dark top, selected row,
    Tab focus ring, Enter increments focused Count button from 1→2, button role
    colors, disabled field. Mouse hover/pressed not separately screenshot-proven.
  - Counter v2 verified on macOS (opened via App Review): +1, +1, −1 → 1;
    Reset → 0; Light switch kept 1; three equal 149.34pt action buttons at 40pt.
    On the Xiaomi phone: +1 twice → 2; Reset → 0; both themes; all three actions
    stay in one row at 411dp. Both hosts show the v0.2.0 App Review with no
    permissions.
  - ToDo v2 verified on macOS: opened via App Review; typed "Buy milk" and
    added it → remaining 3→4 and CURRENT TASK updated; Light/Dark both render.
    On the phone: opens via picker, final package uses the default table/field
    and 7 formats; Light switch and footer controls show. (Phone is left in
    System/Dark.) Both hosts show v0.2.0 with no permissions.
  - Screenshots: `docs/images/control-sheet-v2-{light-top,dark-top,light-selected,dark-focus,light-controls,light-list,android-light,android-dark,android-controls,phone-light,phone-dark,phone-selected,phone-controls}.png`.
  - v1 evidence/screenshots untouched: `docs/control-sheet-v1.md` (old
    `docs/control-sheet.md` record renamed); old images retain their names.
- **Temp cleanup done**: the temporary AVD was deleted and the emulator was
  shut down. The phone host was updated to 0.2.0 with the 6px/compact-button
  APK and is left on Home with the three-app recent-apps gallery. The macOS
  installed bundle is left on Home showing the same recent-apps gallery
  (ToDo, Counter, Control Sheet). Do not delete pre-existing untracked assets:
  `docs/images/appicon1.jpg`, `docs/images/hello-icon.png`,
  `docs/images/sponsor.svg`, `donate.jpg`.
- `docs/web-controls.html` is the user-supplied visual reference (untracked).
  Its light/dark palette and states informed the first pass. It was not
  previously committed; decide whether to commit it.

## Contract (short)

- APF `background`/`color` take `#rrggbb` or a semantic token name.
- `weight` 400|600. `role` primary|secondary|quiet|destructive (`danger` alias).
- `theme "light"|"dark" { token "name" "#hex" }` overrides built-ins; unknown
  token/role/weight is a parse error. Built-ins: see DesignTokens table.
- Any token/theme use sets `is_themed`; literal-only files preserve v1.
- APEX Blue action fill #2563EB, on-accent white; dark accent-text #60A5FA.
- Button interaction recipes: primary accent→accent-hover→accent-pressed;
  secondary surface→surface-muted→selection; quiet transparent→accent-subtle→
  selection with accent-text; destructive danger-solid→danger-hover→
  danger-pressed; disabled-surface/disabled-text for all roles; 2px focus-ring.
- Desktop tables: the general datatable default remains 336px and task tables
  fill their available height. Control Sheet and Theme Lab opt into a compact
  four-row datatable viewport (168px) and task-table viewport (205px: 4x46px
  rows plus 3x7px gaps) via the app-scoped view-context flag; other apps,
  including ToDo and ToDo 2, keep their prior sizing. Android cards stay under
  640dp with ≥48dp touch rows.
- Host persists the user's per-app Light/Dark choice across launches (System
  default; System removes the override). An optional manifest `themeHint`
  supplies the default when no user choice exists. Text fields have the
  `invalid` boolean, `warning` boolean, and `helper` text bindings. Automatic
  constraint validation remains open. `disabled` Boolean-list masks cover
  rows in list, checklist, table, and datatable. High contrast, reduced-motion
  audit, and custom component-scoped tokens are done; cross-app token scoping
  and shared themes remain open. Shared spacing/elevation tokens now live in
  `design/geometry.json`.

## Next steps (in order)

1. Remaining design-level gaps: cross-app token scoping/shared theme libraries
   and per-component geometry overrides. Shared spacing and elevation tokens
   are now in `design/geometry.json`; custom app tokens, bound helper text, and
   warning text fields are implemented and exercised by Theme Lab. Truly
   automatic constraint validation remains open; scripts still set invalid and
   warning states. Theme persistence, hints, high contrast, disabled rows,
   thumbnails, Theme Lab, the capture harness, and shared base geometry are done.
2. All six remaining v2 apps are migrated at 0.2.0. Android smoke verified all
   six; macOS has package-load coverage and Theme Lab visual coverage—repeat a
   final macOS per-app visual/sign-off pass if required.
3. When the design-system workstream is actually complete, delete HANDOFF.md.

## Commands

```sh
# macOS debug launch (requires "Open app" in App Review)
cargo run -- apps/v2/control-sheet/control-sheet.apx

# verification
cargo test --quiet
cargo clippy --all-targets -- -D warnings
cargo fmt --check
cd android && ANDROID_HOME=$HOME/Library/Android/sdk ANDROID_SDK_ROOT=$HOME/Library/Android/sdk ./gradlew testDebugUnitTest assembleDebug

# repack after editing source
python3 scripts/pack_apx.py apps/v2/control-sheet/source apps/v2/control-sheet/control-sheet.apx
```

## Constraints / etiquette

- v1 is frozen; do not edit it.
- Do not rewrite old screenshots. Do not touch unrelated untracked assets listed
  above.
- User normally asks for commit/push explicitly.
- Long operations: say duration first (user preference).
