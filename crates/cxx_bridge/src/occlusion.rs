//! What the C++ engine's occlusion culling asks for, in the C++ namespace `kataglyphis::oxidant::occlusion`:
//! `kataglyphis_render_core::occlusion`'s pyramid sizes and its plan of a scene's draws.

use kataglyphis_render_core::occlusion as core;

use crate::{guarded, nothing};

#[cxx::bridge(namespace = "kataglyphis::oxidant::occlusion")]
pub mod ffi {
    /// One level of the depth pyramid.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct HiZLevel {
        width: u32,
        height: u32,
    }

    /// One mesh in the scene's order; `state` is whatever number tells pipeline states apart.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct MeshDraw {
        state: u32,
        gpu_driven: bool,
        vertices: u32,
        indices: u32,
    }

    /// A GPU-driven mesh's place in the merged buffers. `run` counts the plan's GPU-driven steps.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct PlannedDraw {
        mesh: u32,
        run: u32,
        first_index: u32,
        vertex_offset: i32,
    }

    /// What the CPU records next: a run of `count` planned draws from `first` on, or the mesh `first` alone.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct DrawStep {
        gpu_driven: bool,
        state: u32,
        first: u32,
        count: u32,
    }

    /// `vertices` and `indices` are the merged buffers' sizes.
    #[derive(Clone, Debug, Default, PartialEq)]
    struct DrawPlan {
        draws: Vec<PlannedDraw>,
        steps: Vec<DrawStep>,
        vertices: u32,
        indices: u32,
    }

    extern "Rust" {
        /// Finest first, down to one texel; none for an empty depth buffer.
        fn hi_z_levels(width: u32, height: u32) -> Vec<HiZLevel>;
        /// The meshes' order stays. One that `max_vertices` or `max_indices` leaves no room for is a step of its own,
        /// and no run is longer than `max_run`.
        fn plan_draws(
            meshes: &[MeshDraw],
            max_vertices: u32,
            max_indices: u32,
            max_run: u32,
        ) -> DrawPlan;
    }
}

pub fn hi_z_levels(width: u32, height: u32) -> Vec<ffi::HiZLevel> {
    guarded(
        || {
            core::hi_z_sizes(width, height)
                .into_iter()
                .map(|[width, height]| ffi::HiZLevel { width, height })
                .collect()
        },
        nothing,
    )
}

pub fn plan_draws(
    meshes: &[ffi::MeshDraw],
    max_vertices: u32,
    max_indices: u32,
    max_run: u32,
) -> ffi::DrawPlan {
    guarded(
        || {
            let limits = core::DrawLimits {
                vertices: max_vertices,
                indices: max_indices,
                run: max_run,
            };
            planned(meshes, limits)
        },
        nothing,
    )
}

fn planned(meshes: &[ffi::MeshDraw], limits: core::DrawLimits) -> ffi::DrawPlan {
    let meshes: Vec<core::MeshDraw> = meshes
        .iter()
        .map(|mesh| core::MeshDraw {
            state: mesh.state,
            gpu_driven: mesh.gpu_driven,
            vertices: mesh.vertices,
            indices: mesh.indices,
        })
        .collect();
    let plan = core::plan_draws(&meshes, limits);
    let draws = plan.draws.iter().map(|draw| ffi::PlannedDraw {
        mesh: draw.mesh,
        run: draw.run,
        first_index: draw.first_index,
        vertex_offset: draw.vertex_offset,
    });
    let steps = plan.steps.iter().map(|step| ffi::DrawStep {
        gpu_driven: step.gpu_driven,
        state: step.state,
        first: step.first,
        count: step.count,
    });
    ffi::DrawPlan {
        draws: draws.collect(),
        steps: steps.collect(),
        vertices: plan.vertices,
        indices: plan.indices,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_levels_are_render_cores() {
        let sizes: Vec<[u32; 2]> = hi_z_levels(9, 4)
            .iter()
            .map(|level| [level.width, level.height])
            .collect();
        assert_eq!(sizes, [[4, 2], [2, 1], [1, 1]]);
        assert!(hi_z_levels(0, 0).is_empty());
    }

    #[test]
    fn the_plan_is_render_cores_field_for_field() {
        let mesh = |state, gpu_driven| ffi::MeshDraw {
            state,
            gpu_driven,
            vertices: 4,
            indices: 6,
        };
        let meshes = [mesh(2, true), mesh(3, false), mesh(3, true)];
        let plan = plan_draws(&meshes, 1000, 1000, 10);
        let draw = |mesh, run| ffi::PlannedDraw {
            mesh,
            run,
            first_index: run * 6,
            vertex_offset: run as i32 * 4,
        };
        let step = |gpu_driven, state, first| ffi::DrawStep {
            gpu_driven,
            state,
            first,
            count: 1,
        };
        assert_eq!(
            plan,
            ffi::DrawPlan {
                draws: vec![draw(0, 0), draw(2, 1)],
                steps: vec![step(true, 2, 0), step(false, 3, 1), step(true, 3, 1)],
                vertices: 8,
                indices: 12,
            }
        );
        // Each limit reaches its own field: the last mesh is the CPU's by the first two, a run of its own by the third.
        for (vertices, indices) in [(7, 1000), (1000, 11)] {
            let plan = plan_draws(&meshes, vertices, indices, 10);
            assert!(!plan.steps[2].gpu_driven, "{vertices} and {indices}");
        }
        let alike = [mesh(3, true); 2];
        assert_eq!(plan_draws(&alike, 1000, 1000, 1).steps.len(), 2);
        assert_eq!(plan_draws(&alike, 1000, 1000, 2).steps.len(), 1);
    }
}
