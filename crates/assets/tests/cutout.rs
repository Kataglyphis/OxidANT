//! A cut-out texture's mips, as both renderers get them: each level lets as much through the cut as the base does.

use std::path::Path;

use kataglyphis_assets::flat::{load_flat, FlatModel, FlatTexture};
use kataglyphis_assets::levels::box_filtered_chain;
use kataglyphis_assets::obj::load_obj_flat;
use kataglyphis_assets::LoadOptions;

const SIDE: u32 = 64;

/// Round leaves two to four texels in radius at fixed places, their alpha in the channels `texel` puts it in.
fn leaves(texel: impl Fn(u8) -> [u8; 4]) -> Vec<u8> {
    let covered = |x: u32, y: u32| {
        let place = |t: u32| (t as f32 + 0.5) / SIDE as f32;
        let apart = |a: f32, b: f32| (a - b).abs().min(1.0 - (a - b).abs());
        (0..24u8).any(|i| {
            let at = |step: f32| (f32::from(i) * step).fract();
            let (along, down) = (
                apart(place(x), at(0.618_034)),
                apart(place(y), at(0.414_214)),
            );
            along.hypot(down) < 0.03 * (1.0 + at(0.732_051))
        })
    };
    (0..SIDE * SIDE)
        .flat_map(|i| {
            texel(if covered(i % SIDE, i / SIDE) {
                255
            } else {
                0
            })
        })
        .collect()
}

fn write_png(path: &Path, texels: &[u8]) {
    image::save_buffer(path, texels, SIDE, SIDE, image::ColorType::Rgba8).unwrap();
}

/// The share of level `level` a filtered lookup of the byte `channel` finds at or above `threshold`, two samples a texel.
fn passing(texture: &FlatTexture, level: usize, channel: usize, threshold: u8) -> f64 {
    let (width, height, texels) = texture.chain.levels().nth(level).unwrap();
    let byte = |x: u32, y: u32| {
        let texel = (y % height * width + x % width) as usize;
        u32::from(texels[4 * texel + channel])
    };
    let sample = |i: u32| {
        let (x, y) = (i % (2 * width), i / (2 * width));
        let ends = |t: u32| (t / 2, t.div_ceil(2));
        let ((left, right), (top, bottom)) = (ends(x), ends(y));
        byte(left, top) + byte(right, top) + byte(left, bottom) + byte(right, bottom)
    };
    let samples = 4 * width * height;
    let passing = (0..samples).filter(|&i| sample(i) >= 4 * u32::from(threshold));
    passing.count() as f64 / f64::from(samples)
}

/// One triangle a material, all of `materials` on `leaf.png`.
fn load_leaves(dir: &Path, materials: &str, count: usize) -> FlatModel {
    write_png(&dir.join("leaf.png"), &leaves(|a| [30, 160, 20, a]));
    let floats: [f32; 15] = [
        0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0,
    ];
    let bytes: Vec<u8> = floats.iter().flat_map(|f| f.to_le_bytes()).collect();
    std::fs::write(dir.join("leaf.bin"), bytes).unwrap();
    let primitives: Vec<String> = (0..count)
        .map(|i| format!(r#"{{"attributes":{{"POSITION":0,"TEXCOORD_0":1}},"material":{i}}}"#))
        .collect();
    let json = format!(
        r#"{{"asset":{{"version":"2.0"}},"scene":0,"scenes":[{{"nodes":[0]}}],"nodes":[{{"mesh":0}}],
        "meshes":[{{"primitives":[{}]}}],"materials":[{materials}],
        "textures":[{{"source":0}}],"images":[{{"uri":"leaf.png"}}],
        "accessors":[{{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3","min":[0,0,0],"max":[1,1,0]}},
                     {{"bufferView":1,"componentType":5126,"count":3,"type":"VEC2"}}],
        "bufferViews":[{{"buffer":0,"byteLength":36}},{{"buffer":0,"byteOffset":36,"byteLength":24}}],
        "buffers":[{{"byteLength":60,"uri":"leaf.bin"}}]}}"#,
        primitives.join(",")
    );
    let path = dir.join("leaf.gltf");
    std::fs::write(&path, json).unwrap();
    load_flat(path, &LoadOptions::default()).unwrap()
}

#[test]
fn a_mask_material_gets_levels_of_the_base_s_coverage_and_the_others_the_plain_ones() {
    let dir = tempfile::tempdir().unwrap();
    let material = |factor: f32, rest: &str| {
        format!(
            r#"{{"pbrMetallicRoughness":{{"baseColorTexture":{{"index":0}},"baseColorFactor":[1,1,1,{factor}]}}{rest}}}"#
        )
    };
    let materials = [
        material(1.0, ""),
        material(1.0, r#","alphaMode":"MASK""#),
        material(0.5, r#","alphaMode":"MASK","alphaCutoff":0.25"#),
        material(1.0, r#","alphaMode":"BLEND""#),
        material(1.0, r#","alphaMode":"MASK","alphaCutoff":0.2"#),
    ];
    let model = load_leaves(dir.path(), &materials.join(","), materials.len());
    let slots: Vec<i32> = model.materials.iter().map(|m| m.base_texture).collect();
    // The second and third materials cut at the same byte, so they share the levels made for it.
    assert_eq!(slots, [0, 1, 1, 0, 2, -1]);
    let plain = box_filtered_chain(leaves(|a| [30, 160, 20, a]), SIDE, SIDE, true);
    assert_eq!(model.textures[0].chain, plain);
    for (texture, threshold) in [(1, 128), (2, 51)] {
        let cover = |texture: usize, level| passing(&model.textures[texture], level, 3, threshold);
        let base = cover(texture, 0);
        for level in 1..4 {
            let (thin, kept) = (cover(0, level), cover(texture, level));
            println!("cut {threshold}, level {level}: {kept:.3} of {base:.3}, plain {thin:.3}");
            assert!((kept - base).abs() < 0.03, "{kept} of {base}");
        }
        // A high cut thins the plain levels out and a low one swells them.
        assert!((cover(0, 3) - base).abs() > 0.1, "cut {threshold}");
    }
}

#[test]
fn an_obj_s_mask_keeps_its_coverage_in_red() {
    let dir = tempfile::tempdir().unwrap();
    write_png(&dir.path().join("mask.png"), &leaves(|a| [a, a, a, 255]));
    std::fs::write(
        dir.path().join("tuft.mtl"),
        "newmtl tuft\nKd 1 1 1\nmap_Kd mask.png\nmap_d mask.png\n",
    )
    .unwrap();
    let obj = dir.path().join("tuft.obj");
    std::fs::write(
        &obj,
        "mtllib tuft.mtl\nv 0 0 0\nv 1 0 0\nv 0 1 0\nvt 0 0\nvt 1 0\nvt 0 1\nusemtl tuft\nf 1/1 2/2 3/3\n",
    )
    .unwrap();
    let model = load_obj_flat(&obj, &LoadOptions::default()).unwrap();
    let mask = &model.textures[model.materials[0].alpha_texture as usize];
    let colour = &model.textures[model.materials[0].base_texture as usize];
    let base = passing(mask, 0, 0, 128);
    for level in 1..4 {
        let kept = passing(mask, level, 0, 128);
        assert!((kept - base).abs() < 0.03, "{level}: {kept} of {base}");
    }
    let plain = box_filtered_chain(leaves(|a| [a, a, a, 255]), SIDE, SIDE, true);
    assert_eq!(colour.chain, plain, "the colour of the same file stays");
}
