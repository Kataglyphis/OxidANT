//! The two raster paths both renderers switch between, the C++ engine's Forward/Deferred control.

use serde::{Deserialize, Serialize};

/// The C++ engine's two raster paths, switched at run time like its Forward/Deferred control.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RasterPath {
    /// Shades every draw as it rasterises, at 4x MSAA.
    #[default]
    Forward,
    /// Writes a G-buffer at one sample, then shades each covered pixel once.
    Deferred,
}

impl RasterPath {
    /// Both paths, in the C++ editor's order.
    pub const ALL: [Self; 2] = [Self::Forward, Self::Deferred];

    /// The C++ editor's name for the path.
    pub fn label(self) -> &'static str {
        match self {
            Self::Forward => "Forward",
            Self::Deferred => "Deferred",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_paths_carry_the_cpp_editors_names() {
        assert_eq!(
            RasterPath::ALL.map(RasterPath::label),
            ["Forward", "Deferred"]
        );
    }
}
