//! Garland-Heckbert quadric error metric decimation and the levels of detail both renderers draw: each level with its
//! own vertices, triangles and material ids, and how far it strays from the full mesh ([`deviation`]).

use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap};
use std::fmt;

use glam::{DMat3, DVec3, Vec3};

use crate::parallel::{self, Budget};
use crate::scene::{CpuPrimitive, Vertex};

mod deviation;

use deviation::FullMesh;

/// The share of the mesh's triangles each level keeps, finest first.
pub const LEVEL_SHARES: [f32; 4] = [0.5, 0.25, 0.125, 0.0625];

/// A mesh of fewer triangles gets no levels: a draw costs more than they do.
pub const MIN_TRIANGLES: usize = 32;

/// A level must drop at least this share of the triangles of the one before it, or the chain ends.
const MIN_SAVING: f32 = 0.2;

/// Weight of the virtual planes along open boundaries, which stop an open mesh eroding from its rim.
const BOUNDARY_WEIGHT: f64 = 100.0;

/// Relative determinant below which the 3x3 solve is singular; scaled by norm cubed, so unit-free.
const SINGULAR_EPSILON: f64 = 1e-10;

/// Symmetric 4x4 error quadric, upper triangle: a2 ab ac ad b2 bc bd c2 cd d2.
/// f64 because f32 sums of squares lose the small off-diagonal terms the 3x3 solve needs.
#[derive(Clone, Copy, Default, Debug)]
struct Quadric {
    m: [f64; 10],
}

impl Quadric {
    /// The fundamental quadric K_p = p * p^T for a plane, times `weight`.
    fn from_plane(n: DVec3, d: f64, weight: f64) -> Self {
        let (a, b, c) = (n.x, n.y, n.z);
        Self {
            m: [
                a * a,
                a * b,
                a * c,
                a * d,
                b * b,
                b * c,
                b * d,
                c * c,
                c * d,
                d * d,
            ]
            .map(|v| v * weight),
        }
    }

    fn add(&mut self, other: &Quadric) {
        for (dst, src) in self.m.iter_mut().zip(other.m.iter()) {
            *dst += *src;
        }
    }

    /// v^T Q v for the homogeneous point (v, 1).
    fn error(&self, v: DVec3) -> f64 {
        let [a2, ab, ac, ad, b2, bc, bd, c2, cd, d2] = self.m;
        a2 * v.x * v.x
            + 2.0 * ab * v.x * v.y
            + 2.0 * ac * v.x * v.z
            + 2.0 * ad * v.x
            + b2 * v.y * v.y
            + 2.0 * bc * v.y * v.z
            + 2.0 * bd * v.y
            + c2 * v.z * v.z
            + 2.0 * cd * v.z
            + d2
    }

    /// Position minimising `error`, or `None` when ill-conditioned, as every flat region is.
    fn optimal_position(&self) -> Option<DVec3> {
        let [a2, ab, ac, ad, b2, bc, bd, c2, cd, _] = self.m;
        let a = DMat3::from_cols(
            DVec3::new(a2, ab, ac),
            DVec3::new(ab, b2, bc),
            DVec3::new(ac, bc, c2),
        );
        let norm = [a2, ab, ac, b2, bc, c2]
            .iter()
            .fold(0.0f64, |acc, v| acc.max(v.abs()));
        if norm <= 0.0 {
            return None;
        }
        let det = a.determinant();
        if det.abs() < SINGULAR_EPSILON * norm * norm * norm {
            return None;
        }
        let solution = a.inverse() * DVec3::new(-ad, -bd, -cd);
        solution.is_finite().then_some(solution)
    }
}

/// A pending collapse; pushed, not decrease-keyed, so `versions` detects stale entries on pop.
#[derive(Clone, Copy, Debug)]
struct Candidate {
    /// Cost as an order-preserving integer, since f64 is not totally ordered (NaN).
    key: u64,
    v0: u32,
    v1: u32,
    version0: u32,
    version1: u32,
    target: DVec3,
}

impl Candidate {
    fn order(&self) -> (u64, u32, u32) {
        (self.key, self.v0, self.v1)
    }
}

impl PartialEq for Candidate {
    fn eq(&self, other: &Self) -> bool {
        self.order() == other.order()
    }
}
impl Eq for Candidate {}
impl Ord for Candidate {
    /// Reversed for a min-heap; ties break on vertex index so equal-cost collapses stay deterministic.
    fn cmp(&self, other: &Self) -> Ordering {
        other.order().cmp(&self.order())
    }
}
impl PartialOrd for Candidate {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Maps a non-negative f64 onto a u64 that sorts the same way.
fn cost_key(cost: f64) -> u64 {
    if cost.is_nan() {
        return u64::MAX;
    }
    cost.max(0.0).to_bits()
}

/// A triangle list to simplify.
#[derive(Clone, Copy, Debug, Default)]
pub struct Mesh<'a> {
    pub vertices: &'a [Vertex],
    pub indices: &'a [u32],
    /// One id per triangle, or none for a mesh of one material.
    pub materials: &'a [u32],
}

