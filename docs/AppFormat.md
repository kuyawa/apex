# AppFormat — APF

**Status:** Seed  
**Artifact:** AppFormat (`.apf`)  
**General record:** [ARCHITECTURE.md](../ARCHITECTURE.md) — ADR-001, ADR-003, ADR-005  
**Related:** [AppView](AppView.md) · [AppLayout](AppLayout.md) · [AppScript](AppScript.md) · [AppModules](AppModules.md)

**Default baseline:** [Default design system](DesignSystem.md)

**Prototypes:** [0](prototype-0.md) · [0 design notes](prototype-0-design.md) · [1](prototype-1.md) · [2](prototype-2.md)

## Purpose

AppFormat describes the **appearance** of an app: themes, control states, design tokens, and formatting. Appearance is separate from structure (APL) and behavior (AppView/APS).

## Accepted direction

- APEX draws all AppView controls, so APF can give apps a uniform look across platforms.
- APF supplies themes, tokens, and state variants rather than a document styling cascade.
- Control behavior and semantic roles belong to AppView. APF changes appearance without changing what a control does.
- APF is part of the APX and travels with its module.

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
