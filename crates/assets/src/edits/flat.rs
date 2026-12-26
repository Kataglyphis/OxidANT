//! The editing rules over a flat model, which the C++ engine loads: a material is one of the file's by its number there,
//! and a part one of the model's ranges.

use super::{EditableLight, EditableMaterial, EditableScene, SceneEdits};
use crate::flat::{material_with, FlatMaterial, FlatModel, FlatRange, FlatTexture};
use crate::scene::{CpuLightKind, CpuMaterial};

/// The numbers of a light that an edit reaches.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LightFactors {
    /// With a spot's cosines.
    pub kind: CpuLightKind,
    pub color: [f32; 3],
    pub intensity: f32,
    pub range: f32,
}

impl EditableScene {
    /// What of `model` can be edited beside its `lights`: `materials` are its own as the file states them.
    pub(crate) fn of_flat(
        model: &FlatModel,
        materials: &[CpuMaterial],
        lights: Vec<EditableLight>,
    ) -> Self {
        let size = |id: i32| {
            let texture: &FlatTexture = model.textures.get(usize::try_from(id).ok()?)?;
            Some((texture.chain.width, texture.chain.height))
        };
        let pairs = materials.iter().zip(&model.materials);
        let mut materials: Vec<EditableMaterial> = pairs
            .map(|(material, flat)| EditableMaterial {
                textures: [
                    flat.base_texture,
                    flat.metallic_roughness_texture,
                    flat.normal_texture,
                    flat.emissive_texture,
                    flat.occlusion_texture,
                ]
                .map(size),
                ..EditableMaterial::of(material)
            })
            .collect();
        let first = |range: &FlatRange| model.material_index.get(range.tri_start);
        // A range without a triangle carries none.
        let material_of: Vec<usize> = model
            .ranges
            .iter()
            .map(|range| first(range).map_or(usize::MAX, |&index| index as usize))
            .collect();
        for &material in &material_of {
            if let Some(material) = materials.get_mut(material) {
                material.parts += 1;
            }
        }
        Self {
            materials,
            lights,
            material_of,
        }
    }
}

impl SceneEdits {
    /// Material `index` of `scene` as the engine reads it, without its textures; `None` for one the scene does not have.
    pub fn flat_material(&self, scene: &EditableScene, index: usize) -> Option<FlatMaterial> {
        let factors = self.factors(scene, index)?;
        let material = CpuMaterial {
            alpha_mode: scene.materials.get(index)?.alpha_mode,
            ..CpuMaterial::default()
        };
        Some(material_with(&factors, &material, [-1; 5]))
    }

    /// What a renderer draws light `index` of `scene` with; `None` for one as the file has it.
    pub fn light_factors(&self, scene: &EditableScene, index: usize) -> Option<LightFactors> {
        let light = scene.lights.get(index)?;
        Some(light.factors(self.light(index)?))
    }
}