/// A simplified mesh. Its indices count from its own first vertex.
#[derive(Clone, Debug, Default)]
pub struct Level {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
    /// One id per triangle, or none where the mesh had none.
    pub materials: Vec<u32>,
    /// How far the level strays from the full mesh, in the mesh's own units; never less than the finer level's.
    pub error: f32,
}

/// Why a mesh cannot be simplified.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MeshFault {
    /// An index past the last vertex.
    Index { index: u32, vertices: usize },
    /// Indices that do not make whole triangles.
    Triangles { indices: usize },
    /// Neither no material id nor one per triangle.
    Materials { ids: usize, triangles: usize },
    /// A vertex whose position is not finite.
    Position { vertex: usize },
}

impl fmt::Display for MeshFault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Index { index, vertices } => {
                write!(f, "index {index} is past the mesh's {vertices} vertices")
            }
            Self::Triangles { indices } => {
                write!(f, "{indices} indices do not make whole triangles")
            }
            Self::Materials { ids, triangles } => {
                write!(f, "{ids} material ids for {triangles} triangles")
            }
            Self::Position { vertex } => write!(f, "the position of vertex {vertex} is not finite"),
        }
    }
}

impl std::error::Error for MeshFault {}

impl<'a> Mesh<'a> {
    /// `prim`'s triangles, all of its one material.
    pub fn of(prim: &'a CpuPrimitive) -> Self {
        Self {
            vertices: &prim.vertices,
            indices: &prim.indices,
            materials: &[],
        }
    }

    fn check(&self) -> Result<(), MeshFault> {
        let triangles = self.indices.len() / 3;
        if !self.indices.len().is_multiple_of(3) {
            return Err(MeshFault::Triangles {
                indices: self.indices.len(),
            });
        }
        if !self.materials.is_empty() && self.materials.len() != triangles {
            return Err(MeshFault::Materials {
                ids: self.materials.len(),
                triangles,
            });
        }
        let vertices = self.vertices.len();
        if let Some(&index) = self.indices.iter().find(|&&i| i as usize >= vertices) {
            return Err(MeshFault::Index { index, vertices });
        }
        let finite = |v: &Vertex| v.position.iter().all(|c| c.is_finite());
        match self.vertices.iter().position(|v| !finite(v)) {
            Some(vertex) => Err(MeshFault::Position { vertex }),
            None => Ok(()),
        }
    }
}

/// QEM decimation keeping `target_ratio` of the triangles; stops early when no collapse is legal.
pub fn simplify_primitive_qem(
    prim: &CpuPrimitive,
    target_ratio: f32,
) -> Result<CpuPrimitive, MeshFault> {
    let mesh = Mesh::of(prim);
    mesh.check()?;
    if target_ratio >= 1.0 {
        return Ok(prim.clone());
    }
    let Some(mut welded) = WeldedMesh::build(&mesh) else {
        return Ok(prim.clone());
    };
    welded.decimate(kept_faces(prim.indices.len() / 3, target_ratio));
    let level = welded.level();
    Ok(CpuPrimitive {
        vertices: level.vertices,
        indices: level.indices,
        transform: prim.transform,
        node_index: prim.node_index,
        skin_index: prim.skin_index,
        material: prim.material.clone(),
        // Morph deltas cannot survive a new vertex count; morphed primitives never get a level.
        morph_targets: Vec::new(),
        morph_weights: Vec::new(),
    })
}

/// `mesh`'s levels at [`LEVEL_SHARES`], finest first; fewer, or none, where it is small or no collapse is legal.
pub fn level_chain(mesh: &Mesh) -> Result<Vec<Level>, MeshFault> {
    mesh.check()?;
    let triangles = mesh.indices.len() / 3;
    let mut levels: Vec<Level> = Vec::new();
    if triangles < MIN_TRIANGLES {
        return Ok(levels);
    }
    let Some(mut welded) = WeldedMesh::build(mesh) else {
        return Ok(levels);
    };
    let full = FullMesh::of(&welded);
    let mut last = (triangles, 0.0);
    for share in LEVEL_SHARES {
        // One run, stopped at each level: the next one goes on from there.
        welded.decimate(kept_faces(triangles, share));
        let mut level = welded.level();
        let drawn = level.indices.len() / 3;
        if drawn == 0 || drawn as f32 > last.0 as f32 * (1.0 - MIN_SAVING) {
            break;
        }
        level.error = full.deviation(&welded).max(last.1);
        last = (drawn, level.error);
        levels.push(level);
    }
    Ok(levels)
}

