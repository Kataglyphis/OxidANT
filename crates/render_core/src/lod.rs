//! Which level of detail a mesh is drawn at: the coarsest one whose error covers no more than a pixel. The error of a
//! level is a length in its mesh's units, how far it strays from the full mesh.

use glam::{Mat4, Vec3};

/// The widest change, in pixels of the scene's picture, that a level may bring.
pub const ERROR_LIMIT_PX: f32 = 1.0;

/// The editors' row for the switch.
pub const LABEL: &str = "LEVELS OF DETAIL";
pub const HINT: &str = "Draws a mesh with fewer triangles where that changes less than a pixel. \
     Shadows and ray tracing keep every triangle. A scene gets its levels as it loads, which then takes longer: \
     load it again after switching this on.";

/// Where the camera's distances are measured from, and how large they make things.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LodView {
    pub eye: Vec3,
    /// The pixels a unit of length covers at the picture's middle, one unit away.
    pub focal_px: f32,
}

impl LodView {
    /// `y_scale` is the projection's, the cotangent of half the field of view; `height` the scene picture's.
    pub fn new(eye: Vec3, y_scale: f32, height: u32) -> Self {
        Self {
            eye,
            focal_px: 0.5 * height as f32 * y_scale.abs(),
        }
    }

    /// The pixels a unit of length covers at most anywhere in the box, turned to the camera; infinite around the eye.
    /// The camera's direction does not count, so a turn of the head changes no level.
    pub fn pixels_per_unit(&self, (min, max): (Vec3, Vec3)) -> f32 {
        self.focal_px / self.eye.distance(self.eye.clamp(min, max))
    }
}

/// The level to draw: 0 for the full mesh, else one more than an index into `errors`, which go from fine to coarse.
/// `bounds` is the mesh's box in the world, `scale` how much its transform enlarges it at most.
pub fn pick_level(view: &LodView, bounds: (Vec3, Vec3), scale: f32, errors: &[f32]) -> usize {
    // Unknown bounds keep full detail, and `clamp` wants them in order.
    if errors.is_empty() || !bounds.0.cmple(bounds.1).all() {
        return 0;
    }
    let pixels = view.pixels_per_unit(bounds) * scale;
    // An infinite scale times no error is no number, which is not within the limit either.
    errors
        .iter()
        .rposition(|error| error * pixels <= ERROR_LIMIT_PX)
        .map_or(0, |level| level + 1)
}

/// The most `placed` lengthens anything: exact for a rotation with a scale per axis, never too small for a shear.
pub fn largest_scale(placed: &Mat4) -> f32 {
    let axes = [placed.x_axis, placed.y_axis, placed.z_axis].map(|axis| axis.truncate());
    // Gershgorin's bound on the largest eigenvalue of the matrix times its transpose.
    let row = |axis: Vec3| axes.iter().map(|other| axis.dot(*other).abs()).sum::<f32>();
    axes.map(row).into_iter().fold(0.0, f32::max).sqrt()
}

#[cfg(test)]
mod tests {
    use glam::{Quat, Vec4};

    use super::*;

    /// 1000 pixels high at a field of view of 90 degrees: a unit covers 500 pixels at a distance of 1.
    fn view() -> LodView {
        LodView::new(Vec3::ZERO, 1.0, 1000)
    }

    /// A unit box whose near side is `distance` before the eye.
    fn ahead(distance: f32) -> (Vec3, Vec3) {
        (
            Vec3::new(-0.5, -0.5, -distance - 1.0),
            Vec3::new(0.5, 0.5, -distance),
        )
    }

    const ERRORS: [f32; 3] = [0.01, 0.02, 0.04];

    #[test]
    fn the_coarsest_level_within_a_pixel_is_drawn() {
        // The limits: 0.01 units are a pixel at 5 units, 0.02 at 10, 0.04 at 20.
        for (distance, level) in [
            (1.0, 0),
            (4.9, 0),
            (5.1, 1),
            (9.9, 1),
            (10.1, 2),
            (19.9, 2),
            (20.1, 3),
            (1.0e6, 3),
        ] {
            assert_eq!(
                pick_level(&view(), ahead(distance), 1.0, &ERRORS),
                level,
                "at {distance}"
            );
        }
    }

    #[test]
    fn a_picture_of_more_pixels_a_longer_lens_and_a_larger_scale_ask_for_more_detail() {
        let at = |view: &LodView, scale: f32| pick_level(view, ahead(10.1), scale, &ERRORS);
        assert_eq!(at(&view(), 1.0), 2);
        assert_eq!(at(&LodView::new(Vec3::ZERO, 1.0, 2000), 1.0), 1);
        assert_eq!(at(&LodView::new(Vec3::ZERO, 2.0, 1000), 1.0), 1);
        assert_eq!(at(&view(), 2.0), 1);
        assert_eq!(at(&view(), 0.5), 3);
    }

    #[test]
    fn a_projection_with_y_down_picks_the_same() {
        assert_eq!(
            LodView::new(Vec3::ONE, -1.5, 720),
            LodView::new(Vec3::ONE, 1.5, 720)
        );
    }

    /// The nearest part of a large mesh decides, wherever its middle is.
    #[test]
    fn an_eye_in_the_box_sees_full_detail() {
        let around = (Vec3::splat(-100.0), Vec3::splat(100.0));
        assert_eq!(pick_level(&view(), around, 1.0, &ERRORS), 0);
        assert_eq!(pick_level(&view(), around, 1.0, &[0.0]), 0);
    }

    #[test]
    fn unknown_bounds_scales_and_errors_keep_full_detail() {
        let far = ahead(1.0e6);
        let inverted = (Vec3::INFINITY, Vec3::NEG_INFINITY);
        assert_eq!(pick_level(&view(), inverted, 1.0, &ERRORS), 0);
        assert_eq!(pick_level(&view(), (Vec3::NAN, Vec3::NAN), 1.0, &ERRORS), 0);
        assert_eq!(pick_level(&view(), far, f32::NAN, &ERRORS), 0);
        assert_eq!(pick_level(&view(), far, f32::INFINITY, &ERRORS), 0);
        assert_eq!(pick_level(&view(), far, 1.0, &[]), 0);
        assert_eq!(pick_level(&view(), far, 1.0, &[f32::NAN]), 0);
    }

    #[test]
    fn a_transform_enlarges_by_its_largest_axis_and_a_shear_by_no_less_than_it_does() {
        let turned = Mat4::from_scale_rotation_translation(
            Vec3::new(1.0, 3.0, 2.0),
            Quat::from_rotation_y(0.7),
            Vec3::splat(9.0),
        );
        assert!((largest_scale(&turned) - 3.0).abs() < 1e-5);
        let sheared = Mat4::from_cols(Vec4::X, Vec4::new(1.0, 1.0, 0.0, 0.0), Vec4::Z, Vec4::W);
        // The golden ratio is what this shear lengthens most.
        assert!((1.618..1.75).contains(&largest_scale(&sheared)));
        assert_eq!(largest_scale(&Mat4::ZERO), 0.0);
    }
}
