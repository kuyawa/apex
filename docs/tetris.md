# Tetris — a fully custom-drawn game

**App:** `Tetris` · **ID:** `net.kuyawa.tetris` · **Version:** 0.1.0
**Status:** Implemented and verified on macOS and Android.
**Package:** `apps/v2/tetris/tetris.apx`

## One canvas, no widget layout

The whole app is a single scene containing:

```apl
canvas "tetris" { }
```

There are no `label`, `button`, `image`, or list nodes in the app. The host's
`canvas "tetris"` preset draws the **TETRIS** name, score number, lines/level,
board, blocks, ghost piece, tap-zone cues, help icon, help view, and overlays
directly with a painter. It is a literal-color, non-themed canvas page, so no
Appearance bar is added above it. On Android the Canvas exposes one content
description; Mac exposes the board and help button through accessibility
without rendering native widgets.

The header has no SCORE caption: the score number is right-aligned and centered
vertically with the drawn **?** help icon. The help icon scales with the header
so it is comfortably sized on both desktop and high-density mobile instead of
using a desktop-pixel cap.

The layout is responsive: the board is a 10×20 2:5 rectangle sized from the
available window, with only a header above it. There is no bottom control row
or bottom label — the board consumes the freed height. Mac's window is 560×800;
Android uses the full safe area.

## Play

- **Mac keyboard:** Left/Right move, **Up rotates**, **Down hard-drops at once**,
  P pauses, Enter starts/resumes/restarts from an overlay, and R restarts.
  A/D are also aliases for left/right.
- **Touch (and mouse):** at PLAYING the **two left-most columns** move left and
  the **two right-most columns** move right. The **lower two rows** hard-drop;
  tapping anywhere else on the board rotates. The lower-row zone wins if it
  overlaps a side column.
- Two translucent semicircles at the vertical center of the left/right edges
  are the visual move cues and point outward. They mark the side zones; the
  entire two-column zones accept the tap, not just the semicircle art.
- The drawn **?** help icon at the top opens a `HOW TO PLAY` instructions view
  with a drawn **BACK** button. Tap BACK or press Escape to close it. On
  Android, the phone's system Back button closes the help view and returns to
  the game, not the browser. Help pauses the ticker while open.
- Ready, paused and game-over overlays still respond to a board tap. Tapping
  the help icon does not start or rotate the game.
- The board shows a dim ghost at the landing position. Locked blocks use
  classic Tetris colors; the next piece is not previewed.
- Ten rows advance a level; gravity accelerates (`700ms` down to a `100ms`
  floor). Scoring: 1/2/3/4 lines = 100/300/500/800 × level, soft drop = +1 per
  cell, hard drop = +2 per cell.
- Simple wall-kick offsets are tried on rotation. Blocks lock immediately when
  a downward move collides.

## Rules implementation

The game is host-owned and deterministic for a given seed:

- **Rust:** `src/tetris.rs`, wrapped by the custom-drawn node in `src/view.rs`.
  A mutex-held session lives for the app instance and resets when AppBrowser
  switches state.
- **Android:** `HostTetris.kt` holds the same rules and a Compose-observable
  version counter; `TetrisNode` in `BrowserUi.kt` runs a 16ms ticker and draws
  with Compose Canvas.
- The ticker only advances when PLAYING, so pause and the READY/GAME OVER
  overlays are stable.
- Both engines use the same 7 tetromino definitions, rotations, ghost position,
  line-clear/score table, gravity, and input actions.

## Verified

- Mac: Enter starts; the enlarged board has the two translucent side cues
  pointing outward; Up rotates and Down drops immediately (score 0 → 4). The
  drawn “?” opens the `HOW TO PLAY` view; its drawn BACK button and Escape
  both return to the game.
- Android: the board tap starts; left-zone tap moved the I-piece from columns
  3–6 to 2–5; right-zone tap moved it right, a center tap rotated it, and a
  lower-two-row tap hard-dropped it (score 0 → 22). The top “?” opens the
  drawn help view; its BACK button closes it, and the phone's system Back key
  closes help back to the Tetris READY screen instead of AppBrowser Home.
- Both helpers and status labels remain painted text inside the Canvas; the
  layout still has no label/button/image nodes.
- `cargo test --quiet` — 102 tests; `cargo clippy --all-targets -- -D warnings`
  clean; `./gradlew testDebugUnitTest` — 40 tests.

## Screenshots

Android (phone, 1080×2400) READY, playing with cues, and help:

![Tetris READY on Android](images/android-tetris-ready.png)
![Tetris playing on Android](images/android-tetris-playing.png)
![Tetris help view on Android](images/android-tetris-help.png)

Mac (560×832 window) READY, playing with cues, and help:

![Tetris READY on Mac](images/mac-tetris-ready.webp)
![Tetris playing on Mac](images/mac-tetris-playing.webp)
![Tetris help view on Mac](images/mac-tetris-help.webp)

## Limits / next

- No next-piece preview, hold slot, sound, vibration, animations, or persisted
  best score yet. The generator is a simple per-piece LFSR rather than a
  seven-bag.
- This is a host preset rather than a generic scripted canvas API: `canvas`
  currently accepts only `"tetris"`. A future generic Canvas control can reuse
  the same host-backed game loop and drawn-input pattern.
