//! The model loader for the engine: `kataglyphis_assets::flat`'s arrays for a glTF or an OBJ, in the C++ namespace `kataglyphis::oxidant::gltf`.

use std::sync::Arc;

use glam::{Mat4, Vec3, Vec3A};
use kataglyphis_assets::bounds::instanced_bounds;
use kataglyphis_assets::bvh::Aabb;
use kataglyphis_assets::emitter_table::MeshEmitters;
use kataglyphis_assets::flat::{
    load_flat, FlatCamera, FlatLight, FlatMaterial, FlatModel, FlatRange, FlatTexture, FlatVertex,
};
use kataglyphis_assets::levels::{BlockSupport, ChainFormat};
use kataglyphis_assets::mesh_levels::FlatLevel;
use kataglyphis_assets::obj::{is_obj_path, load_obj_flat};
use kataglyphis_assets::pick::{FlatPicker, Picked};
use kataglyphis_assets::rig::{self, RigAnimator};
use kataglyphis_assets::scene::{AlphaMode, AstcBlock, CompressedFormat, CpuSampler, CpuWrap};
use kataglyphis_assets::scene_meta::file_credit;
use kataglyphis_assets::sky_visibility::{
    self, SkyVisibilityJob, SkyVisibilityPlace, SkyVisibilityQuality, PARTS,
};
use kataglyphis_assets::{glowing, trace_bvh, LoadOptions};
use kataglyphis_render_core::framing::{frame_for_cpp, CppPose, FramingSource, SceneCamera};
use kataglyphis_render_core::load_notice::{self, LoadStage};
use kataglyphis_render_core::ray::Ray;
use kataglyphis_render_core::scene_tools::PickedPart;
use kataglyphis_render_core::shader_limits::{ALPHA_BLEND, ALPHA_MASK, ALPHA_OPAQUE};

use crate::edits::EditableScene;
use crate::{guarded, nothing};

#[cxx::bridge(namespace = "kataglyphis::oxidant::gltf")]
pub mod ffi {
    /// The C++ `Vertex`'s fields in its order and sizes, in world space, or its mesh's own in a range with instances.
    #[derive(Debug, PartialEq)]
    struct GltfVertex {
        position: [f32; 3],
        normal: [f32; 3],
        color: [f32; 4],
        uv0: [f32; 2],
        tangent: [f32; 4],
        uv1: [f32; 2],
    }

    /// The glTF half of `ObjMaterial`; a texture id indexes `GltfModel::textures`, -1 for none.
    #[derive(Debug, PartialEq)]
    struct GltfMaterial {
        diffuse: [f32; 3],
        dissolve: f32,
        emission: [f32; 3],
        metallic: f32,
        roughness: f32,
        /// What a dielectric reflects: rgb head on, a at grazing angles.
        dielectric: [f32; 4],
        /// surface_lighting.slang's `material_layers` rows: clearcoat, its roughness, anisotropy, its rotation.
        lobes: [f32; 4],
        /// Then the sheen's linear colour and its roughness.
        sheen: [f32; 4],
        /// transmission.slang's `lay_glass` rows: transmission, index of refraction, thickness (0 for a thin wall).
        glass: [f32; 4],
        /// Then how much of each colour a unit of the volume absorbs.
        absorption: [f32; 4],
        /// thin_film.slang's `lay_film` row: iridescence, the film's index of refraction, its nanometres.
        film: [f32; 4],
        alpha_cutoff: f32,
        normal_scale: f32,
        base_uv_row0: [f32; 3],
        base_uv_row1: [f32; 3],
        metallic_roughness_uv_row0: [f32; 3],
        metallic_roughness_uv_row1: [f32; 3],
        normal_uv_row0: [f32; 3],
        normal_uv_row1: [f32; 3],
        emissive_uv_row0: [f32; 3],
        emissive_uv_row1: [f32; 3],
        occlusion_uv_row0: [f32; 3],
        occlusion_uv_row1: [f32; 3],
        /// `lerp(1, texel.r, strength)` darkens the ambient term only.
        occlusion_strength: f32,
        base_texture: i32,
        metallic_roughness_texture: i32,
        normal_texture: i32,
        emissive_texture: i32,
        /// Linear, -1 for none and for every OBJ material.
        occlusion_texture: i32,
        /// An OBJ `map_d` cut-out mask, -1 for none and for every glTF material.
        alpha_texture: i32,
        uv1_slot_mask: u32,
        unlit: bool,
        /// `shaders/common/alpha_mode.slang`'s code; `alpha_cutoff` applies only to ALPHA_MASK.
        alpha_mode: u32,
        double_sided: bool,
    }

    /// A glTF sampler; a wrap is 0 repeat, 1 mirrored repeat, 2 clamp to edge.
    #[derive(Debug, PartialEq)]
    struct GltfSampler {
        mag_nearest: bool,
        min_nearest: bool,
        mip_nearest: bool,
        /// False for glTF's bare NEAREST and LINEAR minification, which read level 0 only.
        mipmaps: bool,
        wrap_u: u8,
        wrap_v: u8,
    }

    /// What a texture's `data` holds: RGBA8 texels, or one block format's blocks; a colour slot samples the
    /// block format's sRGB variant, BC5 its only one.
    #[derive(Debug)]
    #[repr(u8)]
    enum GltfTextureFormat {
        Rgba8 = 0,
        Bc1 = 1,
        Bc3 = 2,
        Bc5 = 3,
        Bc7 = 4,
        Etc2Rgba8 = 5,
        Astc4x4 = 6,
    }

    /// One texture slot: its mip chain, level 0 first and packed back to back, each level `max(side >> level, 1)`. An
    /// RGBA8 chain halves down to 1x1; a block chain has the KTX2's own levels. For a format only the engine's stb reads
    /// (PSD, PIC), `level_count` 0 and the file's bytes in `encoded`.
    #[derive(Debug, PartialEq)]
    struct GltfTexture {
        width: u32,
        height: u32,
        level_count: u32,
        format: GltfTextureFormat,
        data: Vec<u8>,
        encoded: Vec<u8>,
        sampler: GltfSampler,
        srgb: bool,
    }

    /// One primitive's slice of the flat arrays; its vertices are the ones its triangles use.
    #[derive(Debug, PartialEq)]
    struct GltfMeshRange {
        vertex_base: usize,
        vertex_count: usize,
        index_start: usize,
        index_count: usize,
        tri_start: usize,
        tri_count: usize,
        double_sided: bool,
        alpha_blended: bool,
        /// Its first of `GltfModel::instances`; a mesh's ranges follow one another and name the same ones.
        first_instance: usize,
        /// How often it is drawn; 0 for once, its vertices in world space.
        instance_count: usize,
        /// Its finest of `GltfModel::levels`; the coarser ones follow.
        first_level: usize,
        /// 0 without `GltfLoadOptions::level_chains` and for what a clip moves.
        level_count: usize,
    }

    /// One level of detail of a mesh range: its slices of `GltfModel`'s `level_` arrays.
    #[derive(Clone, Copy, Debug, PartialEq)]
    struct GltfMeshLevel {
        vertex_base: usize,
        vertex_count: usize,
        index_start: usize,
        index_count: usize,
        tri_start: usize,
        tri_count: usize,
        /// How far it strays from the full mesh, in the units of the range's vertices; `lod::pick_level` compares it.
        error: f32,
    }

    /// One place of a shared mesh: the top three rows of its world transform, row by row, as `VkTransformMatrixKHR`
    /// has them. It has an inverse, and a negative determinant where it mirrors, which turns the winding.
    #[derive(Clone, Copy, Debug, PartialEq)]
    struct GltfInstance {
        rows: [f32; 12],
    }

    /// A punctual light in world space; `kind` 1 point, 2 spot, 3 directional, 0 for `GltfModel::sun`'s none.
    #[derive(Debug, PartialEq)]
    struct GltfLight {
        kind: u32,
        color: [f32; 3],
        intensity: f32,
        range: f32,
        position: [f32; 3],
        /// The way the light travels, a unit vector.
        direction: [f32; 3],
        cos_inner: f32,
        cos_outer: f32,
    }

    /// A camera the file authors, at its node's world pose; `yfov_rad` 0 for an orthographic one.
    #[derive(Debug, PartialEq)]
    struct GltfCamera {
        name: String,
        eye: [f32; 3],
        /// The way it looks, a unit vector.
        forward: [f32; 3],
        yfov_rad: f32,
    }

