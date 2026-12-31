//! What a click on the picture meets: the loaded model's triangles, kept small, at the pose on screen.

use glam::{Mat4, Vec3};

use crate::flat::{FlatModel, FlatRange};
use crate::rig::{FlatRig, RigAnimator, RigPart};
use crate::scene::{CpuPrimitive, CpuScene};
use crate::skin::blend;
use kataglyphis_render_core::ray::Ray;

/// Triangles with a box of their own; a file's neighbours mostly lie side by side.
const RUN: usize = 128;

/// Every drawn part's triangles in 6 bytes a vertex and 12 a triangle, for clicks alone.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PickModel {
    parts: Vec<PickPart>,
}

/// One part at rest: the geometry of a [`CpuPrimitive`] or of a [`crate::flat::FlatRange`].
#[derive(Clone, Debug, Default, PartialEq)]
struct PickPart {
    low: Vec3,
    /// What one step of a corner's sixteen bits is, per axis.
    step: Vec3,
    corners: Vec<[u16; 3]>,
    triangles: Vec<[u32; 3]>,
    /// The box of every [`RUN`] triangles.
    runs: Vec<(Vec3, Vec3)>,
    /// Each corner's joints and weights; empty for a part without a skin.
    skin: Vec<([u16; 4], [f32; 4])>,
    /// Each morph target's moves, corner by corner.
    targets: Vec<Vec<Vec3>>,
    two_sided: bool,
}

/// How a part stands on screen.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PickPose {
    /// Places what no joint moves.
    pub own: Mat4,
    /// The skin's joints, each times its inverse bind matrix.
    pub joints: Vec<Mat4>,
    /// One a morph target.
    pub weights: Vec<f32>,
    /// Left of all that, once for each time the part is drawn; empty for once where it is.
    pub instances: Vec<Mat4>,
}

/// The first thing a ray meets.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Picked {
    pub part: usize,
    /// Which of the pose's instances, 0 without any.
    pub instance: usize,
    /// In lengths of the ray's direction.
    pub distance: f32,
}

impl PickModel {
    /// One part a primitive, in the scene's order.
    pub fn of_scene(scene: &CpuScene) -> Self {
        let parts = scene.primitives.iter().map(PickPart::of_primitive);
        Self {
            parts: parts.collect(),
        }
    }

    pub fn len(&self) -> usize {
        self.parts.len()
    }

    pub fn is_empty(&self) -> bool {
        self.parts.is_empty()
    }

    /// The nearest surface along `ray` that a camera there would see, with every part at its `pose`. A cut-out hole
    /// counts as its surface, and so does glass.
    pub fn nearest(&self, ray: &Ray, pose: impl Fn(usize) -> PickPose) -> Option<Picked> {
        let mut found: Option<Picked> = None;
        for (index, part) in self.parts.iter().enumerate() {
            let pose = pose(index);
            let moved = part.moved(&pose);
            for (instance, matrix) in pose.placements(moved.is_some()).enumerate() {
                let far = found.map_or(f32::INFINITY, |found| found.distance);
                let met = ray
                    .within(matrix)
                    .and_then(|ray| part.nearest(&ray, moved.as_deref(), far));
                if let Some(distance) = met {
                    found = Some(Picked {
                        part: index,
                        instance,
                        distance,
                    });
                }
            }
        }
        found
    }

    /// The eight corners of the box around an instance of a part, x turning fastest; `None` for one there is not.
    pub fn corners(&self, part: usize, instance: usize, pose: &PickPose) -> Option<[Vec3; 8]> {
        let part = self.parts.get(part).filter(|p| !p.triangles.is_empty())?;
        let moved = part.moved(pose);
        let matrix = pose.placements(moved.is_some()).nth(instance)?;
        let whole = (part.low, part.low + part.step * f32::from(u16::MAX));
        let (low, high) = moved.map_or(whole, |at| around(at.iter().copied()));
        Some(std::array::from_fn(|corner| {
            let side = |bit: usize| (corner >> bit & 1) as f32;
            matrix.transform_point3(low + (high - low) * Vec3::new(side(0), side(1), side(2)))
        }))
    }
}

impl PickPose {
    /// The matrix of each time the part is drawn; a `moved` part's corners have been through its own.
    fn placements(&self, moved: bool) -> impl Iterator<Item = Mat4> + '_ {
        let own = if moved { Mat4::IDENTITY } else { self.own };
        let once = self.instances.is_empty().then_some(Mat4::IDENTITY);
        let drawn = self.instances.iter().copied().chain(once);
        drawn.map(move |instance| instance * own)
    }
}

/// The box around `points`, leaving out the ones that are nowhere; low above high for none.
fn around(points: impl Iterator<Item = Vec3>) -> (Vec3, Vec3) {
    let none = (Vec3::INFINITY, Vec3::NEG_INFINITY);
    let points = points.filter(|p| p.is_finite());
    points.fold(none, |(low, high), p| (low.min(p), high.max(p)))
}

