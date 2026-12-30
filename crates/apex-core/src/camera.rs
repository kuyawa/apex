use anyhow::{Result, bail};

/// Capture a still from the host camera into app cache. Returns `None` when this
/// host has no camera implementation (or no camera is attached).
pub fn capture_still() -> Result<Option<String>> {
    Ok(None)
}

/// Decode a QR code from a user-picked image. Used as the macOS fallback when
/// no camera is attached, and as an explicit alternative on both hosts.
pub fn decode_qr_file(path: &str) -> Result<String> {
    let image = image::open(path)?.to_luma8();
    let mut prepared = rqrr::PreparedImage::prepare(image);
    let grids = prepared.detect_grids();
    for grid in grids {
        if let Ok((_meta, content)) = grid.decode() {
            return Ok(content);
        }
    }
    bail!("No QR code found in that image")
}

/// Only http(s) links may be handed to the system browser.
pub fn browser_url(value: &str) -> Option<String> {
    let url = url::Url::parse(value.trim()).ok()?;
    if matches!(url.scheme(), "http" | "https") {
        Some(url.to_string())
    } else {
        None
    }
}

pub fn open_browser(value: &str) -> Result<bool> {
    let Some(url) = browser_url(value) else {
        return Ok(false);
    };
    std::process::Command::new("open").arg(url).spawn()?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn browser_links_are_http_only() {
        assert_eq!(
            browser_url("https://example.com/a"),
            Some("https://example.com/a".into())
        );
        assert_eq!(
            browser_url("http://example.com"),
            Some("http://example.com/".into())
        );
        assert!(browser_url("javascript:alert(1)").is_none());
        assert!(browser_url("file:///etc/passwd").is_none());
        assert!(browser_url("not a url").is_none());
    }
}
