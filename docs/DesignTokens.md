# Semantic design tokens — first slice

**Status:** Implemented in the Rust and Kotlin hosts, consumed by Control Sheet
v2, Counter v2, ToDo v2, Theme Lab, and the other migrated v2 apps. No v2 app
uses literal palette colors anymore; the frozen v1 suite does.

**Related:** [DesignSystem](DesignSystem.md) · [AppFormat](AppFormat.md) ·
[Control Sheet](control-sheet.md)

This is the narrow contract behind the first Control Sheet pass. It replaces
per-app copies of every color with **one role name and one built-in palette
per mode**. It is deliberately small; shared tokens and component token
extensions are still open.

## APF syntax

```text
theme "dark" {
    token "accent-text" "#93c5fd"
}

format "page" {
    background "background"
    color "text"
    size 16
    weight 400
}

format "primary_button" {
    role "primary"
    size 16
    weight 600
}
```

- `background` and `color` accept either a six-digit `#rrggbb` literal or one
  of the semantic token names below.
- `size` is a unitless logical size (points on desktop, `sp` on Android).
- `weight` accepts only `400` or `600`.
- `radius` is optional; an integer 0–24 overrides the control corner radius for
  that format on themed buttons and text fields (the focus ring follows it).
- `density` is optional on themed buttons: `regular` is the default and
  `compact` uses a 30pt box on macOS / 36dp minimum on Android with tighter
  horizontal padding. Pair it with `size 13` for dense toolbars; the old
  Appearance-bar choices are the visual reference.
- `role` is consumed by buttons: `primary`, `secondary`, `quiet`, or
  `destructive` (`danger` is an accepted alias). The role owns the rest,
  hover, pressed, focus, and disabled recipe. Explicit colors on a role button
  are not used.
- A `theme` block can override built-in color tokens for `light` or `dark`:
  `token "<name>" "#rrggbb"`. It can also define custom tokens with lowercase
  names, digits, `-`, and component-scoped `.` segments (for example
  `theme-lab.eyebrow.foreground`). A custom token referenced by a format must
  be defined in both the light and dark theme blocks; unknown names, missing
  mode values, duplicates, and unsupported weights are load errors.
- Built-in tokens are used even without a `theme` block. A `theme` block only
  adjusts the built-in palette for that mode.
- **Adoption is opt-in.** A format file that mentions a token or declares a
  theme is themed; a file containing only literal colors keeps the v1
  rendering, defaults, fonts, and control states. All current v2 apps opt in.
- **Component extensions:** a custom token may use a dotted component scope
  (`button.primary.foreground`), so a component can extend the palette without
  claiming a global built-in name. Theme Lab's eyebrow text uses the custom
  `theme-lab.eyebrow.foreground` token in both modes.

## Built-in color tokens

The names are the contract. Values are the starting palette validated in
Control Sheet and checked by the Rust contrast test.

| Token | Light | Dark | Use |
|---|---|---|---|
| `background` | `#F4F6FA` | `#0F1218` | screen background |
| `surface` | `#FFFFFF` | `#171C26` | cards, controls, table body |
| `surface-raised` | `#FFFFFF` | `#1F2633` | raised surface (reserved) |
| `surface-muted` | `#EEF1F7` | `#202736` | table header, secondary hover |
| `text` | `#151922` | `#EEF2F8` | primary foreground |
| `text-muted` | `#5A6478` | `#98A4BA` | secondary/caption foreground |
| `border` | `#D5DCE8` | `#2E374A` | dividers and container outlines |
| `border-strong` | `#7F8CA3` | `#66758E` | interactive control outline |
| `accent` | `#2563EB` | `#2563EB` | APEX Blue action fill |
| `accent-hover` | `#1D4ED8` | `#1D4ED8` | primary hover |
| `accent-pressed` | `#1E40AF` | `#1E40AF` | primary pressed |
| `accent-subtle` | `#E0EAFF` | `#172B4D` | quiet hover, selected tint |
| `accent-text` | `#1D4ED8` | `#60A5FA` | accent text on light/dark |
| `on-accent` | `#FFFFFF` | `#FFFFFF` | text on APEX Blue |
| `danger` | `#B91C1C` | `#FCA5A5` | danger text |
| `danger-solid` | `#DC2626` | `#B91C1C` | destructive action fill |
| `danger-hover` | `#B91C1C` | `#991B1B` | destructive hover |
| `danger-pressed` | `#991B1B` | `#7F1D1D` | destructive pressed |
| `danger-subtle` | `#FDECEC` | `#3A1D24` | danger message surface |
| `on-danger` | `#FFFFFF` | `#FFFFFF` | text on destructive fill |
| `warning` | `#92400E` | `#FCD34D` | warning text |
| `warning-subtle` | `#FEF3C7` | `#35270E` | warning message surface |
| `on-warning` | `#422006` | `#2A1F0A` | text on solid warning |
| `success` | `#166534` | `#86EFAC` | success text |
| `success-subtle` | `#DCFCE7` | `#12301F` | success message surface |
| `on-success` | `#FFFFFF` | `#052E16` | text on solid success |
| `focus-ring` | `#2563EB` | `#93C5FD` | keyboard focus indicator |
| `selection` | `#DBEAFE` | `#1E3A5F` | selected row/table background |
| `selection-text` | `#1E3A8A` | `#DBEAFE` | foreground on selection |
| `disabled-surface` | `#E8ECF3` | `#242B38` | disabled control fill |
| `disabled-text` | `#5F687A` | `#8A98AD` | disabled control text |

