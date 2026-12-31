//! A glTF (or, through `obj::load_obj_flat`, an OBJ) flattened into the arrays BeschleunigerBallett's C++ engine draws: world-space vertices in one list,
//! a material id per triangle, a range per primitive, and each texture's mip chain, decoded on every core: RGBA8, or a
//! KTX2's blocks in a format the engine samples. `LoadOptions::share_meshes` keeps a repeated mesh once.

use std::collections::HashMap;
use std::ops::Range;
use std::path::Path;

use anyhow::Context as _;
use glam::{Mat4, Vec3};

use crate::animator::{Animator, Motion};
use crate::coverage::AlphaCut;
use crate::edits::{EditableLight, EditableScene, MaterialFactors};
use crate::gltf_images::{self, ImageExtension, LocatedImage, StoredImage, TextureSource};
use crate::gltf_loader::{self, Geometry, Imported, LoadOptions};
use crate::image_decode;
use crate::instancing::{can_share, check_copies, read_instances, Frame};
use crate::levels::{self, BlockSupport, ChainFormat, TextureChain};
use crate::mesh_levels::{self, FlatLevels};
use crate::parallel::{self, Budget};
use crate::rig::{FlatRig, RigBuilder, Unposed};
use crate::scene::{
    self, AlphaMode, CpuAnimation, CpuCameraProjection, CpuLight, CpuLightKind, CpuMaterial,
    CpuNode, CpuSampler, CpuScene, CpuSkin,
};
use crate::scene_meta::SceneMeta;
use crate::skin;

/// One vertex in the C++ `Vertex`'s field order, in world space, or in its mesh's own when its range has instances.
#[repr(C)]
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct FlatVertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub color: [f32; 4],
    pub uv0: [f32; 2],
    /// xyz: tangent, w: bitangent handedness, flipped with a mirroring node.
    pub tangent: [f32; 4],
    pub uv1: [f32; 2],
}

/// The top two rows of a KHR_texture_transform T*R*S matrix.
pub type UvRows = [[f32; 3]; 2];

/// A glTF material as the C++ `ObjMaterial` reads it; a texture id indexes `FlatModel::textures`, -1 for none.
#[derive(Clone, Debug, PartialEq)]
pub struct FlatMaterial {
    pub diffuse: [f32; 3],
    /// baseColorFactor's alpha.
    pub dissolve: f32,
    /// emissiveFactor times KHR_materials_emissive_strength.
    pub emission: [f32; 3],
    pub metallic: f32,
    pub roughness: f32,
    /// `CpuMaterial::dielectric`.
    pub dielectric: [f32; 4],
    /// `MaterialLayers::lobes`.
    pub lobes: [f32; 4],
    /// `MaterialLayers::sheen`.
    pub sheen: [f32; 4],
    /// `MaterialLayers::glass`.
    pub glass: [f32; 4],
    /// `MaterialLayers::absorption`.
    pub absorption: [f32; 4],
    /// `MaterialLayers::film`.
    pub film: [f32; 4],
    /// MASK's cutoff, -1 for OPAQUE and BLEND.
    pub alpha_cutoff: f32,
    pub normal_scale: f32,
    /// occlusionTexture's strength: how far its texel darkens the ambient term, `lerp(1, texel.r, strength)`.
    pub occlusion_strength: f32,
    pub base_uv: UvRows,
    pub metallic_roughness_uv: UvRows,
    pub normal_uv: UvRows,
    pub emissive_uv: UvRows,
    pub occlusion_uv: UvRows,
    pub base_texture: i32,
    pub metallic_roughness_texture: i32,
    pub normal_texture: i32,
    pub emissive_texture: i32,
    /// Linear; its red channel occludes the ambient term only, never the sun or a punctual light.
    pub occlusion_texture: i32,
    /// An OBJ `map_d` cut-out mask, sampled `.r` at the base colour's UV; glTF has no such slot.
    pub alpha_texture: i32,
    /// Slots sampling TEXCOORD_1, one bit each: 0 base colour, 1 metallic-roughness, 2 normal, 3 emissive, 4 occlusion.
    pub uv1_slot_mask: u32,
    pub unlit: bool,
    pub alpha_mode: AlphaMode,
    pub double_sided: bool,
}

/// One texture slot with its sampler and colour space: the mip chain, or, for a format only the engine's stb reads (PSD,
/// PIC), an empty chain and the file's bytes.
#[derive(Clone, Debug, PartialEq)]
pub struct FlatTexture {
    pub chain: TextureChain,
    pub encoded: Vec<u8>,
    pub sampler: CpuSampler,
    /// The colour space the chain reads in: the slot's, but linear for a BC5 KTX2 ([`levels::reads_srgb`]).
    pub srgb: bool,
}

/// How a slot reads its image: the sampler, the colour space and, for a cut-out's mask, the cut its mips keep.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub(crate) struct SlotRead {
    pub(crate) sampler: CpuSampler,
    pub(crate) srgb: bool,
    pub(crate) cut: Option<AlphaCut>,
}

