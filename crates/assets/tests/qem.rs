//! Quadric decimation measured against clustering by point-to-surface distance, not internals.

use glam::{Mat4, Vec3};
use kataglyphis_assets::clustering::simplify_primitive;
use kataglyphis_assets::qem::{self, level_chain, level_chains, Level, Mesh, MeshFault};
use kataglyphis_assets::scene::{CpuMaterial, CpuPrimitive, Vertex};

/// The simplified mesh of a sound one.
fn simplify_primitive_qem(prim: &CpuPrimitive, target_ratio: f32) -> CpuPrimitive {
    qem::simplify_primitive_qem(prim, target_ratio).expect("the mesh is sound")
}

fn vertex(position: [f32; 3], normal: [f32; 3]) -> Vertex {
    Vertex {
        position,
        normal,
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

/// A flat `n` x `n` triangulated grid over the unit square in Z = 0.
fn plane_grid(n: usize) -> CpuPrimitive {
    let mut vertices = Vec::new();
    for y in 0..n {
        for x in 0..n {
            vertices.push(vertex(
                [x as f32 / (n - 1) as f32, y as f32 / (n - 1) as f32, 0.0],
                [0.0, 0.0, 1.0],
            ));
        }
    }
    let mut indices = Vec::new();
    for y in 0..n - 1 {
        for x in 0..n - 1 {
            let i = (y * n + x) as u32;
            indices.extend_from_slice(&[i, i + 1, i + n as u32 + 1]);
            indices.extend_from_slice(&[i, i + n as u32 + 1, i + n as u32]);
        }
    }
    primitive(vertices, indices)
}

/// The plane displaced by a smooth function, so collapses have non-zero costs to rank.
fn bumpy_grid(n: usize) -> CpuPrimitive {
    let mut prim = plane_grid(n);
    for v in &mut prim.vertices {
        let (x, y) = (v.position[0], v.position[1]);
        v.position[2] = 0.25 * (x * 9.0).sin() * (y * 7.0).cos();
    }
    prim
}

/// A flat grid with one vertex pulled into a spike, which clustering averages away and QEM keeps.
fn spiked_grid(n: usize, height: f32) -> CpuPrimitive {
    let mut prim = plane_grid(n);
    let tip = (n / 2) * n + n / 2;
    prim.vertices[tip].position[2] = height;
    prim
}

fn triangle_count(prim: &CpuPrimitive) -> usize {
    prim.indices.len() / 3
}

fn point_triangle_distance(p: Vec3, a: Vec3, b: Vec3, c: Vec3) -> f32 {
    // Ericson's closest-point-on-triangle, region by region.
    let ab = b - a;
    let ac = c - a;
    let ap = p - a;
    let d1 = ab.dot(ap);
    let d2 = ac.dot(ap);
    if d1 <= 0.0 && d2 <= 0.0 {
        return (p - a).length();
    }
    let bp = p - b;
    let d3 = ab.dot(bp);
    let d4 = ac.dot(bp);
    if d3 >= 0.0 && d4 <= d3 {
        return (p - b).length();
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        let v = d1 / (d1 - d3);
        return (p - (a + ab * v)).length();
    }
    let cp = p - c;
    let d5 = ab.dot(cp);
    let d6 = ac.dot(cp);
    if d6 >= 0.0 && d5 <= d6 {
        return (p - c).length();
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        let w = d2 / (d2 - d6);
        return (p - (a + ac * w)).length();
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
        let w = (d4 - d3) / ((d4 - d3) + (d5 - d6));
        return (p - (b + (c - b) * w)).length();
    }
    let denom = 1.0 / (va + vb + vc);
    let v = vb * denom;
    let w = vc * denom;
    (p - (a + ab * v + ac * w)).length()
}

/// Largest distance from any original vertex to the simplified surface.
fn max_deviation(original: &CpuPrimitive, simplified: &CpuPrimitive) -> f32 {
    if simplified.indices.is_empty() {
        return f32::INFINITY;
    }
    let mut worst = 0.0f32;
    for v in &original.vertices {
        let p = Vec3::from_array(v.position);
        let mut nearest = f32::INFINITY;
        for tri in simplified.indices.as_chunks::<3>().0 {
            let a = Vec3::from_array(simplified.vertices[tri[0] as usize].position);
            let b = Vec3::from_array(simplified.vertices[tri[1] as usize].position);
            let c = Vec3::from_array(simplified.vertices[tri[2] as usize].position);
            nearest = nearest.min(point_triangle_distance(p, a, b, c));
        }
        worst = worst.max(nearest);
    }
    worst
}

/// Highest Z of referenced vertices; clustering leaves unreferenced ones in its buffer.
fn peak_height(prim: &CpuPrimitive) -> f32 {
    prim.indices.iter().fold(f32::NEG_INFINITY, |acc, &i| {
        acc.max(prim.vertices[i as usize].position[2])
    })
}

fn assert_well_formed(prim: &CpuPrimitive) {
    assert_eq!(
        prim.indices.len() % 3,
        0,
        "output must stay a triangle list"
    );
    for tri in prim.indices.as_chunks::<3>().0 {
        for &i in tri {
            assert!(
                (i as usize) < prim.vertices.len(),
                "index {i} out of range ({} vertices)",
                prim.vertices.len()
            );
        }
        assert!(
            tri[0] != tri[1] && tri[1] != tri[2] && tri[0] != tri[2],
            "degenerate triangle {tri:?} survived"
        );
    }
    // Every emitted vertex must be referenced, or compaction bugs pass silently.
    let mut used = vec![false; prim.vertices.len()];
    for &i in &prim.indices {
        used[i as usize] = true;
    }
    assert!(
        used.iter().all(|&u| u),
        "unreferenced vertices in the output"
    );
}

#[test]
fn reaches_roughly_the_requested_triangle_count() {
    let full = bumpy_grid(24);
    let before = triangle_count(&full);
    for ratio in [0.5f32, 0.25, 0.1] {
        let out = simplify_primitive_qem(&full, ratio);
        assert_well_formed(&out);
        let after = triangle_count(&out);
        let achieved = after as f32 / before as f32;
        assert!(
            achieved <= ratio * 1.25 + 0.01,
            "ratio {ratio}: asked to keep {ratio}, kept {achieved} ({after}/{before})"
        );
        assert!(after > 0, "ratio {ratio}: mesh collapsed entirely");
    }
}

#[test]
fn harder_decimation_costs_more_error() {
    let full = bumpy_grid(24);
    let mut previous = -1.0f32;
    for ratio in [0.8f32, 0.5, 0.25, 0.1] {
        let deviation = max_deviation(&full, &simplify_primitive_qem(&full, ratio));
        assert!(
            deviation >= previous - 1e-6,
            "error fell when decimating harder: ratio {ratio} gave {deviation}, previous {previous}"
        );
        previous = deviation;
    }
}

#[test]
fn a_plane_decimates_to_near_minimal_with_no_error() {
    // Co-planar collapses cost zero; the ratio is not 0, since a zero budget consumes the mesh.
    let full = plane_grid(16);
    let out = simplify_primitive_qem(&full, 0.01);
    assert_well_formed(&out);

    // 1e-4 allows f32 round-off while staying far below the mesh's size.
    assert!(
        triangle_count(&out) <= 6,
        "a flat grid should collapse to a handful of triangles, got {}",
        triangle_count(&out)
    );
    let deviation = max_deviation(&full, &out);
    assert!(
        deviation < 1e-4,
        "a co-planar mesh must decimate without moving the surface, deviation {deviation}"
    );
}

#[test]
fn a_sharp_spike_survives_qem_where_clustering_rounds_it_off() {
    // QEM gets clustering's triangle count, so it cannot win by keeping more geometry.
    const HEIGHT: f32 = 2.0;
    let full = spiked_grid(17, HEIGHT);

    let clustered = simplify_primitive(&full, 0.12);
    let budget = triangle_count(&clustered) as f32 / triangle_count(&full) as f32;
    let qem = simplify_primitive_qem(&full, budget);
    assert_well_formed(&qem);
    assert!(
        triangle_count(&qem) <= triangle_count(&clustered),
        "QEM was given a larger budget than clustering: {} vs {}",
        triangle_count(&qem),
        triangle_count(&clustered)
    );

    let qem_peak = peak_height(&qem);
    let clustered_peak = peak_height(&clustered);
    let qem_deviation = max_deviation(&full, &qem);
    let clustered_deviation = max_deviation(&full, &clustered);

    // Clustering drops every triangle at the tip; QEM's steep planes solve to the apex itself.
    assert!(
        qem_peak > HEIGHT * 0.95,
        "QEM lost the spike: surface peak {qem_peak} of {HEIGHT}"
    );
    assert!(
        clustered_peak < HEIGHT * 0.5,
        "clustering unexpectedly kept the spike ({clustered_peak}); \
         the comparison no longer measures anything"
    );
    assert!(
        qem_deviation < clustered_deviation * 0.01,
        "QEM deviation {qem_deviation} is not meaningfully better than \
         clustering's {clustered_deviation}"
    );
}

#[test]
fn output_is_bit_identical_across_runs() {
    // Equal-cost edges pop in heap order unless ties break on index; flat regions tie a lot.
    let full = bumpy_grid(20);
    let a = simplify_primitive_qem(&full, 0.3);
    let b = simplify_primitive_qem(&full, 0.3);

    assert_eq!(a.indices, b.indices, "index buffer differed between runs");
    assert_eq!(a.vertices.len(), b.vertices.len());
    for (va, vb) in a.vertices.iter().zip(&b.vertices) {
        assert_eq!(
            va.position.map(f32::to_bits),
            vb.position.map(f32::to_bits),
            "vertex position differed between runs"
        );
        assert_eq!(va.normal.map(f32::to_bits), vb.normal.map(f32::to_bits));
        assert_eq!(va.uv.map(f32::to_bits), vb.uv.map(f32::to_bits));
    }
}

#[test]
fn attributes_are_carried_through_collapses() {
    // Dropped UVs or unnormalised normals would pass every geometric assertion.
    let mut full = bumpy_grid(16);
    for v in &mut full.vertices {
        let n = Vec3::new(v.position[0], v.position[1], 1.0).normalize();
        v.normal = n.to_array();
        v.uv = [v.position[0], v.position[1]];
    }
    let out = simplify_primitive_qem(&full, 0.25);
    for v in &out.vertices {
        let length = Vec3::from_array(v.normal).length();
        assert!(
            (length - 1.0).abs() < 1e-4,
            "normal not renormalised after collapse: length {length}"
        );
        assert!(
            v.uv[0].is_finite() && v.uv[1].is_finite(),
            "uv went non-finite: {:?}",
            v.uv
        );
        assert!((-0.01..=1.01).contains(&v.uv[0]) && (-0.01..=1.01).contains(&v.uv[1]));
    }
}

#[test]
fn degenerate_inputs_do_not_panic() {
    let empty = primitive(Vec::new(), Vec::new());
    assert!(simplify_primitive_qem(&empty, 0.5).indices.is_empty());

    let no_indices = primitive(vec![vertex([0.0, 0.0, 0.0], [0.0, 0.0, 1.0])], Vec::new());
    assert!(simplify_primitive_qem(&no_indices, 0.5).indices.is_empty());

    let single = primitive(
        vec![
            vertex([0.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
            vertex([1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
            vertex([0.0, 1.0, 0.0], [0.0, 0.0, 1.0]),
        ],
        vec![0, 1, 2],
    );
    for ratio in [0.0f32, 0.5, 1.0, 2.0, -3.0, f32::NAN, f32::INFINITY] {
        assert_well_formed(&simplify_primitive_qem(&single, ratio));
    }

    let identical = primitive(
        vec![vertex([1.0, 2.0, 3.0], [0.0, 0.0, 1.0]); 6],
        vec![0, 1, 2, 3, 4, 5],
    );
    assert_well_formed(&simplify_primitive_qem(&identical, 0.5));

    // Zero-area faces have no plane and must be skipped, not become NaN quadrics.
    let mut with_slivers = bumpy_grid(8);
    with_slivers.indices.extend_from_slice(&[0, 0, 1, 2, 2, 2]);
    assert_well_formed(&simplify_primitive_qem(&with_slivers, 0.5));
}

/// (normal, u axis, v axis) per cube face; u x v = normal, so every face winds outward.
const CUBE_FACES: [(Vec3, Vec3, Vec3); 6] = [
    (Vec3::X, Vec3::Y, Vec3::Z),
    (Vec3::NEG_X, Vec3::Z, Vec3::Y),
    (Vec3::Y, Vec3::Z, Vec3::X),
    (Vec3::NEG_Y, Vec3::X, Vec3::Z),
    (Vec3::Z, Vec3::X, Vec3::Y),
    (Vec3::NEG_Z, Vec3::Y, Vec3::X),
];

/// The UV a cube face with this normal maps `p` to: what that side of a seam stores.
fn planar_uv(face_normal: Vec3, p: Vec3) -> [f32; 2] {
    let &(normal, u_axis, v_axis) = CUBE_FACES
        .iter()
        .max_by(|a, b| a.0.dot(face_normal).total_cmp(&b.0.dot(face_normal)))
        .expect("six faces");
    let origin = normal * 0.5 - (u_axis + v_axis) * 0.5;
    [(p - origin).dot(u_axis), (p - origin).dot(v_axis)]
}

/// A unit cube of six `n` x `n` grids, each face with its own vertices, normal and planar UV.
fn faceted_cube(n: usize) -> CpuPrimitive {
    let (mut vertices, mut indices) = (Vec::new(), Vec::new());
    for (normal, u_axis, v_axis) in CUBE_FACES {
        let base = vertices.len() as u32;
        for y in 0..=n {
            for x in 0..=n {
                let (u, v) = (x as f32 / n as f32, y as f32 / n as f32);
                let p = normal * 0.5 + u_axis * (u - 0.5) + v_axis * (v - 0.5);
                let mut vertex = vertex(p.to_array(), normal.to_array());
                vertex.uv = [u, v];
                vertices.push(vertex);
            }
        }
        let row = (n + 1) as u32;
        for y in 0..n as u32 {
            for x in 0..n as u32 {
                let i = base + y * row + x;
                indices.extend_from_slice(&[i, i + 1, i + row + 1, i, i + row + 1, i + row]);
            }
        }
    }
    primitive(vertices, indices)
}

/// Welding kept the first coincident vertex's attributes, so faces along a seam took a neighbour's
/// normal and UV before any collapse. Hard edges and UV seams must survive decimation intact.
#[test]
fn hard_edges_and_uv_seams_keep_each_sides_attributes() {
    let full = faceted_cube(4);
    let out = simplify_primitive_qem(&full, 0.25);
    assert_well_formed(&out);
    assert!(
        triangle_count(&out) <= triangle_count(&full) * 5 / 16,
        "the cube must decimate: {} of {} triangles left",
        triangle_count(&out),
        triangle_count(&full)
    );
    for tri in out.indices.as_chunks::<3>().0 {
        let p = |i: u32| Vec3::from_array(out.vertices[i as usize].position);
        let face = (p(tri[1]) - p(tri[0]))
            .cross(p(tri[2]) - p(tri[0]))
            .normalize();
        for &corner in tri {
            let v = &out.vertices[corner as usize];
            let normal = Vec3::from_array(v.normal);
            assert!(
                normal.dot(face) > 0.99,
                "corner normal {normal:?} is not its face's {face:?}"
            );
            let expected = planar_uv(face, p(corner));
            assert!(
                (v.uv[0] - expected[0]).abs() < 1e-4 && (v.uv[1] - expected[1]).abs() < 1e-4,
                "corner at {:?} carries uv {:?}, its face maps it to {expected:?}",
                v.position,
                v.uv
            );
        }
    }
}

/// Largest distance from a vertex of either mesh to the other one's surface.
fn apart(a: &CpuPrimitive, b: &CpuPrimitive) -> f32 {
    max_deviation(a, b).max(max_deviation(b, a))
}

fn as_primitive(level: &Level) -> CpuPrimitive {
    primitive(level.vertices.clone(), level.indices.clone())
}

fn chain(prim: &CpuPrimitive) -> Vec<Level> {
    level_chain(&Mesh::of(prim)).expect("the mesh is sound")
}

#[test]
fn a_faulty_mesh_is_an_error_and_not_a_panic() {
    let sound = bumpy_grid(8);
    let mut wild = sound.clone();
    wild.indices[5] = 64;
    let fault = MeshFault::Index {
        index: 64,
        vertices: 64,
    };
    assert_eq!(level_chain(&Mesh::of(&wild)).unwrap_err(), fault);
    assert_eq!(qem::simplify_primitive_qem(&wild, 0.5).unwrap_err(), fault);
    assert_eq!(fault.to_string(), "index 64 is past the mesh's 64 vertices");

    let mut cut = sound.clone();
    cut.indices.pop();
    let fault = level_chain(&Mesh::of(&cut)).unwrap_err();
    assert_eq!(fault, MeshFault::Triangles { indices: 293 });

    let mut hollow = sound.clone();
    hollow.vertices[7].position[1] = f32::NAN;
    let fault = level_chain(&Mesh::of(&hollow)).unwrap_err();
    assert_eq!(fault, MeshFault::Position { vertex: 7 });

    let short = Mesh {
        materials: &[1, 2],
        ..Mesh::of(&sound)
    };
    let fault = level_chain(&short).unwrap_err();
    let expected = MeshFault::Materials {
        ids: 2,
        triangles: 98,
    };
    assert_eq!(fault, expected);

    // One faulty mesh costs the others nothing.
    let chains = level_chains(&[Mesh::of(&wild), Mesh::of(&sound), Mesh::of(&cut)]);
    let empty: Vec<bool> = chains.iter().map(Vec::is_empty).collect();
    assert_eq!(empty, [true, false, true]);
}

#[test]
fn each_level_is_the_mesh_simplified_to_its_share_and_strays_no_less_than_the_one_before() {
    let full = bumpy_grid(24);
    let levels = chain(&full);
    assert_eq!(levels.len(), qem::LEVEL_SHARES.len());
    let mut finer = (triangle_count(&full), 0.0);
    for (level, share) in levels.iter().zip(qem::LEVEL_SHARES) {
        let drawn = as_primitive(level);
        assert_well_formed(&drawn);
        let alone = simplify_primitive_qem(&full, share);
        assert_eq!(drawn.indices, alone.indices, "the level at {share}");
        let positions = |prim: &CpuPrimitive| -> Vec<[f32; 3]> {
            prim.vertices.iter().map(|v| v.position).collect()
        };
        assert_eq!(positions(&drawn), positions(&alone), "the level at {share}");
        assert!(triangle_count(&drawn) < finer.0 && level.error >= finer.1);
        finer = (triangle_count(&drawn), level.error);
    }
}

/// The error against a search over every triangle: never less, or a level would show too near, and not much more.
#[test]
fn a_levels_error_bounds_how_far_the_surfaces_lie_apart() {
    for full in [bumpy_grid(24), spiked_grid(17, 2.0), faceted_cube(6)] {
        for level in chain(&full) {
            let distance = apart(&full, &as_primitive(&level));
            assert!(
                level.error >= distance - 1e-5,
                "an error of {} for surfaces {distance} apart",
                level.error
            );
        }
    }
    let full = bumpy_grid(24);
    for level in chain(&full) {
        let distance = apart(&full, &as_primitive(&level));
        assert!(
            level.error <= 4.0 * distance,
            "an error of {} for surfaces only {distance} apart",
            level.error
        );
    }
}

#[test]
fn a_flat_sheet_simplifies_for_free_only_while_it_shows_the_same() {
    let plain = plane_grid(17);
    for level in chain(&plain) {
        assert!(level.error < 1e-4, "an error of {}", level.error);
    }
    let middle = 8 * 17 + 8;
    // One vertex of another colour, normal or UV: a spot two cells wide.
    let spots: [fn(&mut Vertex); 3] = [
        |v| v.color = [0.0, 0.0, 0.0, 1.0],
        |v| v.normal = [1.0, 0.0, 0.0],
        |v| v.uv[0] += 0.05,
    ];
    for (which, spot) in spots.into_iter().enumerate() {
        let mut spotted = plain.clone();
        spot(&mut spotted.vertices[middle]);
        let error = chain(&spotted).pop().expect("levels").error;
        assert!(
            (0.005..0.25).contains(&error),
            "spot {which}: an error of {error} for a spot 0.125 wide"
        );
    }
}

#[test]
fn every_level_keeps_its_triangles_materials_and_the_border_between_them() {
    let full = plane_grid(17);
    let on_the_left = |tri: &[u32; 3]| {
        let mut xs = tri.iter().map(|&i| full.vertices[i as usize].position[0]);
        xs.all(|x| x <= 0.5)
    };
    let triangles = full.indices.as_chunks::<3>().0.iter();
    let materials: Vec<u32> = triangles
        .map(|tri| if on_the_left(tri) { 3 } else { 7 })
        .collect();
    let mesh = Mesh {
        materials: &materials,
        ..Mesh::of(&full)
    };
    let levels = level_chain(&mesh).expect("the mesh is sound");
    assert_eq!(levels.len(), qem::LEVEL_SHARES.len());
    for level in &levels {
        assert_eq!(level.materials.len() * 3, level.indices.len());
        let triangles = level.indices.as_chunks::<3>().0.iter();
        for (tri, material) in triangles.zip(&level.materials) {
            for &i in tri {
                let x = level.vertices[i as usize].position[0];
                let inside = if *material == 3 {
                    x <= 0.501
                } else {
                    x >= 0.499
                };
                assert!(inside, "material {material} reaches x = {x}");
            }
        }
        assert!(level.materials.contains(&3) && level.materials.contains(&7));
        assert!(level.error < 0.002, "an error of {}", level.error);
    }
    assert!(chain(&full).iter().all(|level| level.materials.is_empty()));
}

#[test]
fn an_island_that_vanishes_counts_with_its_width() {
    const WIDTH: f32 = 0.01;
    let mut full = bumpy_grid(17);
    let base = full.vertices.len() as u32;
    for [x, y] in [[0.0, 0.0], [WIDTH, 0.0], [WIDTH, WIDTH], [0.0, WIDTH]] {
        full.vertices.push(vertex([x, y, 5.0], [0.0, 0.0, 1.0]));
    }
    full.indices
        .extend([0, 1, 2, 0, 2, 3].map(|corner| base + corner));
    let gone = |level: &&Level| level.vertices.iter().all(|v| v.position[2] < 4.0);
    let levels = chain(&full);
    let level = levels
        .iter()
        .find(gone)
        .expect("a level without the island");
    assert!(
        level.error >= WIDTH,
        "an error of {} for an island {WIDTH} wide",
        level.error
    );
}

#[test]
fn a_small_or_degenerate_mesh_gets_no_levels() {
    // 18 and 32 triangles, on both sides of the limit.
    assert!(chain(&bumpy_grid(4)).is_empty());
    assert!(!chain(&bumpy_grid(5)).is_empty());
    let mut point = bumpy_grid(8);
    for v in &mut point.vertices {
        v.position = [1.0, 2.0, 3.0];
    }
    assert!(chain(&point).is_empty());
    assert!(chain(&primitive(Vec::new(), Vec::new())).is_empty());
}