    /// The vertices' world-space box; `valid` false for a model without vertices.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct GltfBounds {
        valid: bool,
        min: [f32; 3],
        max: [f32; 3],
    }

    /// The C++ fly camera: front = (cos pitch cos yaw, sin pitch, cos pitch sin yaw), angles and the field of view in
    /// degrees, the fly speed in world units per second.
    #[derive(Clone, Copy, Debug, PartialEq)]
    struct CameraPose {
        eye: [f32; 3],
        yaw_deg: f32,
        pitch_deg: f32,
        fov_y_deg: f32,
        // Not `near` and `far`, which windows.h defines as macros.
        near_plane: f32,
        far_plane: f32,
        fly_speed: f32,
        shadow_distance: f32,
    }

    /// `frame_scene`'s answer; `source` 0 keeps the fixed pose, 1 the active camera, 2 the first camera, 3 the bounds.
    #[derive(Clone, Copy, Debug, PartialEq)]
    struct SceneFraming {
        framed: bool,
        source: u8,
        /// The fixed pose itself when `framed` is false.
        pose: CameraPose,
    }

    /// One vertex before it is posed, in its mesh's own space, as the pose pass reads it.
    #[derive(Debug, PartialEq)]
    struct RigVertex {
        position: [f32; 3],
        normal: [f32; 3],
        tangent: [f32; 4],
        joints: [u16; 4],
        weights: [f32; 4],
    }

    /// How one morph target at weight 1 moves one vertex.
    #[derive(Debug, PartialEq)]
    struct RigDelta {
        position: [f32; 3],
        normal: [f32; 3],
        tangent: [f32; 3],
    }

    /// One mesh range a clip moves, whose vertices the pose pass rewrites in their order.
    #[derive(Clone, Copy, Debug, PartialEq)]
    struct RigPart {
        range: usize,
        /// Its first of `GltfModel::rig_vertices`, one per vertex of the range.
        first_vertex: usize,
        /// Target `t` moves vertex `v` by `GltfModel::rig_deltas`' `first_delta + t * vertex_count + v`.
        first_delta: usize,
        target_count: usize,
        /// Its first of the animator's matrices: the one for a vertex without a weight, then one per joint.
        first_matrix: usize,
    }

    /// A clip as the editor lists it.
    #[derive(Debug, PartialEq)]
    struct AnimationClip {
        name: String,
        duration_s: f32,
    }

    /// One morph target a pose gives a weight.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct PoseWeight {
        /// Of its part's targets.
        target: u32,
        weight: f32,
    }

    /// One part at the animator's pose.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct PartPose {
        min: [f32; 3],
        max: [f32; 3],
        /// How its front faces wind against its indices: 0 as they say, 1 the other way, 2 some either way, which only
        /// the normals tell.
        winding: u32,
        /// Its run of the animator's weights; a target missing there moves nothing.
        first_weight: usize,
        weight_count: usize,
    }

    /// What a pose changed since the one before it.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct PoseChange {
        parts: bool,
        lights: bool,
    }

    /// The parse result; `ok` false carries `error` and empty arrays, since the engine builds without exceptions.
    #[derive(Debug, PartialEq)]
    struct GltfModel {
        ok: bool,
        error: String,
        vertices: Vec<GltfVertex>,
        indices: Vec<u32>,
        /// One per triangle; the last material is the neutral fallback.
        material_index: Vec<u32>,
        materials: Vec<GltfMaterial>,
        textures: Vec<GltfTexture>,
        /// What is drawn once, then what has instances, then what a clip moves.
        mesh_ranges: Vec<GltfMeshRange>,
        /// Empty without `GltfLoadOptions::share_meshes`.
        instances: Vec<GltfInstance>,
        /// The ranges' levels of detail, and their geometry; empty without `GltfLoadOptions::level_chains`.
        levels: Vec<GltfMeshLevel>,
        level_vertices: Vec<GltfVertex>,
        /// Counted from the level's own first vertex.
        level_indices: Vec<u32>,
        /// One per triangle, as `material_index`.
        level_material_index: Vec<u32>,
        /// Every punctual light but the Sun.
        lights: Vec<GltfLight>,
        /// The first directional light, which the engine adopts as its Sun: direction and colour, not the glTF lux.
        has_sun: bool,
        /// Meaningful only with `has_sun`; all zero otherwise.
        sun: GltfLight,
        cameras: Vec<GltfCamera>,
        /// The camera `scenes[scene].extras.active_camera` names, an index into `cameras`, or -1.
        active_camera: i32,
        /// `asset.copyright`, else the `ATTRIBUTION.txt` beside the model; empty for none.
        credit: String,
        bounds: GltfBounds,
        /// What the clips move, whose ranges are the model's last ones; empty for a still model, as an OBJ always is.
        rig_parts: Vec<RigPart>,
        rig_vertices: Vec<RigVertex>,
        rig_deltas: Vec<RigDelta>,
        clips: Vec<AnimationClip>,
        /// At the file's pose; a parse is shared, so each uploaded model plays its own `another`.
        animator: Box<SceneAnimator>,
        /// What hides the sky from places in the scene.
        occluders: Box<SkyOccluders>,
        /// Hierarchies over the ranges that stand still and over those a clip moves, the latter at the file's pose; both
        /// empty without `GltfLoadOptions::trace_bvh`.
        still_mesh: Box<TraceMesh>,
        moving_mesh: Box<TraceMesh>,
        /// What a click on the picture meets.
        picker: Box<ScenePicker>,
        /// `emitters.slang`'s cells of the glowing triangles, four words each: a head for each range that glows, then
        /// its triangles, counted from the range's first.
        emitter_cells: Vec<u32>,
        /// One per range.
        range_emitters: Vec<RangeEmitters>,
        /// What an editor may change of the materials and the lights.
        editable: Box<EditableScene>,
    }

    /// What a mesh range sends out in its own space, and where its head lies in `GltfModel::emitter_cells`.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct RangeEmitters {
        head: u32,
        /// 0 for a range without cells.
        light: f32,
    }

    /// What a ray met first, if it `hit` anything.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct Pick {
        hit: bool,
        /// An index into `GltfModel::mesh_ranges`.
        part: u32,
        /// Which of the range's instances, 0 without any.
        instance: u32,
        /// Where the handles that move the model sit, in its own space.
        pivot: [f32; 3],
    }

    /// What a bake of the sky visibility has come to.
    #[derive(Debug, Default, PartialEq)]
    struct SkyVisibilityBaked {
        /// False while it runs; true once, with the grid, and from then on without one.
        done: bool,
        /// The 3D texture's, 0 for a scene in which nothing still hides the sky.
        width: u32,
        height: u32,
        depth: u32,
        /// Its RGBA8 snorm texels, x running fastest and z slowest.
        texels: Vec<i8>,
    }

    /// The block formats the engine's device samples, by family, and its longest image side, 0 for no limit.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct GltfBlockSupport {
        bc: bool,
        etc2: bool,
        astc: bool,
        max_side: u32,
    }

    /// How the loader builds geometry; each field's zero is its default, so `GltfLoadOptions{}` is `load_gltf_flat`'s.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct GltfLoadOptions {
        /// MikkTSpace tangents where the file has none, the basis DCC tools bake against; false keeps Lengyel's.
        mikktspace_tangents: bool,
        /// Where a KTX2 may arrive as blocks: Basis transcoded to BC7, else ETC2, else ASTC 4x4, BCn as stored; none
        /// keeps every texture RGBA8.
        blocks: GltfBlockSupport,
        /// Stores a still mesh that several nodes or `EXT_mesh_gpu_instancing` place once, with its places in
        /// `GltfModel::instances`; false bakes every copy into the vertices.
        share_meshes: bool,
        /// Builds what a compute pass traces on a device without ray tracing. It needs every copy baked, so
        /// `share_meshes` does nothing beside it.
        trace_bvh: bool,
        /// Builds the levels of detail of every mesh that stands still, which takes seconds for a million triangles.
        level_chains: bool,
    }

    /// `LoadStage`, where a load is.
    #[derive(Debug)]
    #[repr(u8)]
    enum LoadStage {
        Fetching = 0,
        Parsing = 1,
        Uploading = 2,
    }

    extern "C++" {
        include!("oxidant_bridge/edits.h");
        #[namespace = "kataglyphis::oxidant::edits"]
        type EditableScene = crate::edits::EditableScene;
    }

    extern "Rust" {
        type SceneAnimator;

        /// A copy to pose on its own.
        fn another(self: &SceneAnimator) -> Box<SceneAnimator>;
        /// Poses the parts and lights `time_s` seconds into clip `clip`; past the last clip, as the file has them.
        fn pose(self: &mut SceneAnimator, clip: usize, time_s: f32) -> PoseChange;
        /// How many matrices every pose has.
        fn matrix_count(self: &SceneAnimator) -> usize;
        /// The most weights a pose can have.
        fn weight_capacity(self: &SceneAnimator) -> usize;
        /// Writes the pose's matrices, twelve floats each: their top three rows, row by row. False, with `rows_out`
        /// untouched, before the first pose or when it is too short.
        fn write_matrices(self: &SceneAnimator, rows_out: &mut [f32]) -> bool;
        /// Writes the pose's morph weights, part by part. False, with `weights_out` untouched, when it is too short.
        fn write_weights(self: &SceneAnimator, weights_out: &mut [PoseWeight]) -> bool;
        /// Each part at the pose, in `GltfModel::rig_parts`' order; empty before the first one.
        fn part_poses(self: &SceneAnimator) -> Vec<PartPose>;
        /// `GltfModel::lights` where the pose has them.
        fn posed_lights(self: &SceneAnimator) -> Vec<GltfLight>;

        type SkyOccluders;
        type SkyVisibilityBake;

        /// Starts the bake on a thread of its own; dropped, it ends.
        fn bake_sky_visibility(self: &SkyOccluders) -> Box<SkyVisibilityBake>;
        fn poll(self: &mut SkyVisibilityBake) -> SkyVisibilityBaked;
        /// `sky_visibility.slang`'s `SkyVisibilityGrid`, row by row, for the model that the column-major `root` places;
        /// all zero before the grid is baked.
        fn grid_rows(self: &SkyVisibilityBake, root: &[f32; 16]) -> [f32; 16];

        type TraceMesh;

        /// `bvh_walk.slang`'s nodes, 32 bytes each and the root first; empty for a mesh without triangles.
        fn node_bytes(self: &TraceMesh) -> &[u8];
        /// The triangles in leaf order, `kataglyphis_assets::trace_bvh::TraceTriangle`'s 48 bytes each.
        fn triangle_bytes(self: &TraceMesh) -> &[u8];
        /// The model's mesh range that the triangles' range 0 is.
        fn first_range(self: &TraceMesh) -> usize;
        /// The box of every triangle where they are now; `valid` false without one.
        fn traced_bounds(self: &TraceMesh) -> GltfBounds;
        /// A copy to move on its own.
        fn another_mesh(self: &TraceMesh) -> Box<TraceMesh>;
        /// Moves the triangles to `animator`'s pose and refits the nodes; without a pose yet, nothing.
        fn follow_pose(self: &mut TraceMesh, animator: &SceneAnimator);

        type ScenePicker;

        /// The nearest surface a ray meets in the model that the column-major `root` places and `animator` posed.
        fn pick(
            self: &ScenePicker,
            origin: &[f32; 3],
            toward: &[f32; 3],
            root: &[f32; 16],
            animator: &SceneAnimator,
        ) -> Pick;
        /// The eight corners in the world of the box around what `pick` met, x turning fastest; empty without a hit.
        fn box_corners(
            self: &ScenePicker,
            pick: &Pick,
            root: &[f32; 16],
            animator: &SceneAnimator,
        ) -> Vec<f32>;
        /// Which of its places in the model the mesh `pick` met is drawn at; the identity for a range drawn once.
        fn place_of(self: &ScenePicker, pick: &Pick) -> GltfInstance;

        /// Parses the .gltf, .glb or .obj at the UTF-8 `path` with OxidANT's loaders, flattened for the engine.
        fn load_gltf_flat(path: &[u8]) -> GltfModel;
        /// `load_gltf_flat` with `options`, which the engine reads once at its start; the loader reads no environment.
        fn load_gltf_flat_with(path: &[u8], options: &GltfLoadOptions) -> GltfModel;
        /// The credit a library row shows before a load: a glTF's `asset.copyright`, else the `ATTRIBUTION.txt`
        /// beside the model at the UTF-8 `path`; empty for none.
        fn model_credit(path: &[u8]) -> String;
        /// Where the camera starts on a loaded scene: framed only at its own camera, or at its bounds when `fixed`
        /// would need a far plane past 50 000 near planes; otherwise `fixed`, unframed.
        fn frame_scene(
            cameras: &[GltfCamera],
            active_camera: i32,
            bounds: &GltfBounds,
            fixed: &CameraPose,
        ) -> SceneFraming;
        /// The status bar's line for a load in flight of the UTF-8 `name`; a negative or NaN `fraction` counts nothing.
        fn load_progress_text(name: &[u8], stage: LoadStage, fraction: f32) -> String;
        /// The error notice a failed load of the UTF-8 `name` leaves, with the UTF-8 `error`.
        fn load_failed_text(name: &[u8], error: &[u8]) -> String;
    }
}

