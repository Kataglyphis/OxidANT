//! How a lit scene becomes a picture, in both renderers: the editors' POST section, its ranges and its defaults.

use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};

use crate::clamp::within;
use crate::lenient::known;

/// The Exposure slider, in stops.
pub const EXPOSURE_RANGE: RangeInclusive<f32> = -4.0..=4.0;
/// The Adaptation slider: how fast auto exposure settles.
pub const ADAPTATION_RANGE: RangeInclusive<f32> = 0.1..=10.0;
/// The Bloom slider.
pub const BLOOM_RANGE: RangeInclusive<f32> = 0.0..=2.0;
/// The Grade slider: how much of a loaded colour table shows.
pub const COLOR_TABLE_RANGE: RangeInclusive<f32> = 0.0..=1.0;
/// The SSAO slider.
pub const SSAO_STRENGTH_RANGE: RangeInclusive<f32> = 0.0..=1.0;
/// The SSAO radius slider, in scene units.
pub const SSAO_RADIUS_RANGE: RangeInclusive<f32> = 0.1..=5.0;
/// The Mirror roughness slider.
pub const REFLECTION_ROUGHNESS_RANGE: RangeInclusive<f32> = 0.05..=1.0;

/// The display transform the tonemap applies, `tonemappers.slang`'s `TONEMAPPER_*` in this order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tonemapper {
    /// Narkowicz's ACES fit; the photo skybox enters as its inverse whatever the pick.
    #[default]
    Aces,
    /// Khronos PBR Neutral: a base colour under unit white light shows unchanged below its compression.
    PbrNeutral,
    /// Troy Sobotka's AgX with its default look: highlights desaturate towards white.
    Agx,
}

impl Tonemapper {
    /// The editor's order.
    pub const ALL: [Self; 3] = [Self::Aces, Self::PbrNeutral, Self::Agx];

    pub fn label(self) -> &'static str {
        match self {
            Self::Aces => "ACES",
            Self::PbrNeutral => "PBR Neutral",
            Self::Agx => "AgX",
        }
    }

    /// The value `TonemapUniforms.display.x` carries.
    pub fn shader_index(self) -> u32 {
        match self {
            Self::Aces => 0,
            Self::PbrNeutral => 1,
            Self::Agx => 2,
        }
    }
}

/// How the deferred path's surfaces mirror the picture itself.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ReflectionSettings {
    pub enabled: bool,
    /// Surfaces rougher than this mirror the sky alone; their reflection of the picture fades out before it.
    pub roughness: f32,
}

impl Default for ReflectionSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            roughness: 0.4,
        }
    }
}

/// Everything between the lit scene and the display's own settings.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PictureSettings {
    /// In stops, 0 for the scene's own light; auto exposure takes its place.
    pub exposure_ev: f32,
    pub auto_exposure: bool,
    pub auto_exposure_speed: f32,
    pub bloom_strength: f32,
    #[serde(deserialize_with = "known")]
    pub tonemapper: Tonemapper,
    /// Breaks the bands an 8-bit target shows in a gradient.
    pub dither: bool,
    /// Without a loaded colour table it changes nothing.
    pub color_table_strength: f32,
    /// How far SSAO darkens the ambient light, 0 for off.
    pub ssao_strength: f32,
    /// How far away an occluder still darkens a surface, in scene units.
    pub ssao_radius: f32,
    /// Whether SSAO also turns the sky's diffuse light to where it is open.
    pub bent_normals: bool,
    pub reflections: ReflectionSettings,
}

impl Default for PictureSettings {
    fn default() -> Self {
        Self {
            exposure_ev: 0.0,
            auto_exposure: false,
            auto_exposure_speed: 3.0,
            bloom_strength: 0.6,
            tonemapper: Tonemapper::Aces,
            dither: true,
            color_table_strength: 1.0,
            ssao_strength: 0.7,
            ssao_radius: 0.6,
            bent_normals: false,
            reflections: ReflectionSettings::default(),
        }
    }
}

impl PictureSettings {
    /// Every number in its slider's range, a non-finite one at its default.
    pub fn sanitized(&self) -> Self {
        let defaults = Self::default();
        Self {
            exposure_ev: within(self.exposure_ev, defaults.exposure_ev, &EXPOSURE_RANGE),
            auto_exposure: self.auto_exposure,
            auto_exposure_speed: within(
                self.auto_exposure_speed,
                defaults.auto_exposure_speed,
                &ADAPTATION_RANGE,
            ),
            bloom_strength: within(self.bloom_strength, defaults.bloom_strength, &BLOOM_RANGE),
            tonemapper: self.tonemapper,
            dither: self.dither,
            color_table_strength: within(
                self.color_table_strength,
                defaults.color_table_strength,
                &COLOR_TABLE_RANGE,
            ),
            ssao_strength: within(
                self.ssao_strength,
                defaults.ssao_strength,
                &SSAO_STRENGTH_RANGE,
            ),
            ssao_radius: within(self.ssao_radius, defaults.ssao_radius, &SSAO_RADIUS_RANGE),
            bent_normals: self.bent_normals,
            reflections: ReflectionSettings {
                enabled: self.reflections.enabled,
                roughness: within(
                    self.reflections.roughness,
                    defaults.reflections.roughness,
                    &REFLECTION_ROUGHNESS_RANGE,
                ),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_defaults_lie_in_their_ranges_and_a_wild_number_comes_back_into_its_own() {
        let defaults = PictureSettings::default();
        assert_eq!(defaults.sanitized(), defaults);
        let every = |value: f32| {
            PictureSettings {
                exposure_ev: value,
                auto_exposure_speed: value,
                bloom_strength: value,
                color_table_strength: value,
                ssao_strength: value,
                ssao_radius: value,
                reflections: ReflectionSettings {
                    roughness: value,
                    ..defaults.reflections
                },
                ..defaults
            }
            .sanitized()
        };
        let numbers = |picture: PictureSettings| {
            [
                picture.exposure_ev,
                picture.auto_exposure_speed,
                picture.bloom_strength,
                picture.color_table_strength,
                picture.ssao_strength,
                picture.ssao_radius,
                picture.reflections.roughness,
            ]
        };
        assert_eq!(numbers(every(-1e9)), [-4.0, 0.1, 0.0, 0.0, 0.0, 0.1, 0.05]);
        assert_eq!(numbers(every(1e9)), [4.0, 10.0, 2.0, 1.0, 1.0, 5.0, 1.0]);
        assert_eq!(every(f32::NAN), defaults);
        assert_eq!(every(f32::INFINITY), defaults);
    }

    #[test]
    fn the_tonemappers_have_labels_and_the_shaders_indices_in_the_editors_order() {
        let labels = Tonemapper::ALL.map(Tonemapper::label);
        assert_eq!(labels, ["ACES", "PBR Neutral", "AgX"]);
        assert_eq!(Tonemapper::ALL.map(Tonemapper::shader_index), [0, 1, 2]);
    }
}
