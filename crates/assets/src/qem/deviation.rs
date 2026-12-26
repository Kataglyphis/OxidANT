//! How far a level strays from its full mesh, as a length in the mesh's own units: on the screen, the width of what
//! changes. Every part of the full mesh is looked for on the level, near where its collapses went: its corners, its open
//! rims, and each triangle's middle with what it shows there (material, UVs, normal, colour).

use glam::{DMat2, DVec2, DVec3, DVec4, Vec2, Vec3, Vec4};

use super::WeldedMesh;
use crate::scene::Vertex;

/// A UV difference no texture shows: a tenth of a texel of a 1024 pixel one.
const UV_TOLERANCE: f64 = 1e-4;

/// The first nearest triangle is taken as it is when it strays less than this share of the triangle looked for.
const GOOD_ENOUGH: f64 = 1e-6;

/// The mesh before any collapse; its attribute sets stay in the decimated one.
pub(super) struct FullMesh {
    positions: Vec<DVec3>,
    corners: Vec<[u32; 3]>,
    surface: Surface,
    /// The vertices on open rims.
    rim: Vec<u32>,
}

/// Triangles that share vertices, for a walk from one to the next.
struct Surface {
    /// Each triangle's index in the mesh, and its vertices.
    faces: Vec<(u32, [u32; 3])>,
    /// Where each vertex's part of `around` starts, then its end.
    starts: Vec<u32>,
    /// The triangles at each vertex, as indices into `faces`.
    around: Vec<u32>,
}

/// The nearest point of a surface: its triangle, an index into `Surface::faces`, and the share of each corner.
#[derive(Clone, Copy)]
struct Near {
    face: u32,
    shares: [f64; 3],
    distance: f64,
}

/// What a point of a triangle shows, apart from its material.
struct Shown {
    uvs: [DVec2; 2],
    normal: DVec3,
    color: DVec4,
}

/// The middle of a triangle of the full mesh.
struct Sample {
    point: DVec3,
    material: u32,
    shown: Shown,
    /// How each UV set changes along the triangle's plane, per unit of length.
    gradients: [DMat2; 2],
    longest_edge: f64,
}

/// How a point of the level differs from the sample.
#[derive(Clone, Copy)]
struct Stray {
    face: u32,
    distance: f64,
    /// How far the textures slide over the surface.
    slide: f64,
    /// How much of the full contrast the normal or the colour is off, 0 to 1.
    contrast: f64,
}

/// A level beside the full mesh's vertices.
struct Search<'a> {
    level: &'a WeldedMesh,
    surface: Surface,
    /// The level's vertex that each one of the full mesh was merged into.
    merged: Vec<u32>,
}

impl FullMesh {
    /// Taken before the first collapse of `mesh`.
    pub(super) fn of(mesh: &WeldedMesh) -> Self {
        let mut rim: Vec<u32> = open_rims(mesh).into_iter().flat_map(|(_, e)| e).collect();
        rim.sort_unstable();
        rim.dedup();
        Self {
            positions: mesh.positions.clone(),
            corners: mesh.corners.clone(),
            surface: Surface::new(mesh.positions.len(), mesh.live().collect()),
            rim,
        }
    }

    /// The width of the largest change on `level`, in the mesh's units.
    pub(super) fn deviation(&self, level: &WeldedMesh) -> f32 {
        let vertices = self.positions.len();
        let search = Search {
            level,
            surface: Surface::new(vertices, level.live().collect()),
            merged: level.merged(),
        };
        self.corner_distance(&search)
            .max(self.rim_distance(&search))
            .max(self.outgrown(&search))
            .max(self.middle_strays(&search))
            .max(bend(level)) as f32
    }

    /// The farthest corner from the level's surface; one whose whole surroundings went is `middle_strays`' to count.
    fn corner_distance(&self, search: &Search) -> f64 {
        let distance = |v: u32| {
            let around = self.surface.around(v).iter();
            let neighbours = around.flat_map(|&face| self.surface.faces[face as usize].1);
            let from =
                |start: u32| Some(search.nearest(start, self.positions[v as usize])?.distance);
            from(v).or_else(|| neighbours.filter_map(from).min_by(f64::total_cmp))
        };
        (0..self.positions.len() as u32)
            .filter_map(distance)
            .fold(0.0, f64::max)
    }