/// Never unwinds into C++: an error or a panic becomes `ok == false` with the reason.
pub fn load_gltf_flat(path: &[u8]) -> ffi::GltfModel {
    guarded(
        || model(load(path, &LoadOptions::default()), false),
        loader_panicked,
    )
}

pub fn load_gltf_flat_with(path: &[u8], options: &ffi::GltfLoadOptions) -> ffi::GltfModel {
    guarded(
        || model(load(path, &load_options(options)), options.trace_bvh),
        loader_panicked,
    )
}

pub fn model_credit(path: &[u8]) -> String {
    guarded(
        || {
            std::str::from_utf8(path)
                .ok()
                .and_then(|path| file_credit(std::path::Path::new(path)))
                .unwrap_or_default()
        },
        nothing,
    )
}

/// `kataglyphis_assets`' animator, held by a C++ model between frames.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SceneAnimator(RigAnimator);

impl SceneAnimator {
    pub fn another(&self) -> Box<SceneAnimator> {
        guarded(|| Box::new(self.clone()), nothing)
    }

    pub fn pose(&mut self, clip: usize, time_s: f32) -> ffi::PoseChange {
        guarded(
            || {
                let change = self.0.pose(clip, f64::from(time_s));
                ffi::PoseChange {
                    parts: change.parts,
                    lights: change.lights,
                }
            },
            nothing,
        )
    }

    pub fn matrix_count(&self) -> usize {
        guarded(|| self.0.matrix_count(), nothing)
    }

    pub fn weight_capacity(&self) -> usize {
        guarded(|| self.0.weight_capacity(), nothing)
    }

    pub fn write_matrices(&self, rows_out: &mut [f32]) -> bool {
        guarded(
            || {
                let rows = self.0.matrices().as_flattened();
                !rows.is_empty() && write_front(rows_out, rows.iter().copied())
            },
            nothing,
        )
    }

    pub fn write_weights(&self, weights_out: &mut [ffi::PoseWeight]) -> bool {
        guarded(
            || write_front(weights_out, self.0.weights().iter().map(pose_weight)),
            nothing,
        )
    }

    pub fn part_poses(&self) -> Vec<ffi::PartPose> {
        guarded(|| self.0.poses().iter().map(part_pose).collect(), nothing)
    }

    pub fn posed_lights(&self) -> Vec<ffi::GltfLight> {
        guarded(|| self.0.lights().map(light).collect(), nothing)
    }
}

/// `values` into the front of `out`; false, with `out` untouched, when they do not fit.
fn write_front<T>(out: &mut [T], values: impl ExactSizeIterator<Item = T>) -> bool {
    let Some(front) = out.get_mut(..values.len()) else {
        return false;
    };
    for (slot, value) in front.iter_mut().zip(values) {
        *slot = value;
    }
    true
}

fn load_options(options: &ffi::GltfLoadOptions) -> LoadOptions {
    let blocks = &options.blocks;
    LoadOptions {
        mikktspace_tangents: options.mikktspace_tangents,
        blocks: BlockSupport {
            bc: blocks.bc,
            etc2: blocks.etc2,
            astc: blocks.astc,
            max_side: blocks.max_side,
        },
        share_meshes: options.share_meshes && !options.trace_bvh,
        level_chains: options.level_chains,
    }
}

fn load(path: &[u8], options: &LoadOptions) -> Result<FlatModel, String> {
    let path = std::str::from_utf8(path).map_err(|_| "the path is not UTF-8".to_owned())?;
    let loaded = if is_obj_path(std::path::Path::new(path)) {
        load_obj_flat(path, options)
    } else {
        load_flat(path, options)
    };
    loaded.map_err(|err| format!("{err:#}"))
}

fn model(loaded: Result<FlatModel, String>, trace_bvh: bool) -> ffi::GltfModel {
    match loaded {
        Ok(model) => {
            let traced = if trace_bvh {
                [
                    trace_bvh::TraceMesh::still(&model),
                    trace_bvh::TraceMesh::moving(&model),
                ]
            } else {
                Default::default()
            };
            to_ffi(model, traced, true, String::new())
        }
        Err(error) => failed(error),
    }
}

fn loader_panicked(reason: String) -> ffi::GltfModel {
    failed(format!("the glTF loader panicked: {reason}"))
}

fn failed(error: String) -> ffi::GltfModel {
    to_ffi(FlatModel::default(), Default::default(), false, error)
}

/// A parsed model's triangles for clicks, which every upload of it shares.
#[derive(Debug, PartialEq)]
pub struct ScenePicker(FlatPicker);

impl ScenePicker {
    pub fn pick(
        &self,
        origin: &[f32; 3],
        toward: &[f32; 3],
        root: &[f32; 16],
        animator: &SceneAnimator,
    ) -> ffi::Pick {
        guarded(
            || {
                let ray = Ray {
                    origin: (*origin).into(),
                    toward: (*toward).into(),
                };
                let root = Mat4::from_cols_array(root);
                let picked = self.0.nearest(&ray, root, &animator.0);
                let pick = picked.and_then(|picked| {
                    let corners = self.0.corners(picked, root, &animator.0)?;
                    Some(ffi::Pick {
                        hit: true,
                        part: picked.part as u32,
                        instance: picked.instance as u32,
                        pivot: PickedPart::pivot_of(&corners, root).into(),
                    })
                });
                pick.unwrap_or_default()
            },
            nothing,
        )
    }

    pub fn box_corners(
        &self,
        pick: &ffi::Pick,
        root: &[f32; 16],
        animator: &SceneAnimator,
    ) -> Vec<f32> {
        guarded(
            || {
                let picked = Picked {
                    part: pick.part as usize,
                    instance: pick.instance as usize,
                    distance: 0.0,
                };
                let root = Mat4::from_cols_array(root);
                let corners = pick
                    .hit
                    .then(|| self.0.corners(picked, root, &animator.0))
                    .flatten();
                corners.map_or_else(Vec::new, |corners| {
                    corners.iter().flat_map(Vec3::to_array).collect()
                })
            },
            nothing,
        )
    }

    pub fn place_of(&self, pick: &ffi::Pick) -> ffi::GltfInstance {
        guarded(
            || instance(&self.0.place(pick.part as usize, pick.instance as usize)),
            |_| UNMOVED,
        )
    }
}

/// What hides the sky in a parsed model, which every upload of it may bake.
#[derive(Debug, PartialEq)]
pub struct SkyOccluders(Arc<sky_visibility::SkyOccluders>);

impl SkyOccluders {
    pub fn bake_sky_visibility(&self) -> Box<SkyVisibilityBake> {
        guarded(
            || {
                let occluders = Arc::clone(&self.0);
                let quality = SkyVisibilityQuality::default();
                Box::new(SkyVisibilityBake {
                    job: Some(SkyVisibilityJob::start(
                        move || Arc::unwrap_or_clone(occluders),
                        quality,
                    )),
                    place: None,
                })
            },
            nothing,
        )
    }
}

/// A bake the engine polls, then where its grid lies; the default is one that ended without a grid.
#[derive(Default)]
pub struct SkyVisibilityBake {
    job: Option<SkyVisibilityJob>,
    place: Option<SkyVisibilityPlace>,
}

impl SkyVisibilityBake {
    pub fn poll(&mut self) -> ffi::SkyVisibilityBaked {
        guarded(|| self.take(), nothing)
    }

    fn take(&mut self) -> ffi::SkyVisibilityBaked {
        let baked = match &mut self.job {
            Some(job) => match job.poll() {
                None => return ffi::SkyVisibilityBaked::default(),
                Some(baked) => baked,
            },
            None => None,
        };
        self.job = None;
        let done = ffi::SkyVisibilityBaked {
            done: true,
            ..ffi::SkyVisibilityBaked::default()
        };
        let Some(baked) = baked else {
            return done;
        };
        self.place = Some(baked.place());
        let [width, height, depth] = baked.size;
        ffi::SkyVisibilityBaked {
            width,
            height,
            depth: depth * PARTS,
            texels: baked.texels.into_flattened(),
            ..done
        }
    }

    pub fn grid_rows(&self, root: &[f32; 16]) -> [f32; 16] {
        guarded(
            || {
                let rows = self
                    .place
                    .map(|place| place.rows(Mat4::from_cols_array(root)));
                let mut flat = [0.0; 16];
                flat.copy_from_slice(rows.unwrap_or_default().as_flattened());
                flat
            },
            nothing,
        )
    }
}

/// Some of a model's triangles as a compute pass traces them, held by the C++ model where a clip moves them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TraceMesh(trace_bvh::TraceMesh);

impl TraceMesh {
    pub fn node_bytes(&self) -> &[u8] {
        guarded(|| bytemuck::cast_slice(self.0.nodes()), nothing)
    }

    pub fn triangle_bytes(&self) -> &[u8] {
        guarded(|| bytemuck::cast_slice(self.0.triangles()), nothing)
    }

    pub fn first_range(&self) -> usize {
        guarded(|| self.0.first_range(), nothing)
    }

    pub fn traced_bounds(&self) -> ffi::GltfBounds {
        guarded(
            || {
                let found = self.0.bounds();
                let bounds = found.unwrap_or(Aabb {
                    min: Vec3A::ZERO,
                    max: Vec3A::ZERO,
                });
                ffi::GltfBounds {
                    valid: found.is_some(),
                    min: bounds.min.to_array(),
                    max: bounds.max.to_array(),
                }
            },
            nothing,
        )
    }

    pub fn another_mesh(&self) -> Box<TraceMesh> {
        guarded(|| Box::new(self.clone()), nothing)
    }

    pub fn follow_pose(&mut self, animator: &SceneAnimator) {
        guarded(|| self.0.pose(&animator.0), nothing);
    }
}

