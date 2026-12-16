//! The colour maths both renderers and the C++ engine share: `aces.slang`'s tonemap pair and sRGB's transfer curve.

/// `aces.slang`'s ACES_A to ACES_E: the tonemap is x (a x + b) / (x (c x + d) + e), clamped to [0, 1].
pub const ACES_COEFFICIENTS: [f32; 5] = [2.51, 0.03, 2.43, 0.59, 0.14];

/// `aces.slang`'s `aces_tonemap` on one channel.
pub fn aces_tonemap(x: f32) -> f32 {
    let [a, b, c, d, e] = ACES_COEFFICIENTS;
    ((x * (a * x + b)) / (x * (c * x + d) + e)).clamp(0.0, 1.0)
}

/// `aces.slang`'s `aces_tonemap_inverse`: the radiance whose tonemap shows `display`.
pub fn aces_tonemap_inverse(display: f32) -> f32 {
    let [a, b, c, d, e] = ACES_COEFFICIENTS;
    let y = display.clamp(0.0, 1.0);
    let (qa, qb) = (a - c * y, b - d * y);
    (-qb + (qb * qb + 4.0 * qa * e * y).sqrt()) / (2.0 * qa)
}

/// sRGB's transfer curve: one encoded byte to linear light.
pub fn srgb_to_linear(byte: u8) -> f32 {
    let c = f32::from(byte) / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn srgb_endpoints_and_a_mid_grey() {
        assert_eq!(srgb_to_linear(0), 0.0);
        assert!((srgb_to_linear(255) - 1.0).abs() < 1e-6);
        assert!((srgb_to_linear(128) - 0.215_861).abs() < 1e-5);
    }

    #[test]
    fn the_inverse_undoes_the_tonemap_on_every_display_level() {
        for step in 0..=20 {
            let display = step as f32 / 20.0;
            let back = aces_tonemap(aces_tonemap_inverse(display));
            assert!(
                (back - display).abs() < 1e-5,
                "{display} came back as {back}"
            );
        }
    }
}
