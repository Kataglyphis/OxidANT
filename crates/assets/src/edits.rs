//! What an editor may change of a loaded scene while it is open: its materials' factors and its lights.
//!
//! [`EditableScene`] is what the file says, [`SceneEdits`] what the editor holds against it. A value that stands where the
//! file has it goes back to the file's own bits, so taking an edit back gives the first picture again.

use std::collections::{BTreeMap, HashMap};
use std::ops::RangeInclusive;

use crate::scene::{
    dielectric_reflectance, AlphaMode, CpuLight, CpuLightKind, CpuMaterial, CpuScene,
    CpuTextureRef, MaterialLayers,
};

mod flat;
mod rows;
#[cfg(test)]
mod tests;

pub use flat::LightFactors;
pub use rows::{Control, EditRow};

/// Colour channels, opacity and every factor glTF bounds.
pub const UNIT_RANGE: RangeInclusive<f32> = 0.0..=1.0;
/// From air to past diamond.
pub const IOR_RANGE: RangeInclusive<f32> = 1.0..=3.0;
/// Radians counter-clockwise from the tangent.
pub const ROTATION_RANGE: RangeInclusive<f32> = 0.0..=std::f32::consts::TAU;
/// Degrees from a spot light's axis to its edge.
pub const OUTER_CONE_RANGE: RangeInclusive<f32> = 0.5..=90.0;
/// The least degrees a spot takes to fade: its file has the inner cone within the outer one, and the shader divides by it.
const LEAST_FADE: f32 = 0.1;

/// The names of [`EditableMaterial::textures`]' slots.
pub const TEXTURE_SLOTS: [&str; 5] = [
    "Base color",
    "Metallic-roughness",
    "Normal",
    "Emissive",
    "Occlusion",
];

/// A material as an editor shows it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MaterialValues {
    /// Linear, with the opacity.
    pub base_color: [f32; 4],
    /// The alpha below which a cut-out material is gone, and 0 for every other alpha mode. A texture's smaller levels keep
    /// the coverage that the file's cutoff gives.
    pub alpha_cutoff: f32,
    pub metallic: f32,
    pub roughness: f32,
    /// The colour with its brightest channel at 1 where the file's light is brighter than that.
    pub emissive: [f32; 3],
    pub emissive_strength: f32,
    pub occlusion_strength: f32,
    pub normal_scale: f32,
    /// 0 stands for an infinite one, which only a file states.
    pub ior: f32,
    pub specular: f32,
    pub layers: MaterialLayers,
}

/// The numbers of a material that every renderer's record carries.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MaterialFactors {
    pub base_color: [f32; 4],
    /// Of a cut-out material alone.
    pub alpha_cutoff: f32,
    pub metallic: f32,
    pub roughness: f32,
    pub occlusion_strength: f32,
    pub normal_scale: f32,
    /// The strength folded in.
    pub emissive: [f32; 3],
    /// [`CpuMaterial::dielectric`].
    pub dielectric: [f32; 4],
    /// The index light that goes through bends by.
    pub ior: f32,
    pub layers: MaterialLayers,
}

/// One of the file's materials: all the parts that carry it change together.
#[derive(Clone, Debug, PartialEq)]
pub struct EditableMaterial {
    /// Empty where the file has none.
    pub name: String,
    pub file: MaterialValues,
    pub alpha_mode: AlphaMode,
    pub double_sided: bool,
    pub unlit: bool,
    /// Width and height of each of [`TEXTURE_SLOTS`]' pictures.
    pub textures: [Option<(u32, u32)>; 5],
    /// How many of the scene's parts carry it.
    pub parts: usize,
    factors: MaterialFactors,
    specular_color: [f32; 3],
}

/// A light as an editor shows it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LightValues {
    /// Linear.
    pub color: [f32; 3],
    /// Candela for a point or a spot, lux for a directional one.
    pub intensity: f32,
    /// 0 for one without a limit.
    pub range: f32,
    /// Degrees from the axis to where a spot begins to fade and to its edge; 0 for every other kind.
    pub inner_deg: f32,
    pub outer_deg: f32,
    /// Whether it shines; every light of a file does.
    pub on: bool,
}

