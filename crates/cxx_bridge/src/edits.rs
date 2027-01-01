//! The editor's inspectors, in the C++ namespace `kataglyphis::oxidant::edits`: what of a loaded scene can be edited,
//! the edits, and what the engine draws with them, all `kataglyphis_assets::edits`'.

use std::ops::RangeInclusive;

use kataglyphis_assets::edits::{self as core, Control, LightFactors, LightValues, MaterialValues};
use kataglyphis_assets::flat::FlatMaterial;
use kataglyphis_assets::scene::CpuLightKind;

use crate::{guarded, nothing};

#[cxx::bridge(namespace = "kataglyphis::oxidant::edits")]
pub mod ffi {
    /// One value in an inspector: a colour, or a slider's number in `value`'s first place.
    #[derive(Clone, Debug, Default, PartialEq)]
    struct EditRow {
        label: String,
        /// Empty for none.
        tooltip: String,
        is_color: bool,
        value: [f32; 3],
        /// The slider's ends.
        min: f32,
        max: f32,
        decimals: u32,
        /// Right after the digits.
        suffix: String,
        /// False for one that changes nothing now.
        enabled: bool,
    }

    /// The numbers of `gltf`'s `GltfMaterial` that an edit reaches, under the same names.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct MaterialNumbers {
        /// False for a material the scene does not have.
        found: bool,
        diffuse: [f32; 3],
        dissolve: f32,
        emission: [f32; 3],
        metallic: f32,
        roughness: f32,
        dielectric: [f32; 4],
        lobes: [f32; 4],
        sheen: [f32; 4],
        glass: [f32; 4],
        absorption: [f32; 4],
        film: [f32; 4],
        alpha_cutoff: f32,
        normal_scale: f32,
        occlusion_strength: f32,
    }

    /// The numbers of `gltf`'s `GltfLight` that an edit reaches, under the same names.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct LightNumbers {
        /// False for a light as the file has it, which keeps its own.
        edited: bool,
        color: [f32; 3],
        /// 0 while the light is off.
        intensity: f32,
        range: f32,
        cos_inner: f32,
        cos_outer: f32,
    }

    extern "Rust" {
        #[derive(ExternType)]
        type EditableScene;

        /// Which of `GltfModel::materials` a mesh range carries, -1 for none.
        fn material_of_part(self: &EditableScene, part: u32) -> i32;
        /// Its name and how many ranges carry it.
        fn material_title(self: &EditableScene, material: usize) -> String;
        /// What no edit changes of it, a line each.
        fn material_notes(self: &EditableScene, material: usize) -> Vec<String>;
        /// As many as `GltfModel::lights`, in its order.
        fn light_count(self: &EditableScene) -> usize;
        fn light_title(self: &EditableScene, light: usize) -> String;
        /// Point, Spot or Directional.
        fn light_kind(self: &EditableScene, light: usize) -> String;

        #[derive(ExternType)]
        type SceneEdits;

        /// None: the scene as its file has it, under a Sun that shines.
        fn new_scene_edits() -> Box<SceneEdits>;
        fn another_edits(self: &SceneEdits) -> Box<SceneEdits>;
        fn same_edits(self: &SceneEdits, other: &SceneEdits) -> bool;

        /// The rows that mean something for the material, with what they hold now; empty for one that is not there.
        fn material_rows(self: &SceneEdits, scene: &EditableScene, material: usize)
            -> Vec<EditRow>;
        /// Holds `value` in that row, within its limits.
        fn set_material_row(
            self: &mut SceneEdits,
            scene: &EditableScene,
            material: usize,
            row: usize,
            value: &[f32; 3],
        );
        fn is_material_edited(self: &SceneEdits, material: usize) -> bool;
        /// Back to the file's values.
        fn reset_material(self: &mut SceneEdits, material: usize);

        /// As `material_rows`; the switch is none of them.
        fn light_rows(self: &SceneEdits, scene: &EditableScene, light: usize) -> Vec<EditRow>;
        fn set_light_row(
            self: &mut SceneEdits,
            scene: &EditableScene,
            light: usize,
            row: usize,
            value: &[f32; 3],
        );
        fn is_light_edited(self: &SceneEdits, light: usize) -> bool;
        fn reset_light(self: &mut SceneEdits, light: usize);
        fn is_light_on(self: &SceneEdits, light: usize) -> bool;
        /// Its values stay for when it goes on again.
        fn switch_light(self: &mut SceneEdits, scene: &EditableScene, light: usize, on: bool);
        fn is_sun_on(self: &SceneEdits) -> bool;
        fn switch_sun(self: &mut SceneEdits, on: bool);

        /// The materials that `before` held otherwise.
        fn changed_materials(self: &SceneEdits, before: &SceneEdits) -> Vec<usize>;
        fn same_lights(self: &SceneEdits, before: &SceneEdits) -> bool;
        /// What the engine draws the material with.
        fn material_numbers(
            self: &SceneEdits,
            scene: &EditableScene,
            material: usize,
        ) -> MaterialNumbers;
        /// What the engine draws the light with, at any pose.
        fn light_numbers(self: &SceneEdits, scene: &EditableScene, light: usize) -> LightNumbers;
    }

    // `gltf` hands them out.
    impl Box<EditableScene> {}
}