impl PickPart {
    fn of_primitive(primitive: &CpuPrimitive) -> Self {
        let skinned = primitive.skin_index.is_some();
        let skin = primitive.vertices.iter().filter(|_| skinned);
        Self {
            skin: skin
                .map(|v| (v.joints.map(|joint| joint as u16), v.weights))
                .collect(),
            targets: primitive
                .morph_targets
                .iter()
                .map(|target| target.position_deltas.clone())
                .collect(),
            two_sided: primitive.material.double_sided,
            ..Self::at_rest(
                primitive.vertices.iter().map(|v| v.position.into()),
                primitive.indices.as_chunks::<3>().0,
            )
        }
    }

    fn at_rest(
        positions: impl ExactSizeIterator<Item = Vec3> + Clone,
        triangles: &[[u32; 3]],
    ) -> Self {
        let (low, high) = around(positions.clone());
        if low.x > high.x {
            return Self::default();
        }
        let step = (high - low) / f32::from(u16::MAX);
        let whole = step.map(|s| if s > 0.0 { 1.0 / s } else { 0.0 });
        let there: Vec<bool> = positions.clone().map(Vec3::is_finite).collect();
        let is_there = |corner: &u32| there.get(*corner as usize) == Some(&true);
        let mut part = Self {
            low,
            step,
            corners: positions
                .map(|p| ((p - low) * whole).round().to_array().map(|c| c as u16))
                .collect(),
            triangles: triangles
                .iter()
                .copied()
                .filter(|corners| corners.iter().all(is_there))
                .collect(),
            ..Self::default()
        };
        let runs = part.triangles.chunks(RUN);
        part.runs = runs
            .map(|run| around(run.as_flattened().iter().map(|&corner| part.corner(corner))))
            .collect();
        part
    }

    /// Only for a corner a kept triangle names.
    fn corner(&self, index: u32) -> Vec3 {
        let steps = self.corners[index as usize].map(f32::from);
        self.low + self.step * Vec3::from_array(steps)
    }

    /// Every corner where its joints and targets have it, `None` for a part neither moves.
    fn moved(&self, pose: &PickPose) -> Option<Vec<Vec3>> {
        let targets = self.targets.iter().zip(&pose.weights);
        let targets: Vec<_> = targets.filter(|(_, &weight)| weight != 0.0).collect();
        if self.skin.is_empty() && targets.is_empty() {
            return None;
        }
        let corners = 0..self.corners.len();
        let placed = corners.map(|index| {
            let rest = self.corner(index as u32);
            let at = targets.iter().fold(rest, |at, (moves, &weight)| {
                at + weight * moves.get(index).copied().unwrap_or(Vec3::ZERO)
            });
            let (held, weights) = self.skin.get(index).copied().unwrap_or_default();
            let matrix = blend(held.map(usize::from), weights, &pose.joints, pose.own);
            matrix.transform_point3(at)
        });
        Some(placed.collect())
    }

    /// `ray` in the part's own space, or in that of the corners `moved` holds, whose boxes and winding are no longer known.
    fn nearest(&self, ray: &Ray, moved: Option<&[Vec3]>, mut far: f32) -> Option<f32> {
        let mut found = None;
        for (run, &around) in self.triangles.chunks(RUN).zip(&self.runs) {
            if moved.is_none() && !ray.meets_box(around, far) {
                continue;
            }
            for corners in run {
                let [a, b, c] = corners
                    .map(|index| moved.map_or_else(|| self.corner(index), |at| at[index as usize]));
                let edges = [b - a, c - a];
                let faces = edges[0].cross(edges[1]).dot(ray.toward) < 0.0;
                if !faces && !self.two_sided && moved.is_none() {
                    continue;
                }
                if let Some(distance) = ray.meets_triangle(a, edges, 0.0, far) {
                    far = distance;
                    found = Some(distance);
                }
            }
        }
        found
    }
}

/// [`PickModel`] over a flattened model, one part a range, with what places each.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FlatPicker {
    model: PickModel,
    /// Where each range's shared mesh stands; none for one whose vertices are in the world.
    instances: Vec<Vec<Mat4>>,
    /// What a clip moves, by its range.
    rig: Vec<RigPart>,
}

impl FlatPicker {
    pub fn new(model: &FlatModel) -> Self {
        let part = |(index, range): (usize, &FlatRange)| {
            let moved = model.rig.parts.iter().find(|part| part.range == index);
            PickPart::of_range(model, range, moved)
        };
        let instances = model.ranges.iter().map(|range| {
            let run = range.first_instance..range.first_instance + range.instance_count;
            model.instances.get(run).unwrap_or_default().to_vec()
        });
        Self {
            model: PickModel {
                parts: model.ranges.iter().enumerate().map(part).collect(),
            },
            instances: instances.collect(),
            rig: model.rig.parts.clone(),
        }
    }

