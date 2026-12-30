# Prototype 6 — Navigator address bar and web-served APX

**Status:** Prototype implementation — not an APEX standard  
**Recorded:** 2026-12-27  
**Implementation:** shared core and macOS host; hosting in kuyawa.net<br>
**Previous:** [Prototype 5 — ToDo workspace](prototype-5.md)  
**Next:** [Prototype 7 — Permission request and storage gate](prototype-7.md)  
**Related:** [AppBrowser](AppBrowser.md) · [AppProtocol](AppProtocol.md) · [AppPackage](AppPackage.md) · [AppCapabilities](AppCapabilities.md)

> **Later change:** Prototype 7 removes the success toast described below.
> A successful load now opens the Permission Request view before App mode.

## Goal

Prove that the same APX opens from ordinary web hosting, not only from a local
file. AppBrowser's home gets an address bar; typing
`app://kuyawa.net/apex/todo.apx` fetches and opens the package.

`app://` is **not a wire protocol in this prototype**. It is a visible alias:
the address bar rewrites `app://host/path` to `https://host/path` for the
request and says so in the UI. Permissions, signing, and App Info are still not
implemented.

![AppBrowser Navigator address bar](images/prototype-6-address-bar.png)

## What works

- AppBrowser's Home surface is now a compact Navigator prototype (760 × 470):
  AppBrowser name, an auto-focused address bar with the example placeholder
  `kuyawa.net/apex/todo`, a **Go** button, and the local-file hint.
- The bar accepts `app://…`, direct `https://…`, and the shorthand
  `kuyawa.net/apex/todo`: it adds the `app://` scheme and appends `.apx`, so
  that entry becomes `app://kuyawa.net/apex/todo.apx`. The field shows the
  expanded address after submission. Pressing Enter keeps the field focused
  for correction after an error.
- eframe's clipboard feature is enabled: Cmd/Ctrl+A/C/V work in the address
  bar, including copying an address, clearing it, and pasting it back.
- The static note reads:
  `app:// is a prototype alias - this build requests the same host and path over https://.`
- After submission the notice changes to a specific request message, e.g.
  `app:// is a prototype alias - requesting https://kuyawa.net/apex/todo.apx over HTTPS instead.`
- The request runs on a background thread so the window shows a
  **Fetching package...** state. On success the same window switches to App
  mode. A transient host notice says
  `Loaded from https://kuyawa.net/apex/todo.apx. app:// is a temporary alias for HTTPS in this prototype.`
- On failure the window stays on Home with the address and a visible error
  notice. The app does not open.
- Direct `https://` URLs work too (with the same fetch path, minus the alias
  wording). `file://` and local paths continue to use the local loader.

![Web-loaded ToDo with the HTTPS-load notice](images/prototype-6-web-todo.png)

The same route was verified for the persistent fork:

![Web-loaded ToDo 2](images/prototype-6-web-todo2.png)

## URL handling

`RemoteAppUrl::parse` in `crates/apex-core/src/remote_app.rs`:

- accepts `app://host/path` or `https://host/path`;
- accepts a scheme-less host/path as an `app://` shorthand and appends `.apx`
  when the package extension is missing (never doubling an existing `.apx`);
- requires a host, rejects embedded credentials, and drops any fragment;
- translates the `app://` form by replacing the scheme prefix with `https://`,
  keeping host, port, path, and query;
- records whether the address was aliased so the UI can make that explicit.

This is deliberately a prototype bridge. A future app delivery protocol can
use a different transport; the logical `app://` address remains the app's
identity. This prototype does not claim that the `app://` URL is sent on the
wire.

## Fetching

- Uses `ureq` 3.6.1 with rustls for HTTPS.
- Applies a 15-second global timeout, HTTPS-only requests, up to five
  redirects, and an 8 MB response-body limit (a prototype guard, not the final
  resource model).