    /// The farthest rim vertex from the level's rims, so no hole closes unnoticed: a closed one counts with its width.
    fn rim_distance(&self, search: &Search) -> f64 {
        let rims = Surface::new(self.positions.len(), open_rims(search.level));
        let distance = |&v: &u32| {
            let (start, p) = (search.merged[v as usize], self.positions[v as usize]);
            match rims.nearest(&search.level.positions, start, p) {
                Some(near) => near.distance,
                None => 2.0 * self.moved(search, v),
            }
        };
        self.rim.iter().map(distance).fold(0.0, f64::max)
    }

    /// The farthest vertex of the level from the full mesh's surface.
    fn outgrown(&self, search: &Search) -> f64 {
        let level = search.level;
        (0..self.positions.len() as u32)
            .filter(|&v| level.versions[v as usize] > 0 && !search.surface.around(v).is_empty())
            .filter_map(|v| {
                let p = level.positions[v as usize];
                Some(self.surface.nearest(&self.positions, v, p)?.distance)
            })
            .fold(0.0, f64::max)
    }

    /// The widest change at a triangle's middle; one that is nowhere on the level counts with its own size.
    fn middle_strays(&self, search: &Search) -> f64 {
        let mut worst = 0.0f64;
        // Around each vertex, the area that shows another normal or colour, times the square of its contrast.
        let mut wrong = vec![0.0f64; self.positions.len()];
        for &(index, face) in &self.surface.faces {
            let Some((sample, area)) = self.sample(search.level, index, face) else {
                continue;
            };
            let Some(stray) = search.find(&sample, face) else {
                let moved = face.map(|v| self.moved(search, v));
                let farthest = moved.into_iter().fold(0.0, f64::max);
                worst = worst.max(2.0 * farthest + sample.longest_edge);
                continue;
            };
            worst = worst.max(stray.distance).max(stray.slide);
            for v in search.surface.faces[stray.face as usize].1 {
                wrong[v as usize] += area * stray.contrast * stray.contrast;
            }
        }
        // The side of a square of full contrast that is as wrong.
        worst.max(wrong.into_iter().fold(0.0, f64::max).sqrt())
    }

    /// How far the collapses took vertex `v`.
    fn moved(&self, search: &Search, v: u32) -> f64 {
        let to = search.merged[v as usize];
        self.positions[v as usize].distance(search.level.positions[to as usize])
    }

    /// The middle of a triangle and its area; `None` without one.
    fn sample(&self, level: &WeldedMesh, index: u32, face: [u32; 3]) -> Option<(Sample, f64)> {
        let [a, b, c] = face.map(|v| self.positions[v as usize]);
        let (ab, ac) = (b - a, c - a);
        let doubled = ab.cross(ac).length();
        if doubled <= 0.0 {
            return None;
        }
        let along = ab.normalize();
        // The two edges in the triangle's own plane, x along the first.
        let edges = DMat2::from_cols(
            DVec2::new(ab.length(), 0.0),
            DVec2::new(ac.dot(along), doubled / ab.length()),
        );
        let corners = self.corners[index as usize];
        let at = corners.map(|set| uv_sets(&level.attributes[set as usize]));
        let gradient = |set: usize| {
            let [a, b, c] = at.map(|uvs| uvs[set]);
            DMat2::from_cols(b - a, c - a) * edges.inverse()
        };
        let sample = Sample {
            point: (a + b + c) / 3.0,
            material: level.material(index),
            shown: Shown::mix(&level.attributes, corners, [1.0 / 3.0; 3]),
            gradients: [gradient(0), gradient(1)],
            longest_edge: longest_edge([a, b, c]),
        };
        Some((sample, 0.5 * doubled))
    }
}

