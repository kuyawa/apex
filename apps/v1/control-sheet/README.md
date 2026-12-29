# Control Sheet — APEX runtime coverage demo

Control Sheet is the first app built from the [app ideas](../../docs/app-ideas.md):
a deliberately small app that exercises the current APL, APF, APS, and AppView
surface on macOS and Android.

It is a regression fixture, not a product. It requests **no permissions**; the
current manifest has `permissions: []`.

## Files

- `control-sheet.apx` — packed prototype package (zip archive)
- `source/manifest.json` — `net.kuyawa.controlsheet`, version 0.1.0
- `source/layout.apl` — the coverage layout
- `source/format.apf` — colors, sizes, and backgrounds
- `source/script.aps` — counters, text echo, list/checklist/table state
- `source/icon.png` — sliders mark used in App Review

The implementation record — every feature tried, its result, permission
status, and unresolved issues — is in
[docs/control-sheet.md](../../docs/control-sheet.md).

## Open it

From the repository root:

```sh
cargo run -- apps/control-sheet/control-sheet.apx
```

Or open it from Finder with AppBrowser, or use the local file on Android.

## Edit and repack

```sh
python3 scripts/pack_apx.py apps/control-sheet/source apps/control-sheet/control-sheet.apx
```

## What it covers

- labels (literal, bound, long, big integer, boolean, default and partial formats)
- buttons, counter/reset, text submit and empty submit
- list selection, clear-to-empty and restore
- checklist row selection and checkbox toggles
- table badge cycle, select, toggle, delete, and empty state
- an intentional out-of-range list lookup that should fail without committing
- responsive rows, a footer `sides` block, header/footer, stack, and page scroll

`center` is not used: the desktop and Android renderers currently give it
different semantics. The table is still ToDo-shaped, and some empty-state text
is inherited from ToDo — both are recorded as redesign questions.

The app window is 1100 × 800 on desktop. Verified on macOS and on the Android
phone: zero-permission App Review, counter, text entry with the IME open,
list, checklist, table, empty state, invalid-action dialog, scrolling, and
landscape rotation. The implementation record has the full dated evidence and
remaining design questions (nested list scrolling, `center`, ToDo-shaped
empty copy, and publishing).
