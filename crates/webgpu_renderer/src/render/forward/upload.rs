//! `upload_scene`'s per-primitive work: buffers, material textures, bind groups and LOD chains.

use glam::{Mat4, Vec3};
use kataglyphis_assets::edits::SceneEdits;
use kataglyphis_assets::skin::RestWinding;
use kataglyphis_render_core::lod::largest_scale;
use kataglyphis_render_core::particles::ParticleSettings;
use wgpu::util::DeviceExt as _;

use super::edits::EditedScene;
use super::primitive::{is_mirrored, GpuPrimitive, LodLevel, PrimMaterial, PrimUniforms};
use super::streaming::MaterialTextures;
use super::streams::{levels_that_fit, Skinning, VertexStreams};
use super::{ForwardRenderer, MAX_PUNCTUAL_LIGHTS};
use crate::context::GpuContext;
use crate::render::bounds::{
    compute_world_bounds, normal_matrix_of, primitive_world_aabb, PoseBounds,
};
use crate::render::buffer_desc;
use crate::render::lights::pack_punctual_lights;
use crate::render::model_transform::ModelTransform;
use crate::render::playback::Playback;
use crate::render::texture::create_material_texture;
use crate::scene::qem::{self, Level};
use crate::scene::{AlphaMode, CpuMaterial, CpuPrimitive, CpuScene, CpuTexture, InstanceRaw};

/// Copied out once if the wireframe is chosen, as nothing keeps a mesh's indices on the CPU.
const INDEX_USAGE: wgpu::BufferUsages =
    wgpu::BufferUsages::INDEX.union(wgpu::BufferUsages::COPY_SRC);

/// 1x1 stand-ins for the material slots a primitive leaves empty.
pub(super) struct MaterialDefaults {
    pub(super) white: wgpu::TextureView,
    pub(super) flat_normal: wgpu::TextureView,
}

impl MaterialDefaults {
    pub(super) fn new(gpu: &GpuContext) -> Self {
        let solid = |rgba8: [u8; 4], label: &str| {
            create_material_texture(
                gpu,
                CpuTexture {
                    width: 1,
                    height: 1,
                    rgba8: rgba8.to_vec(),
                    compressed: None,
                },
                false,
                Some(label),
            )
        };
        Self {
            white: solid([255, 255, 255, 255], "white_fallback"),
            // Flat tangent-space normal (0, 0, 1) encoded as RGBA8.
            flat_normal: solid([128, 128, 255, 255], "flat_normal_fallback"),
        }
    }
}

/// The five material slots' views and samplers, in binding order.
pub(super) struct MaterialSlots {
    views: Vec<wgpu::TextureView>,
    samplers: Vec<wgpu::Sampler>,
}

impl MaterialSlots {
    pub(super) fn with_capacity(slots: usize) -> Self {
        Self {
            views: Vec::with_capacity(slots),
            samplers: Vec::with_capacity(slots),
        }
    }

    pub(super) fn push(&mut self, view: wgpu::TextureView, sampler: wgpu::Sampler) {
        self.views.push(view);
        self.samplers.push(sampler);
    }

    /// A streamed texture's new view; the bind groups that bound the old one need rebuilding.
    pub(super) fn set_view(&mut self, slot: usize, view: wgpu::TextureView) {
        self.views[slot] = view;
    }
}

/// The buffers every primitive owns, whatever its mesh has.
struct PrimitiveBuffers {
    streams: VertexStreams,
    index: wgpu::Buffer,
    uniform: wgpu::Buffer,
}

impl PrimitiveBuffers {
    fn new(device: &wgpu::Device, prim: &CpuPrimitive, levels: &[Level], i: usize) -> Self {
        Self {
            streams: VertexStreams::new(device, prim, levels, i),
            index: init_buffer(
                device,
                &format!("indices_{i}"),
                &non_empty_contents(&prim.indices),
                INDEX_USAGE,
            ),
            uniform: buffer_desc::uniform(
                device,
                &format!("uniforms_{i}"),
                std::mem::size_of::<PrimUniforms>() as wgpu::BufferAddress,
            ),
        }
    }
}

/// The forward, shadow and masked-shadow bind groups of one primitive.
struct PrimitiveBindGroups {
    main: wgpu::BindGroup,
    shadow: wgpu::BindGroup,
    alpha_masked: bool,
    shadow_masked: Option<wgpu::BindGroup>,
}

