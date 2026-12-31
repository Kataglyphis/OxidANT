//! The line round the part an editor picked: its width, and which pixels it may touch.

use glam::{Mat4, Vec2, Vec3};

/// In points.
pub const WIDTH: f32 = 2.0;
/// The widest line, in pixels: `outline.slang` looks this far round every pixel.
pub const MAX_WIDTH: f32 = 8.0;

/// The line's pixels on a picture with that many of them to a point.
pub fn width(pixels_per_point: f32) -> f32 {
    (WIDTH * pixels_per_point).clamp(1.0, MAX_WIDTH)
}

/// The corners of a box, x turning fastest; none for one without a size.
pub fn corners_of((low, high): (Vec3, Vec3)) -> Option<[Vec3; 8]> {
    let corner = |at: usize| {
        let side = |bit: usize| (at >> bit & 1) as f32;
        low + (high - low) * Vec3::new(side(0), side(1), side(2))
    };
    low.cmple(high).all().then(|| std::array::from_fn(corner))
}

/// The pixels a line of `width` round what lies between `corners` may touch as x, y, width and height, in a picture of
/// `size`; the whole of it where no such rectangle can be told, and `None` for a part out of sight. `view_proj` has
/// WebGPU's clip space.
pub fn pixels_of(
    corners: Option<&[Vec3; 8]>,
    view_proj: &Mat4,
    size: (u32, u32),
    width: f32,
) -> Option<[u32; 4]> {
    let whole = Some([0, 0, size.0, size.1]);
    let Some(corners) = corners else {
        return whole;
    };
    let (mut least, mut most) = (Vec2::INFINITY, Vec2::NEG_INFINITY);
    for corner in corners {
        let clip = *view_proj * corner.extend(1.0);
        // A box that reaches past the eye has no such rectangle; nor has one of NaN.
        if clip.w.is_nan() || clip.w <= 1e-6 {
            return whole;
        }
        let shown = Vec2::new(clip.x, -clip.y) / clip.w * 0.5 + 0.5;
        (least, most) = (least.min(shown), most.max(shown));
    }
    let full = Vec2::new(size.0 as f32, size.1 as f32);
    let from = (least * full - width - 1.0).clamp(Vec2::ZERO, full);
    let to = (most * full + width + 1.0).clamp(Vec2::ZERO, full);
    let (from, to) = (from.floor().as_uvec2(), to.ceil().as_uvec2());
    (to.x > from.x && to.y > from.y).then(|| [from.x, from.y, to.x - from.x, to.y - from.y])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_line_is_as_wide_on_every_display_as_the_shader_can_draw() {
        assert_eq!([0.1, 1.0, 1.5, 9.0].map(width), [1.0, 2.0, 3.0, 8.0]);
    }

    #[test]
    fn the_line_touches_only_the_pixels_round_the_box() {
        let size = (200, 100);
        // Looks along -z from the origin; at 1 away, half the height is 1.
        let lens = glam::camera::rh::proj::directx::perspective(
            std::f32::consts::FRAC_PI_2,
            2.0,
            0.1,
            100.0,
        );
        let cube = |at: Vec3| corners_of((at - Vec3::splat(0.5), at + Vec3::splat(0.5)));
        let ahead = cube(Vec3::new(0.0, 0.0, -10.5));
        // The near face spans 1/20 of the half height to each side: 2.5 pixels round (100, 50).
        assert_eq!(
            pixels_of(ahead.as_ref(), &lens, size, 2.0),
            Some([94, 44, 12, 12]),
            "five pixels, and three more on every side"
        );
        let aside = cube(Vec3::new(500.0, 0.0, -10.0));
        assert_eq!(pixels_of(aside.as_ref(), &lens, size, 2.0), None);
        let whole = Some([0, 0, 200, 100]);
        assert_eq!(
            pixels_of(cube(Vec3::ZERO).as_ref(), &lens, size, 2.0),
            whole
        );
        let nowhere = corners_of((Vec3::INFINITY, Vec3::NEG_INFINITY));
        assert_eq!(nowhere, None);
        assert_eq!(pixels_of(None, &lens, size, 2.0), whole);
        let lost = [Vec3::NAN; 8];
        assert_eq!(pixels_of(Some(&lost), &lens, size, 2.0), whole);
    }
}