The Rust built-in palette is the source of truth for these values in
`crates/apex-core/src/apf.rs`; Kotlin mirrors it in `ApexLanguage.kt`.

## State recipes

Interaction, validation, and selection are separate axes. This first slice
implements the **interaction** axis for buttons, text fields, list/checklist
rows, and the data table; **selection** is implemented for rows and the data
table, and an opt-in invalid binding covers text-field errors. Disabled-row
masks apply to list, checklist, table, and datatable rows.

### Buttons

| Role | Rest | Hover | Pressed | Foreground | Border |
|---|---|---|---|---|---|
| `primary` | `accent` | `accent-hover` | `accent-pressed` | `on-accent` | fill |
| `secondary` | `surface` | `surface-muted` | `selection` | `text` | `border-strong` |
| `quiet` | transparent | `accent-subtle` | `selection` | `accent-text` | transparent |
| `destructive` | `danger-solid` | `danger-hover` | `danger-pressed` | `on-danger` | fill |

- **Disabled:** all roles use `disabled-surface` + `disabled-text`. No whole
  control opacity. A disabled button is not focusable.
- **Focus:** a 2px `focus-ring` remains visible against the page/surface; focus
  can be reached and activated from the keyboard (Space/Enter).
- **Fallback:** a themed button without a role uses `secondary`. A plain
  unstyled button in a future themed app therefore still looks intentional.
- **Size:** 44pt control height on desktop, 48dp minimum touch target on
  Android, 6pt/6dp control radius, 16pt/16sp label.
  Action buttons use 2px less vertical padding in the button-density trial
  (see below).

### Text fields

Rest uses `surface` with a `border-strong` outline and `text` foreground.
Focused uses the same field with a 2px `focus-ring`; a disabled field uses
`disabled-surface`, `disabled-text`, and a readable `border`. Hints use
`text-muted`. The APL `enabled "state"` binding now works on text fields as
well as buttons.

An invalid field uses a `danger` border (2px on desktop) over a
`danger-subtle` surface. Add the APL `invalid "state"` binding to a
`textfield`; a true boolean sets the state. Disabled wins over invalid, and a
valid submit can clear it. Both hosts share the treatment; Control Sheet's
empty Submit demonstrates it.

Add `warning "state"` to a text field for a 2px `warning` border over
`warning-subtle`; invalid wins over warning, and disabled wins over both. Add
`helper "text_state"` for a 12px message directly below the field: it uses
`text-muted` normally, `warning` in warning state, `danger` invalid, and
`disabled-text` when disabled. `helper` must name a text state variable and
`warning` a boolean state variable. Theme Lab starts its input in warning state
with a helper, switches to an error helper on an empty Submit, and clears both
on a valid Submit.

### Images and thumbnails

- Thumbnail rest uses a 1px `border`; hover uses `border-strong`.
- The selected thumbnail uses a 2px `accent` ring. A keyboard focus ring uses
  `focus-ring` when the tile is focused.
- Thumbnails accept the same `disabled "mask"` as rows: disabled tiles are
  dimmed, use `disabled-text` for their label, and ignore clicks. The selected
  preview is the bound `image`; its empty/decode errors use `text-muted`.
- **Thumbnail default:** desktop tiles are a fixed **176×116** (5 across at the
  960px Gallery window with 8px gutters); Android uses exactly two equal-width
  columns of **3:2** cover tiles (about 181×121dp on the phone). Every image in
  a grid is cover-cropped to the same box, never letterboxed.
- The filename under the image is primary `text` at weight 600, with no extra
  gap before the 10px `text-muted` info row. That row shows dimensions on the
  left and compact file size on the right (for example `625 × 350` and
  `37.5 KB`). Disabled tiles dim the whole tile.
- The image preview scroll area cannot collapse below its viewport floor:
  220px by default, and **360px in Theme Lab** (520px maximum in both). The
  preview therefore remains a useful visible height at the bottom of a long
  page instead of shrinking to leftover outer-scroll space.

