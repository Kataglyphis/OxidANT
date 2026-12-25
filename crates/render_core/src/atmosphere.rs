//! A clear sky computed from the air it is seen through, after Hillaire's "A Scalable and Production Ready Sky and
//! Atmosphere Rendering Technique" (2020). The CPU bakes it in milliseconds, and only when something changed it, so
//! both renderers upload one small table (`sky_view.slang`) and draw, reflect and light with the same sky.

mod air;
mod sky_view;
mod table;
#[cfg(test)]
mod tests;

use std::ops::RangeInclusive;

use glam::{Vec3, Vec3A};
use serde::{Deserialize, Serialize};

pub use air::GROUND_ALBEDO;
use air::{Air, Depths, Level};
use sky_view::{SkyView, EYE};
pub use sky_view::{HORIZON_DIP, SKY_VIEW_HEIGHT, SKY_VIEW_WIDTH};

/// The Haze slider: how much dust and water the air holds, as a multiple of a clear day's.
pub const HAZE_RANGE: RangeInclusive<f32> = 0.0..=10.0;
/// The Distance slider: how many kilometres of air the scene's size stands for, 0 for none before the scene.
pub const DISTANCE_RANGE: RangeInclusive<f32> = 0.0..=50.0;

/// The sky the Sun's place and the air give, in place of the photo.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AtmosphereSettings {
    /// Off by default: the photo sky is the scenes' own.
    pub enabled: bool,
    pub haze: f32,
    /// A scene's units say nothing of its real size, so this does; 0 by default, which leaves a room clear.
    pub distance: f32,
}

impl Default for AtmosphereSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            haze: 1.0,
            distance: 0.0,
        }
    }
}

impl AtmosphereSettings {
    /// Every field in its editor range, a non-finite one at its default, as `SunSettings::sanitized`.
    pub fn sanitized(&self) -> Self {
        let defaults = Self::default();
        let within = |value: f32, fallback: f32, range: &RangeInclusive<f32>| {
            let finite = if value.is_finite() { value } else { fallback };
            finite.clamp(*range.start(), *range.end())
        };
        Self {
            enabled: self.enabled,
            haze: within(self.haze, defaults.haze, &HAZE_RANGE),
            distance: within(self.distance, defaults.distance, &DISTANCE_RANGE),
        }
    }
}

/// What a sky depends on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SkyInputs {
    pub haze: f32,
    /// Towards the Sun, of any length.
    pub towards_sun: Vec3,
    /// The Sun's colour times its radiance, over the air.
    pub light: Vec3,
}

/// The air before what a scene shows, even all the way: as it is where the sky's eye stands. None by default.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FarAir {
    /// The optical depth of a way as long as the scene is large.
    pub takes: Vec3,
    /// The Sun's light that endless such air sends to the eye, over the molecules' phase function and over the haze's.
    pub molecules: Vec3,
    pub haze: Vec3,
    /// The light it scattered more than once, which comes from all around alike.
    pub glow: Vec3,
}

/// The sky for the last inputs, and the tables that carry over to the next.
pub struct Atmosphere {
    depths: Depths,
    air: Air,
    view: SkyView,
    haze: f32,
    /// The sine of the Sun's height: the table is relative to its azimuth, so turning it about up changes nothing here.
    sun_height: f32,
    light: Vec3,
    texels: Vec<[f32; 4]>,
}

impl Atmosphere {
    pub fn new(inputs: &SkyInputs) -> Self {
        let (haze, sun_height, light) = sane(inputs);
        let depths = Depths::new();
        let air = Air::new(&depths, haze);
        let view = SkyView::new(&air, sun_height);
        let texels = lit(&view, light);
        Self {
            depths,
            air,
            view,
            haze,
            sun_height,
            light,
            texels,
        }
    }

    /// Bakes what `inputs` changed; whether the sky is another one now.
    pub fn update(&mut self, inputs: &SkyInputs) -> bool {
        let (haze, sun_height, light) = sane(inputs);
        let (new_air, new_sun) = (haze != self.haze, sun_height != self.sun_height);
        if !new_air && !new_sun && light == self.light {
            return false;
        }
        if new_air {
            self.air = Air::new(&self.depths, haze);
        }
        if new_air || new_sun {
            self.view = SkyView::new(&self.air, sun_height);
        }
        (self.haze, self.sun_height, self.light) = (haze, sun_height, light);
        self.texels = lit(&self.view, light);
        true
    }

    /// The sky's radiance, `SKY_VIEW_WIDTH` texels a row, as `sky_view.slang` lays it out; the Sun's disk is not in it.
    pub fn texels(&self) -> &[[f32; 4]] {
        &self.texels
    }

    /// The Sun's light on the scene, dimmed and reddened by the air; none once it has set.
    pub fn sunlight(&self) -> Vec3 {
        self.light * Vec3::from(self.air.sunlight(&Level::new(EYE), self.sun_height))
    }

    /// The air before a scene whose size stands for `distance` kilometres, a non-finite or negative one for none.
    pub fn far_air(&self, distance: f32) -> FarAir {
        if !(distance.is_finite() && distance > 0.0) {
            return FarAir::default();
        }
        let even = self.air.even(&Level::new(EYE), self.sun_height);
        let lit = |share: Vec3A| self.light * Vec3::from(share);
        FarAir {
            takes: Vec3::from(even.takes) * distance,
            molecules: lit(even.molecules),
            haze: lit(even.haze),
            glow: lit(even.glow),
        }
    }

    /// The sky's mean radiance over the directions above and below the horizon.
    pub fn means(&self) -> [Vec3; 2] {
        self.view.means().map(|mean| self.light * Vec3::from(mean))
    }

    /// The sky towards `dir` under a Sun towards `towards_sun`, as `sky_view_radiance` reads it from the texels.
    pub fn radiance(&self, dir: Vec3, towards_sun: Vec3) -> Vec3 {
        self.light * Vec3::from(self.view.radiance(dir, towards_sun))
    }
}

/// The haze, the sine of the Sun's height and the light, each finite and in range.
fn sane(inputs: &SkyInputs) -> (f32, f32, Vec3) {
    let haze = AtmosphereSettings {
        enabled: true,
        haze: inputs.haze,
        ..AtmosphereSettings::default()
    }
    .sanitized()
    .haze;
    let towards = inputs.towards_sun.normalize_or(Vec3::Y);
    let light = if inputs.light.is_finite() {
        inputs.light.max(Vec3::ZERO)
    } else {
        Vec3::ZERO
    };
    (haze, towards.y, light)
}

fn lit(view: &SkyView, light: Vec3) -> Vec<[f32; 4]> {
    let light = Vec3A::from(light);
    let texels = view.texels().iter();
    texels
        .map(|texel| (*texel * light).extend(1.0).to_array())
        .collect()
}
