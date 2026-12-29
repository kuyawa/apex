# Control Sheet v2 — APEX design-system reference

Control Sheet v2 is the first app to consume the semantic default theme. It
keeps the coverage purpose of [v1](../../v1/control-sheet/README.md) and is
also the visual reference for the design baseline: semantic colors, button
roles, keyboard focus, disabled states, and a real desktop data table.

The app is `net.kuyawa.controlsheet` v0.2.0 and still requests **no
permissions**.

Open it with **AppBrowser 0.2.0 or later**; the host version is shown on the
AppBrowser home screen. AppBrowser 0.1.0 predates semantic token parsing and
cannot load this package.

## Open it

```sh
cargo run -- apps/v2/control-sheet/control-sheet.apx
```

The macOS host shows an **Appearance** bar above the sheet with System,
Light, and Dark. On Android the equivalent THEME bar is above the app. Switch
themes there; the app runtime, selection, and scroll state stay put.

## What v2 changes

- All literal palette colors are replaced by tokens from
  [DesignTokens](../../../docs/DesignTokens.md).
- Buttons use `role` — primary, secondary, quiet, destructive — and the
  runtime supplies rest, hover, pressed, focus, and disabled colors.
- Labels use the system sans-serif face with 600 weight for titles, section
  headings, and button labels. Sizes: 30 title, 20 section, 16 body/control,
  14 data table, 12 caption.
- Text fields have a visible border and keyboard focus ring; disabled fields
  use explicit disabled tokens instead of opacity.
- The new `datatable` has eight real four-column workstream rows, selection,
  hover/keyboard focus on desktop, a fixed header, and an internal scroll.
- A standalone Theme Lab is still future work; this app covers the first
  vertical slice.

The v1 task-shaped `table` remains below the list and checklist as a coverage
node. It is themed but keeps its priority cycle, done toggle, and delete
actions.

## Files

- `control-sheet.apx` — packed v2 package
- `source/manifest.json` — `net.kuyawa.controlsheet`, version 0.2.0
- `source/layout.apl` — the themed coverage layout, led by the data table
- `source/format.apf` — tokens, roles, weights
- `source/script.aps` — dataset, selection, counters, field submit, list,
  checklist, and task-table actions
- `source/icon.png` — the sliders mark

## Edit and repack

```sh
python3 scripts/pack_apx.py apps/v2/control-sheet/source apps/v2/control-sheet/control-sheet.apx
```

The implementation record is in
[docs/control-sheet.md](../../../docs/control-sheet.md).
