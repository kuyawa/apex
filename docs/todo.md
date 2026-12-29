# ToDo v2 — default-first styled workspace

- **Status:** Implemented and visually verified on macOS and a physical Android
  phone.
- **App ID:** `net.kuyawa.todo` · **Version:** 0.2.0
- **Source:** `apps/v2/todo/` · **Package:** `apps/v2/todo/todo.apx`
- **Frozen baseline:** [Prototype 5 — ToDo workspace](prototype-5.md) and
  `apps/v1/todo/`
- **Contract:** [DesignTokens](DesignTokens.md) · [DesignSystem](DesignSystem.md)

The first-release ToDo workspace is the third themed app. It is also the first
app migrated **default-first**: ordinary labels, text fields, tables, checked
rows, selection, and secondary buttons no longer carry format declarations
when the themed host defaults are already right.

## Format budget — 13 → 7

The old style file had 13 named formats. Seven remain:

| Format | Why it is still specific |
|---|---|
| `eyebrow` | Accent 12/600 brand line |
| `title` | 30/600 screen title, reused for the footer's remaining-count hierarchy |
| `caption` | `text-muted` 12 for `REMAINING` / `CURRENT TASK` |
| `primary_button` | Primary role, 600 |
| `button` | Secondary fallback role, 600 — default role, specific weight |
| `danger_button` | Destructive role, 600 |
| `footer` | `surface` background bar |

Removed because the defaults now cover them:

| Removed format | What replaced it |
|---|---|
| `page` | The themed host's default `background` when no page format is declared |
| `subtitle` | Default label: 16 / `text` / 400 |
| `input` | Default field: `surface`, `text`, 16, themed placeholders and focus |
| `table` | Default table: `surface` card, theme border, 16/400 rows, checked-row tint |
| `count` | The existing `title` style |
| `footer_label` | The shared `caption` style |
| `selection` | Default 16 text (the selected task message) |
| `clear` | The default secondary role via the shared `button` style |
| `danger` | `danger_button` role |

No literal colors remain; a test asserts that every referenced format either
has no color/background or uses a semantic token. The layout has no
`format "page"` and no `format` on the textfield, table, or selection-message
label.

## Layout notes

The `screen`, header, footer, sides, add row, and table structure is preserved.
Unformatted labels still need a `{ }` block on Android because the two parsers
differ there: Rust accepts an omitted block, Kotlin requires one. The file uses
empty blocks so both hosts parse the same package. Footer `sides` keep the
existing narrow-screen stacking on Android.

## Screens

macOS 1000 × 732 including title bar, Dark then Light:

| Dark | Light |
|---|---|
| ![ToDo v2 on macOS in Dark](images/todo-v2-dark.png) | ![ToDo v2 on macOS in Light](images/todo-v2-light.png) |

Xiaomi M2101K7BL, Android 11 / API 30, MIUI 12.5, 1080 × 2400 at 440dpi:

| Dark | Light |
|---|---|
| ![ToDo v2 on Android in Dark](images/todo-v2-android-dark.png) | ![ToDo v2 on Android in Light](images/todo-v2-android-light.png) |

Light after adding `Buy milk`: the footer now reports **4 REMAINING** and
CURRENT TASK shows `Buy milk`.

![ToDo v2 after adding Buy milk](images/todo-v2-light-added.png)

## Verification — 2026-12-29

| Probe | Result |
|---|---|
| Package | `net.kuyawa.todo` v0.2.0 loads with the six fixture tasks, 3 remaining, icon, **No permissions requested** |
| Theme | Dark and Light both render the same tokens; the host Appearance bar appears because the format file is themed |
| Add task | macOS: typed `Buy milk` and activated **Add task**; footer remaining went 3 → 4 and CURRENT TASK became `Buy milk` |
| Defaults | Page background, placeholder/text field, default table/card, checked-row tint, priority colors, `Mark done`/`Reopen` and selection message all render without their former formats |
| Actions | Existing package tests cover add, toggle/undo, priority cycle, select, delete, clear-completed, and remaining count |
| Row hit target | macOS and phone: blank space inside a task row selects it. On an unselected row, `High` badge → selected `Review release notes` + cycled once to `Low`; `Mark done` → selected `Polish demo flow`, changed it to `Reopen`, updated remaining once |
| Phone | The final package opened through the document picker after App Review; Dark/Light, table cards, footer controls, and the default field render correctly |
| Test contract | `todo_v2_uses_theme_defaults_and_only_specific_formats` pins the seven-format set, roles, weights, token-only colors, and the absence of `page`/`input`/`table` formats |

Related: [Control Sheet v2](control-sheet.md) · [Counter v2](counter.md) ·
[DesignTokens](DesignTokens.md) · [DesignSystem](DesignSystem.md)
