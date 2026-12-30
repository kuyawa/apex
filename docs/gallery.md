# Gallery — photos-first media probe

**Status:** Two-scene thumbnail gallery and full-width preview implemented.
**App ID:** `net.kuyawa.gallery` · **Version:** 0.4.0 · **Permission:** `["files"]`
**Source:** `apps/v2/gallery/` · **Package:** `apps/v2/gallery/gallery.apx`
**Idea:** [#4 — Gallery](app-ideas.md#4-gallery--pictures-first-video-later)

![Gallery thumbnail grid on macOS](images/gallery-thumbnails-v04-macos.png)

![Gallery full-width preview on macOS](images/gallery-preview-v04-macos.png)

![Gallery thumbnail grid on Android](images/gallery-thumbnails-v04-android.png)

![Gallery full-width preview on Android](images/gallery-preview-v04-android.png)

## Current design

Gallery has two scenes and shows only thumbnails until a photo is chosen.

- **Bundled photos:** the nine `image1.jpg`–`image9.jpg` files in
  `source/support/` replace the earlier four sample screenshots. They are the
  complete support set in the APX.
- **Gallery scene** (`showing_gallery`): the header is one row with
  **Gallery** on the left and **Add photo…** on the right; a status line sits
  below it. The body is only the wrapping thumbnail grid, followed by the
  screen footer. `PHOTOS` and in-body captions are gone.
- **Wrapping grid:** macOS computes columns from the available width (5 columns
  at the 960px window, giving a 5 + 4 layout) and wraps explicitly instead of
  using a horizontal scroller. Android uses exactly **two equal-width columns**
  with 8dp gutters (about 181×121dp tiles on the 1080×2400 phone), so the
  metadata fits under each image. Header `sides` carries `nowrap "true"` so
  Android keeps the title and Add photo on one row at phone width.
- **Thumbnail boxes and labels:** desktop uses a fixed 176×116 cover crop (five
  across at the 960px window); Android uses the two-column equal-width 3:2
  cover tiles that span the phone width. Every tile in a grid is the same size.
  Below each image, the filename is primary `text` at weight 600 and has no
  extra gap to the `text-muted` 10px info row; that row shows original
  dimensions at the left and compact file size at the right (for example
  `625 × 350` / `37.5 KB`).
- **Preview scene** (`showing_preview`): the photo filename, metadata,
  **← Back to gallery**, the page-width image (`fill "true"` uses aspect-ratio
  height), zoom controls, and a read-only footer. The existing macOS
  wheel/+−/Fit zoom and scroll-pan and Android pinch/drag zoom/+−/Fit controls
  are unchanged.
- **Back** returns to the Gallery scene without clearing the selected index or
  photo metadata. Desktop **Escape** calls the same script `back` action;
  Android system Back runs it too.
- **Add photo…** appends and selects the new thumbnail while staying in the
  Gallery scene; choose the thumbnail to preview it. Files remain read-only and
  are added in memory as before.

## Verification

- `cargo test --test gallery_package` loads `gallery.apx`, asserts the two
  scenes and their `when` conditions, follows Gallery → select → Preview →
  Back → Gallery, verifies the nine names/dimensions and the `fill "true"`
  image on the preview scene, then selects a different thumbnail.
- **macOS (verified):** v0.4.0 shows the header row with Add photo on the right
  and the nine images as 5 + 4 rows at the 960px window. All nine are 176×116
  cover boxes (same shape; original aspect is cropped rather than letterboxed).
  Each tile shows a bright, semibold `imageN.jpg` immediately followed by the
  muted `625 × 350` dimensions at left and `37.5 KB` size at right. Selecting
  `image3.jpg` opens the preview; Back and Escape return to the grid. The
  System theme preference was restored after testing.
- **Android (verified on the physical phone, 1080×2400):** v0.4.0 shows the
  header title and Add photo on the same row, then a scrollable two-column grid
  (about 181dp-wide 3:2 cover tiles), so the filename, dimensions and size fit
  comfortably. Filenames are white semibold primary text, and the metadata row
  starts at the filename's baseline block with no extra spacing. Tapping
  `image3.jpg` opens the preview; the in-app Back button and system Back return
  to the grid.
- Full Rust suite **101 tests**; Android **46 tests**; Clippy, rustfmt, and the
  Android debug build pass.

## Deferred / limits

- **Add photo…** was not re-exercised in this layout pass. Added-photo
  thumbnails still live only in memory and are lost on reload; the bundled nine
  return. No persistent library or thumbnail cache eviction.
- EXIF metadata, orientation handling and an info sheet are not implemented.
- A synthetic two-finger pinch has not been separately exercised on this set.
- No HEIC/GIF, large-file decode budget, background decoding, multi-select, or
  video/audio.
