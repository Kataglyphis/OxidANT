//! A mesh's edges as a line list over its own vertices, for a wireframe that needs no optional GPU feature.

/// Each edge of the triangle list `triangles` once, as pairs of its vertex indices, the smaller index first. Triangles
/// that share an edge share its line where they share its two vertices. A corner named twice gives no line.
pub fn edge_indices(triangles: &[u32]) -> Vec<u32> {
    let mut edges: Vec<[u32; 2]> = Vec::with_capacity(triangles.len());
    for &[a, b, c] in triangles.as_chunks::<3>().0 {
        let sides = [[a, b], [b, c], [c, a]];
        edges.extend(
            sides
                .into_iter()
                .filter(|[from, to]| from != to)
                .map(|[from, to]| [from.min(to), from.max(to)]),
        );
    }
    edges.sort_unstable();
    edges.dedup();
    edges.into_flattened()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_quads_diagonal_is_one_line() {
        assert_eq!(
            edge_indices(&[0, 1, 2, 2, 1, 3]),
            [0, 1, 0, 2, 1, 2, 1, 3, 2, 3]
        );
    }

    /// A closed mesh of `f` triangles has `1.5 f` edges, whichever way its triangles wind.
    #[test]
    fn a_closed_mesh_has_three_edges_for_two_triangles() {
        let octahedron: Vec<u32> = (0..4)
            .flat_map(|side| {
                let next = (side + 1) % 4;
                [side, next, 4, side, next, 5]
            })
            .collect();
        let edges = edge_indices(&octahedron);
        assert_eq!(edges.len(), 2 * 12);
        assert!(edges.as_chunks::<2>().0.iter().all(|[a, b]| a < b));
    }

    #[test]
    fn a_collapsed_corner_and_a_stray_index_draw_no_line_of_their_own() {
        assert_eq!(edge_indices(&[7, 7, 9]), [7, 9]);
        assert!(edge_indices(&[4, 4, 4]).is_empty());
        assert_eq!(edge_indices(&[0, 1, 2, 5]).len(), 6, "5 is no triangle");
        assert!(edge_indices(&[]).is_empty());
    }
}
