//! The levels of detail of a flat model's meshes, in arrays beside the model's own, which stay the full meshes: shadows,
//! acceleration structures and the tools read only those.

use crate::flat::{FlatModel, FlatRange, FlatVertex};
use crate::parallel::{self, Budget};
use crate::qem::{self, Level, Mesh};
use crate::scene::Vertex;

/// One level's slices of [`FlatLevels`]' arrays.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct FlatLevel {
    pub vertex_base: usize,
    pub vertex_count: usize,
    pub index_start: usize,
    pub index_count: usize,
    pub tri_start: usize,
    pub tri_count: usize,
    /// How far it strays from its mesh, in the mesh's own units: [`Level::error`].
    pub error: f32,
}

/// Every mesh's levels: a range names its own by [`FlatRange::first_level`] and [`FlatRange::level_count`], finest first.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FlatLevels {
    pub vertices: Vec<FlatVertex>,
    /// Counted from the level's own first vertex.
    pub indices: Vec<u32>,
    /// One per triangle.
    pub material_index: Vec<u32>,
    pub levels: Vec<FlatLevel>,
}

impl FlatLevels {
    fn push(&mut self, level: Level) {
        self.levels.push(FlatLevel {
            vertex_base: self.vertices.len(),
            vertex_count: level.vertices.len(),
            index_start: self.indices.len(),
            index_count: level.indices.len(),
            tri_start: self.material_index.len(),
            tri_count: level.materials.len(),
            error: level.error,
        });
        self.vertices.extend(level.vertices.iter().map(flat_vertex));
        self.indices.extend(level.indices);
        self.material_index.extend(level.materials);
    }
}

/// Builds the levels of every range but those a clip moves, whose vertices are posed anew each frame.
pub(crate) fn build(model: &mut FlatModel) {
    let still = model.ranges.len() - model.rig.parts.len();
    let numbered: Vec<(usize, FlatRange)> =
        model.ranges[..still].iter().copied().enumerate().collect();
    let budget = Budget::new(qem::MEMORY_BUDGET);
    let chains = parallel::map(&numbered, |(index, range)| {
        let _lease = budget.lease(qem::memory(range.tri_count));
        chain(model, *index, range)
    });
    let mut levels = FlatLevels::default();
    for (range, chain) in model.ranges.iter_mut().zip(chains) {
        range.first_level = levels.levels.len();
        range.level_count = chain.len();
        for level in chain {
            levels.push(level);
        }
    }
    model.levels = levels;
}

fn chain(model: &FlatModel, index: usize, range: &FlatRange) -> Vec<Level> {
    let slice = |start: usize, count: usize| start..start + count;
    let vertices: Vec<Vertex> = model.vertices[slice(range.vertex_base, range.vertex_count)]
        .iter()
        .map(vertex)
        .collect();
    // An index below its range's vertices wraps to one past them, which the simplifier refuses.
    let base = range.vertex_base as u32;
    let indices: Vec<u32> = model.indices[slice(range.index_start, range.index_count)]
        .iter()
        .map(|i| i.wrapping_sub(base))
        .collect();
    let mesh = Mesh {
        vertices: &vertices,
        indices: &indices,
        materials: &model.material_index[slice(range.tri_start, range.tri_count)],
    };
    qem::chain_or_none(index, &mesh)
}

fn vertex(v: &FlatVertex) -> Vertex {
    Vertex {
        position: v.position,
        normal: v.normal,
        uv: v.uv0,
        tangent: v.tangent,
        joints: [0.0; 4],
        weights: [0.0; 4],
        color: v.color,
        uv1: v.uv1,
    }
}

fn flat_vertex(v: &Vertex) -> FlatVertex {
    FlatVertex {
        position: v.position,
        normal: v.normal,
        color: v.color,
        uv0: v.uv,
        tangent: v.tangent,
        uv1: v.uv1,
    }
}