impl FlatTexture {
    /// The chain of `stored`, or for PSD and PIC its bytes for the engine's stb; `None`, with a warning, when it does
    /// not load or is over the pixel cap, which stb would not have refused.
    pub(crate) fn from_stored(
        stored: &StoredImage,
        read: SlotRead,
        what: &dyn std::fmt::Display,
        budget: &Budget,
        blocks: &BlockSupport,
    ) -> Option<FlatTexture> {
        let texture = |chain: TextureChain, encoded: Vec<u8>| FlatTexture {
            chain,
            encoded,
            sampler: read.sampler,
            srgb: levels::reads_srgb(&stored.bytes, read.srgb),
        };
        match decode_chain(stored, read, budget, blocks) {
            Ok(Some(chain)) => Some(texture(chain, Vec::new())),
            Ok(None) => Some(texture(TextureChain::default(), stored.bytes.clone())),
            Err(err) => {
                log::warn!("{what}: {err:#}; the material draws without it");
                None
            }
        }
    }
}

/// `stored`'s chain, `None` for a PSD or PIC within the cap; the decode holds its bytes from `budget` meanwhile.
fn decode_chain(
    stored: &StoredImage,
    read: SlotRead,
    budget: &Budget,
    blocks: &BlockSupport,
) -> anyhow::Result<Option<TextureChain>> {
    let mut chain = decode_levels(stored, read.srgb, budget, blocks)?;
    if let (Some(chain), Some(cut)) = (&mut chain, read.cut) {
        chain.keep_coverage(cut);
    }
    Ok(chain)
}

fn decode_levels(
    stored: &StoredImage,
    srgb: bool,
    budget: &Budget,
    blocks: &BlockSupport,
) -> anyhow::Result<Option<TextureChain>> {
    let bytes = &stored.bytes;
    anyhow::ensure!(!bytes.is_empty(), "the image is empty");
    if bytes.starts_with(KTX2_MAGIC) {
        let reader = ktx2::Reader::new(bytes.as_slice())
            .map_err(|err| anyhow::anyhow!("not a valid KTX2 container: {err:?}"))?;
        let header = reader.header();
        let (width, height) = (header.pixel_width.max(1), header.pixel_height.max(1));
        image_decode::check_dimensions(width, height)?;
        let _lease = budget.lease(ktx2_in_flight_bytes(&reader, blocks));
        return levels::ktx2_chain(bytes, srgb, blocks).map(Some);
    }
    if let Some((width, height)) = image_decode::stb_only_dimensions(bytes) {
        image_decode::check_dimensions(width, height)?;
        return Ok(None);
    }
    let format =
        image_decode::image_format(bytes, stored.mime_type.as_deref(), stored.uri.as_deref())
            .context("not an image format either renderer reads")?;
    let (width, height) = image::ImageReader::with_format(std::io::Cursor::new(bytes), format)
        .into_dimensions()
        .with_context(|| format!("reading the {format:?} header"))?;
    image_decode::check_dimensions(width, height)?;
    let _lease = budget.lease(in_flight_bytes(width, height));
    let texture = stored.decode_for_chain()?;
    levels::rgba8_chain(texture, srgb).map(Some)
}

/// What one decode holds at its peak: the decoded image beside its full chain.
fn in_flight_bytes(width: u32, height: u32) -> u64 {
    let chain = levels::chain_bytes(width, height, levels::full_level_count(width, height));
    chain as u64 + u64::from(width) * u64::from(height) * 4
}

/// A KTX2's peak: its blocks where `blocks` will take them as they are, else the RGBA8 decode's.
fn ktx2_in_flight_bytes(reader: &ktx2::Reader<&[u8]>, blocks: &BlockSupport) -> u64 {
    let header = reader.header();
    let (width, height) = (header.pixel_width.max(1), header.pixel_height.max(1));
    let format = if crate::basis::is_basis(reader) {
        blocks.basis_target()
    } else {
        crate::ktx2_loader::stored_format(reader)
    };
    match format {
        Some(format) if blocks.uploads_blocks(format, width, height, header.level_count.max(1)) => {
            ChainFormat::Blocks(format).chain_bytes(width, height, header.level_count.max(1)) as u64
        }
        _ => in_flight_bytes(width, height),
    }
}

/// Decodes in flight at once, in bytes: one load cannot hold eight 16384x16384 chains together.
pub(crate) const DECODE_BUDGET: u64 = 1 << 30;

/// The identifier every KTX2 file starts with.
const KTX2_MAGIC: &[u8] = b"\xabKTX 20\xbb\r\n\x1a\n";

