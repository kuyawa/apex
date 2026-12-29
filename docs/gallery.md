# Gallery — photos-first media probe

**Status:** Two-scene thumbnail gallery and full-width preview implemented.
**App ID:** `net.kuyawa.gallery` · **Version:** 0.3.0 · **Permission:** `["files"]`
**Source:** `apps/v2/gallery/` · **Package:** `apps/v2/gallery/gallery.apx`
**Idea:** [#4 — Gallery](app-ideas.md#4-gallery--pictures-first-video-later)

![Gallery thumbnail list on macOS](images/gallery-thumbnails-v03-macos.png)

![Gallery full-width preview on macOS](images/gallery-preview-v03-macos.png)

![Gallery thumbnail list on Android](images/gallery-thumbnails-v03-android.png)

![Gallery full-width preview on Android](images/gallery-preview-v03-android.png)

## Current design

Gallery has two scenes and shows only thumbnails until a photo is chosen.

- **Gallery scene** (`showing_gallery`): header, `PHOTOS`, the thumbnail list,
  **Add photo…**, the status message, and the footer. The old inline preview,
  zoom controls, captions and image metadata are gone from this scene.
- A thumbnail's `onselect` still runs `select_photo`. It updates `image_path`,
  `image_label` and `image_meta`, switches to the preview scene, and leaves the
  selected thumbnail ring in place.
- **Preview scene** (`showing_preview`): the photo filename and metadata, a
  **← Back to gallery** action button, the image at the page width, the zoom
  instruction, and a read-only footer. The existing macOS wheel/+−/Fit zoom and
  scroll-pan and Android pinch/drag zoom/+−/Fit controls are unchanged.
- **Back** returns to the Gallery scene without clearing the selected index or
  photo metadata. The visible back button calls the script `back` action.
  Desktop **Escape** calls the same `back` action; Android's system Back gesture
  already runs it. Pressing Back in the gallery does not change scene and lets
  Android leave the app normally.
- **Add photo…** appends and selects the new thumbnail while staying in the
  Gallery scene; choose the thumbnail to preview it. Files remain read-only and
  are added in memory as before.

## Verification

- `cargo test --test gallery_package` loads `gallery.apx`, asserts the two
  scenes and their `when` conditions, follows Gallery → select → Preview →
  Back → Gallery, then selects a different thumbnail and asserts its filename,
  metadata and preview scene.
- **macOS (verified):** App Review showed Gallery v0.3.0 after the package
  checksum changed; after Open the scene showed only the four thumbnails,
  Add photo, and the message/footer. Selecting `02-expense-ledger.png` opened
  the preview with the 960×852 image at the full 912px content width, plus the
  Back button, filename/metadata, and zoom controls. **← Back to gallery** and
  **Escape** both returned to the thumbnail scene; the second thumbnail stayed
  selected.
- **Android (verified on the physical phone, 1080×2400):** Gallery v0.3.0
  Review → thumbnail-only scene → tapping `02-expense-ledger.png` → full-width
  preview. Both the in-app Back button and the system Back button returned to
  the thumbnail scene. The zoom controls are present in the preview.
- Full Rust suite **75 tests**; Android **28 tests**; Clippy, rustfmt, and the
  Android debug build pass. The Gallery package contains exactly its four
  bundled support images.

## Deferred / limits

- **Add photo…** was carried over but not re-exercised in this redesign pass.
  Added-photo thumbnails still live only in memory and are lost on reload; the
  four support samples return. No persistent library or thumbnail cache eviction.
- EXIF metadata, orientation handling and an info sheet are not implemented.
- A synthetic two-finger pinch has not been separately exercised; Android zoom
  controls and drag path were device-checked on the earlier build.
- No HEIC/GIF, large-file decode budget, background decoding, multi-select, or
  video/audio.
