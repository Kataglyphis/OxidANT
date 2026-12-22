//! Pure-CPU bounds and frustum-culling geometry.
//! See `../../docs/renderer-bounds-invariant.md` § The rule

// The frustum tests moved to kataglyphis_render_core, which shares its verdicts with the C++ engine.
pub(crate) use kataglyphis_render_core::frustum::Frustum;

// The boxes moved to kataglyphis_assets, whose animator bounds the C++ engine's posed meshes with them.
pub(crate) use kataglyphis_assets::bounds::{
    compute_world_bounds, instanced_bounds, primitive_world_aabb, transform_aabb, PoseBounds,
};

// The tracer's skinning moved to kataglyphis_assets with the normal matrix it reads.
pub(crate) use kataglyphis_assets::skin::normal_matrix_of;

#[cfg(test)]
mod tests {
    use glam::{Mat4, Vec3};

    use super::*;
    use crate::scene::camera::OrbitCamera;

    #[test]
    fn a_singular_model_matrix_yields_a_finite_normal_matrix() {
        // Zero scale on an axis is how Blender hides an object.
        let squashed = Mat4::from_scale(Vec3::new(1.0, 0.0, 1.0));
        assert!(
            !squashed.inverse().is_finite(),
            "precondition: inverse is not finite"
        );
        assert!(
            normal_matrix_of(squashed).is_finite(),
            "guard must return something finite"
        );
        // A well-formed matrix must still get the real inverse-transpose.
        let ok = Mat4::from_scale(Vec3::new(2.0, 1.0, 1.0));
        let expected = ok.inverse().transpose();
        assert!((normal_matrix_of(ok) - expected).abs_diff_eq(Mat4::ZERO, 1e-6));
    }

    #[test]
    fn frustum_culls_out_of_view_aabbs() {
        let camera = OrbitCamera::default();
        let frustum = Frustum::from_view_proj(&camera.view_projection(1.0));

        // Cube at the orbit target is visible.
        assert!(frustum.intersects_aabb(Vec3::splat(-0.5), Vec3::splat(0.5)));
        // A cube far off to the side is culled.
        assert!(
            !frustum.intersects_aabb(Vec3::new(1000.0, -0.5, -0.5), Vec3::new(1001.0, 0.5, 0.5))
        );
        // Behind the camera is culled.
        let eye = camera.eye();
        let behind = eye + (eye - Vec3::ZERO).normalize() * 10.0;
        assert!(!frustum.intersects_aabb(behind - Vec3::splat(0.4), behind + Vec3::splat(0.4)));
    }
}
