//! Lines in the scene over its picture: its boxes, its lights' reach, its shadow maps and the view that culls. A
//! renderer says where these lie and draws the lines as they come, whole in front of the scene and faintly behind it.

use std::f32::consts::TAU;

use glam::{Mat4, Vec3};

use crate::screen_view::box_edges;

/// One switch beside the debug view; the value is its bit in [`LineSets`], which the C++ engine keeps too.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum LineSet {
    Boxes = 1,
    LightRanges = 2,
    ShadowCascades = 4,
    CullingFrustum = 8,
}

impl LineSet {
    /// The editor's order.
    pub const ALL: [Self; 4] = [
        Self::Boxes,
        Self::LightRanges,
        Self::ShadowCascades,
        Self::CullingFrustum,
    ];

    /// The editor's label and what the lines show.
    fn texts(self) -> [&'static str; 2] {
        match self {
            Self::Boxes => [
                "Boxes",
                "The box of each mesh, which culling tests, and the scene's in white",
            ],
            Self::LightRanges => [
                "Light ranges",
                "Where a point or spot light ends; one without a range is a small star",
            ],
            Self::ShadowCascades => [
                "Cascade boxes",
                "What each of the Sun's shadow maps covers: red, green, blue from the camera on",
            ],
            Self::CullingFrustum => [
                "Culling frustum",
                "The view that culls, held where the camera is now: move on and see from outside what it leaves out",
            ],
        }
    }

    pub fn label(self) -> &'static str {
        self.texts()[0]
    }

    /// One line on what the lines show, for a hover text.
    pub fn hint(self) -> &'static str {
        self.texts()[1]
    }
}

/// The switches that are on, none by default.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LineSets(pub u8);

impl LineSets {
    pub const NONE: Self = Self(0);

    pub fn has(self, set: LineSet) -> bool {
        self.0 & set as u8 != 0
    }

    pub fn with(self, set: LineSet, on: bool) -> Self {
        Self(self.0 & !(set as u8) | if on { set as u8 } else { 0 })
    }

    pub fn any(self) -> bool {
        self != Self::NONE
    }
}

/// The view that culls. The culling frustum's switch holds it, and its lines then show the held one.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CullingView {
    held: Option<Mat4>,
}

impl CullingView {
    /// What this frame culls with: `camera`, or the view that was the camera's when the switch went on.
    pub fn of_frame(&mut self, sets: LineSets, camera: Mat4) -> Mat4 {
        if !sets.has(LineSet::CullingFrustum) {
            self.held = None;
            return camera;
        }
        *self.held.get_or_insert(camera)
    }

    /// Takes the camera's view anew with the next frame, as for another scene.
    pub fn let_go(&mut self) {
        self.held = None;
    }
}

/// Where the lines of one frame lie; what no switch asks for may stay empty.
#[derive(Clone, Copy, Debug, Default)]
pub struct LineScene<'a> {
    pub sets: LineSets,
    /// The boxes' lower and upper corners.
    pub scene_box: Option<[Vec3; 2]>,
    pub mesh_boxes: &'a [[Vec3; 2]],
    /// Four rows a light, as `punctual_light.slang` reads them.
    pub lights: &'a [[f32; 4]],
    /// World to each shadow map's clip space, the finest first.
    pub cascades: &'a [Mat4],
    /// World to clip space of the view that culls.
    pub culling: Mat4,
}

/// An end of a line for the GPU: its place in clip space, and its colour as light.
pub type LineVertex = [[f32; 4]; 2];

const WHITE: Vec3 = Vec3::ONE;
const MESH: Vec3 = Vec3::new(0.05, 0.6, 1.0);
const LIGHT: Vec3 = Vec3::new(1.0, 0.45, 0.02);
const CULLING: Vec3 = Vec3::new(1.0, 0.05, 0.8);
/// The colours the shadow cascades' debug view has, whose 64 of 255 is this light.
const CASCADES: [Vec3; 3] = [
    Vec3::new(1.0, 0.05, 0.05),
    Vec3::new(0.05, 1.0, 0.05),
    Vec3::new(0.05, 0.05, 1.0),
];

/// Straight parts of a whole circle.
const CIRCLE_PARTS: usize = 48;
/// Lines from a spot light to the rim of what it lights.
const SPOKES: usize = 8;
/// Half a star's width, as a share of the scene's box from corner to corner.
const STAR_SHARE: f32 = 0.02;
/// A line lies nearer the eye by this share of its distance, or a face would hide the edges of the box around it.
const NEARER: f32 = 1.0 / 256.0;