/// Everything `upload_primitive` created, for `assemble_primitive` to move into place.
struct PrimitiveParts {
    buffers: PrimitiveBuffers,
    skinning: Skinning,
    instance_buffer: wgpu::Buffer,
    groups: PrimitiveBindGroups,
    slots: MaterialSlots,
    lod: (Vec<LodLevel>, Vec<f32>),
    pose_scale: f32,
    pose_bounds: PoseBounds,
    rest_winding: RestWinding,
    prim_bounds: (Vec3, Vec3),
}

impl ForwardRenderer {
    /// Forgets the previous scene and takes over `scene`'s bounds, lights and animation data.
    pub(super) fn reset_scene_state(&mut self, scene: &CpuScene) {
        self.primitives.clear();
        self.aids.wireframe.forget_scene();
        self.aids.lines.forget_scene();
        self.restart_temporal();
        // A cached bundle references buffers that are about to be dropped.
        self.shadow.caster_bundles = None;
        // Visibility is per primitive index, so a new scene must not inherit stale culls.
        self.culling.reset_occlusion();
        self.scene_bounds = compute_world_bounds(scene);
        // A load places the scene at the origin, as the C++ zeroes the inspector's transform.
        self.model_transform = ModelTransform::default();
        self.placed_root = Mat4::IDENTITY;
        self.playback = Playback::default();
        self.scene_edits = SceneEdits::default();
        self.particles = ParticleSettings::default();
        self.restart_particles();
        self.aids.edited = EditedScene::as_loaded(scene);
        let (packed, count) = pack_punctual_lights(&scene.lights);
        self.lights.punctual = packed;
        self.lights.punctual_count = count;
        // Also drops a pose sampled for the previous scene, which would land on this scene's joints.
        self.animation = super::animate::SceneAnimation::for_scene(scene);
        if scene.lights.len() > MAX_PUNCTUAL_LIGHTS {
            log::warn!(
                "Scene has {} punctual lights; only the first {} are used.",
                scene.lights.len(),
                MAX_PUNCTUAL_LIGHTS
            );
        }
    }

    /// One CPU primitive on the GPU: buffers, material slots, bind groups and LOD chain.
    pub(super) fn upload_primitive(
        &self,
        gpu: &GpuContext,
        i: usize,
        (prim, levels): (&CpuPrimitive, &[Level]),
        textures: &mut MaterialTextures,
    ) -> GpuPrimitive {
        let device = &gpu.device;
        let levels = &levels[..uploaded_levels(device, prim, levels)];
        let buffers = PrimitiveBuffers::new(device, prim, levels, i);
        let joints = self.animation.joints_of(prim.skin_index);
        let pose_bounds = PoseBounds::new(&prim.vertices, &prim.morph_targets, joints.is_some());
        let rest_winding = RestWinding::new(&prim.vertices, prim.transform, joints);
        // A skin's joints may start posed, and nothing poses a scene without a clip again.
        let prim_bounds = joints.map_or_else(
            || primitive_world_aabb(prim),
            |joints| pose_bounds.posed(prim.transform, joints, &prim.morph_weights),
        );
        let slots =
            textures.material_slots(gpu, &self.materials, (prim, i), &self.texture_streaming);
        let skinning = joints.map_or_else(
            || self.unskinned.clone(),
            |joints| Skinning::new(device, &self.post.motion, (prim, levels, i), joints.len()),
        );
        let groups = self.create_primitive_bind_groups(
            device,
            i,
            &prim.material,
            &buffers.uniform,
            &skinning,
            &slots,
        );
        let instance_buffer = init_buffer(
            device,
            &format!("instances_{i}"),
            bytemuck::bytes_of(&InstanceRaw::IDENTITY),
            wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        );
        let lod = upload_lod_indices(device, prim.vertices.len(), levels, i);
        assemble_primitive(
            prim,
            PrimitiveParts {
                buffers,
                skinning,
                instance_buffer,
                groups,
                slots,
                lod,
                pose_scale: pose_scale(&prim.transform, joints.unwrap_or_default()),
                pose_bounds,
                rest_winding,
                prim_bounds,
            },
        )
    }

    /// Every primitive's group 0 again, around the shadow map `sync_shadow_map` just reallocated.
    pub(super) fn rebuild_material_bind_groups(&mut self, device: &wgpu::Device) {
        let groups: Vec<wgpu::BindGroup> = self
            .primitives
            .iter()
            .enumerate()
            .map(|(i, prim)| {
                self.create_material_bind_group(
                    device,
                    i,
                    &prim.uniform_buffer,
                    &prim.skinning,
                    &prim.material_slots,
                )
            })
            .collect();
        for (prim, group) in self.primitives.iter_mut().zip(groups) {
            prim.bind_group = group;
        }
    }

