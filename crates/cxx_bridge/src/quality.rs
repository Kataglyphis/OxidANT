//! The Renderer tab's quality presets both renderers share, in the C++ namespace `kataglyphis::oxidant::quality`:
//! each preset's label and knobs in the editor's order, the preset a set of knobs is at and the one a native viewer
//! starts at on an adapter, all `kataglyphis_render_core::quality`'s.

use kataglyphis_render_core::adapter_class::AdapterClass as CoreClass;
use kataglyphis_render_core::fxaa_mode::FxaaMode as CoreFxaaMode;
use kataglyphis_render_core::quality::{
    for_adapter, QualityKnobs as CoreKnobs, QualityPreset as CorePreset,
};
use kataglyphis_render_core::raster_path::RasterPath as CoreRasterPath;
use kataglyphis_render_core::render_scale::RenderScale;

use crate::{guarded, nothing};

#[cxx::bridge(namespace = "kataglyphis::oxidant::quality")]
pub mod ffi {
    /// `RasterPath`'s two paths.
    #[derive(Debug)]
    #[repr(u8)]
    enum RasterPath {
        Forward = 0,
        Deferred = 1,
    }

    /// `FxaaMode`'s three modes; `Deferred` smooths the frames without other anti-aliasing.
    #[derive(Debug)]
    #[repr(u8)]
    enum FxaaMode {
        Off = 0,
        Deferred = 1,
        Always = 2,
    }

    /// `AdapterClass`'s kinds of GPU, which the engine reads from its Vulkan device type.
    #[derive(Debug)]
    #[repr(u8)]
    enum AdapterClass {
        Discrete = 0,
        Integrated = 1,
        Virtual = 2,
        Cpu = 3,
        Unknown = 4,
    }

    /// The presets, in the editor's order.
    #[derive(Debug)]
    #[repr(u8)]
    enum QualityPreset {
        Low = 0,
        Medium = 1,
        High = 2,
        Ultra = 3,
    }

    /// `QualityKnobs` field for field; its render scale is the scale and Auto's switch, `auto_scale` as in
    /// `render_scale`, since a preset leaves Auto's target to the user.
    #[derive(Clone, Copy, Debug, PartialEq)]
    struct QualityKnobs {
        raster_path: RasterPath,
        temporal: bool,
        fxaa: FxaaMode,
        ssao_strength: f32,
        bloom_strength: f32,
        shadows_enabled: bool,
        /// Texels per side, one of the shadow resolutions.
        shadow_resolution: u32,
        shadow_cascades: u32,
        pcf_radius: u32,
        soft_edges: bool,
        scale: f32,
        auto_scale: bool,
    }

    /// One preset as the Renderer tab shows it.
    #[derive(Clone, Debug, PartialEq)]
    struct QualityPresetRow {
        preset: QualityPreset,
        label: String,
        knobs: QualityKnobs,
    }

    /// The preset a set of knobs is at; `custom` when none is.
    #[derive(Clone, Copy, Debug, PartialEq)]
    struct PresetMatch {
        custom: bool,
        preset: QualityPreset,
    }

    extern "Rust" {
        /// Low, Medium, High and Ultra, the editor's order; High is the renderer's defaults.
        fn quality_presets() -> Vec<QualityPresetRow>;
        /// The preset `knobs` are at, else Custom; Auto's moving scale is not compared, and an unknown path or mode
        /// is Custom.
        fn matching_preset(knobs: QualityKnobs) -> PresetMatch;
        /// The preset a native viewer starts at on `adapter`'s class, as Rust's does; a stray class is Unknown.
        fn native_startup_preset(adapter: AdapterClass) -> QualityPreset;
    }
}

/// Cannot panic; `guarded` keeps the bridge's contract all the same, as for every call.
pub fn quality_presets() -> Vec<ffi::QualityPresetRow> {
    guarded(
        || {
            CorePreset::ALL
                .into_iter()
                .map(|preset| ffi::QualityPresetRow {
                    preset: bridged_preset(preset),
                    label: preset.label().to_owned(),
                    knobs: bridged(&preset.knobs()),
                })
                .collect()
        },
        nothing,
    )
}

