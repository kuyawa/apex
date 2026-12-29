# APEX default design system

**Status:** Agreed direction; first vertical slice implemented in Control Sheet
v2 (2026-12-29). The rest of the app suite is still unchanged v1.
**Started:** 2026-12-29
**Related:** [AppFormat](AppFormat.md) · [AppView](AppView.md) · [AppLayout](AppLayout.md) · [Control Sheet](control-sheet.md) · [Token contract](DesignTokens.md)

## Why this exists

Apps currently carry their own copies of a format palette. Changing the cyan
accent to blue in the Gallery meant editing six app formats plus two hosts.
Hover, focus, selection and disabled states are runtime behavior with ad hoc
colors, and not every state is covered. The default app should look intentional
before an app author chooses any styling.

The agreed direction: **appearance is a platform default first and an app
override second**.

## Position

Take the strongest parts of familiar systems without copying their chrome:

- **macOS / iOS:** hierarchy, restraint, generous spacing, large readable type,
  a clear primary action, convention only where interaction needs it.
- **Material:** semantic tokens, explicit state layers, accessible targets and
  predictable components.
- **APEX:** one coherent visual identity across platforms. No platform-specific
  widget lookalikes as the default.

## Baseline starting points

These are starting values to validate in a Theme Lab, not final constants.

### Typography

- System sans-serif stack.
- Body **16** (line height about 24); secondary **14**; caption **12** minimum.
- Section heading **20** (600); screen title **28–30** (600).
- Weights 400 and 600 only. No screen title at 40.

### Space, targets and shape

- 4px base grid: 8 / 12 / 16 / 24 / 32 / 48.
- 24px desktop gutter, 16px phone gutter.
- Control height 44 baseline; the current action-button trial trims 2px from
  top and bottom (40pt desktop). Touch targets stay 48dp.
- Radius: **6 controls** (current, 2026-12-29; tried 8 → 4 → 6), 12 cards,
  16 sheets. Control radius is a host-side default, not an APF property yet.
- Dark surfaces separate by tone and 1px border. Subtle shadows belong to light
  surfaces; avoid glow and arbitrary elevation.

### Color roles

Use roles, not raw colors, in layout. Starting roles:

- `background`, `surface`, `surface-raised`, `text`, `text-muted`, `border`
- `accent`, `accent-subtle`, `accent-text`, `on-accent`
- `danger`, `warning`, `success`, each with a subtle background and readable text
- `focus-ring`, `selection`, `disabled-surface`, `disabled-text`

Current blue reference tokens from the palette fix: action fill **#2563EB**,
on-action **#FFFFFF**, accent text on dark **#60A5FA**. Do not use `#2563EB` as
small text on the dark background. Build light and dark from the same role
names. Do not apply opacity to an entire disabled control; give it readable
disabled foreground/background tokens.

### State model

Do not flatten all states into one list. Separate three axes:

- **Interaction:** rest, hover, pressed, focused, disabled
- **Validation:** normal, error, warning
- **Selection:** unselected, selected

Focus must have a visible ring. Error needs text or an icon, not color alone.
Hover and pressed use controlled state layers. Disabled text must still be
legible. All interactive controls need keyboard-visible focus.

Accessibility baseline: WCAG 2.2 AA contrast for text (4.5:1 normal text, 3:1
large text), 3:1 for focus indicators against adjacent colors, no meaning by
color alone, and respect reduced motion.

## Runtime architecture

1. **Built-in default themes** (`light` and `dark`) ship with AppView, using the
   same semantic token names.
2. **Layouts use semantic roles** — primary action, quiet action, destructive
   action — not raw colors. A plain button with no app styling must already look
   right.
3. **APF is the override layer.** An app can change an accent or replace the
   theme without redefining every state. Format definitions must grow beyond
   today's static `background` / `color` / `size` fields to semantic tokens and
   state recipes.
4. **Theme switching is a host feature:** System / Light / Dark, plus an app
   preference and a user override. Switching themes must preserve app state and
   not remount it.
5. Both Rust and Kotlin AppView implementations must share the same behavior.

The first slice chose the syntax and component roles in
[DesignTokens](DesignTokens.md): token names for semantic colors, a `role` on
button formats, `weight` 400/600, and theme blocks for token overrides. It is a
contract, not a full component catalogue; the text-field invalid state is in,
but the wider validation matrix remains open. The host now remembers its
chosen Light/Dark override per app and honors a manifest `themeHint` as a
default when no user override exists.

## Theme Lab and coverage

A dedicated **Theme Lab / Style Guide** app is not created yet. In the first
slice, Control Sheet v2 is the live visual reference; Counter v2 repeats the
default on a simple interactive app, and ToDo v2 is the default-first
workspace proof (ordinary labels/fields/table styles omitted where the theme
defaults suffice). The full matrix should eventually show both themes and all
states for every control type:

- buttons: primary, secondary, quiet, destructive, disabled, focused, pressed
- text field: empty, filled, focused, invalid/error, disabled
- list, checklist, table, datatable: rest, hover, selected, keyboard focus, disabled
- labels, messages, warnings, badges, error surfaces
- image and thumbnail selection
- light and dark versions on macOS and Android

Control Sheet v2 now covers the generic `datatable`, button roles, disabled
fields and rows, selection, focus, and a bound field invalid state. It still
does not cover every specialized node (for example `center`, image, and
thumbnails). Theme Lab must fill the matrix.

## Delivery sequence

1. **Done for the first slice:** token/component contract in
   [DesignTokens](DesignTokens.md).
2. **Partial:** Control Sheet v2 is the rendered matrix; Counter v2 and ToDo v2
   are two further themed proofs; a separate Theme Lab is still to do.
3. **Partial:** built-in light/dark palettes, token references, roles, button
   and focus recipes, and host System/Light/Dark switching exist. The host
   persists the chosen theme per app and honors a manifest hint by default;
   text-field invalid state and a High contrast toggle are covered.
4. **Partial:** Control Sheet v2, Counter v2, and ToDo v2 are restyled on both
   hosts; not every state is covered.
5. **Done for all v2 apps:** Control Sheet, Counter, ToDo, Theme Lab, Hello,
   Tic-Tac-Toe, Gallery, Expense Ledger, Expenses Database, and ToDo 2 use
   tokens with no literal palette. `apps/v1/` remains frozen.
   until review.
6. **Partial:** Rust contrast tests and parser/action tests exist. Android
   has parser/contract tests. Screenshot matrices are being added with the
   first slice, not yet automated.

## Open questions

- Final syntax and inheritance/scoping for tokens, roles and theme overrides.
- How theme selection appears in manifest/APL versus user settings.
- Whether apps may lock a theme or only state a preference.
- Curated accent presets and how hover/focus/disabled colors are derived safely.
- Exact default title sizes after visual testing; density differences for pointer
  and touch.
- Custom font policy and future motion; the host High contrast toggle and the
  current zero-animation behavior are settled in the implementation.
- Loading and readonly states where the runtime does not support them yet.
- Shared themes across apps/modules, and visual regression tooling.

## Non-goals for the first pass

Not a new repository. Not platform lookalike widgets, Material FABs, blur or
Liquid Glass. Not a custom font family, dark mode by inversion, or raw per-app
color overrides for every state. Old screenshots remain as historical records;
do not rewrite them.