/// What of a parsed model can be edited, as its file has it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EditableScene(pub(crate) core::EditableScene);

/// An editor's values in place of the file's.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SceneEdits(pub(crate) core::SceneEdits);

impl EditableScene {
    pub fn material_of_part(&self, part: u32) -> i32 {
        guarded(
            || {
                let material = self.0.material_of(part as usize);
                material.map_or(-1, |material| material as i32)
            },
            |_| -1,
        )
    }

    pub fn material_title(&self, material: usize) -> String {
        guarded(
            || {
                let material = self.0.materials.get(material);
                material.map_or_else(String::new, core::EditableMaterial::title)
            },
            nothing,
        )
    }

    pub fn material_notes(&self, material: usize) -> Vec<String> {
        guarded(
            || {
                let material = self.0.materials.get(material);
                material.map_or_else(Vec::new, |material| material.notes().to_vec())
            },
            nothing,
        )
    }

    pub fn light_count(&self) -> usize {
        guarded(|| self.0.lights.len(), nothing)
    }

    pub fn light_title(&self, light: usize) -> String {
        guarded(
            || {
                let found = self.0.lights.get(light);
                found.map_or_else(String::new, |found| found.title(light))
            },
            nothing,
        )
    }

    pub fn light_kind(&self, light: usize) -> String {
        guarded(
            || {
                let light = self.0.lights.get(light);
                light.map_or("", |light| light.kind_name()).to_owned()
            },
            nothing,
        )
    }
}

pub fn new_scene_edits() -> Box<SceneEdits> {
    guarded(Box::<SceneEdits>::default, nothing)
}

impl SceneEdits {
    pub fn another_edits(&self) -> Box<SceneEdits> {
        guarded(|| Box::new(self.clone()), nothing)
    }

    pub fn same_edits(&self, other: &SceneEdits) -> bool {
        guarded(|| self == other, nothing)
    }

    pub fn material_rows(&self, scene: &EditableScene, material: usize) -> Vec<ffi::EditRow> {
        guarded(
            || {
                let Some((found, values)) = self.material(scene, material) else {
                    return Vec::new();
                };
                found.rows().iter().map(|row| shown(row, &values)).collect()
            },
            nothing,
        )
    }

    pub fn set_material_row(
        &mut self,
        scene: &EditableScene,
        material: usize,
        row: usize,
        value: &[f32; 3],
    ) {
        guarded(
            || {
                let Some((found, mut values)) = self.material(scene, material) else {
                    return;
                };
                if let Some(row) = found.rows().get(row) {
                    row.set(&mut values, *value);
                    self.0.set_material(&scene.0, material, &values);
                }
            },
            nothing,
        );
    }

    pub fn is_material_edited(&self, material: usize) -> bool {
        guarded(|| self.0.material(material).is_some(), nothing)
    }

    pub fn reset_material(&mut self, material: usize) {
        guarded(|| self.0.reset_material(material), nothing);
    }

    pub fn light_rows(&self, scene: &EditableScene, light: usize) -> Vec<ffi::EditRow> {
        guarded(
            || {
                let Some((found, values)) = self.light(scene, light) else {
                    return Vec::new();
                };
                let rows = found.rows(&values);
                rows.iter().map(|row| shown(row, &values)).collect()
            },
            nothing,
        )
    }

    pub fn set_light_row(
        &mut self,
        scene: &EditableScene,
        light: usize,
        row: usize,
        value: &[f32; 3],
    ) {
        guarded(
            || {
                let Some((found, mut values)) = self.light(scene, light) else {
                    return;
                };
                if let Some(row) = found.rows(&values).get(row) {
                    row.set(&mut values, *value);
                    self.0.set_light(&scene.0, light, &values);
                }
            },
            nothing,
        );
    }

