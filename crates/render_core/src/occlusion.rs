//! What occlusion culling on the GPU needs from the CPU: the sizes of `box_cull.slang`'s depth pyramid, and a scene's
//! draws laid out for indirect calls, one a run of draws that need the same pipeline state.

/// The pyramid's levels over a depth buffer, `hi_z_size`'s: half its side rounded down, then halved to one texel.
pub fn hi_z_sizes(width: u32, height: u32) -> Vec<[u32; 2]> {
    if width == 0 || height == 0 {
        return Vec::new();
    }
    let mut size = [width, height].map(half);
    let mut sizes = vec![size];
    while size != [1, 1] {
        size = size.map(half);
        sizes.push(size);
    }
    sizes
}

fn half(side: u32) -> u32 {
    (side / 2).max(1)
}

/// One mesh in the scene's order. Draws of one `state` share a pipeline, a cull mode and a front face.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MeshDraw {
    pub state: u32,
    /// The state of the places that mirror the mesh.
    pub mirrored_state: u32,
    /// False for a mesh the CPU records itself: one a clip moves, whose vertices change every frame.
    pub gpu_driven: bool,
    pub vertices: u32,
    pub indices: u32,
    /// How often it is drawn, 1 for a mesh that is not shared.
    pub places: u32,
    /// How many of them mirror it, the last ones.
    pub mirrored: u32,
}

/// One place of a GPU-driven mesh, whose geometry the merged buffers hold once. `run` counts the GPU-driven steps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlannedDraw {
    pub mesh: u32,
    /// Which of the mesh's places.
    pub place: u32,
    pub run: u32,
    pub first_index: u32,
    pub vertex_offset: i32,
}

/// What one draw plan may ask of a device.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DrawLimits {
    /// Of the merged vertex buffer.
    pub vertices: u32,
    /// Of the merged index buffer.
    pub indices: u32,
    /// Of one indirect call.
    pub run: u32,
    /// Of one mesh: a draw each costs more than one instanced draw, which culls none of them.
    pub places: u32,
}

/// What the CPU records next: a run of `count` planned draws from `first` on, or the mesh `first` alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DrawStep {
    pub gpu_driven: bool,
    pub state: u32,
    pub first: u32,
    pub count: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DrawPlan {
    pub draws: Vec<PlannedDraw>,
    pub steps: Vec<DrawStep>,
    /// The merged buffers' sizes.
    pub vertices: u32,
    pub indices: u32,
}

impl DrawPlan {
    /// Adds the next planned draw to the last run while that has its state and room, else to a new one: then true.
    fn starts_run(&mut self, state: u32, longest: u32) -> bool {
        match self.steps.last_mut() {
            Some(step) if step.gpu_driven && step.state == state && step.count < longest => {
                step.count += 1;
                false
            }
            _ => {
                self.steps.push(DrawStep {
                    gpu_driven: true,
                    state,
                    first: self.draws.len() as u32,
                    count: 1,
                });
                true
            }
        }
    }
}

/// Lays `meshes` out without changing their order or their places', because a depth tie goes to the last draw. A mesh
/// past `limits` or a 32-bit vertex offset is drawn by the CPU, an empty one by nobody.
pub fn plan_draws(meshes: &[MeshDraw], limits: DrawLimits) -> DrawPlan {
    let mut plan = DrawPlan::default();
    let mut runs = 0;
    for (mesh, draw) in (0..).zip(meshes) {
        if draw.vertices == 0 || draw.indices == 0 || draw.places == 0 {
            continue;
        }
        let vertices = plan.vertices.checked_add(draw.vertices);
        let indices = plan.indices.checked_add(draw.indices);
        let room = match (vertices, indices) {
            (Some(vertices), Some(indices))
                if vertices <= limits.vertices.min(i32::MAX as u32)
                    && indices <= limits.indices =>
            {
                Some((vertices, indices))
            }
            _ => None,
        };
        let planned = draw.gpu_driven && draw.places <= limits.places;
        let Some((vertices, indices)) = room.filter(|_| planned) else {
            plan.steps.push(DrawStep {
                gpu_driven: false,
                state: draw.state,
                first: mesh,
                count: 1,
            });
            continue;
        };
        for place in 0..draw.places {
            let state = if place < draw.places.saturating_sub(draw.mirrored) {
                draw.state
            } else {
                draw.mirrored_state
            };
            runs += u32::from(plan.starts_run(state, limits.run));
            plan.draws.push(PlannedDraw {
                mesh,
                place,
                run: runs - 1,
                first_index: plan.indices,
                vertex_offset: plan.vertices as i32,
            });
        }
        (plan.vertices, plan.indices) = (vertices, indices);
    }
    plan
}

