# Counter — the first interactive APEX prototype app

Counter shows a live integer, three AppView buttons, and three actions defined in
AppScript. It introduces prototype 1: state, action bindings in AppLayout, and a
minimal `.aps` script.

## Files

- `counter.apx` — the single-file prototype package
- `source/manifest.json` — app identity, window, entry paths, permissions
- `source/icon.png` — the 1024 px app icon shown in App Review
- `source/layout.apl` — a centered stack with a bound label and a button row
- `source/format.apf` — background, label, and button appearance
- `source/script.aps` — `count` state and the increment, decrement, and reset actions

The formats are documented in [the prototype 1 spec](../../docs/prototype-1.md).

## Open the app

From the repository root:

```sh
cargo run -- apps/counter/counter.apx
```

Click **+1**, **−1**, or **Reset** to change the displayed count.

## Edit and repack

```sh
cargo run -- apps/counter/source
python3 scripts/pack_apx.py apps/counter/source apps/counter/counter.apx
```
