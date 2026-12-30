# Selfie Booth

**App:** `Selfie Booth` · **ID:** `net.kuyawa.selfiebooth` · **Version:** 0.1.0  
**Status:** Implemented — Android live camera; macOS shows the no-camera state.  
**Package:** `apps/v2/selfie-booth/selfie-booth.apx`

## Permissions

The manifest requests only **Camera while in use** (`camera`). App Review shows
it as BASIC, off by default. On Android, choosing Open app then asks the normal
system camera permission; the host stops using the camera when the app leaves
the foreground. No microphone, storage, or photo-library capability is
requested.

## Flow

- **Viewfinder** — a front-facing CameraX preview with a Take photo button.
  `camera { facing "front" mode "photo" bind "shot" action "photo_ready" }`.
- **Capture** — Take photo calls `apex.camera.capture()`. The call returns whether
  the capture request started; the device writes the resulting JPEG path into
  `shot` and calls `photo_ready` when the asynchronous camera callback lands.
  The UI stays responsive while the capture is in flight.
- **Review** — Save to gallery and Retake sit above the frozen photo. Retake
  returns to the live viewfinder.
- **Session gallery** — Save appends the path to `photos`, shown by the
  `thumbnails` node. The gallery is in memory for this run; files live in the
  app cache and are not a persistent user photo library.

A denied capability, denied system camera permission, or missing camera is
visible in the viewfinder area. Pressing Take photo in that state shows
"No photo captured. Check camera permission or attach a camera, then try again."

## Verified on Android

The debug build on the phone showed:

1. App Review with one BASIC Camera switch, off by default.
2. The while-using system camera prompt after Open app.
3. The live front-camera viewfinder.
4. Asynchronous capture and the review screen with the frozen image.
5. Save to gallery, returning to a live preview with a thumbnail, filename,
   `3072 × 4096` dimensions, and `4.9 MB` size.
6. The no-photo message when Take photo cannot start.

## macOS

This Mac mini has no camera. Its App Review still shows the Camera switch, and
opening without it gives the same no-camera state. Take photo returns the
no-photo guidance without blocking because `apex.camera.capture()` reports no
capture. A live macOS camera capture path is not implemented in this host.

## Not included yet

Countdown, front/back switch, persistent gallery, export to Photos, and macOS
live capture. These were not required for the first proof.


## Screenshots (Android)

![Selfie Booth live front-camera preview](images/android-selfie-booth-preview.png)
![Review before saving](images/android-selfie-booth-review.png)
![Saved selfie thumbnail in the session gallery](images/android-selfie-booth-gallery.png)
