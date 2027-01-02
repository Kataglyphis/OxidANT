//! CPU-side scene produced by the asset loaders and consumed by the render passes.

use std::sync::Arc;

// glam's `directx` convention is NDC Z in [0,1], Y up: wgpu's, and the old `Mat4::*_rh` exactly.
use glam::camera::rh::proj::directx as clip;
use glam::{Mat4, Quat, Vec3};

#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub uv: [f32; 2],
    /// xyz: tangent, w: bitangent handedness (+1/-1), glTF convention.
    pub tangent: [f32; 4],
    /// Skin joint indices (glTF JOINTS_0), as floats for a simple layout.
    pub joints: [f32; 4],
    /// Skin weights (glTF WEIGHTS_0); all zero = unskinned.
    pub weights: [f32; 4],
    /// glTF COLOR_0, linear RGBA; (1,1,1,1) when the asset ships none.
    pub color: [f32; 4],
    /// glTF TEXCOORD_1, for slots whose `texCoord` is 1; copies `uv` when the asset has none.
    pub uv1: [f32; 2],
}

/// Texture filtering/wrapping requested by the glTF sampler.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct CpuSampler {
    pub mag_nearest: bool,
    pub min_nearest: bool,
    pub mip_nearest: bool,
    /// False for glTF's NEAREST and LINEAR min filters, which sample level 0 only.
    pub mipmaps: bool,
    pub wrap_u: CpuWrap,
    pub wrap_v: CpuWrap,
}

impl Default for CpuSampler {
    /// Trilinear, repeating: glTF's behaviour for a texture without a sampler.
    fn default() -> Self {
        Self {
            mag_nearest: false,
            min_nearest: false,
            mip_nearest: false,
            mipmaps: true,
            wrap_u: CpuWrap::Repeat,
            wrap_v: CpuWrap::Repeat,
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Default)]
pub enum CpuWrap {
    #[default]
    Repeat,
    MirroredRepeat,
    ClampToEdge,
}

/// GPU block-compressed formats: KTX2 BCn, ETC2 or ASTC as stored, Basis ETC1S/UASTC transcoded to BC7, ETC2 or ASTC 4x4.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum CompressedFormat {
    Bc1RgbaUnorm,
    Bc3RgbaUnorm,
    Bc5RgUnorm,
    Bc7RgbaUnorm,
    /// ETC2 RGB plus EAC alpha: stored in a KTX2, or a Basis payload's target for an adapter without BC.
    Etc2Rgba8Unorm,
    /// ETC2 RGB, alpha 255: 8 bytes per 4x4 block.
    Etc2Rgb8Unorm,
    /// ETC2 RGB with punch-through alpha: 8 bytes per 4x4 block.
    Etc2Rgb8A1Unorm,
    /// ASTC LDR RGBA in one footprint: stored in a KTX2, or a Basis payload's 4x4 target for an adapter without BC or ETC2.
    Astc(AstcBlock),
}

/// An ASTC block footprint in texels; every ASTC block is 16 bytes whatever its footprint.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum AstcBlock {
    B4x4,
    B5x4,
    B5x5,
    B6x5,
    B6x6,
    B8x5,
    B8x6,
    B8x8,
    B10x5,
    B10x6,
    B10x8,
    B10x10,
    B12x10,
    B12x12,
}

impl AstcBlock {
    /// Every footprint, in the Vulkan enum's order (4x4 first).
    pub const ALL: [AstcBlock; 14] = [
        AstcBlock::B4x4,
        AstcBlock::B5x4,
        AstcBlock::B5x5,
        AstcBlock::B6x5,
        AstcBlock::B6x6,
        AstcBlock::B8x5,
        AstcBlock::B8x6,
        AstcBlock::B8x8,
        AstcBlock::B10x5,
        AstcBlock::B10x6,
        AstcBlock::B10x8,
        AstcBlock::B10x10,
        AstcBlock::B12x10,
        AstcBlock::B12x12,
    ];

    /// The footprint's width and height in texels.
    pub fn extent(self) -> (u32, u32) {
        match self {
            AstcBlock::B4x4 => (4, 4),
            AstcBlock::B5x4 => (5, 4),
            AstcBlock::B5x5 => (5, 5),
            AstcBlock::B6x5 => (6, 5),
            AstcBlock::B6x6 => (6, 6),
            AstcBlock::B8x5 => (8, 5),
            AstcBlock::B8x6 => (8, 6),
            AstcBlock::B8x8 => (8, 8),
            AstcBlock::B10x5 => (10, 5),
            AstcBlock::B10x6 => (10, 6),
            AstcBlock::B10x8 => (10, 8),
            AstcBlock::B10x10 => (10, 10),
            AstcBlock::B12x10 => (12, 10),
            AstcBlock::B12x12 => (12, 12),
        }
    }
}

impl CompressedFormat {
    /// Bytes per block.
    pub fn block_bytes(self) -> u32 {
        match self {
            CompressedFormat::Bc1RgbaUnorm
            | CompressedFormat::Etc2Rgb8Unorm
            | CompressedFormat::Etc2Rgb8A1Unorm => 8,
            _ => 16,
        }
    }

