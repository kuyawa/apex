# AppProtocol — `app://` and app delivery

**Status:** Research notes — no wire protocol is designed or accepted  
**Piece:** `app://` address resolution and delivery of APX packages, modules, and resources  
**General record:** [ARCHITECTURE.md](../ARCHITECTURE.md) — ADR-005, ADR-006, ADR-007, ADR-010, ADR-014  
**Related:** [AppBrowser](AppBrowser.md) · [AppPackage](AppPackage.md) · [AppModules](AppModules.md) · [AppView](AppView.md) · [AppCapabilities](AppCapabilities.md) · [AppResources](AppResources.md)

## Purpose

This document collects what we want to remember when we design how `app://` requests are served. The baseline is accepted: apps can be served by ordinary web hosting. A dedicated app-aware delivery protocol is worth exploring and may prove necessary. Nothing below is a final wire format; the ideas are research notes for a later design pass.

## Accepted guardrails

- `app://example.com/todo.apx` identifies an app package.
- Address scheme, APX package format, and delivery transport are separate layers.
- Hosting an app starts with serving an APX from an ordinary web server or CDN.
- A dedicated protocol may later negotiate optimized transfer of the same package. It is not a precondition to publish or open an app.
- Protocol details must not leak into package identity or into APL, APF, APS, or APM.
- The absence of precedent is not a reason to reject a protocol; new protocols are judged by the need they serve. WebSockets are the precedent: `ws://` and `wss://` addressed a need HTTP did not, while still building on web infrastructure.

## The layers

```
app:// URL          app identity and address
APX                 package: manifest, signature, module graph, content
delivery            how bytes travel: ordinary HTTPS baseline, optional app-aware protocol
```

Keep these layers distinct. `app://` remains the app's address even if the transport changes. The package stays valid on a static host even when an enhanced host offers better delivery.

### Scheme and security — recommendation

Do not split `app://` into a non-secure scheme and `apps://` into a secure one.
Security is not a property of the app address: transport TLS, package signing,
and runtime permissions are separate facts. A valid HTTPS certificate would
not make a package trusted, and a locally installed signed package would not
use transport. A second scheme would also fragment identity and invite a
false "secure" badge.

Keep one logical `app://host/path` address and report its actual delivery and
trust facts in the runtime-owned UI. In this prototype the address currently
maps to `https://host/path`; plain HTTP is refused. If an insecure development
path is ever allowed, it needs an explicit warning/mode, not a second public
scheme.

## Inputs already identified

### Games

Games are the strongest known stress case. They may need:

- a persistent, bidirectional session rather than only request/response downloads;
- loading large resources on demand — maps, weapons, cars, models, and other assets;
- streaming, priority, and cancellation as gameplay needs change;
- predictive prefetch for what is coming next;
- caching and integrity for large content;
- resource versioning and delta updates;
- low-latency two-way communication while content is loading.

Open question from this case: are these requirements part of the `app://` protocol itself, or a runtime network capability alongside it? Gameplay multiplayer traffic should be distinguished from app/resource delivery until we decide whether one transport serves both.

### Ordinary apps

The normal case is smaller but must stay clean:

- get the manifest and identity cheaply enough to show App Info before opening;
- load the entry module and show a usable landing view;
- fetch further APMs and resources when they are needed or worth prefetching;
- cache or install the same package locally;
- work offline from an installed copy;
- use a static host with no APEX-aware server.

## Candidate requirements

These are things a protocol might need to cover. None is a settled design.

### Resolve and open

- Map the app URL's host and path to an APX on a web origin; the same app identity is used whether opened remotely, installed, or opened from a local file.
- Obtain the manifest and requested permissions before running app code.
- Show the app's identity and permission summary in the pre-open App Info card.
- Resolve to an installed local copy when the app is installed and the network is unavailable.

### Describe the app graph

- The manifest needs the entry module, module descriptors, their relationships, and enough information for the runtime to decide what to fetch and when.
- Candidate metadata: dependencies, sizes, integrity hashes, version, priority hints, and resources that are not modules.
- The runtime should be able to load only the portion of the app it needs for the landing view.
- Installed copies retain the whole graph locally; remote opens can request parts of it.

### Deliver on demand

- The entry module first; feature modules and resources later.
- Independent, prioritized requests; cancellation when the user navigates away or the app no longer needs something.
- Prefetch hints for likely next use.
- Partial or range loading for large resources.
- Progress, retry, resume, and clear failure behavior.
- Caching keyed so that installed, streamed, and re-opened apps share verified content.
- A resource may be an asset (map, vehicle, model, texture, audio) as well as a code or UI module. How assets are identified and grouped is open.

