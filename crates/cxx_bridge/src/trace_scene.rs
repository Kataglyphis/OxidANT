//! The top level of the scene a compute pass traces, rebuilt whenever something in it moves, in the C++ namespace
//! `kataglyphis::oxidant::trace_scene`: `kataglyphis_assets::trace_bvh::top_level` over the engine's models.

use glam::Mat4;
use kataglyphis_assets::bvh::Aabb;
use kataglyphis_assets::trace_bvh::{top_level, TracePlace};

use crate::{guarded, nothing};

#[cxx::bridge(namespace = "kataglyphis::oxidant::trace_scene")]
pub mod ffi {
    /// One traced mesh's place: `world` column-major, `gltf::TraceMesh`'s box in the mesh's space, and where its nodes
    /// and triangles lie on the device.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct Placed {
        world: [f32; 16],
        min: [f32; 3],
        max: [f32; 3],
        nodes: u64,
        triangles: u64,
        /// The scene's object that the mesh's first range is.
        first_object: u32,
    }

    /// `bvh_walk.slang`'s nodes, 32 bytes each and the root first, and the instances its leaves hold,
    /// `kataglyphis_assets::trace_bvh::TraceInstance`'s 128 bytes each; both empty without a place.
    #[derive(Debug, Default, PartialEq)]
    struct TopLevel {
        nodes: Vec<u8>,
        instances: Vec<u8>,
    }

    extern "Rust" {
        fn build_top_level(places: &[Placed]) -> TopLevel;
    }
}

pub fn build_top_level(places: &[ffi::Placed]) -> ffi::TopLevel {
    guarded(
        || {
            let places: Vec<TracePlace> = places.iter().map(place).collect();
            let (nodes, instances) = top_level(&places);
            ffi::TopLevel {
                nodes: bytemuck::cast_slice(&nodes).to_vec(),
                instances: bytemuck::cast_slice(&instances).to_vec(),
            }
        },
        nothing,
    )
}

fn place(placed: &ffi::Placed) -> TracePlace {
    TracePlace {
        world: Mat4::from_cols_array(&placed.world),
        bounds: Aabb {
            min: placed.min.into(),
            max: placed.max.into(),
        },
        nodes: placed.nodes,
        triangles: placed.triangles,
        first_object: placed.first_object,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kataglyphis_assets::bvh::BvhNode;
    use kataglyphis_assets::trace_bvh::TraceInstance;

    #[test]
    fn each_place_crosses_as_one_instance_under_a_leaf() {
        let at = |x: f32, first_object: u32| ffi::Placed {
            world: Mat4::from_translation(glam::Vec3::new(x, 0.0, 0.0)).to_cols_array(),
            min: [-1.0; 3],
            max: [1.0; 3],
            nodes: 7,
            triangles: 9,
            first_object,
        };
        let built = build_top_level(&[at(5.0, 3), at(-5.0, 8)]);
        // Bytes without an alignment, so both are read out.
        let nodes: Vec<BvhNode> = bytemuck::pod_collect_to_vec(&built.nodes);
        assert_eq!(
            (nodes[0].min, nodes[0].max),
            ([-6.0, -1.0, -1.0], [6.0, 1.0, 1.0])
        );
        assert_eq!(nodes.len(), 3);
        let instances: Vec<TraceInstance> = bytemuck::pod_collect_to_vec(&built.instances);
        assert_eq!(instances.len(), 2);
        for (instance, (x, object)) in instances.iter().zip([(-5.0, 8), (5.0, 3)]) {
            assert_eq!(instance.first_object, object);
            assert_eq!(instance.object_to_world[0], [1.0, 0.0, 0.0, x]);
            assert_eq!(instance.world_to_object[0], [1.0, 0.0, 0.0, -x]);
            assert_eq!((instance.nodes, instance.triangles), (7, 9));
        }
    }

    #[test]
    fn a_scene_without_places_is_empty() {
        assert_eq!(build_top_level(&[]), ffi::TopLevel::default());
    }
}