/// [`level_chain`] of each mesh, on several cores; a faulty one gets a warning and no levels.
pub fn level_chains(meshes: &[Mesh]) -> Vec<Vec<Level>> {
    let budget = Budget::new(MEMORY_BUDGET);
    let numbered: Vec<(usize, &Mesh)> = meshes.iter().enumerate().collect();
    parallel::map(&numbered, |(index, mesh)| {
        let _lease = budget.lease(memory(mesh.indices.len() / 3));
        chain_or_none(*index, mesh)
    })
}

/// What the meshes that are simplified at the same time may take, in bytes.
pub(crate) const MEMORY_BUDGET: u64 = 2 << 30;

/// About what simplifying a mesh of `triangles` takes, in bytes: half of it for the queue of collapses.
pub(crate) fn memory(triangles: usize) -> u64 {
    triangles as u64 * 400
}

/// [`level_chain`] of the mesh with this index, or none, with a warning, for a faulty one.
pub(crate) fn chain_or_none(index: usize, mesh: &Mesh) -> Vec<Level> {
    level_chain(mesh).unwrap_or_else(|fault| {
        log::warn!("mesh {index} keeps full detail: {fault}");
        Vec::new()
    })
}

/// The triangles left of `faces` at `share`; none for a share that is no number.
fn kept_faces(faces: usize, share: f32) -> usize {
    (faces as f64 * f64::from(share)).round() as usize
}

/// Per undirected edge, each face on it with the attribute sets at the edge's two ends.
type EdgeSides = HashMap<(u32, u32), Vec<(u32, [u32; 2])>>;

/// The mesh as decimation needs it: welded vertices, face adjacency, one quadric per vertex.
/// Welding is topology only: each face corner keeps its own attribute set, so seams survive.
struct WeldedMesh {
    positions: Vec<DVec3>,
    /// Attribute sets: the source's distinct vertices, then the blends collapses create.
    attributes: Vec<Vertex>,
    /// Each face's corners as indices into `attributes`, parallel to `faces`.
    corners: Vec<[u32; 3]>,
    /// Each face's material id, parallel to `faces`; empty for a mesh of one material.
    materials: Vec<u32>,
    /// The vertex each one was merged into; itself while it is alive.
    merged_into: Vec<u32>,
    quadrics: Vec<Quadric>,
    alive: Vec<bool>,
    versions: Vec<u32>,
    /// Faces touching each vertex, removed ones and duplicates included; consumers filter.
    incident: Vec<Vec<u32>>,
    faces: Vec<[u32; 3]>,
    face_alive: Vec<bool>,
    live_faces: usize,
    /// Every edge's collapse, cheapest first, stale ones included.
    queue: BinaryHeap<Candidate>,
}

impl WeldedMesh {
    /// `None` when no triangle has an area; `mesh` passed [`Mesh::check`].
    fn build(mesh: &Mesh) -> Option<Self> {
        let (positions, remap) = weld_positions(mesh.vertices)?;
        let wedge = distinct_wedges(mesh.vertices, &remap);

        let mut faces: Vec<[u32; 3]> = Vec::with_capacity(mesh.indices.len() / 3);
        let mut corners: Vec<[u32; 3]> = Vec::with_capacity(mesh.indices.len() / 3);
        let mut materials: Vec<u32> = Vec::with_capacity(mesh.materials.len());
        for (index, tri) in mesh.indices.as_chunks::<3>().0.iter().enumerate() {
            let face = tri.map(|i| remap[i as usize]);
            if !has_two_alike(face) {
                faces.push(face);
                corners.push(tri.map(|i| wedge[i as usize]));
                materials.extend(mesh.materials.get(index));
            }
        }
        if faces.is_empty() {
            return None;
        }

        let vertex_count = positions.len();
        let mut incident = vec![Vec::new(); vertex_count];
        for (face_index, face) in faces.iter().enumerate() {
            for &v in face {
                incident[v as usize].push(face_index as u32);
            }
        }

        let mut welded = Self {
            positions,
            attributes: mesh.vertices.to_vec(),
            corners,
            materials,
            merged_into: (0..vertex_count as u32).collect(),
            quadrics: vec![Quadric::default(); vertex_count],
            alive: vec![true; vertex_count],
            versions: vec![0; vertex_count],
            incident,
            live_faces: faces.len(),
            face_alive: vec![true; faces.len()],
            faces,
            queue: BinaryHeap::new(),
        };
        welded.accumulate_quadrics();
        for (a, b) in welded.unique_edges() {
            welded.enqueue(a, b);
        }
        Some(welded)
    }