    /// The width and height of one block in texels: 4x4 except for an ASTC footprint.
    pub fn block_extent(self) -> (u32, u32) {
        match self {
            CompressedFormat::Astc(block) => block.extent(),
            _ => (4, 4),
        }
    }

    /// Whether the format has an sRGB variant; BC5's two channels exist only as data.
    pub fn has_srgb(self) -> bool {
        self != CompressedFormat::Bc5RgUnorm
    }
}

/// Block-compressed mip chain from a KTX2 container, stored or transcoded.
#[derive(Clone, Debug)]
pub struct CompressedTexture {
    pub format: CompressedFormat,
    /// Block data per mip level, level 0 first.
    pub mips: Vec<Vec<u8>>,
    /// Colour space the KTX2 vkFormat declares (`None` for data formats); only warns on mismatch.
    pub declared_srgb: Option<bool>,
    /// The Basis KTX2 these mips came from, so an adapter without BC can transcode it to ETC2 or ASTC.
    pub basis_source: Option<Arc<[u8]>>,
}

/// Decoded RGBA8 texture, or a compressed payload.
#[derive(Clone, Debug)]
pub struct CpuTexture {
    pub width: u32,
    pub height: u32,
    /// Empty when `compressed` is set.
    pub rgba8: Vec<u8>,
    pub compressed: Option<CompressedTexture>,
}

/// A texture reference as a material uses it: image + sampler + color space.
#[derive(Clone, Debug)]
pub struct CpuTextureRef {
    pub texture: Arc<CpuTexture>,
    pub sampler: CpuSampler,
    pub srgb: bool,
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub enum AlphaMode {
    Opaque,
    /// Fragments with alpha below the cutoff are discarded.
    Mask(f32),
    /// Sorted back-to-front, alpha-blended, no depth writes.
    Blend,
}

/// `surface_lighting.slang`'s `PLAIN_DIELECTRIC`: an index of refraction of 1.5 and no KHR_materials_specular.
pub const PLAIN_DIELECTRIC: [f32; 4] = [0.04, 0.04, 0.04, 1.0];

/// KHR_materials_ior's index of refraction under KHR_materials_specular's factor and colour. An index of 0 stands for
/// an infinite one, as that extension says: everything is reflected head on.
#[must_use]
pub fn dielectric_reflectance(ior: f32, specular: f32, color: [f32; 3]) -> [f32; 4] {
    let specular = specular.clamp(0.0, 1.0);
    let head_on = if ior == 0.0 {
        1.0
    } else {
        ((ior.max(1.0) - 1.0) / (ior.max(1.0) + 1.0)).powi(2)
    };
    let [r, g, b] = color.map(|c| (head_on * c.max(0.0)).min(1.0) * specular);
    [r, g, b, specular]
}

/// KHR_materials_ior and KHR_materials_specular as the file states them; the defaults are a material without either.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpecularFactors {
    /// 0 stands for an infinite one, as the extension says.
    pub ior: f32,
    pub factor: f32,
    pub color: [f32; 3],
}

impl Default for SpecularFactors {
    fn default() -> Self {
        Self {
            ior: 1.5,
            factor: 1.0,
            color: [1.0; 3],
        }
    }
}

impl SpecularFactors {
    /// [`CpuMaterial::dielectric`] of these factors.
    #[must_use]
    pub fn reflectance(&self) -> [f32; 4] {
        if *self == Self::default() {
            return PLAIN_DIELECTRIC;
        }
        dielectric_reflectance(self.ior, self.factor, self.color)
    }
}

/// What the KHR_materials extensions lay on a material or do to its highlight: factors in 0 to 1, and an angle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MaterialLayers {
    /// KHR_materials_clearcoat: how much of the surface the coat covers, and the coat's own roughness.
    pub clearcoat: f32,
    pub clearcoat_roughness: f32,
    /// KHR_materials_sheen: the linear colour of a cloth's fibres, black without them, and their roughness.
    pub sheen_color: [f32; 3],
    pub sheen_roughness: f32,
    /// KHR_materials_anisotropy: how far highlights stretch, and which way: radians counter-clockwise from the tangent.
    pub anisotropy: f32,
    pub anisotropy_rotation: f32,
    /// KHR_materials_transmission: the share of the light a diffuse surface would scatter that goes through instead.
    pub transmission: f32,
    /// KHR_materials_volume: how thick the body below the surface is, in its mesh's units; 0 for a thin wall.
    pub thickness: f32,
    /// What is left of white light after `attenuation_distance` inside, in the scene's units; 0 stands for an infinite one.
    pub attenuation_color: [f32; 3],
    pub attenuation_distance: f32,
    /// KHR_materials_dispersion: how far the body spreads the colours it bends, as 20 over its Abbe number.
    pub dispersion: f32,
    /// KHR_materials_iridescence: how much of the highlight a thin film on the base gives its colours.
    pub iridescence: f32,
    /// The film's index of refraction, and how many nanometres thick it is.
    pub iridescence_ior: f32,
    pub iridescence_thickness: f32,
}

