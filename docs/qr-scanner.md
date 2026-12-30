# QR Scanner

**App:** `QR Scanner` · **ID:** `net.kuyawa.qrscanner` · **Version:** 0.1.0  
**Status:** Implemented — Android live camera scan candidate; QR result and file fallback on both hosts.  
**Package:** `apps/v2/qr-scanner/qr-scanner.apx`

## Permissions

The manifest requests **Camera while in use** (`camera`) and **Files you
choose** (`files`). Both are BASIC. Camera is off by default; Files is the
picker-mediated capability and is on by default. There is no microphone,
storage, or photo-library access. The Files capability is used only by the
optional Choose QR image fallback, including on macOS.

## Flow

- **Scanner** — a back-facing CameraX preview using
  `camera { facing "back" mode "qr" bind "qr_text" action "qr_found" }`.
  CameraX `ImageAnalysis` hands Y-plane frames to ZXing on a background
  executor. A detected QR writes its text to `qr_text` and calls `qr_found`.
- **Result** — shows the decoded text. Opening is never automatic:
  **Open in browser** calls the host's `apex.browser.open_url`, which accepts only
  `http://` and `https://` URLs. Other content stays text. Scan again clears
  `qr_text` and returns to the scanner.
- **Fallback** — **Choose QR image…** uses the normal host image picker and
  `apex.image.decode_qr(path)`. On Android the picker is asynchronous and
  `image_picked` completes the flow; on macOS the pick is synchronous.
- **Bundled sample** — `support/test-qr-code.png` (generated locally, payload
  `https://example.com`) is available through Try sample QR. That path needs
  no picker and is the no-camera proof.

## Verification

- Android: App Review showed both BASic capabilities with Camera off and Files
  on; the system camera permission carries while-using access. The live
  back-camera preview rendered inside a fixed 360dp box. Try sample QR
  decoded on device and displayed `https://example.com` in the result screen.
- macOS (Mac mini has no camera): App Review opened the scanner's no-camera
  message; Try sample QR decoded `https://example.com` and showed the result.
- Rust `rqrr` decoding is tested against the bundled QR. Android's pure
  `QrDecoder` JVM test decodes the 600×600 luminance fixture at 0/90/180/270°
  and checks `https://example.com`.
- The system file picker opened from Android after enabling Files; selection
  could not be completed through adb taps on this MIUI build. The sample
  fallback exercised the same on-device decoder path instead.
- A live in-frame QR held to the physical camera was not captured in this
  run; the CameraX analysis wiring and rotation-aware decoder were verified
  separately.

## Not included yet

History, clipboard copy, non-QR barcode formats, torch, multi-code selection,
and actually opening a chosen code without a separate user tap.


## Screenshots (Android)

![QR Scanner live camera preview and fallback controls](images/android-qr-scanner.png)
![Result screen after the bundled sample decoded](images/android-qr-scanner-result.png)