impl Search<'_> {
    /// The level's nearest point to `p`, from where vertex `v` of the full mesh went.
    fn nearest(&self, v: u32, p: DVec3) -> Option<Near> {
        let start = self.merged[v as usize];
        self.surface.nearest(&self.level.positions, start, p)
    }

    /// Where the level shows `sample`, a triangle's middle, best; `None` where its material is not near.
    fn find(&self, sample: &Sample, face: [u32; 3]) -> Option<Stray> {
        let near = face.iter().find_map(|&v| self.nearest(v, sample.point))?;
        let first = self.stray(sample, near);
        let good = |s: &Stray| s.width(sample) <= GOOD_ENOUGH * sample.longest_edge;
        if first.as_ref().is_some_and(good) {
            return first;
        }
        // Over a seam the nearest triangle is the wrong side's, so its neighbours are asked too.
        let (_, corners) = self.surface.faces[near.face as usize];
        corners
            .iter()
            .flat_map(|&v| self.surface.around(v))
            .filter_map(|&face| {
                let near = self
                    .surface
                    .nearest_on(&self.level.positions, face, sample.point);
                self.stray(sample, near)
            })
            .min_by(|a, b| a.width(sample).total_cmp(&b.width(sample)))
    }

    /// How the level at `near` differs from `sample`; `None` on another material.
    fn stray(&self, sample: &Sample, near: Near) -> Option<Stray> {
        let (index, face) = self.surface.faces[near.face as usize];
        if self.level.material(index) != sample.material {
            return None;
        }
        let corners = self.level.corners[index as usize];
        let shown = Shown::mix(&self.level.attributes, corners, near.shares);
        let longest = longest_edge(face.map(|v| self.level.positions[v as usize]));
        let slide = |set: usize| {
            let off = shown.uvs[set] - sample.shown.uvs[set];
            // `min` takes the edge for NaN: a triangle's texture can be no more wrong than all over it.
            slide(sample.gradients[set], off).min(longest)
        };
        let normal = shown.normal.distance(sample.shown.normal);
        let color = (shown.color - sample.shown.color).abs().max_element();
        Some(Stray {
            face: near.face,
            distance: near.distance,
            slide: slide(0).max(slide(1)),
            contrast: normal.min(1.0).max(color.min(1.0)),
        })
    }
}

impl Stray {
    /// The width of the change where `sample` is.
    fn width(&self, sample: &Sample) -> f64 {
        self.distance
            .max(self.slide)
            .max(self.contrast * sample.longest_edge)
    }
}

impl Shown {
    fn mix(attributes: &[Vertex], corners: [u32; 3], shares: [f64; 3]) -> Self {
        let mut mixed = Self {
            uvs: [DVec2::ZERO; 2],
            normal: DVec3::ZERO,
            color: DVec4::ZERO,
        };
        for (corner, share) in corners.into_iter().zip(shares) {
            let vertex = &attributes[corner as usize];
            let uvs = uv_sets(vertex);
            mixed.uvs[0] += share * uvs[0];
            mixed.uvs[1] += share * uvs[1];
            mixed.normal += share * Vec3::from_array(vertex.normal).as_dvec3();
            mixed.color += share * Vec4::from_array(vertex.color).as_dvec4();
        }
        mixed.normal = mixed.normal.normalize_or_zero();
        mixed
    }
}

impl Surface {
    fn new(vertices: usize, faces: Vec<(u32, [u32; 3])>) -> Self {
        let mut starts = vec![0u32; vertices + 1];
        for v in faces.iter().flat_map(|(_, face)| face) {
            starts[*v as usize + 1] += 1;
        }
        for v in 1..starts.len() {
            starts[v] += starts[v - 1];
        }
        let mut next = starts.clone();
        let mut around = vec![0u32; faces.len() * 3];
        for (index, (_, face)) in faces.iter().enumerate() {
            for &v in face {
                around[next[v as usize] as usize] = index as u32;
                next[v as usize] += 1;
            }
        }
        Self {
            faces,
            starts,
            around,
        }
    }

    /// The triangles at vertex `v`, as indices into `faces`.
    fn around(&self, v: u32) -> &[u32] {
        let v = v as usize;
        &self.around[self.starts[v] as usize..self.starts[v + 1] as usize]
    }

    fn nearest_on(&self, positions: &[DVec3], face: u32, p: DVec3) -> Near {
        let corners = self.faces[face as usize].1.map(|v| positions[v as usize]);
        let shares = nearest_shares(p, corners);
        let at = corners[0] * shares[0] + corners[1] * shares[1] + corners[2] * shares[2];
        Near {
            face,
            shares,
            distance: p.distance(at),
        }
    }

    /// The point nearest to `p` that a walk from `start` over neighbouring triangles reaches: never too near, and too far
    /// only behind a fold. `None` at a vertex without triangles.
    fn nearest(&self, positions: &[DVec3], start: u32, p: DVec3) -> Option<Near> {
        let nearest_at = |v: &u32| {
            let faces = self.around(*v).iter();
            faces
                .map(|&face| self.nearest_on(positions, face, p))
                .min_by(|a, b| a.distance.total_cmp(&b.distance))
        };
        let mut best = nearest_at(&start)?;
        loop {
            let ring = self.faces[best.face as usize].1;
            let next = ring
                .iter()
                .filter_map(nearest_at)
                .min_by(|a, b| a.distance.total_cmp(&b.distance))?;
            // In `total_cmp`'s order, or a NaN would walk for ever.
            if next.distance.total_cmp(&best.distance).is_ge() {
                return Some(best);
            }
            best = next;
        }
    }
}

