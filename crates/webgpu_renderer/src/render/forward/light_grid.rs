//! Group 3 of the forward pipelines: the punctual lights, the per-tile light grid over them and their cube faces.

use std::hash::{Hash as _, Hasher as _};

use super::frame::FrameView;
use super::{ForwardRenderer, MAX_PUNCTUAL_LIGHTS};
use crate::context::GpuContext;
use crate::render::bind_layout;
use crate::render::buffer_desc;
use crate::render::tile_grid::{build_tile_light_grid, TileLightGridScratch, MAX_LIGHTS_PER_TILE};

pub(super) struct LightResources {
    /// Punctual lights (up to `MAX_PUNCTUAL_LIGHTS`), group 3 binding 0 of the forward shader; the path tracer binds it too.
    pub(super) storage_buffer: wgpu::Buffer,
    /// Group 3: the lights and the tile grid below, rebuilt when a tile buffer grows.
    pub(super) layout: wgpu::BindGroupLayout,
    pub(super) bind_group: wgpu::BindGroup,
    /// Tile-based light grid: offsets and counts for each screen tile (group 3 bindings 1 and 2).
    tile_grid_buffer: wgpu::Buffer,
    tile_indices_buffer: wgpu::Buffer,
    /// The punctual cube faces (binding 3), fixed for the renderer's life.
    shadow_faces: wgpu::TextureView,
    pub(super) tile_counts: (u32, u32),
    /// Reusable scratch for [`build_tile_light_grid`] — see its doc comment.
    scratch: TileLightGridScratch,
    /// Every fragment shades every light, the reference a tiled frame must equal.
    untiled: bool,
    /// The grid uploads with every count 0, so a test sees whether the shader reads it at all.
    blank_lists: bool,
    pub(super) punctual: [[f32; 4]; MAX_PUNCTUAL_LIGHTS * 4],
    pub(super) punctual_count: u32,
}

impl LightResources {
    pub(super) fn new(device: &wgpu::Device, shadow_faces: &wgpu::TextureView) -> Self {
        // Group 3, forward pipelines only: lights (0), per-tile offset + count (1), tile light indices (2), cube faces (3).
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("light_bind_group_layout"),
            entries: &[
                bind_layout::storage_buffer(0, wgpu::ShaderStages::FRAGMENT, true),
                bind_layout::storage_buffer(1, wgpu::ShaderStages::FRAGMENT, true),
                bind_layout::storage_buffer(2, wgpu::ShaderStages::FRAGMENT, true),
                bind_layout::texture(
                    3,
                    wgpu::ShaderStages::FRAGMENT,
                    wgpu::TextureSampleType::Depth,
                    wgpu::TextureViewDimension::D2Array,
                    false,
                ),
            ],
        });
        let storage_buffer = buffer_desc::storage_dst(
            device,
            "light_storage",
            (MAX_PUNCTUAL_LIGHTS as u64) * 16 * 4, // 4 vec4 per light
        );
        // Initial sizes: will be rebuilt on first render if larger needed.
        let max_tiles = 192 * 128; // enough for 3072×2048 ÷ 16²
        let tile_grid_buffer = buffer_desc::storage_dst(
            device,
            "tile_light_grid",
            (max_tiles as u64) * 8, // vec2<u32> per tile
        );
        let tile_indices_buffer = buffer_desc::storage_dst(
            device,
            "tile_light_indices",
            (max_tiles as u64) * (MAX_LIGHTS_PER_TILE as u64) * 4,
        );
        let bind_group = create_light_bind_group(
            device,
            &layout,
            [&storage_buffer, &tile_grid_buffer, &tile_indices_buffer],
            shadow_faces,
        );
        Self {
            storage_buffer,
            layout,
            bind_group,
            tile_grid_buffer,
            tile_indices_buffer,
            shadow_faces: shadow_faces.clone(),
            tile_counts: (0, 0),
            scratch: TileLightGridScratch::default(),
            untiled: false,
            blank_lists: false,
            punctual: [[0.0; 4]; MAX_PUNCTUAL_LIGHTS * 4],
            punctual_count: 0,
        }
    }

    /// A hash of the packed lights the GPU reads, for the path tracer's accumulation key.
    pub(super) fn fingerprint(&self) -> u64 {
        let mut hasher = std::hash::DefaultHasher::new();
        let count = self.punctual_count as usize;
        for row in &self.punctual[..count * 4] {
            row.map(f32::to_bits).hash(&mut hasher);
        }
        count.hash(&mut hasher);
        hasher.finish()
    }

    /// A bind group captures buffer identity, so rebuild it if either buffer is recreated.
    fn grow_tile_buffers(&mut self, device: &wgpu::Device) {
        let total_tiles = (self.tile_counts.0 * self.tile_counts.1) as usize;
        let mut bind_group_dirty = false;
        let needed_grid = (total_tiles as u64) * 8; // vec2<u32> × total_tiles
        if needed_grid > self.tile_grid_buffer.size() {
            self.tile_grid_buffer =
                buffer_desc::storage_dst(device, "tile_light_grid", needed_grid);
            bind_group_dirty = true;
        }
        let needed_idx = (self.scratch.indices().len() as u64) * 4;
        if needed_idx > self.tile_indices_buffer.size() {
            self.tile_indices_buffer =
                buffer_desc::storage_dst(device, "tile_light_indices", needed_idx.max(64));
            bind_group_dirty = true;
        }
        if bind_group_dirty {
            self.bind_group = create_light_bind_group(
                device,
                &self.layout,
                [
                    &self.storage_buffer,
                    &self.tile_grid_buffer,
                    &self.tile_indices_buffer,
                ],
                &self.shadow_faces,
            );
        }
    }
}