    /// Area-weighted face quadrics, so slivers cannot outvote a large face, plus constraint quadrics.
    fn accumulate_quadrics(&mut self) {
        for face_index in 0..self.faces.len() {
            let face = self.faces[face_index];
            let Some((normal, area)) = self.face_plane(face) else {
                continue;
            };
            let d = -normal.dot(self.positions[face[0] as usize]);
            let q = Quadric::from_plane(normal, d, area);
            for &v in &face {
                self.quadrics[v as usize].add(&q);
            }
        }

        for ((a, b), face_index) in self.constrained_edges() {
            let face = self.faces[face_index as usize];
            let Some((normal, _)) = self.face_plane(face) else {
                continue;
            };
            let pa = self.positions[a as usize];
            let edge = self.positions[b as usize] - pa;
            let length_sq = edge.length_squared();
            let plane_normal = edge.cross(normal);
            if plane_normal.length_squared() <= 0.0 || length_sq <= 0.0 {
                continue;
            }
            let plane_normal = plane_normal.normalize();
            let d = -plane_normal.dot(pa);
            let q = Quadric::from_plane(plane_normal, d, BOUNDARY_WEIGHT * length_sq);
            self.quadrics[a as usize].add(&q);
            self.quadrics[b as usize].add(&q);
        }
    }

    fn material(&self, face: u32) -> u32 {
        self.materials.get(face as usize).copied().unwrap_or(0)
    }

    /// Open-rim edges, attribute seams and borders between materials, each with a face beside it, sorted for determinism.
    /// Planes along them stop an open mesh eroding from its rim and keep seams and borders where they are.
    fn constrained_edges(&self) -> Vec<((u32, u32), u32)> {
        let mut sides: EdgeSides = HashMap::new();
        for (face_index, (face, corners)) in self.faces.iter().zip(&self.corners).enumerate() {
            for i in 0..3 {
                let (a, b) = (face[i], face[(i + 1) % 3]);
                let (ca, cb) = (corners[i], corners[(i + 1) % 3]);
                let ends = if a < b { [ca, cb] } else { [cb, ca] };
                sides
                    .entry(edge_key(a, b))
                    .or_default()
                    .push((face_index as u32, ends));
            }
        }
        let mut edges: Vec<((u32, u32), u32)> = Vec::new();
        for (key, faces) in &sides {
            let parts = |a: &(u32, [u32; 2]), b: &(u32, [u32; 2])| {
                a.1 != b.1 || self.material(a.0) != self.material(b.0)
            };
            let seam = faces.len() == 2 && parts(&faces[0], &faces[1]);
            if faces.len() == 1 || seam {
                edges.extend(faces.iter().map(|&(face_index, _)| (*key, face_index)));
            }
        }
        edges.sort_unstable();
        edges
    }

    /// Unit normal and area of a face, or `None` if it is degenerate.
    fn face_plane(&self, face: [u32; 3]) -> Option<(DVec3, f64)> {
        let p0 = self.positions[face[0] as usize];
        let cross =
            (self.positions[face[1] as usize] - p0).cross(self.positions[face[2] as usize] - p0);
        let length = cross.length();
        if length <= 0.0 || !length.is_finite() {
            return None;
        }
        Some((cross / length, 0.5 * length))
    }

    /// Face normal with `replaced` moved to `position` (unnormalised).
    fn face_normal_with(&self, face: [u32; 3], replaced: u32, position: DVec3) -> DVec3 {
        let at = |v: u32| {
            if v == replaced {
                position
            } else {
                self.positions[v as usize]
            }
        };
        (at(face[1]) - at(face[0])).cross(at(face[2]) - at(face[0]))
    }

    fn unique_edges(&self) -> Vec<(u32, u32)> {
        let mut edges: Vec<(u32, u32)> = self
            .faces
            .iter()
            .flat_map(|f| {
                [
                    edge_key(f[0], f[1]),
                    edge_key(f[1], f[2]),
                    edge_key(f[2], f[0]),
                ]
            })
            .collect();
        edges.sort_unstable();
        edges.dedup();
        edges
    }

