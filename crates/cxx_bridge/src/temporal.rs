//! Temporal anti-aliasing's half per frame in the C++ namespace `kataglyphis::oxidant::temporal`:
//! `kataglyphis_render_core::temporal` behind one opaque view, which follows the camera from frame to frame.
//! Matrices are column-major, in whatever clip space the caller draws in, as long as its depth is the reversed one.

use glam::Mat4;
use kataglyphis_render_core::temporal::{
    mip_bias as core_mip_bias, Resolve, TemporalView as CoreView,
};

use crate::{guarded, nothing};

#[cxx::bridge(namespace = "kataglyphis::oxidant::temporal")]
pub mod ffi {
    /// The camera of one frame before its jitter, and in pixels the size of the scene it draws and that of the picture its
    /// frames make up.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct TemporalCamera {
        view: [f32; 16],
        projection: [f32; 16],
        width: u32,
        height: u32,
        picture_width: u32,
        picture_height: u32,
    }

    /// `Resolve` field for field: what `temporal.slang` reads for one frame.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct TemporalResolve {
        reprojection: [f32; 16],
        last_view_projection: [f32; 16],
        jitter: [f32; 2],
        sky_depth: f32,
        frames: u32,
        held: bool,
    }

    extern "Rust" {
        type TemporalView;

        /// A view without a history.
        fn new_temporal_view() -> Box<TemporalView>;
        /// Opens a frame; its projection, moved to the frame's sample of every pixel.
        fn begin(self: &mut TemporalView, camera: TemporalCamera) -> [f32; 16];
        /// What resolves the open frame; `unchanged` when nothing it draws changed since the last but, perhaps, its camera.
        fn resolve(self: &mut TemporalView, unchanged: bool) -> TemporalResolve;
        /// The level bias of the textures of a scene `scene` pixels wide in a picture of `picture`.
        fn mip_bias(scene: u32, picture: u32) -> f32;
        /// The next frame stands alone: another scene, or targets without a history.
        fn restart(self: &mut TemporalView);
        /// The frame is not resolved, so it draws its own projection.
        fn skip(self: &mut TemporalView);
    }
}

pub fn new_temporal_view() -> Box<TemporalView> {
    guarded(Box::default, nothing)
}

/// The view the C++ renderer holds between frames.
#[derive(Default)]
pub struct TemporalView {
    view: CoreView,
}

impl TemporalView {
    pub fn begin(&mut self, camera: ffi::TemporalCamera) -> [f32; 16] {
        guarded(
            || {
                let [view, projection] =
                    [camera.view, camera.projection].map(|m| Mat4::from_cols_array(&m));
                self.view
                    .begin(view, projection, sizes(&camera))
                    .to_cols_array()
            },
            unmoved_on_panic(camera.projection),
        )
    }

    pub fn resolve(&mut self, unchanged: bool) -> ffi::TemporalResolve {
        guarded(|| bridged(&self.view.resolve(unchanged)), nothing)
    }

    pub fn restart(&mut self) {
        guarded(|| self.view.restart(), nothing);
    }

    pub fn skip(&mut self) {
        guarded(|| self.view.skip(), nothing);
    }
}

pub fn mip_bias(scene: u32, picture: u32) -> f32 {
    guarded(|| core_mip_bias((scene, 1), (picture, 1)), nothing)
}

/// The scene's size and the picture's.
fn sizes(camera: &ffi::TemporalCamera) -> ((u32, u32), (u32, u32)) {
    (
        (camera.width, camera.height),
        (camera.picture_width, camera.picture_height),
    )
}

/// `begin`'s panic fallback, named so a test can make it run.
fn unmoved_on_panic(projection: [f32; 16]) -> impl FnOnce(String) -> [f32; 16] {
    move |_| projection
}

fn bridged(resolve: &Resolve) -> ffi::TemporalResolve {
    ffi::TemporalResolve {
        reprojection: resolve.reprojection.to_cols_array(),
        last_view_projection: resolve.last_view_projection.to_cols_array(),
        jitter: resolve.jitter.into(),
        sky_depth: resolve.sky_depth,
        frames: resolve.frames,
        held: resolve.held,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec3;
    use kataglyphis_render_core::{lens, viewport::SceneViewport};

    fn camera(eye_x: f32) -> ffi::TemporalCamera {
        let projection = lens::perspective(45.0, 1.5, 0.1, 150.0, SceneViewport::FULL);
        ffi::TemporalCamera {
            view: Mat4::from_translation(Vec3::new(-eye_x, 0.0, -5.0)).to_cols_array(),
            projection: projection.to_cols_array(),
            width: 1200,
            height: 768,
            picture_width: 2400,
            picture_height: 1536,
        }
    }

    #[test]
    fn a_scene_half_as_wide_samples_one_level_finer() {
        assert_eq!(mip_bias(1200, 2400), -1.0);
        assert_eq!(mip_bias(1200, 1200), 0.0);
    }

    #[test]
    fn a_panic_leaves_the_projection_unmoved() {
        let projection = camera(0.0).projection;
        let drawn = guarded(|| panic!("broken view"), unmoved_on_panic(projection));
        assert_eq!(drawn, projection);
    }

    /// Frame by frame the bridge hands over what render_core's view gives, moved, held and restarted alike.
    #[test]
    fn the_view_hands_over_render_cores_frames() {
        let (mut bridge, mut core) = (new_temporal_view(), CoreView::default());
        for (step, (eye_x, unchanged)) in [(0.0, true), (0.2, true), (0.2, true), (0.2, false)]
            .into_iter()
            .enumerate()
        {
            let camera = camera(eye_x);
            let expected = core.begin(
                Mat4::from_cols_array(&camera.view),
                Mat4::from_cols_array(&camera.projection),
                sizes(&camera),
            );
            assert_eq!(bridge.begin(camera), expected.to_cols_array());
            let resolve = core.resolve(unchanged);
            assert_eq!(bridge.resolve(unchanged), bridged(&resolve), "frame {step}");
        }
        for forget in [TemporalView::restart, TemporalView::skip] {
            bridge.begin(camera(0.2));
            assert!(bridge.resolve(true).frames > 0, "the view has a history");
            forget(&mut bridge);
            bridge.begin(camera(0.2));
            assert_eq!(bridge.resolve(true).frames, 0);
        }
    }
}
