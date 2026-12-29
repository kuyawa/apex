# What happens when you open an APEX app?

The short version: an **APX is a ZIP of data and text**, not an executable.
AppBrowser is the only native program. It reads the package and interprets its
layout, styling, and optional script.

This is a tour of the current prototype. The Android Kotlin/Compose host in
`android/` follows the same package pipeline with its own interpreter; see
[Prototype 9](docs/prototype-9-android.md). The package and interpreter are
earlier-priority prototypes than the final APEX standard.

## The file on the wire

`https://kuyawa.net/apex/hello.apx` is the same ZIP file a user gets from
Finder. Right now the static server sends it as
`application/octet-stream` because it does not know the `.apx` extension;
that is a generic fallback, not the intended future media type.

The current Hello package is 16,472 bytes. Its entries are stored without
compression:

| Entry | Size | What it is |
|---|---:|---|
| `manifest.json` | 301 B | Identity, window, entry paths, permissions, icon path |
| `layout.apl` | 160 B | Declarative scene: a centered “Hello, World!” label |
| `format.apf` | 95 B | Text colors and style |
| `icon.png` | 15,508 B | 1024 × 1024 app icon |

There are no Rust binaries, shared libraries, shell scripts, WebAssembly,
HTML, or JavaScript in it. The manifest says
`"schema": "apx-proto-0"`, `"id": "net.kuyawa.hello"`, and
`"permissions": []`.

Hello has **no `script.aps`** because it has no state or actions. Counter and
the ToDo apps include one; their state and action handlers are text too.

To see for yourself, from the repository root:

```sh
unzip -l apps/v2/hello/hello.apx
unzip -p apps/v2/hello/hello.apx manifest.json
```

## The trip from address to pixels

1. **Resolve the address.** The Navigator accepts an `app://host/path`, an
   `https://host/path`, or the shorthand `kuyawa.net/apex/hello`. Shorthand
   gets `app://` and `.apx` filled in. The `app://` form is a visible alias;
   this prototype requests the same host and path over HTTPS.
2. **Fetch bytes.** The request runs on a background thread. The prototype
   limits it to HTTPS, five redirects, a 15-second timeout, and an 8 MiB
   response. The downloaded APX is staged as a temporary file.
3. **Read the ZIP in memory.** `apx::load_path` opens the archive with the Rust
   `zip` crate and pulls out the named entries. It does **not** unpack the
   whole archive into a directory and does not run anything.
4. **Read and validate the manifest.** It checks the schema, ID, version,
   window limits, relative entry paths, declared permissions, and optional
   icon. The icon is decoded and checked as a square PNG within prototype
   limits.
5. **Parse the app data.** `layout.apl` becomes a `LayoutNode` tree;
   `format.apf` becomes style definitions; an optional `script.aps` becomes
   an interpreted script and its initial runtime state. References between
   layout, state, and actions are checked.
6. **Show App Review.** The host-owned screen shows the app name, ID, source,
   requested permissions, icon, and Install/Open/Cancel. Hello asks for no
   permissions, so its panel is green.
7. **Draw and run it.** On Open, AppBrowser's eframe/egui view walks the
   parsed layout and applies the parsed formats. Buttons or other controls
   call the in-process runtime; an action such as `add` runs the matching
   APX script handler. There is no separate executable, compiler step, or
   WebView.

The loaded app lives in memory as a `LoadedApp`: manifest, layout tree,
formats, runtime state, source path, and optional icon. The same process that
owns the window is also the interpreter and the capability broker.

## Same file, local or installed

Opening the kuyawa URL, opening a local `hello.apx`, or opening an installed
copy all use the same loader and package model. Installing copies the exact
ZIP bytes into `~/Applications/APEX/<app-id>/` and writes an install record;
it does not turn the APX into a native application. The AppBrowser host still
runs it. The installed copy had the same SHA-256 as the downloaded package.

## Why this matters

- **Portability.** A package is data for any AppBrowser implementation that
  understands APX, not machine code tied to one CPU or OS.
- **The runtime is the security boundary.** Since AppBrowser interprets the
  app, storage, network, device access, and permissions can be mediated in
  the host. A data package is not automatically safe; the interpreter still
  has to enforce its limits.
- **Signatures belong to the package.** APL/APF/APS text and assets can be
  signed together; none of this depends on a particular executable binary.
- **Tooling stays simple.** The zip is inspectable and editable with ordinary
  tools; the current entries are uncompressed and deterministic.

This prototype does not yet have code signing, production sandboxing, or
persistent permissions. Those are the next security layers around the same
basic pipeline.

## Continue reading

- [Prototype 0 — Hello World and the provisional formats](docs/prototype-0.md)
- [Prototype 4 — ToDo and its AppScript actions](docs/prototype-4.md)
- [Prototype 6 — Navigator web delivery](docs/prototype-6.md)
- [Prototype 8 — App Review, icons, and installation](docs/prototype-8.md)
- [AppPackage — APX](docs/AppPackage.md)
