//! An OBJ flattened for the C++ engine: the arrays `flat::load_flat` gives a glTF, one range per `usemtl` run, and each
//! texture's RGBA8 mip chain, decoded on every core.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use anyhow::Context as _;
use glam::Mat4;

use super::material::{self, finite_or};
use super::parse::{read_obj, ObjMaterial, ObjMesh};
use super::paths::texture_source;
use crate::coverage::AlphaCut;
use crate::edits::EditableScene;
use crate::flat::{
    append_primitive, flat_material, renumber_slots, FlatMaterial, FlatModel, FlatTexture,
    SlotRead, DECODE_BUDGET,
};
use crate::gltf_images::StoredImage;
use crate::gltf_loader::{finish_with_generated_tangents, Geometry, LoadOptions};
use crate::mesh_levels;
use crate::parallel::{self, Budget};
use crate::scene::{CpuMaterial, Vertex};

/// Loads the OBJ at `path` with its materials and textures into the engine's arrays; an error when nothing draws.
pub fn load_obj_flat(path: impl AsRef<Path>, options: &LoadOptions) -> anyhow::Result<FlatModel> {
    let path = path.as_ref();
    let mesh =
        read_obj(path).with_context(|| format!("Failed to load OBJ file: {}", path.display()))?;
    let mut slots = Slots {
        obj_path: path,
        keys: HashMap::new(),
        pending: Vec::new(),
    };
    let mut stated: Vec<CpuMaterial> = mesh.materials.iter().map(cpu_material).collect();
    let pairs = mesh.materials.iter().zip(&stated);
    let mut materials: Vec<FlatMaterial> = pairs
        .map(|(material, rules)| obj_flat_material(material, rules, &mut slots))
        .collect();
    // The neutral fallback every FlatModel ends with; no OBJ range uses it.
    materials.push(flat_material(&CpuMaterial::default(), [-1; 5]));
    stated.push(CpuMaterial::default());
    let budget = Budget::new(DECODE_BUDGET);
    let decoded = parallel::map(&slots.pending, |(file, stored, read)| {
        FlatTexture::from_stored(stored, *read, &file.display(), &budget, &options.blocks)
    });
    let textures = renumber_slots(&mut materials, decoded);
    let mut model = FlatModel {
        materials,
        textures,
        // OBJ has no copyright field: only the folder's attribution credits it.
        credit: crate::flat::scene_meta_credit(path, None),
        ..FlatModel::default()
    };
    append_groups(&mut model, &mesh, options);
    if options.level_chains {
        mesh_levels::build(&mut model);
    }
    model.editable = EditableScene::of_flat(&model, &stated, Vec::new());
    Ok(model)
}

/// One range per `usemtl` run, each with only the vertices its triangles use and tangents generated from UV0.
fn append_groups(model: &mut FlatModel, mesh: &ObjMesh, options: &LoadOptions) {
    let pool: Vec<Vertex> = (0..mesh.positions.len())
        .map(|i| Vertex {
            position: mesh.positions[i],
            normal: mesh.normals[i],
            uv: mesh.uvs[i],
            tangent: [0.0; 4],
            joints: [0.0; 4],
            weights: [0.0; 4],
            color: mesh.colors[i],
            // OBJ has one UV set; the engine's second one copies it, as a glTF without TEXCOORD_1 does.
            uv1: mesh.uvs[i],
        })
        .collect();
    let mut local = vec![u32::MAX; pool.len()];
    for &(first, count, material) in &mesh.submeshes {
        let indices = &mesh.indices[first as usize..(first + count) as usize];
        let mut geometry = Geometry {
            vertices: Vec::new(),
            indices: Vec::with_capacity(indices.len()),
            morph_targets: Vec::new(),
        };
        for &index in indices {
            let slot = &mut local[index as usize];
            if *slot == u32::MAX {
                *slot = geometry.vertices.len() as u32;
                geometry.vertices.push(pool[index as usize]);
            }
            geometry.indices.push(*slot);
        }
        for &index in indices {
            local[index as usize] = u32::MAX;
        }
        let geometry = finish_with_generated_tangents(geometry, options);
        append_primitive(model, &geometry, Mat4::IDENTITY, material as u32);
    }
}

/// One OBJ material by the rules the WebGPU renderer's glTF gets too, without its textures.
fn cpu_material(material: &ObjMaterial) -> CpuMaterial {
    CpuMaterial {
        name: material.name.as_str().into(),
        base_color: material::base_color(material),
        alpha_mode: material::alpha_mode(material),
        metallic_factor: material::metallic(material),
        roughness_factor: material::roughness(material),
        emissive_factor: material::emissive(material),
        normal_scale: finite_or(material.normal_scale, 1.0),
        ..CpuMaterial::default()
    }
}

/// The engine's material for one OBJ material, whose factors are `rules`'.
fn obj_flat_material(
    material: &ObjMaterial,
    rules: &CpuMaterial,
    slots: &mut Slots,
) -> FlatMaterial {
    let ids = [
        slots.slot(material.base_color_texture.as_deref(), true, None),
        -1,
        slots.slot(material.normal_texture.as_deref(), false, None),
        slots.slot(material.emissive_texture.as_deref(), true, None),
        -1,
    ];
    let cut = AlphaCut::of(rules.alpha_mode, rules.base_color[3]).map(AlphaCut::in_red);
    FlatMaterial {
        alpha_texture: slots.slot(material.alpha_texture.as_deref(), false, cut),
        ..flat_material(rules, ids)
    }
}

/// Dedups slots on the file and how it is read: two spellings of one file share a slot, sRGB and linear do not.
struct Slots<'a> {
    obj_path: &'a Path,
    keys: HashMap<(PathBuf, SlotRead), i32>,
    /// Each slot's file, its bytes and how it is read, decoded once every material has its slots.
    pending: Vec<(PathBuf, StoredImage, SlotRead)>,
}

impl Slots<'_> {
    /// -1, with one warning, for a file that cannot be read, so the material draws untextured.
    fn slot(&mut self, uri: Option<&str>, srgb: bool, cut: Option<AlphaCut>) -> i32 {
        let Some(uri) = uri else {
            return -1;
        };
        let read = SlotRead {
            srgb,
            cut,
            ..SlotRead::default()
        };
        // A file that cannot be found is keyed by its name, so it warns once.
        let file = texture_source(uri, self.obj_path).unwrap_or_else(|| PathBuf::from(uri));
        if let Some(&slot) = self.keys.get(&(file.clone(), read)) {
            return slot;
        }
        let encoded = match crate::files::read_regular_file(&file) {
            Ok(bytes) if !bytes.is_empty() => bytes,
            unreadable => {
                if let Some(error) = unreadable.err().filter(|_| file.is_absolute()) {
                    log::warn!(
                        "{}: {error:#}; the material draws without it",
                        file.display()
                    );
                }
                self.keys.insert((file, read), -1);
                return -1;
            }
        };
        let slot = self.pending.len() as i32;
        self.keys.insert((file.clone(), read), slot);
        let stored = StoredImage {
            bytes: encoded,
            mime_type: None,
            uri: Some(file.to_string_lossy().into_owned()),
        };
        self.pending.push((file, stored, read));
        slot
    }
}
