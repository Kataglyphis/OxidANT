//! One uploaded primitive: its buffers, bind groups, bounds, material, LOD chain and morph state.

use glam::{Mat4, Vec3};
use kataglyphis_assets::edits::MaterialFactors;
use kataglyphis_assets::skin::{mirrors, RestWinding};
use kataglyphis_render_core::lod::{largest_scale, pick_level, LodView};
use wgpu::util::DeviceExt as _;

use super::streams::{Skinning, VertexStreams};
use super::upload::MaterialSlots;
use crate::context::GpuContext;
use crate::render::bounds::{instanced_bounds, PoseBounds};
use crate::render::tracer::material::{alpha_mode_code, flags::ALPHA_MASK};
use crate::scene::{AlphaMode, CpuMaterial, InstanceRaw, MaterialLayers, MorphTarget, Vertex};

/// True when `m` mirrors space (negative determinant), which reverses its triangles' winding.
pub(super) fn is_mirrored(m: &Mat4) -> bool {
    mirrors(*m)
}

/// Group 0 binding 0 of the forward and shadow pipelines.
#[repr(C)]
#[derive(Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
pub(super) struct PrimUniforms {
    model: [[f32; 4]; 4],
    normal_matrix: [[f32; 4]; 4],
    base_color: [f32; 4],
    material_factors: [f32; 4],
    emissive_factor: [f32; 4],
    base_uv_row0: [f32; 4],
    base_uv_row1: [f32; 4],
    mr_uv_row0: [f32; 4],
    mr_uv_row1: [f32; 4],
    normal_uv_row0: [f32; 4],
    normal_uv_row1: [f32; 4],
    emissive_uv_row0: [f32; 4],
    emissive_uv_row1: [f32; 4],
    occlusion_uv_row0: [f32; 4],
    occlusion_uv_row1: [f32; 4],
    /// x: 1.0 when KHR_materials_unlit, else 0.0. y: per-slot UV1 mask bits. z: the alpha mode's code.
    /// w: 1.0 while the winding tells no side.
    material_flags: [f32; 4],
    dielectric: [f32; 4],
    /// `MaterialLayers::lobes` and `MaterialLayers::sheen`.
    lobes: [f32; 4],
    sheen: [f32; 4],
    /// `MaterialLayers::glass` and `MaterialLayers::absorption`.
    glass: [f32; 4],
    absorption: [f32; 4],
    /// `MaterialLayers::film`.
    film: [f32; 4],
}

/// One LOD level, uploaded at `upload_scene` so frame cost never depends on camera motion.
pub(super) struct LodLevel {
    /// Into the level's own vertices, behind the full mesh's in [`VertexStreams::base`].
    pub(super) index_buffer: wgpu::Buffer,
    pub(super) index_count: u32,
}

/// The material parameters `PrimUniforms` carries: the file's, or what an editor put in their place.
pub(super) struct PrimMaterial {
    base_color: [f32; 4],
    material_factors: [f32; 4],
    emissive_factor: [f32; 4],
    base_uv_transform: [[f32; 3]; 2],
    mr_uv_transform: [[f32; 3]; 2],
    normal_uv_transform: [[f32; 3]; 2],
    emissive_uv_transform: [[f32; 3]; 2],
    occlusion_uv_transform: [[f32; 3]; 2],
    /// Per-slot UV1 selector bits, packed into `material_flags.y`.
    uv_set_mask: u32,
    /// KHR_materials_unlit: skip lighting entirely and emit the base color.
    unlit: bool,
    /// `alpha_mode_code` of the material's alphaMode, packed into `material_flags.z`.
    alpha_mode: u32,
    dielectric: [f32; 4],
    ior: f32,
    layers: MaterialLayers,
}

impl PrimMaterial {
    pub(super) fn from_cpu(material: &CpuMaterial) -> Self {
        let mut prim = Self {
            base_color: [0.0; 4],
            material_factors: [0.0; 4],
            // w carries the MASK alpha cutoff; material_flags.z says whether it applies.
            emissive_factor: match material.alpha_mode {
                AlphaMode::Mask(cutoff) => [0.0, 0.0, 0.0, cutoff],
                AlphaMode::Opaque | AlphaMode::Blend => [0.0; 4],
            },
            base_uv_transform: material.base_uv_transform,
            mr_uv_transform: material.mr_uv_transform,
            normal_uv_transform: material.normal_uv_transform,
            emissive_uv_transform: material.emissive_uv_transform,
            occlusion_uv_transform: material.occlusion_uv_transform,
            uv_set_mask: material.uv_set_mask,
            unlit: material.unlit,
            alpha_mode: alpha_mode_code(material.alpha_mode),
            dielectric: [0.0; 4],
            ior: 0.0,
            layers: MaterialLayers::NONE,
        };
        let normal_mapped = material.normal_texture.is_some();
        prim.set_factors(&MaterialFactors::of(material), normal_mapped);
        prim
    }