/// One primitive's slice of the flat arrays.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct FlatRange {
    pub vertex_base: usize,
    pub vertex_count: usize,
    pub index_start: usize,
    pub index_count: usize,
    pub tri_start: usize,
    pub tri_count: usize,
    pub double_sided: bool,
    pub alpha_blended: bool,
    /// Its first of [`FlatModel::instances`]; a mesh's ranges follow one another and name the same ones.
    pub first_instance: usize,
    /// How often it is drawn, by transforms that each have an inverse; 0 for once, its vertices in world space.
    pub instance_count: usize,
    /// Its finest of [`FlatModel::levels`]; the coarser ones follow.
    pub first_level: usize,
    /// How many levels it has; 0 without [`LoadOptions::level_chains`] and for what a clip moves.
    pub level_count: usize,
}

/// A KHR_lights_punctual light in world space; `kind` is 1 point, 2 spot, 3 directional, as the shaders count.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct FlatLight {
    pub kind: u32,
    pub color: [f32; 3],
    pub intensity: f32,
    /// 0 for unbounded.
    pub range: f32,
    pub position: [f32; 3],
    pub direction: [f32; 3],
    /// 1 for every kind but spot.
    pub cos_inner: f32,
    pub cos_outer: f32,
}

/// The whole file: the last material is the neutral one a primitive without a material draws with.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FlatModel {
    pub vertices: Vec<FlatVertex>,
    pub indices: Vec<u32>,
    /// One per triangle.
    pub material_index: Vec<u32>,
    pub materials: Vec<FlatMaterial>,
    pub textures: Vec<FlatTexture>,
    /// What is drawn once, then what has instances, then what a clip moves.
    pub ranges: Vec<FlatRange>,
    /// Where each shared mesh stands in the world, in node order; empty without [`LoadOptions::share_meshes`].
    pub instances: Vec<Mat4>,
    /// The ranges' levels of detail; empty without [`LoadOptions::level_chains`].
    pub levels: FlatLevels,
    /// Every punctual light but the Sun.
    pub lights: Vec<FlatLight>,
    /// The first directional light, which the engine adopts as its Sun: [`crate::CpuScene::take_sun`]'s rule.
    pub sun: Option<FlatLight>,
    /// Every camera the file authors, in node order, posed in world space.
    pub cameras: Vec<FlatCamera>,
    /// The camera `scenes[scene].extras.active_camera` names, as an index into `cameras`.
    pub active_camera: Option<usize>,
    /// `asset.copyright`, else the scene folder's attribution: [`crate::scene_meta::credit`].
    pub credit: Option<String>,
    /// The file's clips and the ranges they move; the vertices above hold the file's own pose.
    pub rig: FlatRig,
    /// What an editor may change; its materials are numbered as `materials`, its parts as `ranges`.
    pub editable: EditableScene,
}

/// A camera at its node's world pose.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FlatCamera {
    /// The camera's name, else its node's; empty when neither has one.
    pub name: String,
    pub eye: [f32; 3],
    /// The node's -Z, a unit vector, or zero for a degenerate node.
    pub forward: [f32; 3],
    /// `None` for an orthographic camera.
    pub yfov_rad: Option<f32>,
}

/// Loads `path` through the shared loader with `options` and flattens it; an error when nothing draws.
pub fn load_flat(path: impl AsRef<Path>, options: &LoadOptions) -> anyhow::Result<FlatModel> {
    let path = path.as_ref();
    let imported = gltf_loader::import_document(path)
        .with_context(|| format!("Failed to import glTF file: {}", path.display()))?;
    let (materials, flat, pending) = read_materials(&imported);
    let mut model = flat_geometry(&imported, options, flat)?;
    let meta = read_meta(path);
    (model.cameras, model.active_camera) = flat_cameras(&imported.document, &meta);
    model.credit = scene_meta_credit(path, meta.copyright);
    // One decode per image, colour space and cut; a second sampler of it shares the decoded chain.
    let mut decode_of: HashMap<(TextureSource, bool, Option<AlphaCut>), usize> = HashMap::new();
    let mut located: Vec<LocatedSlot> = Vec::new();
    let jobs: Vec<usize> = pending
        .iter()
        .map(|slot| {
            *decode_of
                .entry((slot.source, slot.read.srgb, slot.read.cut))
                .or_insert_with(|| {
                    located.push(slot.locate(&imported));
                    located.len() - 1
                })
        })
        .collect();
    // Before the chains arrive: Colosseum-gltf's 197 MiB .bin would otherwise peak beside them.
    drop(imported);
    let budget = Budget::new(DECODE_BUDGET);
    let decoded = parallel::map(&located, |slot| slot.decode(&budget, &options.blocks));
    let textures = share_decodes(decoded, &jobs, &pending);
    model.textures = renumber_slots(&mut model.materials, textures);
    let lights = std::mem::take(&mut model.editable.lights);
    model.editable = EditableScene::of_flat(&model, &materials, lights);
    Ok(model)
}

/// The file's credit and active camera; a browser build reads no file beside the model.
fn read_meta(path: &Path) -> SceneMeta {
    #[cfg(not(target_arch = "wasm32"))]
    return SceneMeta::read(path);
    #[cfg(target_arch = "wasm32")]
    {
        let _ = path;
        SceneMeta::default()
    }
}

