//! Quality presets over the renderer's existing knobs, `kataglyphis_render_core`'s since the C++ engine's bridge reads
//! them, and the one an adapter starts at.

use crate::adapter::AdapterClass;
pub use kataglyphis_render_core::quality::{QualityKnobs, QualityPreset};

/// Natively High; in a browser High on a discrete GPU, Medium where it may share power with the CPU, Low on a CPU.
pub fn for_adapter(class: AdapterClass, browser: bool) -> QualityPreset {
    if !browser {
        return QualityPreset::High;
    }
    match class {
        AdapterClass::Discrete => QualityPreset::High,
        AdapterClass::Cpu => QualityPreset::Low,
        AdapterClass::Integrated | AdapterClass::Virtual | AdapterClass::Unknown => {
            QualityPreset::Medium
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn defaults() -> QualityKnobs {
        let settings = crate::ui::editor::RendererSettings::default();
        QualityKnobs::of(
            (settings.raster_path, settings.fxaa),
            (settings.ssao_strength, settings.bloom_strength),
            &settings.shadows,
            settings.render_scale,
        )
    }

    #[test]
    fn high_is_the_renderers_defaults() {
        assert_eq!(QualityPreset::High.knobs(), defaults());
        assert_eq!(
            QualityPreset::matching(&defaults()),
            Some(QualityPreset::High)
        );
    }

    #[test]
    fn the_startup_preset_follows_the_adapter_in_a_browser_only() {
        use AdapterClass as A;
        for class in [A::Discrete, A::Integrated, A::Cpu, A::Unknown] {
            assert_eq!(for_adapter(class, false), QualityPreset::High);
        }
        assert_eq!(for_adapter(A::Discrete, true), QualityPreset::High);
        assert_eq!(for_adapter(A::Integrated, true), QualityPreset::Medium);
        assert_eq!(for_adapter(A::Unknown, true), QualityPreset::Medium);
        assert_eq!(for_adapter(A::Cpu, true), QualityPreset::Low);
    }
}
