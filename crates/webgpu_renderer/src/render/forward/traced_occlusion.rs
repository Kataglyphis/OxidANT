//! Which frames find their sun shadows and ambient occlusion by rays instead of by the cascades and SSAO, and those rays.

use glam::Vec3;
use kataglyphis_render_core::lens;
use kataglyphis_render_core::traced_occlusion::{TracedOcclusionSettings, SHOT_FRAMES};

use super::frame::FrameView;
use super::{ForwardRenderer, RasterPath};
use crate::context::GpuContext;
use crate::render::gpu_timing::TimedPass;
use crate::render::graph::Resource;
use crate::render::traced_occlusion::{
    OcclusionFrame, OcclusionPasses, OcclusionPictures, OcclusionQuery, OcclusionSources,
};
use crate::render::tracer::modes::accumulation_bytes;
use crate::render::tracer::{RenderMode, TraceStatus};

/// The shares of a pixel's light that rays find.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TracedShares {
    /// The sun's, in place of the cascades and the contact shadows.
    pub sun: bool,
    /// The sky's, in place of SSAO.
    pub sky: bool,
}

impl TracedShares {
    pub const NONE: Self = Self {
        sun: false,
        sky: false,
    };

    pub fn any(self) -> bool {
        self.sun || self.sky
    }
}

/// The passes, built by the first frame that traces a share, and the pictures of the frames that do.
#[derive(Default)]
pub(super) struct TracedOcclusionState {
    passes: Option<OcclusionPasses>,
    pictures: Option<OcclusionPictures>,
}

impl TracedOcclusionState {
    /// What the lighting reads, on a frame that traces.
    pub(super) fn shares(&self) -> Option<&wgpu::Buffer> {
        self.pictures.as_ref().map(OcclusionPictures::shares)
    }
}

/// The screen's picks and samples while a shot draws with its own.
pub(super) struct ScreenShares {
    picked: TracedOcclusionSettings,
    pictures: Option<OcclusionPictures>,
}

impl ForwardRenderer {
    /// What this frame's rays find: the picks, on the deferred path, once the traced scene is on the GPU and where the
    /// device binds a picture's buffers whole. Every other frame keeps the maps and SSAO.
    pub fn traced_shares(&self) -> TracedShares {
        let fits = accumulation_bytes(self.targets.size, 1, self.traced.accumulation_limit).is_ok();
        if self.tracer.gpu_scene().is_some() && fits {
            self.wanted_shares()
        } else {
            TracedShares::NONE
        }
    }

    /// What the picks ask of a frame like this one, whether or not there is a traced scene yet.
    pub(super) fn wanted_shares(&self) -> TracedShares {
        let lights_a_gbuffer = self.raster_path == RasterPath::Deferred
            && self.render_mode == RenderMode::Raster
            && !self.debug_view.is_on();
        if !lights_a_gbuffer {
            return TracedShares::NONE;
        }
        TracedShares {
            sun: self.traced_occlusion.shadows && self.shadows.enabled,
            sky: self.traced_occlusion.ambient && self.ssao_strength > 0.0,
        }
    }

    /// Why the picks change nothing on a deferred frame, or how far the scene they need is; `None` once rays find them.
    pub fn traced_shares_wait(&self) -> Option<String> {
        if !self.wanted_shares().any() || self.traced_shares().any() {
            return None;
        }
        match self.trace_status() {
            TraceStatus::Ready(_) => {
                let limit = self.traced.accumulation_limit;
                accumulation_bytes(self.targets.size, 1, limit).err()
            }
            status => Some(status.text()),
        }
    }

    /// Before the targets' groups are bound: the buffers for this frame's rays, or none without them.
    pub(super) fn prepare_traced_shares(&mut self, gpu: &GpuContext, runs: bool) {
        let state = &mut self.traced.occlusion;
        let size = self.targets.size;
        if !runs {
            self.post.rebuild_needed |= state.pictures.take().is_some();
            return;
        }
        if state.passes.is_none() {
            let passes = OcclusionPasses::new(&gpu.device, OcclusionSources::shipped());
            state.passes = Some(passes);
        }
        if state.pictures.as_ref().is_none_or(|p| p.size() != size) {
            state.pictures = Some(OcclusionPictures::new(&gpu.device, size));
            self.post.rebuild_needed = true;
        }
        self.sync_animated_instances(gpu);
    }

    /// Another scene, or kernels: the next frame's samples start over.
    pub(super) fn restart_traced_shares(&mut self) {
        self.post.rebuild_needed |= self.traced.occlusion.pictures.take().is_some();
    }

    /// A shader reload's kernels.
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn replace_occlusion_passes(&mut self, passes: OcclusionPasses) {
        self.traced.occlusion.passes = Some(passes);
    }

    /// The frame graph records it between the G-buffer, whose depth the rays start from, and the lighting.
    pub(super) fn encode_traced_occlusion(
        &mut self,
        gpu: &GpuContext,
        encoder: &mut wgpu::CommandEncoder,
        view: &FrameView,
    ) {
        let shares = self.traced_shares();
        let towards_sun = self.light_dir_ambient.truncate().normalize_or(Vec3::Y);
        let frame = OcclusionFrame {
            query: OcclusionQuery {
                // The sun's size whether or not the maps' edges are soft: a ray needs no such choice.
                sun: shares.sun.then(|| (towards_sun, self.sun_tan_radius())),
                sky: shares.sky.then_some(self.ssao_radius),
                scene: self.tracer.generation(),
            },
            steady_view_proj: view.steady_view_proj,
            view_proj: view.view_proj,
            eye: view.eye,
            depth_at_infinity: lens::depth_at_infinity(&view.projection),
            rays: self.traced_occlusion.sanitized().rays_per_pixel,
        };
        let state = &mut self.traced.occlusion;
        let (Some(passes), Some(pictures), Some(scene)) = (
            state.passes.as_mut(),
            state.pictures.as_mut(),
            self.tracer.gpu_scene(),
        ) else {
            log::error!("traced occlusion ran on a frame that prepared none");
            return;
        };
        let depth = self.targets.view(Resource::Depth);
        let scope = self.gpu_timing.scope(TimedPass::TracedOcclusion);
        passes.encode(gpu, encoder, pictures, (depth, scene), &frame, scope);
    }

    /// Sets the screen's samples aside for a shot, and its picks where rays do not run yet: a scene that got ready
    /// meanwhile would give the last few frames other shadows. The shot then takes at least as many frames as returned.
    pub(super) fn set_aside_traced_shares(&mut self) -> (ScreenShares, u32) {
        let runs = self.traced_shares().any();
        let picked = self.traced_occlusion;
        if !runs {
            self.traced_occlusion = TracedOcclusionSettings::default();
        }
        self.post.rebuild_needed = true;
        let pictures = self.traced.occlusion.pictures.take();
        let frames = if runs { SHOT_FRAMES } else { 1 };
        (ScreenShares { picked, pictures }, frames)
    }

    pub(super) fn take_back_traced_shares(&mut self, screen: ScreenShares) {
        self.traced_occlusion = screen.picked;
        self.traced.occlusion.pictures = screen.pictures;
        self.post.rebuild_needed = true;
    }
}