### Data table rows

- Rest: `surface`; divider: `border`; header text: `text-muted` (12px/600).
- Hover (desktop): a small controlled state layer over the row.
- Selected: `selection` fill, `selection-text`, a 3px `accent` leading mark,
  and a `border-strong`/`accent` outline on Android cards.
- Keyboard focus: 2px `focus-ring` around the table; Up/Down/Home/End/Page
  Up/Page Down move selection; Enter emits the table action.
- **Row hit target:** the whole row surface selects on a click/tap; clicking a
  row button selects that row first and then performs that button action once.
  Applied to both `datatable` and the older task-shaped `table` on both hosts.
- **Disabled rows:** add `disabled "mask"` to a `list`, `checklist`, `table`, or
  `datatable`. The mask is a boolean list with one flag per row. True rows use
  `disabled-surface` / `disabled-text`, ignore hover and activation (select,
  toggle, cycle, delete, Enter), and are skipped by keyboard navigation.

## Control shape — 6px default

On 2026-12-29 the Control Sheet default moved from 8 to 4 for a trial and is
now **6** for control corners. Cards stay at 12 and sheets at 16. This is the
host-side default; an APF `format` may override the button/text-field corner
with `radius "0".."24"` (integer).

| Role | Value | Applied to |
|---|---:|---|
| control | 6 | Buttons, text fields, list/checklist rows, data-table rows and narrow cards, task-table rows/badges, appearance choices |
| card | 12 | Data-table container, task-table and notice cards |
| sheet | 16 | Reserved baseline value; not used by Control Sheet |

The themed renderer now routes all control surfaces through one constant:
`THEMED_CONTROL_RADIUS` in `crates/apex-core/src/view.rs` (and egui widget visuals for
selectable rows) and `ControlCornerRadius` in
`platforms/android/app/src/main/java/net/kuyawa/apex/BrowserUi.kt`. These baseline
constants are now backed by `design/geometry.json`, and an individual format
may add a `radius` override for buttons and text fields. Unthemed/v1 packages
keep their old literal radii.

**The 4 → 6 change took exactly two code edits:** `THEMED_CONTROL_RADIUS`
`4 → 6` and `ControlCornerRadius` `4.dp → 6.dp`, plus the docs and captures. No
layout or per-control edits were needed. The token now appears at **12 Rust
and 15 Kotlin sites**.

