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
`canvas "tetris"` preset draws the **TETRIS** name, score, lines/level, board,
blocks, ghost piece, overlays, instruction line, and six controls directly with
a painter. It is a literal-color, non-themed canvas page, so no Appearance bar
is added above it. On Android the Canvas exposes one content description; Mac
exposes the same board and six control labels through accessibility without
rendering native widgets.

The layout is responsive: the board is a 10×20 2:5 rectangle sized from the
available window, with a header above it and a six-button control row below.
Mac's window is 560×800; Android uses the full safe area.

## Play

- **Keyboard (Mac):** arrows or WASD move/rotate, Space hard-drops, P pauses,
  Enter starts/resumes/restarts from an overlay, R restarts.
- **Pointer/touch:** the six drawn pads are left, rotate, right, soft drop,
  hard drop, pause. Tapping the board starts at READY, rotates while PLAYING,
  resumes when PAUSED, and starts a new game after GAME OVER.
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

- Mac: ready overlay → Enter starts → gravity advances → left/up/space move,
  rotate and hard-drop into the score (stopped at 28 during keyboard test) →
  P shows the drawn PAUSED overlay. Drawn Pause/Rotate controls also answered
  accessibility clicks.
- Android: board tap starts, pieces fall with a ghost, rotate/right/left/
  pause/hard-drop pads hit their drawn rectangles; Pause shows the PAUSED
  overlay and resumes; hard drop changed the board and score. A live run
  reached score 24 with several locked pieces before the test moved on.
- Android layout screenshot before play and after block placement; Mac ready
  and playing screenshots show the fully drawn page.
- `cargo test --quiet` — 101 tests; `cargo clippy --all-targets -- -D warnings`
  clean; `./gradlew testDebugUnitTest` — 39 tests.

## Screenshots

Android (phone, 1080×2400) READY, playing and paused:

![Tetris READY on Android](images/android-tetris-ready.png)
![Tetris playing on Android](images/android-tetris-playing.png)
![Tetris paused on Android](images/android-tetris-paused.png)

Mac (560×832 window) ready and playing:

![Tetris READY on Mac](images/mac-tetris-ready.webp)
![Tetris playing on Mac](images/mac-tetris-playing.webp)

## Limits / next

- No next-piece preview, hold slot, sound, vibration, animations, or persisted
  best score yet. The generator is a simple per-piece LFSR rather than a
  seven-bag.
- This is a host preset rather than a generic scripted canvas API: `canvas`
  currently accepts only `"tetris"`. A future generic Canvas control can reuse
  the same host-backed game loop and drawn-input pattern.
