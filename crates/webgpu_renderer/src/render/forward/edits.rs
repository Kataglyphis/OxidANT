//! The editor's hold on the uploaded scene: its edited materials in the primitives and the traced records, its edited
//! lights in their rows.

use kataglyphis_assets::edits::{EditableScene, SceneEdits};

use super::ForwardRenderer;
use crate::context::GpuContext;
use crate::scene::CpuScene;

/// What can be edited of the uploaded scene, and the edits that its primitives, lights and traced records hold now.
#[derive(Default)]
pub(super) struct EditedScene {
    pub(super) editable: EditableScene,
    pub(super) applied: SceneEdits,
}

impl EditedScene {
    /// `scene` as its file has it.
    pub(super) fn as_loaded(scene: &CpuScene) -> Self {
        Self {
            editable: EditableScene::of(scene),
            applied: SceneEdits::default(),
        }
    }
}

impl ForwardRenderer {
    /// The uploaded scene's materials and lights as its file has them, for [`Self::scene_edits`].
    pub fn editable_scene(&self) -> &EditableScene {
        &self.aids.edited.editable
    }

    /// Brings every material and light to `scene_edits` when that changed since the last frame.
    pub(super) fn apply_scene_edits(&mut self, gpu: &GpuContext) {
        if self.scene_edits == self.aids.edited.applied {
            return;
        }
        let before = std::mem::replace(&mut self.aids.edited.applied, self.scene_edits.clone());
        for material in self.aids.edited.applied.changed_materials(&before) {
            self.set_material(gpu, material);
        }
        if !self.aids.edited.applied.same_lights(&before) {
            self.repack_lights();
        }
        self.scene_changed();
    }

    /// Gives every part of `material`, and its traced record, the factors the edits hold for it now.
    fn set_material(&mut self, gpu: &GpuContext, material: usize) {
        let EditedScene { editable, applied } = &self.aids.edited;
        let Some(factors) = applied.factors(editable, material) else {
            return;
        };
        let normal_mapped = editable.materials[material].has_normal_map();
        for part in editable.parts_of(material) {
            if let Some(prim) = self.primitives.get_mut(part) {
                prim.material.set_factors(&factors, normal_mapped);
                prim.casts_shadow = prim.material.casts_shadow();
                prim.uniforms_dirty = true;
            }
        }
        self.tracer.set_material(gpu, material, factors);
    }
}

#[cfg(test)]
mod tests {
    use kataglyphis_assets::edits::{LightValues, MaterialValues};

    use super::*;
    use crate::load_gltf;
    use crate::scene::{AlphaMode, CpuMaterial};

    fn asset(name: &str) -> CpuScene {
        let assets = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        load_gltf(assets.join("../assets/tests/assets").join(name)).expect("the asset loads")
    }

    fn uploaded(scene: &CpuScene) -> Option<(GpuContext, ForwardRenderer)> {
        let gpu = GpuContext::headless_or_skip()?;
        let mut renderer = ForwardRenderer::new(&gpu, 4, 4);
        renderer.upload_scene(&gpu, scene);
        Some((gpu, renderer))
    }

    /// Edits the first material by `change`.
    fn edit_material(
        gpu: &GpuContext,
        renderer: &mut ForwardRenderer,
        change: impl Fn(&mut MaterialValues),
    ) {
        let mut values = renderer.editable_scene().materials[0].file;
        change(&mut values);
        let edits = &mut renderer.scene_edits;
        edits.set_material(&renderer.aids.edited.editable, 0, &values);
        renderer.apply_scene_edits(gpu);
    }

    #[test]
    fn a_clip_goes_on_moving_a_light_whose_values_are_edited() {
        let scene = asset("moving_parts.gltf");
        let Some((gpu, mut renderer)) = uploaded(&scene) else {
            return;
        };
        let rows = |renderer: &ForwardRenderer| {
            let rows = &renderer.lights.punctual;
            (rows[0], rows[1])
        };
        let start = rows(&renderer);
        renderer.set_animation_time(0.7);
        let (place, shine) = rows(&renderer);
        assert_ne!(start.0, place, "the clip moves the light");
        let file = renderer.editable_scene().lights[0].file;
        let twice = LightValues {
            intensity: 2.0 * file.intensity,
            ..file
        };
        let edits = &mut renderer.scene_edits;
        edits.set_light(&renderer.aids.edited.editable, 0, &twice);
        renderer.apply_scene_edits(&gpu);
        let [r, g, b, range] = shine;
        let doubled = [2.0 * r, 2.0 * g, 2.0 * b, range];
        assert_eq!(rows(&renderer), (place, doubled), "where the clip has it");
        renderer.set_animation_time(0.0);
        assert_eq!(rows(&renderer), (start.0, doubled), "and it goes back");
        renderer.upload_scene(&gpu, &scene);
        assert!(renderer.scene_edits.is_empty(), "a load drops the edits");
        assert_eq!(rows(&renderer), start);
    }

    /// A MASK material shows nothing below its cutoff, so an edited opacity gives and takes its shadow.
    #[test]
    fn a_cut_out_part_that_fades_away_takes_its_shadow_along() {
        let mut scene = asset("cube.gltf");
        scene.primitives[0].material = CpuMaterial {
            alpha_mode: AlphaMode::Mask(0.5),
            ..CpuMaterial::default()
        };
        let Some((gpu, mut renderer)) = uploaded(&scene) else {
            return;
        };
        for (alpha, casts) in [(0.75, true), (0.25, false), (1.0, true)] {
            edit_material(&gpu, &mut renderer, |values| values.base_color[3] = alpha);
            assert_eq!(renderer.primitives[0].casts_shadow, casts, "{alpha}");
        }
        scene.primitives[0].material.alpha_mode = AlphaMode::Blend;
        renderer.upload_scene(&gpu, &scene);
        edit_material(&gpu, &mut renderer, |values| values.base_color[3] = 0.25);
        assert!(
            renderer.primitives[0].casts_shadow,
            "as the tracers have it"
        );
    }

    /// Without its texture a normal scale would tilt the flat normal's rounding.
    #[test]
    fn a_part_without_a_normal_map_keeps_its_own_normals() {
        let Some((gpu, mut renderer)) = uploaded(&asset("cube.gltf")) else {
            return;
        };
        let scale = |renderer: &ForwardRenderer| {
            let uniforms = renderer.primitives[0].uniforms();
            let floats: &[f32] = bytemuck::cast_slice(bytemuck::bytes_of(&uniforms));
            // After two matrices and the base colour: metallic, roughness, occlusion and the scale.
            [floats[37], floats[39]]
        };
        let [_, before] = scale(&renderer);
        edit_material(&gpu, &mut renderer, |values| {
            values.normal_scale = 1.5;
            values.roughness = 0.375;
        });
        assert_eq!([before, 0.0], [0.0, 0.0]);
        assert_eq!(scale(&renderer), [0.375, 0.0]);
    }
}