    /// Collapse target and cost; the fallback serves the singular flat regions, the cheapest ones.
    fn evaluate(&self, v0: u32, v1: u32) -> (DVec3, f64) {
        let mut q = self.quadrics[v0 as usize];
        q.add(&self.quadrics[v1 as usize]);
        let p0 = self.positions[v0 as usize];
        let p1 = self.positions[v1 as usize];

        if let Some(optimal) = q.optimal_position() {
            let cost = q.error(optimal);
            // A negative error is round-off on an exactly-zero quadric.
            if cost.is_finite() && cost >= -1e-9 {
                return (optimal, cost.max(0.0));
            }
        }

        let mut best = (p0, q.error(p0));
        for candidate in [p1, 0.5 * (p0 + p1)] {
            let cost = q.error(candidate);
            if cost < best.1 {
                best = (candidate, cost);
            }
        }
        (
            best.0,
            if best.1.is_finite() {
                best.1.max(0.0)
            } else {
                f64::MAX
            },
        )
    }

    fn enqueue(&mut self, v0: u32, v1: u32) {
        let (a, b) = edge_key(v0, v1);
        if a == b || !self.alive[a as usize] || !self.alive[b as usize] {
            return;
        }
        let (target, cost) = self.evaluate(a, b);
        self.queue.push(Candidate {
            key: cost_key(cost),
            v0: a,
            v1: b,
            version0: self.versions[a as usize],
            version1: self.versions[b as usize],
            target,
        });
    }

    /// Collapses the cheapest edges until `target_faces` are left; a second call goes on from where the first stopped.
    fn decimate(&mut self, target_faces: usize) {
        while self.live_faces > target_faces {
            let Some(candidate) = self.queue.pop() else {
                break;
            };
            let (v0, v1) = (candidate.v0 as usize, candidate.v1 as usize);
            if !self.alive[v0]
                || !self.alive[v1]
                || self.versions[v0] != candidate.version0
                || self.versions[v1] != candidate.version1
            {
                continue;
            }
            if !self.collapse(candidate.v0, candidate.v1, candidate.target) {
                continue;
            }
            for n in self.neighbours(candidate.v0) {
                self.enqueue(candidate.v0, n);
            }
        }
    }

    /// Live faces touching `v`, deduplicated.
    fn live_incident(&self, v: u32) -> Vec<u32> {
        let mut faces: Vec<u32> = self.incident[v as usize]
            .iter()
            .copied()
            .filter(|&f| self.face_alive[f as usize])
            .collect();
        faces.sort_unstable();
        faces.dedup();
        faces
    }

    fn neighbours(&self, v: u32) -> Vec<u32> {
        let mut result: Vec<u32> = self
            .live_incident(v)
            .into_iter()
            .flat_map(|f| self.faces[f as usize])
            .filter(|&n| n != v)
            .collect();
        result.sort_unstable();
        result.dedup();
        result
    }

    /// Collapses `v1` into `v0` at `target`; false, changing nothing, if it would fold the surface
    /// or a corner would need two attribute sets at once.
    fn collapse(&mut self, v0: u32, v1: u32, target: DVec3) -> bool {
        let faces0 = self.live_incident(v0);
        let faces1 = self.live_incident(v1);
        if self.folds(v0, v1, target, &faces0, &faces1) {
            return false;
        }
        let p0 = self.positions[v0 as usize];
        let p1 = self.positions[v1 as usize];
        let t = interpolation_parameter(p0, p1, target);
        let Some(pairs) = self.wedge_pairs(v0, v1, &faces1, t) else {
            return false;
        };
        self.blend_wedges(v0, v1, &pairs, t, faces0.iter().chain(&faces1));
        self.positions[v0 as usize] = target;

        let mut removed = 0usize;
        for &face_index in faces1.iter() {
            let face = &mut self.faces[face_index as usize];
            if face.contains(&v0) {
                self.face_alive[face_index as usize] = false;
                removed += 1;
                continue;
            }
            for slot in face.iter_mut() {
                if *slot == v1 {
                    *slot = v0;
                }
            }
            self.incident[v0 as usize].push(face_index);
        }
        self.live_faces -= removed;

        self.alive[v1 as usize] = false;
        self.merged_into[v1 as usize] = v0;
        let q1 = self.quadrics[v1 as usize];
        self.quadrics[v0 as usize].add(&q1);
        self.versions[v0 as usize] += 1;
        self.versions[v1 as usize] += 1;

        // Only v0 changed: bumping the one-ring's versions would orphan queued edges and stall.
        true
    }

    /// True when moving `v0` and `v1` to `target` would flip a face that survives the collapse.
    fn folds(&self, v0: u32, v1: u32, target: DVec3, faces0: &[u32], faces1: &[u32]) -> bool {
        // Reshaped faces must keep their orientation; the metric alone happily folds the one-ring.
        for (&face_index, moved) in faces0
            .iter()
            .map(|f| (f, v0))
            .chain(faces1.iter().map(|f| (f, v1)))
        {
            let face = self.faces[face_index as usize];
            if face.contains(&v0) && face.contains(&v1) {
                continue;
            }
            let Some((before, _)) = self.face_plane(face) else {
                continue;
            };
            let after = self.face_normal_with(face, moved, target);
            if after.length_squared() <= 0.0 || before.dot(after) <= 0.0 {
                return true;
            }
        }
        false
    }