**The first 8 → 4 pass was not a one-place change:** only custom buttons and
text fields used the Rust constant, while cards, list/check rows, task-table
rows/chips and several Android controls carried hardcoded radii (8, 9, 12,
and egui's widget default 6). That pass established the two host constants;
the host pair still needs parity tests; shared geometry and per-format radius
overrides arrived later.

### Button density trial — action buttons only

On 2026-12-29 the action buttons in the `button` roles (Count +1, Reset count,
Restore list, Clear list, Invalid index, Disabled, Submit) lost **2px of padding
above and below**; left/right padding is unchanged. Toolbar choices, task-table
buttons, and text fields are not part of this change.

- **macOS:** the fixed action-button box went from 44pt to 40pt
  (`THEMED_BUTTON_HEIGHT = THEMED_CONTROL_HEIGHT - 4.0`). Width stays
  `text + 32pt`; the text stays centred. A square button uses the same 40pt
  height for both axes.
- **Android:** `ThemedButton` vertical padding went from 12dp to 10dp, with
  horizontal padding kept at 16dp. The 48dp minimum height is retained. Measured
  fill height on the 440dpi phone went from 142px to 132px (51.6dp to 48dp);
  width stayed 304px.

The unchanged reference controls measured **30pt** high on macOS (Appearance
choices and task-table Mark done / Reopen buttons); the field keeps its 44pt
base. See `control-sheet-v2-trim-*.png` in `docs/images/`.

## Data table contract

`datatable` remains a semantic control, not a composition of labels. In the
first themed slice it has:

- four or more text columns from a header string and parallel text-list
  bindings;
- a real row list (Control Sheet has eight workstreams, not placeholder
  furniture), with selection state and an `onselect` action;
- desktop: equal-width columns, sticky header area above the row scroll,
  `surface` card, 42pt rows, and an internal vertical scroll. The general
  default shows eight rows at 336pt; Control Sheet and Theme Lab opt into a
  compact four-row 168pt viewport;
- narrow/Android: each record becomes a labelled card under the 640dp breakpoint;
  touch rows are at least 48dp high;
- empty copy supplied by the app; no ToDo-specific fallback;
- a whole-row accessible control carrying the header:value pairs.

The older task-shaped `table` remains in Control Sheet as a separate coverage
node. It keeps its priority badge/cycle, mark-done/toggle, and delete actions.

## Theme switching and scope

- Theme and contrast UI is app-authored chrome. No host Appearance bar is
  inserted; an app places ordinary `button` nodes with `icon "theme"` /
  `icon "contrast"` and the reserved `apex.theme.cycle` / `apex.theme.toggle_contrast`
  actions where it wants them. AppView supplies the control state, artwork,
  and action dispatch.
- `System` is the default. Choosing a mode changes the resolved palette in
  place; runtime state, selection, and scroll state are not remounted. Both
  hosts remember the chosen mode per app ID (see below).
- The Android host theme sets `android:forceDarkAllowed=false`: MIUI 12.5's
  force-dark pass rewrote Compose label colors after a theme switch. The
  semantic palette and app-authored controls own theming; system bars follow
  the effective mode.
- Host chrome uses the built-in palette; app overrides affect app content.
- The host persists a **user-selected** Light/Dark override per app ID across
  launches. macOS stores it in
  `~/Library/Application Support/APEX/theme-preferences.json`; Android uses
  SharedPreferences `apex.theme-preferences`. When there is no choice, a
  manifest `themeHint` (`"light"` or `"dark"`) supplies the default. Explicit
  user choices (including System) win over the hint. For an app without a
  hint, System removes the entry; for a hinted app, selecting System stores
  `"system"` so the hint can be rejected. The preference is loaded when an app
  enters Review/Run and takes effect before it draws. An app still cannot lock
  the theme.
- Both hosts also expose a host-level **High contrast** toggle (default off,
  persisted; not per-app). It layers stronger neutral tokens over Light or
  Dark: pure black/white text and backgrounds, stronger borders, focus rings,
  selection and disabled pairs. It is applied after app overrides for the
  tokens in the high-contrast set; app accent choices elsewhere remain. macOS
  stores it in `high-contrast.txt`; Android uses the `__high_contrast__`
  boolean in `apex.theme-preferences`. Tests require 7:1 for core
  high-contrast text and outlines.
- **Reduced motion:** the current hosts use discrete state changes only; no
  implicit animations or transitions are present. Theme and screen changes
  are immediate, so there is no motion preference to disable in this slice.
- Typography: the macOS host loads the system sans face for themed apps and
  applies weight 600 through its `wght` variation. Android uses its system
  Compose font and `FontWeight.SemiBold`. Unthemed apps keep the previous
  egui font and rendering.
- Automated checks: Rust tests assert WCAG AA contrast for the core text and
  status pairs in both palettes, focus-ring and strong-border contrast >= 3:1,
  and parse-time rejection of unknown tokens/roles/weights. Kotlin tests cover
  token parsing, overrides, roles, weights, and Control Sheet's opt-in.

## Shared geometry contract

`design/geometry.json` is the canonical host geometry file. It defines the
control radius (6), card radius (12), desktop control height (44), compact
desktop action height (40), Android touch target (48), and desktop table row
height (42). Rust `crates/apex-core/src/geometry.rs` and Kotlin `HostGeometry` both have tests
that compare their constants with this file.

The same file now carries a shared spacing scale: `space-xs` 4, `space-sm` 8,
`space-md` 12, `space-lg` 16, `space-xl` 24, `space-2xl` 32. The existing row
gap, stack gap, thumbnail gutter, and screen gutter use those values. An
elevation ladder is also defined: `elevation-flat` 0, `elevation-raised` 1,
`elevation-overlay` 2. Elevation is currently a semantic layer ranking; host
surfaces still use borders as their visible separation (no shadow pass).
Per-component geometry overrides remain follow-up work.

## Shared theme libraries

`design/theme_libraries.json` is the host-shipped catalog of reusable theme
libraries. An `apx-proto-1` manifest can select one with
`"themeLibrary": "violet"`. Both hosts merge the library's Light and Dark
overrides underneath the app's own theme overrides (app overrides win) and
treat the app as themed. Unknown names are load errors.

The current `violet` library replaces the accent family, focus ring, and
selection colors with contrast-checked violet values. Hello selects `violet`
and uses `accent-text` for its title. Rust and Kotlin parity tests compare their
library tables with the canonical JSON.

## Future refinements

These are beyond the completed design-system gap workstream; scripts still set the invalid/warning states.

- Bound text-field helper text and warning fields are implemented. Automatic
  constraint validation (for example required/pattern rules) remains open;
  scripts still set the invalid/warning states.
- The host-shipped shared theme library mechanism and the `violet` library are
  implemented. Additional theme packs and general per-app token scoping remain
  future work; motion-aware behavior beyond the reduced-motion audit remains a
  future design topic.
- Per-format button/text-field radius override is implemented. Per-component
  padding/margin and elevation overrides remain open. Shared base geometry, a
  general spacing scale, and elevation layer ranks are canonical in
  `design/geometry.json`.
