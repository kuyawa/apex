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

**App storage isolation.** A shared APEX data root with one subdirectory per
manifest ID is only an organization convention, not a security boundary.
Every app runs as the same OS user in the prototype, and normal filesystem
permissions do not separate sibling app folders. The runtime must therefore
broker storage itself: give an app an opaque, identity-bound data scope, not a
filesystem path; verify that the app is entitled to that identity (signing /
source); deny access to other apps' scopes even when an app has some file
capability; and use OS sandboxing where available to back that boundary.
Current ToDo 2 persistence is a host-side temporary store because app scripts
have no filesystem API yet — not an example of enforced isolation.

**Current prototype catalog.** The manifest validator accepts `storage` (own
app data, Basic, default on), `files` (one user-picked file, Basic, default on),
`camera` (while in use, Basic, default on), `local_network` (while in use,
Basic, default on), `internet` (public HTTPS requests, Moderate, default on)
and `webview` (in-app web pages, Moderate, default on). A host-owned Permission Request switches every requested capability ON for a fresh review; the user can switch any off. It shows only the requested capabilities as
switches before opening; ToDo gets its JSON store only when Storage is on, the
Gallery/QR picker only when Files is on, a camera node only when Camera is on,
Messenger's `lan` node only when Local network is on, and Feed Reader's
`apex.feed.fetch` only when Internet access is on. Camera also requires the
platform's runtime permission / `NSCameraUsageDescription`; Local network needs
the Android Wi-Fi multicast permission and macOS
`NSLocalNetworkUsageDescription`. The host does not request microphone or
photo-library access. Grants are session-only in this prototype, the manifest
is not identity-verified, and no OS-level sandbox yet backs this. See
[Prototype 7](prototype-7.md).

## Capability areas mentioned so far

Files, network, devices, clipboard, notifications, background work, OS services, and data.

## Proposed permission risk bands — discussion

Permission rows in the pre-open card and App Info should summarize risk with a
color, a text label, and an icon — never color alone. The band is derived by the
runtime from its reviewed capability catalogue, including scope and duration;
the app cannot choose its own band. "Requested risk" and "currently granted"
are separate states.

- **Green — no permissions:** the app requests no capabilities. Its own data
  container is not a permission.
- **Yellow — basic:** narrow, user-initiated, while-in-use access. Examples:
  camera or microphone while the app is active, a single file the user picked,
  approximate location in use.
- **Orange — moderate:** broad personal data or persistent external access.
  Examples: contacts, photo library, background location, read/write access to
  folders outside the app support directory.
- **Red — risky:** OS-wide or security-sensitive access. Examples:
  Accessibility, Screen Recording, Full Disk Access, manage-all-files,
  installing/removing software, or disabling security controls.

The same capability can move between bands by scope and duration: microphone
while active is Yellow; always-on background capture is higher. The full
catalogue will be classified only after the capability names and scopes exist.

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
