//! The picks of what finds the sun's shadows and the ambient occlusion, which the Sun and the Renderer tab share.

use egui::{Response, Ui};

use super::super::{RendererSettings, SceneStats};
use crate::render::forward::RasterPath;
use crate::render::tracer::TraceStatus;
use crate::ui::widgets::Segmented;

/// Why the editor greys the traced shadows and AO, as the C++ `tracedOcclusionHint`; `None` where a pick of them draws.
pub(super) fn hint(settings: &RendererSettings, stats: &SceneStats) -> Option<String> {
    if let TraceStatus::Failed(_) = stats.trace {
        return Some(format!("{}.", stats.trace.text()));
    }
    if stats.drawn_mode.is_traced() {
        return Some("Ray and path tracing find their shadows by rays already.".to_owned());
    }
    if settings.raster_path != RasterPath::Deferred {
        return Some("Traced shadows and AO need the deferred raster path.".to_owned());
    }
    None
}

/// What stands between a pick and its rays: [`hint`], or how far their scene is.
pub(super) fn note(settings: &RendererSettings, stats: &SceneStats) -> Option<String> {
    hint(settings, stats).or_else(|| stats.traced_shares_wait.clone())
}

/// Two choices, the second one by rays.
pub(super) fn pick(ui: &mut Ui, labels: &[&str; 2], traced: &mut bool) -> Response {
    let mut index = usize::from(*traced);
    let response = Segmented::new(labels).show(ui, &mut index);
    *traced = index == 1;
    response
}
