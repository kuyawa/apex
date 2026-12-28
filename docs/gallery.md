# Gallery — photos-first media probe

**Status:** Implemented and verified — single-photo Gallery works on macOS and Android. EXIF and persistent recents remain future work.
**App ID:** `net.kuyawa.gallery` · **Version:** 0.1.0 · **Permission:** `["files"]`
**Source:** `apps/gallery/` · **Package:** `apps/gallery/gallery.apx`
**Idea:** [#4 — Gallery](app-ideas.md#4-gallery--pictures-first-video-later)

![Gallery viewer on macOS](images/gallery-mac-viewer.png)

![Gallery recent strip on macOS](images/gallery-mac-recent.png)

## Implemented

- App Review asks **Files you choose — Read only files you pick with the system file
  picker. No folder or photo library access.** Enabled by default, revocable per run.
- **Gallery scene:** Choose photo button, message, empty recent state. The picker
  is the native macOS Open panel; the app never asks for a raw path from the user.
- **Viewer scene:** a host-decoded `image` node (PNG/JPEG/WebP via the `image` crate),
  fit to available width inside a max 520px high area, with an accessible
  "Selected photo" image and file metadata: name, pixel dimensions, byte size.
- **Recent strip:** after a selection the file name is appended to an in-memory
  recent datatable. It can be selected to reopen the image during this app run.
- Host capability `files` added; the picker refuses to open unless the permission
  was granted in review. Gallery app never receives photo-library or folder access.
- New AppScript builtins (currently host-internal): `__pick_image()` and
  `__image_info(path)`; new `image { bind "image_path" format "photo" }` layout node.

## Implemented after the first slice

- **Android:** Kotlin now has IMAGE layout, files permission review, a Compose
  picker bridge (`ActivityResultContracts.OpenDocument`), and a BitmapFactory
  renderer. The Android flow opened Gallery with Files-you-choose review, selected
  `gallery-test.png` in DocumentsUI, and switched to the viewer with 1100×832 /
  179258 bytes.
- **Zoom/pan:** macOS has wheel/pinch zoom, −/+ / Fit controls, and a two-axis
  scroll area for panning when zoomed. Clicking + changed 100% to 125% and
  visibly scaled the image. Android has transformable pinch zoom and drag pan
  in the image node; this gesture is compiled but not yet verified on-device.
- The original Android picker path copied the image to a cache file; metadata
  now preserves the original display filename after that copy.

## Deliberately not done yet

- A synthetic two-finger pinch gesture has not been separately exercised; Android zoom state, +/− controls, and the drag path were device-checked.
- EXIF (capture date, camera, orientation, GPS policy) and an info sheet are not
  implemented; only name, dimensions and byte size are shown.
- Recents are in-memory only; after reload the list is empty and no access/bookmark
  survives. Thumbnails, grid library, persistence, export, HEIC/GIF, and video/audio
  are deferred.
- No async decode, media cache eviction, or large-file memory budget yet.

## Verification

- macOS: App Review shows `1 permission requested` → `Files you choose`, switch on;
  after Open, Gallery empty scene; Choose photo opened the native Open panel; Go
  sheet navigated to `docs/images/control-sheet-top.png`; Open changed to Viewer:
  `FILE  control-sheet-top.png · 1100 × 832 · 179258 bytes`, with an `AXImage
  "Selected photo"` and rendered pixel preview; Back to gallery showed one recent
  row `control-sheet-top.png`.
- Android: App Review `1 permission requested` → `Files you choose`; Open →
  Gallery, Choose photo → DocumentsUI; selected `gallery-test.png` via the
  focusable card; viewer showed 1100×832 · 179258 bytes and correct original
  name; the zoom label was 100%, + produced 125%, then Back to gallery showed
  the recent row `gallery-test.png`.
- Rust 49 tests and Android 13 tests pass after the image/files additions; no
  dedicated Gallery automated test yet. App Review Storage copy is app-neutral;
  prior apps/tests still pass.

## Next steps

1. Check full-size decode memory behavior and add a two-finger pinch gesture test.
2. Add EXIF basics and an info sheet; decide recents as host bookmarks vs app-owned thumbnail cache.
3. Then consider multi-select grid and, separately, a video/audio media probe.