/// [`crate::scene_meta::credit`] where a folder can be read.
pub(crate) fn scene_meta_credit(path: &Path, copyright: Option<String>) -> Option<String> {
    #[cfg(not(target_arch = "wasm32"))]
    return crate::scene_meta::credit(path, copyright);
    #[cfg(target_arch = "wasm32")]
    {
        let _ = path;
        copyright
    }
}

/// Every authored camera at its world pose, and which of them `meta` names active.
fn flat_cameras(document: &gltf::Document, meta: &SceneMeta) -> (Vec<FlatCamera>, Option<usize>) {
    let world = CpuScene::compute_world_transforms(&gltf_loader::read_nodes(document));
    let authored = gltf_loader::read_cameras(document);
    let cameras: Vec<FlatCamera> = authored
        .iter()
        .map(|camera| {
            let pose = world.get(camera.node).copied().unwrap_or(Mat4::NAN);
            let node_name = document
                .nodes()
                .nth(camera.node)
                .and_then(|node| node.name());
            FlatCamera {
                name: camera
                    .name
                    .as_deref()
                    .or(node_name)
                    .unwrap_or_default()
                    .to_owned(),
                eye: pose.transform_point3(Vec3::ZERO).to_array(),
                forward: pose
                    .transform_vector3(Vec3::NEG_Z)
                    .normalize_or_zero()
                    .to_array(),
                yfov_rad: match camera.projection {
                    CpuCameraProjection::Perspective { yfov_rad, .. } => Some(yfov_rad),
                    CpuCameraProjection::Orthographic { .. } => None,
                },
            }
        })
        .collect();
    let active = meta
        .active_camera_node
        .and_then(|node| authored.iter().position(|camera| camera.node == node));
    (cameras, active)
}

/// What every node reads: the file with its node graph and skins, the load options, and what the clips move.
struct Source<'a> {
    imported: &'a Imported,
    options: &'a LoadOptions,
    nodes: Vec<CpuNode>,
    skins: Vec<CpuSkin>,
    /// Each skin's joint matrices at the file's pose, which the flat vertices are baked in.
    joints: Vec<Vec<Mat4>>,
    motion: Motion<'a>,
}

impl<'a> Source<'a> {
    fn new(imported: &'a Imported, options: &'a LoadOptions, clips: &'a [CpuAnimation]) -> Self {
        let nodes = gltf_loader::read_nodes(&imported.document);
        let skins = gltf_loader::read_skins(&imported.document, &imported.buffers);
        let world = CpuScene::compute_world_transforms(&nodes);
        Self {
            imported,
            options,
            joints: skins
                .iter()
                .map(|skin| skin::joint_matrices(skin, &world))
                .collect(),
            motion: Motion::new(&nodes, clips),
            nodes,
            skins,
        }
    }

