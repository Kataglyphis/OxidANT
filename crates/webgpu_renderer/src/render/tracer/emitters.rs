//! Which triangles of the traced scene glow, and how much light each sends: what `emitters.slang` draws them by.

use std::collections::{HashMap, HashSet};
use std::ops::Range;

use glam::{Vec2, Vec3, Vec4};
use kataglyphis_assets::emitter_table::TriangleEmitters;

use super::geometry::{unpack_vertex, TRIANGLE_MATERIAL};
use super::layers::{srgb_table, LayerArray};
use super::material::{flags, GpuMaterial, NO_LAYER};
use super::query::nearest_texel;
use super::scene::TraceScene;

/// The strongest triangles get a cell, 4 MiB of them at most; bounces alone find the light of the rest.
const MAX_EMITTERS: usize = 1 << 18;
const EMISSIVE_SLOT: usize = 3;
/// Rec. 709, as `luminance` in the shaders.
const LUMINANCE: Vec3 = Vec3::new(0.2126, 0.7152, 0.0722);
/// A triangle's texels are read this many times along each edge, at the level where so many steps cross it.
const STEPS: u32 = 4;

/// A glowing triangle: its mesh, its index in the scene and its light.
type Emitter = (u32, u32, f32);

/// The cells of every glowing triangle of `scene`, whose meshes and layers must be in place.
pub(super) fn gather(scene: &TraceScene) -> TriangleEmitters {
    gather_strongest(scene, MAX_EMITTERS)
}

pub(super) fn gather_strongest(scene: &TraceScene, most: usize) -> TriangleEmitters {
    let mut found: Vec<Emitter> = Vec::new();
    if scene.materials.iter().any(glows) {
        for mesh in 0..scene.meshes.len() as u32 {
            found.extend(mesh_emitters(scene, mesh));
        }
    }
    if found.len() > most {
        found.select_nth_unstable_by(most, |a, b| b.2.total_cmp(&a.2));
        found.truncate(most);
        found.sort_unstable_by_key(|&(_, triangle, _)| triangle);
    }
    let mut meshes = vec![Vec::new(); scene.meshes.len()];
    for (mesh, triangle, light) in found {
        meshes[mesh as usize].push((triangle, light));
    }
    TriangleEmitters::new(&meshes)
}

/// An unlit material shows its colour and sends no light, as `trace_path` ends there.
fn glows(material: &GpuMaterial) -> bool {
    emission(material).cmpgt(Vec3::ZERO).any() && material.flags & flags::UNLIT == 0
}

fn emission(material: &GpuMaterial) -> Vec3 {
    Vec4::from_array(material.emissive_cutoff).truncate()
}

fn mesh_emitters(scene: &TraceScene, mesh: u32) -> Vec<Emitter> {
    let info = &scene.meshes[mesh as usize];
    let triangles = info.first_triangle..info.first_triangle + info.triangle_count;
    let mut found = Vec::new();
    for triangle in triangles.clone() {
        let tri = scene.triangles[triangle as usize];
        let material = &scene.materials[(tri[3] & TRIANGLE_MATERIAL) as usize];
        if !glows(material) {
            continue;
        }
        let light = triangle_light(scene, tri, material);
        if light > 0.0 && light.is_finite() {
            found.push((mesh, triangle, light));
        }
    }
    if !found.is_empty() {
        let doubled = doubled(scene, triangles, &found);
        found.retain(|(_, triangle, _)| !doubled.contains(triangle));
    }
    found
}

/// What the triangle sends out, by the mean of its texels, times its area in its mesh's space.
fn triangle_light(scene: &TraceScene, tri: [u32; 4], material: &GpuMaterial) -> f32 {
    let [a, b, c] = corners(scene, tri).map(Vec3::from_array);
    let area = 0.5 * (b - a).cross(c - a).length();
    let mut sent = emission(material);
    if material.layer(EMISSIVE_SLOT) != NO_LAYER {
        let uv = [0, 1, 2].map(|k| {
            let corner = unpack_vertex(&scene.vertices[tri[k] as usize]);
            let uv = material.slot_uv(EMISSIVE_SLOT, corner.uv0.to_array(), corner.uv1.to_array());
            Vec2::from_array(uv)
        });
        sent *= mean_texel(&scene.srgb, material, uv);
    }
    sent.dot(LUMINANCE) * area
}

fn corners(scene: &TraceScene, tri: [u32; 4]) -> [[f32; 3]; 3] {
    [0, 1, 2].map(|k| {
        let [x, y, z, _] = scene.positions[tri[k] as usize];
        [x, y, z]
    })
}

/// The emissive texels' mean over the triangle `uv`, from the mip a few of whose texels it covers.
fn mean_texel(array: &LayerArray, material: &GpuMaterial, uv: [Vec2; 3]) -> Vec3 {
    let extent = uv[0].max(uv[1]).max(uv[2]) - uv[0].min(uv[1]).min(uv[2]);
    let texels = extent.max_element() * array.size as f32 / STEPS as f32;
    let level = (texels.max(1.0).log2().ceil() as u32).min(array.mip_count() - 1);
    let linear = srgb_table();
    let mut sum = Vec3::ZERO;
    for row in 0..STEPS {
        // Row by row: the small triangles that stand like the whole one, then those between them.
        for (count, third) in [(STEPS - row, 1.0 / 3.0), (STEPS - 1 - row, 2.0 / 3.0)] {
            for column in 0..count {
                let at = Vec2::new(column as f32 + third, row as f32 + third) / STEPS as f32;
                let place = uv[0] + (uv[1] - uv[0]) * at.x + (uv[2] - uv[0]) * at.y;
                let at = (EMISSIVE_SLOT, level);
                let [r, g, b, _] =
                    nearest_texel(array, material, at, place.to_array()).unwrap_or([u8::MAX; 4]);
                sum += Vec3::from_array([r, g, b].map(|c| linear[usize::from(c)]));
            }
        }
    }
    sum / (STEPS * STEPS) as f32
}

/// The emitters another triangle of the mesh lies on corner by corner, such as a lamp's back side: which of the two a ray
/// meets is a matter of rounding, so a draw could not tell whether it sees the one it drew.
fn doubled(scene: &TraceScene, triangles: Range<u32>, emitters: &[Emitter]) -> HashSet<u32> {
    let place = |triangle: u32| {
        // Adding zero makes -0 and 0 one place.
        let mut corners = corners(scene, scene.triangles[triangle as usize])
            .map(|c| c.map(|x| (x + 0.0).to_bits()));
        corners.sort_unstable();
        corners
    };
    let mut lying: HashMap<[[u32; 3]; 3], u32> =
        emitters.iter().map(|&(_, t, _)| (place(t), 0)).collect();
    for triangle in triangles {
        if let Some(count) = lying.get_mut(&place(triangle)) {
            *count += 1;
        }
    }
    emitters
        .iter()
        .map(|&(_, triangle, _)| triangle)
        .filter(|&triangle| lying[&place(triangle)] > 1)
        .collect()
}
