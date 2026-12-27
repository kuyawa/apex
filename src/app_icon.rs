use std::io::Cursor;

use anyhow::{Context, Result, bail};

pub const MAX_ICON_BYTES: u64 = 512 * 1024;
pub const MAX_ICON_SIDE: u32 = 1024;
pub const MIN_ICON_SIDE: u32 = 32;

#[derive(Debug, Clone)]
pub struct AppIcon {
    width: u32,
    height: u32,
    rgba: Vec<u8>,
    png: Vec<u8>,
}

impl AppIcon {
    pub fn from_png(bytes: &[u8]) -> Result<Self> {
        if bytes.len() as u64 > MAX_ICON_BYTES {
            bail!("app icon is larger than {MAX_ICON_BYTES} bytes");
        }
        let reader = image::ImageReader::with_format(Cursor::new(bytes), image::ImageFormat::Png);
        let (width, height) = reader
            .into_dimensions()
            .context("app icon is not a valid PNG")?;
        if !(MIN_ICON_SIDE..=MAX_ICON_SIDE).contains(&width)
            || !(MIN_ICON_SIDE..=MAX_ICON_SIDE).contains(&height)
        {
            bail!(
                "app icon dimensions must be {MIN_ICON_SIDE}-{MAX_ICON_SIDE} pixels each, got {width}x{height}"
            );
        }
        if width != height {
            bail!("app icon must be square, got {width}x{height}");
        }
        let image = image::load_from_memory_with_format(bytes, image::ImageFormat::Png)
            .context("could not decode app icon PNG")?
            .to_rgba8();
        if image.dimensions() != (width, height) {
            bail!("app icon dimensions changed while decoding");
        }
        Ok(Self {
            width,
            height,
            rgba: image.into_raw(),
            png: bytes.to_vec(),
        })
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn rgba(&self) -> &[u8] {
        &self.rgba
    }

    pub fn png(&self) -> &[u8] {
        &self.png
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png(side: u32) -> Vec<u8> {
        let image = image::RgbaImage::from_pixel(side, side, image::Rgba([94, 234, 212, 255]));
        let mut out = Cursor::new(Vec::new());
        image.write_to(&mut out, image::ImageFormat::Png).unwrap();
        out.into_inner()
    }

    #[test]
    fn valid_png_is_accepted_but_bytes_are_checked() {
        let valid = png(64);
        let icon = AppIcon::from_png(&valid).unwrap();
        assert_eq!((icon.width(), icon.height()), (64, 64));
        assert_eq!(icon.png(), valid.as_slice());
        assert_eq!(icon.rgba().len(), 64 * 64 * 4);
        assert!(AppIcon::from_png(b"not a png").is_err());
    }
}