/// The darkest attenuation colour a volume is worked out for: a black one would absorb without end.
const LEAST_ATTENUATION: f32 = 1e-6;

impl MaterialLayers {
    /// No extension: the material draws as it always did.
    pub const NONE: Self = Self {
        clearcoat: 0.0,
        clearcoat_roughness: 0.0,
        sheen_color: [0.0; 3],
        sheen_roughness: 0.0,
        anisotropy: 0.0,
        anisotropy_rotation: 0.0,
        transmission: 0.0,
        thickness: 0.0,
        attenuation_color: [1.0; 3],
        attenuation_distance: 0.0,
        dispersion: 0.0,
        iridescence: 0.0,
        iridescence_ior: 1.3,
        iridescence_thickness: 400.0,
    };

    /// The first row `surface_lighting.slang`'s `material_layers` reads in every renderer.
    #[must_use]
    pub fn lobes(&self) -> [f32; 4] {
        [
            self.clearcoat,
            self.clearcoat_roughness,
            self.anisotropy,
            self.anisotropy_rotation,
        ]
    }

    /// The second row: the sheen's colour and its roughness.
    #[must_use]
    pub fn sheen(&self) -> [f32; 4] {
        let [r, g, b] = self.sheen_color;
        [r, g, b, self.sheen_roughness]
    }

    /// `transmission.slang`'s `lay_glass` first row: transmission, the index it bends light by, the thickness and the dispersion.
    #[must_use]
    pub fn glass(&self, ior: f32) -> [f32; 4] {
        // An infinite index mirrors all light, so nothing is left to bend.
        [
            self.transmission,
            ior.max(1.0),
            self.thickness,
            self.dispersion,
        ]
    }

    /// The second row: how much of each colour a unit of the volume absorbs (Beer and Lambert).
    #[must_use]
    pub fn absorption(&self) -> [f32; 4] {
        if self.thickness <= 0.0 || self.attenuation_distance <= 0.0 {
            return [0.0; 4];
        }
        let [r, g, b] = self.attenuation_color.map(|left| {
            // Not minus zero, which would tell two like materials apart.
            (-left.clamp(LEAST_ATTENUATION, 1.0).ln() / self.attenuation_distance).max(0.0)
        });
        [r, g, b, 0.0]
    }

    /// `thin_film.slang`'s `lay_film` row: how much of the film shows, its index and its nanometres.
    #[must_use]
    pub fn film(&self) -> [f32; 4] {
        let index = self.iridescence_ior.max(1.0);
        [self.iridescence, index, self.iridescence_thickness, 0.0]
    }

    /// Whether anything lies on the material: `surface_lighting.slang`'s `has_layers`.
    #[must_use]
    pub fn any(&self) -> bool {
        self.clearcoat > 0.0
            || self.anisotropy > 0.0
            || self.transmission > 0.0
            || self.iridescence > 0.0
            || self.sheen_color.iter().any(|&channel| channel > 0.0)
    }
}

#[derive(Clone, Debug)]
pub struct CpuMaterial {
    /// The file's, empty for one without.
    pub name: Arc<str>,
    pub base_color: [f32; 4],
    /// KHR_texture_transform as two affine rows, per slot because glTF scopes it to `textureInfo`.
    pub base_uv_transform: [[f32; 3]; 2],
    pub mr_uv_transform: [[f32; 3]; 2],
    pub normal_uv_transform: [[f32; 3]; 2],
    pub emissive_uv_transform: [[f32; 3]; 2],
    pub occlusion_uv_transform: [[f32; 3]; 2],
    /// Slots on TEXCOORD_1, bits 0-4: base, MR, normal, emissive, occlusion; texCoord >= 2 uses UV0.
    pub uv_set_mask: u32,
    pub alpha_mode: AlphaMode,
    pub metallic_factor: f32,
    pub roughness_factor: f32,
    pub emissive_factor: [f32; 3],
    pub occlusion_strength: f32,
    pub normal_scale: f32,
    /// What a dielectric reflects: rgb head on, a at grazing angles ([`dielectric_reflectance`]).
    pub dielectric: [f32; 4],
    /// What `dielectric` was worked out from, which an editor shows; of it only glass draws with the index, which bends light.
    pub specular: SpecularFactors,
    pub layers: MaterialLayers,
    pub double_sided: bool,
    /// KHR_materials_unlit: flat base color, ignoring lights, IBL and shadows.
    pub unlit: bool,
    pub base_color_texture: Option<CpuTextureRef>,
    pub metallic_roughness_texture: Option<CpuTextureRef>,
    pub normal_texture: Option<CpuTextureRef>,
    pub emissive_texture: Option<CpuTextureRef>,
    pub occlusion_texture: Option<CpuTextureRef>,
}