/// One of the file's lights.
#[derive(Clone, Debug, PartialEq)]
pub struct EditableLight {
    /// Empty where the file has none.
    pub name: String,
    pub kind: CpuLightKind,
    pub file: LightValues,
}

/// What of a loaded scene can be edited, as its file has it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EditableScene {
    pub materials: Vec<EditableMaterial>,
    pub lights: Vec<EditableLight>,
    /// Each part's place in `materials`.
    material_of: Vec<usize>,
}

/// An editor's values in place of the file's; empty for a scene as loaded.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SceneEdits {
    materials: BTreeMap<usize, MaterialValues>,
    lights: BTreeMap<usize, LightValues>,
    /// The Sun's own values are the renderer's settings.
    sun_off: bool,
}

/// `value` within `range`. The file's own stays whatever it is, and so it is for a value that is no number.
fn held(value: f32, file: f32, range: &RangeInclusive<f32>) -> f32 {
    if value == file || !value.is_finite() {
        file
    } else {
        value.clamp(*range.start(), *range.end())
    }
}

fn held_all<const N: usize>(
    values: [f32; N],
    file: [f32; N],
    range: &RangeInclusive<f32>,
) -> [f32; N] {
    std::array::from_fn(|i| held(values[i], file[i], range))
}

/// From 0 to `most`, or to four times what the file has.
fn up_from(file: f32, most: f32) -> RangeInclusive<f32> {
    0.0..=most.max(4.0 * file)
}

/// Degrees from the axis to where a spot whose edge is at `outer_deg` begins to fade.
pub fn inner_cone_range(outer_deg: f32) -> RangeInclusive<f32> {
    0.0..=(outer_deg - LEAST_FADE).max(0.0)
}

/// What a material of `mode` holds as its cutoff.
fn cutoff_of(mode: AlphaMode) -> f32 {
    match mode {
        AlphaMode::Mask(cutoff) => cutoff,
        AlphaMode::Opaque | AlphaMode::Blend => 0.0,
    }
}

/// A light that is brighter than 1 as a colour and its strength.
fn split_emissive(factor: [f32; 3]) -> ([f32; 3], f32) {
    let brightest = factor.into_iter().fold(0.0, f32::max);
    if brightest > 1.0 && brightest.is_finite() {
        (factor.map(|channel| channel / brightest), brightest)
    } else {
        (factor, 1.0)
    }
}

impl MaterialValues {
    fn of(material: &CpuMaterial) -> Self {
        let (emissive, emissive_strength) = split_emissive(material.emissive_factor);
        Self {
            base_color: material.base_color,
            alpha_cutoff: cutoff_of(material.alpha_mode),
            metallic: material.metallic_factor,
            roughness: material.roughness_factor,
            emissive,
            emissive_strength,
            occlusion_strength: material.occlusion_strength,
            normal_scale: material.normal_scale,
            ior: material.specular.ior,
            specular: material.specular.factor,
            layers: material.layers,
        }
    }

    /// The emissive strengths an editor offers for a material whose file has these values.
    pub fn emissive_strength_range(&self) -> RangeInclusive<f32> {
        up_from(self.emissive_strength, 20.0)
    }

    /// The normal scales an editor offers for a material whose file has these values.
    pub fn normal_scale_range(&self) -> RangeInclusive<f32> {
        up_from(self.normal_scale, 2.0)
    }

    /// The dispersions an editor offers for a material whose file has these values.
    pub fn dispersion_range(&self) -> RangeInclusive<f32> {
        up_from(self.layers.dispersion, 1.0)
    }

    /// The thicknesses an editor offers for a material whose file has these values.
    pub fn thickness_range(&self) -> RangeInclusive<f32> {
        up_from(self.layers.thickness, 1.0)
    }

    /// The attenuation distances an editor offers for a material whose file has these values.
    pub fn attenuation_distance_range(&self) -> RangeInclusive<f32> {
        up_from(self.layers.attenuation_distance, 1.0)
    }

    /// A film's nanometres an editor offers for a material whose file has these values.
    pub fn iridescence_thickness_range(&self) -> RangeInclusive<f32> {
        up_from(self.layers.iridescence_thickness, 1000.0)
    }