    /// `node`'s mesh and where it stands; `None` for a node without one.
    fn mesh_use(&self, node: &gltf::Node<'a>, world: Mat4) -> anyhow::Result<Option<MeshUse<'a>>> {
        let Some(mesh) = node.mesh() else {
            return Ok(None);
        };
        let instances = read_instances(node, &self.imported.document, &self.imported.buffers)?;
        Ok(Some(MeshUse {
            node: node.clone(),
            mesh,
            world,
            instances,
            moves: self.moves(node),
        }))
    }

    /// Whether a clip moves the primitives of `node`'s mesh: its joints, or without a skin itself, or its morph weights.
    fn moves(&self, node: &gltf::Node) -> bool {
        let placed = match node.skin().and_then(|skin| self.skins.get(skin.index())) {
            Some(skin) => self.motion.moves_skin(skin),
            None => self.motion.moves_node(Some(node.index())),
        };
        placed || self.motion.drives_weights(Some(node.index()))
    }
}

/// The file's geometry in its own pose, its lights, and the rig that poses what its clips move.
fn flat_geometry(
    imported: &Imported,
    options: &LoadOptions,
    materials: Vec<FlatMaterial>,
) -> anyhow::Result<FlatModel> {
    let clips = gltf_loader::read_animations(&imported.document, &imported.buffers);
    let source = Source::new(imported, options, &clips);
    let (mut lights, mut names, mut uses) = (Vec::new(), Vec::new(), Vec::new());
    gltf_loader::walk_nodes(&imported.document, |node, world| {
        if let Some(light) = gltf_loader::read_light(node, world) {
            lights.push(light);
            names.push(gltf_loader::light_name(node));
        }
        uses.extend(source.mesh_use(node, world)?);
        Ok(())
    })?;
    let mut walk = Walk::new(&source, materials, &uses);
    for each in &uses {
        walk.visit(each)?;
    }
    let Walk {
        mut model,
        shared,
        moving,
        ..
    } = walk;
    for (baked, run) in shared {
        baked.append(&mut model);
        if let Some(range) = model.ranges.last_mut() {
            (range.first_instance, range.instance_count) = (run.start, run.len());
        }
    }
    let mut rig = RigBuilder::default();
    for (baked, unposed) in moving {
        rig.push(model.ranges.len(), unposed);
        baked.append(&mut model);
    }
    anyhow::ensure!(
        !model.vertices.is_empty(),
        "glTF file contains no triangle primitives"
    );
    model.sun = scene::take_sun(&mut lights, &mut names).map(|sun| flat_light(&sun));
    model.lights = lights.iter().map(flat_light).collect();
    let named = lights.iter().zip(&names);
    model.editable.lights = named
        .map(|(light, name)| EditableLight::of(light, name))
        .collect();
    if !clips.is_empty() {
        let graph = (&source.nodes[..], &clips[..], &source.skins[..]);
        model.rig = rig.finish(|morphs| Animator::new(graph, morphs.into_iter(), lights));
    }
    if options.level_chains {
        mesh_levels::build(&mut model);
    }
    Ok(model)
}

/// Every material in document order, then the neutral fallback, each as the file states it and as the engine reads it,
/// and the texture slots they name, still to decode.
fn read_materials(imported: &Imported) -> (Vec<CpuMaterial>, Vec<FlatMaterial>, Vec<PendingSlot>) {
    let mut slots = Slots {
        imported,
        keys: HashMap::new(),
        pending: Vec::new(),
    };
    let (mut materials, mut flat) = (Vec::new(), Vec::new());
    for material in imported.document.materials() {
        let ids = slots.material_slots(&material);
        let material = gltf_loader::load_material(&material, &[]);
        flat.push(flat_material(&material, ids));
        materials.push(material);
    }
    materials.push(CpuMaterial::default());
    flat.push(flat_material(&CpuMaterial::default(), [-1; 5]));
    (materials, flat, slots.pending)
}

/// Each slot's texture with its own sampler, cloned from its decode while another slot still needs it, moved after.
fn share_decodes(
    mut decoded: Vec<Option<FlatTexture>>,
    jobs: &[usize],
    pending: &[PendingSlot],
) -> Vec<Option<FlatTexture>> {
    let mut uses = vec![0usize; decoded.len()];
    for &job in jobs {
        uses[job] += 1;
    }
    jobs.iter()
        .zip(pending)
        .map(|(&job, slot)| {
            uses[job] -= 1;
            let texture = if uses[job] == 0 {
                decoded[job].take()
            } else {
                decoded[job].clone()
            };
            texture.map(|texture| FlatTexture {
                sampler: slot.read.sampler,
                ..texture
            })
        })
        .collect()
}

/// Drops the slots that did not load and renumbers the materials' ids to the ones that did, -1 for a dropped one.
pub(crate) fn renumber_slots(
    materials: &mut [FlatMaterial],
    decoded: Vec<Option<FlatTexture>>,
) -> Vec<FlatTexture> {
    let mut textures = Vec::with_capacity(decoded.len());
    let ids: Vec<i32> = decoded
        .into_iter()
        .map(|texture| match texture {
            Some(texture) => {
                textures.push(texture);
                textures.len() as i32 - 1
            }
            None => -1,
        })
        .collect();
    for material in materials.iter_mut() {
        for id in [
            &mut material.base_texture,
            &mut material.metallic_roughness_texture,
            &mut material.normal_texture,
            &mut material.emissive_texture,
            &mut material.occlusion_texture,
            &mut material.alpha_texture,
        ] {
            if *id >= 0 {
                *id = ids.get(*id as usize).copied().unwrap_or(-1);
            }
        }
    }
    textures
}

/// Dedups slots on their sources and how they read them: an image sampled two ways gets one slot per way.
struct Slots<'a> {
    imported: &'a Imported,
    /// The settings, not the sampler's index: two equal sampler objects, or none and a default one, share a slot.
    keys: HashMap<(TextureSource, SlotRead), i32>,
    pending: Vec<PendingSlot>,
}

/// A slot to decode: its extensions' images, preferred, and its core one.
struct PendingSlot {
    source: TextureSource,
    read: SlotRead,
}

impl Slots<'_> {
    /// Base colour, metallic-roughness, normal, emissive and occlusion, in the C++ material's order.
    fn material_slots(&mut self, material: &gltf::Material) -> [i32; 5] {
        let pbr = material.pbr_metallic_roughness();
        let cut = AlphaCut::of(
            gltf_loader::alpha_mode(material),
            pbr.base_color_factor()[3],
        );
        let mr = pbr.metallic_roughness_texture();
        [
            self.slot(pbr.base_color_texture().map(|i| i.texture()), true, cut),
            self.slot(mr.map(|i| i.texture()), false, None),
            self.slot(material.normal_texture().map(|i| i.texture()), false, None),
            self.slot(material.emissive_texture().map(|i| i.texture()), true, None),
            self.slot(
                material.occlusion_texture().map(|i| i.texture()),
                false,
                None,
            ),
        ]
    }

    fn slot(&mut self, texture: Option<gltf::Texture>, srgb: bool, cut: Option<AlphaCut>) -> i32 {
        let Some(texture) = texture else {
            return -1;
        };
        let Some(&source) = self.imported.sources.get(texture.index()) else {
            return -1;
        };
        let read = SlotRead {
            sampler: gltf_loader::to_cpu_sampler(&texture.sampler()),
            srgb,
            cut,
        };
        let key = (source, read);
        if let Some(&slot) = self.keys.get(&key) {
            return slot;
        }
        let slot = self.pending.len() as i32;
        self.keys.insert(key, slot);
        self.pending.push(PendingSlot { source, read });
        slot
    }
}