/// The kinds of light in a row's last number: 3 is a sun, which reaches everywhere.
const POINT: f32 = 1.0;
const SPOT: f32 = 2.0;

impl LineScene<'_> {
    /// Every line's two ends for a camera with this `view_proj`, whose depth is reversed as [`crate::lens`] makes it.
    /// The picture is exposed by `exposure_ev`, which the colours take back: a line is as bright at night as by day.
    pub fn vertices(&self, view_proj: &Mat4, exposure_ev: f32) -> Vec<LineVertex> {
        let mut lines = Lines::default();
        if self.sets.has(LineSet::Boxes) {
            for &mesh_box in self.mesh_boxes {
                lines.world_box(mesh_box, MESH);
            }
            if let Some(scene_box) = self.scene_box {
                lines.world_box(scene_box, WHITE);
            }
        }
        if self.sets.has(LineSet::LightRanges) {
            let diagonal = self.scene_box.map_or(0.0, |[min, max]| min.distance(max));
            for light in self.lights.as_chunks::<4>().0 {
                lines.light(light, STAR_SHARE * diagonal);
            }
        }
        if self.sets.has(LineSet::ShadowCascades) {
            for (cascade, colour) in self.cascades.iter().zip(CASCADES) {
                lines.clip_box(cascade, colour);
            }
        }
        if self.sets.has(LineSet::CullingFrustum) {
            lines.clip_box(&self.culling, CULLING);
        }
        lines.vertices(view_proj, exposure_ev)
    }
}

/// Lines in the world.
#[derive(Default)]
struct Lines(Vec<([Vec3; 2], Vec3)>);

impl Lines {
    fn add(&mut self, from: Vec3, to: Vec3, colour: Vec3) {
        // A light at no number, or a matrix without an inverse, has no place.
        if from.is_finite() && to.is_finite() {
            self.0.push(([from, to], colour));
        }
    }

    fn corners(&mut self, corners: [Vec3; 8], colour: Vec3) {
        for (from, to) in box_edges() {
            self.add(corners[from], corners[to], colour);
        }
    }

    /// The box between two corners, unless it is unknown and so the wrong way round.
    fn world_box(&mut self, [min, max]: [Vec3; 2], colour: Vec3) {
        if min.cmple(max).all() {
            self.corners(cube(min, max), colour);
        }
    }

    /// What a view with this matrix takes in.
    fn clip_box(&mut self, view_proj: &Mat4, colour: Vec3) {
        let to_world = view_proj.inverse();
        let clip = cube(Vec3::new(-1.0, -1.0, 0.0), Vec3::ONE);
        self.corners(clip.map(|corner| to_world.project_point3(corner)), colour);
    }

    fn light(&mut self, [place, reach, toward, cone]: &[[f32; 4]; 4], star: f32) {
        let [x, y, z, kind] = *place;
        let at = Vec3::new(x, y, z);
        let range = reach[3];
        let axis = Vec3::new(toward[0], toward[1], toward[2]).normalize_or_zero();
        if kind != POINT && kind != SPOT {
            return;
        }
        if range <= 0.0 || !range.is_finite() {
            let half = if star > 0.0 { star } else { STAR_SHARE };
            for arm in Vec3::AXES {
                self.add(at - half * arm, at + half * arm, LIGHT);
            }
        } else if kind == POINT {
            for [right, up] in [[Vec3::X, Vec3::Y], [Vec3::Y, Vec3::Z], [Vec3::Z, Vec3::X]] {
                self.arc(at, [range * right, range * up], 0.0..TAU);
            }
        } else if axis != Vec3::ZERO {
            self.cone(at, range * axis, cone[0].clamp(-1.0, 1.0).acos());
        }
    }

    /// The part of a sphere about `at` within `half_angle` of `axis`, which is as long as the sphere's radius.
    fn cone(&mut self, at: Vec3, axis: Vec3, half_angle: f32) {
        let (right, up) = axis.normalize_or_zero().any_orthonormal_pair();
        let (sin, cos) = half_angle.sin_cos();
        let side = axis.length() * sin;
        let rim = [side * right, side * up];
        let middle = at + cos * axis;
        self.arc(middle, rim, 0.0..TAU);
        for spoke in 0..SPOKES {
            let end = middle + around(rim, spoke as f32 / SPOKES as f32 * TAU);
            self.add(at, end, LIGHT);
        }
        for across in [right, up] {
            let round = [axis, axis.length() * across];
            self.arc(at, round, -half_angle..half_angle);
        }
    }

