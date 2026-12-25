//! The computed sky in the C++ namespace `kataglyphis::oxidant::atmosphere`: `kataglyphis_render_core::atmosphere`
//! behind one opaque baker, which keeps its tables between frames.

use glam::Vec3;
use kataglyphis_assets::sky_table::SkyLuminance;
use kataglyphis_render_core::atmosphere::{
    self as core, Atmosphere, SkyInputs, SKY_VIEW_HEIGHT, SKY_VIEW_WIDTH,
};

use crate::{guarded, nothing};

#[cxx::bridge(namespace = "kataglyphis::oxidant::atmosphere")]
pub mod ffi {
    /// What a sky depends on, `SkyInputs` field for field.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct SkyInputs {
        haze: f32,
        /// Towards the Sun, of any length.
        towards_sun: [f32; 3],
        /// The Sun's colour times its radiance, over the air.
        light: [f32; 3],
    }

    /// What the scene takes from the sky besides its table.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct SkyLight {
        /// The Sun's light where it meets the scene; none once it has set.
        sunlight: [f32; 3],
        /// The sky's mean radiance over the directions above and below the horizon.
        above: [f32; 3],
        below: [f32; 3],
    }

    /// The air before the scene, `kataglyphis_render_core::atmosphere::FarAir` field for field: `FogView`'s last four.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct FarAir {
        takes: [f32; 3],
        molecules: [f32; 3],
        haze: [f32; 3],
        glow: [f32; 3],
    }

    /// In texels.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct TableSize {
        width: u32,
        height: u32,
    }

    extern "Rust" {
        type SkyBaker;

        /// The size of every sky's table.
        fn sky_table_size() -> TableSize;
        /// A baker without a sky; its first `follow` bakes one.
        fn new_sky_baker() -> Box<SkyBaker>;
        /// Bakes what `inputs` changed; whether the sky is another one now.
        fn follow(self: &mut SkyBaker, inputs: SkyInputs) -> bool;
        /// The last sky's light; none before the first.
        fn light(self: &SkyBaker) -> SkyLight;
        /// The last sky's air before a scene whose size stands for `distance` kilometres; none before the first sky.
        fn far_air(self: &SkyBaker, distance: f32) -> FarAir;
        /// The last sky's table, four floats a texel, row by row as `sky_view.slang` reads it; empty before the first.
        fn texels(self: &SkyBaker) -> &[f32];
        /// The cells of `sky_table.slang` for the last sky under a Sun towards +X, four floats each, face by face and row by
        /// row: what the path tracer draws directions by. Empty before the first sky and for one without a bright part.
        fn sky_cells(self: &SkyBaker) -> Vec<f32>;
        /// The last sky towards `dir` as the shaders read it, without the Sun's disk; for the renderers' tests.
        fn radiance(self: &SkyBaker, dir: [f32; 3], towards_sun: [f32; 3]) -> [f32; 3];
    }
}

pub fn sky_table_size() -> ffi::TableSize {
    guarded(
        || ffi::TableSize {
            width: SKY_VIEW_WIDTH as u32,
            height: SKY_VIEW_HEIGHT as u32,
        },
        nothing,
    )
}

pub fn new_sky_baker() -> Box<SkyBaker> {
    guarded(Box::default, nothing)
}

/// The sky the C++ renderer holds between frames; `None` until it first shows.
#[derive(Default)]
pub struct SkyBaker {
    sky: Option<Atmosphere>,
}

impl SkyBaker {
    pub fn follow(&mut self, inputs: ffi::SkyInputs) -> bool {
        guarded(|| self.bake(&inputs), nothing)
    }

    pub fn light(&self) -> ffi::SkyLight {
        guarded(
            || self.sky.as_ref().map(light_of).unwrap_or_default(),
            nothing,
        )
    }

    pub fn far_air(&self, distance: f32) -> ffi::FarAir {
        guarded(
            || {
                let sky = self.sky.as_ref();
                sky.map(|sky| far_air_of(sky.far_air(distance)))
                    .unwrap_or_default()
            },
            nothing,
        )
    }

    pub fn texels(&self) -> &[f32] {
        guarded(
            || {
                let sky = self.sky.as_ref();
                sky.map(|sky| sky.texels().as_flattened())
                    .unwrap_or_default()
            },
            nothing,
        )
    }

    pub fn sky_cells(&self) -> Vec<f32> {
        guarded(
            || {
                let sky = self.sky.as_ref();
                sky.map(|sky| cells_of(sky).into_flattened())
                    .unwrap_or_default()
            },
            nothing,
        )
    }

    pub fn radiance(&self, dir: [f32; 3], towards_sun: [f32; 3]) -> [f32; 3] {
        guarded(
            || {
                let sky = self.sky.as_ref();
                sky.map_or([0.0; 3], |sky| {
                    sky.radiance(dir.into(), towards_sun.into()).into()
                })
            },
            nothing,
        )
    }