    pub fn is_light_edited(&self, light: usize) -> bool {
        guarded(|| self.0.light(light).is_some(), nothing)
    }

    pub fn reset_light(&mut self, light: usize) {
        guarded(|| self.0.reset_light(light), nothing);
    }

    pub fn is_light_on(&self, light: usize) -> bool {
        guarded(|| self.0.light(light).is_none_or(|light| light.on), nothing)
    }

    pub fn switch_light(&mut self, scene: &EditableScene, light: usize, on: bool) {
        guarded(
            || {
                if let Some((_, values)) = self.light(scene, light) {
                    let switched = LightValues { on, ..values };
                    self.0.set_light(&scene.0, light, &switched);
                }
            },
            nothing,
        );
    }

    pub fn is_sun_on(&self) -> bool {
        guarded(|| self.0.sun_on(), nothing)
    }

    pub fn switch_sun(&mut self, on: bool) {
        guarded(|| self.0.set_sun_on(on), nothing);
    }

    pub fn changed_materials(&self, before: &SceneEdits) -> Vec<usize> {
        guarded(|| self.0.changed_materials(&before.0), nothing)
    }

    pub fn same_lights(&self, before: &SceneEdits) -> bool {
        guarded(|| self.0.same_lights(&before.0), nothing)
    }

    pub fn material_numbers(&self, scene: &EditableScene, material: usize) -> ffi::MaterialNumbers {
        guarded(
            || {
                let found = self.0.flat_material(&scene.0, material);
                found.map_or_else(ffi::MaterialNumbers::default, material_numbers)
            },
            nothing,
        )
    }

    pub fn light_numbers(&self, scene: &EditableScene, light: usize) -> ffi::LightNumbers {
        guarded(
            || {
                let found = self.0.light_factors(&scene.0, light);
                found.map_or_else(ffi::LightNumbers::default, light_numbers)
            },
            nothing,
        )
    }

    fn material<'a>(
        &self,
        scene: &'a EditableScene,
        index: usize,
    ) -> Option<(&'a core::EditableMaterial, MaterialValues)> {
        let material = scene.0.materials.get(index)?;
        let values = self.0.material(index).unwrap_or(&material.file);
        Some((material, *values))
    }

    fn light<'a>(
        &self,
        scene: &'a EditableScene,
        index: usize,
    ) -> Option<(&'a core::EditableLight, LightValues)> {
        let light = scene.0.lights.get(index)?;
        Some((light, *self.0.light(index).unwrap_or(&light.file)))
    }
}

/// Whether it is a color, then the range, decimals and suffix. Not in `shown`: coverage counts a generic function's pattern lines.
fn parts(control: &Control) -> (bool, RangeInclusive<f32>, usize, &'static str) {
    match control {
        Control::Color => (true, 0.0..=1.0, 0, ""),
        Control::Slider {
            range,
            decimals,
            suffix,
        } => (false, range.clone(), *decimals, *suffix),
    }
}

fn shown<V: Copy>(row: &core::EditRow<V>, values: &V) -> ffi::EditRow {
    let (is_color, range, decimals, suffix) = parts(&row.control);
    ffi::EditRow {
        label: row.label.to_owned(),
        tooltip: row.tooltip.unwrap_or_default().to_owned(),
        is_color,
        value: row.get(values),
        min: *range.start(),
        max: *range.end(),
        decimals: decimals as u32,
        suffix: suffix.to_owned(),
        enabled: row.enabled,
    }
}

fn material_numbers(m: FlatMaterial) -> ffi::MaterialNumbers {
    ffi::MaterialNumbers {
        found: true,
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
        occlusion_strength: m.occlusion_strength,
    }
}

