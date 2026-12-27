# AppInfo — the runtime trust surface

**Status:** Working draft  
**Piece:** Runtime-owned identity, provenance, install-state, and permission UI  
**General record:** [ARCHITECTURE.md](../ARCHITECTURE.md) — ADR-008, ADR-009, ADR-010, ADR-011, ADR-014  
**Related:** [AppBrowser](AppBrowser.md) · [AppView](AppView.md) · [AppCapabilities](AppCapabilities.md) · [AppPackage](AppPackage.md) · [AppProtocol](AppProtocol.md) · [AppResources](AppResources.md)

## Purpose

App Info is how the user knows what they are about to run, where it came from, what it may access, and how to change or remove it. It is the browser's lock icon and site-settings surface translated into an app-native trust facility.

This is the working specification for ADR-011. It is runtime UI, not an app feature.

## Principles

- **Runtime-owned.** AppBrowser draws the trust UI outside the app's AppView tree. App content cannot paint over it, imitate it, intercept it, or hide it. On desktop it can live in a thin, runtime-owned title bar or OS window chrome; on mobile it maps to a runtime- or OS-level surface.
- **Truthful.** Every value comes from the loaded APX manifest and runtime state, not from UI supplied by the app. An unverified signer or unknown source is stated plainly. Installed and verified are separate states.
- **Always reachable.** The trust chip is present in App mode and full App Info is one action away. The same identity and permission information appears before opening.
- **Minimal chrome.** This is not an address bar, tab strip, or menu bar. App mode keeps only an app identity and trust anchor; details are revealed in App Info.
- **Uniform.** The trust surface looks and works the same on every platform, subject only to where the host OS requires system-level UI.

## Identity, source, and provenance — working notes

These notes record the agreed direction from 2026-12-27. Only the reverse-DNS
naming convention is in the current prototype; URL origin matching and signing
are not implemented yet.

### Separate the claims

- **App ID** — the package's claimed namespace, for example
  `net.kuyawa.todo2`. A string in the manifest is a claim, not proof.
- **Source** — where the bytes came from this time: an HTTPS URL, a local file,
  or later a peer. This is observed, not self-declared.
- **Package hash** — identifies exact bytes. It does not name their author.
- **Publisher signer** — a key and signature over the package. The key can
  prove the same publisher signed two packages, once the key is bound to an
  ID.
- **Install state** — the fact that this machine pinned a copy. It says
  nothing about who made it.

None of these alone is a complete trust verdict. App Review must show each
separate fact rather than collapsing them into one “trusted” mark.

### URL delivery: origin namespace check

For a package fetched directly over HTTPS, require the app ID to fit the URL
origin. `https://kuyawa.net/apex/todo2.apx` can claim `net.kuyawa.<app>`;
an ID outside that namespace is rejected. The comparison must use the parsed,
normalized hostname and DNS label boundaries, not a raw string prefix. Use the
public suffix list for registrable domains, and keep subdomains narrower, not
broader: an app served from `apps.kuyawa.net` must not silently claim the
whole `net.kuyawa.*` namespace.

Success means **origin-verified**: at this moment this origin, controlled by
that domain, delivered these bytes over HTTPS. It is useful and worth
enforcing. It does not prove the package's authorship permanently, does not
survive moving the file elsewhere, and depends on the website and its
infrastructure. If the ID does not match, do not open the app as that app.

### Off-origin files: unverified by default

A file from mail, a USB drive, a different host, or a disc has no trustworthy
origin. Its filename, embedded URL, name, icon, or hash supplied alongside it
are all claims. Even a file copied byte-for-byte from a verified download is
unverified on a machine that cannot connect those bytes to a trusted record.

For such a package:

- Show **“Unverified — claims net.kuyawa.todo2”** (or the equivalent), with
  the file's observed source and hash.
- Never let it inherit the claimed app's data, permissions, or updates. Use a
  separate temporary identity derived from the package hash, with its own
  storage scope, unless the user explicitly trusts the copy.
- Opening or installing it remains possible with clear user consent, but it
  stays marked unverified. That mark is not a permission risk color.
