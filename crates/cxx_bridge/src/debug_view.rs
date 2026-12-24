//! The debug views both renderers share, in the C++ namespace `kataglyphis::oxidant::debug_view`: the editor's list, a
//! view by its name, how far the depth view reaches, and the wireframe's edges.

use glam::Vec3;
use kataglyphis_assets::wireframe;
use kataglyphis_render_core::debug_view::{self as shared, DebugView as CoreView};

use crate::{guarded, nothing};

#[cxx::bridge(namespace = "kataglyphis::oxidant::debug_view")]
pub mod ffi {
    /// `DebugView`'s views with its values, which `debug_view.slang` reads.
    #[derive(Debug)]
    #[repr(u8)]
    enum DebugView {
        Off = 0,
        BaseColor = 1,
        Normal = 2,
        Roughness = 3,
        Metallic = 4,
        Emissive = 5,
        Occlusion = 6,
        DielectricReflectance = 7,
        Depth = 8,
        ShadowCascades = 9,
        Wireframe = 10,
    }

    /// One view as the Renderer tab lists it: its label, the name a command line takes, and its hover text.
    #[derive(Clone, Debug, PartialEq)]
    struct DebugViewRow {
        view: DebugView,
        label: String,
        name: String,
        hint: String,
    }

    extern "Rust" {
        /// Every view in the editor's order, Off first.
        fn debug_views() -> Vec<DebugViewRow>;
        /// The view called `name`, UTF-8 in either case; Off for any other name.
        fn debug_view_named(name: &[u8]) -> DebugView;
        /// How far along `forward`, a unit vector, the depth view reaches: to the far corner of the scene's box.
        fn depth_reach(
            eye: [f32; 3],
            forward: [f32; 3],
            box_min: [f32; 3],
            box_max: [f32; 3],
        ) -> f32;
        /// Each edge of a triangle list once, as a line list over the same vertices.
        fn edge_indices(triangles: &[u32]) -> Vec<u32>;
    }
}

/// Cannot panic; `guarded` keeps the bridge's contract all the same, as for every call.
pub fn debug_views() -> Vec<ffi::DebugViewRow> {
    guarded(
        || {
            CoreView::ALL
                .into_iter()
                .map(|view| ffi::DebugViewRow {
                    view: bridged(view),
                    label: view.label().to_owned(),
                    name: view.name().to_owned(),
                    hint: view.hint().to_owned(),
                })
                .collect()
        },
        nothing,
    )
}

pub fn debug_view_named(name: &[u8]) -> ffi::DebugView {
    guarded(
        || {
            let view = std::str::from_utf8(name).ok().and_then(CoreView::named);
            bridged(view.unwrap_or_default())
        },
        |_| ffi::DebugView::Off,
    )
}

pub fn depth_reach(eye: [f32; 3], forward: [f32; 3], box_min: [f32; 3], box_max: [f32; 3]) -> f32 {
    guarded(
        || {
            let bounds = (Vec3::from(box_min), Vec3::from(box_max));
            shared::depth_reach(eye.into(), forward.into(), Some(bounds))
        },
        nothing,
    )
}

pub fn edge_indices(triangles: &[u32]) -> Vec<u32> {
    guarded(|| wireframe::edge_indices(triangles), nothing)
}

/// The values are one list, which a test holds both enums to.
fn bridged(view: CoreView) -> ffi::DebugView {
    ffi::DebugView { repr: view.value() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rows_are_render_cores_views_with_their_values() {
        let values = [
            ffi::DebugView::Off,
            ffi::DebugView::BaseColor,
            ffi::DebugView::Normal,
            ffi::DebugView::Roughness,
            ffi::DebugView::Metallic,
            ffi::DebugView::Emissive,
            ffi::DebugView::Occlusion,
            ffi::DebugView::DielectricReflectance,
            ffi::DebugView::Depth,
            ffi::DebugView::ShadowCascades,
            ffi::DebugView::Wireframe,
        ];
        let rows = debug_views();
        assert_eq!(rows.len(), values.len());
        for ((row, value), view) in rows.iter().zip(values).zip(CoreView::ALL) {
            assert_eq!(row.view, value, "{view:?}");
            assert_eq!(
                [&row.label, &row.name, &row.hint],
                [view.label(), view.name(), view.hint()]
            );
        }
    }

    #[test]
    fn a_name_finds_its_view_and_any_other_text_is_off() {
        assert_eq!(debug_view_named(b"Wireframe"), ffi::DebugView::Wireframe);
        assert_eq!(debug_view_named(b"depth"), ffi::DebugView::Depth);
        assert_eq!(debug_view_named(b"lit"), ffi::DebugView::Off);
        assert_eq!(debug_view_named(&[0xff]), ffi::DebugView::Off);
    }

    #[test]
    fn the_depth_views_reach_and_the_edges_are_the_shared_ones() {
        let reach = depth_reach([0.0, 0.0, 5.0], [0.0, 0.0, -1.0], [-1.0; 3], [1.0; 3]);
        assert_eq!(reach, 6.0);
        assert_eq!(edge_indices(&[0, 1, 2]), [0, 1, 0, 2, 1, 2]);
    }
}
