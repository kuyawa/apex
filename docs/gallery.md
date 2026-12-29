# Gallery — photos-first media probe

**Status:** Implemented and verified — thumbnail Gallery verified on macOS, an Android API 35 arm64 emulator, and the physical Android phone.
**App ID:** `net.kuyawa.gallery` · **Version:** 0.1.0 · **Permission:** `["files"]`
**Source:** `apps/v2/gallery/` · **Package:** `apps/v2/gallery/gallery.apx`
**Idea:** [#4 — Gallery](app-ideas.md#4-gallery--pictures-first-video-later)

![Gallery thumbnail strip and preview on macOS](images/gallery-thumbnails-mac.png)

![Gallery thumbnail strip and preview on Android](images/gallery-thumbnails-android.png)

## Current design

The Gallery is now a thumbnail gallery, not a single-photo viewer.

- The APX bundles four sample screenshots in `apps/v2/gallery/source/support/`
  (`01-hello.png`, `02-expense-ledger.png`, `03-expenses-database.png`,
  `04-tic-tac-toe.png`) and packs them under `support/`.
- On app load the host reads only `support/*.{png,jpg,jpeg,webp}` from the APX:
  at most 16 images, 2 MiB each (the APX still has its 8 MiB package limit). It
  copies them to an app-scoped temporary/cache directory and exposes the ordered
  paths and labels to the app; the `files` permission is not involved.
- New `thumbnails` APL node binds a text list (`bindings "photo_paths"`) and
  selection index (`select "selected"`), calls `onselect "select_photo"`, and
  outlines the selected thumbnail. Desktop uses an egui wrapping thumbnail
  strip; Android uses a horizontally scrollable Compose strip.
- State initialises from `__support_images()` / `__support_image_labels()`:
  index 0 is selected and the first file is shown in the preview immediately.
  `__image_info(path)` supplies name, dimensions and byte size.
- `select_photo` changes `image_path` and metadata from the selected index.
- **Add photo…** keeps the existing scoped picker (`__pick_image()` on macOS;
  activity-result callback + `image_picked` action on Android), appends the picked
  path/label to the same `photo_paths`/`photo_labels`, selects the new last
  entry, and previews it. Cancelling leaves the gallery unchanged. Android
  copies the picked URI to its cache and now preserves the original display name.
- The selected preview is the earlier host-decoded `image` node (PNG/JPEG/WebP)
  with macOS wheel/+−/Fit zoom and scroll-pan, and Android +/−/Fit controls plus
  pinch/drag transform.

## Verification

- **macOS (verified):** App Review showed `1 permission requested` → `Files you
  choose`; after Open the gallery showed four bundled thumbnail `AXImage`s
  (`01-hello.png` … `04-tic-tac-toe.png`), first selected with metadata
  `640 × 392 · 39969 bytes`. Clicking the second thumbnail changed the preview
  to `02-expense-ledger.png · 960 × 852 · 149974 bytes`. Add photo… opened the
  native picker; selecting `docs/images/control-sheet-top.png` appended a fifth
  thumbnail, selected it, and showed `1100 × 832 · 179258 bytes` in the preview.
- **Android (verified on API 35 arm64 emulator):** the physical phone was not
  present in `adb devices`, so the app was verified on a temporary emulator.
  App Review showed `Files you choose`; startup showed all four support
  thumbnails and `01-hello.png` metadata (`640 × 392 · 39969 bytes`). Tapping the
  second thumbnail changed the preview to `02-expense-ledger.png`. Add photo…
  opened DocumentsUI; selecting `gallery-test.png` appended a fifth thumbnail
  with that original display name, selected it, and showed preview metadata
  `1100 × 832 · 179258 bytes`. Android labels bytes by the original picker
  display name via a cache copy named with that safe basename.
- **Physical Android phone (reconnected after the emulator pass, verified):**
  the final APK and APX showed four support thumbnails and `01-hello.png`
  metadata `640 × 392 · 39969 bytes`; selecting the second thumbnail showed
  `02-expense-ledger.png · 960 × 852 · 149974 bytes`; Add photo… appended
  `gallery-test.png` and selected it, with preview metadata
  `1100 × 832 · 179258 bytes`.
- Rust tests pass (**50**, including `gallery_package`) and Android tests pass
  (**14**). The Rust test loads `gallery.apx`, asserts four support files, the
  selected first preview metadata, and thumbnail selection changes the preview.
  ApexCoreTest asserts Gallery has four support images and a `THUMBNAILS` node.
  Clippy and formatting checks pass.

## Deferred / limits

- Added-photo thumbnails live only in memory and are lost on reload; the four
  support samples return. No photo-library index, persistent library, or
  thumbnails cache eviction yet. On Android the cache copy uses the original
  display filename inside `gallery-picked/`; repeated picks of the same name
  overwrite the earlier cache file.
- EXIF metadata, orientation handling and an info sheet are not implemented.
- A synthetic two-finger pinch has not been separately exercised; Android zoom
  controls and drag path were device-checked on the earlier build.
- No HEIC/GIF, large-file decode budget, background decoding, multi-select, or
  video/audio. Video/audio remain a separate later probe.