pub fn matching_preset(knobs: ffi::QualityKnobs) -> ffi::PresetMatch {
    guarded(
        || {
            core(knobs)
                .and_then(|knobs| CorePreset::matching(&knobs))
                .map_or(CUSTOM, |preset| ffi::PresetMatch {
                    custom: false,
                    preset: bridged_preset(preset),
                })
        },
        |_| CUSTOM,
    )
}

/// `for_adapter` outside a browser; a panic starts at High, the defaults.
pub fn native_startup_preset(adapter: ffi::AdapterClass) -> ffi::QualityPreset {
    guarded(
        || bridged_preset(for_adapter(core_class(adapter), false)),
        |_| ffi::QualityPreset::High,
    )
}

fn core_class(class: ffi::AdapterClass) -> CoreClass {
    match class {
        ffi::AdapterClass::Discrete => CoreClass::Discrete,
        ffi::AdapterClass::Integrated => CoreClass::Integrated,
        ffi::AdapterClass::Virtual => CoreClass::Virtual,
        ffi::AdapterClass::Cpu => CoreClass::Cpu,
        _ => CoreClass::Unknown,
    }
}

/// What a panic and knobs no preset sets answer.
const CUSTOM: ffi::PresetMatch = ffi::PresetMatch {
    custom: true,
    preset: ffi::QualityPreset::High,
};

fn bridged_preset(preset: CorePreset) -> ffi::QualityPreset {
    match preset {
        CorePreset::Low => ffi::QualityPreset::Low,
        CorePreset::Medium => ffi::QualityPreset::Medium,
        CorePreset::High => ffi::QualityPreset::High,
        CorePreset::Ultra => ffi::QualityPreset::Ultra,
    }
}

fn bridged(knobs: &CoreKnobs) -> ffi::QualityKnobs {
    ffi::QualityKnobs {
        raster_path: match knobs.raster_path {
            CoreRasterPath::Forward => ffi::RasterPath::Forward,
            CoreRasterPath::Deferred => ffi::RasterPath::Deferred,
        },
        temporal: knobs.temporal,
        fxaa: match knobs.fxaa {
            CoreFxaaMode::Off => ffi::FxaaMode::Off,
            CoreFxaaMode::Deferred => ffi::FxaaMode::Deferred,
            CoreFxaaMode::Always => ffi::FxaaMode::Always,
        },
        ssao_strength: knobs.ssao_strength,
        bloom_strength: knobs.bloom_strength,
        shadows_enabled: knobs.shadows_enabled,
        shadow_resolution: knobs.shadow_resolution,
        shadow_cascades: knobs.shadow_cascades,
        pcf_radius: knobs.pcf_radius,
        soft_edges: knobs.soft_edges,
        scale: knobs.render_scale.scale,
        auto_scale: knobs.render_scale.auto,
    }
}

