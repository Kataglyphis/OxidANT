//! The rows an editor shows for a material and a light: one table for both renderers' inspectors.

use std::ops::RangeInclusive;

use super::{
    inner_cone_range, EditableLight, EditableMaterial, LightValues, MaterialValues, IOR_RANGE,
    OUTER_CONE_RANGE, ROTATION_RANGE, TEXTURE_SLOTS, UNIT_RANGE,
};
use crate::scene::{AlphaMode, CpuLightKind};

/// What a row changes in place.
enum Field<'a> {
    Color(&'a mut [f32; 3]),
    /// The colour of one with an opacity.
    Rgb([&'a mut f32; 3]),
    Number(&'a mut f32),
    /// Held in radians and shown in degrees.
    Angle(&'a mut f32),
}

/// How a row lets its value be set.
#[derive(Clone, Debug, PartialEq)]
pub enum Control {
    /// Linear, each channel from 0 to 1.
    Color,
    Slider {
        range: RangeInclusive<f32>,
        decimals: usize,
        /// Right after the digits.
        suffix: &'static str,
    },
}

/// One value of `V`, a material's or a light's.
#[derive(Clone, Debug)]
pub struct EditRow<V> {
    pub label: &'static str,
    pub tooltip: Option<&'static str>,
    pub control: Control,
    /// False for one that changes nothing now.
    pub enabled: bool,
    field: for<'a> fn(&'a mut V) -> Field<'a>,
}

impl<V: Copy> EditRow<V> {
    fn new(
        label: &'static str,
        control: Control,
        field: for<'a> fn(&'a mut V) -> Field<'a>,
    ) -> Self {
        Self {
            label,
            tooltip: None,
            control,
            enabled: true,
            field,
        }
    }

    fn slider(
        label: &'static str,
        range: RangeInclusive<f32>,
        (decimals, suffix): (usize, &'static str),
        field: for<'a> fn(&'a mut V) -> Field<'a>,
    ) -> Self {
        let control = Control::Slider {
            range,
            decimals,
            suffix,
        };
        Self::new(label, control, field)
    }

    /// From 0 to 1.
    fn factor(label: &'static str, field: for<'a> fn(&'a mut V) -> Field<'a>) -> Self {
        Self::slider(label, UNIT_RANGE, (2, ""), field)
    }

    fn color(label: &'static str, field: for<'a> fn(&'a mut V) -> Field<'a>) -> Self {
        Self::new(label, Control::Color, field)
    }

    fn told(mut self, tooltip: &'static str) -> Self {
        self.tooltip = Some(tooltip);
        self
    }

    /// The row's value in `values`, a slider's in the first place.
    pub fn get(&self, values: &V) -> [f32; 3] {
        let mut values = *values;
        match (self.field)(&mut values) {
            Field::Color(color) => *color,
            Field::Rgb(color) => color.map(|channel| *channel),
            Field::Number(value) => [*value, 0.0, 0.0],
            Field::Angle(value) => [value.to_degrees(), 0.0, 0.0],
        }
    }

    /// Puts what [`Self::get`] gives, changed, into `values`.
    pub fn set(&self, values: &mut V, value: [f32; 3]) {
        match (self.field)(values) {
            Field::Color(color) => *color = value,
            Field::Rgb(color) => color
                .into_iter()
                .zip(value)
                .for_each(|(to, from)| *to = from),
            Field::Number(number) => *number = value[0],
            Field::Angle(angle) => *angle = value[0].to_radians(),
        }
    }
}

type MaterialRow = EditRow<MaterialValues>;
type LightRow = EditRow<LightValues>;

impl EditableMaterial {
    /// The rows that mean something for it.
    pub fn rows(&self) -> Vec<MaterialRow> {
        let mut rows = self.surface_rows();
        if !self.unlit {
            rows.extend(self.lit_rows());
            rows.extend(self.layer_rows());
            rows.extend(self.film_rows());
            rows.extend(self.glass_rows());
        }
        rows
    }

    fn surface_rows(&self) -> Vec<MaterialRow> {
        let mut rows = vec![
            MaterialRow::color("Base color", |v| {
                let [r, g, b, _] = &mut v.base_color;
                Field::Rgb([r, g, b])
            })
            .told("Linear; the texture and the vertices' colors multiply it"),
            MaterialRow {
                enabled: self.alpha_mode != AlphaMode::Opaque,
                ..MaterialRow::factor("Alpha", |v| Field::Number(&mut v.base_color[3]))
                    .told("An opaque material ignores it")
            },
        ];
        if self.is_cut_out() {
            rows.push(
                MaterialRow::factor("Cutoff", |v| Field::Number(&mut v.alpha_cutoff))
                    .told("What has less alpha than this is cut out"),
            );
        }
        rows
    }

    fn lit_rows(&self) -> Vec<MaterialRow> {
        let file = &self.file;
        let mut rows = vec![
            MaterialRow::factor("Metallic", |v| Field::Number(&mut v.metallic)),
            MaterialRow::factor("Roughness", |v| Field::Number(&mut v.roughness)),
            MaterialRow::color("Emissive", |v| Field::Color(&mut v.emissive))
                .told("The color it glows in"),
            MaterialRow::slider("Strength", file.emissive_strength_range(), (2, ""), |v| {
                Field::Number(&mut v.emissive_strength)
            })
            .told("How bright it glows"),
        ];
        if self.has_occlusion_map() {
            rows.push(
                MaterialRow::factor("Occlusion", |v| Field::Number(&mut v.occlusion_strength))
                    .told("How much of the occlusion texture's shade shows"),
            );
        }
        if self.has_normal_map() {
            rows.push(
                MaterialRow::slider("Normal scale", file.normal_scale_range(), (2, ""), |v| {
                    Field::Number(&mut v.normal_scale)
                })
                .told("How far the normal texture bends the surface"),
            );
        }
        rows.extend([
            MaterialRow::slider("IOR", IOR_RANGE, (2, ""), |v| Field::Number(&mut v.ior))
                .told("Index of refraction: how much a surface that is no metal reflects head on"),
            MaterialRow::factor("Specular", |v| Field::Number(&mut v.specular))
                .told("How strong that reflection is; 0 takes it away"),
        ]);
        rows
    }

    /// The layers the file lays on the material.
    fn layer_rows(&self) -> Vec<MaterialRow> {
        let mut rows = Vec::new();
        if self.has_clearcoat() {
            rows.extend([
                MaterialRow::factor("Clearcoat", |v| Field::Number(&mut v.layers.clearcoat)),
                MaterialRow::factor("Coat rough.", |v| {
                    Field::Number(&mut v.layers.clearcoat_roughness)
                }),
            ]);
        }
        if self.has_sheen() {
            rows.extend([
                MaterialRow::color("Sheen", |v| Field::Color(&mut v.layers.sheen_color))
                    .told("The color of a cloth's fibers"),
                MaterialRow::factor("Sheen rough.", |v| {
                    Field::Number(&mut v.layers.sheen_roughness)
                }),
            ]);
        }
        if self.has_anisotropy() {
            let turn = 0.0..=ROTATION_RANGE.end().to_degrees();
            rows.extend([
                MaterialRow::factor("Anisotropy", |v| Field::Number(&mut v.layers.anisotropy))
                    .told("How far highlights stretch along the brushing"),
                MaterialRow::slider("Brushing", turn, (0, "°"), |v| {
                    Field::Angle(&mut v.layers.anisotropy_rotation)
                })
                .told("Which way they stretch"),
            ]);
        }
        rows
    }

    fn film_rows(&self) -> Vec<MaterialRow> {
        if !self.has_iridescence() {
            return Vec::new();
        }
        let thickness = self.file.iridescence_thickness_range();
        vec![
            MaterialRow::factor("Iridescence", |v| Field::Number(&mut v.layers.iridescence))
                .told("How much of a thin film's colors the highlight shows"),
            MaterialRow::slider("Film IOR", IOR_RANGE, (2, ""), |v| {
                Field::Number(&mut v.layers.iridescence_ior)
            })
            .told("The film's index of refraction"),
            MaterialRow::slider("Film", thickness, (0, " nm"), |v| {
                Field::Number(&mut v.layers.iridescence_thickness)
            })
            .told("How thick the film is, which sets its colors"),
        ]
    }

    /// Of a material that light goes through.
    fn glass_rows(&self) -> Vec<MaterialRow> {
        let mut rows = Vec::new();
        if self.has_transmission() {
            rows.push(
                MaterialRow::factor("Transmission", |v| {
                    Field::Number(&mut v.layers.transmission)
                })
                .told("How much of the light that would scatter goes through instead"),
            );
        }
        if self.has_volume() {
            let thickness = self.file.thickness_range();
            let distance = self.file.attenuation_distance_range();
            rows.extend([
                MaterialRow::slider("Thickness", thickness, (2, ""), |v| {
                    Field::Number(&mut v.layers.thickness)
                })
                .told("How thick the raster modes take the body for; at 0 it is a thin wall in every mode"),
                MaterialRow::color("Attenuation", |v| {
                    Field::Color(&mut v.layers.attenuation_color)
                })
                .told("What is left of white light after the distance below"),
                MaterialRow::slider("Att. distance", distance, (2, ""), |v| {
                    Field::Number(&mut v.layers.attenuation_distance)
                })
                .told("How far into the body that is; at 0 nothing is lost"),
            ]);
        }
        if self.has_dispersion() {
            let range = self.file.dispersion_range();
            rows.push(
                MaterialRow::slider("Dispersion", range, (2, ""), |v| {
                    Field::Number(&mut v.layers.dispersion)
                })
                .told("How far the body spreads the colors it bends: 20 over its Abbe number"),
            );
        }
        rows
    }

    /// The file's name for it, and how far an edit reaches.
    pub fn title(&self) -> String {
        let name = if self.name.is_empty() {
            "Without a name"
        } else {
            &self.name
        };
        match self.parts {
            1 => format!("{name}, on this part alone"),
            parts => format!("{name}, on {parts} parts"),
        }
    }

    /// What no edit changes: how it is drawn, then its textures.
    pub fn notes(&self) -> [String; 2] {
        let mut kind = match self.alpha_mode {
            AlphaMode::Opaque => "Opaque",
            AlphaMode::Mask(_) => "Cut out by its alpha",
            AlphaMode::Blend => "Blended by its alpha",
        }
        .to_owned();
        if self.double_sided {
            kind += ", double-sided";
        }
        if self.unlit {
            kind += ", unlit";
        }
        let textures = TEXTURE_SLOTS.iter().zip(&self.textures);
        let textures: Vec<String> = textures
            .filter_map(|(slot, size)| size.map(|(w, h)| format!("{slot} {w} × {h}")))
            .collect();
        let textures = if textures.is_empty() {
            "No textures".to_owned()
        } else {
            textures.join(", ")
        };
        [kind, textures]
    }
}

impl EditableLight {
    /// The rows of its kind while it has `values`, which its cones hang on; the switch is no row.
    pub fn rows(&self, values: &LightValues) -> Vec<LightRow> {
        let unit = match self.kind {
            CpuLightKind::Directional => "Lux",
            CpuLightKind::Point | CpuLightKind::Spot { .. } => "Candela",
        };
        let mut rows = vec![
            LightRow::color("Color", |v| Field::Color(&mut v.color))
                .told("Click the swatch for the picker"),
            LightRow::slider("Intensity", self.file.intensity_range(), (1, ""), |v| {
                Field::Number(&mut v.intensity)
            })
            .told(unit),
        ];
        if self.kind == CpuLightKind::Directional {
            return rows;
        }
        rows.push(
            LightRow::slider("Range", self.file.range_range(), (1, ""), |v| {
                Field::Number(&mut v.range)
            })
            .told("How far it reaches, in scene units; 0 has no limit"),
        );
        if matches!(self.kind, CpuLightKind::Spot { .. }) {
            let inner = inner_cone_range(values.outer_deg);
            rows.extend([
                LightRow::slider("Inner cone", inner, (1, "°"), |v| {
                    Field::Number(&mut v.inner_deg)
                })
                .told("From the axis to where it begins to fade"),
                LightRow::slider("Outer cone", OUTER_CONE_RANGE, (1, "°"), |v| {
                    Field::Number(&mut v.outer_deg)
                })
                .told("From the axis to its edge"),
            ]);
        }
        rows
    }

    /// The file's name for it, else its place in the list.
    pub fn title(&self, index: usize) -> String {
        if self.name.is_empty() {
            format!("Light {}", index + 1)
        } else {
            self.name.clone()
        }
    }

    pub fn kind_name(&self) -> &'static str {
        match self.kind {
            CpuLightKind::Point => "Point",
            CpuLightKind::Spot { .. } => "Spot",
            CpuLightKind::Directional => "Directional",
        }
    }
}
