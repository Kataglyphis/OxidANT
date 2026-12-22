//! The camera lens: a perspective in reversed clip depth, 1 (near) to 0 (far), whose centre lands on the scene viewport.

// glam's `directx` convention is NDC Z in [0,1], Y up: wgpu's, and the old `Mat4::*_rh` exactly.
use glam::camera::rh::proj::directx as clip;
use glam::Mat4;

use crate::viewport::SceneViewport;

/// `scene_depth.slang`'s `NEAR_DEPTH` and `FAR_DEPTH`: what the lens gives its near and its far plane. Reversed, since
/// a float is finest near 0, where the projection crowds the distance. Shadow maps keep 0 at the light.
pub const NEAR_DEPTH: f32 = 1.0;
/// A cleared depth buffer's value too: behind every surface.
pub const FAR_DEPTH: f32 = 0.0;

/// A `fov_y_deg` lens from `near` to `far` on `viewport`, whose aspect it takes; `frame_aspect` is the whole frame's.
/// WebGPU's clip space, Y up: the C++ engine's Vulkan projection is this matrix with row 1 negated.
/// An empty frame (a zero, infinite or NaN `frame_aspect`) takes aspect 1, as the C++ `viewportAspectRatio`.
pub fn perspective(
    fov_y_deg: f32,
    frame_aspect: f32,
    near: f32,
    far: f32,
    viewport: SceneViewport,
) -> Mat4 {
    let rect = viewport.sanitized();
    let aspect = rect.aspect(frame_aspect);
    let aspect = if aspect.is_finite() && aspect > 0.0 {
        aspect
    } else {
        1.0
    };
    // Swapped planes give the reversed depth.
    let lens = clip::perspective(fov_y_deg.to_radians(), aspect, far, near);
    // Skipping the identity keeps a full-frame camera's matrix bit for bit what it was.
    if rect.is_full() {
        lens
    } else {
        rect.remap() * lens
    }
}

/// The depth `projection` gives a point infinitely far away: 1 / distance is proportional to how far a depth lies above
/// it, which `gtao_nearness` reads.
pub fn depth_at_infinity(projection: &Mat4) -> f32 {
    -projection.z_axis.z
}

#[cfg(test)]
mod tests {
    use glam::{Vec2, Vec3};

    use super::*;

    const DOCKED: SceneViewport = SceneViewport {
        x0: 0.155,
        y0: 0.04,
        x1: 0.79,
        y1: 0.77,
    };

    #[test]
    fn a_full_frame_lens_is_the_plain_perspective_bit_for_bit() {
        let aspect = 1600.0 / 900.0;
        let plain = clip::perspective(45f32.to_radians(), aspect, 1000.0, 0.1);
        assert_eq!(
            perspective(45.0, aspect, 0.1, 1000.0, SceneViewport::FULL),
            plain
        );
    }

    #[test]
    fn the_depth_falls_from_one_on_the_near_plane_to_zero_on_the_far_one() {
        let lens = perspective(60.0, 1.5, 0.25, 400.0, DOCKED);
        let depth = |distance: f32| lens.project_point3(Vec3::new(0.0, 0.0, -distance)).z;
        assert!((depth(0.25) - NEAR_DEPTH).abs() < 1e-6, "{}", depth(0.25));
        assert!((depth(400.0) - FAR_DEPTH).abs() < 1e-6, "{}", depth(400.0));
        assert!(depth(1.0) > depth(2.0), "nearer is larger");
    }

    /// Under a docked viewport too, which shifts the picture and not the depth.
    #[test]
    fn a_depths_gap_to_infinity_is_proportional_to_one_over_the_distance() {
        let lens = perspective(45.0, 1.6, 0.1, 100.0, DOCKED);
        let infinity = depth_at_infinity(&lens);
        let gap_times_distance = [0.2_f32, 1.0, 7.0, 90.0].map(|distance| {
            (lens.project_point3(Vec3::new(0.3, -0.2, -distance)).z - infinity) * distance
        });
        for product in gap_times_distance {
            let off = (product / gap_times_distance[0] - 1.0).abs();
            assert!(off < 1e-3, "{gap_times_distance:?}");
        }
        assert!(gap_times_distance[0] > 0.0);
    }

    #[test]
    fn the_shaders_name_the_same_depths() {
        let slang = include_str!("../../../shaders/common/scene_depth.slang");
        for (name, depth) in [("NEAR_DEPTH", NEAR_DEPTH), ("FAR_DEPTH", FAR_DEPTH)] {
            let line = format!("\nstatic const float {name} = {depth:.1};\n");
            assert!(slang.contains(&line), "scene_depth.slang has no{line}");
        }
    }

    /// Distances a thousandth apart at the far end of an 8 km scene keep their own depths, which 0 to 1 cannot tell.
    #[test]
    fn a_float_tells_far_surfaces_apart() {
        let (near, far) = (16_000.0 / 50_000.0, 16_000.0);
        let steps = |projection: Mat4| {
            let depth = |distance: f32| projection.project_point3(Vec3::new(0.0, 0.0, -distance)).z;
            (depth(8_000.0).to_bits()).abs_diff(depth(8_008.0).to_bits())
        };
        let reversed = steps(perspective(45.0, 1.0, near, far, SceneViewport::FULL));
        let standard = steps(clip::perspective(45f32.to_radians(), 1.0, near, far));
        assert!(standard <= 1, "{standard} floats between them");
        assert!(reversed > 1_000, "{reversed} floats between them");
    }

    #[test]
    fn the_lens_axis_lands_on_the_rect_centre_with_the_rects_aspect() {
        let lens = perspective(45.0, 1600.0 / 900.0, 0.1, 1000.0, DOCKED);
        let ndc = lens.project_point3(Vec3::new(0.0, 0.0, -5.0));
        let fraction = Vec2::new((ndc.x + 1.0) * 0.5, (1.0 - ndc.y) * 0.5);
        let centre = Vec2::new(DOCKED.x0 + DOCKED.x1, DOCKED.y0 + DOCKED.y1) * 0.5;
        assert!(fraction.abs_diff_eq(centre, 1e-5), "{fraction} vs {centre}");
        let unshifted = DOCKED.remap().inverse() * lens;
        let rect_aspect = DOCKED.aspect(1600.0 / 900.0);
        assert!((unshifted.y_axis.y / unshifted.x_axis.x - rect_aspect).abs() < 1e-4);
    }

    #[test]
    fn an_empty_frame_has_aspect_one() {
        let square = DOCKED.remap() * clip::perspective(45f32.to_radians(), 1.0, 100.0, 0.1);
        for (width, height) in [(1600.0f32, 0.0f32), (0.0, 0.0), (0.0, 768.0)] {
            assert_eq!(
                perspective(45.0, width / height, 0.1, 100.0, DOCKED),
                square,
                "{width} by {height}"
            );
        }
    }

    #[test]
    fn a_degenerate_rect_draws_the_whole_frame() {
        let sliver = SceneViewport {
            x1: 0.01,
            ..SceneViewport::FULL
        };
        assert_eq!(
            perspective(60.0, 2.0, 0.5, 50.0, sliver),
            perspective(60.0, 2.0, 0.5, 50.0, SceneViewport::FULL)
        );
    }
}