- Stages the downloaded archive under the system temporary directory in
  `apex-remote/`, then runs the same `apx::load_path` validation as a local
  package. A malformed or non-APX response is an error and the Home notice
  explains it.
- Home state now carries the address and notice; a background job sends the
  result back to the update loop. There is no HTTP cache, offline copy,
  update check, or provenance persistence yet.

## Hosting

The kuyawa.net site serves the packages as ordinary static files from
`public/apex/`:

- `https://kuyawa.net/apex/todo.apx` — the first-release ToDo with baked
  showcase fixtures
- `https://kuyawa.net/apex/todo2.apx` — the persistent ToDo 2 fork
- `https://kuyawa.net/apex/hello.apx` — the Hello World prototype
- `https://kuyawa.net/apex/counter.apx` — the Counter prototype

The site is now **1.0.18**: the initial ToDo publication was 1.0.17, then Hello
and Counter were added at 1.0.18. Each change was committed, pushed to
`master`, and deployed by cPanel under the site's own release instructions.
The deployed files
return `200` with `content-type: application/octet-stream` and their SHA-256
checksums match the local packages. That type is just the static server's
fallback for an unknown `.apx` extension; the [AppPackage](AppPackage.md)
notes propose a future `application/apex` media type.

Remote ToDo opens with its six baked fixtures. Remote ToDo 2 still uses the
local `net.kuyawa.todo2` JSON store, so it loaded the existing six tasks and
**3 remaining** just like the local copy. Local and web are the same APX; the
source of delivery does not create a separate app.

## Verification

- AppBrowser Home launched automatically with the address field focused; its
  placeholder was `kuyawa.net/apex/todo` and the shorthand and alias notes were
  visible.
- Typed `kuyawa.net/apex/todo`, used Cmd+A/C, cleared it, and Cmd+V restored
  the same text; pressing Enter then expanded it to
  `app://kuyawa.net/apex/todo.apx`, fetched HTTPS, and opened remote ToDo.
- Typing `app://kuyawa.net/apex/todo.apx` and pressing Enter changed the
  `app://` form into an HTTPS request, showed the alias note on Home, switched
  the same window to **ToDo — APEX**, and displayed the success toast with the
  HTTPS URL. The six baked tasks loaded.
- A second fresh Home typed `app://kuyawa.net/apex/todo2.apx`; it opened
  **ToDo 2 — APEX** with the six persisted tasks and **3 remaining**.
- The installed release build was then used for the same
  `app://kuyawa.net/apex/todo2.apx` address-bar flow and produced the same
  result.
- Launching with the direct CLI URL
  `https://kuyawa.net/apex/todo.apx` opened remote **ToDo — APEX** without the
  alias language.
- The deployed `/version` returned **1.0.18**, and `/apex/todo.apx`,
  `/apex/todo2.apx`, `/apex/hello.apx`, and `/apex/counter.apx` all returned
  HTTP 200, with SHA-256 checksums matching the local packages.

Final checks: 33 tests pass (21 unit, 2 Hello, 2 Counter, 5 ToDo, 3 ToDo
persistence), and `cargo fmt --check` plus
`cargo clippy --all-targets -- -D warnings` are clean.

## Limits and next

- **No permissions or signing yet.** A fetched APX runs with the same host
  trust as a local file. Do not treat a remote URL as safe by itself. App Info,
  the trust chip, and capability grants come next.
- `app://` is only an alias rewritten before the request. There is no custom
  protocol handler, host resolution policy, upgrade, negotiation, or delivery
  cache.
- Only a single root APX is fetched; relative modules and resources, retries,
  cancellation, and progress reporting are future work. Staged files remain in
  the temporary directory for the process lifetime.
- The address bar exists only on the Home/Navigator prototype, not in App mode
  (App mode remains chrome-less). There is no back/forward history.
- The Navigator is still a host-drawn prototype, not a complete Navigator and
  not built with AppView.
