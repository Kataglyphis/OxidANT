//! Quality presets over the renderer's existing knobs, `kataglyphis_render_core`'s since the C++ engine's bridge reads
//! them, with the one an adapter starts at.

pub use kataglyphis_render_core::quality::{for_adapter, QualityKnobs, QualityPreset};

#[cfg(test)]
mod tests {
    use super::*;

    fn defaults() -> QualityKnobs {
        let settings = crate::ui::editor::RendererSettings::default();
        QualityKnobs::of(
            (settings.raster_path, settings.temporal, settings.fxaa),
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
}
