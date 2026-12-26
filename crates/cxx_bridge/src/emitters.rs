//! The glowing meshes where they stand, which the engine's path tracer draws light from, in the C++ namespace
//! `kataglyphis::oxidant::emitters`: `kataglyphis_assets::emitter_table::emitter_places` over the engine's models. Their
//! triangles' cells come with each parse, `gltf::GltfModel::emitter_cells`.

use glam::Mat4;
use kataglyphis_assets::emitter_table::{emitter_places, MeshEmitters, PlacedMesh};

use crate::{guarded, nothing};

#[cxx::bridge(namespace = "kataglyphis::oxidant::emitters")]
pub mod ffi {
    /// One place of a glowing mesh.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct Placed {
        /// Column-major.
        world: [f32; 16],
        /// `gltf::RangeEmitters::head`, past the cells of the models before it.
        head: u32,
        light: f32,
        /// The scene's object that the mesh is, and the instance that a ray meets it as.
        object: u32,
        place: u32,
    }

    extern "Rust" {
        /// `scene_emitters.slang`'s `EmitterPlace` for each of `places`, 128 bytes; empty when none of them can be drawn.
        fn place_emitters(places: &[Placed]) -> Vec<u8>;
    }
}

pub fn place_emitters(places: &[ffi::Placed]) -> Vec<u8> {
    guarded(
        || {
            let places: Vec<PlacedMesh> = places.iter().map(placed).collect();
            bytemuck::cast_slice(&emitter_places(&places)).to_vec()
        },
        nothing,
    )
}

fn placed(place: &ffi::Placed) -> PlacedMesh {
    PlacedMesh {
        mesh: MeshEmitters {
            head: place.head,
            light: place.light,
        },
        world: Mat4::from_cols_array(&place.world),
        object: place.object,
        place: place.place,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kataglyphis_assets::emitter_table::EmitterPlace;

    #[test]
    fn each_place_crosses_as_one_record_with_its_share_of_the_light() {
        let at = |x: f32, light: f32| ffi::Placed {
            world: Mat4::from_translation(glam::Vec3::new(x, 0.0, 0.0)).to_cols_array(),
            head: 7,
            light,
            object: 3,
            place: x as u32,
        };
        // Bytes without an alignment, so they are read out.
        let bytes = place_emitters(&[at(1.0, 3.0), at(2.0, 1.0)]);
        let records: Vec<EmitterPlace> = bytemuck::pod_collect_to_vec(&bytes);
        assert_eq!(records.len(), 2);
        for (record, (x, share)) in records.iter().zip([(1.0, 0.75), (2.0, 0.25)]) {
            assert_eq!(f32::from_bits(record.cell[2]), share);
            assert_eq!(record.cell[3], 7);
            assert_eq!(record.object_to_world[0], [1.0, 0.0, 0.0, x]);
            assert_eq!((record.object, record.place), (3, x as u32));
        }
        assert!(place_emitters(&[at(1.0, 0.0)]).is_empty());
        assert!(place_emitters(&[]).is_empty());
    }
}