    /// The values within their limits, for a material whose file has `file`.
    fn held(&self, file: &Self) -> Self {
        let unit = |value, file| held(value, file, &UNIT_RANGE);
        let (layers, of_file) = (&self.layers, &file.layers);
        Self {
            base_color: held_all(self.base_color, file.base_color, &UNIT_RANGE),
            alpha_cutoff: unit(self.alpha_cutoff, file.alpha_cutoff),
            metallic: unit(self.metallic, file.metallic),
            roughness: unit(self.roughness, file.roughness),
            emissive: held_all(self.emissive, file.emissive, &UNIT_RANGE),
            emissive_strength: held(
                self.emissive_strength,
                file.emissive_strength,
                &file.emissive_strength_range(),
            ),
            occlusion_strength: unit(self.occlusion_strength, file.occlusion_strength),
            normal_scale: held(
                self.normal_scale,
                file.normal_scale,
                &file.normal_scale_range(),
            ),
            ior: held(self.ior, file.ior, &IOR_RANGE),
            specular: unit(self.specular, file.specular),
            layers: MaterialLayers {
                clearcoat: unit(layers.clearcoat, of_file.clearcoat),
                clearcoat_roughness: unit(layers.clearcoat_roughness, of_file.clearcoat_roughness),
                sheen_color: held_all(layers.sheen_color, of_file.sheen_color, &UNIT_RANGE),
                sheen_roughness: unit(layers.sheen_roughness, of_file.sheen_roughness),
                anisotropy: unit(layers.anisotropy, of_file.anisotropy),
                anisotropy_rotation: held(
                    layers.anisotropy_rotation,
                    of_file.anisotropy_rotation,
                    &ROTATION_RANGE,
                ),
                transmission: unit(layers.transmission, of_file.transmission),
                thickness: held(layers.thickness, of_file.thickness, &file.thickness_range()),
                attenuation_color: held_all(
                    layers.attenuation_color,
                    of_file.attenuation_color,
                    &UNIT_RANGE,
                ),
                attenuation_distance: held(
                    layers.attenuation_distance,
                    of_file.attenuation_distance,
                    &file.attenuation_distance_range(),
                ),
                dispersion: held(
                    layers.dispersion,
                    of_file.dispersion,
                    &file.dispersion_range(),
                ),
                iridescence: unit(layers.iridescence, of_file.iridescence),
                iridescence_ior: held(layers.iridescence_ior, of_file.iridescence_ior, &IOR_RANGE),
                iridescence_thickness: held(
                    layers.iridescence_thickness,
                    of_file.iridescence_thickness,
                    &file.iridescence_thickness_range(),
                ),
            },
        }
    }
}

impl MaterialFactors {
    /// The file's own.
    pub fn of(material: &CpuMaterial) -> Self {
        Self {
            base_color: material.base_color,
            alpha_cutoff: cutoff_of(material.alpha_mode),
            metallic: material.metallic_factor,
            roughness: material.roughness_factor,
            occlusion_strength: material.occlusion_strength,
            normal_scale: material.normal_scale,
            emissive: material.emissive_factor,
            dielectric: material.dielectric,
            ior: material.specular.ior,
            layers: material.layers,
        }
    }
}

impl EditableMaterial {
    fn of(material: &CpuMaterial) -> Self {
        let size = |texture: &Option<CpuTextureRef>| {
            let texture = &texture.as_ref()?.texture;
            Some((texture.width, texture.height))
        };
        Self {
            name: material.name.to_string(),
            file: MaterialValues::of(material),
            alpha_mode: material.alpha_mode,
            double_sided: material.double_sided,
            unlit: material.unlit,
            textures: textures_of(material).map(size),
            parts: 0,
            factors: MaterialFactors::of(material),
            specular_color: material.specular.color,
        }
    }

    /// Only a cut-out material has a cutoff.
    pub fn is_cut_out(&self) -> bool {
        matches!(self.alpha_mode, AlphaMode::Mask(_))
    }

    /// Only a normal map has a scale.
    pub fn has_normal_map(&self) -> bool {
        self.textures[2].is_some()
    }

    /// Only an occlusion map has a strength.
    pub fn has_occlusion_map(&self) -> bool {
        self.textures[4].is_some()
    }

