# Theme Lab — APEX design-system state matrix

Theme Lab is the live coverage page for the APEX design system. It is a
zero-permission v2 app that demonstrates semantic color tokens, button roles,
text-field states, messages, list/checklist/table/datatable rows (including
disabled rows), and the thumbnail/image selection states.

- App id: `net.kuyawa.themelab`
- Version: `0.2.0`
- Manifest theme hint: `dark` (a host Light/Dark choice or explicit System
  choice still wins)
- Source: `source/`; packed package: `theme-lab.apx`

Open it from App Review, then use the theme and contrast icon buttons in the
header to compare System, Light, Dark, and High contrast. The host remembers
the choice.

Repack after editing:

```sh
python3 scripts/pack_apx.py apps/v2/theme-lab/source apps/v2/theme-lab/theme-lab.apx
```

See [docs/control-sheet.md](../../docs/control-sheet.md) and
[docs/DesignTokens.md](../../docs/DesignTokens.md) for the contract.
