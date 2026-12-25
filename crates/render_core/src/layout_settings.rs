//! How both editors are laid out: which docks show, how large they are, and the UI's scale.

use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};

use crate::lenient::within;

pub const DEFAULT_SCENE_WIDTH: f32 = 248.0;
pub const DEFAULT_INSPECTOR_WIDTH: f32 = 336.0;
pub const DEFAULT_PROFILER_HEIGHT: f32 = 172.0;
pub const MIN_SCENE_WIDTH: f32 = 180.0;
pub const MIN_INSPECTOR_WIDTH: f32 = 260.0;
pub const MIN_PROFILER_HEIGHT: f32 = 116.0;
/// No window gives a dock this much; it only keeps a broken file's number out of the layout.
pub const MAX_DOCK: f32 = 4096.0;
/// The View menu's scales, 85 % to 150 %.
pub const UI_SCALE_RANGE: RangeInclusive<f32> = 0.85..=1.5;

/// What the user asked for, in points at a UI scale of 1; the window decides what a dock gets.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LayoutSettings {
    pub scene_width: f32,
    pub inspector_width: f32,
    pub profiler_height: f32,
    pub show_scene: bool,
    pub show_inspector: bool,
    pub show_profiler: bool,
    pub ui_scale: f32,
}

impl Default for LayoutSettings {
    fn default() -> Self {
        Self {
            scene_width: DEFAULT_SCENE_WIDTH,
            inspector_width: DEFAULT_INSPECTOR_WIDTH,
            profiler_height: DEFAULT_PROFILER_HEIGHT,
            show_scene: true,
            show_inspector: true,
            show_profiler: true,
            ui_scale: 1.0,
        }
    }
}

impl LayoutSettings {
    /// Every size at least a dock's smallest, a non-finite one at its default.
    pub fn sanitized(&self) -> Self {
        let defaults = Self::default();
        let dock = |size: f32, default: f32, least: f32| within(size, default, &(least..=MAX_DOCK));
        Self {
            scene_width: dock(self.scene_width, defaults.scene_width, MIN_SCENE_WIDTH),
            inspector_width: dock(
                self.inspector_width,
                defaults.inspector_width,
                MIN_INSPECTOR_WIDTH,
            ),
            profiler_height: dock(
                self.profiler_height,
                defaults.profiler_height,
                MIN_PROFILER_HEIGHT,
            ),
            show_scene: self.show_scene,
            show_inspector: self.show_inspector,
            show_profiler: self.show_profiler,
            ui_scale: within(self.ui_scale, defaults.ui_scale, &UI_SCALE_RANGE),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dock_is_never_below_its_smallest_and_a_broken_size_is_the_default() {
        let defaults = LayoutSettings::default();
        assert_eq!(defaults.sanitized(), defaults);
        let every = |size: f32| {
            let layout = LayoutSettings {
                scene_width: size,
                inspector_width: size,
                profiler_height: size,
                ui_scale: size,
                show_profiler: false,
                ..defaults
            };
            let sane = layout.sanitized();
            assert!(sane.show_scene && sane.show_inspector && !sane.show_profiler);
            [
                sane.scene_width,
                sane.inspector_width,
                sane.profiler_height,
                sane.ui_scale,
            ]
        };
        assert_eq!(every(-3.0), [180.0, 260.0, 116.0, 0.85]);
        assert_eq!(every(1e9), [4096.0, 4096.0, 4096.0, 1.5]);
        assert_eq!(every(f32::NAN), [248.0, 336.0, 172.0, 1.0]);
    }
}
