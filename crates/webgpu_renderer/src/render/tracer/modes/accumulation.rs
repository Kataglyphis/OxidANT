//! When the path tracer's running mean starts over: the C++ `PathTracingHistoryKey`, plus what the C++ resets elsewhere.

use glam::{Mat4, Vec3, Vec4};
use kataglyphis_render_core::denoise::DenoiseView;
use kataglyphis_render_core::fog::FogParams;

use super::settings::TraceSettings;
use crate::render::clouds::{cloud_shadow_inputs, CloudParams, CloudSettings};

/// Everything a path-traced sample depends on; a frame whose key differs from the last one's starts over.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AccumulationKey {
    /// The camera: view, projection and the viewport's lens shift in one matrix.
    pub view_proj: Mat4,
    pub eye: Vec3,
    /// The output in pixels; the accumulation holds one mean per pixel.
    pub size: (u32, u32),
    /// Towards the sun, as the renderer holds it.
    pub light_dir: Vec3,
    /// Colour and intensity: the sun's radiance and the sky's sun disk.
    pub light_color_intensity: Vec4,
    /// How wide the sun is, as the tangent of its angular radius.
    pub sun_tan_radius: f32,
    /// How strongly the sky lights a path: the raster's ambient strength times its environment intensity.
    pub sky_light: f32,
    pub settings: TraceSettings,
    /// The traced scene's generation: a new build, or instances moved (the model transform, animation).
    pub scene: u64,
    /// A fingerprint of the punctual lights as packed for the GPU: any light added, moved or recoloured.
    pub lights: u64,
    /// The bound environment's generation: one set or cleared.
    pub environment: u64,
    /// The drawn sky a camera miss sees: the sky pass's cube generation and its mode.
    pub sky: (u64, u32),
    /// The clouds that shadow the sun, [`cloud_shadow_shape`]'s; `None` while they cast no shadow.
    pub clouds: Option<CloudParams>,
    pub fog: FogParams,
}

/// The clouds as the sun's shadow depends on them, the wind left out: under wind the mean averages the moving shadow.
pub fn cloud_shadow_shape(clouds: &CloudSettings) -> Option<CloudParams> {
    (clouds.enabled && clouds.shadows).then(|| cloud_shadow_inputs(clouds.params()))
}

impl AccumulationKey {
    /// Whether `other` sees the same scene under the same light, from wherever.
    fn differs_by_the_camera(&self, other: &Self) -> bool {
        let (view_proj, eye) = (self.view_proj, self.eye);
        Self {
            view_proj,
            eye,
            fog: other.fog.seen_from(&self.fog),
            ..*other
        } == *self
    }
}

/// How many samples the accumulation holds, and the key they were traced under.
#[derive(Clone, Debug, Default)]
pub struct Accumulation {
    key: Option<AccumulationKey>,
    samples: u64,
    view: DenoiseView,
}

impl Accumulation {
    /// Opens a frame under `key` and returns the samples it adds to: none after a change or a reset.
    pub fn begin(&mut self, key: AccumulationKey) -> u64 {
        if self.key != Some(key) {
            // A mean without a sample drew nothing that could go on.
            let only_the_camera = self.samples > 0
                && self
                    .key
                    .is_some_and(|last| last.differs_by_the_camera(&key));
            self.view
                .start(key.view_proj, only_the_camera, self.samples);
            self.key = Some(key);
            self.samples = 0;
        }
        self.samples
    }

    /// Counts the samples a frame added.
    pub fn add(&mut self, samples: u64) {
        self.samples += samples;
    }

    /// Forgets the mean: the next frame starts over, whatever its key.
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// What the denoiser may join the mean with.
    pub fn view(&self) -> DenoiseView {
        self.view
    }

    /// Samples per pixel in the mean.
    pub fn samples(&self) -> u64 {
        self.samples
    }
}

#[cfg(test)]
mod tests {
    use kataglyphis_render_core::sun::{tan_radius, SunSettings};

    use super::*;
    use crate::render::tracer::modes::settings::FurnaceSettings;

    fn key() -> AccumulationKey {
        let sun = SunSettings::default();
        AccumulationKey {
            view_proj: Mat4::IDENTITY,
            eye: Vec3::new(0.0, 1.0, 4.0),
            size: (64, 48),
            light_dir: sun.direction,
            light_color_intensity: sun.light_color_intensity(),
            sun_tan_radius: tan_radius(sun.angular_size),
            sky_light: sun.ambient,
            settings: TraceSettings::default(),
            scene: 1,
            lights: 7,
            environment: 0,
            sky: (0, 0),
            clouds: None,
            fog: FogParams::default(),
        }
    }

    /// The accumulation after one frame under `first` and the samples a second frame under `second` adds to.
    fn after(first: AccumulationKey, second: AccumulationKey) -> u64 {
        let mut accumulation = Accumulation::default();
        assert_eq!(accumulation.begin(first), 0);
        accumulation.add(8);
        accumulation.begin(second)
    }

    #[test]
    fn an_unchanged_key_keeps_accumulating() {
        let mut accumulation = Accumulation::default();
        for frame in 0..3u64 {
            assert_eq!(accumulation.begin(key()), frame * 8);
            accumulation.add(8);
        }
        assert_eq!(accumulation.samples(), 24);
    }

