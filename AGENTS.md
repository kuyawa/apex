# Agent instructions

Before changing app presentation (formatting, layout, fonts, alignment, and
similar), read [the presentation change workflow](docs/ChangeWorkflow.md) and
[ADR-016](ARCHITECTURE.md#adr-016--presentation-changes-belong-to-app-specs-missing-primitives-belong-to-the-engine).

Short version:

- Make app-specific presentation changes in APL/APF; repack and deploy the APX.
  Do not recompile AppBrowser for those changes.
- If a needed reusable primitive does not exist, add it generically to the
  shared language and both host renderers, with tests. Then use it from APL/APF.
- Never add app-name, app-ID, or catalog-specific styling branches in the
  renderer.
- If an engine capability change is required, call it out separately from the
  app-level change.

## Repository layout

- Platform AppBrowser hosts live in `platforms/<os>/`; active hosts are macOS
  and Android. Read [the platform index](platforms/README.md) before adding or
  moving a host.
- Shared Rust language/runtime/AppView code lives in `crates/apex-core/`.
  Do not put shared semantics inside a platform directory.
- Shared apps, gallery, design data, docs, and tooling stay at repository root.
