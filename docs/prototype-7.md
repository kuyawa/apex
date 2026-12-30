# Prototype 7 — Permission request and storage gate

**Status:** Prototype implementation — not an APEX standard  
**Recorded:** 2026-12-27  
**Implementation:** shared core and macOS host<br>
**Previous:** [Prototype 6 — Navigator address bar and web-served APX](prototype-6.md)  
**Next:** [Prototype 8 — App Review, icons, and installation](prototype-8.md)  
**Related:** [AppCapabilities](AppCapabilities.md) · [AppInfo](AppInfo.md) · [AppBrowser](AppBrowser.md) · [AppPackage](AppPackage.md)

## Goal

Put a runtime-owned permission view in front of every app launch and enforce
the first real capability. ToDo 2 asks to store its own data, so it is the
first app to request a permission. The old “Loaded from …” success toast is
removed; the request view now shows the source and the requested capabilities.

## What works

- Loading an APX now goes through a **Permission Request** window before App
  mode. It shows the app name, manifest ID, version, and source: an HTTPS URL
  for remote packages or the local path for local packages.
- The list is generated from the manifest's requested capabilities. Each row
  has a runtime-owned switch. Only the capabilities switched on are granted
  for that run.
- The first capability is `storage`: read and write this app's own data,
  including its task list. It is shown with a yellow **BASIC** badge and
  defaults to ON. ToDo 2 declares `"permissions": ["storage"]`.
- Turning the switch off and opening ToDo 2 loads the ordinary empty initial
  state rather than its task file: the saved seven tasks did not appear and
  the JSON file stayed untouched. Turning it on restored those tasks. The
  same gate applies to local and remote APX loads.
- Apps that request nothing, such as Hello, show the green **No permissions
  requested** state and open in the default sandbox.
- **Cancel** returns to Home with the canonical address preserved for a remote
  load. The switch and buttons are exposed as accessible controls.
- The toast after a successful load is gone.

![ToDo 2 requests storage with a switch](images/prototype-7-permission-storage.png)

![The same storage permission switched off](images/prototype-7-permission-storage-off.png)

![Hello requests no permissions](images/prototype-7-no-permissions.png)

## Enforcement path

- `crates/apex-core/src/capabilities.rs` holds the reviewed capability definitions and validates
  manifest permission names. Only `storage` exists so far.
- `crates/apex-core/src/manifest.rs` now accepts known, unique permission IDs in the existing
  `permissions` field instead of rejecting every request.
- `BrowserState::PermissionReview` sits between a loaded package and
  `BrowserState::App`. Its choices become the app's grant list only after
  **Open app**.
- `BrowserApp::attach_todo_store` attaches the `net.kuyawa.todo2` store only when
  the `storage` permission was granted. With no grant the app still runs, but
  has no store handle, so it neither reads nor saves the JSON file.
- Grants are in memory for this window only. Reopening asks again; persistent
  grants, App Info controls, revocation, and other capabilities are not built.

## Limits

- This is the first enforcement slice, not the completed capability layer.
  There is still no APX signing, verified identity binding, OS-level sandbox,
  or filesystem API. A manifest ID is not yet proof of who the app is.
- No camera, microphone, contacts, files, or OS-wide capability exists yet,
  so those switches cannot appear. The risk-band type has Basic, Moderate, and
  Risky levels, but only Basic/storage is implemented and classified.
- Changing permissions after opening, remembering grants, revocation, dynamic
  requests, and App Info are still future work.

## Verification

Live checks on the installed and debug macOS builds:

1. Remote `kuyawa.net/apex/todo2` showed one BASIC permission, App storage,
   with the HTTPS source and the switch ON.
2. Switch OFF → **Open app** → ToDo 2 opened empty (0 remaining); the stored
   seven tasks and four remaining were unseen and the file was unchanged.
3. Reopen with the switch ON → ToDo 2 restored the seven tasks and four
   remaining.
4. Local `apps/v2/todo2/todo2.apx` showed the same request with the local source
   path and loaded the saved tasks after Open.
5. Remote Hello showed “No permissions requested.”
6. Cancel returned to Home with `app://kuyawa.net/apex/todo2.apx` in the field.

Final checks: 34 tests pass (22 unit, 2 Hello, 2 Counter, 5 ToDo, 3 ToDo
persistence), and `cargo fmt --check` plus
`cargo clippy --all-targets -- -D warnings` are clean.