- It must not silently replace or update a verified app.

“Trust this copy” or “open anyway” is a local user override. It is not identity
proof and does not transfer to another machine. Remembering that a hash was
previously fetched from `kuyawa.net` can add a “previously seen from this
origin” hint, but is no substitute for a signature.

### Publisher signatures make identity transferable

The durable answer is a signature carried in the APX:

1. A publisher key signs the manifest and all package content — identity,
   permissions, icon, and the content root.
2. That key is bound to the claimed ID namespace by the domain — for example
   through a well-known HTTPS document or DNS record under `kuyawa.net`.
3. AppBrowser verifies the signature and the key-to-domain association, then
   shows a verified publisher for that domain.
4. The association can be cached so a package delivered by mail or USB still
   verifies offline.
5. Key rotation, expiry, revocation, and release timestamps need a defined
   policy.

Then the delivery channel no longer affects identity: website, email, USB, or
peer-to-peer can all deliver the same verified package. Platform code signing
for AppBrowser itself still does not vouch for third-party APX authors; APEX
needs its own publisher identity. A signature authenticates the signer and
bytes, not good intentions; runtime permissions remain separate.

## The three surfaces

Prototype 8 implements a first host-owned **App Review** card: app name,
manifest ID, version, source, requested permission switches, icon, and
Install/Open/Cancel. It is not yet the full App Info surface or an in-app
trust chip.

1. **Pre-open card (Navigator).** After resolving an app URL or selecting an uninstalled local APX, Navigator shows the app's identity, source, signer state, requested permissions, download size, and free-space requirement before the app opens. Open, Install, and Cancel are the available decisions. For an already installed app it shows the installed state and offers Open and App Info.
2. **Trust chip (App mode).** In the app's window chrome, always visible to the user and unavailable to app content: app icon and name, source host, signer state, Installed or Temporary state, and a permission indicator. Activating it opens App Info. It is the app-mode equivalent of the browser's lock icon.
3. **App Info.** The full, canonical view of what the user is running and what it can access. It is available for installed and temporary apps, local and remote.

## App Info contents

| Section | Contents |
|---|---|
| **Identity** | App name and icon; canonical app URL; source host; publisher/signer and verification state; app version. |
| **State** | Installed or Temporary; where it came from; update channel when installed. |
| **Permissions** | Every requested capability, grouped by purpose where the manifest supplies one; current grant state; session-scoped or persistent; controls to grant or revoke; whether a permission is required or optional. |
| **Storage and data** | Package/download size; storage used; temporary or persistent; Clear data. For an app backed by a remote service, a separate statement of what the remote service receives, distinct from local device permissions. |
| **Actions** | Install or Update; Open when relevant; Remove/Uninstall; Discard for a temporary run. |

## Interaction rules

- Permission changes and uninstall/discard decisions are confirmed by the runtime.
- A module asking for more access later is presented as a request to the app, never silently added to its grants.
- Installing a temporary app is how its data and grants can be promoted from temporary to persistent, subject to the user's choices.
- The Temporary marker stays visible for the whole time a temporary app is running.
- App-provided name, icon, and text may be shown as the app's presentation, but they never determine the signer, source, install state, or permission display.

## What App Info must never do

- Let app-provided UI, icons, or text determine the signer or permission display.
- Present an unverified signer as verified, or installation as verification.
- Hide the Temporary marker for a temporary run.
- Allow a module to acquire access beyond the app's grant.

## Open details

- Exact visuals, layout, and placement of the trust chip on each platform, including window-chrome-limited systems.
- The wording and visual language for verified, unknown, and unverified signers.
- How required and optional permissions behave when denied, and how grant state is represented for each.
- How module-level permission requests appear without confusing app-level ownership.
- The update-channel display and its controls.
- The wording for remote-service data statements and how much detail is practical.
- Accessibility, keyboard access, and localization of the trust UI.
- How the runtime conveys a temporary run's pending discard and the consequences of installing.
- How download-size estimates and large-download confirmations are displayed; thresholds are specified with [AppResources](AppResources.md).
