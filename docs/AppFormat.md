# AppFormat — APF

**Status:** Seed — first semantic color/role slice implemented
**Artifact:** AppFormat (`.apf`)
**General record:** [ARCHITECTURE.md](../ARCHITECTURE.md) — ADR-001, ADR-003, ADR-005
**Related:** [AppView](AppView.md) · [AppLayout](AppLayout.md) · [AppScript](AppScript.md) · [AppModules](AppModules.md)

**Default baseline:** [Default design system](DesignSystem.md)

**First slice:** [Token contract](DesignTokens.md)

**Prototypes:** [0](prototype-0.md) · [0 design notes](prototype-0-design.md) · [1](prototype-1.md) · [2](prototype-2.md)

## Purpose

AppFormat describes the **appearance** of an app: themes, control states, design tokens, and formatting. Appearance is separate from structure (APL) and behavior (AppView/APS).

## Accepted direction

- APEX draws all AppView controls, so APF can give apps a uniform look across platforms.
- APF supplies themes, tokens, and state variants rather than a document styling cascade.
- Control behavior and semantic roles belong to AppView. APF changes appearance without changing what a control does.
- APF is part of the APX and travels with its module.

## Implemented APF — first slice

Both hosts parse the same format and theme vocabulary.

```text
theme "dark" {
    token "accent-text" "#93c5fd"
}

format "page" {
    background "background"
    color "text"
    size 16
    weight 400
}

format "primary_button" {
    role "primary"
    size 16
    weight 600
}
```

- `background` and `color` take a `#rrggbb` literal or a semantic token name
  (`background`, `surface`, `text`, `accent`, `focus-ring`, …). The complete
  built-in set, with light/dark values, is in [DesignTokens](DesignTokens.md).
- `theme "light" | "dark"` overrides individual built-in tokens with
  `token "<name>" "#rrggbb"`. Only built-in token names are accepted for now.
  One block per mode; duplicate tokens are rejected.
- `size` is unchanged. `weight` is new and accepts only 400 or 600.
- `role` accepts `primary`, `secondary`, `quiet`, or `destructive` (with
  `danger` as an alias). In this slice the runtime consumes roles on buttons;
  the role chooses the built-in rest, hover, pressed, focus, and disabled
  colors. Explicit literal colors stay available for apps that are not
  migrating yet.
- Any token reference or theme block marks the app as token-aware. Literal-only
  formats retain the v1 default rendering, font, and interaction colors.
  Control Sheet v2, Counter v2, and ToDo v2 have opted in; the other v2 apps
  remain literal.
- Theme switching is host-owned and currently per window/session. The app
  selects from System/Light/Dark through the host Appearance bar; app
  preference hints and persistence are not implemented yet.

Errors are reported at load time: unknown token names, unknown roles, duplicate
tokens/properties, and weights other than 400/600 all fail before the app opens.

## Working notes

- Role-based defaults for controls, with themes and design tokens layered over them.
- Styling by control state (for example, focused, selected, disabled) fits the semantic control model.
- Theme switching is a likely concern; platform-specific overrides would be exceptions rather than the default.

## Open questions

- Styling syntax and semantics.
- How scoping, inheritance, and any cascade work — if there is one at all.
- Design token format and the shared token vocabulary.
- Theme switching, light/dark modes, high-contrast themes, and platform affordances.
- Styling of states, transitions, and animation.
- Typography, icons, images, and other visual assets.
- Accessibility requirements that APF authors must respect.
- Whether limited platform-specific overrides are allowed, and where.
- Sharing themes across apps or modules.
- Validation and preview tooling.
- Source format versus compiled representation inside APX.
