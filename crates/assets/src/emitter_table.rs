//! The tables the path tracers draw glowing triangles by, `emitters.slang`'s cells: an [`alias_table`] picks an instance by
//! its light and a second one a triangle of its mesh. The triangles' cells last as long as the meshes; a moved instance
//! only changes the first table, whose light grows with the instance's area.

use std::collections::HashMap;

use glam::{Mat3, Mat4};

use crate::alias_table::alias_table;
use crate::bvh::into_object;

/// `emitters.slang`'s `EmitterCell`; the default is the cell of an instance that does not glow.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EmitterCell {
    /// The chance to keep a draw that lands here.
    pub keep: f32,
    /// The cell that gets it otherwise.
    pub other: u32,
    /// How often all draws together end here.
    pub chance: f32,
    /// A triangle, an instance's head among the triangles' cells, or a head's count of the cells behind it.
    pub item: u32,
}

impl EmitterCell {
    /// The cell as a buffer's four words.
    pub fn words(self) -> [u32; 4] {
        [
            self.keep.to_bits(),
            self.other,
            self.chance.to_bits(),
            self.item,
        ]
    }
}

/// A mesh's part of [`TriangleEmitters::cells`], and the light its triangles send together; no light, no cells.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MeshEmitters {
    pub head: u32,
    pub light: f32,
}

/// Every glowing mesh's cells: a head, then its triangles in ascending order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TriangleEmitters {
    pub cells: Vec<EmitterCell>,
    pub meshes: Vec<MeshEmitters>,
}

impl TriangleEmitters {
    /// `meshes[m]` lists mesh `m`'s glowing triangles, ascending, each with its light: what it sends out times its area.
    pub fn new(meshes: &[Vec<(u32, f32)>]) -> Self {
        let mut all = Self::default();
        for triangles in meshes {
            debug_assert!(triangles.is_sorted_by(|a, b| a.0 < b.0));
            let lights: Vec<f32> = triangles.iter().map(|&(_, light)| light).collect();
            let cells = table(&lights, |index| triangles[index].0);
            all.meshes.push(MeshEmitters {
                head: all.cells.len() as u32,
                light: if cells.is_empty() {
                    0.0
                } else {
                    lights.iter().filter(|light| light.is_finite()).sum()
                },
            });
            if !cells.is_empty() {
                all.cells.push(EmitterCell {
                    item: cells.len() as u32,
                    ..EmitterCell::default()
                });
                all.cells.extend(cells);
            }
        }
        all
    }

    /// [`instance_cells`] of instances given by their mesh.
    pub fn instances(&self, instances: &[(u32, Mat4)]) -> Vec<EmitterCell> {
        let mesh_of = |mesh: u32| self.meshes.get(mesh as usize).copied().unwrap_or_default();
        let instances = instances
            .iter()
            .map(|&(mesh, world)| (mesh_of(mesh), world));
        instance_cells(&instances.collect::<Vec<_>>())
    }
}

/// A cell for each of `instances`, given by its mesh and its transform; empty when none of them glows. Those that lie on
/// each other are left to the bounces, since a draw could not tell which of them it sees.
pub fn instance_cells(instances: &[(MeshEmitters, Mat4)]) -> Vec<EmitterCell> {
    let place =
        |(mesh, world): (MeshEmitters, Mat4)| (mesh.head, world.to_cols_array().map(f32::to_bits));
    let mut lying: HashMap<_, u32> = HashMap::new();
    for &instance in instances {
        if instance.0.light > 0.0 {
            *lying.entry(place(instance)).or_default() += 1;
        }
    }
    let lights: Vec<f32> = instances
        .iter()
        .map(|&instance| match lying.get(&place(instance)) {
            Some(1) => instance.0.light * area_scale(instance.1),
            _ => 0.0,
        })
        .collect();
    table(&lights, |index| instances[index].0.head)
}

/// A glowing mesh where it stands in the native engine's scene.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlacedMesh {
    pub mesh: MeshEmitters,
    pub world: Mat4,
    /// The mesh among the whole scene's.
    pub object: u32,
    /// The instance that a ray meets it as.
    pub place: u32,
}