    /// The nearest range along `ray`, posed as `animator` last was and moved as a whole by `root`.
    pub fn nearest(&self, ray: &Ray, root: Mat4, animator: &RigAnimator) -> Option<Picked> {
        let mut filed = None;
        let animator = posed(animator, &mut filed);
        self.model
            .nearest(ray, |part| self.pose(part, root, animator))
    }

    /// [`PickModel::corners`] at the same pose.
    pub fn corners(&self, picked: Picked, root: Mat4, animator: &RigAnimator) -> Option<[Vec3; 8]> {
        let mut filed = None;
        let animator = posed(animator, &mut filed);
        let pose = self.pose(picked.part, root, animator);
        self.model.corners(picked.part, picked.instance, &pose)
    }

    /// Where that instance of `range` stands in the model; the identity for a range that is drawn once.
    pub fn place(&self, range: usize, instance: usize) -> Mat4 {
        let places = self.instances.get(range);
        places
            .and_then(|places| places.get(instance))
            .copied()
            .unwrap_or(Mat4::IDENTITY)
    }

    fn pose(&self, range: usize, root: Mat4, animator: &RigAnimator) -> PickPose {
        let shared = self.instances.get(range).map_or(&[][..], Vec::as_slice);
        let instances = match shared {
            [] => vec![root],
            _ => shared.iter().map(|&at| root * at).collect(),
        };
        let still = PickPose {
            instances,
            ..PickPose::default()
        };
        let Some(index) = self.rig.iter().position(|part| part.range == range) else {
            return still;
        };
        let part = &self.rig[index];
        let mut matrices = animator.matrices().iter().skip(part.first_matrix);
        let mut weights = vec![0.0; part.target_count];
        if let Some(pose) = animator.poses().get(index) {
            let run = pose.first_weight..pose.first_weight + pose.weight_count;
            for moved in animator.weights().get(run).unwrap_or_default() {
                if let Some(weight) = weights.get_mut(moved.target as usize) {
                    *weight = moved.weight;
                }
            }
        }
        PickPose {
            own: matrices.next().map_or(Mat4::IDENTITY, whole),
            joints: matrices.map(whole).collect(),
            weights,
            ..still
        }
    }
}

/// `animator` itself, or, before its first pose, `filed` at the file's own.
fn posed<'a>(animator: &'a RigAnimator, filed: &'a mut Option<RigAnimator>) -> &'a RigAnimator {
    if !animator.matrices().is_empty() || animator.matrix_count() == 0 {
        return animator;
    }
    let filed = filed.insert(animator.clone());
    filed.pose(usize::MAX, 0.0);
    filed
}

/// The matrix whose top three rows, row by row, are `rows`.
fn whole(rows: &[f32; 12]) -> Mat4 {
    let row = |i: usize| {
        [
            rows[4 * i],
            rows[4 * i + 1],
            rows[4 * i + 2],
            rows[4 * i + 3],
        ]
    };
    Mat4::from_cols_array_2d(&[row(0), row(1), row(2), [0.0, 0.0, 0.0, 1.0]]).transpose()
}

impl PickPart {
    fn of_range(model: &FlatModel, range: &FlatRange, moved: Option<&RigPart>) -> Self {
        let indices = range.index_start..range.index_start + range.index_count;
        let indices = model.indices.get(indices).unwrap_or_default();
        let base = range.vertex_base as u32;
        let triangles: Vec<[u32; 3]> = indices
            .as_chunks::<3>()
            .0
            .iter()
            .map(|corners| corners.map(|corner| corner.wrapping_sub(base)))
            .collect();
        let part = match moved {
            Some(part) => Self::of_rig(&model.rig, part, range.vertex_count, &triangles),
            None => {
                let vertices = range.vertex_base..range.vertex_base + range.vertex_count;
                let vertices = model.vertices.get(vertices).unwrap_or_default();
                Self::at_rest(vertices.iter().map(|v| v.position.into()), &triangles)
            }
        };
        Self {
            two_sided: range.double_sided,
            ..part
        }
    }

    fn of_rig(rig: &FlatRig, part: &RigPart, count: usize, triangles: &[[u32; 3]]) -> Self {
        let vertices = part.first_vertex..part.first_vertex + count;
        let vertices = rig.vertices.get(vertices).unwrap_or_default();
        let deltas = rig.deltas.get(part.first_delta..).unwrap_or_default();
        let targets = deltas.chunks(count.max(1)).take(part.target_count);
        Self {
            skin: vertices.iter().map(|v| (v.joints, v.weights)).collect(),
            targets: targets
                .map(|moves| moves.iter().map(|delta| delta.position.into()).collect())
                .collect(),
            ..Self::at_rest(vertices.iter().map(|v| v.position.into()), triangles)
        }
    }
}