    /// Part of the ellipse about `centre` that `axes` span.
    fn arc(&mut self, centre: Vec3, axes: [Vec3; 2], angles: std::ops::Range<f32>) {
        let turn = angles.end - angles.start;
        let parts = ((turn / TAU * CIRCLE_PARTS as f32).ceil() as usize).max(1);
        let point =
            |part: usize| centre + around(axes, angles.start + turn * part as f32 / parts as f32);
        for part in 0..parts {
            self.add(point(part), point(part + 1), LIGHT);
        }
    }

    fn vertices(&self, view_proj: &Mat4, exposure_ev: f32) -> Vec<LineVertex> {
        let light = (-exposure_ev).exp2();
        let light = if light.is_finite() { light } else { 1.0 };
        let ends = self
            .0
            .iter()
            .flat_map(|&(ends, colour)| ends.map(|end| (end, colour)));
        ends.map(|(end, colour)| {
            let mut clip = *view_proj * end.extend(1.0);
            // The depth is near / distance, so a larger one is nearer by the same share.
            clip.z *= 1.0 + NEARER;
            [clip.to_array(), (light * colour).extend(1.0).to_array()]
        })
        .collect()
    }
}

/// A box's corners, x turning fastest, then y.
fn cube(min: Vec3, max: Vec3) -> [Vec3; 8] {
    std::array::from_fn(|corner| {
        let far = |bit: usize| corner >> bit & 1 == 1;
        Vec3::select(glam::BVec3::new(far(0), far(1), far(2)), max, min)
    })
}

fn around([right, up]: [Vec3; 2], angle: f32) -> Vec3 {
    let (sin, cos) = angle.sin_cos();
    cos * right + sin * up
}

#[cfg(test)]
mod tests {
    use glam::camera::rh::proj::directx as clip;
    use glam::camera::rh::view::look_at_mat4;

    use super::*;
    use crate::lens::perspective;
    use crate::viewport::SceneViewport;

    const UNIT: [Vec3; 2] = [Vec3::ZERO, Vec3::ONE];

    fn only(set: LineSet) -> LineSets {
        LineSets::NONE.with(set, true)
    }

    /// The ends back in the world, which an identity camera shows but for its nudge, and their colours.
    fn drawn(scene: &LineScene<'_>) -> Vec<(Vec3, Vec3)> {
        let vertices = scene.vertices(&Mat4::IDENTITY, 0.0);
        let world = |[place, colour]: LineVertex| {
            let [x, y, z, w] = place;
            assert_eq!((w, colour[3]), (1.0, 1.0));
            let place = Vec3::new(x, y, z / (1.0 + NEARER));
            (place, Vec3::from_slice(&colour[..3]))
        };
        vertices.into_iter().map(world).collect()
    }

    fn has_corner(ends: &[(Vec3, Vec3)], corner: Vec3) -> bool {
        ends.iter().any(|end| end.0.abs_diff_eq(corner, 1e-3))
    }

    fn light(kind: f32, range: f32, toward: Vec3, cos_outer: f32) -> [[f32; 4]; 4] {
        [
            [1.0, 2.0, 3.0, kind],
            [9.0, 9.0, 9.0, range],
            [toward.x, toward.y, toward.z, 1.0],
            [cos_outer, 0.0, 0.0, 0.0],
        ]
    }

    fn lit(light: &[[f32; 4]; 4]) -> Vec<(Vec3, Vec3)> {
        drawn(&LineScene {
            sets: only(LineSet::LightRanges),
            scene_box: Some([Vec3::ZERO, Vec3::new(30.0, 40.0, 0.0)]),
            lights: light,
            ..LineScene::default()
        })
    }

    #[test]
    fn every_switch_has_its_own_bit_and_texts_and_is_off_at_first() {
        assert!(!LineSets::default().any());
        let mut all = LineSets::NONE;
        let mut texts: Vec<&str> = Vec::new();
        for set in LineSet::ALL {
            assert!(!all.has(set), "{set:?} shares a bit");
            all = all.with(set, true);
            assert!(all.has(set) && only(set).any());
            assert_eq!(only(set).with(set, false), LineSets::NONE);
            texts.extend([set.label(), set.hint()]);
        }
        assert_eq!(all, LineSets(15), "the C++ engine keeps these bits");
        texts.sort_unstable();
        texts.dedup();
        assert_eq!(texts.len(), 2 * LineSet::ALL.len());
    }