### Persistent, bidirectional sessions

- Games motivate a live session that can request additional content while the app is running and receive updates, hints, or changes from the provider.
- This suggests multiplexed streams, prioritization, cancellation, and low latency, not only a sequence of independent file downloads.
- It is not yet decided whether this is app-content delivery in the protocol or a runtime network capability exposed to apps.
- The separate case of gameplay traffic (for example, player-to-server real-time messages) must be made explicit rather than folded into content delivery by accident.

### Versions, updates, and integrity

- Version the app's graph and verify content against the signed manifest.
- Avoid mixing a module or resource from one app version with another.
- Candidate update tools: content hashes, cache validation, delta patches, atomic switch to a new version, and rollback.
- An app installed for offline use must know how it later checks for updates and what happens when offline.

### Trust and permissions

- Transport security is not a substitute for package signatures; verify what the publisher signed, not only that a connection was private.
- The manifest and referenced content need integrity that cannot be changed by an intermediary.
- Fetching a remote APX or resource is a platform function; the app's own use of network capabilities still goes through [AppCapabilities](AppCapabilities.md).
- The provider's ability to see requests and data must be clear; server-side visibility is not controlled by local device sandboxing.

### Compatibility and fallback

- A static host must continue to work for the same APX.
- Enhanced support should be negotiated, not assumed; fall back to ordinary HTTPS delivery when it is absent.
- Size, count, and decompression limits are enforced on the actual byte stream; see [AppResources](AppResources.md) for the per-package safeguards.
- Existing web building blocks to weigh before adding new machinery: HTTP range requests, HTTP/2 and HTTP/3 multiplexing, caching and CDN behavior, WebSocket, and WebTransport's streams and datagrams.
- The case for a dedicated protocol must name what those building blocks cannot cover for apps. This is the research question for the next protocol pass.

## A rough direction worth testing

This is a sketch to debate, not a specification.

1. **Keep `app://` as a logical app address** and treat the transport as replaceable.
2. **Make the baseline a manifest-first signed APX fetch over ordinary HTTPS.** Static hosting remains fully functional. Design the APX layout so the manifest can be read before the whole package is downloaded.
3. **Treat modules and resources as a graph the runtime can schedule.** The landing view is the first priority. Later modules and assets are fetched, cached, and verified according to need.
4. **If a dedicated protocol is justified, build it as an app-delivery session** with multiple streams: a control path for what the runtime needs and what the provider can offer, plus prioritized content streams that can be cancelled or resumed.
5. **Put it on existing web transport foundations** (TLS, HTTP/3, streams or WebTransport-style capabilities) before inventing new transport machinery. Negotiate it; fall back to the baseline.
6. **Test it against two applications** — a small todo app with one lazy feature module, and a game that loads large assets during a live persistent session. Measure what a dedicated protocol improves that plain HTTPS does not.

## Peer-to-peer distribution — wild thoughts

**Status: speculation, not a proposed wire format.** Nothing in this section is
accepted or part of the current delivery path. The identity and provenance
model for URL, off-origin, and signed packages lives in [AppInfo](AppInfo.md).

Suppose I make an app and want to distribute it from my own computer, or a
browser supports P2P sharing, or someone opens an app from a torrent-like
source. “How do we identify a peer?” is really four questions that must not be
collapsed into one:

| Question | Candidate | What it does not prove |
|---|---|---|
| Who made the app? | Publisher signature / key | Good behaviour; permission safety |
| Which exact release and bytes are these? | Signed release manifest with a content hash / Merkle root | Who chose to hand them to you |
| Which node am I talking to? | Peer's transport key / peer ID | That it is the publisher |
| How did I find it? | Invite, LAN discovery, tracker, DHT, app list | Authenticity or availability |

### A peer is a courier

The current trust rule should not change: verify the app's signer and bytes,
not the server or peer that carried them. A peer — including the author's own
computer — is untrusted transport. A mirror or a stranger may seed the exact
same valid APX. A peer claiming a friendly name cannot make a package
official.

This is the point of publisher signatures. The publisher signs a release
manifest containing the app ID, version, permissions, and a content root.
Peers advertise and serve content under that signed root. Chunks can come
from different peers and be checked against the root. A torrent magnet's
infohash is also only a content identifier: it means “these bytes”, not “this
publisher made them”, unless it is anchored to a trusted signed release.

### How a peer is identified

- A connection can authenticate a fresh ephemeral key and derive a peer ID
  from it. That gives an encrypted channel and identifies this connection
  while it lasts; it says nothing about authorship.
