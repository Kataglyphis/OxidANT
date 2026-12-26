//! Which triangles glow and how much light each sends, what [`emitter_table`](crate::emitter_table) draws them by: the
//! rules both renderers share, and a [`FlatModel`]'s own triangles by them. A wrong estimate costs noise, never light.

use std::collections::{HashMap, HashSet};
use std::hash::Hash;

use glam::{Vec2, Vec3};

use crate::emitter_table::TriangleEmitters;
use crate::flat::{FlatMaterial, FlatModel, FlatRange};
use crate::levels::{srgb_to_linear, ChainFormat};
use crate::scene::CpuWrap;

/// The strongest triangles get a cell, 4 MiB of them at most; bounces alone find the light of the rest.
pub const MAX_EMITTERS: usize = 1 << 18;
/// Rec. 709, as `luminance` in the shaders.
const LUMINANCE: Vec3 = Vec3::new(0.2126, 0.7152, 0.0722);
/// A triangle's texels are read this many times along each edge, at the level where so many steps cross it.
const STEPS: u32 = 4;
/// `FlatMaterial::uv1_slot_mask`'s bit of the emissive slot.
const EMISSIVE_UV1: u32 = 1 << 3;

/// A glowing triangle: its mesh, its index and its light.
pub type Emitter = (u32, u32, f32);

/// What a triangle sends out, by its mean emission, times its area.
pub fn triangle_light([a, b, c]: [Vec3; 3], emission: Vec3) -> f32 {
    emission.dot(LUMINANCE) * (0.5 * (b - a).cross(c - a).length())
}

/// The mean over the triangle `uv` of a picture of `size` texels: `read` gives one of the level a few of whose texels
/// the triangle covers.
pub fn mean_texel(
    uv: [Vec2; 3],
    size: Vec2,
    level_count: u32,
    read: impl Fn(u32, Vec2) -> Vec3,
) -> Vec3 {
    let extent = uv[0].max(uv[1]).max(uv[2]) - uv[0].min(uv[1]).min(uv[2]);
    let texels = (extent * size).max_element() / STEPS as f32;
    let level = (texels.max(1.0).log2().ceil() as u32).min(level_count.saturating_sub(1));
    let mut sum = Vec3::ZERO;
    for row in 0..STEPS {
        // Row by row: the small triangles that stand like the whole one, then those between them.
        for (count, third) in [(STEPS - row, 1.0 / 3.0), (STEPS - 1 - row, 2.0 / 3.0)] {
            for column in 0..count {
                let at = Vec2::new(column as f32 + third, row as f32 + third) / STEPS as f32;
                let place = uv[0] + (uv[1] - uv[0]) * at.x + (uv[2] - uv[0]) * at.y;
                sum += read(level, place);
            }
        }
    }
    sum / (STEPS * STEPS) as f32
}

/// The `emitters` another one of `all` lies on corner by corner in the same space, such as a lamp's back side: which of
/// the two a ray meets is a matter of rounding, so a draw could not tell whether it sees the one it drew.
pub fn doubled<T: Copy + Eq + Hash, S: Eq + Hash>(
    all: impl Iterator<Item = T>,
    emitters: impl Iterator<Item = T> + Clone,
    space_and_corners: impl Fn(T) -> (S, [[f32; 3]; 3]),
) -> HashSet<T> {
    let place = |triangle: T| {
        let (space, corners) = space_and_corners(triangle);
        // Adding zero makes -0 and 0 one place.
        let mut corners = corners.map(|c| c.map(|x| (x + 0.0).to_bits()));
        corners.sort_unstable();
        (space, corners)
    };
    let mut lying: HashMap<_, u32> = emitters.clone().map(|t| (place(t), 0)).collect();
    for triangle in all {
        if let Some(count) = lying.get_mut(&place(triangle)) {
            *count += 1;
        }
    }
    emitters
        .filter(|&triangle| lying[&place(triangle)] > 1)
        .collect()
}

/// The cells of the `most` strongest of `found` in a scene of `meshes` meshes.
pub fn strongest(mut found: Vec<Emitter>, meshes: usize, most: usize) -> TriangleEmitters {
    if found.len() > most {
        found.select_nth_unstable_by(most, |a, b| b.2.total_cmp(&a.2));
        found.truncate(most);
    }
    found.sort_unstable_by_key(|&(mesh, triangle, _)| (mesh, triangle));
    let mut lists = vec![Vec::new(); meshes];
    for (mesh, triangle, light) in found {
        lists[mesh as usize].push((triangle, light));
    }
    TriangleEmitters::new(&lists)
}

/// The cells of `model`'s glowing triangles: a mesh is one of its ranges, a triangle counted from the range's first. The
/// light of a range that is drawn in places is the one it sends in its own space.
pub fn of_flat(model: &FlatModel) -> TriangleEmitters {
    strongest(flat_emitters(model), model.ranges.len(), MAX_EMITTERS)
}

