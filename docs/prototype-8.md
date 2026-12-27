# Prototype 8 — App Review, icons, and installation

**Status:** Prototype implementation — not an APEX standard  
**Recorded:** 2026-12-27  
**Implementation:** root crate `apex-appbrowser`; kuyawa.net at 1.0.20  
**Previous:** [Prototype 7 — Permission request and storage gate](prototype-7.md)  
**Related:** [AppBrowser](AppBrowser.md) · [AppInfo](AppInfo.md) · [AppPackage](AppPackage.md) · [AppCapabilities](AppCapabilities.md)

## Goal

Make the pre-open card a real **App Review** that works for every app, not only
those asking for permissions. Give apps a domain-based identity and their own
icon, and add an explicit **Install** action that pins a package under the
user's Applications folder.

## What works

- The host-owned screen is now headed **APP REVIEW**. Apps that request no
  capabilities still stop there (green “No permissions requested”), so every
  app has an Install path.
- The four app IDs are now domain-derived:
  `net.kuyawa.hello`, `net.kuyawa.counter`, `net.kuyawa.todo`, and
  `net.kuyawa.todo2`. The ID appears directly below the app name in App Review
  and is shown with the source URL.
- Each app includes an optional square PNG icon named by `manifest.icon`.
  App Review displays it beside the name. The PNG is inside the APX and is
  validated (at most 512 KiB, 32–1024 px per side, square).
- The Install button sits between Cancel and Open app. There is intentionally
  **no keyboard shortcut**: putting Install beside these host-owned decisions
  avoids taking any key from a running app.
- After Install, the button becomes disabled **Installed**, and the view shows
  the destination. Reopening the URL detects the install record and shows the
  same state.
- An installed package also opens from its local `.apx` path; App Review then
  shows that local source path and the installed state.
- The installer sets the manifest icon as a per-file and per-folder Finder
  custom icon; verified with ToDo 2, whose checklist badge appears in Finder
  instead of a generic document icon.

![App Review for ToDo 2 with icon and Install](images/prototype-8-app-review.png)

![App Review after installing ToDo 2](images/prototype-8-installed-review.png)

![The four app icons](images/prototype-8-app-icons.png)

![The installed ToDo 2 folder in Finder](images/prototype-8-installed-finder.png)

## Install layout

Install copies the package into the current user's Applications folder; it is
not a second download.

```text
~/Applications/APEX/<app-id>/
├── <App Name>.apx
├── install.json
└── icon.png
```

For ToDo 2 that is:

```text
~/Applications/APEX/net.kuyawa.todo2/ToDo 2.apx
```

- The package bytes are copied atomically and keep the loaded APX exactly.
- `install.json` records the schema, id, name, version, source URL or local
  path, package filename, SHA-256, install time, and permission declarations.
- `icon.png` is the manifest icon. On macOS `NSWorkspace.setIcon` writes the
  custom Finder icon to the `.apx` and to its app folder; macOS creates the
  usual hidden `Icon\r` file and resource fork.
- Data stays in
  `~/Library/Application Support/APEX/net.kuyawa.todo2/tasks.json`. The old
  `dev.apex.todo2` directory was migrated to the new domain ID, and the saved
  seven tasks / four remaining still loaded through the Storage permission.
- `/Applications` would be a shared, admin-managed installation and is not
  used by this per-user prototype. Documents was rejected as an app location.
- `APEX_INSTALL_ROOT` overrides the install root for tests.

## Namespace and icons are not trust

The reverse-DNS convention (`net.kuyawa.<app>` for the `kuyawa.net` origin)
keeps namespaces aligned with developer domains, like Apple's or Google's
bundle identifiers. **The current prototype does not verify that a publisher
owns that domain or signed the package.** A manifest can still claim any ID.
Signing and identity verification are required before the name becomes trust.

Likewise, the manifest icon is presentation only. It can identify an app to
the user, but it cannot change the source, signer, permission, or install
state shown by the runtime.

## Limits

- Installed-copy preference for URL opens is not implemented: the URL still
  fetches the current remote APX and only reports that an installed copy
  exists. Use the installed `.apx` from Finder to launch locally for now.
- No uninstall, update/reinstall action, version comparison, Navigator
  installed list, or OS-level sandbox. Installation is pinned package bytes
  plus a local record, not an integrity boundary.
- Grants remain session-only. Installing does not make storage permission
  persistent.
- Icons: PNG only, one square image, no light/dark variants or SVG.

## Verification

- All four manifests load with their new `net.kuyawa.*` IDs and icons; the App
  Review screenshot shows the ToDo 2 icon, ID, source, and Install button.
- Clicking Install created
  `~/Applications/APEX/net.kuyawa.todo2/ToDo 2.apx`, `install.json`, and
  `icon.png`; the package SHA-256 exactly matched the source APX and the
  record. Finder showed the custom icon on the folder and package metadata
  carried the `com.apple.ResourceFork` custom icon.
- Reopening the URL showed **Installed at** and the disabled Installed button.
  Launching the `.apx` directly from Applications also reached App Review.
- After installing and reopening, Storage ON still restored the migrated
  seven tasks and four remaining.

Final checks: 38 tests pass (25 unit, 1 app-icon, 2 Hello, 2 Counter, 5 ToDo,
3 ToDo persistence); `cargo fmt --check` and
`cargo clippy --all-targets -- -D warnings` are clean.
