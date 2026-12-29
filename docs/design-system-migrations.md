# Design-system migration — remaining apps

All six remaining `apps/v2` apps now use the semantic APEX design system, version
**0.2.0**, with no changes to their scripts, permissions, state names, or
actions. The frozen `apps/v1` tree remains untouched.

| App | Migration |
|---|---|
| Hello | `page` → `background`; `title` → `text`, weight 600 |
| Tic-Tac-Toe | semantic page/title/subtitle/status/hint/marks/scores/footer; role-based primary/secondary buttons |
| Gallery | semantic page/header/messages/footer; role-based buttons; thumbnail labels use `text-muted`; unused formats removed |
| Expense Ledger | semantic page/header/field/message/table/footer; role buttons; no literal colors |
| Expenses Database | same expense format vocabulary, SQLite behavior unchanged |
| ToDo 2 | same default-first 7-format layout/format set as ToDo v2; storage and actions unchanged |

## Verification

- Rust package/behavior tests pass for every app: **71 Rust tests** total.
- Android smoke pass opened all six through App Review: Hello, Tic-Tac-Toe,
  Gallery, Expense Ledger, Expenses Database, and ToDo 2 rendered their expected
  screen titles after the permission review where applicable. All show v0.2.0.
- Theme Lab (`docs/theme-lab.md`) exercises the shared themed renderer for the
  full state matrix on macOS and Android.
- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and
  `./gradlew testDebugUnitTest assembleDebug` pass.

The remaining design-system questions are documented in
[DesignTokens](DesignTokens.md#still-open): per-component geometry overrides and
automatic constraint validation. Shared theme libraries, custom component
tokens, shared spacing/elevation, bound helper text, and warning fields are
implemented.
