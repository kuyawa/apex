# Tic-Tac-Toe — APEX game app

The second app from the [app ideas](../../docs/app-ideas.md): a zero-permission,
two-player Tic-Tac-Toe built entirely with APL/APF/APS.

## Files

- `tic-tac-toe.apx` — packed APEX package
- `source/manifest.json` — `net.kuyawa.tictactoe`, version 0.1.0
- `source/layout.apl` — three nowrap rows of square cell buttons
- `source/format.apf` — warm paper-arcade palette
- `source/script.aps` — state, nine move actions, win/draw logic, scores
- `source/icon.png` — board/X icon

Full implementation record: [docs/tic-tac-toe.md](../../docs/tic-tac-toe.md).

## Open it

```sh
cargo run -- apps/tic-tac-toe/tic-tac-toe.apx
```

On Android, open the local APX from AppBrowser's file picker. The manifest has
`permissions: []`.

## Repack

```sh
python3 scripts/pack_apx.py apps/tic-tac-toe/source apps/tic-tac-toe/tic-tac-toe.apx
```

## Game rules

X always starts. Tap an empty square; occupied squares become disabled.
Three in a row wins and disables the whole board. New round keeps the
scoreboard; Reset scores zeroes it. State is in memory only.