    pub fn has_clearcoat(&self) -> bool {
        self.file.layers.clearcoat > 0.0
    }

    pub fn has_sheen(&self) -> bool {
        self.file.layers.sheen_color.iter().any(|&c| c > 0.0)
    }

    pub fn has_anisotropy(&self) -> bool {
        self.file.layers.anisotropy > 0.0
    }

    pub fn has_transmission(&self) -> bool {
        self.file.layers.transmission > 0.0
    }

    /// Only light that goes through a body has a way in it to lose some on.
    pub fn has_volume(&self) -> bool {
        self.has_transmission() && self.file.layers.thickness > 0.0
    }

    pub fn has_dispersion(&self) -> bool {
        self.has_volume() && self.file.layers.dispersion > 0.0
    }

    pub fn has_iridescence(&self) -> bool {
        self.file.layers.iridescence > 0.0
    }

    /// What a renderer draws `values` with; what the file worked out itself stays bit for bit where nothing changed it.
    pub fn factors(&self, values: &MaterialValues) -> MaterialFactors {
        let (file, known) = (&self.file, &self.factors);
        let same_glow =
            values.emissive == file.emissive && values.emissive_strength == file.emissive_strength;
        let same_mirror = values.ior == file.ior && values.specular == file.specular;
        MaterialFactors {
            base_color: values.base_color,
            alpha_cutoff: values.alpha_cutoff,
            metallic: values.metallic,
            roughness: values.roughness,
            occlusion_strength: values.occlusion_strength,
            normal_scale: values.normal_scale,
            emissive: if same_glow {
                known.emissive
            } else {
                values.emissive.map(|c| c * values.emissive_strength)
            },
            dielectric: if same_mirror {
                known.dielectric
            } else {
                dielectric_reflectance(values.ior, values.specular, self.specular_color)
            },
            ior: values.ior,
            layers: values.layers,
        }
    }
}

impl LightValues {
    fn of(light: &CpuLight) -> Self {
        let degrees = |cos: f32| cos.clamp(-1.0, 1.0).acos().to_degrees();
        let (inner_deg, outer_deg) = match light.kind {
            CpuLightKind::Spot {
                cos_inner,
                cos_outer,
            } => (degrees(cos_inner), degrees(cos_outer)),
            CpuLightKind::Point | CpuLightKind::Directional => (0.0, 0.0),
        };
        Self {
            color: light.color,
            intensity: light.intensity,
            range: light.range,
            inner_deg,
            outer_deg,
            on: true,
        }
    }

    /// The intensities an editor offers for a light whose file has these values.
    pub fn intensity_range(&self) -> RangeInclusive<f32> {
        up_from(self.intensity, 100.0)
    }

    /// The ranges an editor offers for a light whose file has these values.
    pub fn range_range(&self) -> RangeInclusive<f32> {
        up_from(self.range, 100.0)
    }

    /// The values within their limits, for a light whose file has `file`; the inner cone gives way to the outer one.
    fn held(&self, file: &Self) -> Self {
        let outer_deg = held(self.outer_deg, file.outer_deg, &OUTER_CONE_RANGE);
        let inner_deg = held(self.inner_deg, file.inner_deg, &inner_cone_range(outer_deg));
        let same_cone = (inner_deg, outer_deg) == (file.inner_deg, file.outer_deg);
        Self {
            color: held_all(self.color, file.color, &UNIT_RANGE),
            intensity: held(self.intensity, file.intensity, &file.intensity_range()),
            range: held(self.range, file.range, &file.range_range()),
            inner_deg: if same_cone {
                inner_deg
            } else {
                inner_deg.min(*inner_cone_range(outer_deg).end())
            },
            outer_deg,
            on: self.on,
        }
    }
}

impl EditableLight {
    pub(crate) fn of(light: &CpuLight, name: &str) -> Self {
        Self {
            name: name.to_owned(),
            kind: light.kind,
            file: LightValues::of(light),
        }
    }