    fn bake(&mut self, inputs: &ffi::SkyInputs) -> bool {
        let inputs = SkyInputs {
            haze: inputs.haze,
            towards_sun: inputs.towards_sun.into(),
            light: inputs.light.into(),
        };
        if let Some(sky) = &mut self.sky {
            return sky.update(&inputs);
        }
        self.sky = Some(Atmosphere::new(&inputs));
        true
    }
}

fn light_of(sky: &Atmosphere) -> ffi::SkyLight {
    let [above, below] = sky.means();
    ffi::SkyLight {
        sunlight: sky.sunlight().into(),
        above: above.into(),
        below: below.into(),
    }
}

/// The table holds the ground under the air already, so no other joins it.
fn cells_of(sky: &Atmosphere) -> Vec<[f32; 4]> {
    SkyLuminance::smooth(|dir| sky.radiance(dir, Vec3::X)).table(Vec3::ZERO)
}

fn far_air_of(air: core::FarAir) -> ffi::FarAir {
    ffi::FarAir {
        takes: air.takes.into(),
        molecules: air.molecules.into(),
        haze: air.haze.into(),
        glow: air.glow.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn low_sun() -> ffi::SkyInputs {
        ffi::SkyInputs {
            haze: 1.0,
            towards_sun: [1.0, 0.1, 0.0],
            light: [5.0, 4.0, 3.0],
        }
    }

    #[test]
    fn the_baker_hands_over_render_cores_sky() {
        let mut baker = new_sky_baker();
        assert!(baker.texels().is_empty(), "no sky yet");
        assert_eq!(baker.light(), ffi::SkyLight::default());
        assert_eq!(baker.radiance([0.0, 1.0, 0.0], [1.0, 0.1, 0.0]), [0.0; 3]);
        assert_eq!(baker.far_air(10.0), ffi::FarAir::default());
        let inputs = low_sun();
        assert!(baker.follow(inputs), "the first sky");
        assert!(!baker.follow(inputs), "the same one");
        let sky = Atmosphere::new(&SkyInputs {
            haze: inputs.haze,
            towards_sun: inputs.towards_sun.into(),
            light: inputs.light.into(),
        });
        assert_eq!(baker.texels(), sky.texels().as_flattened());
        assert_eq!(baker.light().sunlight, sky.sunlight().to_array());
        assert_eq!(baker.light().above, sky.means()[0].to_array());
        assert_eq!(baker.light().below, sky.means()[1].to_array());
        let (air, expected) = (baker.far_air(10.0), sky.far_air(10.0));
        assert_eq!(air.takes, expected.takes.to_array());
        assert_eq!(air.molecules, expected.molecules.to_array());
        assert_eq!(air.haze, expected.haze.to_array());
        assert_eq!(air.glow, expected.glow.to_array());
        let (dir, sun) = ([0.2, 0.3, -0.5], inputs.towards_sun);
        assert_eq!(
            baker.radiance(dir, sun),
            sky.radiance(dir.into(), sun.into()).to_array()
        );
        let size = sky_table_size();
        assert_eq!(baker.texels().len() as u32, 4 * size.width * size.height);
    }

    /// The glow around a low Sun stands out of its sky, on the side the baked maps have it.
    #[test]
    fn a_low_suns_glow_fills_the_path_tracers_cells() {
        let mut baker = new_sky_baker();
        assert!(baker.sky_cells().is_empty(), "no sky yet");
        baker.follow(low_sun());
        let cells = baker.sky_cells();
        let edge = crate::skybox::sky_cells_edge() as usize;
        assert_eq!(cells.len(), 4 * 6 * edge * edge);
        let draws = |face: usize| -> f32 {
            let first = 4 * face * edge * edge;
            let cells = cells[first..first + 4 * edge * edge].iter();
            cells.skip(2).step_by(4).sum()
        };
        assert!(
            draws(0) > 3.0 * draws(1),
            "{} towards the Sun, {} away",
            draws(0),
            draws(1)
        );
    }

    #[test]
    fn a_sun_that_sank_makes_another_sky_and_a_turned_one_does_not() {
        let mut baker = new_sky_baker();
        baker.follow(low_sun());
        let turned = ffi::SkyInputs {
            towards_sun: [0.0, 0.1, 1.0],
            ..low_sun()
        };
        assert!(
            !baker.follow(turned),
            "the table is relative to the Sun's azimuth"
        );
        let set = ffi::SkyInputs {
            towards_sun: [1.0, -0.2, 0.0],
            ..low_sun()
        };
        assert!(baker.follow(set));
        assert_eq!(baker.light().sunlight, [0.0; 3], "it has set");
    }
}
