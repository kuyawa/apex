# Canvas — generic scripted drawing

**Status:** implemented on macOS and Android; first consumer is Tetris.

Canvas is the deliberate escape hatch for custom drawing (games, diagrams,
painted surfaces). It is **not** a replacement for semantic layout controls:
labels, buttons, fields, lists and tables still belong to AppView nodes.

## APL contract

A Canvas is a leaf node with state bindings and optional accessibility text:

```apl
canvas "Tetris" {
    bind "frame"
    action "canvas_event"
    tick "ticking"
    back_when "help_on"
}
```

| Property | Meaning |
|---|---|
| text (optional) | Accessibility label. It is not drawn by the host. |
| `bind` (required) | State variable holding the frame command list. |
| `action` (required) | AppScript action called for every delivered Canvas event. |
| `tick` (optional) | Boolean state variable. While true the host sends a `tick` event about every 16 ms and repaints. |
| `back_when` (optional) | Boolean state variable. While true on Android, the phone Back button is consumed and sent to the Canvas action as a `back` event. When false, Back follows normal AppBrowser navigation. |
| `when` | Normal scene-visibility gating. |

Canvas cannot contain children or use the normal control properties (`format`,
`checked`, `select`, `submit`, and so on). It fills the available layout area.
The first slice supports one active Canvas per app.

The host owns only the surface: it allocates the rectangle, replays the draw
commands, sends input, drives ticks, and applies the platform Back gate.
Everything game-specific lives in APX state, script and commands.

## Events and builtins

An action reads the current event through `apex.canvas.event()` and the logical
surface size through `apex.canvas.size()`.

| `apex.canvas.event()` | Meaning |
|---|---|
| `["ready"]` | First event for a mounted Canvas. Build the initial frame here. |
| `["resize"]` | Logical width/height changed. |
| `["tap", x, y]` | Pointer/tap in Canvas-local logical points, top-left origin, y down. |
| `["key", name]` | `left`, `right`, `up`, `down`, `escape`, `enter`, `p`, `r`, or `h` on macOS. |
| `["tick", dt_ms]` | Sent while the `tick` state variable is true. `dt_ms` is clamped to 0–100 ms. |
| `["back"]` | Android system Back sent while `back_when` is true. |

`apex.canvas.size()` returns `[width, height]` in logical points. It is the same
coordinate system used by draw commands: macOS points and Android density-
independent pixels. The Android renderer scales commands to physical pixels;
APX code does not deal with density.

There is no polling pointer state: the event payload is the input. A click or
tap is one event. Key events exist on macOS only in this slice. Drawing does
not create semantic controls; the Canvas exposes one labelled image, and the
app owns hit-testing for its painted regions.

## Frame commands

The `bind` state variable must be a list of command lists. For example:

```text
["rect", 24, 40, 320, 600, "#081020", 12]
["text", "TETRIS", 24, 20, 44, "#c4b5fd", "lt"]
```

Commands draw in list order. All numeric arguments are integers; all colours
are `#RRGGBB` or `#RRGGBBAA` (alpha last). Coordinates are relative to the
Canvas, in logical points.

| Command | Arguments |
|---|---|
| `rect` | `x y width height color radius` — filled rounded rectangle |
| `line` | `x1 y1 x2 y2 color width` — rounded-cap line |
| `arc` | `cx cy radius start_degrees sweep_degrees color` — filled sector; sweep 360 draws a circle |
| `polygon` | `x1 y1 x2 y2 … color` — filled convex polygon (at least 3 points), colour last |
| `text` | `text x y size color anchor` |

Text anchors are two letters: horizontal `l`/`c`/`r`, then vertical
`t`/`c`/`b` (`lt` = left/top, `cc` = centre/centre, `rc` = right/centre).
Fonts are the host's proportional system font. There is no wrapping, weight
or measurement command yet.

Malformed commands are skipped; the macOS renderer also logs the frame error
and stops replaying the rest. The frame is an ordinary (immutable) AppScript
list: each event usually builds a new list and assigns it to `frame`.

## Update loop

The app calls `apex.canvas.event()` from the action named by `action`. It branches
on the event kind, mutates state, and assigns the next `frame`. Setting the
`tick` state variable to true asks the host for timer events; assigning false
stops them. The host does not interpret game states such as ready, playing or
paused.

When the Canvas first mounts, the host sends `ready`; a logical size change
sends `resize`. A `tick` is only sent while the bound state variable is true.
Canvas is available in the minimal AppScript runtime: list indexing/mutation
builtins, arithmetic/comparisons, functions, `if`, and a bounded `while`
(100,000 iterations) are enough for Tetris.

## What is not in this slice

No image commands, clipping, transforms, gradients, strokes for shapes,
text measurement/wrapping, drag/hover pointer events, multi-touch, or
per-region accessibility semantics. Normal controls should still be used for
forms and menus. A future Canvas revision can add these without changing the
existing frame/event contract.

See [Tetris](tetris.md) for the first consumer and its script.
