use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use anyhow::{Result, bail};

static FILES_GRANTED: AtomicBool = AtomicBool::new(false);
static PICKED_PATH: Mutex<String> = Mutex::new(String::new());

/// The path most recently returned by the host image picker, or empty text.
pub fn picked_image_path() -> String {
    PICKED_PATH
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .clone()
}

/// Whether the current app has been granted the user-picked files capability.
pub fn set_granted(granted: bool) {
    FILES_GRANTED.store(granted, Ordering::Relaxed);
}

/// Ask the OS to let the user pick one image. The returned path is the
/// host-issued selection; it is not an app-chosen filesystem path.
pub fn pick_image() -> Result<Option<String>> {
    if !FILES_GRANTED.load(Ordering::Relaxed) {
        bail!("the files capability is not granted");
    }
    let selection = rfd::FileDialog::new()
        .add_filter("Images", &["png", "jpg", "jpeg", "webp"])
        .pick_file();
    let path = selection.map(|path| path.display().to_string());
    if let Some(path) = &path {
        *PICKED_PATH
            .lock()
            .unwrap_or_else(|error| error.into_inner()) = path.clone();
    }
    Ok(path)
}