    /// Takes `factors`; the textures, their transforms and the alpha mode stay the file's.
    pub(super) fn set_factors(&mut self, factors: &MaterialFactors, normal_mapped: bool) {
        self.base_color = factors.base_color;
        self.material_factors = [
            factors.metallic,
            factors.roughness,
            factors.occlusion_strength,
            // The flat fallback decodes 128 to about 0.004, a 0.32 degree tilt; scale 0 keeps the geometric normal, as C++ does.
            if normal_mapped {
                factors.normal_scale
            } else {
                0.0
            },
        ];
        self.emissive_factor[..3].copy_from_slice(&factors.emissive);
        self.dielectric = factors.dielectric;
        self.ior = factors.ior;
        self.layers = factors.layers;
    }

    /// BLEND casts an opaque shadow, as the tracers do (owner 2026-11-19); a MASK below its cutoff is invisible.
    pub(super) fn casts_shadow(&self) -> bool {
        self.alpha_mode != ALPHA_MASK || self.base_color[3] >= self.emissive_factor[3]
    }
}

pub(super) struct GpuPrimitive {
    pub(super) streams: VertexStreams,
    pub(super) skinning: Skinning,
    pub(super) index_buffer: wgpu::Buffer,
    pub(super) index_count: u32,
    pub(super) uniform_buffer: wgpu::Buffer,
    pub(super) bind_group: wgpu::BindGroup,
    /// The views and samplers `bind_group` binds, kept to rebuild it around a reallocated shadow map.
    pub(super) material_slots: MaterialSlots,
    /// Uniforms-only group: the full group samples the shadow map the shadow pass writes.
    pub(super) shadow_bind_group: wgpu::BindGroup,
    /// MASK material: shadows through the alpha-testing pipeline, which also reads vertex alpha.
    pub(super) alpha_masked: bool,
    pub(super) shadow_masked_bind_group: Option<wgpu::BindGroup>,
    /// Per-instance transforms; always at least one, so every draw binds slot 1.
    pub(super) instance_buffer: wgpu::Buffer,
    pub(super) instance_count: u32,
    /// The buffer holds unmirrored instances first; those from this index on mirror space.
    pub(super) mirrored_instances_from: u32,
    /// `model`, or every joint of the skin, mirrors space, so its front faces wind clockwise (glTF 3.7.4).
    pub(super) mirrored: bool,
    /// Only some joints mirror: both sides of a triangle are drawn, and its normal says which one shows.
    pub(super) winding_unsure: bool,
    /// A skin's joints in the pose its triangles are wound for.
    pub(super) rest_winding: RestWinding,
    /// Last-set instance transforms (empty = identity); bounds recompose when either side moves.
    pub(super) instance_transforms: Vec<Mat4>,
    /// The Model tab's transform, left of every instance.
    pub(super) root: Mat4,
    /// World bounds before instancing, so recomposition never re-derives the skinned/morphed pose.
    pub(super) pre_instance_aabb: (Vec3, Vec3),
    pub(super) model: Mat4,
    /// Cached `normal_matrix_of(model)`, recomputed only where `model` changes.
    pub(super) normal_matrix: Mat4,
    pub(super) material: PrimMaterial,
    pub(super) double_sided: bool,
    pub(super) alpha_blend: bool,
    pub(super) casts_shadow: bool,
    pub(super) world_center: Vec3,
    pub(super) aabb_min: Vec3,
    pub(super) aabb_max: Vec3,
    pub(super) node_index: Option<usize>,
    pub(super) skin_index: Option<usize>,
    /// What its bounds at any pose are worked out from.
    pub(super) pose_bounds: PoseBounds,
    /// Simplified levels, coarsest last; empty when LOD is off, so that draw path is unchanged.
    pub(super) lod_levels: Vec<LodLevel>,
    /// How far each of `lod_levels` strays from the full mesh, in the mesh's own units.
    pub(super) lod_errors: Vec<f32>,
    /// The most its pose lengthens anything; `lod_scale` counts its instances in.
    pub(super) pose_scale: f32,
    pub(super) lod_scale: f32,
    /// Neutral pose, kept only for morphed primitives so each frame re-blends, not accumulates.
    pub(super) base_vertices: Vec<Vertex>,
    /// POSITION/NORMAL deltas, one entry per morph target.
    pub(super) morph_targets: Vec<MorphTarget>,
    /// Current per-target weights (animation-driven or the mesh defaults).
    pub(super) morph_weights: Vec<f32>,
    /// The vertices need re-blending; starts true so non-zero default weights apply once.
    pub(super) morph_dirty: bool,
    /// `PrimUniforms` need re-upload; instance changes don't count, they have their own buffer.
    pub(super) uniforms_dirty: bool,
}

