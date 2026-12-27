# Hello — first APEX prototype app

This is the first app for prototype 0: a 640 × 360 window with one centered label.
It uses only AppLayout and AppFormat; no AppScript is needed yet.

## Files

- `hello.apx` — the single-file prototype package (a zip archive)
- `source/manifest.json` — app identity, window, entry paths, permissions
- `source/icon.png` — the 1024 px app icon shown in App Review
- `source/layout.apl` — AppLayout for the scene and label
- `source/format.apf` — AppFormat for the background and label

The format definitions are documented in [the prototype 0 spec](../../docs/prototype-0.md).

## Open the app

From the repository root:

```sh
cargo run -- apps/hello/hello.apx
```

Or pass an absolute `file://` URL (three slashes for a local absolute path):

```sh
cargo run -- 'file:///Users/mini/Developer/Dev/Apex/apps/hello/hello.apx'
```

## Edit and repack

The AppBrowser can load the readable source directory directly while developing:

```sh
cargo run -- apps/hello/source
```

After editing, rebuild the single-file package:

```sh
python3 scripts/pack_apx.py apps/hello/source apps/hello/hello.apx
```

This is a prototype format, not a final APX specification.