impl PendingSlot {
    /// Each source's bytes, or where to read them, so the decode needs no buffer of the document.
    fn locate(&self, imported: &Imported) -> LocatedSlot {
        let locate = |image: usize| {
            let located = imported
                .document
                .images()
                .nth(image)
                .context("no such image")
                .and_then(|gltf_image| {
                    gltf_images::locate_image(&gltf_image, Some(&imported.base), &imported.buffers)
                });
            (image, located)
        };
        let mut preferred = Vec::new();
        let mut fallback = None;
        for (extension, image) in self.source.candidates() {
            match extension {
                Some(extension) => preferred.push((extension, locate(image))),
                None => fallback = Some(locate(image)),
            }
        }
        LocatedSlot {
            preferred,
            fallback,
            read: self.read,
        }
    }
}

/// A slot's extensions' images, in the order it prefers them, and its core one, each with its index for the log.
struct LocatedSlot {
    preferred: Vec<(ImageExtension, (usize, anyhow::Result<LocatedImage>))>,
    fallback: Option<(usize, anyhow::Result<LocatedImage>)>,
    read: SlotRead,
}

impl LocatedSlot {
    /// The first extension's image that loads, else (with a warning for each) the core one; `None` when none loads.
    fn decode(&self, budget: &Budget, blocks: &BlockSupport) -> Option<FlatTexture> {
        for (extension, (image, located)) in &self.preferred {
            let texture = located
                .as_ref()
                .map_err(|err| anyhow::anyhow!("{err:#}"))
                .and_then(LocatedImage::load)
                .and_then(|stored| {
                    let chain =
                        decode_chain(&stored, self.read, budget, blocks)?.with_context(|| {
                            format!(
                                "a {} image that is no {}",
                                extension.name(),
                                extension.format()
                            )
                        })?;
                    Ok(FlatTexture {
                        chain,
                        encoded: Vec::new(),
                        sampler: self.read.sampler,
                        srgb: levels::reads_srgb(&stored.bytes, self.read.srgb),
                    })
                });
            match texture {
                Ok(texture) => return Some(texture),
                Err(err) => log::warn!("glTF image {image} ({}): {err:#}", extension.format()),
            }
        }
        let (image, located) = self.fallback.as_ref()?;
        let what = format!("glTF image {image}");
        match located
            .as_ref()
            .map_err(|err| anyhow::anyhow!("{err:#}"))
            .and_then(LocatedImage::load)
        {
            Ok(stored) => FlatTexture::from_stored(&stored, self.read, &what, budget, blocks),
            Err(err) => {
                log::warn!("{what}: {err:#}");
                None
            }
        }
    }
}

/// The C++ `ObjMaterial` fields of a loaded material.
pub(crate) fn flat_material(material: &CpuMaterial, ids: [i32; 5]) -> FlatMaterial {
    material_with(&MaterialFactors::of(material), material, ids)
}

/// `material` with `factors` for its own; metallic and roughness clamp to [0, 1] as the C++ loader's do.
pub(crate) fn material_with(
    factors: &MaterialFactors,
    material: &CpuMaterial,
    ids: [i32; 5],
) -> FlatMaterial {
    let [r, g, b, a] = factors.base_color;
    FlatMaterial {
        diffuse: [r, g, b],
        dissolve: a,
        emission: factors.emissive,
        metallic: factors.metallic.clamp(0.0, 1.0),
        roughness: factors.roughness.clamp(0.0, 1.0),
        dielectric: factors.dielectric,
        lobes: factors.layers.lobes(),
        sheen: factors.layers.sheen(),
        glass: factors.layers.glass(factors.ior),
        absorption: factors.layers.absorption(),
        film: factors.layers.film(),
        alpha_cutoff: match material.alpha_mode {
            AlphaMode::Mask(_) => factors.alpha_cutoff,
            AlphaMode::Opaque | AlphaMode::Blend => -1.0,
        },
        normal_scale: factors.normal_scale,
        occlusion_strength: factors.occlusion_strength,
        base_uv: material.base_uv_transform,
        metallic_roughness_uv: material.mr_uv_transform,
        normal_uv: material.normal_uv_transform,
        emissive_uv: material.emissive_uv_transform,
        occlusion_uv: material.occlusion_uv_transform,
        base_texture: ids[0],
        metallic_roughness_texture: ids[1],
        normal_texture: ids[2],
        emissive_texture: ids[3],
        occlusion_texture: ids[4],
        alpha_texture: -1,
        uv1_slot_mask: material.uv_set_mask,
        unlit: material.unlit,
        alpha_mode: material.alpha_mode,
        double_sided: material.double_sided,
    }
}