/// A triangle of a flat model: its range and its place in there.
type FlatTriangle = (u32, u32);

fn flat_emitters(model: &FlatModel) -> Vec<Emitter> {
    let glowing: Vec<Option<Glow>> = model.materials.iter().map(|m| Glow::of(model, m)).collect();
    if glowing.iter().all(Option::is_none) {
        return Vec::new();
    }
    let ranges = || (0u32..).zip(&model.ranges);
    let mut found = Vec::new();
    for (index, range) in ranges() {
        for (triangle, &material) in
            (0u32..).zip(&model.material_index[range.tri_start..][..range.tri_count])
        {
            let Some(Some(glow)) = glowing.get(material as usize) else {
                continue;
            };
            let light = glow.light(model, corner_indices(model, range, triangle));
            if light > 0.0 && light.is_finite() {
                found.push((index, triangle, light));
            }
        }
    }
    if found.is_empty() {
        return found;
    }
    // What is drawn once shares the model's space, and the ranges of a shared mesh share theirs.
    let place = |(range, triangle): FlatTriangle| {
        let range = &model.ranges[range as usize];
        let space = (range.instance_count > 0).then_some(range.first_instance);
        let corners = corner_indices(model, range, triangle);
        (space, corners.map(|index| model.vertices[index].position))
    };
    let all =
        ranges().flat_map(|(index, range)| (0..range.tri_count as u32).map(move |t| (index, t)));
    let emitters = found.iter().map(|&(range, triangle, _)| (range, triangle));
    let lying = doubled(all, emitters, place);
    found.retain(|&(range, triangle, _)| !lying.contains(&(range, triangle)));
    found
}

fn corner_indices(model: &FlatModel, range: &FlatRange, triangle: u32) -> [usize; 3] {
    let first = range.index_start + 3 * triangle as usize;
    [0, 1, 2].map(|k| model.indices[first + k] as usize)
}

/// A material that sends light, with its picture's levels where their texels can be read.
struct Glow<'a> {
    material: &'a FlatMaterial,
    levels: Vec<(u32, u32, &'a [[u8; 4]])>,
    srgb: bool,
    wrap: [CpuWrap; 2],
}

impl<'a> Glow<'a> {
    /// `None` for a material that sends none: an unlit one shows its colour, as `trace_path` ends there.
    fn of(model: &'a FlatModel, material: &'a FlatMaterial) -> Option<Self> {
        if material.unlit || !Vec3::from(material.emission).cmpgt(Vec3::ZERO).any() {
            return None;
        }
        let texture = usize::try_from(material.emissive_texture).ok();
        let texture = texture.and_then(|index| model.textures.get(index));
        let sampler = texture.map(|texture| texture.sampler).unwrap_or_default();
        // The texels of a block format count as white: the draws then follow the factor and the area alone.
        let levels = texture
            .filter(|texture| texture.chain.format == ChainFormat::Rgba8)
            .map(|texture| {
                let levels = texture.chain.levels();
                levels
                    .map(|(w, h, bytes)| (w, h, bytes.as_chunks::<4>().0))
                    .collect()
            });
        Some(Self {
            material,
            levels: levels.unwrap_or_default(),
            srgb: texture.is_some_and(|texture| texture.srgb),
            wrap: [sampler.wrap_u, sampler.wrap_v],
        })
    }

    fn light(&self, model: &FlatModel, corners: [usize; 3]) -> f32 {
        let corners = corners.map(|index| &model.vertices[index]);
        let mut emission = Vec3::from(self.material.emission);
        if let Some(&(width, height, _)) = self.levels.first() {
            let uv = corners.map(|vertex| {
                let second = self.material.uv1_slot_mask & EMISSIVE_UV1 != 0;
                let [u, v] = if second { vertex.uv1 } else { vertex.uv0 };
                let [across, down] = self.material.emissive_uv.map(Vec3::from);
                let uv = Vec3::new(u, v, 1.0);
                Vec2::new(across.dot(uv), down.dot(uv))
            });
            let size = Vec2::new(width as f32, height as f32);
            let count = self.levels.len() as u32;
            emission *= mean_texel(uv, size, count, |level, at| self.texel(level, at));
        }
        triangle_light(corners.map(|vertex| Vec3::from(vertex.position)), emission)
    }

    /// The nearest texel, linear.
    fn texel(&self, level: u32, at: Vec2) -> Vec3 {
        let (width, height, texels) = self.levels[level as usize];
        let x = texel_index(at.x, width, self.wrap[0]);
        let y = texel_index(at.y, height, self.wrap[1]);
        let [r, g, b, _] = texels[(y * width + x) as usize];
        Vec3::from_array([r, g, b].map(|byte| {
            if self.srgb {
                srgb_to_linear(byte)
            } else {
                f32::from(byte) / 255.0
            }
        }))
    }
}