impl GpuPrimitive {
    /// The instance ranges to draw and whether each one's front faces wind clockwise.
    pub(super) fn instance_runs(&self) -> impl Iterator<Item = (std::ops::Range<u32>, bool)> {
        let split = self.mirrored_instances_from;
        [
            (0..split, self.mirrored),
            (split..self.instance_count, !self.mirrored),
        ]
        .into_iter()
        .filter(|(range, _)| !range.is_empty())
    }

    /// Whether a KHR_materials extension lies on its material.
    pub(super) fn has_layers(&self) -> bool {
        self.material.layers.any()
    }

    /// Whether light goes through it, so that it is drawn over a copy of the picture behind it; BLEND keeps to its own way.
    pub(super) fn is_glass(&self) -> bool {
        self.material.layers.transmission > 0.0 && !self.alpha_blend
    }

    /// Whether back faces are drawn too.
    pub(super) fn draws_both_sides(&self) -> bool {
        self.double_sided || self.winding_unsure
    }

    /// Whether any draw of this primitive needs the clockwise-front pipelines.
    pub(super) fn needs_clockwise(&self) -> bool {
        self.instance_runs().any(|(_, clockwise)| clockwise)
    }

    /// Stores `transforms` (none: one identity), unmirrored first, and re-derives the bounds.
    /// Returns true when the recorded draws went stale: a new buffer, count or winding split.
    pub(super) fn write_instances(&mut self, gpu: &GpuContext, transforms: &[Mat4]) -> bool {
        let before = (self.instance_count, self.mirrored_instances_from);
        let placed = placed(self.root, transforms);
        let (upright, mirrored): (Vec<Mat4>, Vec<Mat4>) =
            placed.iter().copied().partition(|m| !is_mirrored(m));
        let mut raw: Vec<InstanceRaw> = upright
            .iter()
            .chain(&mirrored)
            .map(|m| InstanceRaw {
                model: m.to_cols_array_2d(),
            })
            .collect();
        if raw.is_empty() {
            raw.push(InstanceRaw::IDENTITY);
        }
        let bytes = bytemuck::cast_slice(&raw);
        let replaced = (bytes.len() as u64) > self.instance_buffer.size();
        if replaced {
            self.instance_buffer =
                gpu.device
                    .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                        label: Some("instances"),
                        contents: bytes,
                        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                    });
        } else {
            gpu.queue.write_buffer(&self.instance_buffer, 0, bytes);
        }
        self.instance_count = raw.len() as u32;
        self.mirrored_instances_from = self.instance_count - mirrored.len() as u32;
        self.instance_transforms = transforms.to_vec();
        self.span_instances();
        replaced || before != (self.instance_count, self.mirrored_instances_from)
    }

    /// The alpha-testing group of a part that its texture's alpha cuts out, `None` for one that is drawn whole.
    pub(super) fn cut_out_group(&self) -> Option<&wgpu::BindGroup> {
        self.shadow_masked_bind_group
            .as_ref()
            .filter(|_| self.alpha_masked)
    }

    /// Where the instance buffer holds instance `index` of [`Self::placed_instances`]: the mirrored ones stand behind the rest.
    pub(super) fn instance_slot(&self, index: usize) -> Option<u32> {
        let placed = self.placed_instances();
        if placed.is_empty() {
            return (index == 0).then_some(0);
        }
        let mirrored = is_mirrored(placed.get(index)?);
        let alike = placed[..index]
            .iter()
            .filter(|m| is_mirrored(m) == mirrored);
        let first = if mirrored {
            self.mirrored_instances_from
        } else {
            0
        };
        Some(first + alike.count() as u32)
    }

    /// The instances as drawn: the user's transforms, each placed by the Model tab's root.
    pub(super) fn placed_instances(&self) -> Vec<Mat4> {
        placed(self.root, &self.instance_transforms)
    }

    /// Re-derives the culling bounds from the posed box: they span every instance, and without one are the box itself.
    pub(super) fn span_instances(&mut self) {
        let placed = self.placed_instances();
        let (min, max) = instanced_bounds(self.pre_instance_aabb, &placed);
        self.aabb_min = min;
        self.aabb_max = max;
        self.world_center = (min + max) * 0.5;
        let largest = placed.iter().map(largest_scale).reduce(f32::max);
        self.lod_scale = self.pose_scale * largest.unwrap_or(1.0);
    }

    /// The level that every instance is drawn at: 0 for the full mesh, else one more than its place in `lod_levels`.
    pub(super) fn level_for(&self, lod: Option<&LodView>) -> usize {
        let bounds = (self.aabb_min, self.aabb_max);
        lod.map_or(0, |lod| {
            pick_level(lod, bounds, self.lod_scale, &self.lod_errors)
        })
    }

    /// The index buffer and count of [`Self::level_for`]'s level.
    pub(super) fn indices_for(&self, lod: Option<&LodView>) -> (&wgpu::Buffer, u32) {
        let level = self.level_for(lod).checked_sub(1);
        match level.and_then(|level| self.lod_levels.get(level)) {
            Some(level) => (&level.index_buffer, level.index_count),
            None => (&self.index_buffer, self.index_count),
        }
    }

    /// The uniforms for the current model and material.
    pub(super) fn uniforms(&self) -> PrimUniforms {
        let material = &self.material;
        let (base_uv_row0, base_uv_row1) = uv_rows(material.base_uv_transform);
        let (mr_uv_row0, mr_uv_row1) = uv_rows(material.mr_uv_transform);
        let (normal_uv_row0, normal_uv_row1) = uv_rows(material.normal_uv_transform);
        let (emissive_uv_row0, emissive_uv_row1) = uv_rows(material.emissive_uv_transform);
        let (occlusion_uv_row0, occlusion_uv_row1) = uv_rows(material.occlusion_uv_transform);
        PrimUniforms {
            model: self.model.to_cols_array_2d(),
            normal_matrix: self.normal_matrix.to_cols_array_2d(),
            base_color: material.base_color,
            material_factors: material.material_factors,
            emissive_factor: material.emissive_factor,
            base_uv_row0,
            base_uv_row1,
            mr_uv_row0,
            mr_uv_row1,
            normal_uv_row0,
            normal_uv_row1,
            emissive_uv_row0,
            emissive_uv_row1,
            occlusion_uv_row0,
            occlusion_uv_row1,
            material_flags: [
                if material.unlit { 1.0 } else { 0.0 },
                material.uv_set_mask as f32,
                material.alpha_mode as f32,
                if self.winding_unsure { 1.0 } else { 0.0 },
            ],
            dielectric: material.dielectric,
            lobes: material.layers.lobes(),
            sheen: material.layers.sheen(),
            glass: material.layers.glass(material.ior),
            absorption: material.layers.absorption(),
            film: material.layers.film(),
        }
    }
}