    /// Attribute sets at `v0` and `v1` paired by the faces the collapse removes, which lie on one
    /// side of any seam. `None` when a set on a moving end pairs with two: its corners would split.
    fn wedge_pairs(&self, v0: u32, v1: u32, faces1: &[u32], t: f32) -> Option<Vec<(u32, u32)>> {
        let mut pairs: Vec<(u32, u32)> = Vec::new();
        for &face_index in faces1 {
            let (face, corners) = (
                self.faces[face_index as usize],
                self.corners[face_index as usize],
            );
            let (Some(i0), Some(i1)) = (
                face.iter().position(|&v| v == v0),
                face.iter().position(|&v| v == v1),
            ) else {
                continue;
            };
            let pair = (corners[i0], corners[i1]);
            if pairs.contains(&pair) {
                continue;
            }
            let splits_v0 = t > 0.0 && pairs.iter().any(|p| p.0 == pair.0);
            let splits_v1 = t < 1.0 && pairs.iter().any(|p| p.1 == pair.1);
            if splits_v0 || splits_v1 {
                return None;
            }
            pairs.push(pair);
        }
        Some(pairs)
    }

    /// Gives each paired corner around `v0` and `v1` the pair's blend at `t`; unpaired corners,
    /// across a seam from the collapsed edge, keep their own set.
    fn blend_wedges<'a>(
        &mut self,
        v0: u32,
        v1: u32,
        pairs: &[(u32, u32)],
        t: f32,
        faces: impl Iterator<Item = &'a u32>,
    ) {
        let first_blend = self.attributes.len() as u32;
        for &(a0, a1) in pairs {
            let blended = blend(
                &self.attributes[a0 as usize],
                &self.attributes[a1 as usize],
                t,
            );
            self.attributes.push(blended);
        }
        for &face_index in faces {
            let face = self.faces[face_index as usize];
            for (k, corner) in self.corners[face_index as usize].iter_mut().enumerate() {
                let paired = pairs.iter().position(|&(a0, a1)| {
                    (face[k] == v0 && *corner == a0) || (face[k] == v1 && *corner == a1)
                });
                if let Some(pair) = paired {
                    *corner = first_blend + pair as u32;
                }
            }
        }
    }

    /// The mesh as it stands: one vertex per (position, attribute set), so a seam keeps both of its sides.
    fn level(&self) -> Level {
        let mut remap: HashMap<(u32, u32), u32> = HashMap::new();
        let mut level = Level::default();
        level.indices.reserve(self.live_faces * 3);
        for (face_index, face) in self.live() {
            for (&v, &wedge) in face.iter().zip(&self.corners[face_index as usize]) {
                let index = *remap.entry((v, wedge)).or_insert_with(|| {
                    let mut vertex = self.attributes[wedge as usize];
                    vertex.position = self.positions[v as usize].as_vec3().to_array();
                    level.vertices.push(vertex);
                    (level.vertices.len() - 1) as u32
                });
                level.indices.push(index);
            }
            level
                .materials
                .extend(self.materials.get(face_index as usize));
        }
        level
    }

    /// The vertex that each one ended up in, itself for one that is alive.
    fn merged(&self) -> Vec<u32> {
        let mut merged = self.merged_into.clone();
        for v in 0..merged.len() {
            let mut end = v;
            while merged[end] as usize != end {
                merged[end] = merged[merged[end] as usize];
                end = merged[end] as usize;
            }
            merged[v] = end as u32;
        }
        merged
    }

    /// The faces left, each with its index; a collapse can leave one of them without an area.
    fn live(&self) -> impl Iterator<Item = (u32, [u32; 3])> + Clone + '_ {
        let faces = self.faces.iter().zip(&self.face_alive).enumerate();
        faces
            .filter(|(_, (face, alive))| **alive && !has_two_alike(**face))
            .map(|(index, (face, _))| (index as u32, *face))
    }
}

fn has_two_alike(face: [u32; 3]) -> bool {
    face[0] == face[1] || face[1] == face[2] || face[0] == face[2]
}