impl Default for CpuMaterial {
    fn default() -> Self {
        Self {
            name: Arc::default(),
            base_color: [1.0, 1.0, 1.0, 1.0],
            base_uv_transform: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            mr_uv_transform: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            normal_uv_transform: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            emissive_uv_transform: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            occlusion_uv_transform: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            uv_set_mask: 0,
            alpha_mode: AlphaMode::Opaque,
            metallic_factor: 1.0,
            roughness_factor: 1.0,
            emissive_factor: [0.0, 0.0, 0.0],
            occlusion_strength: 1.0,
            normal_scale: 1.0,
            dielectric: PLAIN_DIELECTRIC,
            specular: SpecularFactors::default(),
            layers: MaterialLayers::NONE,
            double_sided: false,
            unlit: false,
            base_color_texture: None,
            metallic_roughness_texture: None,
            normal_texture: None,
            emissive_texture: None,
            occlusion_texture: None,
        }
    }
}

/// Punctual light (KHR_lights_punctual), world-space.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum CpuLightKind {
    Point,
    /// Cosines of the inner/outer cone angles.
    Spot {
        cos_inner: f32,
        cos_outer: f32,
    },
    Directional,
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct CpuLight {
    pub kind: CpuLightKind,
    pub color: [f32; 3],
    pub intensity: f32,
    /// 0 = unbounded.
    pub range: f32,
    pub position: [f32; 3],
    /// Direction the light POINTS (spot/directional).
    pub direction: [f32; 3],
    /// Index into `CpuScene::nodes` whose world transform poses the light; `None` keeps it fixed.
    pub node: Option<usize>,
}

impl CpuLight {
    /// Places the light at `world`'s origin, pointing down its -Z axis, as glTF poses a light by its node.
    pub fn pose_at(&mut self, world: Mat4) {
        self.position = world.transform_point3(Vec3::ZERO).to_array();
        self.direction = world
            .transform_vector3(Vec3::NEG_Z)
            .normalize_or_zero()
            .to_array();
    }
}

