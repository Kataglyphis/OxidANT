//! What both renderers tell an HDR surface: how bright paper white is, and how far highlights run above it.

use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};

/// The Paper white slider, in nits.
pub const PAPER_WHITE_RANGE: RangeInclusive<f32> = 80.0..=500.0;
/// The Peak slider, in nits.
pub const PEAK_RANGE: RangeInclusive<f32> = 400.0..=4000.0;
/// What scRGB's 1 stands for, in nits.
const SCRGB_WHITE: f32 = 80.0;

/// How an HDR surface takes its colours.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HdrSurface {
    /// Linear, 1 standing for 80 nits: Vulkan's and Direct3D's scRGB.
    Scrgb,
    /// Linear, 1 standing for the system's own paper white: Metal.
    LinearPaperWhite,
    /// sRGB codes, 1 standing for the system's own paper white: a browser's canvas.
    Codes,
}

/// The editors' HDR rows; a surface without HDR ignores them.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct HdrSettings {
    pub enabled: bool,
    /// How bright the SDR picture's white shows, in nits.
    pub paper_white: f32,
    /// The brightest the display shows, in nits.
    pub peak: f32,
}

impl Default for HdrSettings {
    /// BT.2408's reference white, and what most HDR displays reach.
    fn default() -> Self {
        Self {
            enabled: false,
            paper_white: 203.0,
            peak: 1000.0,
        }
    }
}

impl HdrSettings {
    /// Within the sliders' ranges; a number that is none takes the default.
    pub fn sanitized(self) -> Self {
        let default = Self::default();
        let within = |value: f32, fallback: f32, range: &RangeInclusive<f32>| {
            if value.is_nan() {
                fallback
            } else {
                value.clamp(*range.start(), *range.end())
            }
        };
        Self {
            enabled: self.enabled,
            paper_white: within(self.paper_white, default.paper_white, &PAPER_WHITE_RANGE),
            peak: within(self.peak, default.peak, &PEAK_RANGE),
        }
    }

    /// `hdr_highlights`' peak: the brightest picture in paper whites, at least 1.
    pub fn peak_over_white(self) -> f32 {
        let sane = self.sanitized();
        (sane.peak / sane.paper_white).max(1.0)
    }

    /// `hdr_surface`'s white: what paper white is on `surface`, 0 where it takes sRGB codes.
    pub fn surface_white(self, surface: HdrSurface) -> f32 {
        match surface {
            HdrSurface::Scrgb => self.sanitized().paper_white / SCRGB_WHITE,
            HdrSurface::LinearPaperWhite => 1.0,
            HdrSurface::Codes => 0.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_nit_is_a_nit_on_scrgb_and_the_system_scales_the_others() {
        let settings = HdrSettings {
            enabled: true,
            paper_white: 200.0,
            peak: 800.0,
        };
        assert_eq!(settings.peak_over_white(), 4.0);
        assert_eq!(settings.surface_white(HdrSurface::Scrgb), 2.5);
        assert_eq!(settings.surface_white(HdrSurface::LinearPaperWhite), 1.0);
        assert_eq!(settings.surface_white(HdrSurface::Codes), 0.0);
    }

    #[test]
    fn the_settings_stay_within_the_sliders_and_the_peak_never_under_white() {
        let wild = HdrSettings {
            enabled: true,
            paper_white: 1e9,
            peak: -3.0,
        };
        let sane = wild.sanitized();
        assert_eq!((sane.paper_white, sane.peak), (500.0, 400.0));
        assert!(sane.enabled);
        assert_eq!(wild.peak_over_white(), 1.0, "a dim display shows SDR");
        let broken = HdrSettings {
            enabled: false,
            paper_white: f32::NAN,
            peak: f32::NAN,
        };
        assert_eq!(broken.sanitized(), HdrSettings::default());
        assert!(PAPER_WHITE_RANGE.contains(&HdrSettings::default().paper_white));
        assert!(PEAK_RANGE.contains(&HdrSettings::default().peak));
    }
}