// Each map keeps its element's size, so collect reuses the allocation instead of copying the arrays again.
fn to_ffi(
    model: FlatModel,
    [still, moving]: [trace_bvh::TraceMesh; 2],
    ok: bool,
    error: String,
) -> ffi::GltfModel {
    let bounds = bounds(&model);
    let occluders = sky_visibility::SkyOccluders::of_flat(&model);
    let picker = FlatPicker::new(&model);
    let emitters = glowing::of_flat(&model);
    ffi::GltfModel {
        ok,
        error,
        vertices: model.vertices.into_iter().map(vertex).collect(),
        indices: model.indices,
        material_index: model.material_index,
        materials: model.materials.into_iter().map(material).collect(),
        textures: model.textures.into_iter().map(texture).collect(),
        mesh_ranges: model.ranges.into_iter().map(range).collect(),
        instances: model.instances.iter().map(instance).collect(),
        levels: model.levels.levels.into_iter().map(level).collect(),
        level_vertices: model.levels.vertices.into_iter().map(vertex).collect(),
        level_indices: model.levels.indices,
        level_material_index: model.levels.material_index,
        lights: model.lights.into_iter().map(light).collect(),
        has_sun: model.sun.is_some(),
        sun: model.sun.map_or_else(no_light, light),
        bounds,
        cameras: model.cameras.into_iter().map(camera).collect(),
        active_camera: model
            .active_camera
            .and_then(|index| i32::try_from(index).ok())
            .unwrap_or(-1),
        credit: model.credit.unwrap_or_default(),
        clips: clips(&model.rig.animator),
        rig_parts: model.rig.parts.into_iter().map(rig_part).collect(),
        rig_vertices: model.rig.vertices.into_iter().map(rig_vertex).collect(),
        rig_deltas: model.rig.deltas.into_iter().map(rig_delta).collect(),
        animator: Box::new(SceneAnimator(model.rig.animator)),
        occluders: Box::new(SkyOccluders(Arc::new(occluders))),
        still_mesh: Box::new(TraceMesh(still)),
        moving_mesh: Box::new(TraceMesh(moving)),
        picker: Box::new(ScenePicker(picker)),
        emitter_cells: emitters.cells.iter().flat_map(|c| c.words()).collect(),
        range_emitters: emitters.meshes.into_iter().map(range_emitters).collect(),
        editable: Box::new(EditableScene(model.editable)),
    }
}

fn range_emitters(mesh: MeshEmitters) -> ffi::RangeEmitters {
    ffi::RangeEmitters {
        head: mesh.head,
        light: mesh.light,
    }
}

fn clips(animator: &RigAnimator) -> Vec<ffi::AnimationClip> {
    animator
        .clips()
        .map(|(name, duration_s)| ffi::AnimationClip {
            name: name.to_owned(),
            duration_s,
        })
        .collect()
}

fn camera(c: FlatCamera) -> ffi::GltfCamera {
    ffi::GltfCamera {
        name: c.name,
        eye: c.eye,
        forward: c.forward,
        yfov_rad: c.yfov_rad.unwrap_or(0.0),
    }
}

/// The most vertices a load moves to their places to find a model's box; the ranges past it place their own box.
const MAX_PLACED_VERTICES: usize = 1 << 26;

/// The box of every vertex wherever it is drawn, so a shared mesh frames the camera as its copies do.
fn bounds(model: &FlatModel) -> ffi::GltfBounds {
    const NOWHERE: (Vec3, Vec3) = (Vec3::INFINITY, Vec3::NEG_INFINITY);
    let holding = |(min, max): (Vec3, Vec3), p: Vec3| (min.min(p), max.max(p));
    let mut left = MAX_PLACED_VERTICES;
    let (mut min, mut max) = NOWHERE;
    for range in &model.ranges {
        let places = &model.instances[range.first_instance..][..range.instance_count];
        let vertices = &model.vertices[range.vertex_base..][..range.vertex_count];
        let points = vertices.iter().map(|v| Vec3::from(v.position));
        let placed = vertices.len().saturating_mul(places.len());
        if places.is_empty() {
            (min, max) = points.fold((min, max), holding);
        } else if placed <= left {
            left -= placed;
            (min, max) = points
                .flat_map(|p| places.iter().map(move |at| at.transform_point3(p)))
                .fold((min, max), holding);
        } else if !vertices.is_empty() {
            let (low, high) = instanced_bounds(points.fold(NOWHERE, holding), places);
            (min, max) = (min.min(low), max.max(high));
        }
    }
    ffi::GltfBounds {
        valid: !model.vertices.is_empty() && min.is_finite() && max.is_finite(),
        min: min.to_array(),
        max: max.to_array(),
    }
}

/// Never unwinds into C++: a panic keeps the fixed pose.
pub fn frame_scene(
    cameras: &[ffi::GltfCamera],
    active_camera: i32,
    bounds: &ffi::GltfBounds,
    fixed: &ffi::CameraPose,
) -> ffi::SceneFraming {
    guarded(
        || framing(cameras, active_camera, bounds, fixed),
        kept_on_panic(fixed),
    )
}

pub fn load_progress_text(name: &[u8], stage: ffi::LoadStage, fraction: f32) -> String {
    guarded(
        || {
            let stage = match stage {
                ffi::LoadStage::Fetching => LoadStage::Fetching,
                ffi::LoadStage::Uploading => LoadStage::Uploading,
                _ => LoadStage::Parsing,
            };
            let counted = (fraction >= 0.0).then_some(fraction);
            load_notice::progress_text(&String::from_utf8_lossy(name), stage, counted)
        },
        nothing,
    )
}

pub fn load_failed_text(name: &[u8], error: &[u8]) -> String {
    guarded(
        || {
            load_notice::failed_text(
                &String::from_utf8_lossy(name),
                &String::from_utf8_lossy(error),
            )
        },
        nothing,
    )
}

/// `frame_scene`'s panic fallback, named so a test can make it run.
fn kept_on_panic(fixed: &ffi::CameraPose) -> impl FnOnce(String) -> ffi::SceneFraming + '_ {
    |_| unframed(fixed)
}

fn framing(
    cameras: &[ffi::GltfCamera],
    active_camera: i32,
    bounds: &ffi::GltfBounds,
    fixed: &ffi::CameraPose,
) -> ffi::SceneFraming {
    let scene: Vec<SceneCamera> = cameras
        .iter()
        .map(|c| SceneCamera {
            eye: Vec3::from(c.eye),
            forward: Vec3::from(c.forward),
            yfov_rad: (c.yfov_rad > 0.0).then_some(c.yfov_rad),
        })
        .collect();
    let active = usize::try_from(active_camera)
        .ok()
        .and_then(|index| Some((index, cameras.get(index)?.name.clone())));
    let box_ = bounds
        .valid
        .then(|| (Vec3::from(bounds.min), Vec3::from(bounds.max)));
    match frame_for_cpp(&scene, active, box_, &cpp_pose(fixed)) {
        Some((pose, source)) => ffi::SceneFraming {
            framed: true,
            source: source_number(source),
            pose: ffi_pose(&pose),
        },
        None => unframed(fixed),
    }
}

fn source_number(source: FramingSource) -> u8 {
    match source {
        FramingSource::Unchanged => 0,
        FramingSource::ActiveCamera(_) => 1,
        FramingSource::FirstCamera => 2,
        FramingSource::Bounds => 3,
    }
}

fn unframed(fixed: &ffi::CameraPose) -> ffi::SceneFraming {
    ffi::SceneFraming {
        framed: false,
        source: 0,
        pose: *fixed,
    }
}

fn cpp_pose(p: &ffi::CameraPose) -> CppPose {
    CppPose {
        eye: Vec3::from(p.eye),
        yaw_deg: p.yaw_deg,
        pitch_deg: p.pitch_deg,
        fov_y_deg: p.fov_y_deg,
        near: p.near_plane,
        far: p.far_plane,
        fly_speed: p.fly_speed,
        shadow_distance: p.shadow_distance,
    }
}

fn ffi_pose(p: &CppPose) -> ffi::CameraPose {
    ffi::CameraPose {
        eye: p.eye.to_array(),
        yaw_deg: p.yaw_deg,
        pitch_deg: p.pitch_deg,
        fov_y_deg: p.fov_y_deg,
        near_plane: p.near,
        far_plane: p.far,
        fly_speed: p.fly_speed,
        shadow_distance: p.shadow_distance,
    }
}

fn vertex(v: FlatVertex) -> ffi::GltfVertex {
    ffi::GltfVertex {
        position: v.position,
        normal: v.normal,
        color: v.color,
        uv0: v.uv0,
        tangent: v.tangent,
        uv1: v.uv1,
    }
}

fn material(m: FlatMaterial) -> ffi::GltfMaterial {
    ffi::GltfMaterial {
        diffuse: m.diffuse,
        dissolve: m.dissolve,
        emission: m.emission,
        metallic: m.metallic,
        roughness: m.roughness,
        dielectric: m.dielectric,
        lobes: m.lobes,
        sheen: m.sheen,
        glass: m.glass,
        absorption: m.absorption,
        film: m.film,
        alpha_cutoff: m.alpha_cutoff,
        normal_scale: m.normal_scale,
        base_uv_row0: m.base_uv[0],
        base_uv_row1: m.base_uv[1],
        metallic_roughness_uv_row0: m.metallic_roughness_uv[0],
        metallic_roughness_uv_row1: m.metallic_roughness_uv[1],
        normal_uv_row0: m.normal_uv[0],
        normal_uv_row1: m.normal_uv[1],
        emissive_uv_row0: m.emissive_uv[0],
        emissive_uv_row1: m.emissive_uv[1],
        occlusion_uv_row0: m.occlusion_uv[0],
        occlusion_uv_row1: m.occlusion_uv[1],
        occlusion_strength: m.occlusion_strength,
        base_texture: m.base_texture,
        metallic_roughness_texture: m.metallic_roughness_texture,
        normal_texture: m.normal_texture,
        emissive_texture: m.emissive_texture,
        occlusion_texture: m.occlusion_texture,
        alpha_texture: m.alpha_texture,
        uv1_slot_mask: m.uv1_slot_mask,
        unlit: m.unlit,
        alpha_mode: alpha_mode(m.alpha_mode),
        double_sided: m.double_sided,
    }
}

fn alpha_mode(mode: AlphaMode) -> u32 {
    match mode {
        AlphaMode::Opaque => ALPHA_OPAQUE,
        AlphaMode::Mask(_) => ALPHA_MASK,
        AlphaMode::Blend => ALPHA_BLEND,
    }
}

fn wrap(mode: CpuWrap) -> u8 {
    match mode {
        CpuWrap::Repeat => 0,
        CpuWrap::MirroredRepeat => 1,
        CpuWrap::ClampToEdge => 2,
    }
}

fn sampler(s: CpuSampler) -> ffi::GltfSampler {
    ffi::GltfSampler {
        mag_nearest: s.mag_nearest,
        min_nearest: s.min_nearest,
        mip_nearest: s.mip_nearest,
        mipmaps: s.mipmaps,
        wrap_u: wrap(s.wrap_u),
        wrap_v: wrap(s.wrap_v),
    }
}

