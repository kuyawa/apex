# APEX default design system

**Status:** Agreed direction; not implemented.
**Started:** 2026-12-29
**Related:** [AppFormat](AppFormat.md) · [AppView](AppView.md) · [AppLayout](AppLayout.md) · [Control Sheet](control-sheet.md)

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
- Minimum control height 44; touch targets 48.
- Radius: 8 controls, 12 cards, 16 sheets.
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

No syntax is chosen for tokens, theme selection, roles, or state recipes yet.
Design the vocabulary first; then implement a narrow vertical slice.

## Theme Lab and coverage

Create a dedicated **Theme Lab / Style Guide** app and make **Control Sheet** a
visual reference. Both themes must show all states for every control type:

- buttons: primary, secondary, quiet, destructive, disabled, focused, pressed
- text field: empty, filled, focused, invalid/error, disabled
- list, checklist, table, datatable: rest, hover, selected, keyboard focus, disabled
- labels, messages, warnings, badges, error surfaces
- image and thumbnail selection
- light and dark versions on macOS and Android

Control Sheet does not currently cover every specialized node (for example
`center`, `datatable`, image and thumbnails); Theme Lab must fill the matrix.

## Delivery sequence

1. Turn this direction into a short token/component contract and a Theme Lab
   screen matrix.
2. Build Theme Lab using the current hosts where possible to settle visual values.
3. Implement built-in light/dark themes and semantic roles; extend APF for tokens
   and states; add Host theme switching.
4. Restyle Control Sheet across both themes and all states.
5. Migrate apps off repeated per-app palettes, starting with Control Sheet.
6. Add automated contrast checks and screenshot state matrices for macOS and
   Android.

## Open questions

- Final syntax and inheritance/scoping for tokens, roles and theme overrides.
- How theme selection appears in manifest/APL versus user settings.
- Whether apps may lock a theme or only state a preference.
- Curated accent presets and how hover/focus/disabled colors are derived safely.
- Exact default title sizes after visual testing; density differences for pointer
  and touch.
- High-contrast and reduced-motion behavior; custom font policy.
- Loading and readonly states where the runtime does not support them yet.
- Shared themes across apps/modules, and visual regression tooling.

## Non-goals for the first pass

Not a new repository. Not platform lookalike widgets, Material FABs, blur or
Liquid Glass. Not a custom font family, dark mode by inversion, or raw per-app
color overrides for every state. Old screenshots remain as historical records;
do not rewrite them.