/// A scene-graph node with its local TRS (animation targets these).
#[derive(Clone, Debug, PartialEq)]
pub struct CpuNode {
    pub parent: Option<usize>,
    pub translation: Vec3,
    pub rotation: Quat,
    pub scale: Vec3,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ChannelValues {
    Translation(Vec<Vec3>),
    Rotation(Vec<Quat>),
    Scale(Vec<Vec3>),
    /// Morph weights flattened, `num_targets` per keyframe (x3 under CubicSpline).
    MorphWeights(Vec<f32>),
}

/// glTF keyframe interpolation; `CubicSpline` stores in-tangent, value, out-tangent per keyframe.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Interpolation {
    #[default]
    Linear,
    Step,
    CubicSpline,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CpuAnimationChannel {
    pub node: usize,
    /// Keyframe times (seconds), ascending.
    pub times: Vec<f32>,
    pub values: ChannelValues,
    /// Interpolation between keyframes; `CubicSpline` makes `values` 3x as long as `times`.
    pub interpolation: Interpolation,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CpuAnimation {
    pub name: String,
    pub duration: f32,
    pub channels: Vec<CpuAnimationChannel>,
}

/// A glTF 2.0 camera projection; an enum so an orthographic camera cannot pose as perspective.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CpuCameraProjection {
    Perspective {
        yfov_rad: f32,
        znear: f32,
        /// `None` for an infinite projection.
        zfar: Option<f32>,
    },
    Orthographic {
        xmag: f32,
        ymag: f32,
        znear: f32,
        zfar: f32,
    },
}

impl CpuCameraProjection {
    /// Right-handed, `[0,1]`-depth projection matching `OrbitCamera::projection`'s clip space.
    pub fn matrix(&self, aspect_ratio: f32) -> Mat4 {
        match *self {
            CpuCameraProjection::Perspective {
                yfov_rad,
                znear,
                zfar,
            } => match zfar {
                Some(zfar) => clip::perspective(yfov_rad, aspect_ratio, znear, zfar),
                None => clip::perspective_infinite(yfov_rad, aspect_ratio, znear),
            },
            CpuCameraProjection::Orthographic {
                xmag,
                ymag,
                znear,
                zfar,
            } => clip::orthographic(-xmag, xmag, -ymag, ymag, znear, zfar),
        }
    }
}

/// A camera authored in the glTF file.
#[derive(Clone, Debug)]
pub struct CpuCamera {
    pub name: Option<String>,
    /// Index into `CpuScene::nodes` (its world transform is the camera pose).
    pub node: usize,
    pub projection: CpuCameraProjection,
}

/// A glTF skin: joint nodes plus their inverse bind matrices.
#[derive(Clone, Debug, PartialEq)]
pub struct CpuSkin {
    pub joints: Vec<usize>,
    pub inverse_bind_matrices: Vec<Mat4>,
}

/// One drawable: an indexed triangle list with a world transform and material.
#[derive(Clone, Debug)]
pub struct CpuPrimitive {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
    /// The node's world transform; identity for a skinned primitive, whose node's transform glTF ignores.
    pub transform: Mat4,
    /// Index into `CpuScene::nodes` when in the scene graph, so animation can retarget it.
    pub node_index: Option<usize>,
    /// Index into `CpuScene::skins` for skinned primitives.
    pub skin_index: Option<usize>,
    pub material: CpuMaterial,
    /// glTF morph targets; empty for meshes without morphing.
    pub morph_targets: Vec<MorphTarget>,
    /// Current morph weights, one per target; seeded from the mesh defaults, animatable.
    pub morph_weights: Vec<f32>,
}

/// One glTF morph target's per-vertex deltas; tangent deltas are vec3 and never touch `w`.
#[derive(Clone, Debug, Default)]
pub struct MorphTarget {
    pub position_deltas: Vec<Vec3>,
    pub normal_deltas: Vec<Vec3>,
    pub tangent_deltas: Vec<Vec3>,
}

/// Blends morph targets into a fresh buffer, so the base survives for the next frame's weights.
pub fn blend_morph_targets(
    base: &[Vertex],
    targets: &[MorphTarget],
    weights: &[f32],
) -> Vec<Vertex> {
    let mut out = base.to_vec();
    for (target, &w) in targets.iter().zip(weights) {
        if w == 0.0 {
            continue;
        }
        for (v, delta) in target.position_deltas.iter().enumerate() {
            if let Some(vert) = out.get_mut(v) {
                vert.position[0] += w * delta.x;
                vert.position[1] += w * delta.y;
                vert.position[2] += w * delta.z;
            }
        }
        for (v, delta) in target.normal_deltas.iter().enumerate() {
            if let Some(vert) = out.get_mut(v) {
                vert.normal[0] += w * delta.x;
                vert.normal[1] += w * delta.y;
                vert.normal[2] += w * delta.z;
            }
        }
        // Tangent xyz only: w is the handedness, and glTF morph tangents are vec3.
        for (v, delta) in target.tangent_deltas.iter().enumerate() {
            if let Some(vert) = out.get_mut(v) {
                vert.tangent[0] += w * delta.x;
                vert.tangent[1] += w * delta.y;
                vert.tangent[2] += w * delta.z;
            }
        }
    }
    // Re-normalize any normals we touched.
    if targets.iter().any(|t| !t.normal_deltas.is_empty()) {
        for vert in &mut out {
            let n = Vec3::from_array(vert.normal);
            let len = n.length();
            if len > 1e-6 {
                vert.normal = (n / len).to_array();
            }
        }
    }
    // Same for tangents, preserving the handedness in w.
    if targets.iter().any(|t| !t.tangent_deltas.is_empty()) {
        for vert in &mut out {
            let t = Vec3::new(vert.tangent[0], vert.tangent[1], vert.tangent[2]);
            let len = t.length();
            if len > 1e-6 {
                let n = t / len;
                vert.tangent[0] = n.x;
                vert.tangent[1] = n.y;
                vert.tangent[2] = n.z;
            }
        }
    }
    out
}

#[derive(Clone, Debug, Default)]
pub struct CpuScene {
    pub primitives: Vec<CpuPrimitive>,
    pub lights: Vec<CpuLight>,
    /// Each light's name in the file, or its node's; shorter than `lights` where nobody named them.
    pub light_names: Vec<Arc<str>>,
    pub nodes: Vec<CpuNode>,
    pub animations: Vec<CpuAnimation>,
    pub skins: Vec<CpuSkin>,
    pub cameras: Vec<CpuCamera>,
}

impl CpuScene {
    /// World transforms for all nodes from their current local TRS.
    pub fn compute_world_transforms(nodes: &[CpuNode]) -> Vec<Mat4> {
        let mut world = vec![Mat4::IDENTITY; nodes.len()];
        let mut done = vec![false; nodes.len()];
        // Iterative: recursion overflowed the stack on a deep chain, and aborts are uncatchable.
        let mut on_chain = vec![false; nodes.len()];
        let mut chain = Vec::new();
        for start in 0..nodes.len() {
            // Up to a resolved ancestor or a root; a parent cycle ends at its first repeat.
            let mut parent_world = Mat4::IDENTITY;
            let mut cursor = Some(start);
            while let Some(i) = cursor.filter(|&i| i < nodes.len()) {
                if done[i] {
                    parent_world = world[i];
                    break;
                }
                if on_chain[i] {
                    break;
                }
                on_chain[i] = true;
                chain.push(i);
                cursor = nodes[i].parent;
            }
            while let Some(i) = chain.pop() {
                on_chain[i] = false;
                let local = local_transform(&nodes[i]);
                // Finite inputs can still yield NaN through a degenerate rotation; that node restarts the chain.
                parent_world = if local.is_finite() {
                    parent_world * local
                } else {
                    Mat4::IDENTITY
                };
                world[i] = parent_world;
                done[i] = true;
            }
        }
        world
    }
}

/// [`CpuScene::take_sun`] over a light list of its own, as the flat loader collects one.
pub(crate) fn take_sun(lights: &mut Vec<CpuLight>, names: &mut Vec<Arc<str>>) -> Option<CpuLight> {
    let index = sun_index(lights)?;
    // The names stay beside the lights that are left.
    if index < names.len() {
        names.remove(index);
    }
    let mut sun = lights.remove(index);
    sun.direction = Vec3::from_array(sun.direction).try_normalize()?.to_array();
    Some(sun)
}

fn sun_index(lights: &[CpuLight]) -> Option<usize> {
    let mut lights = lights.iter();
    lights.position(|light| matches!(light.kind, CpuLightKind::Directional))
}

/// A node's local matrix; non-finite inputs would NaN every descendant through the product.
/// Zero scale stays: it is how exporters hide a node, and the singular product is still finite.
fn local_transform(node: &CpuNode) -> Mat4 {
    let translation = if node.translation.is_finite() {
        node.translation
    } else {
        Vec3::ZERO
    };
    let scale = if node.scale.is_finite() {
        node.scale
    } else {
        Vec3::ONE
    };
    let rotation = if node.rotation.is_finite() {
        node.rotation
    } else {
        Quat::IDENTITY
    };
    Mat4::from_scale_rotation_translation(scale, rotation, translation)
}

impl CpuScene {
    /// Takes the first directional light out of `lights`: both renderers draw it as their Sun, which casts the shadows.
    /// It comes with a unit direction, or not at all when its node leaves it none, which no renderer may adopt.
    pub fn take_sun(&mut self) -> Option<CpuLight> {
        take_sun(&mut self.lights, &mut self.light_names)
    }