/// `None` for a path or mode C++ wrote outside the enum.
fn core(knobs: ffi::QualityKnobs) -> Option<CoreKnobs> {
    let raster_path = match knobs.raster_path {
        ffi::RasterPath::Forward => CoreRasterPath::Forward,
        ffi::RasterPath::Deferred => CoreRasterPath::Deferred,
        _ => return None,
    };
    let fxaa = match knobs.fxaa {
        ffi::FxaaMode::Off => CoreFxaaMode::Off,
        ffi::FxaaMode::Deferred => CoreFxaaMode::Deferred,
        ffi::FxaaMode::Always => CoreFxaaMode::Always,
        _ => return None,
    };
    Some(CoreKnobs {
        raster_path,
        temporal: knobs.temporal,
        fxaa,
        ssao_strength: knobs.ssao_strength,
        bloom_strength: knobs.bloom_strength,
        shadows_enabled: knobs.shadows_enabled,
        shadow_resolution: knobs.shadow_resolution,
        shadow_cascades: knobs.shadow_cascades,
        pcf_radius: knobs.pcf_radius,
        soft_edges: knobs.soft_edges,
        render_scale: RenderScale {
            scale: knobs.scale,
            auto: knobs.auto_scale,
            ..RenderScale::default()
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(preset: ffi::QualityPreset) -> ffi::QualityPresetRow {
        quality_presets()
            .into_iter()
            .find(|row| row.preset == preset)
            .unwrap()
    }

    #[test]
    fn the_rows_are_render_cores_presets_in_the_editors_order() {
        let rows = quality_presets();
        let labels: Vec<&str> = rows.iter().map(|row| row.label.as_str()).collect();
        assert_eq!(labels, ["Low", "Medium", "High", "Ultra"]);
        for (row, preset) in rows.iter().zip(CorePreset::ALL) {
            assert_eq!(core(row.knobs), Some(preset.knobs()), "{}", row.label);
        }
        let low = row(ffi::QualityPreset::Low).knobs;
        assert_eq!(
            (low.raster_path, low.fxaa, low.scale, low.auto_scale),
            (ffi::RasterPath::Deferred, ffi::FxaaMode::Always, 0.75, true)
        );
        let ultra = row(ffi::QualityPreset::Ultra).knobs;
        assert_eq!(
            (
                ultra.temporal,
                ultra.shadow_resolution,
                ultra.shadow_cascades,
                ultra.pcf_radius
            ),
            (true, 4096, 3, 3)
        );
    }

    #[test]
    fn each_row_matches_itself_and_an_edit_or_a_stray_enum_is_custom() {
        for row in quality_presets() {
            let found = matching_preset(row.knobs);
            assert_eq!((found.custom, found.preset), (false, row.preset));
        }
        let mut medium = row(ffi::QualityPreset::Medium).knobs;
        medium.scale = 0.3;
        assert!(!matching_preset(medium).custom, "Auto's scale moves");
        medium.bloom_strength = 0.5;
        assert!(matching_preset(medium).custom);
        let mut high = row(ffi::QualityPreset::High).knobs;
        high.scale = 0.9;
        assert!(matching_preset(high).custom, "a fixed scale is compared");
        let mut smoothed = row(ffi::QualityPreset::High).knobs;
        smoothed.temporal = true;
        assert!(matching_preset(smoothed).custom);
        let mut hard_edged = row(ffi::QualityPreset::High).knobs;
        hard_edged.soft_edges = false;
        assert!(matching_preset(hard_edged).custom);
        let mut stray = row(ffi::QualityPreset::High).knobs;
        stray.fxaa = ffi::FxaaMode { repr: 7 };
        assert!(matching_preset(stray).custom);
        stray.fxaa = ffi::FxaaMode::Always;
        stray.raster_path = ffi::RasterPath { repr: 9 };
        assert!(matching_preset(stray).custom);
    }

    #[test]
    fn every_fxaa_mode_crosses_to_render_cores_and_back() {
        let mut knobs = row(ffi::QualityPreset::High).knobs;
        for (mode, core_mode) in [
            (ffi::FxaaMode::Off, CoreFxaaMode::Off),
            (ffi::FxaaMode::Deferred, CoreFxaaMode::Deferred),
            (ffi::FxaaMode::Always, CoreFxaaMode::Always),
        ] {
            knobs.fxaa = mode;
            let crossed = core(knobs).unwrap();
            assert_eq!((crossed.fxaa, bridged(&crossed).fxaa), (core_mode, mode));
        }
    }

    #[test]
    fn a_native_viewer_starts_at_high_on_every_adapter_class() {
        for (class, expected) in [
            (ffi::AdapterClass::Discrete, CoreClass::Discrete),
            (ffi::AdapterClass::Integrated, CoreClass::Integrated),
            (ffi::AdapterClass::Virtual, CoreClass::Virtual),
            (ffi::AdapterClass::Cpu, CoreClass::Cpu),
            (ffi::AdapterClass::Unknown, CoreClass::Unknown),
            (ffi::AdapterClass { repr: 9 }, CoreClass::Unknown),
        ] {
            assert_eq!(core_class(class), expected, "{class:?}");
            assert_eq!(native_startup_preset(class), ffi::QualityPreset::High);
        }
    }
}