/// `scene_emitters.slang`'s `EmitterPlace`: an instance's cell and all that a draw reads of the instance.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct EmitterPlace {
    /// [`EmitterCell::words`].
    pub cell: [u32; 4],
    /// Rows, as the inverse's are.
    pub object_to_world: [[f32; 4]; 3],
    pub world_to_object: [[f32; 4]; 3],
    pub object: u32,
    pub place: u32,
    pub unused: [u32; 2],
}

/// [`instance_cells`] with their instances, in the order of `places`; empty when none of them glows.
pub fn emitter_places(places: &[PlacedMesh]) -> Vec<EmitterPlace> {
    let instances: Vec<_> = places
        .iter()
        .map(|placed| (placed.mesh, placed.world))
        .collect();
    let rows = |m: Mat4| [0, 1, 2].map(|row| m.row(row).to_array());
    let cells = instance_cells(&instances).into_iter().zip(places);
    cells
        .map(|(cell, placed)| EmitterPlace {
            cell: cell.words(),
            object_to_world: rows(placed.world),
            world_to_object: rows(into_object(placed.world)),
            object: placed.object,
            place: placed.place,
            unused: [0; 2],
        })
        .collect()
}

fn table(lights: &[f32], item: impl Fn(usize) -> u32) -> Vec<EmitterCell> {
    let even = 1.0 / lights.len().max(1) as f32;
    alias_table(lights)
        .into_iter()
        .enumerate()
        .map(|(index, slot)| EmitterCell {
            keep: slot.keep,
            other: slot.alias,
            chance: slot.share * even,
            item: item(index),
        })
        .collect()
}

/// How much `world` stretches an area, over all the ways it can face (the root of the mean square).
fn area_scale(world: Mat4) -> f32 {
    let Mat3 {
        x_axis: x,
        y_axis: y,
        z_axis: z,
    } = Mat3::from_mat4(world);
    let squares = [x.cross(y), y.cross(z), z.cross(x)].map(|face| face.length_squared());
    (squares.iter().sum::<f32>() / 3.0).sqrt()
}

#[cfg(test)]
mod tests {
    use glam::Vec3;

    use super::*;

    /// How often each item is drawn from `cells`, as `draw_emitter` draws.
    fn drawn(cells: &[EmitterCell]) -> Vec<(u32, f32)> {
        let mut drawn: Vec<(u32, f32)> = cells.iter().map(|cell| (cell.item, 0.0)).collect();
        let even = 1.0 / cells.len() as f32;
        for (index, cell) in cells.iter().enumerate() {
            drawn[index].1 += cell.keep * even;
            drawn[cell.other as usize].1 += (1.0 - cell.keep) * even;
        }
        drawn
    }

    fn assert_draws(cells: &[EmitterCell], expected: &[(u32, f32)]) {
        let found = drawn(cells);
        assert_eq!(found.len(), expected.len(), "{found:?}");
        for (cell, (found, expected)) in cells.iter().zip(found.iter().zip(expected)) {
            assert_eq!(found.0, expected.0);
            assert!(
                (found.1 - expected.1).abs() < 1e-6,
                "{found:?}, not {expected:?}"
            );
            assert!(
                (cell.chance - expected.1).abs() < 1e-6,
                "{cell:?} is drawn {}",
                expected.1
            );
        }
    }

    fn lamps() -> TriangleEmitters {
        TriangleEmitters::new(&[
            vec![(3, 1.0), (4, 5.0), (9, 2.0)],
            Vec::new(),
            vec![(20, 4.0)],
        ])
    }

    #[test]
    fn a_meshs_triangles_are_drawn_by_their_light_behind_a_head_that_counts_them() {
        let lamps = lamps();
        assert_eq!(lamps.cells.len(), 6);
        assert_eq!((lamps.cells[0].item, lamps.cells[4].item), (3, 1));
        assert_draws(&lamps.cells[1..4], &[(3, 0.125), (4, 0.625), (9, 0.25)]);
        assert_draws(&lamps.cells[5..], &[(20, 1.0)]);
        let light = lamps.meshes.iter().map(|mesh| mesh.light);
        assert_eq!(light.collect::<Vec<_>>(), [8.0, 0.0, 4.0]);
        assert_eq!((lamps.meshes[0].head, lamps.meshes[2].head), (0, 4));
    }