    #[test]
    fn the_culling_view_stays_where_the_camera_was_until_its_switch_goes_off() {
        let [first, second, third] =
            [1.0, 2.0, 3.0].map(|x| Mat4::from_translation(Vec3::new(x, 0.0, 0.0)));
        let held = only(LineSet::CullingFrustum);
        let mut view = CullingView::default();
        assert_eq!(view.of_frame(only(LineSet::Boxes), first), first);
        assert_eq!(view.of_frame(held, second), second);
        assert_eq!(view.of_frame(held, third), second);
        view.let_go();
        assert_eq!(view.of_frame(held, third), third, "another scene");
        assert_eq!(view.of_frame(LineSets::NONE, first), first);
        assert_eq!(view.of_frame(held, second), second);
    }

    #[test]
    fn nothing_is_drawn_of_what_no_switch_asks_for() {
        let mut scene = LineScene {
            sets: LineSets::NONE,
            scene_box: Some(UNIT),
            mesh_boxes: &[UNIT],
            lights: &light(POINT, 2.0, Vec3::X, 0.0),
            cascades: &[Mat4::IDENTITY],
            culling: Mat4::IDENTITY,
        };
        assert!(drawn(&scene).is_empty());
        let mut kinds: Vec<Vec3> = Vec::new();
        for set in LineSet::ALL {
            scene.sets = only(set);
            let ends = drawn(&scene);
            assert!(!ends.is_empty() && ends.len().is_multiple_of(2), "{set:?}");
            assert!(ends.iter().all(|end| !kinds.contains(&end.1)), "{set:?}");
            kinds.extend(ends.iter().map(|end| end.1));
        }
    }

    #[test]
    fn a_box_has_its_twelve_edges_and_an_unknown_one_none() {
        let mesh = [Vec3::new(2.0, 0.0, 0.0), Vec3::new(3.0, 5.0, 1.0)];
        let ends = drawn(&LineScene {
            sets: only(LineSet::Boxes),
            scene_box: Some(UNIT),
            mesh_boxes: &[mesh, [Vec3::ONE, Vec3::ZERO], [Vec3::NAN, Vec3::ONE]],
            ..LineScene::default()
        });
        assert_eq!(ends.len(), 2 * 2 * 12);
        let (of_mesh, of_scene) = ends.split_at(24);
        for (ends, [min, max], colour) in [(of_mesh, mesh, MESH), (of_scene, UNIT, WHITE)] {
            let mut length = 0.0;
            for pair in ends.as_chunks::<2>().0 {
                let along = (pair[1].0 - pair[0].0).abs();
                let size = max - min;
                assert!(Vec3::AXES.iter().any(|axis| along == size * axis));
                assert!(pair.iter().all(|end| end.1 == colour));
                length += along.element_sum();
            }
            assert_eq!(length, 4.0 * (max - min).element_sum());
            for corner in cube(min, max) {
                assert!(has_corner(ends, corner), "{corner}");
            }
        }
    }

    #[test]
    fn a_point_light_is_a_sphere_of_three_circles() {
        let ends = lit(&light(POINT, 2.5, Vec3::ZERO, 0.0));
        assert_eq!(ends.len(), 2 * 3 * CIRCLE_PARTS);
        let centre = Vec3::new(1.0, 2.0, 3.0);
        for (place, colour) in &ends {
            assert!((place.distance(centre) - 2.5).abs() < 1e-4, "{place}");
            assert_eq!(*colour, LIGHT);
        }
        for axis in Vec3::AXES {
            assert!(has_corner(&ends, centre + 2.5 * axis));
            assert!(has_corner(&ends, centre - 2.5 * axis));
        }
    }

    #[test]
    fn a_spot_light_is_a_cone_with_the_cap_its_range_ends_in() {
        let (centre, half) = (Vec3::new(1.0, 2.0, 3.0), 30f32.to_radians());
        let ends = lit(&light(SPOT, 4.0, Vec3::new(0.0, -7.0, 0.0), half.cos()));
        let (mut apex, mut rim) = (0, 0);
        for (place, _) in &ends {
            let from = *place - centre;
            if from.length() < 1e-4 {
                apex += 1;
                continue;
            }
            assert!((from.length() - 4.0).abs() < 1e-3, "{place}");
            let aside = from.angle_between(Vec3::NEG_Y);
            assert!(aside < half + 1e-3, "{place} is {aside} off the axis");
            rim += usize::from(aside > half - 1e-3);
        }
        assert_eq!(apex, SPOKES);
        // The circle's ends, each spoke's and both ends of the two arcs over the cap.
        assert_eq!(rim, 2 * CIRCLE_PARTS + SPOKES + 4);
        assert!(has_corner(&ends, centre - Vec3::new(0.0, 4.0, 0.0)));
        assert!(lit(&light(SPOT, 4.0, Vec3::ZERO, 0.5)).is_empty());
    }

