//! Which frames FXAA smooths after the tonemap, the Renderer tab's ANTI-ALIASING row.

use serde::{Deserialize, Serialize};

/// Which frames FXAA smooths; the deferred path shades one sample, the forward one resolves 4x MSAA.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FxaaMode {
    Off,
    /// Deferred raster frames only, which have no other anti-aliasing.
    Deferred,
    /// Every frame: forward on top of its MSAA, and the traced modes; the default, as in BeschleunigerBallett.
    #[default]
    Always,
}

impl FxaaMode {
    /// The editor's order.
    pub const ALL: [Self; 3] = [Self::Off, Self::Deferred, Self::Always];

    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::Deferred => "Deferred only",
            Self::Always => "Always",
        }
    }

    /// Whether a frame filters, `deferred_raster` when it rasters on the deferred path.
    pub fn filters(self, deferred_raster: bool) -> bool {
        match self {
            Self::Off => false,
            Self::Deferred => deferred_raster,
            Self::Always => true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mode_filters_the_frames_its_name_says() {
        let filtered =
            FxaaMode::ALL.map(|mode| (mode.label(), mode.filters(false), mode.filters(true)));
        let expected = [
            ("Off", false, false),
            ("Deferred only", false, true),
            ("Always", true, true),
        ];
        assert_eq!(filtered, expected);
    }
}