fn texture_format(format: ChainFormat) -> ffi::GltfTextureFormat {
    use ffi::GltfTextureFormat as Tag;
    use CompressedFormat as F;
    match format {
        ChainFormat::Rgba8 => Tag::Rgba8,
        ChainFormat::Blocks(F::Bc1RgbaUnorm) => Tag::Bc1,
        ChainFormat::Blocks(F::Bc3RgbaUnorm) => Tag::Bc3,
        ChainFormat::Blocks(F::Bc5RgUnorm) => Tag::Bc5,
        ChainFormat::Blocks(F::Bc7RgbaUnorm) => Tag::Bc7,
        ChainFormat::Blocks(F::Etc2Rgba8Unorm) => Tag::Etc2Rgba8,
        ChainFormat::Blocks(F::Astc(AstcBlock::B4x4)) => Tag::Astc4x4,
        // `BlockSupport::samples` admits none of these, so a flat load never hands them to the bridge.
        ChainFormat::Blocks(F::Etc2Rgb8Unorm | F::Etc2Rgb8A1Unorm | F::Astc(_)) => {
            unreachable!(
                "the bridge has no tag for a format the flat load does not upload as blocks"
            )
        }
    }
}

fn texture(t: FlatTexture) -> ffi::GltfTexture {
    ffi::GltfTexture {
        width: t.chain.width,
        height: t.chain.height,
        level_count: t.chain.level_count,
        format: texture_format(t.chain.format),
        data: t.chain.bytes,
        encoded: t.encoded,
        sampler: sampler(t.sampler),
        srgb: t.srgb,
    }
}

fn range(r: FlatRange) -> ffi::GltfMeshRange {
    ffi::GltfMeshRange {
        vertex_base: r.vertex_base,
        vertex_count: r.vertex_count,
        index_start: r.index_start,
        index_count: r.index_count,
        tri_start: r.tri_start,
        tri_count: r.tri_count,
        double_sided: r.double_sided,
        alpha_blended: r.alpha_blended,
        first_instance: r.first_instance,
        instance_count: r.instance_count,
        first_level: r.first_level,
        level_count: r.level_count,
    }
}

fn level(l: FlatLevel) -> ffi::GltfMeshLevel {
    ffi::GltfMeshLevel {
        vertex_base: l.vertex_base,
        vertex_count: l.vertex_count,
        index_start: l.index_start,
        index_count: l.index_count,
        tri_start: l.tri_start,
        tri_count: l.tri_count,
        error: l.error,
    }
}

/// The identity's rows.
const UNMOVED: ffi::GltfInstance = ffi::GltfInstance {
    rows: [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0],
};

fn instance(world: &Mat4) -> ffi::GltfInstance {
    let rows = world.transpose().to_cols_array();
    ffi::GltfInstance {
        rows: std::array::from_fn(|i| rows[i]),
    }
}

fn rig_part(p: rig::RigPart) -> ffi::RigPart {
    ffi::RigPart {
        range: p.range,
        first_vertex: p.first_vertex,
        first_delta: p.first_delta,
        target_count: p.target_count,
        first_matrix: p.first_matrix,
    }
}

fn rig_vertex(v: rig::RigVertex) -> ffi::RigVertex {
    ffi::RigVertex {
        position: v.position,
        normal: v.normal,
        tangent: v.tangent,
        joints: v.joints,
        weights: v.weights,
    }
}

fn rig_delta(d: rig::RigDelta) -> ffi::RigDelta {
    ffi::RigDelta {
        position: d.position,
        normal: d.normal,
        tangent: d.tangent,
    }
}

fn pose_weight(w: &rig::PoseWeight) -> ffi::PoseWeight {
    ffi::PoseWeight {
        target: w.target,
        weight: w.weight,
    }
}

fn part_pose(p: &rig::PartPose) -> ffi::PartPose {
    ffi::PartPose {
        min: p.min,
        max: p.max,
        winding: p.winding as u32,
        first_weight: p.first_weight,
        weight_count: p.weight_count,
    }
}

fn light(l: FlatLight) -> ffi::GltfLight {
    ffi::GltfLight {
        kind: l.kind,
        color: l.color,
        intensity: l.intensity,
        range: l.range,
        position: l.position,
        direction: l.direction,
        cos_inner: l.cos_inner,
        cos_outer: l.cos_outer,
    }
}

