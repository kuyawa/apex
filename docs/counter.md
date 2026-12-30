# Counter v2 — second APEX design-system app

- **Status:** Implemented and visually verified on macOS and a physical Android
  phone.
- **App ID:** `net.kuyawa.counter` · **Version:** 0.2.0
- **Source:** `apps/v2/counter/` · **Package:**
  `apps/v2/counter/counter.apx`
- **Frozen baseline:** [Prototype 1 — Counter](prototype-1.md) and
  `apps/v1/counter/`
- **Contract:** [DesignTokens](DesignTokens.md)

Counter is the smallest interactive app: one integer, three actions. Retheming
it proves the default formats beyond the Control Sheet matrix without adding
new components.

## What v2 changes

- **No literal colors.** Every color in `format.apf` is a semantic token; the
  app’s own theme and contrast icon buttons cycle System / Light / Dark and
  high contrast.
- **Role hierarchy.** `+1` is `primary`, `−1` is `secondary`, and `Reset` is
  `quiet`. Rest, hover, pressed, keyboard focus, and disabled colors come from
  the shared host recipes. All three labels use weight 600 at 16.
- **Composition.** The legacy `center` stack becomes the shared `screen`
  contract: APEX eyebrow, Counter title, subtitle, `LIVE VALUE` stack, action
  row, caption, and footer. The window is 520 × 500 (was 520 × 400).
- **Stable actions.** The `count` binding and `decrement` / `reset` /
  `increment` action names are unchanged. The action row is `nowrap` with
  `fill` buttons, so the three controls stay equal-width and side by side on
  the phone instead of stacking.
- **Footer on Android:** the two `sides` labels stack below the 600dp
  breakpoint, matching the host's responsive contract.

## Screens

macOS 520 × 532 including title bar, System theme then Light:

| Dark | Light |
|---|---|
| ![Counter v2 on macOS in Dark, value 1](images/counter-v2-dark.png) | ![Counter v2 on macOS in Light, value 1](images/counter-v2-light.png) |

Xiaomi M2101K7BL, Android 11 / API 30, MIUI 12.5, 1080 × 2400 at 440dpi,
System (dark) then Light, after Reset:

| Dark | Light |
|---|---|
| ![Counter v2 on Android in Dark, value 0](images/counter-v2-android-dark.png) | ![Counter v2 on Android in Light, value 0](images/counter-v2-android-light.png) |

## Verification — 2026-12-29

| Probe | Result |
|---|---|
| Package | Loads with v0.2.0, `net.kuyawa.counter`, icon, and **No permissions requested** |
| Theme | Starts on System (dark on phone); Light and Dark both repaint all labels and controls; switching Light keeps the current value |
| Actions | macOS: +1, +1, −1 → 1; Reset → 0. Phone: +1, +1 → 2; Reset → 0 |
| Layout | macOS 520-wide action buttons equal width (149.34 each) and 40 high; phone keeps all three actions in one row at 411dp |
| Focus | Tab focus ring follows the shared host recipe; the focused button is the accessibility-focused action |
| Tokens | `counter_v2_uses_semantic_tokens_roles_and_equal_action_row` asserts the theme opt-in, roles, 600 weights, no literal colors, and the nowrap filled row |

Related: [Control Sheet v2](control-sheet.md) · [DesignTokens](DesignTokens.md)
· [DesignSystem](DesignSystem.md) · source README at
`apps/v2/counter/README.md`.
