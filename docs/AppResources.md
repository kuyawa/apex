# AppResources — resource limits, quotas, and consent

**Status:** Working draft — policy direction recorded; baseline numbers and mechanics open  
**Recorded:** 2026-12-26  
**General record:** [ARCHITECTURE.md](../ARCHITECTURE.md) — ADR-014  
**Related:** [AppCapabilities](AppCapabilities.md) · [AppPackage](AppPackage.md) · [AppProtocol](AppProtocol.md) · [AppInfo](AppInfo.md) · [AppBrowser](AppBrowser.md) · [Standards](standards.md)

## Purpose

This document records how APEX protects users and devices from resource exhaustion: oversized downloads, storage exhaustion, decompression bombs, excessive memory or CPU use, abusive bandwidth, and unbounded background work. It also settles the boundary between **permissions**, **quotas**, and **user consent**.

## Three different things

| Concept | Example | Decided by |
|---|---|---|
| **Capability** | Read a file the user picked, use the camera, access a host | Manifest declaration + runtime broker |
| **Resource quota** | Maximum package size, memory, disk, CPU, bandwidth | Runtime/platform limits; the app cannot negotiate them |
| **One-off consent** | "This download is 4 GB and you have 3 GB free — continue?" | User decision for a specific costly action |

A large download is a cost and stability issue, not an authority an app holds. **Resource consumption is not another APX permission.** There is no manifest permission that, once granted, lets an app consume arbitrary resources. A user's Yes cannot waive hard quotas or capability rules.

The initial APX fetch is part of the user's decision to open an `app://` URL; the platform performs it and applies delivery limits. Any later app-initiated network, module, or resource fetch still goes through the normal capability and delivery policies.

## Size declarations are untrusted

A manifest may declare package, module, and resource sizes, counts, and hashes. Those declarations are useful for App Info, scheduling, and reservation, but they are **claims, not facts**. A server can lie about `Content-Length`, declared sizes, counts, or hashes.

The runtime must enforce limits on the actual byte stream and actual operations. If a transfer is smaller or larger than declared, or exceeds a cap, it is rejected. Verification does not make resource use safe: a validly signed package can still claim absurd limits.

## Delivery and installation safeguards

These are the enforcement surfaces to require; exact numeric baselines remain open.

**Package and manifest parsing**

- cap manifest size and the number of modules, resources, entries, and dependency edges;
- cap nested structures and per-module/per-resource sizes;
- cap decompressed size and expansion ratio, preventing archive bombs;
- validate structures before allocating memory for their contents.

**Transfer**

- cap actual downloaded bytes per package, per app, and per origin;
- cap concurrent connections, retries, and transfer time;
- enforce byte counters on the real stream, not on server-provided numbers;
- do not automatically prefetch unbounded optional content;
- verify hashes and signatures as data arrives; stop on mismatch;
- always allow cancellation and clean up the transfer afterward.

**Storage and installation**

- check free disk space and reserve it before committing;
- keep downloads in a temporary area and commit atomically after verification;
- clean up cancelled, failed, and expired temporary downloads;
- enforce an installed-storage quota and make it visible in App Info;
- use a defined eviction policy; never silently delete existing app data.

**Runtime use**

- enforce per-app memory, CPU time, thread, and file-descriptor budgets;
- limit background work, notification rate, network bandwidth, and storage;
- impose parser and decode limits, harden parsers, and fuzz the content path;
- report quota failures to the app and make them visible to the user where relevant.

## Where limits live

- The APEX standard should define mandatory safety requirements, enforcement points, and baseline bounds. The baseline numbers are still open.
- Each host may enforce stricter limits for the device, storage, and network conditions.
- An app cannot raise its own quota by declaring a larger number in its manifest.
- A user or administrator may choose a larger allowance for a particular trusted package. That is host policy, not an APX permission.
- Metered-network, roaming, and background-download policies belong to the host and OS, not the app manifest.
- A hard cap that is exceeded ends the action; it is not presented as a Yes/No question that can authorize a violation. An explicit higher allowance is a separate host-level decision.

## What the user sees

- **Before opening or installing:** App Info should show the package/download size and the required free space. If the download is unusually large for the device, show a confirmation with size, free space, and network cost where relevant.
- **During transfer:** progress, size, and a working Cancel action.
- **After install:** App Info shows storage used, temporary versus persistent data, and Clear data.
- **When a quota is hit:** the app is stopped or denied, not silently allowed to continue.

The confirmation is a courtesy and a choice. The runtime's hard caps and free-space checks still apply.

## Large legitimate content

A large game or media app should not be one enormous initial APX. Large assets belong in optional, signed APMs or resources loaded on demand under the same quotas. Content can be split and streamed; the total installed footprint is still bounded. A ten-terabyte payload is never a normal app download.

## Size does not equal maliciousness

A malicious app can be a few kilobytes: it can steal data, exploit a parser, or abuse a granted capability. The binary-size cap prevents resource-exhaustion attacks; process isolation and the capability sandbox prevent the small dangerous one. Both matter, and they answer different questions.

## Open questions

- Baseline numeric limits for manifests, packages, modules, resources, decompression, memory, CPU, and background work.
- Size thresholds that require an explicit confirmation, and how they adapt to device storage and network conditions.
- Which limits are normative in the APEX standard versus host policy.
- How quotas are accounted (per app, per origin, per session or lifetime) and how they are reported.
- Storage reservation, eviction, and user-visible quota management.
- How download size is estimated and displayed (compressed, installed, or worst-case).
- How quota errors are presented to apps and users.
- The boundary between platform-fetched content and app-initiated network requests.

## Change log

- **2026-12-26** — Created. Recorded the capability/quota/consent distinction, untrusted size handling, delivery and installation safeguards, user-facing expectations, and open limit questions.