    #[test]
    fn an_instance_is_drawn_by_its_meshs_light_and_its_size() {
        let twice = Mat4::from_scale(Vec3::splat(2.0));
        let moved = Mat4::from_rotation_translation(glam::Quat::from_rotation_x(0.7), Vec3::X);
        let hidden = Mat4::from_scale(Vec3::ZERO);
        let instances = [(2, twice), (1, twice), (0, moved), (0, hidden), (7, moved)];
        let cells = lamps().instances(&instances);
        assert_draws(
            &cells,
            &[(4, 2.0 / 3.0), (4, 0.0), (0, 1.0 / 3.0), (0, 0.0), (0, 0.0)],
        );
    }

    #[test]
    fn instances_that_lie_on_each_other_are_left_to_the_bounces() {
        let aside = Mat4::from_translation(Vec3::X);
        let here = Mat4::IDENTITY;
        let cells = lamps().instances(&[(2, here), (2, aside), (2, here), (0, here), (1, here)]);
        let third = 1.0 / 3.0;
        assert_draws(
            &cells,
            &[(4, 0.0), (4, third), (4, 0.0), (0, 2.0 * third), (4, 0.0)],
        );
        assert!(lamps().instances(&[(0, here), (0, here)]).is_empty());
    }

    #[test]
    fn nothing_that_glows_is_no_table() {
        let dark = TriangleEmitters::new(&[Vec::new(), vec![(1, 0.0), (2, f32::NAN)]]);
        assert!(dark.cells.is_empty());
        assert!(dark
            .instances(&[(0, Mat4::IDENTITY), (1, Mat4::IDENTITY)])
            .is_empty());
        assert!(lamps().instances(&[]).is_empty());
    }

    #[test]
    fn a_stretch_scales_an_area_by_the_mean_over_its_facings() {
        let flat = Mat4::from_scale(Vec3::new(3.0, 1.0, 0.0));
        assert!((area_scale(flat) - 3.0_f32.sqrt()).abs() < 1e-6);
        let mirrored = Mat4::from_scale(Vec3::new(-2.0, 2.0, 2.0));
        assert!((area_scale(mirrored) - 4.0).abs() < 1e-6);
    }

    #[test]
    fn a_place_holds_its_instances_cell_both_transforms_and_what_a_ray_meets_it_as() {
        let lamps = lamps();
        let placed = |mesh: usize, world: Mat4, object: u32| PlacedMesh {
            mesh: lamps.meshes[mesh],
            world,
            object,
            place: object + 10,
        };
        let aside =
            Mat4::from_translation(Vec3::new(3.0, 0.0, 0.0)) * Mat4::from_scale(Vec3::splat(2.0));
        let places = emitter_places(&[placed(2, aside, 5), placed(0, Mat4::IDENTITY, 6)]);
        let cells = lamps.instances(&[(2, aside), (0, Mat4::IDENTITY)]);
        assert_eq!(places.len(), 2);
        for (place, cell) in places.iter().zip(&cells) {
            assert_eq!(place.cell, cell.words());
        }
        assert_eq!(places[0].object_to_world[0], [2.0, 0.0, 0.0, 3.0]);
        assert_eq!(places[0].world_to_object[0], [0.5, 0.0, 0.0, -1.5]);
        assert_eq!((places[1].object, places[1].place), (6, 16));
        assert_eq!(size_of::<EmitterPlace>(), 128);
        assert!(emitter_places(&[placed(1, aside, 5)]).is_empty());
    }

    #[test]
    fn a_places_fields_lie_where_the_engines_shader_reads_them() {
        use std::mem::offset_of;
        let offsets = [
            offset_of!(EmitterPlace, cell),
            offset_of!(EmitterPlace, object_to_world),
            offset_of!(EmitterPlace, world_to_object),
            offset_of!(EmitterPlace, object),
            offset_of!(EmitterPlace, place),
            offset_of!(EmitterPlace, unused),
        ];
        assert_eq!(offsets, [0, 16, 64, 112, 116, 120]);
    }

    #[test]
    fn a_cells_words_are_the_records_the_shader_reads() {
        let cell = EmitterCell {
            keep: 0.5,
            other: 7,
            chance: 0.25,
            item: 9,
        };
        assert_eq!(cell.words(), [0.5_f32.to_bits(), 7, 0.25_f32.to_bits(), 9]);
    }
}
