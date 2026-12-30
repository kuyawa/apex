# Counter — live integer on the APEX default design

Counter is the smallest interactive APEX app: one live integer, three buttons,
and three AppScript actions. The v2 migration keeps that behavior while adopting
the default semantic theme.

## Files

- `counter.apx` — the packed package (version `0.2.0`)
- `source/manifest.json` — app identity, window, entry paths, permissions
- `source/icon.png` — the app icon shown in App Review
- `source/layout.apl` — screen header, centered value stack, equal-width action row
- `source/format.apf` — semantic tokens, typography weights, button roles
- `source/script.aps` — `count` state and the increment, decrement, reset actions

## Design

- Page uses `background`; all text resolves through the built-in light/dark
  palette. There are no literal colors.
- `+1` is `primary`, `−1` is `secondary`, and `Reset` is `quiet`; hover, pressed,
  keyboard focus, and disabled states come from the host.
- The window grows from 400 to 500 high to hold the full screen composition.
- `screen` matches the Control Sheet v2 contract on both hosts. The action row
  is `nowrap` with `fill` buttons so all three controls stay equal-width and
  side by side on the phone.

See the shared contract in [DesignTokens](../../docs/DesignTokens.md) and the
live proof in [Control Sheet v2](../../docs/control-sheet.md).

## Open the app

From the repository root:

```sh
cargo run -- apps/v2/counter/counter.apx
```

Click **+1**, **−1**, or **Reset** to change the displayed count; use the host
theme icon button for System / Light / Dark and the contrast icon button for
high contrast.

## Edit and repack

```sh
cargo run -- apps/v2/counter/source
python3 scripts/pack_apx.py apps/v2/counter/source apps/v2/counter/counter.apx
```