    /// What a renderer draws the light with; one that is off sends nothing.
    fn factors(&self, values: &LightValues) -> LightFactors {
        let mut kind = self.kind;
        if let CpuLightKind::Spot {
            cos_inner,
            cos_outer,
        } = &mut kind
        {
            // A cone as the file has it keeps the file's cosine, which its degrees would miss by a bit.
            if values.inner_deg != self.file.inner_deg {
                *cos_inner = values.inner_deg.to_radians().cos();
            }
            if values.outer_deg != self.file.outer_deg {
                *cos_outer = values.outer_deg.to_radians().cos();
            }
        }
        LightFactors {
            kind,
            color: values.color,
            intensity: if values.on { values.intensity } else { 0.0 },
            range: values.range,
        }
    }

    /// Gives `light` these values and leaves its place, its direction and its node.
    fn apply(&self, values: &LightValues, light: &mut CpuLight) {
        let factors = self.factors(values);
        light.kind = factors.kind;
        light.color = factors.color;
        light.intensity = factors.intensity;
        light.range = factors.range;
    }
}

fn textures_of(material: &CpuMaterial) -> [&Option<CpuTextureRef>; 5] {
    [
        &material.base_color_texture,
        &material.metallic_roughness_texture,
        &material.normal_texture,
        &material.emissive_texture,
        &material.occlusion_texture,
    ]
}

/// Everything a material is, bit for bit: two of the same are one of the file's, or cannot be told apart.
fn identity(material: &CpuMaterial) -> Vec<usize> {
    // Taken apart, so a new field has to say here whether it tells two materials apart.
    let CpuMaterial {
        name: _,
        base_color,
        base_uv_transform,
        mr_uv_transform,
        normal_uv_transform,
        emissive_uv_transform,
        occlusion_uv_transform,
        uv_set_mask,
        alpha_mode,
        metallic_factor,
        roughness_factor,
        emissive_factor,
        occlusion_strength,
        normal_scale,
        dielectric,
        specular,
        layers,
        double_sided,
        unlit,
        base_color_texture: _,
        metallic_roughness_texture: _,
        normal_texture: _,
        emissive_texture: _,
        occlusion_texture: _,
    } = material;
    let (mode, cutoff) = match alpha_mode {
        AlphaMode::Opaque => (0, 0.0),
        AlphaMode::Mask(cutoff) => (1, *cutoff),
        AlphaMode::Blend => (2, 0.0),
    };
    let single = [
        *metallic_factor,
        *roughness_factor,
        *occlusion_strength,
        *normal_scale,
        cutoff,
        specular.ior,
        specular.factor,
    ];
    let transforms = [
        base_uv_transform,
        mr_uv_transform,
        normal_uv_transform,
        emissive_uv_transform,
        occlusion_uv_transform,
    ];
    let floats = single
        .iter()
        .chain(base_color)
        .chain(emissive_factor)
        .chain(dielectric)
        .chain(&specular.color)
        .chain(transforms.into_iter().flatten().flatten())
        .copied()
        .chain(layers.lobes())
        .chain(layers.sheen())
        .chain([layers.transmission, layers.thickness])
        .chain(layers.attenuation_color)
        .chain([layers.attenuation_distance, layers.dispersion])
        .chain(layers.film());
    let mut identity: Vec<usize> = floats.map(|value| value.to_bits() as usize).collect();
    identity.extend([
        mode,
        *uv_set_mask as usize,
        usize::from(*double_sided),
        usize::from(*unlit),
    ]);
    for texture in textures_of(material) {
        // The loader shares one picture between all the slots that show it.
        identity.push(texture.as_ref().map_or(0, |texture| {
            std::sync::Arc::as_ptr(&texture.texture) as usize
        }));
    }
    identity
}

impl EditableScene {
    /// A scene with nothing in it.
    pub const fn empty() -> Self {
        Self {
            materials: Vec::new(),
            lights: Vec::new(),
            material_of: Vec::new(),
        }
    }

    /// The materials in the order the parts meet them, and the lights in the scene's.
    pub fn of(scene: &CpuScene) -> Self {
        let mut editable = Self::default();
        let mut known = HashMap::new();
        for part in &scene.primitives {
            let material = &part.material;
            let samplers = textures_of(material).map(|t| t.as_ref().map(|t| (t.sampler, t.srgb)));
            let key = (&material.name, identity(material), samplers);
            let materials = &mut editable.materials;
            let index = *known.entry(key).or_insert_with(|| {
                materials.push(EditableMaterial::of(material));
                materials.len() - 1
            });
            materials[index].parts += 1;
            editable.material_of.push(index);
        }
        let lights = scene.lights.iter().enumerate().map(|(index, light)| {
            let name = scene.light_names.get(index).map_or("", |name| name);
            EditableLight::of(light, name)
        });
        editable.lights = lights.collect();
        editable
    }