#[cfg(test)]
mod tests {
    use super::*;

    const NO_LIMIT: DrawLimits = DrawLimits {
        vertices: u32::MAX,
        indices: u32::MAX,
        run: u32::MAX,
        places: u32::MAX,
    };

    fn mesh(state: u32, vertices: u32, indices: u32) -> MeshDraw {
        MeshDraw {
            state,
            mirrored_state: state + 10,
            gpu_driven: true,
            vertices,
            indices,
            places: 1,
            mirrored: 0,
        }
    }

    fn step(gpu_driven: bool, state: u32, first: u32, count: u32) -> DrawStep {
        DrawStep {
            gpu_driven,
            state,
            first,
            count,
        }
    }

    #[test]
    fn a_pyramid_halves_rounding_down_until_one_texel_is_left() {
        assert_eq!(
            hi_z_sizes(321, 45),
            [
                [160, 22],
                [80, 11],
                [40, 5],
                [20, 2],
                [10, 1],
                [5, 1],
                [2, 1],
                [1, 1]
            ]
        );
        assert_eq!(hi_z_sizes(1, 1), [[1, 1]]);
        assert_eq!(hi_z_sizes(2, 3), [[1, 1]]);
        assert!(hi_z_sizes(0, 4).is_empty() && hi_z_sizes(4, 0).is_empty());
    }

    #[test]
    fn neighbours_of_one_state_share_a_run_and_the_order_stays() {
        let plan = plan_draws(
            &[mesh(0, 4, 6), mesh(0, 8, 36), mesh(1, 3, 3), mesh(0, 5, 9)],
            NO_LIMIT,
        );
        assert_eq!(
            plan.steps,
            [
                step(true, 0, 0, 2),
                step(true, 1, 2, 1),
                step(true, 0, 3, 1)
            ],
            "the last mesh must not move before state 1's"
        );
        let places: Vec<_> = plan
            .draws
            .iter()
            .map(|draw| (draw.mesh, draw.run, draw.first_index, draw.vertex_offset))
            .collect();
        assert_eq!(
            places,
            [(0, 0, 0, 0), (1, 0, 6, 4), (2, 1, 42, 12), (3, 2, 45, 15)]
        );
        assert_eq!((plan.vertices, plan.indices), (20, 54));
    }

    #[test]
    fn a_mesh_the_cpu_draws_splits_a_run_and_takes_no_room() {
        let moved = MeshDraw {
            gpu_driven: false,
            ..mesh(0, 7, 21)
        };
        let plan = plan_draws(&[mesh(0, 4, 6), moved, mesh(0, 4, 6)], NO_LIMIT);
        assert_eq!(
            plan.steps,
            [
                step(true, 0, 0, 1),
                step(false, 0, 1, 1),
                step(true, 0, 1, 1)
            ]
        );
        assert_eq!(plan.draws[1].mesh, 2);
        assert_eq!((plan.vertices, plan.indices), (8, 12));
    }

    #[test]
    fn an_empty_mesh_is_drawn_by_nobody() {
        let plan = plan_draws(&[mesh(0, 0, 0), mesh(0, 4, 0), mesh(0, 4, 6)], NO_LIMIT);
        assert_eq!(plan.steps, [step(true, 0, 0, 1)]);
        assert_eq!(plan.draws[0].mesh, 2);
        assert_eq!(plan_draws(&[], NO_LIMIT), DrawPlan::default());
    }