    #[test]
    fn every_premise_of_the_mean_starts_it_over() {
        let edits: [fn(&mut AccumulationKey); 20] = [
            |k| k.view_proj = Mat4::from_translation(Vec3::X * 1e-3),
            |k| k.eye.x += 1e-3,
            |k| k.size.0 += 1,
            |k| k.light_dir.z += 0.01,
            |k| k.light_color_intensity.w -= 1.0,
            |k| k.sun_tan_radius = 0.0,
            |k| k.sky_light = 1.0,
            |k| k.settings.samples_per_pixel = 4,
            |k| k.settings.max_bounces = 1,
            |k| k.settings.sample_sky = false,
            |k| k.settings.sample_emitters = false,
            |k| k.settings.furnace = Some(FurnaceSettings::default()),
            |k| k.scene += 1,
            |k| k.lights ^= 1,
            |k| k.environment += 1,
            |k| k.sky.0 += 1,
            |k| k.sky.1 = 2,
            |k| k.clouds = cloud_shadow_shape(&shadowing()),
            |k| {
                let mut denser = shadowing();
                denser.density = 0.9;
                k.clouds = cloud_shadow_shape(&denser);
            },
            |k| k.fog.air[0] = 0.1,
        ];
        let base = key();
        for edit in edits {
            let mut changed = base;
            edit(&mut changed);
            assert_eq!(after(base, changed), 0, "{changed:?}");
        }
        assert_eq!(after(base, base), 8);
    }

    fn shadowing() -> CloudSettings {
        CloudSettings {
            enabled: true,
            ..CloudSettings::default()
        }
    }

    #[test]
    fn the_wind_keeps_the_mean_and_every_other_cloud_change_starts_it_over() {
        let mut clouds = shadowing();
        assert!(clouds.wind != Vec3::ZERO, "the default clouds drift");
        let base = AccumulationKey {
            clouds: cloud_shadow_shape(&clouds),
            ..key()
        };
        // The shape packs no time, so a frame later in the wind keeps the key.
        assert_ne!(clouds.params_at(3.0), clouds.params_at(0.0));
        assert_eq!(after(base, base), 8);
        let edits: [fn(&mut CloudSettings); 6] = [
            |c| c.coverage = 0.2,
            |c| c.scale.y *= 2.0,
            |c| c.offset.x += 1.0,
            |c| c.march_steps = 32,
            |c| c.shadows = false,
            |c| c.enabled = false,
        ];
        for edit in edits {
            let mut changed = clouds;
            edit(&mut changed);
            let other = AccumulationKey {
                clouds: cloud_shadow_shape(&changed),
                ..key()
            };
            assert_eq!(after(base, other), 0, "{changed:?}");
        }
        clouds.wind = Vec3::new(-50.0, 3.0, 7.0);
        assert_eq!(
            cloud_shadow_shape(&clouds),
            base.clouds,
            "the wind's velocity is no shape either"
        );
    }

    #[test]
    fn settings_the_bake_ignores_keep_the_mean() {
        let capped = CloudSettings {
            march_steps: 16,
            ..shadowing()
        };
        let ignored: [fn(&mut CloudSettings); 4] = [
            |c| c.light_steps = 12,
            |c| c.powder = !c.powder,
            |c| c.march_steps = 64,
            |c| c.half_resolution = !c.half_resolution,
        ];
        for edit in ignored {
            let mut changed = capped;
            edit(&mut changed);
            assert_eq!(
                cloud_shadow_shape(&changed),
                cloud_shadow_shape(&capped),
                "{changed:?}"
            );
        }
        // Below the bake's cap the march's steps set its own.
        let fewer = CloudSettings {
            march_steps: 8,
            ..capped
        };
        assert_ne!(cloud_shadow_shape(&fewer), cloud_shadow_shape(&capped));
    }

    #[test]
    fn only_a_moved_camera_lets_the_denoiser_keep_the_last_view() {
        let last_view_after = |edit: fn(&mut AccumulationKey)| {
            let mut accumulation = Accumulation::default();
            accumulation.begin(key());
            accumulation.add(8);
            let mut changed = key();
            edit(&mut changed);
            accumulation.begin(changed);
            let view = accumulation.view();
            (view.uniforms((1, 1), 0, 0).last[0], view.stream())
        };
        let moved = |k: &mut AccumulationKey| {
            k.view_proj = Mat4::from_translation(Vec3::X);
            k.eye.x += 1.0;
            k.fog.eye[0] += 1.0;
            k.fog.axis[2] -= 0.1;
        };
        assert_eq!(last_view_after(moved), (1, 9), "other numbers go on");
        assert_eq!(last_view_after(|k| k.light_dir.z += 0.01), (0, 1));
        assert_eq!(last_view_after(|k| k.scene += 1), (0, 1));
        assert_eq!(last_view_after(|k| k.fog.air[0] = 0.1), (0, 1));
    }

    #[test]
    fn a_view_that_drew_nothing_is_not_kept() {
        let mut accumulation = Accumulation::default();
        accumulation.begin(key());
        accumulation.begin(AccumulationKey {
            view_proj: Mat4::from_translation(Vec3::X),
            ..key()
        });
        assert_eq!(accumulation.view().uniforms((1, 1), 0, 0).last[0], 0);
    }

    #[test]
    fn a_reset_starts_over_under_the_same_key() {
        let mut accumulation = Accumulation::default();
        accumulation.begin(key());
        accumulation.add(8);
        accumulation.reset();
        assert_eq!(accumulation.samples(), 0);
        assert_eq!(accumulation.begin(key()), 0);
    }
}