fn no_light() -> ffi::GltfLight {
    ffi::GltfLight {
        kind: 0,
        color: [0.0; 3],
        intensity: 0.0,
        range: 0.0,
        position: [0.0; 3],
        direction: [0.0; 3],
        cos_inner: 0.0,
        cos_outer: 0.0,
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;
    use crate::diagnostics::{ffi::LogLevel, take_log_records};

    #[test]
    fn each_source_of_a_start_view_has_its_number() {
        let named = FramingSource::ActiveCamera("Camera".to_owned());
        let sources = [
            FramingSource::Unchanged,
            named,
            FramingSource::FirstCamera,
            FramingSource::Bounds,
        ];
        assert_eq!(sources.map(source_number), [0, 1, 2, 3]);
    }

    #[test]
    fn a_bake_that_could_not_start_is_done_and_has_no_grid() {
        let baked = nothing::<Box<SkyVisibilityBake>>(String::new()).poll();
        assert!(baked.done && baked.texels.is_empty());
    }

    #[test]
    fn the_load_lines_are_render_cores() {
        assert_eq!(
            load_progress_text(b"card", ffi::LoadStage::Parsing, -1.0),
            "Loading card  \u{b7}  parsing"
        );
        assert_eq!(
            load_progress_text(b"Colosseum", ffi::LoadStage::Fetching, 0.424),
            load_notice::progress_text("Colosseum", LoadStage::Fetching, Some(0.424))
        );
        assert_eq!(
            load_progress_text(b"Colosseum", ffi::LoadStage::Fetching, f32::NAN),
            "Loading Colosseum  \u{b7}  downloading",
            "an uncounted fetch"
        );
        assert_eq!(
            load_progress_text(b"card", ffi::LoadStage::Uploading, 0.0),
            "Loading card  \u{b7}  uploading"
        );
        assert_eq!(
            load_failed_text(b"broken", b"EOF while parsing"),
            "Could not load broken: EOF while parsing"
        );
        assert_eq!(
            load_failed_text(b"card\xff", b"x"),
            "Could not load card\u{fffd}: x",
            "a name that is no UTF-8 still reads"
        );
    }

    #[test]
    fn each_alpha_mode_crosses_as_alpha_mode_slangs_code() {
        assert_eq!(alpha_mode(AlphaMode::Opaque), ALPHA_OPAQUE);
        assert_eq!(alpha_mode(AlphaMode::Mask(0.25)), ALPHA_MASK);
        assert_eq!(alpha_mode(AlphaMode::Blend), ALPHA_BLEND);
    }

    fn asset(name: &str) -> Vec<u8> {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../assets/tests/assets")
            .join(name);
        bytes(&path)
    }

    fn bytes(path: &Path) -> Vec<u8> {
        path.to_str().expect("a UTF-8 path").as_bytes().to_vec()
    }

    /// The bytes a texture's packed chain holds: each level halves down to 1x1, four bytes a texel or whole blocks.
    fn chain_bytes(texture: &ffi::GltfTexture) -> usize {
        let block_bytes = match texture.format {
            ffi::GltfTextureFormat::Rgba8 => 0,
            ffi::GltfTextureFormat::Bc1 => 8,
            _ => 16,
        };
        (0..texture.level_count)
            .map(|level| {
                let side = |s: u32| (s >> level).max(1) as usize;
                let (w, h) = (side(texture.width), side(texture.height));
                if block_bytes == 0 {
                    w * h * 4
                } else {
                    w.div_ceil(4) * h.div_ceil(4) * block_bytes
                }
            })
            .sum()
    }

    /// One triangle under node 0, then `nodes`, `scenes` and a top-level `extra`, written to `dir`.
    fn triangle(dir: &Path, nodes: &str, scenes: &str, extra: &str) -> Vec<u8> {
        let json = format!(
            r#"{{"asset":{{"version":"2.0"}},{scenes}"nodes":[{{"mesh":0}}{nodes}],
            "meshes":[{{"primitives":[{{"attributes":{{"POSITION":0}}}}]}}],
            "accessors":[{{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3","min":[0,0,0],"max":[1,1,0]}}],
            "bufferViews":[{{"buffer":0,"byteLength":36}}],
            "buffers":[{{"byteLength":36,"uri":"data:application/octet-stream;base64,AAAAAAAAAAAAAAAAAACAPwAAAAAAAAAAAAAAAAAAgD8AAAAA"}}]{extra}}}"#
        );
        let path = dir.join("triangle.gltf");
        std::fs::write(&path, json).unwrap();
        bytes(&path)
    }

    #[test]
    fn a_textured_cube_crosses_the_bridge_with_every_array_filled() {
        let model = load_gltf_flat(&asset("cube_textured.gltf"));
        assert!(model.ok, "{}", model.error);
        assert!(model.error.is_empty());
        assert_eq!(model.indices.len() % 3, 0);
        assert_eq!(model.material_index.len(), model.indices.len() / 3);
        assert!(!model.vertices.is_empty() && !model.mesh_ranges.is_empty());
        assert_eq!(model.textures.len(), 1, "one base-colour image");
        let texture = &model.textures[0];
        assert!(texture.encoded.is_empty(), "decoded here, not by stb");
        assert_eq!(
            texture.level_count,
            32 - texture.width.max(texture.height).leading_zeros()
        );
        assert_eq!(texture.data.len(), chain_bytes(texture));
        assert!(texture.srgb);
        assert_eq!(model.materials[0].base_texture, 0);
        assert_eq!(model.materials.last().unwrap().base_texture, -1);
        assert!(
            model.materials.iter().all(|m| m.alpha_texture == -1),
            "glTF has no map_d"
        );
    }

    #[test]
    fn the_occlusion_slot_crosses_with_its_strength_and_transform() {
        let dir = tempfile::tempdir().unwrap();
        let png = std::fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets/tests/assets/cube_textured.gltf"),
        )
        .unwrap();
        let start = png.find("data:image/png;base64,").unwrap();
        let uri = &png[start..start + png[start..].find('"').unwrap()];
        let extra = format!(
            r#","images":[{{"uri":"{uri}"}}],"textures":[{{"source":0}}],"extensionsUsed":["KHR_texture_transform"],
            "materials":[{{"occlusionTexture":{{"index":0,"texCoord":1,"strength":0.5,
                "extensions":{{"KHR_texture_transform":{{"offset":[0.25,0.75]}}}}}}}}]"#
        );
        let model = load_gltf_flat(&triangle(dir.path(), "", "", &extra));
        assert!(model.ok, "{}", model.error);
        let material = &model.materials[0];
        assert_eq!(material.occlusion_texture, 0);
        assert!(!model.textures[0].srgb, "occlusion is data");
        assert_eq!(material.occlusion_strength, 0.5);
        assert_eq!(
            (material.occlusion_uv_row0[2], material.occlusion_uv_row1[2]),
            (0.25, 0.75)
        );
        assert_eq!(material.uv1_slot_mask, 0b1_0000, "occlusion is bit 4");
        assert_eq!(model.materials.last().unwrap().occlusion_texture, -1);
    }

    #[test]
    fn a_materials_layers_cross_in_the_shaders_row() {
        let dir = tempfile::tempdir().unwrap();
        let extra = r#","extensionsUsed":["KHR_materials_clearcoat","KHR_materials_sheen","KHR_materials_anisotropy",
            "KHR_materials_transmission","KHR_materials_volume","KHR_materials_iridescence"],"materials":[{"extensions":{
            "KHR_materials_iridescence":{"iridescenceFactor":0.25,"iridescenceIor":1.5,"iridescenceThicknessMaximum":350},
            "KHR_materials_transmission":{"transmissionFactor":0.5},
            "KHR_materials_volume":{"thicknessFactor":0.25,"attenuationDistance":1,"attenuationColor":[1,1,0.5]},
            "KHR_materials_clearcoat":{"clearcoatFactor":0.75,"clearcoatRoughnessFactor":0.25},
            "KHR_materials_sheen":{"sheenColorFactor":[0.25,0.5,1],"sheenRoughnessFactor":0.375},
            "KHR_materials_anisotropy":{"anisotropyStrength":0.5,"anisotropyRotation":1.5}}}]"#;
        let model = load_gltf_flat(&triangle(dir.path(), "", "", extra));
        assert!(model.ok, "{}", model.error);
        assert_eq!(model.materials[0].lobes, [0.75, 0.25, 0.5, 1.5]);
        assert_eq!(model.materials[0].sheen, [0.25, 0.5, 1.0, 0.375]);
        assert_eq!(model.materials[0].glass, [0.5, 1.5, 0.25, 0.0]);
        let absorption = [0.0, 0.0, std::f32::consts::LN_2, 0.0];
        assert_eq!(model.materials[0].absorption, absorption);
        assert_eq!(model.materials[0].film, [0.25, 1.5, 350.0, 0.0]);
        let plain = load_gltf_flat(&asset("cube_basisu.gltf"));
        let rows = [plain.materials[0].lobes, plain.materials[0].sheen];
        assert_eq!(rows, [[0.0; 4]; 2], "no extension, no layers");
        assert_eq!(plain.materials[0].glass[0], 0.0);
        assert_eq!(plain.materials[0].absorption, [0.0; 4]);
        assert_eq!(plain.materials[0].film[0], 0.0);
    }

    #[test]
    fn a_basisu_only_texture_crosses_as_its_transcoded_chain() {
        let model = load_gltf_flat(&asset("cube_basisu.gltf"));
        assert!(model.ok, "{}", model.error);
        assert_eq!(model.textures.len(), 1, "the KTX2 is the slot");
        assert_eq!(model.materials[0].base_texture, 0);
        let texture = &model.textures[0];
        assert!(texture.encoded.is_empty());
        assert_eq!(
            texture.format,
            ffi::GltfTextureFormat::Rgba8,
            "no blocks asked for"
        );
        assert!(texture.level_count > 1, "the KTX2's own levels");
        assert_eq!(texture.data.len(), chain_bytes(texture));
    }

    #[test]
    fn a_webp_only_texture_crosses_as_its_rgba8_chain_even_where_blocks_are_sampled() {
        let options = ffi::GltfLoadOptions {
            blocks: ffi::GltfBlockSupport {
                bc: true,
                etc2: true,
                astc: true,
                max_side: 16384,
            },
            ..ffi::GltfLoadOptions::default()
        };
        let model = load_gltf_flat_with(&asset("cube_webp.gltf"), &options);
        assert!(model.ok, "{}", model.error);
        assert_eq!(model.textures.len(), 1, "the WebP is the slot");
        let texture = &model.textures[0];
        assert!(texture.encoded.is_empty(), "nothing is left for stb");
        assert_eq!(texture.format, ffi::GltfTextureFormat::Rgba8);
        assert_eq!(
            (texture.width, texture.height, texture.level_count),
            (32, 32, 6)
        );
        assert_eq!(texture.data.len(), chain_bytes(texture));
    }

    /// `cube_basisu.gltf`'s one texture, loaded for a device sampling `blocks`.
    fn basisu_texture(blocks: ffi::GltfBlockSupport) -> ffi::GltfTexture {
        let options = ffi::GltfLoadOptions {
            blocks,
            ..ffi::GltfLoadOptions::default()
        };
        let mut model = load_gltf_flat_with(&asset("cube_basisu.gltf"), &options);
        assert!(model.ok, "{}", model.error);
        model.textures.remove(0)
    }

    #[test]
    fn a_basisu_texture_crosses_as_the_blocks_the_device_samples() {
        use ffi::GltfTextureFormat as Tag;
        let family = |bc, etc2, astc| ffi::GltfBlockSupport {
            bc,
            etc2,
            astc,
            max_side: 0,
        };
        for (blocks, want) in [
            (family(true, true, true), Tag::Bc7),
            (family(false, true, true), Tag::Etc2Rgba8),
            (family(false, false, true), Tag::Astc4x4),
            (family(false, false, false), Tag::Rgba8),
        ] {
            let texture = basisu_texture(blocks);
            assert_eq!(texture.format, want, "{blocks:?}");
            assert_eq!(
                (texture.width, texture.height, texture.level_count),
                (32, 32, 6),
                "{blocks:?}: the KTX2's six levels"
            );
            assert_eq!(texture.data.len(), chain_bytes(&texture), "{blocks:?}");
        }
        assert_eq!(
            chain_bytes(&basisu_texture(family(true, false, false))),
            1392
        );
        // Only 1x1 to 4x4 fit a 2-texel side, and none of them is a whole block to start from.
        let tiny = basisu_texture(ffi::GltfBlockSupport {
            max_side: 2,
            ..family(true, false, false)
        });
        assert_eq!(tiny.format, Tag::Rgba8);
    }

    #[test]
    fn every_chain_format_has_its_tag() {
        use ffi::GltfTextureFormat as Tag;
        use CompressedFormat as F;
        let tags = [
            ChainFormat::Rgba8,
            ChainFormat::Blocks(F::Bc1RgbaUnorm),
            ChainFormat::Blocks(F::Bc3RgbaUnorm),
            ChainFormat::Blocks(F::Bc5RgUnorm),
            ChainFormat::Blocks(F::Bc7RgbaUnorm),
            ChainFormat::Blocks(F::Etc2Rgba8Unorm),
            ChainFormat::Blocks(F::Astc(AstcBlock::B4x4)),
        ]
        .map(|format| texture_format(format).repr);
        assert_eq!(tags, [0, 1, 2, 3, 4, 5, 6]);
        assert_eq!(Tag::Astc4x4.repr, 6);
    }

    #[test]
    fn an_obj_crosses_the_same_bridge_by_its_extension_in_any_case() {
        let dir = tempfile::tempdir().unwrap();
        let card = Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets/tests/assets/obj_mask");
        for name in ["card.mtl", "red.bmp", "half_mask.tga"] {
            std::fs::copy(card.join(name), dir.path().join(name)).unwrap();
        }
        std::fs::copy(card.join("card.obj"), dir.path().join("CARD.OBJ")).unwrap();
        let model = load_gltf_flat(&bytes(&dir.path().join("CARD.OBJ")));
        assert!(model.ok, "{}", model.error);
        let material = &model.materials[0];
        assert_eq!(material.alpha_cutoff, 0.5, "map_d cuts out");
        assert_eq!(material.alpha_mode, ALPHA_MASK, "as a MASK material");
        let mask = &model.textures[material.alpha_texture as usize];
        assert!(!mask.srgb);
        let base = &model.textures[material.base_texture as usize];
        assert!(base.encoded.is_empty(), "the BMP decodes here");
        assert_eq!((base.width, base.height, base.level_count), (8, 8, 4));
        assert_eq!(base.data.len(), chain_bytes(base));
        assert_eq!(base.data[..4], [255, 0, 0, 255], "red.bmp is red");
        let missing = load_gltf_flat(b"/no/such/model.obj");
        assert!(
            !missing.ok && missing.error.contains("model.obj"),
            "{}",
            missing.error
        );
    }

    #[test]
    fn a_rig_crosses_with_an_animator_that_fills_the_pose_pass_buffers() {
        let model = load_gltf_flat(&asset("moving_parts.gltf"));
        assert!(model.ok, "{}", model.error);
        let clips: Vec<(&str, f32)> = model
            .clips
            .iter()
            .map(|clip| (clip.name.as_str(), clip.duration_s))
            .collect();
        assert_eq!(clips, [("move", 2.0), ("mirror", 1.0)]);
        let posed: usize = model
            .rig_parts
            .iter()
            .map(|part| model.mesh_ranges[part.range].vertex_count)
            .sum();
        assert_eq!(model.rig_vertices.len(), posed);
        assert_eq!(model.rig_deltas.len(), 2 * 24, "two targets on a cube");

        let mut animator = model.animator.another();
        let mut rows = vec![0.0; animator.matrix_count() * 12];
        let mut weights = vec![ffi::PoseWeight::default(); animator.weight_capacity()];
        assert!(!animator.write_matrices(&mut rows), "not posed yet");
        assert!(animator.part_poses().is_empty());

        let change = animator.pose(0, 1.0);
        assert!(change.parts && change.lights);
        assert!(animator.write_matrices(&mut rows) && animator.write_weights(&mut weights));
        assert_eq!(rows[..4], [0.6, 0.0, 0.0, -1.5], "the slider's top row");
        assert_eq!(rows[7], 0.7, "at the top of its slide");
        assert_eq!(
            weights,
            [
                ffi::PoseWeight {
                    target: 0,
                    weight: 1.0
                },
                ffi::PoseWeight {
                    target: 1,
                    weight: 0.5
                },
            ]
        );
        let poses = animator.part_poses();
        assert_eq!(poses.len(), 3);
        assert_eq!((poses[2].first_weight, poses[2].weight_count), (0, 2));
        assert_eq!(animator.posed_lights()[0].position, [1.5, 1.8, 1.5]);

        let short = rows.len() - 1;
        rows.fill(9.0);
        assert!(!animator.write_matrices(&mut rows[..short]) && rows.iter().all(|r| *r == 9.0));
        assert!(!animator.write_weights(&mut weights[..1]));
        assert_eq!(animator.pose(0, 1.0), ffi::PoseChange::default());
        assert!(
            !model.animator.write_matrices(&mut rows),
            "the copy moved, not the parse's"
        );
    }

    #[test]
    fn a_still_model_crosses_without_a_rig() {
        for name in ["cube.gltf", "obj_mask/card.obj"] {
            let model = load_gltf_flat(&asset(name));
            assert!(model.ok, "{name}: {}", model.error);
            assert!(
                model.rig_parts.is_empty() && model.clips.is_empty(),
                "{name}"
            );
            let mut animator = model.animator;
            assert_eq!(animator.matrix_count(), 0);
            assert_eq!(animator.pose(0, 0.5), ffi::PoseChange::default(), "{name}");
        }
    }

    #[test]
    fn a_light_crosses_the_bridge_posed_by_its_node() {
        let model = load_gltf_flat(&asset("point_light.gltf"));
        assert!(model.ok, "{}", model.error);
        assert!(!model.lights.is_empty());
        assert!(model.lights.iter().all(|l| (1..=3).contains(&l.kind)));
        assert!(
            !model.has_sun,
            "a point and a spot light, no directional one"
        );
        assert_eq!(model.sun, no_light());
    }

    #[test]
    fn the_first_directional_light_crosses_as_the_sun_and_not_as_a_light() {
        let dir = tempfile::tempdir().unwrap();
        // Pitched -90 degrees about X, so the Sun's -Z travels straight down.
        let nodes = r#",{"extensions":{"KHR_lights_punctual":{"light":0}},"rotation":[-0.7071068,0,0,0.7071068]},
            {"extensions":{"KHR_lights_punctual":{"light":1}},"translation":[0,2,0]}"#;
        let lights = r#","extensionsUsed":["KHR_lights_punctual"],"extensions":{"KHR_lights_punctual":{"lights":[
            {"type":"directional","color":[1,0.9,0.76],"intensity":4098},{"type":"point","intensity":5}]}}"#;
        let scenes = r#""scene":0,"scenes":[{"nodes":[0,1,2]}],"#;
        let model = load_gltf_flat(&triangle(dir.path(), nodes, scenes, lights));
        assert!(model.ok, "{}", model.error);
        assert!(model.has_sun);
        assert_eq!(model.sun.kind, 3);
        assert_eq!(model.sun.color, [1.0, 0.9, 0.76]);
        let [x, y, z] = model.sun.direction;
        assert!(x.abs() < 1e-5 && (y + 1.0).abs() < 1e-5 && z.abs() < 1e-5);
        assert_eq!(
            model.lights.len(),
            1,
            "the point light stays, the Sun does not"
        );
        assert_eq!(model.lights[0].kind, 1);
    }

    #[test]
    fn a_loader_warning_waits_on_the_calling_thread_for_the_engine() {
        let dir = tempfile::tempdir().unwrap();
        take_log_records();
        let model = load_gltf_flat(&triangle(dir.path(), "", "", ""));
        assert!(model.ok, "{}", model.error);
        let records = take_log_records();
        let warning = records
            .iter()
            .find(|record| record.message.contains("no scenes"))
            .expect("a document without scenes warns");
        assert_eq!(warning.level, LogLevel::Warn);
        assert_eq!(warning.target, "kataglyphis_assets::gltf_loader");
        assert!(take_log_records().is_empty(), "drained");
    }

    #[test]
    fn the_load_options_reach_the_loader_and_their_zero_is_the_default() {
        let quad = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../assets/tests/assets/mirrored_uv_quad.gltf");
        let quad = bytes(&quad);
        let defaults = ffi::GltfLoadOptions::default();
        assert_eq!(load_options(&defaults), LoadOptions::default());
        let plain = load_gltf_flat(&quad);
        assert!(plain.ok, "{}", plain.error);
        assert_eq!(load_gltf_flat_with(&quad, &defaults), plain);
        let mikktspace = ffi::GltfLoadOptions {
            mikktspace_tangents: true,
            ..defaults
        };
        let split = load_gltf_flat_with(&quad, &mikktspace);
        assert!(split.ok, "{}", split.error);
        assert_eq!(
            (plain.vertices.len(), split.vertices.len()),
            (4, 6),
            "MikkTSpace splits the corners the mirrored charts share"
        );
        let missing = load_gltf_flat_with(b"/no/such/model.glb", &mikktspace);
        assert!(!missing.ok && missing.error.contains("model.glb"));
    }

    #[test]
    fn a_shared_mesh_crosses_once_with_its_places_and_the_box_of_its_copies() {
        let path = asset("instanced_props.gltf");
        let copied = load_gltf_flat(&path);
        assert!(copied.ok, "{}", copied.error);
        assert!(copied.instances.is_empty());
        let shared = load_gltf_flat_with(
            &path,
            &ffi::GltfLoadOptions {
                share_meshes: true,
                ..ffi::GltfLoadOptions::default()
            },
        );
        assert!(shared.ok, "{}", shared.error);
        assert!(shared.vertices.len() < copied.vertices.len());
        assert_eq!(
            shared.bounds, copied.bounds,
            "the camera frames either alike"
        );
        let prop = &shared.mesh_ranges[1];
        assert_eq!((prop.first_instance, prop.instance_count), (0, 2));
        let rows = shared.instances[0].rows;
        let translated = [
            [1.0, 0.0, 0.0, -1.8],
            [0.0, 1.0, 0.0, -0.3],
            [0.0, 0.0, 1.0, 0.3],
        ];
        assert_eq!(rows, *translated.as_flattened(), "row by row");
        assert_eq!(size_of::<ffi::GltfInstance>(), 48);
        let place = |part, instance| {
            shared.picker.place_of(&ffi::Pick {
                hit: true,
                part,
                instance,
                pivot: [0.0; 3],
            })
        };
        assert_eq!(place(1, 1), shared.instances[1]);
        let once = &shared.mesh_ranges[0];
        assert_eq!(once.instance_count, 0);
        assert_eq!(place(0, 0), UNMOVED);
        assert_eq!(UNMOVED, instance(&Mat4::IDENTITY));
    }

    #[test]
    fn the_levels_of_detail_cross_beside_the_full_mesh_when_asked_for() {
        use std::fmt::Write as _;
        const SIDE: u32 = 6;
        let mut obj = String::new();
        for i in 0..(SIDE + 1) * (SIDE + 1) {
            let (x, y) = (i % (SIDE + 1), i / (SIDE + 1));
            writeln!(obj, "v {x} {y} {}", (x * y % 3) as f32 * 0.1).unwrap();
        }
        for cell in 0..SIDE * SIDE {
            let i = cell / SIDE * (SIDE + 1) + cell % SIDE + 1;
            let above = i + SIDE + 1;
            writeln!(obj, "f {i} {} {}", i + 1, above + 1).unwrap();
            writeln!(obj, "f {i} {} {above}", above + 1).unwrap();
        }
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("sheet.obj");
        std::fs::write(&path, obj).unwrap();
        let options = ffi::GltfLoadOptions {
            level_chains: true,
            ..ffi::GltfLoadOptions::default()
        };
        let plain = load_gltf_flat(&bytes(&path));
        assert!(plain.ok && plain.levels.is_empty(), "{}", plain.error);
        let model = load_gltf_flat_with(&bytes(&path), &options);
        assert!(model.ok, "{}", model.error);
        assert_eq!(model.vertices, plain.vertices);
        assert_eq!(model.indices, plain.indices);
        let range = &model.mesh_ranges[0];
        assert_eq!(
            (range.first_level, range.level_count),
            (0, model.levels.len())
        );
        let coarsest = model.levels.last().expect("levels");
        assert!(coarsest.tri_count < range.tri_count / 4 && coarsest.error > 0.0);
        assert_eq!(
            coarsest.vertex_base + coarsest.vertex_count,
            model.level_vertices.len()
        );
        assert_eq!(
            coarsest.index_start + coarsest.index_count,
            model.level_indices.len()
        );
        assert_eq!(
            coarsest.tri_start + coarsest.tri_count,
            model.level_material_index.len()
        );
    }

    /// The strength extension's cube sends light from all of its triangles, the plain one from none.
    #[test]
    fn a_glowing_range_brings_the_cells_its_triangles_are_drawn_by() {
        let model = load_gltf_flat(&asset("cube_emissive_strength.gltf"));
        assert!(model.ok, "{}", model.error);
        let [range] = model.range_emitters[..] else {
            panic!("{:?}", model.range_emitters)
        };
        assert!(range.head == 0 && range.light > 0.0, "{range:?}");
        let cells: Vec<&[u32]> = model.emitter_cells.chunks(4).collect();
        let count = model.mesh_ranges[0].tri_count;
        assert_eq!((cells.len(), cells[0][3] as usize), (count + 1, count));
        let items: Vec<u32> = cells[1..].iter().map(|cell| cell[3]).collect();
        assert_eq!(items, (0..count as u32).collect::<Vec<_>>());

        let dark = load_gltf_flat(&asset("cube.gltf"));
        assert!(dark.emitter_cells.is_empty());
        assert_eq!(dark.range_emitters, [ffi::RangeEmitters::default()]);
    }

    /// What a compute pass traces crosses only when asked for, every copy baked, and follows the animator's pose.
    #[test]
    fn a_parse_for_a_compute_pass_brings_its_trace_meshes() {
        let path = asset("moving_parts.gltf");
        let plain = load_gltf_flat(&path);
        assert!(plain.still_mesh.node_bytes().is_empty());
        assert!(!plain.moving_mesh.traced_bounds().valid);

        let options = ffi::GltfLoadOptions {
            trace_bvh: true,
            share_meshes: true,
            ..ffi::GltfLoadOptions::default()
        };
        let mut model = load_gltf_flat_with(&path, &options);
        assert!(model.instances.is_empty(), "every copy is baked");
        let triangles = |ranges: &[ffi::GltfMeshRange]| {
            ranges.iter().map(|range| range.tri_count).sum::<usize>()
        };
        let (still, moving) = (&model.still_mesh, &model.moving_mesh);
        assert_eq!((still.first_range(), moving.first_range()), (0, 2));
        assert_eq!(
            still.triangle_bytes().len(),
            48 * triangles(&model.mesh_ranges[..2])
        );
        assert_eq!(
            moving.triangle_bytes().len(),
            48 * triangles(&model.mesh_ranges[2..])
        );
        assert_eq!(moving.node_bytes().len() % 32, 0);

        let mut mesh = model.moving_mesh.another_mesh();
        mesh.follow_pose(&model.animator);
        assert_eq!(mesh, model.moving_mesh, "not posed yet");
        assert!(model.animator.pose(0, 1.0).parts);
        mesh.follow_pose(&model.animator);
        let (moved, first) = (mesh.traced_bounds(), model.moving_mesh.traced_bounds());
        assert!(moved.valid && first.valid);
        assert_ne!((moved.min, moved.max), (first.min, first.max));
    }

    /// Its corners moved one by one would take a forest's load seconds, so past the limit only its box is.
    #[test]
    fn a_mesh_with_very_many_places_is_bounded_by_its_box_at_each() {
        // A diamond: turned by 45 degrees it is a square of half the diagonal, and its box a wider diamond.
        let corners = [Vec3::X, Vec3::Y, Vec3::NEG_X, Vec3::NEG_Y];
        let vertex = |i: usize| FlatVertex {
            position: corners[i % 4].to_array(),
            ..FlatVertex::default()
        };
        let turned = Mat4::from_rotation_z(std::f32::consts::FRAC_PI_4);
        let of = |vertices: usize, places: usize| {
            bounds(&FlatModel {
                vertices: (0..vertices).map(vertex).collect(),
                instances: vec![turned; places],
                ranges: vec![FlatRange {
                    vertex_count: vertices,
                    instance_count: places,
                    ..FlatRange::default()
                }],
                ..FlatModel::default()
            })
        };
        let few = of(4, 16);
        assert!((few.max[0] - 0.5_f32.sqrt()).abs() < 1e-6, "{few:?}");
        let many = of(1 << 14, MAX_PLACED_VERTICES / (1 << 14) + 1);
        assert!(many.valid);
        assert!((many.max[0] - 2.0_f32.sqrt()).abs() < 1e-6, "{many:?}");
        assert!((many.min[1] + 2.0_f32.sqrt()).abs() < 1e-6, "{many:?}");
    }

    #[test]
    fn a_missing_file_is_an_error_not_a_panic() {
        let model = load_gltf_flat(b"/no/such/model.glb");
        assert!(!model.ok);
        assert!(model.error.contains("model.glb"), "{}", model.error);
        assert!(model.vertices.is_empty() && model.materials.is_empty());
        assert!(!model.has_sun);
    }

    #[test]
    fn a_path_that_is_not_utf8_is_an_error() {
        let model = load_gltf_flat(b"\xff\xfe.glb");
        assert!(!model.ok);
        assert_eq!(model.error, "the path is not UTF-8");
    }

    #[test]
    fn a_panicking_load_comes_back_as_an_error() {
        let model = guarded(|| panic!("broken accessor"), loader_panicked);
        assert!(!model.ok);
        assert_eq!(model.error, "the glTF loader panicked: broken accessor");
        assert!(model.vertices.is_empty());
    }

    /// The C++ Release start pose, Sponza's.
    fn release_pose() -> ffi::CameraPose {
        ffi::CameraPose {
            eye: [0.0, 2.0, 0.0],
            yaw_deg: -90.0,
            pitch_deg: 0.0,
            fov_y_deg: 45.0,
            near_plane: 0.1,
            far_plane: 4000.0,
            fly_speed: 10.0,
            shadow_distance: 60.0,
        }
    }

    #[test]
    fn the_cameras_the_credit_and_the_bounds_cross_the_bridge() {
        let dir = tempfile::tempdir().unwrap();
        let scene = triangle(
            dir.path(),
            r#",{"name":"Arena","camera":0,"translation":[0,1,5]}"#,
            r#""scene":0,"scenes":[{"nodes":[0,1],"extras":{"active_camera":"Arena"}}],"#,
            r#","cameras":[{"type":"perspective","perspective":{"yfov":0.6,"znear":0.1}}]"#,
        );
        let model = load_gltf_flat(&scene);
        assert!(model.ok, "{}", model.error);
        assert_eq!(model.cameras.len(), 1);
        let arena = &model.cameras[0];
        assert_eq!(
            (
                arena.name.as_str(),
                arena.eye,
                arena.forward,
                arena.yfov_rad
            ),
            ("Arena", [0.0, 1.0, 5.0], [0.0, 0.0, -1.0], 0.6)
        );
        assert_eq!(model.active_camera, 0);
        assert_eq!(
            model.bounds,
            ffi::GltfBounds {
                valid: true,
                min: [0.0; 3],
                max: [1.0, 1.0, 0.0]
            }
        );
        assert!(model.credit.is_empty());
        std::fs::write(
            dir.path().join("ATTRIBUTION.txt"),
            "License:     CC BY 4.0\nAttribution: Somebody\n",
        )
        .unwrap();
        assert_eq!(load_gltf_flat(&scene).credit, "Somebody, CC BY 4.0");
        assert_eq!(model_credit(&scene), "Somebody, CC BY 4.0", "before a load");
        assert_eq!(model_credit(b"/no/such/folder/model.glb"), "");
        assert_eq!(model_credit(b"\xff.obj"), "", "a path that is not UTF-8");
        let failed = load_gltf_flat(b"/no/such/model.glb");
        assert_eq!((failed.active_camera, failed.bounds.valid), (-1, false));
    }

    #[test]
    fn a_scene_is_framed_at_its_camera_and_otherwise_keeps_the_fixed_pose() {
        let arena = arena_camera();
        let sponza = ffi::GltfBounds {
            valid: true,
            min: [-19.2, -1.3, -11.9],
            max: [18.0, 15.4, 11.2],
        };
        let framed = frame_scene(&[arena], 0, &sponza, &release_pose());
        assert!(framed.framed);
        assert_eq!(framed.source, 1);
        // The orbit camera places the eye from its target, a float round trip away from the authored one.
        assert!(Vec3::from(framed.pose.eye).abs_diff_eq(Vec3::new(-58.0, 34.0, 36.0), 1e-3));
        // The C++ convention: yaw + 180 and -pitch of the orbit's, which looks along the camera's -Z.
        let (yaw, pitch) = (
            framed.pose.yaw_deg.to_radians(),
            framed.pose.pitch_deg.to_radians(),
        );
        let front = Vec3::new(
            pitch.cos() * yaw.cos(),
            pitch.sin(),
            pitch.cos() * yaw.sin(),
        );
        assert!(
            front.abs_diff_eq(Vec3::from(arena_forward()), 1e-4),
            "{front}"
        );
        assert!((framed.pose.fov_y_deg - 0.7427_f32.to_degrees()).abs() < 1e-3);
        let kept = frame_scene(&[], -1, &sponza, &release_pose());
        assert_eq!(
            kept,
            ffi::SceneFraming {
                framed: false,
                source: 0,
                pose: release_pose()
            }
        );
        let city = ffi::GltfBounds {
            valid: true,
            min: [-4000.0, -11.25, -4000.0],
            max: [4000.0, 58.6, 4000.0],
        };
        let fitted = frame_scene(&[], -1, &city, &release_pose());
        assert_eq!((fitted.framed, fitted.source), (true, 3));
        assert!(fitted.pose.far_plane / fitted.pose.near_plane <= 50_001.0);
        // An index past the cameras falls back to the first.
        assert_eq!(
            frame_scene(&[arena_camera()], 7, &sponza, &release_pose()).source,
            2
        );
    }

    #[test]
    fn a_panic_while_framing_keeps_the_fixed_pose() {
        let kept = guarded(|| panic!("broken camera"), kept_on_panic(&release_pose()));
        assert_eq!(
            kept,
            ffi::SceneFraming {
                framed: false,
                source: 0,
                pose: release_pose()
            }
        );
    }

    fn arena_forward() -> [f32; 3] {
        Vec3::new(0.783, -0.403, -0.474).normalize().to_array()
    }

    fn arena_camera() -> ffi::GltfCamera {
        ffi::GltfCamera {
            name: "Kamera_Arena".into(),
            eye: [-58.0, 34.0, 36.0],
            forward: arena_forward(),
            yfov_rad: 0.7427,
        }
    }

    #[test]
    fn every_wrap_mode_has_its_code() {
        let codes = [
            CpuWrap::Repeat,
            CpuWrap::MirroredRepeat,
            CpuWrap::ClampToEdge,
        ]
        .map(wrap);
        assert_eq!(codes, [0, 1, 2]);
    }

    #[test]
    fn a_parsed_model_bakes_its_sky_visibility_off_the_callers_thread() {
        let model = load_gltf_flat(&asset("cube_on_plane.gltf"));
        assert!(model.ok, "{}", model.error);
        let mut bake = model.occluders.bake_sky_visibility();
        let identity = Mat4::IDENTITY.to_cols_array();
        assert_eq!(bake.grid_rows(&identity), [0.0; 16], "no grid yet");
        let baked = loop {
            let baked = bake.poll();
            if baked.done {
                break baked;
            }
            std::thread::yield_now();
        };
        let texels = 4 * baked.width * baked.height * baked.depth;
        assert!(baked.width > 1 && baked.depth.is_multiple_of(PARTS));
        assert_eq!(baked.texels.len(), texels as usize);
        let rows = bake.grid_rows(&identity);
        assert!(rows[15] > 0.0, "a cell's edge: {rows:?}");
        let again = bake.poll();
        assert!(again.done && again.texels.is_empty(), "handed over once");
        let nothing = load_gltf_flat(b"missing.gltf");
        let nothing = nothing.occluders.bake_sky_visibility().poll();
        assert!(nothing.texels.is_empty());
    }

    #[test]
    fn a_click_on_a_parsed_model_names_its_range_and_box() {
        let model = load_gltf_flat(&asset("cube_on_plane.gltf"));
        let mut root = Mat4::from_translation(Vec3::new(0.0, 5.0, 0.0)).to_cols_array();
        let (above, down) = ([0.0, 50.0, 0.0], [0.0, -1.0, 0.0]);
        let pick = model.picker.pick(&above, &down, &root, &model.animator);
        assert!(pick.hit);
        assert!((pick.part as usize) < model.mesh_ranges.len());
        let corners = model.picker.box_corners(&pick, &root, &model.animator);
        assert_eq!(corners.len(), 24);
        assert!(
            corners[0] <= 0.0 && corners[21] >= 0.0,
            "it is under the ray"
        );
        let middle = 0.5 * (corners[1] + corners[22]) - 5.0;
        assert!(
            (pick.pivot[1] - middle).abs() < 1e-4,
            "in the model's space"
        );
        let missed = model
            .picker
            .pick(&above, &[0.0, 1.0, 0.0], &root, &model.animator);
        assert_eq!(missed, ffi::Pick::default());
        let none = model.picker.box_corners(&missed, &root, &model.animator);
        assert!(none.is_empty());
        root[0] = f32::NAN;
        let pick = model.picker.pick(&above, &down, &root, &model.animator);
        assert!(
            !pick.hit,
            "a model that is nowhere is not under the pointer"
        );
    }
}