fn texel_index(at: f32, side: u32, wrap: CpuWrap) -> u32 {
    let at = match wrap {
        CpuWrap::Repeat => at - at.floor(),
        CpuWrap::MirroredRepeat => 1.0 - ((at * 0.5).rem_euclid(1.0) * 2.0 - 1.0).abs(),
        CpuWrap::ClampToEdge => at.clamp(0.0, 1.0),
    };
    ((at * side as f32) as u32).min(side - 1)
}

#[cfg(test)]
mod tests {
    use glam::Mat4;

    use super::*;
    use crate::emitter_table::EmitterCell;
    use crate::flat::{load_flat, FlatTexture, FlatVertex};
    use crate::levels::{rgba8_chain, TextureChain};
    use crate::scene::{CompressedFormat, CpuSampler, CpuTexture};
    use crate::LoadOptions;

    /// A material that sends `emission` and reads no picture.
    fn glowing(emission: [f32; 3]) -> FlatMaterial {
        let cube = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/assets/cube.gltf");
        let model = load_flat(cube, &LoadOptions::default()).expect("the fixture loads");
        FlatMaterial {
            emission,
            ..model.materials[0].clone()
        }
    }

    /// One range a list: each a right triangle at a height, its legs that long, with that material.
    fn model(ranges: &[&[(f32, f32, u32)]], materials: Vec<FlatMaterial>) -> FlatModel {
        let mut model = FlatModel {
            materials,
            ..FlatModel::default()
        };
        for triangles in ranges {
            model.ranges.push(FlatRange {
                index_start: model.indices.len(),
                index_count: 3 * triangles.len(),
                tri_start: model.material_index.len(),
                tri_count: triangles.len(),
                ..FlatRange::default()
            });
            for &(z, leg, material) in *triangles {
                for [x, y] in [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]] {
                    model.indices.push(model.vertices.len() as u32);
                    model.vertices.push(FlatVertex {
                        position: [x * leg, y * leg, z],
                        uv0: [x, y],
                        uv1: [0.25 * x, 0.25 * y],
                        ..FlatVertex::default()
                    });
                }
                model.material_index.push(material);
            }
        }
        model
    }

    /// Each range's glowing triangles.
    fn drawn(emitters: &TriangleEmitters) -> Vec<Vec<u32>> {
        let items = |head: usize| {
            let count = emitters.cells[head].item as usize;
            let cells: &[EmitterCell] = &emitters.cells[head + 1..][..count];
            cells.iter().map(|cell| cell.item).collect()
        };
        let meshes = emitters.meshes.iter();
        meshes
            .map(|mesh| {
                if mesh.light > 0.0 {
                    items(mesh.head as usize)
                } else {
                    Vec::new()
                }
            })
            .collect()
    }

    fn near(found: f32, expected: f32) {
        assert!(
            (found - expected).abs() < 1e-4 * expected.abs().max(1.0),
            "{found}, not {expected}"
        );
    }

    #[test]
    fn a_ranges_glowing_triangles_count_from_its_first_and_send_light_by_their_area() {
        let unlit = FlatMaterial {
            unlit: true,
            ..glowing([1.0; 3])
        };
        let materials = vec![
            glowing([0.0; 3]),
            glowing([1.0; 3]),
            unlit,
            glowing([0.0, 2.0, 0.0]),
        ];
        let model = model(
            &[
                &[(0.0, 1.0, 0), (1.0, 1.0, 2)],
                &[(2.0, 1.0, 0), (3.0, 2.0, 1), (4.0, 0.0, 1), (5.0, 1.0, 3)],
            ],
            materials,
        );
        let emitters = of_flat(&model);
        assert_eq!(drawn(&emitters), [vec![], vec![1, 3]]);
        near(emitters.meshes[1].light, 2.0 + 0.7152);
        near(emitters.cells[1].chance, 2.0 / 2.7152);
    }

    #[test]
    fn a_model_without_a_glowing_material_has_no_cell() {
        let dark = model(&[&[(0.0, 1.0, 0), (1.0, 1.0, 9)]], vec![glowing([0.0; 3])]);
        assert!(of_flat(&dark).cells.is_empty());
        let unused = model(
            &[&[(0.0, 1.0, 0)]],
            vec![glowing([0.0; 3]), glowing([1.0; 3])],
        );
        assert!(of_flat(&unused).cells.is_empty());
        assert!(of_flat(&FlatModel::default()).cells.is_empty());
    }

    #[test]
    fn what_lies_on_another_range_of_its_space_is_left_to_the_bounces() {
        let lamp: &[(f32, f32, u32)] = &[(0.0, 1.0, 1), (1.0, 1.0, 1)];
        let mut model = model(
            &[lamp, &[(-0.0, 1.0, 0)]],
            vec![glowing([0.0; 3]), glowing([1.0; 3])],
        );
        // Wound the other way, as a back side is.
        model.indices[6..9].reverse();
        assert_eq!(drawn(&of_flat(&model)), [vec![1], vec![]]);
        model.instances = vec![Mat4::IDENTITY];
        model.ranges[1].instance_count = 1;
        assert_eq!(
            drawn(&of_flat(&model)),
            [vec![0, 1], vec![]],
            "each in a space of its own"
        );
        model.ranges[0].instance_count = 1;
        assert_eq!(
            drawn(&of_flat(&model)),
            [vec![1], vec![]],
            "one shared mesh"
        );
    }

    /// Four texels a side, the left half white.
    fn half_white() -> FlatTexture {
        let texel = |x: u32| if x < 2 { [255; 4] } else { [0, 0, 0, 255] };
        let picture = CpuTexture {
            rgba8: (0..16).flat_map(|at| texel(at % 4)).collect(),
            width: 4,
            height: 4,
            compressed: None,
        };
        FlatTexture {
            chain: rgba8_chain(picture, true).expect("a chain"),
            encoded: Vec::new(),
            sampler: CpuSampler::default(),
            srgb: true,
        }
    }

    fn light_of(texture: FlatTexture, change: impl Fn(&mut FlatMaterial)) -> f32 {
        let mut material = glowing([2.0; 3]);
        material.emissive_texture = 0;
        change(&mut material);
        let mut model = model(&[&[(0.0, 1.0, 0)]], vec![material]);
        model.textures = vec![texture];
        of_flat(&model).meshes[0].light
    }

    #[test]
    fn a_picture_dims_a_triangle_by_the_mean_of_the_texels_it_covers() {
        // Of the sixteen small triangles, those in the columns left of the middle: twelve.
        near(light_of(half_white(), |_| ()), 0.75);
        near(
            light_of(half_white(), |m| m.uv1_slot_mask = EMISSIVE_UV1),
            1.0,
        );
        let moved = |by: f32| {
            move |m: &mut FlatMaterial| m.emissive_uv = [[0.25, 0.0, by], [0.0, 0.25, 0.0]]
        };
        assert_eq!(light_of(half_white(), moved(0.5)), 0.0, "the dark half");
        near(light_of(half_white(), moved(1.0)), 1.0);
        let wrapped = |wrap_u: CpuWrap| {
            let mut texture = half_white();
            texture.sampler.wrap_u = wrap_u;
            light_of(texture, moved(1.0))
        };
        assert_eq!(wrapped(CpuWrap::ClampToEdge), 0.0);
        assert_eq!(wrapped(CpuWrap::MirroredRepeat), 0.0);
    }

    #[test]
    fn texels_are_read_in_their_colour_space_and_at_the_level_the_triangle_covers() {
        let grey = |srgb: bool| FlatTexture {
            chain: TextureChain {
                width: 1,
                height: 1,
                level_count: 1,
                bytes: vec![128, 128, 128, 255],
                ..TextureChain::default()
            },
            srgb,
            ..half_white()
        };
        near(light_of(grey(false), |_| ()), 128.0 / 255.0);
        near(light_of(grey(true), |_| ()), 0.215_861);
        let levels = |uv: f32| {
            let read = |level: u32, _: Vec2| Vec3::splat(level as f32);
            mean_texel(
                [Vec2::ZERO, Vec2::X * uv, Vec2::Y * uv],
                Vec2::splat(64.0),
                7,
                read,
            )
            .x
        };
        assert_eq!([0.01, 0.25, 1.0, 100.0].map(levels), [0.0, 2.0, 4.0, 6.0]);
    }

    #[test]
    fn a_picture_that_cannot_be_read_counts_as_white() {
        let mut blocks = half_white();
        blocks.chain.format = ChainFormat::Blocks(CompressedFormat::Bc7RgbaUnorm);
        near(light_of(blocks, |_| ()), 1.0);
        let mut encoded = half_white();
        encoded.chain = TextureChain::default();
        near(light_of(encoded, |_| ()), 1.0);
        near(light_of(half_white(), |m| m.emissive_texture = 7), 1.0);
    }

    #[test]
    fn past_the_most_cells_the_strongest_keep_theirs_in_order() {
        let found = vec![(0, 0, 1.0), (0, 5, 7.0), (1, 1, 3.0), (1, 2, 5.0)];
        assert_eq!(drawn(&strongest(found.clone(), 2, 2)), [vec![5], vec![2]]);
        assert_eq!(drawn(&strongest(found, 2, 4)), [vec![0, 5], vec![1, 2]]);
    }
}
