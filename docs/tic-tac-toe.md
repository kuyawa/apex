# Tic-Tac-Toe — APEX game app

- **Status:** Implemented and verified on macOS and Android.
- **App ID:** `net.kuyawa.tictactoe` · **Version:** 0.1.0
- **Source:** `apps/v2/tic-tac-toe/` · **Package:** `apps/v2/tic-tac-toe/tic-tac-toe.apx`
- **Idea:** [#2 — Tic-Tac-Toe](app-ideas.md#2-tic-tac-toe--the-simple-game)
- **Started:** 2026-12-28

Tic-Tac-Toe is the second app from the ideas list: a zero-permission, two-player
game built with the current APL/APF/APS language. It is a deliberately small
game that forces the layout/state model to handle a square grid, dynamic
captions, disabled cells, turn changes, wins, draws, and reset.

![Tic-Tac-Toe on macOS](images/tic-tac-toe-mac.png)

![Tic-Tac-Toe on Android](images/tic-tac-toe-android.png)

![Android after an X win — all squares disabled, X 1 WINS / DRAWS 0](images/tic-tac-toe-android-win.png)

## Permission ledger

| Item | State |
|---|---|
| Manifest capabilities | `permissions: []` |
| App Review on macOS | Verified: green "No permissions requested" |
| App Review on Android | Verified: green "No permissions requested" |
| Granted capabilities | None |
| Storage / files / camera / microphone / clipboard / notifications | Not requested |

The game has no persistence; all state is in memory and reloading starts a
fresh match.

## How the game works

- The board is three `row` nodes, each with three 1:1 cell buttons. Rows use
  `nowrap "true"` so the 3×3 grid is preserved on narrow Android screens.
- Cells are buttons with a **bound caption** (`c0`…`c8`), **enabled binding**
  (`e0`…`e8`), action `play0`…`play8`, and `fill` + `square` sizing.
- `x_turn` toggles after every move. `status` is a bound label: `X to move`,
  `O to move`, `X wins!`, `O wins!`, or `Draw game!`.
- Each move action sets the cell, disables it, increments `moves`, flips the
  turn, checks all eight lines, then either updates the relevant win score or
  declares a draw after move 9. On a win, all nine `eN` flags are set false so
  the board cannot continue.
- `new_round` clears the board/flags/status but keeps the scoreboard.
  `reset_scores` zeroes X wins, O wins, and draws.
- There is no AI opponent; both players share one device.

## New runtime features introduced by this app

These were small, optional APL/AppView additions; existing apps were not
changed by using them.

### 1. Bound button captions

`button { bind "c0" action "play0" ... }` may take its caption from a text state
variable. A button needs exactly one of a text literal or `bind`. Previously
buttons rejected binding. On macOS and Android, changing `c0` from `·` to `X`
changes the accessible button name immediately.

### 2. Button `enabled` binding

`enabled "e0"` names a boolean state variable. False disables the button on
both platforms; macOS accessibility reports `AXButton disabled "X"` and Android
marks the square disabled. The `enabled` property is button-only and the
binding is type-checked as bool. Every move action also starts with an `if eN`
guard, so an accidentally invoked action cannot alter an occupied cell or
continue after a win/draw.

### 3. `nowrap` row

`row { nowrap "true" ... }` opts out of the narrow-screen vertical stacking
policy. The board stayed 3 columns on the 393dp portrait phone and in
landscape. Without it, Android stacked each board row into a vertical list.
The property is row-only; an over-wide nowrap row has no overflow policy yet.

### 4. Button `fill` and `square`

`fill "true"` on every child of a row gives equal-width columns on macOS
(using egui columns) and Android (existing row weight). `square "true"` on a
button makes its height equal its allocated width. On macOS the caption is
centered with left/right grow atoms; on Android the square button gets a
rounded-rectangle shape instead of the default pill.

## Verification

### macOS — 560 × 832 window

| Probe | Observed result |
|---|---|
| App Review | Tic-Tac-Toe, board/X icon, `net.kuyawa.tictactoe · v0.1.0`, green **No permissions requested** |
| Board | 9 buttons, each 157.34 × 157.34 px, three columns; captions centered |
| First move | Click cell 0 → caption `X`, cell disabled, status `O to move` |
| X win path | X 0, O 4, X 1, O 5, X 2 → `X wins!`, all 9 disabled, scoreboard X 1 |
| New round | Board reset to 9 blank `·` cells, status `X to move`, score kept |
| Draw path | nine valid moves → `Draw game!`, all 9 disabled, DRAWS 1 |
| Reset scores | X 1 / O 0 / DRAWS 1 → all zero; fresh round starts X to move |
| Layout | At 950px window height the caption was left-aligned and the window extended off-screen; centering and 800px height fixed both. Scroll reaches controls/scores/hint |

### Android — Redmi M2101K7BL, Android 11, portrait 1080 × 2400

| Probe | Observed result |
|---|---|
| App Review | Tic-Tac-Toe, `net.kuyawa.tictactoe · v0.1.0`, green **No permissions requested** |
| Board | Three columns of equal rounded-square cells in portrait; no row stacking |
| X win path | X 0, O 4, X 1, O 5, X 2 → `X wins!`, X score 1, all 9 text views disabled |
| New round / scores | 9 blank cells, X to move, `Reset scores` → 0/0/0 |
| Landscape | Rotated and returned; three columns remained and state survived; restored portrait |

### Automated checks

- `cargo test`: **45 passed**, including 3 Tic-Tac-Toe package tests.
- `cargo clippy --all-targets -- -D warnings`: clean.
- `cargo fmt --check`: clean.
- Android `./gradlew testDebugUnitTest`: **10 passed**.
- Android `./gradlew assembleDebug`: success.
- Both platforms installed the same APX and loaded it without permissions.

## Working log

### 2026-12-28 — Discovery

- Read idea #2 and checked the existing language: buttons rejected bound
  captions, had no enabled/disabled binding, and Android rows always stack
  below 600dp. A 3×3 grid with dynamic X/O and disabled occupied cells needs
  those seams.
- Decided to add optional button `bind`, `enabled`, `fill`, `square`, and row
  `nowrap` support rather than work around them with separate labels.

### 2026-12-28 — Implementation

1. Added fields/parsing/validation to Rust `LayoutNode` and Kotlin
   `LayoutNode`; added type checks for text caption and boolean enabled
   bindings.
2. Rendered bound button captions, `enabled` state, square/fill sizing and
   nowrap rows on both hosts. macOS centers square captions with grow atoms;
   Android uses `aspectRatio(1f)` + rounded-rectangle shape.
3. Generated the nine move actions from one template (825-line script) and
   added state/flags/new_round/reset_scores.
4. First test run found a win-detection bug: empty triples (`·`/`·`/`·`) set
   `outcome` to `·`, so O appeared to win after X's first move. Added a
   non-empty guard to each of the eight win-line checks and added an `eN` guard
   so the same move cannot run after it is disabled.
5. First macOS render: button captions were left-aligned in large square
   cells. Added left/right `Atom::grow()` for square buttons.
6. Window height reduced from 950 to 800 so it fits the screen; the existing
   desktop screen ScrollArea makes the lower controls reachable.
7. First Android render made square cells circular because Material's default
   button shape is a pill. Added a rounded-rectangle shape for square buttons.
8. Final verification: macOS X win, draw, new round, reset scores; Android
   X win, new round, reset scores, disabled cells, landscape; then restored
   portrait rotation.

## Open questions / possible redesign

- No AI opponent (it is explicitly optional in the idea).
- `nowrap` has no overflow strategy: a too-wide row will clip. In landscape
  the three column squares get very large and the board needs vertical scroll.
  A max-width/ratio constraint would be a useful future control.
- Button `fill` semantics are only designed for an all-fill row (equal
  columns); mixed fixed/fill children need a proper layout contract.
- `square` is a button-specific convenience rather than a general aspect-ratio
  layout primitive; AppFormat may eventually express this.
- Screen-reader verification was through semantics text (`X wins!`) and
  disabled states in the accessibility tree, not a spoken-talkback session.
- No persistence; reloading resets scores (intended for this game).
- Not published to kuyawa.net; no site deployment workflow in this repo.