    #[test]
    fn a_light_without_a_range_is_a_star_and_a_sun_is_nothing() {
        let centre = Vec3::new(1.0, 2.0, 3.0);
        for unbounded in [
            light(POINT, 0.0, Vec3::X, 0.0),
            light(SPOT, f32::INFINITY, Vec3::X, 0.5),
        ] {
            let ends = lit(&unbounded);
            assert_eq!(ends.len(), 6);
            // The scene's box is 50 from corner to corner.
            assert!(ends
                .iter()
                .all(|end| (end.0.distance(centre) - 1.0).abs() < 1e-4));
        }
        let alone = LineScene {
            sets: only(LineSet::LightRanges),
            lights: &light(POINT, 0.0, Vec3::X, 0.0),
            ..LineScene::default()
        };
        let ends = drawn(&alone);
        assert!((ends[0].0.distance(centre) - STAR_SHARE).abs() < 1e-5);
        assert!(lit(&light(3.0, 5.0, Vec3::X, 0.0)).is_empty());
        let nowhere = [[f32::NAN; 4], [1.0; 4], [1.0; 4], [1.0; 4]];
        assert!(lit(&nowhere).is_empty());
    }

    #[test]
    fn the_shadow_maps_and_the_culling_view_show_all_they_take_in() {
        let eye = Vec3::new(0.0, 0.0, 10.0);
        let light = clip::orthographic(-3.0, 3.0, -2.0, 2.0, 0.0, 8.0)
            * look_at_mat4(eye, Vec3::ZERO, Vec3::Y);
        let no_inverse = Mat4::ZERO;
        let ends = drawn(&LineScene {
            sets: only(LineSet::ShadowCascades),
            cascades: &[light, no_inverse, light, light],
            ..LineScene::default()
        });
        assert_eq!(ends.len(), 2 * 24, "a fourth map does not exist");
        for corner in cube(Vec3::new(-3.0, -2.0, 2.0), Vec3::new(3.0, 2.0, 10.0)) {
            assert!(has_corner(&ends[..24], corner), "{corner}");
        }
        assert_eq!((ends[0].1, ends[24].1), (CASCADES[0], CASCADES[2]));

        let lens = perspective(90.0, 2.0, 1.0, 5.0, SceneViewport::FULL);
        let ends = drawn(&LineScene {
            sets: only(LineSet::CullingFrustum),
            culling: lens * look_at_mat4(eye, Vec3::ZERO, Vec3::Y),
            ..LineScene::default()
        });
        assert_eq!(ends.len(), 24);
        for distance in [1.0, 5.0] {
            let corner = eye + distance * Vec3::new(-2.0, 1.0, -1.0);
            assert!(has_corner(&ends, corner), "{corner}");
        }
        assert!(ends.iter().all(|end| end.1 == CULLING));
    }

    #[test]
    fn a_line_lies_a_little_before_its_place_and_keeps_its_brightness() {
        let lens = perspective(45.0, 1.5, 0.1, 100.0, SceneViewport::FULL);
        let view_proj = lens * look_at_mat4(Vec3::new(4.0, 3.0, 9.0), Vec3::ZERO, Vec3::Y);
        let scene = LineScene {
            sets: only(LineSet::Boxes),
            scene_box: Some(UNIT),
            ..LineScene::default()
        };
        let vertices = scene.vertices(&view_proj, 3.0);
        for ([place, colour], (world, _)) in vertices.iter().zip(drawn(&scene)) {
            let exact = view_proj * world.extend(1.0);
            assert!((place[0] - exact.x).abs() < 1e-4 && (place[1] - exact.y).abs() < 1e-4);
            assert!((place[3] - exact.w).abs() < 1e-4);
            let nearer = place[2] / exact.z - 1.0;
            assert!((nearer - NEARER).abs() < 1e-3, "{nearer}");
            assert_eq!(*colour, [0.125, 0.125, 0.125, 1.0]);
        }
        let endless = scene.vertices(&view_proj, f32::NEG_INFINITY);
        assert_eq!(endless[0][1], [1.0; 4]);
    }
}