    pub fn vertex_count(&self) -> usize {
        self.primitives.iter().map(|p| p.vertices.len()).sum()
    }

    pub fn triangle_count(&self) -> usize {
        self.primitives.iter().map(|p| p.indices.len() / 3).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vert(pos: [f32; 3]) -> Vertex {
        Vertex {
            position: pos,
            normal: [0.0, 0.0, 1.0],
            uv: [0.0, 0.0],
            tangent: [0.0; 4],
            joints: [0.0; 4],
            weights: [0.0; 4],
            color: [1.0, 1.0, 1.0, 1.0],
            uv1: [0.0, 0.0],
        }
    }

    #[test]
    fn morph_zero_weight_returns_the_base() {
        let base = vec![vert([0.0, 0.0, 0.0]), vert([1.0, 0.0, 0.0])];
        let t = MorphTarget {
            position_deltas: vec![Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, 2.0, 0.0)],
            normal_deltas: vec![],
            tangent_deltas: vec![],
        };
        let out = blend_morph_targets(&base, &[t], &[0.0]);
        assert_eq!(out[0].position, base[0].position);
        assert_eq!(out[1].position, base[1].position);
    }

    #[test]
    fn morph_full_weight_adds_the_delta() {
        let base = vec![vert([0.0, 0.0, 0.0])];
        let t = MorphTarget {
            position_deltas: vec![Vec3::new(0.0, 10.0, 0.0)],
            normal_deltas: vec![],
            tangent_deltas: vec![],
        };
        let out = blend_morph_targets(&base, &[t], &[1.0]);
        assert!(
            (out[0].position[1] - 10.0).abs() < 1e-5,
            "got {:?}",
            out[0].position
        );
    }

    #[test]
    fn morph_two_targets_accumulate_at_their_weights() {
        let base = vec![vert([0.0, 0.0, 0.0])];
        let t1 = MorphTarget {
            position_deltas: vec![Vec3::new(4.0, 0.0, 0.0)],
            normal_deltas: vec![],
            tangent_deltas: vec![],
        };
        let t2 = MorphTarget {
            position_deltas: vec![Vec3::new(0.0, 8.0, 0.0)],
            normal_deltas: vec![],
            tangent_deltas: vec![],
        };
        // 0.5*4 = 2.0 on x, 0.25*8 = 2.0 on y.
        let out = blend_morph_targets(&base, &[t1, t2], &[0.5, 0.25]);
        assert!(
            (out[0].position[0] - 2.0).abs() < 1e-5 && (out[0].position[1] - 2.0).abs() < 1e-5,
            "got {:?}",
            out[0].position
        );
    }

    #[test]
    fn a_cyclic_parent_chain_terminates_instead_of_overflowing_the_stack() {
        // A parent cycle must terminate with finite transforms, not overflow the stack.
        let node = |parent| CpuNode {
            parent,
            translation: Vec3::new(1.0, 0.0, 0.0),
            rotation: Quat::IDENTITY,
            scale: Vec3::ONE,
        };
        // 0 -> 1 -> 0, plus a node that parents itself.
        let nodes = vec![node(Some(1)), node(Some(0)), node(Some(2))];
        let world = CpuScene::compute_world_transforms(&nodes);
        assert_eq!(world.len(), 3);
        for (i, m) in world.iter().enumerate() {
            assert!(
                m.is_finite(),
                "node {i} transform must be finite, got {m:?}"
            );
        }
    }

