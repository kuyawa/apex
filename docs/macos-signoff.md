# macOS final v2 app sign-off

**Date:** 2026-12-29 · **Host:** installed macOS AppBrowser 0.2.0 (latest build, including the per-format radius change)

Each v2 APX was opened through AppBrowser. If App Review appeared, **Open app** was used; the resulting window title was checked against the app title. The table below is the captured result from `docs/signoff-results.json`.

| App | App Review seen | Result | Window |
|---|---|---|---|
| Hello | no | pass | Hello — APEX |
| Gallery | no | pass | Gallery — APEX |
| Tic-Tac-Toe | yes | pass | Tic-Tac-Toe — APEX |
| Expense Ledger | yes | pass | Expense Ledger — APEX |
| Expenses Database | yes | pass | Expenses Database — APEX |
| ToDo 2 | yes | pass | ToDo 2 — APEX |
| Control Sheet | yes | pass | Control Sheet — APEX |
| Counter | yes | pass | Counter — APEX |
| ToDo | yes | pass | ToDo — APEX |
| Theme Lab | no | pass | Theme Lab — APEX |

All ten v2 apps opened to their expected macOS window. This sign-off covers startup and window presentation; the package tests and earlier visual evidence cover their detailed interactions.

The former handoff noted two optional refinements outside the closed gap workstream: automatic constraint validation and broader per-component padding/margin/elevation overrides. They are recorded under [DesignTokens future refinements](DesignTokens.md#future-refinements).
