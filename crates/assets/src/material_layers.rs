//! The KHR_materials extensions gltf 1.4.1 has no type for, read from their JSON: factors only, no textures.

use std::f64::consts::TAU;

use gltf::json::Value;

use crate::scene::MaterialLayers;

const CLEARCOAT: &str = "KHR_materials_clearcoat";

const SHEEN: &str = "KHR_materials_sheen";
const ANISOTROPY: &str = "KHR_materials_anisotropy";
const TRANSMISSION: &str = "KHR_materials_transmission";
const VOLUME: &str = "KHR_materials_volume";
const DISPERSION: &str = "KHR_materials_dispersion";
const IRIDESCENCE: &str = "KHR_materials_iridescence";

/// The extensions read here, which a file may name as required.
pub(crate) const EXTENSIONS: [&str; 7] = [
    CLEARCOAT,
    SHEEN,
    ANISOTROPY,
    TRANSMISSION,
    VOLUME,
    DISPERSION,
    IRIDESCENCE,
];

/// One extension of one material.
struct Extension<'a> {
    material: &'a str,
    name: &'static str,
    value: &'a Value,
}

impl<'a> Extension<'a> {
    fn of(material: &'a gltf::Material, name: &'static str) -> Option<Self> {
        Some(Self {
            material: material.name().unwrap_or("unnamed"),
            name,
            value: material.extension_value(name)?,
        })
    }

    /// The factor `member`, held in 0 to 1; 0, glTF's default for all of these, when it is absent or no number.
    fn factor(&self, member: &str) -> f32 {
        self.value
            .get(member)
            .map_or(0.0, |value| self.held(member, value))
    }

    /// The angle `member` in radians, brought to one turn; 0 when it is absent or no number.
    fn angle(&self, member: &str) -> f32 {
        let Some(value) = self.value.get(member) else {
            return 0.0;
        };
        let Some(given) = value.as_f64() else {
            self.warn(member, value, "a number", 0.0);
            return 0.0;
        };
        given.rem_euclid(TAU) as f32
    }

    /// The number `member`, which has no upper end; `absent` without one, 0 when it is negative or no number.
    fn upwards(&self, member: &str, absent: f32) -> f32 {
        let Some(value) = self.value.get(member) else {
            return absent;
        };
        let given = value.as_f64();
        let held = given.unwrap_or(0.0).clamp(0.0, f64::from(f32::MAX));
        if given != Some(held) {
            self.warn(member, value, "a number from 0 up", held);
        }
        held as f32
    }

    /// The linear colour `member`, each channel held in 0 to 1; `absent` without one, black when it is no array.
    fn color(&self, member: &str, absent: [f32; 3]) -> [f32; 3] {
        let Some(value) = self.value.get(member) else {
            return absent;
        };
        std::array::from_fn(|channel| self.held(member, value.get(channel).unwrap_or(value)))
    }

    fn held(&self, member: &str, value: &Value) -> f32 {
        let given = value.as_f64();
        let held = given.unwrap_or(0.0).clamp(0.0, 1.0);
        if given != Some(held) {
            self.warn(member, value, "a number from 0 to 1", held);
        }
        held as f32
    }

    fn warn(&self, member: &str, value: &Value, wanted: &str, drawn: f64) {
        log::warn!(
            "material {:?}: {}'s {member} is {value}, not {wanted}; {drawn} draws",
            self.material,
            self.name
        );
    }

    /// Says which of `textures` the file has and the renderers leave out.
    fn report_unread(&self, textures: &[&str]) {
        let unread: Vec<&str> = textures
            .iter()
            .copied()
            .filter(|texture| self.value.get(texture).is_some())
            .collect();
        if !unread.is_empty() {
            log::warn!(
                "material {:?}: {}'s {} not read, only the factors",
                self.material,
                self.name,
                unread.join(" and ") + if unread.len() == 1 { " is" } else { " are" }
            );
        }
    }
}