    /// Forward group 0, the shadow group and, for MASK casters, the alpha-testing one.
    fn create_primitive_bind_groups(
        &self,
        device: &wgpu::Device,
        i: usize,
        material: &CpuMaterial,
        uniform_buffer: &wgpu::Buffer,
        skinning: &Skinning,
        slots: &MaterialSlots,
    ) -> PrimitiveBindGroups {
        let main = self.create_material_bind_group(device, i, uniform_buffer, skinning, slots);
        let [matrices, joints] = skinning.entries();
        let shadow = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some(&format!("shadow_bind_group_{i}")),
            layout: &self.shadow.bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: uniform_buffer.as_entire_binding(),
                },
                matrices,
                joints,
            ],
        });
        // Every MASK caster alpha-tests with slot 0's view, white when untextured: vertex alpha cuts too.
        let alpha_masked = matches!(material.alpha_mode, AlphaMode::Mask(_));
        let shadow_masked = if alpha_masked {
            Some(self.create_masked_shadow_bind_group(device, i, uniform_buffer, skinning, slots))
        } else {
            None
        };
        PrimitiveBindGroups {
            main,
            shadow,
            alpha_masked,
            shadow_masked,
        }
    }

    /// Uniforms, the shadow map and its comparison sampler, five material slots and the skin.
    pub(super) fn create_material_bind_group(
        &self,
        device: &wgpu::Device,
        i: usize,
        uniform_buffer: &wgpu::Buffer,
        skinning: &Skinning,
        slots: &MaterialSlots,
    ) -> wgpu::BindGroup {
        let mut bind_entries: Vec<wgpu::BindGroupEntry> = vec![
            wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform_buffer.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::TextureView(&self.shadow.view),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::Sampler(&self.shadow.sampler),
            },
        ];
        for slot in 0..5usize {
            bind_entries.push(wgpu::BindGroupEntry {
                binding: 3 + slot as u32 * 2,
                resource: wgpu::BindingResource::TextureView(&slots.views[slot]),
            });
            bind_entries.push(wgpu::BindGroupEntry {
                binding: 4 + slot as u32 * 2,
                resource: wgpu::BindingResource::Sampler(&slots.samplers[slot]),
            });
        }

        bind_entries.extend(skinning.entries());

        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some(&format!("bind_group_{i}")),
            layout: &self.main.material_layout,
            entries: &bind_entries,
        })
    }

    pub(super) fn create_masked_shadow_bind_group(
        &self,
        device: &wgpu::Device,
        i: usize,
        uniform_buffer: &wgpu::Buffer,
        skinning: &Skinning,
        slots: &MaterialSlots,
    ) -> wgpu::BindGroup {
        let [matrices, joints] = skinning.entries();
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some(&format!("shadow_masked_bind_group_{i}")),
            layout: &self.shadow.masked_bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: uniform_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::TextureView(&slots.views[0]),
                },
                wgpu::BindGroupEntry {
                    binding: 4,
                    resource: wgpu::BindingResource::Sampler(&slots.samplers[0]),
                },
                matrices,
                joints,
            ],
        })
    }

    /// Every primitive's levels, finest first; none while the switch is off.
    pub(super) fn simplified_levels(&self, primitives: &[CpuPrimitive]) -> Vec<Vec<Level>> {
        if !self.lod_enabled {
            return vec![Vec::new(); primitives.len()];
        }
        let meshes: Vec<qem::Mesh> = primitives
            .iter()
            .map(|prim| {
                // Only the full mesh of a morphed primitive is blended again, so a level would show another pose.
                if prim.morph_targets.is_empty() {
                    qem::Mesh::of(prim)
                } else {
                    qem::Mesh::default()
                }
            })
            .collect();
        qem::level_chains(&meshes)
    }
}

/// How many of `levels` one of the device's buffers holds behind the full mesh.
fn uploaded_levels(device: &wgpu::Device, prim: &CpuPrimitive, levels: &[Level]) -> usize {
    let limit = device.limits().max_buffer_size;
    let vertices = levels.iter().map(|level| level.vertices.len());
    let kept = levels_that_fit(prim.vertices.len(), vertices, limit);
    if kept < levels.len() {
        log::warn!("a simplified level is left out: a buffer of the device holds {limit} bytes");
    }
    kept
}