    /// Which of `materials` part `part` carries.
    pub fn material_of(&self, part: usize) -> Option<usize> {
        let material = self.material_of.get(part).copied();
        material.filter(|&material| material < self.materials.len())
    }

    /// The parts that carry material `material`.
    pub fn parts_of(&self, material: usize) -> impl Iterator<Item = usize> + '_ {
        let parts = self.material_of.iter().enumerate();
        parts.filter_map(move |(part, &of)| (of == material).then_some(part))
    }
}

impl SceneEdits {
    pub fn is_empty(&self) -> bool {
        self.materials.is_empty() && self.lights.is_empty() && !self.sun_off
    }

    /// The edited values of a material, `None` for one as the file has it.
    pub fn material(&self, index: usize) -> Option<&MaterialValues> {
        self.materials.get(&index)
    }

    /// The edited values of a light, `None` for one as the file has it.
    pub fn light(&self, index: usize) -> Option<&LightValues> {
        self.lights.get(&index)
    }

    /// Whether the Sun shines: a load turns it on again, as it brings the file's lights back.
    pub fn sun_on(&self) -> bool {
        !self.sun_off
    }

    pub fn set_sun_on(&mut self, on: bool) {
        self.sun_off = !on;
    }

    /// Holds `values` for a material within their limits; the file's own values are no edit.
    pub fn set_material(&mut self, scene: &EditableScene, index: usize, values: &MaterialValues) {
        let Some(material) = scene.materials.get(index) else {
            return;
        };
        let mut values = values.held(&material.file);
        if !material.is_cut_out() {
            values.alpha_cutoff = material.file.alpha_cutoff;
        }
        if values == material.file {
            self.materials.remove(&index);
        } else {
            self.materials.insert(index, values);
        }
    }

    /// Holds `values` for a light within their limits; the file's own values are no edit.
    pub fn set_light(&mut self, scene: &EditableScene, index: usize, values: &LightValues) {
        let Some(light) = scene.lights.get(index) else {
            return;
        };
        let mut values = values.held(&light.file);
        if !matches!(light.kind, CpuLightKind::Spot { .. }) {
            (values.inner_deg, values.outer_deg) = (light.file.inner_deg, light.file.outer_deg);
        }
        if values == light.file {
            self.lights.remove(&index);
        } else {
            self.lights.insert(index, values);
        }
    }

    pub fn reset_material(&mut self, index: usize) {
        self.materials.remove(&index);
    }

    pub fn reset_light(&mut self, index: usize) {
        self.lights.remove(&index);
    }

    /// What a renderer draws material `index` of `scene` with; `None` for one the scene does not have.
    pub fn factors(&self, scene: &EditableScene, index: usize) -> Option<MaterialFactors> {
        let material = scene.materials.get(index)?;
        Some(material.factors(self.material(index).unwrap_or(&material.file)))
    }

    /// The materials that `before` held otherwise.
    pub fn changed_materials(&self, before: &Self) -> Vec<usize> {
        let held = self.materials.keys().chain(before.materials.keys());
        let mut changed: Vec<usize> = held
            .copied()
            .filter(|&index| self.material(index) != before.material(index))
            .collect();
        changed.sort_unstable();
        changed.dedup();
        changed
    }

    /// Whether the lights stand as `before` held them.
    pub fn same_lights(&self, before: &Self) -> bool {
        self.lights == before.lights
    }

    /// Gives `lights`, the scene's at any pose, their edited values.
    pub fn apply_lights(&self, scene: &EditableScene, lights: &mut [CpuLight]) {
        for (&index, values) in &self.lights {
            if let (Some(light), Some(editable)) = (lights.get_mut(index), scene.lights.get(index))
            {
                editable.apply(values, light);
            }
        }
    }
}