/// What the extensions lay on `material`; an unlit one has no layers, as KHR_materials_unlit takes the whole surface.
pub(crate) fn material_layers(material: &gltf::Material) -> MaterialLayers {
    let mut layers = MaterialLayers::NONE;
    if material.unlit() {
        return layers;
    }
    if let Some(coat) = Extension::of(material, CLEARCOAT) {
        layers.clearcoat = coat.factor("clearcoatFactor");
        layers.clearcoat_roughness = coat.factor("clearcoatRoughnessFactor");
        coat.report_unread(&[
            "clearcoatTexture",
            "clearcoatRoughnessTexture",
            "clearcoatNormalTexture",
        ]);
    }
    if let Some(sheen) = Extension::of(material, SHEEN) {
        layers.sheen_color = sheen.color("sheenColorFactor", [0.0; 3]);
        layers.sheen_roughness = sheen.factor("sheenRoughnessFactor");
        sheen.report_unread(&["sheenColorTexture", "sheenRoughnessTexture"]);
    }
    if let Some(brushed) = Extension::of(material, ANISOTROPY) {
        layers.anisotropy = brushed.factor("anisotropyStrength");
        layers.anisotropy_rotation = brushed.angle("anisotropyRotation");
        brushed.report_unread(&["anisotropyTexture"]);
    }
    if let Some(glass) = Extension::of(material, TRANSMISSION) {
        layers.transmission = glass.factor("transmissionFactor");
        glass.report_unread(&["transmissionTexture"]);
        // Exporters add an alpha for renderers without transmission; both at once would let the light through twice.
        if material.alpha_mode() == gltf::material::AlphaMode::Blend && layers.transmission > 0.0 {
            log::warn!(
                "material {:?}: BLEND lets light through by its alpha, not by {TRANSMISSION}",
                glass.material
            );
            layers.transmission = 0.0;
        }
    }
    if let Some(volume) = Extension::of(material, VOLUME) {
        layers.thickness = volume.upwards("thicknessFactor", 0.0);
        layers.attenuation_color = volume.color("attenuationColor", [1.0; 3]);
        layers.attenuation_distance = volume.upwards("attenuationDistance", 0.0);
        volume.report_unread(&["thicknessTexture"]);
    }
    // A thin wall bends nothing, so it has no colours to spread.
    if let Some(prism) = Extension::of(material, DISPERSION).filter(|_| layers.thickness > 0.0) {
        layers.dispersion = prism.upwards("dispersion", 0.0);
    }
    if let Some(film) = Extension::of(material, IRIDESCENCE) {
        layers.iridescence = film.factor("iridescenceFactor");
        layers.iridescence_ior = film.upwards("iridescenceIor", layers.iridescence_ior);
        // Without its texture a film is as thick as the maximum says everywhere; the minimum belongs to the texture.
        let thickest = "iridescenceThicknessMaximum";
        layers.iridescence_thickness = film.upwards(thickest, layers.iridescence_thickness);
        film.report_unread(&["iridescenceTexture", "iridescenceThicknessTexture"]);
    }
    layers
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The layers of one material whose members are `json`, through the loader's own parse.
    fn layers_of(json: &str) -> MaterialLayers {
        let names = EXTENSIONS.map(|name| format!("{name:?}")).join(",");
        let document = format!(
            r#"{{"asset":{{"version":"2.0"}},"extensionsUsed":[{names}],
            "extensionsRequired":[{names}],"materials":[{json}]}}"#
        );
        let parsed = crate::gltf_images::parse(document.as_bytes()).expect("the file loads");
        let material = parsed.document.materials().next().expect("one material");
        material_layers(&material)
    }

    #[test]
    fn a_clearcoat_is_read_by_its_factors() {
        assert_eq!(layers_of("{}"), MaterialLayers::NONE);
        let coated = layers_of(
            r#"{"extensions":{"KHR_materials_clearcoat":{"clearcoatFactor":0.75,"clearcoatRoughnessFactor":0.25,
            "clearcoatTexture":{"index":0}}}}"#,
        );
        assert_eq!((coated.clearcoat, coated.clearcoat_roughness), (0.75, 0.25));
        // glTF's defaults: the bare extension lays no coat.
        let bare = layers_of(r#"{"extensions":{"KHR_materials_clearcoat":{}}}"#);
        assert_eq!(bare, MaterialLayers::NONE);
    }

    #[test]
    fn a_sheen_is_read_by_its_factors() {
        let cloth = layers_of(
            r#"{"extensions":{"KHR_materials_sheen":{"sheenColorFactor":[0.25,0.5,1],"sheenRoughnessFactor":0.75,
            "sheenColorTexture":{"index":0},"sheenRoughnessTexture":{"index":0}}}}"#,
        );
        assert_eq!(cloth.sheen(), [0.25, 0.5, 1.0, 0.75]);
        // glTF's defaults: the bare extension has a black sheen, which is none.
        let bare = layers_of(r#"{"extensions":{"KHR_materials_sheen":{}}}"#);
        assert_eq!(bare, MaterialLayers::NONE);
        let wild = layers_of(
            r#"{"extensions":{"KHR_materials_sheen":{"sheenColorFactor":[-1,2],"sheenRoughnessFactor":9}}}"#,
        );
        assert_eq!(wild.sheen(), [0.0, 1.0, 0.0, 1.0], "a missing channel is 0");
        let word =
            layers_of(r#"{"extensions":{"KHR_materials_sheen":{"sheenColorFactor":"red"}}}"#);
        assert_eq!(word, MaterialLayers::NONE);
    }

    #[test]
    fn an_anisotropy_is_read_by_its_strength_and_rotation() {
        let brushed = layers_of(
            r#"{"extensions":{"KHR_materials_anisotropy":{"anisotropyStrength":0.5,"anisotropyRotation":0.75,
            "anisotropyTexture":{"index":0}}}}"#,
        );
        assert_eq!(brushed.lobes(), [0.0, 0.0, 0.5, 0.75]);
        let bare = layers_of(r#"{"extensions":{"KHR_materials_anisotropy":{}}}"#);
        assert_eq!(bare, MaterialLayers::NONE);
        // A quarter turn clockwise is three quarters of one counter-clockwise; the strength is held.
        let wild = layers_of(
            r#"{"extensions":{"KHR_materials_anisotropy":{"anisotropyStrength":7,
            "anisotropyRotation":-1.5707963267948966}}}"#,
        );
        assert_eq!(wild.anisotropy, 1.0);
        assert!((wild.anisotropy_rotation - 1.5 * std::f32::consts::PI).abs() < 1e-6);
        let word = layers_of(
            r#"{"extensions":{"KHR_materials_anisotropy":{"anisotropyRotation":"left"}}}"#,
        );
        assert_eq!(word, MaterialLayers::NONE);
    }

    #[test]
    fn a_transmission_is_read_by_its_factor() {
        let pane = layers_of(
            r#"{"extensions":{"KHR_materials_transmission":{"transmissionFactor":0.75,"transmissionTexture":{"index":0}}}}"#,
        );
        assert_eq!(pane.glass(1.5), [0.75, 1.5, 0.0, 0.0], "a thin wall");
        assert_eq!(pane.absorption(), [0.0; 4]);
        assert!(pane.any());
        let bare = layers_of(r#"{"extensions":{"KHR_materials_transmission":{}}}"#);
        assert_eq!(bare, MaterialLayers::NONE);
        assert_eq!(pane.glass(0.0)[1], 1.0, "an infinite index bends nothing");
    }

    #[test]
    fn a_dispersion_is_read_for_a_body_alone() {
        let read = |thickness: &str, dispersion: &str| {
            layers_of(&format!(
                r#"{{"extensions":{{"KHR_materials_transmission":{{"transmissionFactor":1}},
                "KHR_materials_volume":{{"thicknessFactor":{thickness}}},
                "KHR_materials_dispersion":{{{dispersion}}}}}}}"#
            ))
        };
        assert_eq!(
            read("0.5", r#""dispersion":0.33"#).glass(1.5),
            [1.0, 1.5, 0.5, 0.33]
        );
        // Values over 1 are for effect, and the extension allows them.
        assert_eq!(read("0.5", r#""dispersion":5"#).dispersion, 5.0);
        assert_eq!(read("0.5", "").dispersion, 0.0);
        assert_eq!(read("0.5", r#""dispersion":-1"#).dispersion, 0.0);
        assert_eq!(
            read("0", r#""dispersion":0.33"#).dispersion,
            0.0,
            "a thin wall"
        );
    }

    #[test]
    fn a_blended_material_lets_light_through_by_its_alpha_alone() {
        let read = |mode: &str| {
            let extension = r#""KHR_materials_transmission":{"transmissionFactor":1}"#;
            layers_of(&format!(
                r#"{{"alphaMode":"{mode}","extensions":{{{extension}}}}}"#
            ))
        };
        assert_eq!(read("BLEND"), MaterialLayers::NONE);
        assert_eq!(read("MASK").transmission, 1.0);
    }

    #[test]
    fn a_volume_is_read_by_its_factors() {
        let bottle = layers_of(
            r#"{"extensions":{"KHR_materials_transmission":{"transmissionFactor":1},
            "KHR_materials_volume":{"thicknessFactor":0.5,"attenuationDistance":2,"attenuationColor":[0.25,1,0],
            "thicknessTexture":{"index":0}}}}"#,
        );
        assert_eq!(bottle.glass(1.4), [1.0, 1.4, 0.5, 0.0]);
        let [r, g, b, _] = bottle.absorption();
        // Beer and Lambert: the colour is what is left after the distance.
        assert!(((-2.0 * r).exp() - 0.25).abs() < 1e-6);
        assert_eq!(g.to_bits(), 0, "white absorbs nothing");
        assert!(b.is_finite() && b > 6.0, "black is held: {b}");
        // glTF's defaults: a white volume of no thickness and without an end, which absorbs nothing.
        let bare = layers_of(r#"{"extensions":{"KHR_materials_volume":{}}}"#);
        assert_eq!(bare, MaterialLayers::NONE);
        let clear = MaterialLayers {
            attenuation_distance: 0.0,
            ..bottle
        };
        assert_eq!(
            clear.absorption(),
            [0.0; 4],
            "no distance is an infinite one"
        );
        let wall = MaterialLayers {
            thickness: 0.0,
            ..bottle
        };
        assert_eq!(wall.absorption(), [0.0; 4], "a thin wall has no inside");
        let wild = layers_of(
            r#"{"extensions":{"KHR_materials_volume":{"thicknessFactor":-1,"attenuationDistance":"far"}}}"#,
        );
        assert_eq!(wild, MaterialLayers::NONE);
    }

    #[test]
    fn an_iridescence_is_read_by_its_factors() {
        let bubble = layers_of(
            r#"{"extensions":{"KHR_materials_iridescence":{"iridescenceFactor":0.75,"iridescenceIor":1.5,
            "iridescenceThicknessMinimum":200,"iridescenceThicknessMaximum":550,"iridescenceTexture":{"index":0}}}}"#,
        );
        assert_eq!(bubble.film(), [0.75, 1.5, 550.0, 0.0]);
        assert!(bubble.any());
        let bare = layers_of(r#"{"extensions":{"KHR_materials_iridescence":{}}}"#);
        assert_eq!(bare, MaterialLayers::NONE, "glTF's defaults, and no film");
        assert_eq!(bare.film(), [0.0, 1.3, 400.0, 0.0]);
        let thin = layers_of(
            r#"{"extensions":{"KHR_materials_iridescence":{"iridescenceIor":0.5,"iridescenceThicknessMaximum":-3}}}"#,
        );
        assert_eq!(
            thin.film(),
            [0.0, 1.0, 0.0, 0.0],
            "no film is thinner than the air"
        );
    }

    #[test]
    fn a_factor_out_of_range_is_held_and_one_that_is_no_number_is_the_default() {
        let wild = layers_of(
            r#"{"extensions":{"KHR_materials_clearcoat":{"clearcoatFactor":1e300,"clearcoatRoughnessFactor":-2}}}"#,
        );
        assert_eq!((wild.clearcoat, wild.clearcoat_roughness), (1.0, 0.0));
        let words = layers_of(
            r#"{"extensions":{"KHR_materials_clearcoat":{"clearcoatFactor":"much","clearcoatRoughnessFactor":null}}}"#,
        );
        assert_eq!(words, MaterialLayers::NONE);
    }

    #[test]
    fn an_unlit_material_has_no_layers() {
        let unlit = layers_of(
            r#"{"extensions":{"KHR_materials_unlit":{},"KHR_materials_clearcoat":{"clearcoatFactor":1},
            "KHR_materials_sheen":{"sheenColorFactor":[1,1,1]},"KHR_materials_transmission":{"transmissionFactor":1},
            "KHR_materials_iridescence":{"iridescenceFactor":1},"KHR_materials_anisotropy":{"anisotropyStrength":1}}}"#,
        );
        assert_eq!(unlit, MaterialLayers::NONE);
    }
}