/// Welds positions within a millionth of the bounding diagonal; `None` for a degenerate mesh.
/// Split-UV duplicates would otherwise look like boundary edges and pin the interior.
fn weld_positions(vertices: &[Vertex]) -> Option<(Vec<DVec3>, Vec<u32>)> {
    let mut min = Vec3::splat(f32::INFINITY);
    let mut max = Vec3::splat(f32::NEG_INFINITY);
    for v in vertices {
        let p = Vec3::from_array(v.position);
        min = min.min(p);
        max = max.max(p);
    }
    let diagonal = (max - min).length();
    if !diagonal.is_finite() || diagonal <= 0.0 {
        return None;
    }
    let epsilon = (diagonal as f64) * 1e-6;
    let mut key_to_welded: HashMap<[i64; 3], u32> = HashMap::new();
    let mut remap = Vec::with_capacity(vertices.len());
    let mut positions: Vec<DVec3> = Vec::new();
    for v in vertices {
        let p = Vec3::from_array(v.position).as_dvec3();
        let key = [
            (p.x / epsilon).round() as i64,
            (p.y / epsilon).round() as i64,
            (p.z / epsilon).round() as i64,
        ];
        let index = *key_to_welded.entry(key).or_insert_with(|| {
            positions.push(p);
            (positions.len() - 1) as u32
        });
        remap.push(index);
    }
    Some((positions, remap))
}

/// For each source vertex, the first source vertex at the same welded position with identical
/// attributes, so duplicated vertices are one attribute set and only real seams split.
fn distinct_wedges(vertices: &[Vertex], remap: &[u32]) -> Vec<u32> {
    let mut first: HashMap<(u32, Vec<u8>), u32> = HashMap::new();
    vertices
        .iter()
        .zip(remap)
        .enumerate()
        .map(|(i, (vertex, &welded))| {
            let mut attributes = *vertex;
            attributes.position = [0.0; 3];
            let key = (welded, bytemuck::bytes_of(&attributes).to_vec());
            *first.entry(key).or_insert(i as u32)
        })
        .collect()
}

fn edge_key(a: u32, b: u32) -> (u32, u32) {
    if a < b {
        (a, b)
    } else {
        (b, a)
    }
}

/// `target` projected onto the collapsed edge, clamped; the nearer endpoint gets the larger share.
fn interpolation_parameter(p0: DVec3, p1: DVec3, target: DVec3) -> f32 {
    let edge = p1 - p0;
    let length_sq = edge.length_squared();
    if length_sq <= 0.0 {
        return 0.5;
    }
    ((target - p0).dot(edge) / length_sq).clamp(0.0, 1.0) as f32
}