    #[test]
    fn what_the_merged_buffers_cannot_address_the_cpu_draws() {
        let half = 1 << 30;
        let plan = plan_draws(
            &[mesh(0, half, 3), mesh(0, half, 3), mesh(0, 5, 3)],
            NO_LIMIT,
        );
        assert_eq!(
            plan.steps,
            [
                step(true, 0, 0, 1),
                step(false, 0, 1, 1),
                step(true, 0, 1, 1)
            ],
            "2^31 vertices pass an i32 offset"
        );
        let limits = DrawLimits {
            indices: 100,
            ..NO_LIMIT
        };
        let plan = plan_draws(&[mesh(0, 4, 60), mesh(0, 4, 60), mesh(0, 4, 40)], limits);
        assert_eq!(
            plan.steps[1],
            step(false, 0, 1, 1),
            "120 indices pass the limit"
        );
        assert_eq!(plan.indices, 100);
        let limits = DrawLimits {
            vertices: 100,
            ..NO_LIMIT
        };
        let plan = plan_draws(&[mesh(0, 60, 3), mesh(0, 41, 3), mesh(0, 40, 3)], limits);
        assert_eq!(
            plan.steps[1],
            step(false, 0, 1, 1),
            "101 vertices pass the limit"
        );
        assert_eq!((plan.vertices, plan.draws.len()), (100, 2));
        let plan = plan_draws(&[mesh(0, 4, 9), mesh(0, 4, u32::MAX)], NO_LIMIT);
        assert_eq!(plan.steps[1], step(false, 0, 1, 1), "the sum overflows");
    }

    #[test]
    fn a_run_ends_at_what_one_call_may_draw() {
        let limits = DrawLimits { run: 2, ..NO_LIMIT };
        let plan = plan_draws(&[mesh(0, 4, 6); 5], limits);
        assert_eq!(
            plan.steps,
            [
                step(true, 0, 0, 2),
                step(true, 0, 2, 2),
                step(true, 0, 4, 1)
            ]
        );
        let runs: Vec<u32> = plan.draws.iter().map(|draw| draw.run).collect();
        assert_eq!(runs, [0, 0, 1, 1, 2]);
    }

    #[test]
    fn a_shared_mesh_draws_each_place_from_one_copy_of_its_geometry() {
        let shared = MeshDraw {
            places: 3,
            mirrored: 1,
            ..mesh(0, 8, 36)
        };
        let plan = plan_draws(&[mesh(0, 4, 6), shared, mesh(10, 5, 9)], NO_LIMIT);
        assert_eq!(
            plan.steps,
            [step(true, 0, 0, 3), step(true, 10, 3, 2)],
            "the mirrored place needs its own state, which the last mesh shares"
        );
        let draws: Vec<_> = plan
            .draws
            .iter()
            .map(|draw| {
                let at = (draw.first_index, draw.vertex_offset);
                (draw.mesh, draw.place, draw.run, at)
            })
            .collect();
        assert_eq!(
            draws,
            [
                (0, 0, 0, (0, 0)),
                (1, 0, 0, (6, 4)),
                (1, 1, 0, (6, 4)),
                (1, 2, 1, (6, 4)),
                (2, 0, 1, (42, 12))
            ]
        );
        assert_eq!((plan.vertices, plan.indices), (17, 51));
    }

    #[test]
    fn the_cpu_draws_a_mesh_of_more_places_than_the_limit_and_nobody_one_of_none() {
        let shared = |places| MeshDraw {
            places,
            ..mesh(0, 4, 6)
        };
        let limits = DrawLimits {
            places: 4,
            ..NO_LIMIT
        };
        let plan = plan_draws(&[shared(4), shared(5), shared(0)], limits);
        assert_eq!(plan.steps, [step(true, 0, 0, 4), step(false, 0, 1, 1)]);
        assert_eq!((plan.vertices, plan.indices), (4, 6));
    }

    #[test]
    fn every_place_mirrored_leaves_none_in_the_meshs_own_state() {
        let mirror = MeshDraw {
            places: 2,
            mirrored: 2,
            ..mesh(0, 4, 6)
        };
        assert_eq!(
            plan_draws(&[mirror], NO_LIMIT).steps,
            [step(true, 10, 0, 2)]
        );
    }
}