    #[test]
    fn a_deep_parent_chain_resolves_without_overflowing_the_stack() {
        // Leaf first, root last: resolving node 0 walks all levels, one stack frame each if recursive.
        const DEPTH: usize = 100_000;
        let nodes: Vec<CpuNode> = (0..DEPTH)
            .map(|i| CpuNode {
                parent: (i + 1 < DEPTH).then_some(i + 1),
                translation: Vec3::new(0.0, 1.0, 0.0),
                rotation: Quat::IDENTITY,
                scale: Vec3::ONE,
            })
            .collect();
        let world = CpuScene::compute_world_transforms(&nodes);
        let leaf = world[0].transform_point3(Vec3::ZERO);
        assert_eq!(leaf.y, DEPTH as f32, "every level adds its translation");
    }

    #[test]
    fn an_out_of_range_parent_index_does_not_panic() {
        let nodes = vec![CpuNode {
            parent: Some(99),
            translation: Vec3::ZERO,
            rotation: Quat::IDENTITY,
            scale: Vec3::ONE,
        }];
        let world = CpuScene::compute_world_transforms(&nodes);
        assert!(world[0].is_finite());
    }

    #[test]
    fn a_zero_scale_node_stays_hidden_and_finite() {
        // Blender's Hide sets scale 0; the degenerate matrix must stay finite and keep its children hidden.
        let nodes = vec![
            CpuNode {
                parent: None,
                translation: Vec3::new(1.0, 2.0, 3.0),
                rotation: Quat::IDENTITY,
                scale: Vec3::ZERO,
            },
            node(Some(0), Vec3::new(5.0, 0.0, 0.0)),
        ];
        let world = CpuScene::compute_world_transforms(&nodes);
        for (i, m) in world.iter().enumerate() {
            assert!(m.is_finite(), "node {i} must stay finite, got {m:?}");
        }
        assert_eq!(
            world[0].x_axis.length(),
            0.0,
            "a zero scale must not become 1"
        );
        // The child collapses onto the hidden parent's origin: X and the origin land on one point.
        let child_origin = world[1].transform_point3(Vec3::ZERO);
        let child_x = world[1].transform_point3(Vec3::X);
        assert_eq!(child_origin, Vec3::new(1.0, 2.0, 3.0));
        assert_eq!(
            child_x, child_origin,
            "a hidden parent's child must collapse too"
        );
    }

    #[test]
    fn a_nan_translation_produces_a_finite_identity_transform() {
        let nodes = vec![CpuNode {
            parent: None,
            translation: Vec3::splat(f32::NAN),
            rotation: Quat::IDENTITY,
            scale: Vec3::ONE,
        }];
        let world = CpuScene::compute_world_transforms(&nodes);
        assert!(
            world[0].is_finite(),
            "NaN input must not NaN the output, got {:?}",
            world[0]
        );
    }

    #[test]
    fn a_non_finite_scale_produces_a_finite_transform() {
        let nodes = vec![CpuNode {
            parent: None,
            translation: Vec3::ONE,
            rotation: Quat::IDENTITY,
            scale: Vec3::splat(f32::INFINITY),
        }];
        let world = CpuScene::compute_world_transforms(&nodes);
        assert!(
            world[0].is_finite(),
            "infinite scale must not NaN the output"
        );
    }

    #[test]
    fn morph_tangents_blend_and_keep_their_handedness() {
        // Tangent deltas must never touch w; a flipped w mirrors normal-mapped lighting.
        let mut base = vert([0.0, 0.0, 0.0]);
        base.tangent = [1.0, 0.0, 0.0, -1.0];
        let t = MorphTarget {
            position_deltas: vec![],
            normal_deltas: vec![],
            tangent_deltas: vec![Vec3::new(0.0, 1.0, 0.0)],
        };
        let out = blend_morph_targets(&[base], &[t], &[1.0]);
        let tan = Vec3::new(out[0].tangent[0], out[0].tangent[1], out[0].tangent[2]);
        // (1,0,0) + (0,1,0) normalized = (1/sqrt2, 1/sqrt2, 0).
        let d = std::f32::consts::FRAC_1_SQRT_2;
        assert!(
            (tan.length() - 1.0).abs() < 1e-5,
            "tangent must be unit, got {tan:?}"
        );
        assert!(
            (tan.x - d).abs() < 1e-4 && (tan.y - d).abs() < 1e-4,
            "tangent should rotate toward +Y, got {tan:?}"
        );
        assert_eq!(out[0].tangent[3], -1.0, "handedness w must be preserved");
    }

    #[test]
    fn morph_normals_are_renormalized() {
        let mut base = vert([0.0, 0.0, 0.0]);
        base.normal = [1.0, 0.0, 0.0];
        let t = MorphTarget {
            position_deltas: vec![],
            normal_deltas: vec![Vec3::new(0.0, 1.0, 0.0)],
            tangent_deltas: vec![],
        };
        let out = blend_morph_targets(&[base], &[t], &[1.0]);
        let n = Vec3::from_array(out[0].normal);
        assert!(
            (n.length() - 1.0).abs() < 1e-5,
            "normal must be unit, got {n:?}"
        );
    }

