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

    /// One mesh in the scene's order; `state` is whatever number tells pipeline states apart. It is drawn at `places`
    /// places, 1 for one that is not shared, of which the last `mirrored` take `mirrored_state`.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct MeshDraw {
        state: u32,
        mirrored_state: u32,
        gpu_driven: bool,
        vertices: u32,
        indices: u32,
        places: u32,
        mirrored: u32,
    }

    /// One place of a GPU-driven mesh, whose geometry the merged buffers hold once. `run` counts the GPU-driven steps.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct PlannedDraw {
        mesh: u32,
        place: u32,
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
        /// The meshes' order stays. One that `max_vertices` or `max_indices` leaves no room for or that has more than
        /// `max_places` is a step of its own, and no run is longer than `max_run`.
        fn plan_draws(
            meshes: &[MeshDraw],
            max_vertices: u32,
            max_indices: u32,
            max_run: u32,
            max_places: u32,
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
    max_places: u32,
) -> ffi::DrawPlan {
    guarded(
        || {
            let limits = core::DrawLimits {
                vertices: max_vertices,
                indices: max_indices,
                run: max_run,
                places: max_places,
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
            mirrored_state: mesh.mirrored_state,
            gpu_driven: mesh.gpu_driven,
            vertices: mesh.vertices,
            indices: mesh.indices,
            places: mesh.places,
            mirrored: mesh.mirrored,
        })
        .collect();
    let plan = core::plan_draws(&meshes, limits);
    let draws = plan.draws.iter().map(|draw| ffi::PlannedDraw {
        mesh: draw.mesh,
        place: draw.place,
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
            mirrored_state: state + 10,
            gpu_driven,
            vertices: 4,
            indices: 6,
            places: 1,
            mirrored: 0,
        };
        let meshes = [mesh(2, true), mesh(3, false), mesh(3, true)];
        let plan = plan_draws(&meshes, 1000, 1000, 10, 1);
        let draw = |mesh, run| ffi::PlannedDraw {
            mesh,
            place: 0,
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
            let plan = plan_draws(&meshes, vertices, indices, 10, 1);
            assert!(!plan.steps[2].gpu_driven, "{vertices} and {indices}");
        }
        let alike = [mesh(3, true); 2];
        assert_eq!(plan_draws(&alike, 1000, 1000, 1, 1).steps.len(), 2);
        assert_eq!(plan_draws(&alike, 1000, 1000, 2, 1).steps.len(), 1);
        // A shared mesh's places, the last of them mirrored, up to the limit.
        let shared = [ffi::MeshDraw {
            places: 3,
            mirrored: 1,
            ..mesh(3, true)
        }];
        let plan = plan_draws(&shared, 1000, 1000, 10, 3);
        let places: Vec<u32> = plan.draws.iter().map(|draw| draw.place).collect();
        assert_eq!(places, [0, 1, 2]);
        let states: Vec<_> = plan.steps.iter().map(|s| (s.state, s.count)).collect();
        assert_eq!(states, [(3, 2), (13, 1)]);
        assert!(!plan_draws(&shared, 1000, 1000, 10, 2).steps[0].gpu_driven);
    }
}
