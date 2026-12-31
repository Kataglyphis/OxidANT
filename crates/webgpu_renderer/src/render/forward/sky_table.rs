//! The table the path tracer draws the sky by, `sky_table.slang`'s cells: built when a path-traced frame meets another sky.

use glam::Vec3;
use kataglyphis_assets::sky_table::{SkyLuminance, SKY_TABLE_EDGE};
use kataglyphis_render_core::photo_sun::PhotoEnvironment;

use super::ForwardRenderer;
use crate::context::GpuContext;
use crate::render::ibl::{sky_gradient, IblEnvironment};
use crate::render::texture::create_2d_texture;
use crate::render::tracer::{RenderMode, TraceSettings};

/// The path tracer's sky table on the GPU, with what it was built from.
#[derive(Default)]
pub(super) struct SkyTable {
    /// The generations of the environment and the sky, and that sky's light.
    sky: Option<((u64, u64), SkyLuminance)>,
    /// The ground the texture's cells hold; `None` once the sky is another.
    ground: Option<Vec3>,
    texture: Option<(wgpu::Texture, wgpu::TextureView)>,
    /// 0 while nothing draws from the table, or the sky is black.
    edge: u32,
}

impl SkyTable {
    /// Cells a side of a cube face, 0 for no table.
    pub(super) fn edge(&self) -> u32 {
        self.edge
    }

    /// The cells, the faces below each other; `None` for no table.
    pub(super) fn view(&self) -> Option<&wgpu::TextureView> {
        let (_, view) = self.texture.as_ref().filter(|_| self.edge > 0)?;
        Some(view)
    }

    fn upload(&mut self, gpu: &GpuContext, cells: &[[f32; 4]]) {
        let edge = SKY_TABLE_EDGE as u32;
        self.edge = if cells.is_empty() { 0 } else { edge };
        if cells.is_empty() {
            return;
        }
        let (texture, _) = self.texture.get_or_insert_with(|| {
            let texture = create_2d_texture(
                &gpu.device,
                Some("sky_table"),
                edge,
                6 * edge,
                wgpu::TextureFormat::Rgba32Float,
                wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                1,
                1,
            );
            let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
            (texture, view)
        });
        gpu.queue.write_texture(
            texture.as_image_copy(),
            bytemuck::cast_slice(cells),
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(edge * 16),
                rows_per_image: Some(6 * edge),
            },
            texture.size(),
        );
    }
}

impl ForwardRenderer {
    /// Brings the table up to this frame's sky; none for a frame whose paths find no light there.
    pub(super) fn follow_sky(
        &mut self,
        gpu: &GpuContext,
        mode: RenderMode,
        settings: TraceSettings,
    ) {
        // Taken out while it reads the rest of the renderer.
        let mut table = std::mem::take(&mut self.traced.sky_table);
        let draws = mode == RenderMode::PathTraced
            && settings.sample_sky
            && settings.furnace.is_none()
            && self.sky_light() > 0.0;
        if draws {
            let shown = (self.ibl.generation, self.sky.generation());
            let (_, light) = match table.sky.take() {
                Some(sky) if sky.0 == shown => sky,
                _ => {
                    table.ground = None;
                    (shown, self.sky_luminance())
                }
            };
            // As `bounce_sky` in trace_shading.slang adds it: under a baked sky only.
            let ground = if self.environment_enabled() {
                self.sky_ground()
            } else {
                Vec3::ZERO
            };
            if table.ground.replace(ground) != Some(ground) {
                table.upload(gpu, &light.table(ground));
            }
            table.sky = Some((shown, light));
        } else {
            table.ground = None;
            table.edge = 0;
        }
        self.traced.sky_table = table;
    }

    /// The light of the sky a bounce that misses finds, before its yaw: the baked maps', or the gradient's.
    fn sky_luminance(&self) -> SkyLuminance {
        if let Some(sky) = self.computed_sky() {
            return SkyLuminance::smooth(|dir| sky.radiance(dir));
        }
        let baked = self.ibl.environment.as_ref();
        match baked.and_then(IblEnvironment::panorama) {
            Some(panorama) => {
                SkyLuminance::of_photo(&PhotoEnvironment::of(|dir| panorama.radiance(dir)))
            }
            None => SkyLuminance::smooth(|dir| Vec3::from(sky_gradient(dir.y))),
        }
    }
}
