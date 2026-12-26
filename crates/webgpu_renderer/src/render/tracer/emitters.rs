//! Which triangles of the traced scene glow, and how much light each sends: what `emitters.slang` draws them by.

use glam::{Vec2, Vec3, Vec4};
use kataglyphis_assets::emitter_table::TriangleEmitters;
use kataglyphis_assets::glowing::{self, doubled, mean_texel, strongest, Emitter, MAX_EMITTERS};

use super::geometry::{unpack_vertex, TRIANGLE_MATERIAL};
use super::layers::{srgb_table, LayerArray};
use super::material::{flags, GpuMaterial, NO_LAYER};
use super::query::nearest_texel;
use super::scene::TraceScene;

const EMISSIVE_SLOT: usize = 3;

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
    strongest(found, scene.meshes.len(), most)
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
        let lying = doubled(triangles, found.iter().map(|found| found.1), |triangle| {
            ((), corners(scene, scene.triangles[triangle as usize]))
        });
        found.retain(|(_, triangle, _)| !lying.contains(triangle));
    }
    found
}

/// What the triangle sends out, by the mean of its texels, times its area in its mesh's space.
fn triangle_light(scene: &TraceScene, tri: [u32; 4], material: &GpuMaterial) -> f32 {
    let mut sent = emission(material);
    if material.layer(EMISSIVE_SLOT) != NO_LAYER {
        let uv = [0, 1, 2].map(|k| {
            let corner = unpack_vertex(&scene.vertices[tri[k] as usize]);
            let uv = material.slot_uv(EMISSIVE_SLOT, corner.uv0.to_array(), corner.uv1.to_array());
            Vec2::from_array(uv)
        });
        sent *= mean_layer_texel(&scene.srgb, material, uv);
    }
    glowing::triangle_light(corners(scene, tri).map(Vec3::from_array), sent)
}

fn corners(scene: &TraceScene, tri: [u32; 4]) -> [[f32; 3]; 3] {
    [0, 1, 2].map(|k| {
        let [x, y, z, _] = scene.positions[tri[k] as usize];
        [x, y, z]
    })
}

/// The emissive texels' mean over the triangle `uv`.
fn mean_layer_texel(array: &LayerArray, material: &GpuMaterial, uv: [Vec2; 3]) -> Vec3 {
    let linear = srgb_table();
    let size = Vec2::splat(array.size as f32);
    mean_texel(uv, size, array.mip_count(), |level, at| {
        let texel = nearest_texel(array, material, (EMISSIVE_SLOT, level), at.to_array());
        let [r, g, b, _] = texel.unwrap_or([u8::MAX; 4]);
        Vec3::from_array([r, g, b].map(|c| linear[usize::from(c)]))
    })
}
