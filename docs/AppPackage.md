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

## Identity namespace and icon — Prototype 8

An app ID should use a reverse-DNS namespace the developer controls through its
delivery origin where possible: `kuyawa.net` apps use `net.kuyawa.<app>`, hence
`net.kuyawa.hello`, `net.kuyawa.counter`, `net.kuyawa.todo`, and
`net.kuyawa.todo2`. This is a naming convention, not verified identity — the
prototype has no signing or domain-ownership proof yet.

The manifest's optional `icon` field is a relative path inside the APX. The
prototype accepts one square PNG, 32–1024 px per side and at most 512 KiB.
App Review displays it, and install applies it as a Finder custom icon. The
icon is app presentation only; it never determines source, signer, permission,
or install state. See [Prototype 8](prototype-8.md).

## Expected contents

This is a working description, not a schema:

- the app manifest: name, icon, version, entry point, module graph, and related metadata;
- identity and signature information;
- permission declarations;
- the app's compiled APL, APF, APS, and APM content (the execution representation is open);
- resources and assets, wherever they ultimately live in the model.

## Package media type — candidate

The static kuyawa.net hosts currently return `application/octet-stream` for
`.apx`: that is the server's generic fallback for an unknown extension, not a
designed type. For public serving, APX should get its own media type — the
candidate is **`application/apex`**. While the container is a ZIP archive,
`application/apex+zip` is also a possible structured-syntax spelling; that
choice should not lock the package format to ZIP forever. We should register
the chosen type once the spec is stable.

`Content-Type` is metadata, not evidence: AppBrowser must still validate the
APX structure, manifest, and signatures rather than trusting the header. A
future `/apex/` server route or static `setHeaders` hook can send the type and
`X-Content-Type-Options: nosniff`. The prototype client should accept the
dedicated type once defined; for now it does not rely on the MIME header.

The Android host now registers the provisional **`application/apex`** MIME for
`content://` VIEW intents (plus `application/apex+zip` as an alias). Files or
other hosts can hand it an APX content URI without an app picker; App Browser
still validates the package bytes and shows App Review before opening it.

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
