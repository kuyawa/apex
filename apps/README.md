# App versions

The app suite is versioned as a whole so visual progress stays comparable.

- **`v1/`** — frozen baseline. All apps, packages, screenshots bundled in
  packages, source files, and READMEs are the pre-design-system snapshot.
  Do not edit these copies; they are there to open and compare against.
- **`v2/`** — the working app suite. Redesigns happen here. Only
  `v2/control-sheet/` has opted into the design-system tokens so far; the
  other v2 apps are still byte-for-byte copies of v1.

Tests and active documentation point at `v2/`. To compare old and new in
AppBrowser, open the same app from `apps/v1/...` and `apps/v2/...` in separate
windows.

The source directories and their packs travel together: edit files under
`source/`, then repack the sibling `*.apx` with `scripts/pack_apx.py`.

This is a filesystem snapshot, not a claim that each app has a new semantic
version. When the suite-wide migration is complete, a larger package version
bump can follow.
