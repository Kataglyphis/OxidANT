//! A linear picture as a Radiance `.hdr` file, for both renderers' export: scene radiance before exposure and tonemap.

use anyhow::Context as _;
use image::codecs::hdr::HdrEncoder;
use image::Rgb;

/// `rgb` holds three floats a pixel, row-major from the top. The format has no NaN, infinity or negative light: those
/// store as black and the largest value.
pub fn encode_hdr(width: u32, height: u32, rgb: &[f32]) -> anyhow::Result<Vec<u8>> {
    let pixels = u64::from(width) * u64::from(height);
    anyhow::ensure!(
        pixels > 0 && rgb.len() as u64 == pixels * 3,
        "{} floats are no {width} x {height} picture",
        rgb.len()
    );
    let light: Vec<Rgb<f32>> = rgb
        .as_chunks::<3>()
        .0
        .iter()
        .map(|&pixel| Rgb(pixel.map(storable)))
        .collect();
    let mut bytes = Vec::new();
    HdrEncoder::new(&mut bytes)
        .encode(&light, width as usize, height as usize)
        .context("encoding the .hdr file")?;
    Ok(bytes)
}

/// The shared exponent's largest value is near 2^127; a half float's, the most either renderer holds, is far below.
fn storable(light: f32) -> f32 {
    if light.is_nan() {
        0.0
    } else {
        light.clamp(0.0, 65504.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn decode(bytes: &[u8]) -> image::Rgb32FImage {
        image::load_from_memory_with_format(bytes, image::ImageFormat::Hdr)
            .expect("a readable .hdr")
            .to_rgb32f()
    }

    /// Long and short rows, since the format compresses only rows of 8 to 32767 pixels.
    #[test]
    fn a_picture_comes_back_within_the_formats_precision() {
        for (width, height) in [(3u32, 2u32), (16, 5)] {
            let rgb: Vec<f32> = (0..width * height * 3)
                .map(|i| 0.01 * 1.3f32.powi((i % 40) as i32))
                .collect();
            let back = decode(&encode_hdr(width, height, &rgb).expect("encodes"));
            assert_eq!(back.dimensions(), (width, height));
            for (got, want) in back.pixels().zip(rgb.as_chunks::<3>().0) {
                let brightest = want.iter().copied().fold(0.0, f32::max);
                for channel in 0..3 {
                    // Eight bits of the brightest channel's power of two.
                    assert!(
                        (got.0[channel] - want[channel]).abs() <= brightest / 128.0,
                        "{got:?} is not {want:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn what_the_format_cannot_hold_becomes_black_or_the_largest_value() {
        let rgb = [f32::NAN, -3.0, 0.0, f32::INFINITY, 0.0, 0.0];
        let back = decode(&encode_hdr(2, 1, &rgb).expect("encodes"));
        assert_eq!(back.get_pixel(0, 0).0, [0.0; 3]);
        let bright = back.get_pixel(1, 0).0;
        assert!((65000.0..=65536.0).contains(&bright[0]), "{bright:?}");
    }

    #[test]
    fn floats_that_are_no_such_picture_are_refused() {
        assert!(encode_hdr(2, 2, &[0.0; 11]).is_err());
        assert!(encode_hdr(0, 4, &[]).is_err());
    }
}