/// One node's mesh, and what places it.
struct MeshUse<'a> {
    node: gltf::Node<'a>,
    mesh: gltf::Mesh<'a>,
    /// The node's world transform.
    world: Mat4,
    /// `EXT_mesh_gpu_instancing`'s copies, in the node's space.
    instances: Option<Vec<Mat4>>,
    /// Whether a clip moves it.
    moves: bool,
}

/// A mesh in one default morph pose: its index and its weights' bits, for `HashMap`.
type MeshKey = (usize, Vec<u32>);

impl MeshUse<'_> {
    fn key(&self) -> MeshKey {
        let weights = self.node.weights().or_else(|| self.mesh.weights());
        let bits = weights.unwrap_or_default().iter().map(|w| w.to_bits());
        (self.mesh.index(), bits.collect())
    }

    /// Every world transform its still mesh is drawn with. glTF ignores a skinned mesh's node: its joints place it.
    fn places(&self) -> Vec<Mat4> {
        match &self.instances {
            _ if self.node.skin().is_some() => vec![Mat4::IDENTITY],
            Some(instances) => instances.iter().map(|at| self.world * *at).collect(),
            None => vec![self.world],
        }
    }

    /// The places one stored copy can stand at: none for a mesh whose vertices a skin or a clip moves.
    fn shareable_places(&self) -> Vec<Mat4> {
        if self.moves || self.node.skin().is_some() {
            return Vec::new();
        }
        self.places().into_iter().filter(can_share).collect()
    }
}

/// One primitive in the file's pose, and where [`append_primitive`] places it.
struct Baked {
    geometry: Geometry,
    world: Mat4,
    material: u32,
}

impl Baked {
    fn append(&self, model: &mut FlatModel) {
        append_primitive(model, &self.geometry, self.world, self.material);
    }
}

/// The node walk's output: what is drawn once goes straight into the model, shared and moving primitives go after it.
struct Walk<'a> {
    source: &'a Source<'a>,
    model: FlatModel,
    /// Each shared mesh's run of [`FlatModel::instances`], and whether it is in `shared` already.
    runs: HashMap<MeshKey, (Range<usize>, bool)>,
    shared: Vec<(Baked, Range<usize>)>,
    moving: Vec<(Baked, Unposed)>,
}

impl<'a> Walk<'a> {
    /// With `LoadOptions::share_meshes`, a mesh that `uses` places more than once gets a run of instances.
    fn new(source: &'a Source<'a>, materials: Vec<FlatMaterial>, uses: &[MeshUse]) -> Self {
        let mut places: Vec<(MeshKey, Vec<Mat4>)> = Vec::new();
        let mut index_of: HashMap<MeshKey, usize> = HashMap::new();
        for each in uses.iter().filter(|_| source.options.share_meshes) {
            let index = *index_of.entry(each.key()).or_insert_with(|| {
                places.push((each.key(), Vec::new()));
                places.len() - 1
            });
            places[index].1.extend(each.shareable_places());
        }
        let mut instances = Vec::new();
        let mut runs = HashMap::new();
        for (key, places) in places.into_iter().filter(|(_, places)| places.len() > 1) {
            let first = instances.len();
            instances.extend(places);
            runs.insert(key, (first..instances.len(), false));
        }
        Self {
            source,
            model: FlatModel {
                materials,
                instances,
                ..FlatModel::default()
            },
            runs,
            shared: Vec::new(),
            moving: Vec::new(),
        }
    }

    /// One node's drawable primitives in their default morph pose, baked by the node's transform, or its skin at rest.
    fn visit(&mut self, each: &MeshUse) -> anyhow::Result<()> {
        let source = self.source;
        let joints = each.node.skin().map(|skin| {
            let rest = source.joints.get(skin.index());
            (skin.index(), rest.map_or(&[][..], Vec::as_slice))
        });
        let mut own = each.places();
        let mut run = None;
        if !each.moves && joints.is_none() {
            if let Some((instances, stored)) = self.runs.get_mut(&each.key()) {
                own.retain(|world| !can_share(world));
                run = (!std::mem::replace(stored, true)).then(|| instances.clone());
            }
        }
        if own.is_empty() && run.is_none() {
            return Ok(());
        }
        let fallback = (self.model.materials.len() - 1) as u32;
        for primitive in each.mesh.primitives().filter(gltf_loader::draws_triangles) {
            let Some(mut geometry) = gltf_loader::primitive_geometry(
                &primitive,
                &source.imported.buffers,
                source.options,
            )?
            else {
                continue;
            };
            let joint_count = joints.map(|(_, joints)| joints.len());
            gltf_loader::bind_influences(&mut geometry.vertices, joint_count, primitive.index());
            if each.instances.is_some() {
                check_copies(&own, geometry.vertices.len())?;
            }
            let material = primitive.material().index().map_or(fallback, |i| i as u32);
            if each.moves {
                self.push_moving(each, geometry, joints, material);
                continue;
            }
            let weights =
                gltf_loader::default_morph_weights(&each.node, geometry.morph_targets.len());
            bake(&mut geometry, weights, joints.map(|(_, joints)| joints));
            for world in &own {
                append_primitive(&mut self.model, &geometry, *world, material);
            }
            if let Some(run) = &run {
                let baked = Baked {
                    geometry,
                    world: Mat4::IDENTITY,
                    material,
                };
                self.shared.push((baked, run.clone()));
            }
        }
        Ok(())
    }