/// The tiles the shader reads this frame: the binner's, or none, which shades every light.
fn frame_tile_counts(scratch: &TileLightGridScratch, untiled: bool) -> (u32, u32) {
    if untiled {
        (0, 0)
    } else {
        scratch.tiles()
    }
}

impl ForwardRenderer {
    /// Bins the punctual lights into this frame's tiles; before the frame uniforms, which carry the tile counts.
    pub(super) fn bin_lights(&mut self, view: &FrameView) {
        let lights = &mut self.lights;
        build_tile_light_grid(
            &mut lights.scratch,
            &lights.punctual,
            lights.punctual_count,
            (view.width, view.height),
            &view.view,
            &view.projection,
        );
        lights.tile_counts = frame_tile_counts(&lights.scratch, lights.untiled);
    }

    /// Uploads the punctual lights and the grid `bin_lights` built.
    pub(super) fn write_light_grid(&mut self, gpu: &GpuContext) {
        let lights = &mut self.lights;
        // Write punctual lights to storage buffer (group 3, forward-only).
        gpu.queue.write_buffer(
            &lights.storage_buffer,
            0,
            bytemuck::cast_slice(&lights.punctual[..]),
        );
        if lights.tile_counts == (0, 0) {
            return;
        }
        lights.grow_tile_buffers(&gpu.device);
        let grid = lights.scratch.grid();
        if lights.blank_lists {
            let blank = vec![0u32; grid.len()];
            gpu.queue
                .write_buffer(&lights.tile_grid_buffer, 0, bytemuck::cast_slice(&blank));
        } else {
            gpu.queue
                .write_buffer(&lights.tile_grid_buffer, 0, bytemuck::cast_slice(grid));
        }
        gpu.queue.write_buffer(
            &lights.tile_indices_buffer,
            0,
            bytemuck::cast_slice(lights.scratch.indices()),
        );
    }

    /// Shades every light in every fragment instead of its tile's, the reference a test compares tiling against.
    #[doc(hidden)]
    pub fn set_untiled_lights(&mut self, untiled: bool) {
        self.lights.untiled = untiled;
    }

    /// Uploads a grid whose tiles list no light while the tile counts stay, a frame the punctual lights must not reach.
    #[doc(hidden)]
    pub fn set_blank_tile_lists(&mut self, blank: bool) {
        self.lights.blank_lists = blank;
    }

    /// The last frame's tiles across and down and its `[count, offset]` grid; `(0, 0)` shaded every light.
    #[doc(hidden)]
    pub fn light_tile_grid(&self) -> ((u32, u32), &[u32]) {
        (self.lights.tile_counts, self.lights.scratch.grid())
    }
}

fn create_light_bind_group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    [lights, tile_grid, tile_indices]: [&wgpu::Buffer; 3],
    shadow_faces: &wgpu::TextureView,
) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("light_bind_group"),
        layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: lights.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: tile_grid.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: tile_indices.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 3,
                resource: wgpu::BindingResource::TextureView(shadow_faces),
            },
        ],
    })
}

#[cfg(test)]
mod tests {
    use glam::Mat4;

    use super::*;

    #[test]
    fn the_frame_takes_the_binners_tiles_and_none_past_the_whole_screen_cap() {
        let id = Mat4::IDENTITY;
        let mut scratch = TileLightGridScratch::default();
        let mut packed = vec![[0.0f32; 4]; (MAX_LIGHTS_PER_TILE as usize + 1) * 4];
        for light in packed.chunks_mut(4) {
            light[0] = [0.0, -1.0, 0.0, 3.0];
        }
        let count = MAX_LIGHTS_PER_TILE + 1;
        build_tile_light_grid(&mut scratch, &packed, count, (64, 48), &id, &id);
        assert_eq!(frame_tile_counts(&scratch, false), (0, 0));
        build_tile_light_grid(&mut scratch, &packed, count - 1, (64, 48), &id, &id);
        assert_eq!(frame_tile_counts(&scratch, false), (4, 3));
        assert_eq!(frame_tile_counts(&scratch, true), (0, 0));
    }
}