/// The most a mesh at `model` is enlarged: by its joints where it has a skin.
pub(super) fn pose_scale(model: &Mat4, joints: &[Mat4]) -> f32 {
    let joints = joints.iter().map(largest_scale).reduce(f32::max);
    largest_scale(model) * joints.unwrap_or(1.0)
}

/// Each level's indices, counted from the front of the primitive's `full` vertices, and its error.
fn upload_lod_indices(
    device: &wgpu::Device,
    full: usize,
    levels: &[Level],
    i: usize,
) -> (Vec<LodLevel>, Vec<f32>) {
    let mut first = full as u32;
    levels
        .iter()
        .enumerate()
        .map(|(level, mesh)| {
            let indices: Vec<u32> = mesh.indices.iter().map(|index| first + index).collect();
            first += mesh.vertices.len() as u32;
            let uploaded = LodLevel {
                index_buffer: init_buffer(
                    device,
                    &format!("indices_{i}_lod_{level}"),
                    bytemuck::cast_slice(&indices),
                    INDEX_USAGE,
                ),
                index_count: indices.len() as u32,
            };
            (uploaded, mesh.error)
        })
        .unzip()
}

/// Moves the uploaded parts into a `GpuPrimitive` and derives its draw state from the material.
fn assemble_primitive(prim: &CpuPrimitive, parts: PrimitiveParts) -> GpuPrimitive {
    let material = &prim.material;
    let has_morph = !prim.morph_targets.is_empty();
    let (min, max) = parts.prim_bounds;
    let factors = PrimMaterial::from_cpu(material);
    GpuPrimitive {
        streams: parts.buffers.streams,
        skinning: parts.skinning,
        index_buffer: parts.buffers.index,
        index_count: prim.indices.len() as u32,
        uniform_buffer: parts.buffers.uniform,
        bind_group: parts.groups.main,
        material_slots: parts.slots,
        shadow_bind_group: parts.groups.shadow,
        alpha_masked: parts.groups.alpha_masked,
        shadow_masked_bind_group: parts.groups.shadow_masked,
        instance_buffer: parts.instance_buffer,
        instance_count: 1,
        mirrored_instances_from: 1,
        mirrored: is_mirrored(&prim.transform),
        winding_unsure: false,
        rest_winding: parts.rest_winding,
        instance_transforms: Vec::new(),
        root: Mat4::IDENTITY,
        pre_instance_aabb: parts.prim_bounds,
        model: prim.transform,
        normal_matrix: normal_matrix_of(prim.transform),
        double_sided: material.double_sided,
        alpha_blend: material.alpha_mode == AlphaMode::Blend,
        casts_shadow: factors.casts_shadow(),
        material: factors,
        // AABB centre, not vertex centroid: `world_center` must stay one metric everywhere.
        world_center: (min + max) * 0.5,
        aabb_min: min,
        aabb_max: max,
        node_index: prim.node_index,
        skin_index: prim.skin_index,
        pose_bounds: parts.pose_bounds,
        lod_levels: parts.lod.0,
        lod_errors: parts.lod.1,
        pose_scale: parts.pose_scale,
        lod_scale: parts.pose_scale,
        // Neutral pose only for morphed primitives; the render path re-blends from it.
        base_vertices: if has_morph {
            prim.vertices.clone()
        } else {
            Vec::new()
        },
        morph_targets: prim.morph_targets.clone(),
        morph_weights: prim.morph_weights.clone(),
        // Non-zero default weights must show before any animation drives them.
        morph_dirty: has_morph && prim.morph_weights.iter().any(|w| *w != 0.0),
        uniforms_dirty: true,
    }
}

/// `items` as bytes, or one zeroed item: wgpu panics slicing an empty buffer, and draws use the real count.
fn non_empty_contents<T: bytemuck::Pod>(items: &[T]) -> std::borrow::Cow<'_, [u8]> {
    if items.is_empty() {
        std::borrow::Cow::Owned(vec![0; std::mem::size_of::<T>()])
    } else {
        std::borrow::Cow::Borrowed(bytemuck::cast_slice(items))
    }
}

pub(super) fn init_buffer(
    device: &wgpu::Device,
    label: &str,
    contents: &[u8],
    usage: wgpu::BufferUsages,
) -> wgpu::Buffer {
    device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some(label),
        contents,
        usage,
    })
}
