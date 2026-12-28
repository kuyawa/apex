# AppModules — APM

**Status:** Seed  
**Artifact:** AppModule / APM (`.apm`)  
**General record:** [ARCHITECTURE.md](../ARCHITECTURE.md) — ADR-005, ADR-006, ADR-009, ADR-010  
**Related:** [AppPackage](AppPackage.md) · [AppLayout](AppLayout.md) · [AppFormat](AppFormat.md) · [AppScript](AppScript.md) · [AppProtocol](AppProtocol.md) · [AppCapabilities](AppCapabilities.md)

## Purpose

An APM is a **loading and composition unit** in an app's module graph. Modules let the app open quickly and grow on demand: the entry module renders the landing view, and further modules supply features, libraries, or bundles later.

## Accepted direction

- An app is one APX. Its modules are not separately installed or trusted units.
- The entry module produces a real, usable landing view. Remaining APMs are requested as needed or prefetched when useful.
- An APM may be a feature module, a library, or a bundle. It is not necessarily one source file.
- The APX manifest provides the entry point and module graph. Module boundaries are visible to the runtime and bundler.
- Installed copies hold the whole module graph locally for offline launch. Remote apps load modules from the network and may cache them.
- Modules declare the capabilities they use, but cannot exceed the app's grant. Revocation applies to the whole app.

## Examples from discussion

- A todo app's entry module provides the window, input field, list, and core actions. Calendar integration, sync settings, and import are separate APMs loaded when opened.
- Feature modules and reusable libraries can both be APMs; the distinction is about their role in the graph, not a separate package type.

## Open questions

- What an APM can contain: APL, APF, APS, resources, or any combination.
- The module descriptor and graph schema: dependencies, entry points, version, integrity, priorities, sizes, and loading hints.
- How static and dynamic imports are expressed, and how a lazy boundary becomes an APM.
- The authoring model for code splitting and how the compiler decides module boundaries.
- Module loading UI and failure behavior — placeholders, loading states, retry, offline behavior.
- Whether assets and large resources are APMs, separate graph nodes, or both. See [AppProtocol](AppProtocol.md).
- Capability declarations per module, and how they are shown and enforced.
- Isolation and trust of modules, especially any native or third-party code.
- Prefetch policy, cache lifetime, and version consistency.
- How modules are stored and loaded from an APX locally or via `app://`.
- Circular dependencies, optional modules, and module versioning.
- Tooling: module graph inspection, dependency analysis, and build output.


## First executable module — Expenses Database (2026-12-28)

The APX now supports a minimal bundled module graph: `modules` in manifest.json
declares name/version/entry/capabilities/exports, `import "name"` loads an
AppScript function library, and `function "name" (params) { ... }` returns its
`result`. Modules are function-only, cannot import other modules, and their
capabilities must be a subset of the app grant. The first module is `sqlite`
for [Expenses Database](expenses-database.md); the SQLite engine remains a
host primitive. Registry, version ranges, trust/signing, compilation and lazy
loading remain open.