/// How far a pose may take the level's triangles off, in the rest pose's length: each one stays straight where the full
/// mesh bends, so by no more than its length times the share of the weight that goes to other joints along it.
fn bend(level: &WeldedMesh) -> f64 {
    let of_face = |(index, face): (u32, [u32; 3])| {
        let sets = level.corners[index as usize];
        let [a, b, c] = sets.map(|set| &level.attributes[set as usize]);
        let share = rehung(a, b).max(rehung(b, c)).max(rehung(c, a));
        f64::from(share) * longest_edge(face.map(|v| level.positions[v as usize]))
    };
    level.live().map(of_face).fold(0.0, f64::max)
}

/// The share of `a`'s weight that hangs on other joints at `b`; nothing without a skin.
fn rehung(a: &Vertex, b: &Vertex) -> f32 {
    let on = |v: &Vertex, joint: f32| -> f32 {
        let slots = v.joints.iter().zip(v.weights);
        slots.filter(|(at, _)| **at == joint).map(|(_, w)| w).sum()
    };
    (0..a.joints.len())
        .filter(|&slot| !a.joints[..slot].contains(&a.joints[slot]))
        .map(|slot| (on(a, a.joints[slot]) - on(b, a.joints[slot])).max(0.0))
        .sum()
}

/// The edges with one triangle beside them, each as a triangle without an area.
fn open_rims(mesh: &WeldedMesh) -> Vec<(u32, [u32; 3])> {
    let mut edges: Vec<(u32, u32)> = mesh
        .live()
        .flat_map(|(_, [a, b, c])| {
            [
                super::edge_key(a, b),
                super::edge_key(b, c),
                super::edge_key(c, a),
            ]
        })
        .collect();
    edges.sort_unstable();
    edges
        .chunk_by(|a, b| a == b)
        .filter(|same| same.len() == 1)
        .enumerate()
        .map(|(index, same)| (index as u32, [same[0].0, same[0].1, same[0].1]))
        .collect()
}

/// How far along the surface the texture's `off` is, `gradient` being the UV's change per unit of length: infinitely far
/// when no way along it changes the UV so.
fn slide(gradient: DMat2, off: DVec2) -> f64 {
    let square = gradient * gradient.transpose();
    let size = square.x_axis.x + square.y_axis.y;
    // The damping keeps a UV that changes along one direction only solvable.
    let damped = square + DMat2::from_diagonal(DVec2::splat(1e-12 * size));
    let way = if size > 0.0 {
        gradient.transpose() * (damped.inverse() * off)
    } else {
        DVec2::ZERO
    };
    if (gradient * way - off).length() <= UV_TOLERANCE {
        way.length()
    } else {
        f64::INFINITY
    }
}