    /// A primitive a clip moves, once per instance: the clip owns the node's transform, so a copy's place goes into its
    /// vertices.
    fn push_moving(
        &mut self,
        each: &MeshUse,
        geometry: Geometry,
        joints: Option<(usize, &[Mat4])>,
        material: u32,
    ) {
        let targets = geometry.morph_targets.len();
        let copies = match &each.instances {
            Some(instances) => instances
                .iter()
                .map(|at| geometry.clone().placed(*at))
                .collect(),
            None => vec![geometry],
        };
        let world = if joints.is_some() {
            Mat4::IDENTITY
        } else {
            each.world
        };
        let weights = gltf_loader::default_morph_weights(&each.node, targets);
        for mut geometry in copies {
            let unposed = Unposed {
                node: each.node.index(),
                vertices: geometry.vertices.clone(),
                targets: geometry.morph_targets.clone(),
                weights: weights.map_or_else(|| vec![0.0; targets], <[f32]>::to_vec),
                skin: joints.map(|(skin, joints)| (skin, joints.to_vec())),
                world,
            };
            bake(&mut geometry, weights, joints.map(|(_, joints)| joints));
            let baked = Baked {
                geometry,
                world,
                material,
            };
            self.moving.push((baked, unposed));
        }
    }
}

/// `geometry` at the pose the Rust renderer uploads: the file's morph weights, then its joints at the file's transforms.
fn bake(geometry: &mut Geometry, weights: Option<&[f32]>, joints: Option<&[Mat4]>) {
    if let Some(weights) = weights {
        geometry.vertices =
            scene::blend_morph_targets(&geometry.vertices, &geometry.morph_targets, weights);
    }
    if let Some(joints) = joints {
        let node = Mat4::IDENTITY;
        skin::rewind_mirrored_triangles(&geometry.vertices, &mut geometry.indices, joints, node);
        for vertex in &mut geometry.vertices {
            *vertex = skin::skin_vertex(vertex, joints, node);
        }
    }
}

/// Appends one primitive in world space; a mirroring transform reverses the winding so the front face stays front.
pub(crate) fn append_primitive(
    model: &mut FlatModel,
    geometry: &Geometry,
    world: Mat4,
    material: u32,
) {
    let frame = Frame::new(world);
    let vertex_base = model.vertices.len();
    model.vertices.extend(geometry.vertices.iter().map(|v| {
        let v = frame.vertex(v);
        FlatVertex {
            position: v.position,
            normal: v.normal,
            color: v.color,
            uv0: v.uv,
            tangent: v.tangent,
            uv1: v.uv1,
        }
    }));
    let base = vertex_base as u32;
    let index_start = model.indices.len();
    for &corners in geometry.indices.as_chunks::<3>().0 {
        model
            .indices
            .extend(frame.triangle(corners).map(|i| base + i));
    }
    let tri_start = model.material_index.len();
    let tri_count = (model.indices.len() - index_start) / 3;
    model
        .material_index
        .extend(std::iter::repeat_n(material, tri_count));
    let flat = &model.materials[material as usize];
    model.ranges.push(FlatRange {
        vertex_base,
        vertex_count: geometry.vertices.len(),
        index_start,
        index_count: tri_count * 3,
        tri_start,
        tri_count,
        double_sided: flat.double_sided,
        alpha_blended: flat.alpha_mode == AlphaMode::Blend,
        ..FlatRange::default()
    });
}

/// `light` as the engine reads it.
pub(crate) fn flat_light(light: &CpuLight) -> FlatLight {
    let (kind, cos_inner, cos_outer) = match light.kind {
        CpuLightKind::Point => (1, 1.0, 1.0),
        CpuLightKind::Spot {
            cos_inner,
            cos_outer,
        } => (2, cos_inner, cos_outer),
        CpuLightKind::Directional => (3, 1.0, 1.0),
    };
    // A node that scales its light to nothing has no -Z; the C++ light then points down -Z.
    let direction = Vec3::from_array(light.direction)
        .try_normalize()
        .unwrap_or(Vec3::NEG_Z);
    FlatLight {
        kind,
        color: light.color,
        intensity: light.intensity,
        range: light.range,
        position: light.position,
        direction: direction.to_array(),
        cos_inner,
        cos_outer,
    }
}
