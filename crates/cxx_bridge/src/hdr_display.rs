//! What an HDR swapchain needs besides the picture, in the C++ namespace `kataglyphis::oxidant::hdr_display`:
//! `kataglyphis_render_core::hdr_display`'s defaults, slider ranges and the numbers `hdr_display.slang` takes.

use kataglyphis_render_core::hdr_display::{
    HdrSettings, HdrSurface, PAPER_WHITE_RANGE, PEAK_RANGE,
};

use crate::{guarded, nothing};

#[cxx::bridge(namespace = "kataglyphis::oxidant::hdr_display")]
pub mod ffi {
    /// The editor's HDR rows at the start and their sliders' ends, in nits.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct HdrDefaults {
        paper_white: f32,
        peak: f32,
        paper_white_range: [f32; 2],
        peak_range: [f32; 2],
    }

    /// `peak_over_white` is `hdr_highlights`' peak, `surface_white` `hdr_surface`'s white on an scRGB surface.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct HdrShown {
        peak_over_white: f32,
        surface_white: f32,
    }

    extern "Rust" {
        fn hdr_defaults() -> HdrDefaults;
        /// What a display with these nits shows; numbers beyond the ranges are brought within them.
        fn hdr_shown(paper_white: f32, peak: f32) -> HdrShown;
    }
}

pub fn hdr_defaults() -> ffi::HdrDefaults {
    guarded(
        || {
            let settings = HdrSettings::default();
            ffi::HdrDefaults {
                paper_white: settings.paper_white,
                peak: settings.peak,
                paper_white_range: [*PAPER_WHITE_RANGE.start(), *PAPER_WHITE_RANGE.end()],
                peak_range: [*PEAK_RANGE.start(), *PEAK_RANGE.end()],
            }
        },
        nothing,
    )
}

pub fn hdr_shown(paper_white: f32, peak: f32) -> ffi::HdrShown {
    guarded(
        || {
            let settings = HdrSettings {
                enabled: true,
                paper_white,
                peak,
            };
            ffi::HdrShown {
                peak_over_white: settings.peak_over_white(),
                surface_white: settings.surface_white(HdrSurface::Scrgb),
            }
        },
        nothing,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_defaults_and_what_they_show_are_render_cores() {
        let defaults = hdr_defaults();
        assert_eq!((defaults.paper_white, defaults.peak), (203.0, 1000.0));
        assert_eq!(defaults.paper_white_range, [80.0, 500.0]);
        assert_eq!(defaults.peak_range, [400.0, 4000.0]);
        let shown = hdr_shown(200.0, 800.0);
        assert_eq!((shown.peak_over_white, shown.surface_white), (4.0, 2.5));
    }
}
