//! A picture file's pixels for [`crate::detect`]: a phone's Python has no OpenCV that could read one.

use std::io::Cursor;

use anyhow::{ensure, Context, Result};
use image::{DynamicImage, ImageDecoder, ImageReader};

/// The largest picture read, in pixels, so a hostile header cannot ask for more memory than a phone has.
pub const MAX_PIXELS: u64 = 1 << 27;

/// A picture as viewers show it.
pub struct Picture {
    /// Four bytes a pixel, row by row.
    pub rgba: Vec<u8>,
    pub width: u32,
    pub height: u32,
}

/// Reads a JPEG, PNG, WebP or BMP file, turned the way its camera held it.
pub fn read(encoded: &[u8]) -> Result<Picture> {
    let mut decoder = ImageReader::new(Cursor::new(encoded))
        .with_guessed_format()?
        .into_decoder()
        .context("this file holds no picture that can be read here")?;
    let (width, height) = decoder.dimensions();
    fits(width, height)?;
    let turn = decoder.orientation()?;
    let mut picture = DynamicImage::from_decoder(decoder).context("this picture is damaged")?;
    picture.apply_orientation(turn);
    let pixels = picture.into_rgba8();
    let (width, height) = pixels.dimensions();
    Ok(Picture {
        rgba: pixels.into_raw(),
        width,
        height,
    })
}

fn fits(width: u32, height: u32) -> Result<()> {
    ensure!(
        u64::from(width) * u64::from(height) <= MAX_PIXELS,
        "a picture of {width}x{height} is too large to read here"
    );
    Ok(())
}

#[cfg(test)]
mod tests;