/// `transforms` placed by `root`; empty stays empty (one identity instance) only while the root is too.
pub(super) fn placed(root: Mat4, transforms: &[Mat4]) -> Vec<Mat4> {
    if root == Mat4::IDENTITY {
        transforms.to_vec()
    } else if transforms.is_empty() {
        vec![root]
    } else {
        transforms.iter().map(|m| root * *m).collect()
    }
}

/// Pads a KHR_texture_transform's two affine rows to the [f32; 4] pair PrimUniforms packs.
fn uv_rows(t: [[f32; 3]; 2]) -> ([f32; 4], [f32; 4]) {
    (
        [t[0][0], t[0][1], t[0][2], 0.0],
        [t[1][0], t[1][1], t[1][2], 0.0],
    )
}

#[cfg(test)]
mod wgsl_layout {
    use super::*;
    use crate::render::pod_layout::{assert_matches_wgsl, pod_layout, wgsl};

    #[test]
    fn prim_uniforms_matches_its_wgsl() {
        assert_matches_wgsl(
            &pod_layout!(PrimUniforms {
                model,
                normal_matrix,
                base_color,
                material_factors,
                emissive_factor,
                base_uv_row0,
                base_uv_row1,
                mr_uv_row0,
                mr_uv_row1,
                normal_uv_row0,
                normal_uv_row1,
                emissive_uv_row0,
                emissive_uv_row1,
                occlusion_uv_row0,
                occlusion_uv_row1,
                material_flags,
                dielectric,
                lobes,
                sheen,
                glass,
                absorption,
                film
            }),
            &wgsl("forward.wgsl"),
            "PrimUniforms_std140_0",
        );
    }
}
