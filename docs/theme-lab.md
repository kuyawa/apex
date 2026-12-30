# Theme Lab — APEX design-system state matrix

- **Status:** Implemented and verified on macOS and the physical Android phone.
- **App id:** `net.kuyawa.themelab` · **Version:** 0.2.0
- **Requires:** AppBrowser 0.2.0 or later.
- **Source:** `apps/v2/theme-lab/` · **Package:** `apps/v2/theme-lab/theme-lab.apx`

Theme Lab is a zero-permission coverage app for the design-system states. It
uses semantic formats only and declares manifest `themeHint: "dark"` so the
host's app-hint default is visible until the user chooses another appearance.

## Matrix

- Button roles: primary, secondary, quiet, destructive, disabled.
- Text fields: rest, filled, focus, warning + helper, invalid via empty Submit, disabled value.
- Messages: success, warning, danger.
- List and checklist: selected and disabled rows.
- Task table: checkbox, badge, cycle, delete selection, disabled row.
- Datatable: four columns, selection detail, two disabled rows.
- Thumbnails: four bundled sample images, one disabled, selected ring; bound
  image preview (360px minimum desktop viewport) and zoom controls.

## Verification

- macOS: opened through App Review after the new-window `open` path; Dark was
  selected from `themeHint`; button roles, field states, messages, disabled
  rows, and four sample thumbnails rendered in the state matrix capture.
- Android: opened through the debug APK path from App Review; Dark was
  selected, disabled sample dimmed, and the preview rendered.
- Package test: `crates/apex-core/tests/theme_lab_package.rs` checks the manifest hint, token
  opt-in, all eight control families, four support images, thumbnail selection,
  and the warning → error helper state transition.

Captures: `docs/images/theme-lab-macos-dark-states.png` and
`docs/images/theme-lab-android-states.png`.

## Repack

```sh
python3 scripts/pack_apx.py apps/v2/theme-lab/source apps/v2/theme-lab/theme-lab.apx
```
