# AppPackage — APX

**Status:** Seed  
**Artifact:** APX (`.apx`)  
**General record:** [ARCHITECTURE.md](../ARCHITECTURE.md) — ADR-005, ADR-007, ADR-009, ADR-010, ADR-011, ADR-014  
**Related:** [AppModules](AppModules.md) · [AppLayout](AppLayout.md) · [AppFormat](AppFormat.md) · [AppScript](AppScript.md) · [AppProtocol](AppProtocol.md) · [AppCapabilities](AppCapabilities.md) · [AppInfo](AppInfo.md) · [AppResources](AppResources.md)

## Purpose

APX is the app package and executable unit: the **one signed, installable, launchable, addressable unit** for an APEX app. It binds together the app's identity, permissions, entry point, modules, and content.

## Accepted direction

- APX brings the app together: manifest, identity, signature, permission declarations, entry point, and module graph.
- APL, APF, APS, and APM are the app's authoring/artifact formats by role; they become part of the APX. Users install and launch one APX, not several pieces.
- `.apx` is the file associated with the platform and the target of an `app://` URL.
- A local `.apx` and a remote APX served over `app://` are the same package model.
- Installation is a pinned local APX. Temporary runs use a temporary package cache of the same package.
- Signing, identity, updates, permission declarations, and discovery attach to the APX.
- Modules inside the APX cannot exceed the app-level capability grant.

## Expected contents

This is a working description, not a schema:

- the app manifest: name, icon, version, entry point, module graph, and related metadata;
- identity and signature information;
- permission declarations;
- the app's compiled APL, APF, APS, and APM content (the execution representation is open);
- resources and assets, wherever they ultimately live in the model.

## Open questions

- APX archive/container layout, compression, and content-addressed storage.
- The execution representation of app code and how compiled artifacts are stored.
- The manifest schema and which fields are required.
- How the manifest can be read before downloading the entire package. See [AppProtocol](AppProtocol.md).
- Signing and verification details: who signs, what is covered, and how updates stay trusted.
- Versioning, update channels, atomic update, and rollback.
- How the package references modules and resources, and how integrity is verified per piece.
- How `.apx` files are associated with the platform on each OS.
- App icon, display metadata, and update/contact metadata.
- How package size is measured and reported in [AppInfo](AppInfo.md).
- Where local installed packages and temporary caches are stored.
- How to validate a package before opening it, and what errors the user sees.
