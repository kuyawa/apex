# AppCapabilities — the capability layer

**Status:** Seed  
**Piece:** Sandbox, permissions, and the runtime capability broker  
**General record:** [ARCHITECTURE.md](../ARCHITECTURE.md) — ADR-009, ADR-010, ADR-011, ADR-014  
**Related:** [AppInfo](AppInfo.md) · [AppPackage](AppPackage.md) · [AppModules](AppModules.md) · [AppScript](AppScript.md) · [AppProtocol](AppProtocol.md) · [AppResources](AppResources.md)

## Purpose

The capability layer makes every APEX app sandboxed and restricted. It mediates all access to files, network, devices, clipboard, notifications, background work, OS services, and other resources the platform exposes. Permissions are shown before opening and enforced at runtime.

## Accepted direction

- **Denied unless granted.** Access to capabilities is denied by default and mediated by the runtime.
- **App-scoped.** Identity and permission declarations live in the APX and are shown before opening. For an installed app, grants attach to the app identity; for a temporary run they are session-scoped.
- **Modules cannot escalate.** A module declares the capabilities it uses, but effective access is bounded by both the app grant and the module declaration. Revocation applies to the entire app and its modules.
- **Visible and revocable.** Current grants are shown in [AppInfo](AppInfo.md), with controls to grant or revoke. A module requesting more access later is a request to the app, never a silent change.
- **Runtime-owned.** The security model belongs to the runtime, not to each app. The app cannot draw over or imitate permission UI.

Not every limit is a capability: resource quotas, download limits, and storage budgets are enforced separately and are not manifest permissions. See [AppResources](AppResources.md).

## Capability areas mentioned so far

Files, network, devices, clipboard, notifications, background work, OS services, and data.

## Open questions

- The capability catalogue: names, definitions, and granularity.
- What network permission granularity exists (for example, scopes by host or purpose).
- How file access is granted — picker mediation, scoped handles, or directory grants.
- The process and isolation architecture on each platform, and where the broker boundary sits.
- The API exposed to APS and the APIs exposed to runtime services.
- User-consent UX: required versus optional permissions, ask-at-use versus pre-open, and what happens when an optional permission is denied.
- Persistent versus session grants for installed and temporary apps, and how install promotion treats them.
- Dynamic permission requests and re-consent after revocation.
- Background-work limits and lifecycle rules.
- Per-app data storage isolation and cleanup.
- How remote-service data access is described separately from local device permissions.
- Testing and threat modeling: reference malicious apps and a capability-violation test suite.