fn light_numbers(light: LightFactors) -> ffi::LightNumbers {
    // As the loader gives every kind but a spot.
    let (cos_inner, cos_outer) = match light.kind {
        CpuLightKind::Spot {
            cos_inner,
            cos_outer,
        } => (cos_inner, cos_outer),
        CpuLightKind::Point | CpuLightKind::Directional => (1.0, 1.0),
    };
    ffi::LightNumbers {
        edited: true,
        color: light.color,
        intensity: light.intensity,
        range: light.range,
        cos_inner,
        cos_outer,
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use std::ffi::c_void;
    use std::mem::ManuallyDrop;

    use super::*;
    use crate::gltf::{ffi::GltfModel, load_gltf_flat};

    // What C++'s `rust::Box<EditableScene>` calls, under the names cxx gives them.
    unsafe extern "C" {
        #[link_name = "cxxbridge1$box$kataglyphis$oxidant$edits$EditableScene$alloc"]
        fn room_for_a_scene() -> *mut c_void;
        #[link_name = "cxxbridge1$box$kataglyphis$oxidant$edits$EditableScene$drop"]
        fn drop_a_scene(held: *mut c_void);
    }

    /// A leaf that is cut out on two parts, a plain third part, and a nameless bulb and a spot beside the Sun.
    const SCENE: &str = r#"{"asset":{"version":"2.0"},
        "extensionsUsed":["KHR_lights_punctual"],
        "extensions":{"KHR_lights_punctual":{"lights":[{"type":"point","intensity":3},{"type":"directional"},
            {"type":"spot","name":"stage","intensity":17,"range":9,"spot":{"innerConeAngle":0.2,"outerConeAngle":0.6}}]}},
        "buffers":[{"byteLength":36,"uri":"data:application/octet-stream;base64,AAAAAAAAAAAAAAAAAACAPwAAAAAAAAAAAAAAAAAAgD8AAAAA"}],
        "bufferViews":[{"buffer":0,"byteLength":36}],
        "accessors":[{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3","min":[0,0,0],"max":[1,1,0]}],
        "materials":[{"name":"leaf","alphaMode":"MASK","alphaCutoff":0.25,"emissiveFactor":[0.5,0,0],
            "pbrMetallicRoughness":{"roughnessFactor":0.5}}],
        "meshes":[{"primitives":[
            {"attributes":{"POSITION":0},"material":0},
            {"attributes":{"POSITION":0}},
            {"attributes":{"POSITION":0},"material":0}]}],
        "nodes":[{"mesh":0},
            {"extensions":{"KHR_lights_punctual":{"light":0}}},
            {"name":"noon","extensions":{"KHR_lights_punctual":{"light":1}}},
            {"extensions":{"KHR_lights_punctual":{"light":2}}}],
        "scenes":[{"nodes":[0,1,2,3]}],"scene":0}"#;
    const LEAF: usize = 0;
    const PLAIN: usize = 1;
    const BULB: usize = 0;
    const STAGE: usize = 1;

    pub(crate) fn loaded() -> GltfModel {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("scene.gltf");
        std::fs::write(&path, SCENE).unwrap();
        let model = load_gltf_flat(path.to_str().unwrap().as_bytes());
        assert!(model.ok, "{}", model.error);
        model
    }

    /// The number of the row `label`.
    fn row(rows: &[ffi::EditRow], label: &str) -> usize {
        let found = rows.iter().position(|row| row.label == label);
        found.unwrap_or_else(|| panic!("no {label}: {rows:?}"))
    }

    #[test]
    fn a_parts_material_is_told_and_every_row_of_it_reaches_the_engines_numbers() {
        let model = loaded();
        let scene = &*model.editable;
        assert_eq!(
            [0, 1, 2, 3].map(|part| scene.material_of_part(part)),
            [0, 1, 0, -1]
        );
        assert_eq!(scene.material_title(LEAF), "leaf, on 2 parts");
        assert_eq!(
            scene.material_title(PLAIN),
            "Without a name, on this part alone"
        );
        assert_eq!(
            scene.material_notes(LEAF),
            ["Cut out by its alpha", "No textures"]
        );
        let mut edits = new_scene_edits();
        let as_loaded = edits.material_numbers(scene, LEAF);
        let file = &model.materials[LEAF];
        assert!(as_loaded.found);
        assert_eq!(as_loaded.diffuse, file.diffuse);
        assert_eq!(as_loaded.emission, file.emission);
        assert_eq!(as_loaded.dielectric, file.dielectric);
        assert_eq!((as_loaded.roughness, as_loaded.alpha_cutoff), (0.5, 0.25));
        assert_eq!(edits.material_numbers(scene, PLAIN).alpha_cutoff, -1.0);

        let rows = edits.material_rows(scene, LEAF);
        let cutoff = &rows[row(&rows, "Cutoff")];
        assert_eq!((cutoff.value[0], cutoff.min, cutoff.max), (0.25, 0.0, 1.0));
        assert!(cutoff.enabled && !cutoff.is_color && !cutoff.tooltip.is_empty());
        assert!(rows[row(&rows, "Base color")].is_color);
        let plain = edits.material_rows(scene, PLAIN);
        assert!(!plain[row(&plain, "Alpha")].enabled);
        for (at, row) in rows.iter().enumerate() {
            let wanted = [row.min + 0.625 * (row.max - row.min); 3];
            let before = edits.another_edits();
            edits.set_material_row(scene, LEAF, at, &wanted);
            assert_eq!(edits.changed_materials(&before), [LEAF], "{}", row.label);
            assert_ne!(
                edits.material_numbers(scene, LEAF),
                before.material_numbers(scene, LEAF),
                "{}",
                row.label
            );
        }
        assert_eq!(edits.material_numbers(scene, LEAF).alpha_cutoff, 0.625);
        assert!(edits.is_material_edited(LEAF) && !edits.is_material_edited(PLAIN));
        edits.reset_material(LEAF);
        assert!(edits.same_edits(&new_scene_edits()));
        assert_eq!(edits.material_numbers(scene, LEAF), as_loaded);
    }

    #[test]
    fn a_light_is_edited_switched_and_reset_beside_the_sun() {
        let model = loaded();
        let scene = &*model.editable;
        assert_eq!((scene.light_count(), model.lights.len()), (2, 2));
        let told = [BULB, STAGE].map(|at| (scene.light_title(at), scene.light_kind(at)));
        let told = told.each_ref().map(|(a, b)| (a.as_str(), b.as_str()));
        assert_eq!(told, [("Light 1", "Point"), ("stage", "Spot")]);
        let mut edits = new_scene_edits();
        let untouched = ffi::LightNumbers::default();
        assert_eq!(edits.light_numbers(scene, STAGE), untouched);
        let rows = edits.light_rows(scene, STAGE);
        assert_eq!(rows.len(), 5, "{rows:?}");
        edits.set_light_row(scene, STAGE, row(&rows, "Range"), &[4.0, 0.0, 0.0]);
        let numbers = edits.light_numbers(scene, STAGE);
        let file = &model.lights[STAGE];
        assert_eq!((numbers.range, numbers.intensity), (4.0, 17.0));
        assert_eq!(
            (numbers.cos_inner, numbers.cos_outer),
            (file.cos_inner, file.cos_outer),
            "the cone keeps the file's bits"
        );
        assert!(edits.is_light_edited(STAGE) && !edits.same_lights(&new_scene_edits()));
        edits.switch_light(scene, STAGE, false);
        assert!(!edits.is_light_on(STAGE) && edits.is_light_on(BULB));
        assert_eq!(edits.light_numbers(scene, STAGE).intensity, 0.0);
        edits.switch_light(scene, STAGE, true);
        assert_eq!(edits.light_numbers(scene, STAGE), numbers);
        edits.reset_light(STAGE);
        edits.switch_light(scene, BULB, false);
        let dark = edits.light_numbers(scene, BULB);
        assert_eq!((dark.edited, dark.intensity), (true, 0.0));
        assert_eq!((dark.cos_inner, dark.cos_outer), (1.0, 1.0));
        edits.reset_light(BULB);
        assert!(edits.is_sun_on());
        edits.switch_sun(false);
        assert!(!edits.is_sun_on() && !edits.same_edits(&new_scene_edits()));
        edits.switch_sun(true);
        assert!(edits.same_edits(&new_scene_edits()));
    }

    #[test]
    fn a_scene_lives_in_the_box_that_cpp_makes_and_drops() {
        let scene = *loaded().editable;
        // SAFETY: the room is one scene's, is filled before it is read, and only the last call frees it.
        unsafe {
            let room = room_for_a_scene().cast::<EditableScene>();
            room.write(scene.clone());
            let mut held = ManuallyDrop::new(Box::from_raw(room));
            assert_eq!(**held, scene);
            drop_a_scene((&raw mut *held).cast());
        }
    }

    #[test]
    fn what_the_scene_does_not_have_is_no_edit() {
        let model = loaded();
        let scene = &*model.editable;
        let mut edits = new_scene_edits();
        assert_eq!(scene.material_title(9), "");
        assert!(scene.material_notes(9).is_empty());
        assert_eq!(
            (scene.light_title(9), scene.light_kind(9)),
            Default::default()
        );
        assert!(edits.material_rows(scene, 9).is_empty());
        assert!(edits.light_rows(scene, 9).is_empty());
        assert!(!edits.material_numbers(scene, 9).found);
        edits.set_material_row(scene, 9, 0, &[0.5; 3]);
        edits.set_material_row(scene, LEAF, 99, &[0.5; 3]);
        edits.set_light_row(scene, 9, 0, &[0.5; 3]);
        edits.set_light_row(scene, STAGE, 99, &[0.5; 3]);
        edits.switch_light(scene, 9, false);
        assert!(edits.same_edits(&new_scene_edits()));
    }
}