/// The corners' shares in the point of a triangle nearest to `p`, region by region (Ericson, Real-Time Collision
/// Detection, 5.1.5); an edge given as a triangle with its end twice works too.
fn nearest_shares(p: DVec3, [a, b, c]: [DVec3; 3]) -> [f64; 3] {
    let (ab, ac) = (b - a, c - a);
    let (d1, d2) = (ab.dot(p - a), ac.dot(p - a));
    if d1 <= 0.0 && d2 <= 0.0 {
        return [1.0, 0.0, 0.0];
    }
    let (d3, d4) = (ab.dot(p - b), ac.dot(p - b));
    if d3 >= 0.0 && d4 <= d3 {
        return [0.0, 1.0, 0.0];
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        let t = d1 / (d1 - d3);
        return [1.0 - t, t, 0.0];
    }
    let (d5, d6) = (ab.dot(p - c), ac.dot(p - c));
    if d6 >= 0.0 && d5 <= d6 {
        return [0.0, 0.0, 1.0];
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        let t = d2 / (d2 - d6);
        return [1.0 - t, 0.0, t];
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && d4 >= d3 && d5 >= d6 {
        let t = (d4 - d3) / ((d4 - d3) + (d5 - d6));
        return [0.0, 1.0 - t, t];
    }
    let sum = va + vb + vc;
    [va / sum, vb / sum, vc / sum]
}

fn longest_edge([a, b, c]: [DVec3; 3]) -> f64 {
    a.distance(b).max(b.distance(c)).max(c.distance(a))
}

fn uv_sets(vertex: &Vertex) -> [DVec2; 2] {
    [vertex.uv, vertex.uv1].map(|uv| Vec2::from_array(uv).as_dvec2())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::qem::Mesh;

    /// `cells` by `cells` unit squares in the plane, their UVs a tenth of the place; those `hole` names are left out.
    fn sheet(cells: u32, hole: &[u32]) -> (Vec<Vertex>, Vec<u32>) {
        let row = cells + 1;
        let vertices = (0..row * row)
            .map(|i| [(i % row) as f32, (i / row) as f32])
            .map(|[x, y]| Vertex {
                position: [x, y, 0.0],
                normal: [0.0, 0.0, 1.0],
                uv: [0.1 * x, 0.1 * y],
                tangent: [1.0, 0.0, 0.0, 1.0],
                joints: [0.0; 4],
                weights: [0.0; 4],
                color: [1.0; 4],
                uv1: [0.0; 2],
            })
            .collect();
        let indices = (0..cells * cells)
            .filter(|cell| !hole.contains(cell))
            .map(|cell| cell / cells * row + cell % cells)
            .flat_map(|i| [i, i + 1, i + row + 1, i, i + row + 1, i + row])
            .collect();
        (vertices, indices)
    }

    fn welded(vertices: &[Vertex], indices: &[u32], materials: &[u32]) -> WeldedMesh {
        let mesh = Mesh {
            vertices,
            indices,
            materials,
        };
        WeldedMesh::build(&mesh).expect("weldable")
    }

    /// The deviation after `v1` went into `v0`, which stays where it is.
    fn after_collapse(mut mesh: WeldedMesh, v0: u32, v1: u32) -> f32 {
        let full = FullMesh::of(&mesh);
        assert!(
            full.deviation(&mesh) < 1e-6,
            "nothing was collapsed yet, but it strays"
        );
        let target = mesh.positions[v0 as usize];
        assert!(mesh.collapse(v0, v1, target));
        full.deviation(&mesh)
    }

    #[test]
    fn a_flat_collapse_costs_what_its_vertex_showed_differently() {
        let error = |change: fn(&mut Vertex)| {
            let (mut vertices, indices) = sheet(4, &[]);
            change(&mut vertices[12]);
            after_collapse(welded(&vertices, &indices, &[]), 11, 12)
        };
        assert!(error(|_| {}) < 1e-6);
        // At the middles a third of 0.03, where the texture runs at about a tenth per unit.
        let slid = error(|v| v.uv[0] += 0.03);
        assert!((0.05..0.2).contains(&slid), "{slid}");
        // Lifted, the vertex itself is what lies farthest off.
        let lifted = error(|v| v.position[2] = 0.25);
        assert!((0.2..=0.25).contains(&lifted), "{lifted}");
        // Six triangles of half a unit each, a third of the contrast off: a square 0.58 wide.
        let dark = error(|v| v.color = [0.0; 4]);
        assert!((0.3..0.8).contains(&dark), "{dark}");
        let turned = error(|v| v.normal = [0.0, 1.0, 0.0]);
        assert!((0.3..0.9).contains(&turned), "{turned}");
    }

    #[test]
    fn a_hole_that_closes_counts_with_its_width() {
        let (vertices, indices) = sheet(4, &[5]);
        let mut mesh = welded(&vertices, &indices, &[]);
        let full = FullMesh::of(&mesh);
        let rims = open_rims(&mesh).len();
        // The hole's corners are 6, 7, 11 and 12: its left side goes into its right one.
        for (kept, gone) in [(7, 6), (12, 11)] {
            let target = mesh.positions[kept];
            assert!(mesh.collapse(kept as u32, gone, target));
        }
        assert!(open_rims(&mesh).len() < rims, "the hole is still open");
        assert!(full.deviation(&mesh) >= 1.0);
    }

    #[test]
    fn a_vertex_without_triangles_left_is_looked_for_from_its_neighbours() {
        // The corner's one triangle goes with the collapse of the side across from it.
        let (vertices, _) = sheet(2, &[]);
        let mesh = welded(&vertices, &[0, 1, 3, 1, 4, 3, 3, 4, 6], &[]);
        let error = after_collapse(mesh, 3, 1);
        assert!((0.7..=1.5).contains(&error), "{error}");
    }

    #[test]
    fn what_another_material_covers_counts_as_gone() {
        let (vertices, indices) = sheet(4, &[]);
        // The two triangles of the square between vertices 11 and 12 and the row above them, one of which goes.
        let mut materials = vec![1; indices.len() / 3];
        let same = after_collapse(welded(&vertices, &indices, &materials), 11, 12);
        let square = 2 * 9;
        materials[square..square + 2].fill(2);
        let other = after_collapse(welded(&vertices, &indices, &materials), 11, 12);
        assert!(same < 1e-6 && other > 0.1, "{same} and {other}");
    }

    #[test]
    fn a_skin_counts_where_its_weight_changes_hands() {
        let (mut vertices, indices) = sheet(4, &[]);
        let rigid =
            |v: &mut Vertex| (v.joints, v.weights) = ([3.0, 0.0, 0.0, 0.0], [1.0, 0.0, 0.0, 0.0]);
        vertices.iter_mut().for_each(rigid);
        assert_eq!(bend(&welded(&vertices, &indices, &[])), 0.0);
        // Half of one vertex's weight on another joint, named in two slots.
        (vertices[12].joints, vertices[12].weights) =
            ([5.0, 3.0, 5.0, 0.0], [0.25, 0.5, 0.25, 0.0]);
        let half = 0.5 * std::f64::consts::SQRT_2;
        assert!((bend(&welded(&vertices, &indices, &[])) - half).abs() < 1e-6);
    }

    #[test]
    fn a_slide_is_the_way_along_the_surface_that_undoes_it() {
        let tenth = DMat2::from_diagonal(DVec2::splat(0.1));
        let near = |a: f64, b: f64| (a - b).abs() < 1e-6;
        assert!(near(slide(tenth, DVec2::new(0.03, 0.04)), 0.5));
        assert_eq!(slide(tenth, DVec2::ZERO), 0.0);
        // A UV that runs along x only: a way for a change of u, none for one of v.
        let u_only = DMat2::from_cols(DVec2::new(0.1, 0.0), DVec2::ZERO);
        assert!(near(slide(u_only, DVec2::new(0.03, 0.0)), 0.3));
        assert_eq!(slide(u_only, DVec2::new(0.0, 0.03)), f64::INFINITY);
        // One texel everywhere: the same is free, another one is not to be reached.
        assert_eq!(slide(DMat2::ZERO, DVec2::ZERO), 0.0);
        assert_eq!(slide(DMat2::ZERO, DVec2::X), f64::INFINITY);
    }

    #[test]
    fn the_nearest_point_beats_every_sampled_one() {
        const STEPS: i32 = 40;
        let corners = [
            DVec3::new(0.0, 0.0, 0.0),
            DVec3::new(2.0, 0.5, 0.0),
            DVec3::new(0.5, 1.5, 1.0),
        ];
        let at = |shares: [f64; 3]| {
            corners[0] * shares[0] + corners[1] * shares[1] + corners[2] * shares[2]
        };
        let step = |i: i32| f64::from(i) / f64::from(STEPS);
        for i in 0..6 * 6 * 6 {
            let p = DVec3::new(f64::from(i % 6), f64::from(i / 6 % 6), f64::from(i / 36));
            let p = p * 0.8 - DVec3::ONE;
            let shares = nearest_shares(p, corners);
            assert!(shares.iter().all(|share| (-1e-12..=1.0).contains(share)));
            assert!((shares.iter().sum::<f64>() - 1.0).abs() < 1e-9);
            let sampled = (0..=STEPS)
                .flat_map(|u| (0..=STEPS - u).map(move |v| (u, v)))
                .map(|(u, v)| at([step(STEPS - u - v), step(u), step(v)]).distance(p))
                .fold(f64::INFINITY, f64::min);
            let found = at(shares).distance(p);
            assert!(found <= sampled + 1e-9 && found > sampled - 0.1, "from {p}");
            // An edge given as a triangle whose end is there twice.
            let edge = nearest_shares(p, [corners[0], corners[1], corners[1]]);
            let along = (p.dot(corners[1]) / corners[1].length_squared()).clamp(0.0, 1.0);
            assert!((edge[1] + edge[2] - along).abs() < 1e-9);
        }
    }
}
