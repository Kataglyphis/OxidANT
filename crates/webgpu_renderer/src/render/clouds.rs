//! The volumetric clouds' GPU half: the noise volume's shape and the sky ambient the march scatters.
//! The settings, their ranges and their packing are `kataglyphis_render_core::clouds`, re-exported here.

use glam::Vec3;
pub use kataglyphis_render_core::clouds::{
    CloudAmbient, CloudParams, CloudSettings, BOX_EXTENT_PER_SCALE, CIRRUS_RANGE, COVERAGE_RANGE,
    DENSITY_RANGE, LIGHT_STEPS, MARCH_STEPS, NOISE_PERIOD, OFFSET_RANGE, PILLOWNESS_RANGE,
    SCALE_RANGE, WIND_RANGE,
};

use crate::asset::skybox::CubemapFaces;
use crate::render::ibl::{SKY_GROUND, SKY_HORIZON, SKY_ZENITH};

/// Texels per axis of the noise volume; the shader's `NOISE_VOLUME_EXTENT`.
pub const NOISE_VOLUME_EXTENT: u32 = 128;
/// `cloud_noise.slang`'s `[numthreads]`: 256 invocations, WebGPU's default per-workgroup limit.
pub const NOISE_WORKGROUP_SIZE: [u32; 3] = [8, 8, 4];
/// The noise volume's texel format, the C++ engine's `R16G16B16A16Sfloat`; WebGPU writes it write-only.
pub const NOISE_VOLUME_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
/// Texels per side of the cloud-shadow map; `cloud_shadow.slang`'s `CLOUD_SHADOW_EXTENT`.
pub const CLOUD_SHADOW_EXTENT: u32 = 512;
/// The bake's `[numthreads]` side, `CLOUD_SHADOW_WORKGROUP`: 256 invocations, WebGPU's per-workgroup limit.
pub const CLOUD_SHADOW_WORKGROUP: u32 = 16;
/// The most light-march steps one map texel takes, `CLOUD_SHADOW_MAX_STEPS`.
pub const CLOUD_SHADOW_MAX_STEPS: u32 = 16;
/// The map's optical depth, one float, the C++ engine's `R32Sfloat`; WebGPU writes it write-only and filters it never.
pub const CLOUD_SHADOW_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::R32Float;

/// Only what changes the bake: it sets its own light steps, powder lights the march alone, and it caps march steps.
pub fn cloud_shadow_inputs(params: CloudParams) -> CloudParams {
    let mut inputs = params;
    inputs.light_march[0] = 0.0;
    inputs.parameters[2] = 0.0;
    inputs.parameters[3] = inputs.parameters[3].min(CLOUD_SHADOW_MAX_STEPS as f32);
    inputs
}

/// The procedural sky's ambient: `sky_gradient` averaged per hemisphere over solid angle, the integrals of pow(y, 0.7)
/// and clamp(3y, 0, 1).
pub fn analytic_sky_ambient() -> CloudAmbient {
    let [horizon, zenith, ground] = [SKY_HORIZON, SKY_ZENITH, SKY_GROUND].map(Vec3::from);
    CloudAmbient {
        top: horizon.lerp(zenith, 1.0 / 1.7),
        bottom: horizon.lerp(ground, 5.0 / 6.0),
    }
}

/// The cube map's ambient: the drawn sky's six faces, averaged by `render_core`'s one implementation.
pub fn cubemap_cloud_ambient(faces: &CubemapFaces) -> CloudAmbient {
    let face_len = faces.size as usize * faces.size as usize * 4;
    let face = |index: usize| {
        faces
            .rgba8
            .get(index * face_len..(index + 1) * face_len)
            .unwrap_or(&[][..])
    };
    CloudAmbient::of_cubemap(std::array::from_fn(face), faces.size)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::texture::srgb_to_linear;
    use crate::render::tonemap::aces_tonemap_inverse;

    #[test]
    fn the_noise_dispatch_tiles_the_volume_within_webgpus_workgroup_limit() {
        let invocations: u32 = NOISE_WORKGROUP_SIZE.iter().product();
        let limits = wgpu::Limits::default();
        assert!(invocations <= limits.max_compute_invocations_per_workgroup);
        assert!(NOISE_WORKGROUP_SIZE[2] <= limits.max_compute_workgroup_size_z);
        for size in NOISE_WORKGROUP_SIZE {
            assert_eq!(
                NOISE_VOLUME_EXTENT % size,
                0,
                "the dispatch must cover every texel"
            );
        }
        assert!(NOISE_VOLUME_EXTENT <= limits.max_texture_dimension_3d);
    }

    #[test]
    fn the_shadow_bake_tiles_the_map_within_webgpus_workgroup_limit() {
        let limits = wgpu::Limits::default();
        assert!(
            CLOUD_SHADOW_WORKGROUP * CLOUD_SHADOW_WORKGROUP
                <= limits.max_compute_invocations_per_workgroup
        );
        assert_eq!(
            CLOUD_SHADOW_EXTENT % CLOUD_SHADOW_WORKGROUP,
            0,
            "the dispatch must cover every texel"
        );
        assert!(CLOUD_SHADOW_EXTENT <= limits.max_texture_dimension_2d);
    }

    #[test]
    fn the_analytic_ambient_is_the_procedural_skys_hemisphere_mean() {
        // Rows uniform in latitude, so each is weighted by the solid angle it spans.
        let sky = crate::render::ibl::EquirectImage::sky(1, 2048);
        let mut sums = [Vec3::ZERO; 2];
        let mut weights = [0.0f32; 2];
        for (row, texel) in sky.rgba32f.as_chunks::<4>().0.iter().enumerate() {
            let latitude = (0.5 - (row as f32 + 0.5) / 2048.0) * std::f32::consts::PI;
            let half = usize::from(latitude < 0.0);
            sums[half] += Vec3::new(texel[0], texel[1], texel[2]) * latitude.cos();
            weights[half] += latitude.cos();
        }
        let ambient = analytic_sky_ambient();
        assert!(ambient.top.abs_diff_eq(sums[0] / weights[0], 2e-3));
        assert!(ambient.bottom.abs_diff_eq(sums[1] / weights[1], 2e-3));
    }

    #[test]
    fn a_solid_cube_maps_ambient_is_its_untonemapped_colour_per_hemisphere() {
        let blue = [0, 0, 255, 255];
        let red = [255, 0, 0, 255];
        let grey = [128, 128, 128, 255];
        let faces = CubemapFaces::solid([grey, grey, blue, red, grey, grey]);
        let ambient = cubemap_cloud_ambient(&faces);
        let grey_radiance = aces_tonemap_inverse(srgb_to_linear(128));
        let full = aces_tonemap_inverse(1.0);
        // The side faces' single row lies on the horizon, so it counts half toward each hemisphere.
        let expected_top = (Vec3::new(0.0, 0.0, full) + Vec3::splat(grey_radiance) * 2.0) / 3.0;
        let expected_bottom = (Vec3::new(full, 0.0, 0.0) + Vec3::splat(grey_radiance) * 2.0) / 3.0;
        assert!(ambient.top.abs_diff_eq(expected_top, 1e-4), "{ambient:?}");
        assert!(
            ambient.bottom.abs_diff_eq(expected_bottom, 1e-4),
            "{ambient:?}"
        );
        assert!(
            (aces_tonemap_inverse(0.5) - 0.5).abs() > 0.05,
            "the inverse curve is not the identity"
        );
    }
}