/// Blends attributes for a collapse (`t` = 0 keeps `a`); joints are indices, so the nearer wins.
fn blend(a: &Vertex, b: &Vertex, t: f32) -> Vertex {
    let lerp2 = |x: [f32; 2], y: [f32; 2]| [x[0] + (y[0] - x[0]) * t, x[1] + (y[1] - x[1]) * t];
    let na = Vec3::from_array(a.normal);
    let nb = Vec3::from_array(b.normal);
    let normal = (na + (nb - na) * t).normalize_or_zero();
    let ta = Vec3::new(a.tangent[0], a.tangent[1], a.tangent[2]);
    let tb = Vec3::new(b.tangent[0], b.tangent[1], b.tangent[2]);
    let tangent = (ta + (tb - ta) * t).normalize_or_zero();
    let nearer = if t < 0.5 { a } else { b };

    Vertex {
        position: a.position,
        normal: if normal == Vec3::ZERO {
            nearer.normal
        } else {
            normal.to_array()
        },
        uv: lerp2(a.uv, b.uv),
        tangent: if tangent == Vec3::ZERO {
            nearer.tangent
        } else {
            [
                tangent.x,
                tangent.y,
                tangent.z,
                // Handedness is a sign: averaging +1 and -1 gives an invalid 0.
                nearer.tangent[3],
            ]
        },
        joints: nearer.joints,
        weights: nearer.weights,
        color: [
            a.color[0] + (b.color[0] - a.color[0]) * t,
            a.color[1] + (b.color[1] - a.color[1]) * t,
            a.color[2] + (b.color[2] - a.color[2]) * t,
            a.color[3] + (b.color[3] - a.color[3]) * t,
        ],
        uv1: lerp2(a.uv1, b.uv1),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::CpuMaterial;
    use glam::Mat4;

    fn vertex(position: [f32; 3]) -> Vertex {
        Vertex {
            position,
            normal: [0.0, 0.0, 1.0],
            uv: [position[0], position[1]],
            tangent: [1.0, 0.0, 0.0, 1.0],
            joints: [0.0; 4],
            weights: [0.0; 4],
            color: [1.0, 1.0, 1.0, 1.0],
            uv1: [0.0, 0.0],
        }
    }

    fn primitive(vertices: Vec<Vertex>, indices: Vec<u32>) -> CpuPrimitive {
        CpuPrimitive {
            vertices,
            indices,
            transform: Mat4::IDENTITY,
            node_index: None,
            skin_index: None,
            material: CpuMaterial::default(),
            morph_targets: Vec::new(),
            morph_weights: Vec::new(),
        }
    }

    fn grid(n: usize) -> CpuPrimitive {
        let mut vertices = Vec::new();
        for y in 0..n {
            for x in 0..n {
                vertices.push(vertex([x as f32 / n as f32, y as f32 / n as f32, 0.0]));
            }
        }
        let mut indices = Vec::new();
        for y in 0..n - 1 {
            for x in 0..n - 1 {
                let i = (y * n + x) as u32;
                let right = i + 1;
                let down = i + n as u32;
                let diag = down + 1;
                indices.extend_from_slice(&[i, right, diag, i, diag, down]);
            }
        }
        primitive(vertices, indices)
    }

    fn simplified(prim: &CpuPrimitive, ratio: f32) -> CpuPrimitive {
        simplify_primitive_qem(prim, ratio).expect("the mesh is sound")
    }

    #[test]
    fn quadric_of_a_plane_is_zero_on_the_plane() {
        let q = Quadric::from_plane(DVec3::Z, -2.0, 1.0);
        assert!(q.error(DVec3::new(5.0, -3.0, 2.0)).abs() < 1e-12);
        // Squared distance off the plane.
        assert!((q.error(DVec3::new(0.0, 0.0, 5.0)) - 9.0).abs() < 1e-12);
    }

    #[test]
    fn three_orthogonal_planes_solve_to_their_corner() {
        let mut q = Quadric::from_plane(DVec3::X, -1.0, 1.0);
        q.add(&Quadric::from_plane(DVec3::Y, -2.0, 1.0));
        q.add(&Quadric::from_plane(DVec3::Z, -3.0, 1.0));
        let solved = q.optimal_position().expect("well-conditioned");
        assert!((solved - DVec3::new(1.0, 2.0, 3.0)).length() < 1e-9);
    }

    #[test]
    fn coplanar_quadric_is_reported_singular() {
        // One plane summed many times is still rank 1: the fallback's case.
        let mut q = Quadric::default();
        for _ in 0..64 {
            q.add(&Quadric::from_plane(DVec3::Z, 0.0, 1.0));
        }
        assert!(q.optimal_position().is_none());
    }

    #[test]
    fn welding_merges_duplicated_positions() {
        // Shared corners stored twice (split UVs) look like boundaries until welded.
        let vertices = vec![
            vertex([0.0, 0.0, 0.0]),
            vertex([1.0, 0.0, 0.0]),
            vertex([0.0, 1.0, 0.0]),
            vertex([1.0, 0.0, 0.0]),
            vertex([0.0, 1.0, 0.0]),
            vertex([1.0, 1.0, 0.0]),
        ];
        let prim = primitive(vertices, vec![0, 1, 2, 3, 5, 4]);
        let mesh = WeldedMesh::build(&Mesh::of(&prim)).expect("weldable");
        assert_eq!(mesh.positions.len(), 4);
    }

    #[test]
    fn empty_and_tiny_meshes_do_not_panic() {
        let empty = primitive(Vec::new(), Vec::new());
        assert!(simplified(&empty, 0.5).indices.is_empty());

        let single = primitive(
            vec![
                vertex([0.0, 0.0, 0.0]),
                vertex([1.0, 0.0, 0.0]),
                vertex([0.0, 1.0, 0.0]),
            ],
            vec![0, 1, 2],
        );
        for ratio in [0.0, 0.5, 1.0, 2.0, -1.0, f32::NAN] {
            let out = simplified(&single, ratio);
            assert_eq!(out.indices.len() % 3, 0);
        }

        let mut degenerate = grid(4);
        for v in &mut degenerate.vertices {
            v.position = [1.0, 1.0, 1.0];
        }
        let out = simplified(&degenerate, 0.5);
        assert_eq!(out.vertices.len(), degenerate.vertices.len());
    }

    #[test]
    fn ratio_at_or_above_one_is_a_passthrough() {
        let full = grid(8);
        let out = simplified(&full, 1.0);
        assert_eq!(out.indices, full.indices);
    }

    #[test]
    fn collapse_that_folds_a_face_is_rejected() {
        // Dragging a vertex across its fan inverts the faces on the far side.
        let mut mesh = WeldedMesh::build(&Mesh::of(&grid(5))).expect("weldable");
        let far = DVec3::new(-50.0, -50.0, 0.0);
        assert!(
            !mesh.collapse(12, 13, far),
            "a collapse to a wildly out-of-ring position must be rejected"
        );
    }
}
