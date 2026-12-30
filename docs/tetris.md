# Tetris — APX-owned rules on a generic Canvas

**App:** `Tetris` · **ID:** `net.kuyawa.tetris` · **Version:** 0.1.0
**Status:** Implemented and verified on macOS and Android.
**Package:** `apps/v2/tetris/tetris.apx`

## One canvas, no widget layout

The app is a single scene with a generic Canvas node:

```apl
scene {
    format "page"
    canvas "Tetris" {
        bind "frame"
        action "canvas_event"
        tick "ticking"
        back_when "help_on"
    }
}
```

There are no `label`, `button`, `image`, or list nodes. The Canvas contract is
described in [Canvas](canvas.md). The host supplies the replayed paint list,
events, ticks, logical-point size, and platform Back gate. It contains no
Tetris rules, board geometry, colours, tap zones, help copy, or score logic.

All of that lives in `script.aps`: the 10×20 board, 7 pieces and rotations,
collision/kicks, line clear and scoring, level timing, ghost position, the
tap-zone mapping, keyboard handling, help state, and **every visible item**.
`script.aps` builds `frame` as generic commands (`rect`, `line`, `arc`, `text`)
and handles the events from `apex.canvas.event()`.

The `format.apf` page background is the only host layout colour; the Canvas
paints its own full page frame. It is a literal-color, non-themed page, so no
theme controls are inserted. The Canvas exposes one accessible image
labelled “Tetris”; the painted regions are app-owned hit targets.

The header has no SCORE caption: the score number is right-aligned and centred
vertically with the drawn **?** help icon. The help icon scales with the header
so it is comfortably sized on both desktop and high-density mobile.

The layout is responsive: the board is a 10×20 2:5 rectangle sized from
`apex.canvas.size()`, with only a header above it. There is no bottom control row
or bottom label — the board consumes the freed height. Mac's window is 560×800
points; Android uses the full safe area in dp, mapped to physical pixels by the
generic renderer.

## Play

- **Mac keyboard:** Left/Right move, **Up rotates**, **Down hard-drops at once**,
  P pauses, Enter starts/resumes/restarts from an overlay, and R restarts.
  Escape closes the help view. H opens help.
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
  the game, not the browser. Help stops tick events while open.
- Ready, paused and game-over overlays respond to a board tap. Tapping the
  help icon does not start or rotate the game.
- The board shows a dim ghost at the landing position. Locked blocks use
  classic Tetris colours; the next piece is not previewed.
- Ten rows advance a level; gravity accelerates (`700ms` down to a `100ms`
  floor). Scoring: 1/2/3/4 lines = 100/300/500/800 × level, hard drop = +2 per
  cell. There is no soft-drop control after the control redesign.
- Wall-kick offsets are tried on rotation. Blocks lock immediately when a
  downward move collides.

## Rules implementation

The game is a single AppScript implementation shared by both hosts. It uses a
fixed cycle of the seven pieces (`bag`) plus AppScript state, helper functions,
list operations and a bounded `while` loop. Rust and Kotlin each implement only
the generic Canvas node and its command renderer.

The state lives in the APX package and survives help/Back/pause; a `ready`
event initialises the READY screen. `tick` is true only while PLAYING and help
is closed, so overlays are stable. The Android `back_when` binding is
`help_on`, which is why Back inside help is consumed by the Canvas action;
outside help the regular browser Back behaviour remains.

This removes the two host game engines and all Tetris-specific painting code
from the browser. `script.aps` is now the sole source for rules and visuals.

## Verified

- Mac: Enter starts; gravity advances; Up rotates; Down hard-drops, scores and
  spawns the next piece; tapping the drawn help icon opens help; the drawn
  BACK button returns to the in-progress game. P pause/resume is covered by
  the script tests.
- Android: the script frame renders at phone DPR; tapping the board starts;
  gravity runs; tapping help opens the instruction view; system Back and the
  drawn BACK button both return to the ongoing game without leaving the app.
- Script-level tests drive the Canvas protocol directly: ready → Enter →
  center-tap rotate → left/right column taps → lower-row hard drop → timed
  tick gravity → help/back → pause/resume, plus a full-row clear scoring 100.
- `cargo test --quiet` — 101 tests; `cargo clippy --all-targets -- -D warnings`
  clean; `./gradlew testDebugUnitTest` — 46 tests.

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
  best score yet. The generator is a fixed seven-piece cycle rather than a
  shuffled seven-bag.
- The generic Canvas slice has no images, clipping, transforms, text
  measurement, or per-region semantics yet. Normal controls remain separate
  semantic AppView nodes.