- A device may keep a persistent peer key so favourites, reputation, block
  lists, and “same device as before” survive reconnects. This is a device
  identity, separate from a publisher key. One peer can carry many publishers
  and one publisher can use many peers.
- A peer may be delegated by a publisher (a mirror authorisation), or it may
  simply relay the publisher's signed release. Neither requires the peer to
  become the publisher.
- Transport keys do not imply reputation. Peer IDs are cheap to create
  (Sybil), addresses change, and a familiar peer can serve an old or malicious
  app. Signatures and user-visible signer state are the authority.

### Publishing from your own computer without a domain

If you have no domain to anchor `net.kuyawa.*`, do not claim it. A
self-certifying publisher key can be the root: derive an ID from the public
key (for example a key fingerprint or a `did:key`-style identifier), keep the
display name as a nickname, and have the release signed by that key.

The recipient can confirm the key fingerprint out of band: a QR code on the
invite, a short fingerprint, or the link they already trust. That becomes a
local “publisher key known to me” decision. On later releases the same key
continues to verify. A domain can later add a public claim for the key; a
domain name should not be the only way to have a transferable publisher
identity. A friend's or community key-signing endorsement is possible but is
another trust signal, not proof of authorship.

### Discovery, privacy, and updates

- Direct invitation, local network discovery, a tracker, or a DHT should only
  find candidate peers. They can hide peers, serve stale content, or poison
  discovery. Availability is not authenticity.
- P2P leaks more than a normal download: peers may learn your IP address and
  which content ID you asked for. A peer might also be the publisher, so the
  UI must not accidentally reveal a developer's home address. Private fetch
  modes, relays, or proxies are separate design choices.
- Updates need signed releases, a monotonic version or sequence, freshness
  rules, key rotation, and a rollback policy. A peer may keep serving an old,
  validly signed release; offline nodes cannot be forced to learn about
  revocation.
- Content addressed by hash can be chunked, resumed, cached, and fetched from
  many peers. None of that replaces the signed release manifest that chooses
  the root.

Open threads for a much later design: domainless publisher naming and
petnames, key continuity and rotation, delegation to mirrors, peer reputation
without turning it into an authority, local-network invites, anonymous fetch,
and whether an existing P2P transport (for example BitTorrent-style content
rooting) is enough before inventing another protocol.

## Working vocabulary

- **app URL** — `app://host/path/name.apx`; names the app package.
- **manifest** — the signed description of identity, permissions, entry point, modules, resources, and versions.
- **entry module** — the APM needed for the landing view.
- **resource** — content the app loads on demand that is not necessarily a module, such as a map, model, or texture. The boundary between resource and module is still open.
- **app-delivery session** — a possible persistent, bidirectional session for content delivery; not an accepted protocol feature.

## Open questions for the protocol pass

- What app-delivery job does ordinary HTTPS plus APX leave undone? Collect concrete evidence before designing a wire protocol.
- Should there be one persistent session per open app, or only an on-demand session for remote/live content?
- Is a bidirectional connection needed by ordinary apps, only by games and live content, or only by a separate runtime network capability?
- What exactly is in the manifest, and how is it signed?
- How are module and resource graphs represented, versioned, and linked to a package version?
- How do the APX package layout and the manifest-first requirement fit together?
- Which cache, delta, resume, and integrity facilities belong in the protocol, which already exist in HTTP, and which are handled by the runtime?
- How does `app://` resolution choose between an installed copy and a remote package consistently?
- What happens when an enhanced server does not support the protocol, or supports another version?
- Which parts of the game session belong to content delivery versus the app's network capability, and how is that boundary shown to the user?
- How is data visibility to a remote provider described in App Info and controlled by the app's permissions?
- If peer-to-peer delivery is ever explored, what identifies a peer separately from a publisher, and how is content anchored to a signed release?
- What should the protocol be called, and how is it versioned?

## Not yet decided

- Whether a dedicated protocol is needed at all, and if so its name, versioning, and wire format.
- Transport, framing, and negotiation details.
- The manifest schema and APX archive layout.
- Whether persistent sessions are part of the protocol or a separate runtime service.
- Whether peer-to-peer delivery belongs in the protocol, a separate transport, or nowhere at all.
- Whether assets are represented as resources inside the graph, as modules, or both.

## Change log

- **2026-12-25** — Created from the architecture discussion. Recorded accepted guardrails, game and ordinary-app inputs, candidate requirements, a rough direction to test, and open questions. No protocol design is settled.
- **2026-12-27** — Added speculative peer-to-peer distribution notes: peer identity, publisher identity, content identity, and discovery remain separate. No design is settled.