    fn node(parent: Option<usize>, translation: Vec3) -> CpuNode {
        CpuNode {
            parent,
            translation,
            rotation: Quat::IDENTITY,
            scale: Vec3::ONE,
        }
    }

    #[test]
    fn root_node_world_equals_its_local_transform() {
        let nodes = vec![node(None, Vec3::new(1.0, 2.0, 3.0))];
        let world = CpuScene::compute_world_transforms(&nodes);
        let p = world[0].transform_point3(Vec3::ZERO);
        assert!((p - Vec3::new(1.0, 2.0, 3.0)).length() < 1e-5, "got {p:?}");
    }

    #[test]
    fn child_transform_composes_with_its_parent() {
        // Parent +10 X, child +5 Y: the child's origin lands at (10, 5, 0).
        let nodes = vec![
            node(None, Vec3::new(10.0, 0.0, 0.0)),
            node(Some(0), Vec3::new(0.0, 5.0, 0.0)),
        ];
        let world = CpuScene::compute_world_transforms(&nodes);
        let p = world[1].transform_point3(Vec3::ZERO);
        assert!((p - Vec3::new(10.0, 5.0, 0.0)).length() < 1e-5, "got {p:?}");
    }

    #[test]
    fn resolves_correctly_when_a_child_precedes_its_parent_in_the_array() {
        // Child before parent in the array: a single forward pass would get this wrong.
        let nodes = vec![
            node(Some(1), Vec3::new(0.0, 0.0, 2.0)), // child first
            node(None, Vec3::new(1.0, 0.0, 0.0)),    // parent second
        ];
        let world = CpuScene::compute_world_transforms(&nodes);
        let child = world[0].transform_point3(Vec3::ZERO);
        assert!(
            (child - Vec3::new(1.0, 0.0, 2.0)).length() < 1e-5,
            "got {child:?}"
        );
    }

    fn light(kind: CpuLightKind, direction: [f32; 3]) -> CpuLight {
        CpuLight {
            kind,
            color: [1.0, 0.9, 0.76],
            intensity: 4098.0,
            range: 0.0,
            position: [0.0; 3],
            direction,
            node: None,
        }
    }

    #[test]
    fn the_first_directional_light_is_taken_as_the_sun_and_the_rest_stay() {
        let mut scene = CpuScene {
            lights: vec![
                light(CpuLightKind::Point, [0.0, -1.0, 0.0]),
                light(CpuLightKind::Directional, [0.0, -2.0, 0.0]),
                light(CpuLightKind::Directional, [1.0, 0.0, 0.0]),
            ],
            light_names: ["lamp", "sun", "moon"].map(Arc::from).to_vec(),
            ..CpuScene::default()
        };
        let sun = scene.take_sun().expect("a directional light");
        assert_eq!(sun.direction, [0.0, -1.0, 0.0], "normalized");
        assert_eq!(
            sun.intensity, 4098.0,
            "the file's lux, which each renderer ignores"
        );
        assert_eq!(scene.lights.len(), 2);
        assert!(matches!(scene.lights[0].kind, CpuLightKind::Point));
        assert!(matches!(scene.lights[1].kind, CpuLightKind::Directional));
        assert_eq!(scene.light_names, ["lamp", "moon"].map(Arc::from));
        assert!(take_sun(
            &mut vec![light(CpuLightKind::Point, [0.0; 3])],
            &mut Vec::new()
        )
        .is_none());
    }

    #[test]
    fn a_sun_without_a_direction_is_dropped_not_adopted() {
        // A node that scales the light to nothing: neither renderer may adopt a made-up direction.
        let mut lights = vec![
            light(CpuLightKind::Directional, [0.0; 3]),
            light(CpuLightKind::Directional, [0.0, -1.0, 0.0]),
        ];
        assert!(take_sun(&mut lights, &mut Vec::new()).is_none());
        assert_eq!(
            lights.len(),
            1,
            "taken out all the same; the next one stays a light"
        );
        let mut nan = vec![light(CpuLightKind::Directional, [f32::NAN, 0.0, 0.0])];
        assert!(take_sun(&mut nan, &mut Vec::new()).is_none());
    }

    #[test]
    fn three_level_chain_accumulates() {
        let nodes = vec![
            node(None, Vec3::new(1.0, 0.0, 0.0)),
            node(Some(0), Vec3::new(1.0, 0.0, 0.0)),
            node(Some(1), Vec3::new(1.0, 0.0, 0.0)),
        ];
        let world = CpuScene::compute_world_transforms(&nodes);
        let leaf = world[2].transform_point3(Vec3::ZERO);
        assert!(
            (leaf - Vec3::new(3.0, 0.0, 0.0)).length() < 1e-5,
            "got {leaf:?}"
        );
    }
}
