//! How much sky each place in the scene sees: [`SkyVisibility`]'s grid, baked beside the frames the first time a frame
//! wants it, and bound with the environment maps whose light it scales.

use std::sync::Arc;

use kataglyphis_assets::sky_visibility::{
    SkyOccluders, SkyVisibility, SkyVisibilityJob, SkyVisibilityPlace, SkyVisibilityQuality, PARTS,
};

use super::ForwardRenderer;
use crate::context::GpuContext;
use crate::scene::CpuScene;

/// `SkyVisibilityGrid` in `sky_visibility.slang`; all zero for no grid.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct SkyVisibilityGrid {
    across: [f32; 4],
    up: [f32; 4],
    along: [f32; 4],
    extent_cell: [f32; 4],
}

impl From<[[f32; 4]; 4]> for SkyVisibilityGrid {
    fn from([across, up, along, extent_cell]: [[f32; 4]; 4]) -> Self {
        Self {
            across,
            up,
            along,
            extent_cell,
        }
    }
}

enum State {
    /// The scene to bake once a frame wants it, or none.
    Waiting(Option<Arc<CpuScene>>),
    Baking(SkyVisibilityJob),
    /// Where the grid lies, on the GPU; `None` for a scene with nothing to bake.
    Baked(Option<SkyVisibilityPlace>),
}

pub(super) struct SkyVisibilityBinding {
    state: State,
    /// The grid's texels, or one that says nothing.
    pub(super) view: wgpu::TextureView,
}

impl SkyVisibilityBinding {
    pub(super) fn new(device: &wgpu::Device) -> Self {
        Self {
            state: State::Waiting(None),
            view: grid_texture(device, [1; 3]).create_view(&Default::default()),
        }
    }
}

fn grid_texture(device: &wgpu::Device, [width, height, depth]: [u32; 3]) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        // TEXTURE_2D_SHAPE_OK: a volume over the scene.
        label: Some("sky_visibility"),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: depth,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D3,
        format: wgpu::TextureFormat::Rgba8Snorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    })
}

impl ForwardRenderer {
    /// The scene whose sky visibility to bake, the one [`Self::upload_scene`] took; a bake of the last one ends.
    pub fn set_sky_visibility_source(&mut self, scene: Arc<CpuScene>) {
        self.sky_visibility_grid.state = State::Waiting(Some(scene));
    }

    pub(super) fn reset_sky_visibility(&mut self) {
        self.sky_visibility_grid.state = State::Waiting(None);
    }

    /// Whether frames light the scene through its grid now.
    pub fn sky_visibility_baked(&self) -> bool {
        matches!(self.sky_visibility_grid.state, State::Baked(Some(_)))
    }

    /// Starts the bake when a frame wants it, and takes in a finished one.
    pub(super) fn update_sky_visibility(&mut self, gpu: &GpuContext) {
        if !self.sky_visibility {
            return;
        }
        let grid = &mut self.sky_visibility_grid;
        if let State::Waiting(source @ Some(_)) = &mut grid.state {
            if let Some(scene) = source.take() {
                let gather = move || SkyOccluders::of_scene(&scene);
                let quality = SkyVisibilityQuality::default();
                grid.state = State::Baking(SkyVisibilityJob::start(gather, quality));
            }
        }
        let State::Baking(job) = &mut grid.state else {
            return;
        };
        if let Some(baked) = job.poll() {
            self.take_sky_visibility(gpu, baked);
        }
    }

    fn take_sky_visibility(&mut self, gpu: &GpuContext, baked: Option<SkyVisibility>) {
        let Some(baked) = baked else {
            self.sky_visibility_grid.state = State::Baked(None);
            return;
        };
        let [width, height, depth] = baked.size;
        let texture = grid_texture(&gpu.device, [width, height, depth * PARTS]);
        gpu.queue.write_texture(
            texture.as_image_copy(),
            bytemuck::cast_slice(&baked.texels),
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(width * 4),
                rows_per_image: Some(height),
            },
            texture.size(),
        );
        log::info!("Sky visibility: {width} x {height} x {depth} cells");
        self.sky_visibility_grid = SkyVisibilityBinding {
            state: State::Baked(Some(baked.place())),
            view: texture.create_view(&Default::default()),
        };
        self.bind_environment(gpu);
    }

    /// Waits for the bake, for one picture that must hold it; true when frames light through a grid.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn finish_sky_visibility(
        &mut self,
        gpu: &GpuContext,
        timeout: std::time::Duration,
    ) -> bool {
        let deadline = std::time::Instant::now() + timeout;
        self.update_sky_visibility(gpu);
        while matches!(self.sky_visibility_grid.state, State::Baking(_))
            && std::time::Instant::now() < deadline
        {
            std::thread::sleep(std::time::Duration::from_millis(5));
            self.update_sky_visibility(gpu);
        }
        self.sky_visibility_baked()
    }

    pub(super) fn sky_visibility_uniforms(&self) -> SkyVisibilityGrid {
        match &self.sky_visibility_grid.state {
            State::Baked(Some(place)) if self.sky_visibility => place.rows(self.placed_root).into(),
            _ => SkyVisibilityGrid::default(),
        }
    }
}

#[cfg(test)]
mod wgsl_layout {
    use super::*;
    use crate::render::pod_layout::{assert_matches_wgsl, pod_layout, wgsl};

    #[test]
    fn sky_visibility_grid_matches_its_wgsl() {
        for shader in ["forward.wgsl", "traced.wgsl"] {
            assert_matches_wgsl(
                &pod_layout!(SkyVisibilityGrid {
                    across,
                    up,
                    along,
                    extent_cell
                }),
                &wgsl(shader),
                "SkyVisibilityGrid_std140_0",
            );
        }
    }
}
