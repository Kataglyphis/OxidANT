//! The shared Slang modules' vector kernels on this device against `shaders/tests/vectors/`, the files
//! BeschleunigerBallett's C++ runner reads for the SPIR-V (docs/shaders.md#vector-kernels).

use std::collections::BTreeSet;

use kataglyphis_webgpu_renderer::GpuContext;
use serde_json::Value;
use wgpu::util::DeviceExt as _;

/// One shared module, embedded whole: the Windows arm64 lane runs this binary without the source tree.
struct Kernel {
    module: &'static str,
    vectors: &'static str,
    wgsl: &'static str,
    slang: &'static str,
}

const KERNELS: [Kernel; 52] = [
    Kernel {
        module: "brdf",
        vectors: include_str!("../../../shaders/tests/vectors/brdf.json"),
        wgsl: include_str!("shaders/brdf_test.wgsl"),
        slang: include_str!("../../../shaders/common/brdf.slang"),
    },
    Kernel {
        module: "noise",
        vectors: include_str!("../../../shaders/tests/vectors/noise.json"),
        wgsl: include_str!("shaders/noise_test.wgsl"),
        slang: include_str!("../../../shaders/common/noise.slang"),
    },
    Kernel {
        module: "path_estimator",
        vectors: include_str!("../../../shaders/tests/vectors/path_estimator.json"),
        wgsl: include_str!("shaders/path_estimator_test.wgsl"),
        slang: include_str!("../../../shaders/common/path_estimator.slang"),
    },
    Kernel {
        module: "hdr_safe",
        vectors: include_str!("../../../shaders/tests/vectors/hdr_safe.json"),
        wgsl: include_str!("shaders/hdr_safe_test.wgsl"),
        slang: include_str!("../../../shaders/common/hdr_safe.slang"),
    },
    Kernel {
        module: "aces",
        vectors: include_str!("../../../shaders/tests/vectors/aces.json"),
        wgsl: include_str!("shaders/aces_test.wgsl"),
        slang: include_str!("../../../shaders/common/aces.slang"),
    },
    Kernel {
        module: "fullscreen",
        vectors: include_str!("../../../shaders/tests/vectors/fullscreen.json"),
        wgsl: include_str!("shaders/fullscreen_test.wgsl"),
        slang: include_str!("../../../shaders/common/fullscreen.slang"),
    },
    Kernel {
        module: "camera_ray",
        vectors: include_str!("../../../shaders/tests/vectors/camera_ray.json"),
        wgsl: include_str!("shaders/camera_ray_test.wgsl"),
        slang: include_str!("../../../shaders/common/camera_ray.slang"),
    },
    Kernel {
        module: "ambient",
        vectors: include_str!("../../../shaders/tests/vectors/ambient.json"),
        wgsl: include_str!("shaders/ambient_test.wgsl"),
        slang: include_str!("../../../shaders/common/ambient.slang"),
    },
    Kernel {
        module: "gltf_material",
        vectors: include_str!("../../../shaders/tests/vectors/gltf_material.json"),
        wgsl: include_str!("shaders/gltf_material_test.wgsl"),
        slang: include_str!("../../../shaders/common/gltf_material.slang"),
    },
    Kernel {
        module: "cascade_visibility",
        vectors: include_str!("../../../shaders/tests/vectors/cascade_visibility.json"),
        wgsl: include_str!("shaders/cascade_visibility_test.wgsl"),
        slang: include_str!("../../../shaders/common/cascade_visibility.slang"),
    },
    Kernel {
        module: "punctual_shadow",
        vectors: include_str!("../../../shaders/tests/vectors/punctual_shadow.json"),
        wgsl: include_str!("shaders/punctual_shadow_test.wgsl"),
        slang: include_str!("../../../shaders/common/punctual_shadow.slang"),
    },
    Kernel {
        module: "surface_lighting",
        vectors: include_str!("../../../shaders/tests/vectors/surface_lighting.json"),
        wgsl: include_str!("shaders/surface_lighting_test.wgsl"),
        slang: include_str!("../../../shaders/common/surface_lighting.slang"),
    },
    Kernel {
        module: "gbuffer",
        vectors: include_str!("../../../shaders/tests/vectors/gbuffer.json"),
        wgsl: include_str!("shaders/gbuffer_test.wgsl"),
        slang: include_str!("../../../shaders/common/gbuffer.slang"),
    },
    Kernel {
        module: "cloud_upsample",
        vectors: include_str!("../../../shaders/tests/vectors/cloud_upsample.json"),
        wgsl: include_str!("shaders/cloud_upsample_test.wgsl"),
        slang: include_str!("../../../shaders/common/cloud_upsample.slang"),
    },
    Kernel {
        module: "drawn_sky",
        vectors: include_str!("../../../shaders/tests/vectors/drawn_sky.json"),
        wgsl: include_str!("shaders/drawn_sky_test.wgsl"),
        slang: include_str!("../../../shaders/common/drawn_sky.slang"),
    },
    Kernel {
        module: "path_integrator",
        vectors: include_str!("../../../shaders/tests/vectors/path_integrator.json"),
        wgsl: include_str!("shaders/path_integrator_test.wgsl"),
        slang: include_str!("../../../shaders/common/path_integrator.slang"),
    },
    Kernel {
        module: "sun_mask",
        vectors: include_str!("../../../shaders/tests/vectors/sun_mask.json"),
        wgsl: include_str!("shaders/sun_mask_test.wgsl"),
        slang: include_str!("../../../shaders/common/sun_mask.slang"),
    },
    Kernel {
        module: "exposure",
        vectors: include_str!("../../../shaders/tests/vectors/exposure.json"),
        wgsl: include_str!("shaders/exposure_test.wgsl"),
        slang: include_str!("../../../shaders/common/exposure.slang"),
    },
    Kernel {
        module: "bloom_filter",
        vectors: include_str!("../../../shaders/tests/vectors/bloom_filter.json"),
        wgsl: include_str!("shaders/bloom_filter_test.wgsl"),
        slang: include_str!("../../../shaders/common/bloom_filter.slang"),
    },
    Kernel {
        module: "tonemappers",
        vectors: include_str!("../../../shaders/tests/vectors/tonemappers.json"),
        wgsl: include_str!("shaders/tonemappers_test.wgsl"),
        slang: include_str!("../../../shaders/common/tonemappers.slang"),
    },
    Kernel {
        module: "cloud_shadow",
        vectors: include_str!("../../../shaders/tests/vectors/cloud_shadow.json"),
        wgsl: include_str!("shaders/cloud_shadow_test.wgsl"),
        slang: include_str!("../../../shaders/common/cloud_shadow.slang"),
    },
    Kernel {
        module: "light_tiles",
        vectors: include_str!("../../../shaders/tests/vectors/light_tiles.json"),
        wgsl: include_str!("shaders/light_tiles_test.wgsl"),
        slang: include_str!("../../../shaders/common/light_tiles.slang"),
    },
    Kernel {
        module: "vertex_pose",
        vectors: include_str!("../../../shaders/tests/vectors/vertex_pose.json"),
        wgsl: include_str!("shaders/vertex_pose_test.wgsl"),
        slang: include_str!("../../../shaders/common/vertex_pose.slang"),
    },
    Kernel {
        module: "gtao",
        vectors: include_str!("../../../shaders/tests/vectors/gtao.json"),
        wgsl: include_str!("shaders/gtao_test.wgsl"),
        slang: include_str!("../../../shaders/common/gtao.slang"),
    },
    Kernel {
        module: "soft_shadow",
        vectors: include_str!("../../../shaders/tests/vectors/soft_shadow.json"),
        wgsl: include_str!("shaders/soft_shadow_test.wgsl"),
        slang: include_str!("../../../shaders/common/soft_shadow.slang"),
    },
    Kernel {
        module: "sun_disk",
        vectors: include_str!("../../../shaders/tests/vectors/sun_disk.json"),
        wgsl: include_str!("shaders/sun_disk_test.wgsl"),
        slang: include_str!("../../../shaders/common/sun_disk.slang"),
    },
    Kernel {
        module: "sky_view",
        vectors: include_str!("../../../shaders/tests/vectors/sky_view.json"),
        wgsl: include_str!("shaders/sky_view_test.wgsl"),
        slang: include_str!("../../../shaders/common/sky_view.slang"),
    },
    Kernel {
        module: "temporal",
        vectors: include_str!("../../../shaders/tests/vectors/temporal.json"),
        wgsl: include_str!("shaders/temporal_test.wgsl"),
        slang: include_str!("../../../shaders/common/temporal.slang"),
    },
    Kernel {
        module: "fog",
        vectors: include_str!("../../../shaders/tests/vectors/fog.json"),
        wgsl: include_str!("shaders/fog_test.wgsl"),
        slang: include_str!("../../../shaders/common/fog.slang"),
    },
    Kernel {
        module: "specular_aa",
        vectors: include_str!("../../../shaders/tests/vectors/specular_aa.json"),
        wgsl: include_str!("shaders/specular_aa_test.wgsl"),
        slang: include_str!("../../../shaders/common/specular_aa.slang"),
    },
    Kernel {
        module: "contact_shadow",
        vectors: include_str!("../../../shaders/tests/vectors/contact_shadow.json"),
        wgsl: include_str!("shaders/contact_shadow_test.wgsl"),
        slang: include_str!("../../../shaders/common/contact_shadow.slang"),
    },
    Kernel {
        module: "thin_lens",
        vectors: include_str!("../../../shaders/tests/vectors/thin_lens.json"),
        wgsl: include_str!("shaders/thin_lens_test.wgsl"),
        slang: include_str!("../../../shaders/common/thin_lens.slang"),
    },
    Kernel {
        module: "color_lut",
        vectors: include_str!("../../../shaders/tests/vectors/color_lut.json"),
        wgsl: include_str!("shaders/color_lut_test.wgsl"),
        slang: include_str!("../../../shaders/common/color_lut.slang"),
    },
    Kernel {
        module: "sky_visibility",
        vectors: include_str!("../../../shaders/tests/vectors/sky_visibility.json"),
        wgsl: include_str!("shaders/sky_visibility_test.wgsl"),
        slang: include_str!("../../../shaders/common/sky_visibility.slang"),
    },
    Kernel {
        module: "denoise",
        vectors: include_str!("../../../shaders/tests/vectors/denoise.json"),
        wgsl: include_str!("shaders/denoise_test.wgsl"),
        slang: include_str!("../../../shaders/common/denoise.slang"),
    },
    Kernel {
        module: "hdr_display",
        vectors: include_str!("../../../shaders/tests/vectors/hdr_display.json"),
        wgsl: include_str!("shaders/hdr_display_test.wgsl"),
        slang: include_str!("../../../shaders/common/hdr_display.slang"),
    },
    Kernel {
        module: "debug_view",
        vectors: include_str!("../../../shaders/tests/vectors/debug_view.json"),
        wgsl: include_str!("shaders/debug_view_test.wgsl"),
        slang: include_str!("../../../shaders/common/debug_view.slang"),
    },
    Kernel {
        module: "layered_brdf",
        vectors: include_str!("../../../shaders/tests/vectors/layered_brdf.json"),
        wgsl: include_str!("shaders/layered_brdf_test.wgsl"),
        slang: include_str!("../../../shaders/common/layered_brdf.slang"),
    },
    Kernel {
        module: "layered_bounce",
        vectors: include_str!("../../../shaders/tests/vectors/layered_bounce.json"),
        wgsl: include_str!("shaders/layered_bounce_test.wgsl"),
        slang: include_str!("../../../shaders/common/layered_bounce.slang"),
    },
    Kernel {
        module: "sheen",
        vectors: include_str!("../../../shaders/tests/vectors/sheen.json"),
        wgsl: include_str!("shaders/sheen_test.wgsl"),
        slang: include_str!("../../../shaders/common/sheen.slang"),
    },
    Kernel {
        module: "anisotropy",
        vectors: include_str!("../../../shaders/tests/vectors/anisotropy.json"),
        wgsl: include_str!("shaders/anisotropy_test.wgsl"),
        slang: include_str!("../../../shaders/common/anisotropy.slang"),
    },
    Kernel {
        module: "box_cull",
        vectors: include_str!("../../../shaders/tests/vectors/box_cull.json"),
        wgsl: include_str!("shaders/box_cull_test.wgsl"),
        slang: include_str!("../../../shaders/common/box_cull.slang"),
    },
    Kernel {
        module: "sky_table",
        vectors: include_str!("../../../shaders/tests/vectors/sky_table.json"),
        wgsl: include_str!("shaders/sky_table_test.wgsl"),
        slang: include_str!("../../../shaders/common/sky_table.slang"),
    },
    Kernel {
        module: "bvh_walk",
        vectors: include_str!("../../../shaders/tests/vectors/bvh_walk.json"),
        wgsl: include_str!("shaders/bvh_walk_test.wgsl"),
        slang: include_str!("../../../shaders/common/bvh_walk.slang"),
    },
    Kernel {
        module: "traced_occlusion",
        vectors: include_str!("../../../shaders/tests/vectors/traced_occlusion.json"),
        wgsl: include_str!("shaders/traced_occlusion_test.wgsl"),
        slang: include_str!("../../../shaders/common/traced_occlusion.slang"),
    },
    Kernel {
        module: "ray_cone",
        vectors: include_str!("../../../shaders/tests/vectors/ray_cone.json"),
        wgsl: include_str!("shaders/ray_cone_test.wgsl"),
        slang: include_str!("../../../shaders/common/ray_cone.slang"),
    },
    Kernel {
        module: "transmission",
        vectors: include_str!("../../../shaders/tests/vectors/transmission.json"),
        wgsl: include_str!("shaders/transmission_test.wgsl"),
        slang: include_str!("../../../shaders/common/transmission.slang"),
    },
    Kernel {
        module: "thin_film",
        vectors: include_str!("../../../shaders/tests/vectors/thin_film.json"),
        wgsl: include_str!("shaders/thin_film_test.wgsl"),
        slang: include_str!("../../../shaders/common/thin_film.slang"),
    },
    Kernel {
        module: "blend_chance",
        vectors: include_str!("../../../shaders/tests/vectors/blend_chance.json"),
        wgsl: include_str!("shaders/blend_chance_test.wgsl"),
        slang: include_str!("../../../shaders/common/blend_chance.slang"),
    },
    Kernel {
        module: "emitters",
        vectors: include_str!("../../../shaders/tests/vectors/emitters.json"),
        wgsl: include_str!("shaders/emitters_test.wgsl"),
        slang: include_str!("../../../shaders/common/emitters.slang"),
    },
    Kernel {
        module: "screen_reflection",
        vectors: include_str!("../../../shaders/tests/vectors/screen_reflection.json"),
        wgsl: include_str!("shaders/screen_reflection_test.wgsl"),
        slang: include_str!("../../../shaders/common/screen_reflection.slang"),
    },
    Kernel {
        module: "particles",
        vectors: include_str!("../../../shaders/tests/vectors/particles.json"),
        wgsl: include_str!("shaders/particles_test.wgsl"),
        slang: include_str!("../../../shaders/common/particles.slang"),
    },
];

/// `width` words of `kind` (f32, u32 or i32); an f32 output passes within `abs + rel * |ref|`.
struct Port {
    name: String,
    kind: String,
    width: usize,
    abs: f64,
    rel: f64,
}

fn document(kernel: &Kernel) -> Value {
    serde_json::from_str(kernel.vectors)
        .unwrap_or_else(|e| panic!("{}.json must parse: {e}", kernel.module))
}

fn ports(doc: &Value, key: &str) -> Vec<Port> {
    let rows = doc[key]
        .as_array()
        .unwrap_or_else(|| panic!("no `{key}` list"));
    rows.iter()
        .map(|row| Port {
            name: row["name"].as_str().expect("a port name").to_owned(),
            kind: row["type"].as_str().expect("a port type").to_owned(),
            width: usize::try_from(row["width"].as_u64().expect("a port width")).unwrap(),
            abs: row["abs"].as_f64().unwrap_or(0.0),
            rel: row["rel"].as_f64().unwrap_or(0.0),
        })
        .collect()
}

fn words(ports: &[Port]) -> usize {
    ports.iter().map(|port| port.width).sum()
}

fn cases(doc: &Value) -> &[Value] {
    doc["cases"].as_array().expect("a `cases` list")
}

/// One value as the kernel's word: an f32's bits, or the integer.
fn encode(kind: &str, value: &Value) -> u32 {
    match kind {
        "f32" => (value.as_f64().expect("an f32") as f32).to_bits(),
        "u32" => u32::try_from(value.as_u64().expect("a u32")).expect("a u32 in range"),
        "i32" => i32::try_from(value.as_i64().expect("an i32")).expect("an i32 in range") as u32,
        other => panic!("unknown word type {other}"),
    }
}

/// The two header words, input and output words per case, then every case's inputs in port order.
fn pack(doc: &Value, inputs: &[Port], outputs: &[Port]) -> Vec<u32> {
    let mut packed = vec![words(inputs) as u32, words(outputs) as u32];
    for case in cases(doc) {
        for port in inputs {
            let values = case["inputs"][&port.name]
                .as_array()
                .unwrap_or_else(|| panic!("{}: no input {}", case["name"], port.name));
            assert_eq!(values.len(), port.width, "{}: {}", case["name"], port.name);
            packed.extend(values.iter().map(|value| encode(&port.kind, value)));
        }
    }
    packed
}

/// Runs `entry` once per case; the output buffer holds one more case of NaN words, which no thread may touch.
fn dispatch(
    gpu: &GpuContext,
    kernel: &Kernel,
    entry: &str,
    packed: &[u32],
    output_words: usize,
) -> Vec<u32> {
    let device = &gpu.device;
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some(kernel.module),
        source: wgpu::ShaderSource::Wgsl(kernel.wgsl.into()),
    });
    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some(kernel.module),
        layout: None,
        module: &module,
        entry_point: Some(entry),
        compilation_options: Default::default(),
        cache: None,
    });
    let input = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("vector_inputs"),
        contents: bytemuck::cast_slice(packed),
        usage: wgpu::BufferUsages::STORAGE,
    });
    let output = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("vector_outputs"),
        contents: bytemuck::cast_slice(&vec![u32::MAX; output_words]),
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
    });
    let bytes = (output_words * 4) as u64;
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("vector_readback"),
        size: bytes,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some(kernel.module),
        layout: &pipeline.get_bind_group_layout(0),
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: input.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: output.as_entire_binding(),
            },
        ],
    });
    let case_count = (packed.len() - 2) / packed[0] as usize;
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
    {
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor::default());
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &bind_group, &[]);
        pass.dispatch_workgroups(case_count as u32, 1, 1);
    }
    encoder.copy_buffer_to_buffer(&output, 0, &readback, 0, bytes);
    gpu.queue.submit(Some(encoder.finish()));
    readback.slice(..).map_async(wgpu::MapMode::Read, |result| {
        result.expect("readback must map")
    });
    device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("poll must succeed");
    let data = readback.slice(..).get_mapped_range().expect("mapped");
    bytemuck::pod_collect_to_vec(&data)
}

/// `word`'s distance from `reference` in tolerances, above 1 a miss; NaN, an unwritten word, is infinitely far.
fn distance(port: &Port, reference: &Value, word: u32) -> f64 {
    if port.kind != "f32" {
        return if word == encode(&port.kind, reference) {
            0.0
        } else {
            f64::INFINITY
        };
    }
    let gpu = f64::from(f32::from_bits(word));
    let expected = reference.as_f64().expect("an f32 reference");
    if gpu == expected {
        return 0.0;
    }
    let distance = (gpu - expected).abs() / (port.abs + port.rel * expected.abs());
    if distance.is_nan() {
        f64::INFINITY
    } else {
        distance
    }
}

fn describe(port: &Port, reference: &Value, word: u32) -> String {
    if port.kind != "f32" {
        return format!("gpu {word} against {}", encode(&port.kind, reference));
    }
    let expected = reference.as_f64().expect("an f32 reference");
    let tolerance = port.abs + port.rel * expected.abs();
    format!(
        "gpu {:e} against {expected:e}, tolerance {tolerance:e}",
        f32::from_bits(word)
    )
}

/// Every component that misses its reference, named by case, output and component, and the closest call of the rest.
fn misses(doc: &Value, outputs: &[Port], got: &[u32]) -> (Vec<String>, (f64, String)) {
    let (mut found, mut closest) = (Vec::new(), (0.0, String::from("none")));
    let mut at = 0;
    for case in cases(doc) {
        let name = case["name"].as_str().expect("a case name");
        for port in outputs {
            let references = case["outputs"][&port.name]
                .as_array()
                .unwrap_or_else(|| panic!("{name}: no output {}", port.name));
            assert_eq!(references.len(), port.width, "{name}: {}", port.name);
            for (k, reference) in references.iter().enumerate() {
                let distance = distance(port, reference, got[at]);
                let label = format!("{name}: {}[{k}]", port.name);
                if distance > 1.0 {
                    found.push(format!("{label} {}", describe(port, reference, got[at])));
                } else if distance > closest.0 {
                    closest = (distance, label);
                }
                at += 1;
            }
        }
    }
    if got[at..].iter().any(|&word| word != u32::MAX) {
        found.push("the kernel wrote past its last case".to_owned());
    }
    (found, closest)
}

fn check(kernel: &Kernel) {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    let doc = document(kernel);
    let (inputs, outputs) = (ports(&doc, "inputs"), ports(&doc, "outputs"));
    let packed = pack(&doc, &inputs, &outputs);
    let entry = doc["entry"].as_str().expect("an entry point");
    let output_words = (cases(&doc).len() + 1) * words(&outputs);
    let got = dispatch(&gpu, kernel, entry, &packed, output_words);
    let (found, (distance, label)) = misses(&doc, &outputs, &got);
    eprintln!(
        "{}: {} cases, closest passing component {label} at {distance:.3} of its tolerance",
        kernel.module,
        cases(&doc).len()
    );
    assert!(
        found.is_empty(),
        "{}: {} component(s) miss their reference:\n{}",
        kernel.module,
        found.len(),
        found.join("\n")
    );
}

#[test]
fn brdf_kernel_meets_its_vectors() {
    check(&KERNELS[0]);
}

#[test]
fn noise_kernel_meets_its_vectors() {
    check(&KERNELS[1]);
}

#[test]
fn path_estimator_kernel_meets_its_vectors() {
    check(&KERNELS[2]);
}

#[test]
fn hdr_safe_kernel_meets_its_vectors() {
    check(&KERNELS[3]);
}

#[test]
fn aces_kernel_meets_its_vectors() {
    check(&KERNELS[4]);
}

#[test]
fn fullscreen_kernel_meets_its_vectors() {
    check(&KERNELS[5]);
}

#[test]
fn camera_ray_kernel_meets_its_vectors() {
    check(&KERNELS[6]);
}

#[test]
fn ambient_kernel_meets_its_vectors() {
    check(&KERNELS[7]);
}

#[test]
fn gltf_material_kernel_meets_its_vectors() {
    check(&KERNELS[8]);
}

#[test]
fn cascade_visibility_kernel_meets_its_vectors() {
    check(&KERNELS[9]);
}

#[test]
fn punctual_shadow_kernel_meets_its_vectors() {
    check(&KERNELS[10]);
}

#[test]
fn surface_lighting_kernel_meets_its_vectors() {
    check(&KERNELS[11]);
}

#[test]
fn gbuffer_kernel_meets_its_vectors() {
    check(&KERNELS[12]);
}

#[test]
fn cloud_upsample_kernel_meets_its_vectors() {
    check(&KERNELS[13]);
}

#[test]
fn drawn_sky_kernel_meets_its_vectors() {
    check(&KERNELS[14]);
}

#[test]
fn path_integrator_kernel_meets_its_vectors() {
    check(&KERNELS[15]);
}

#[test]
fn sun_mask_kernel_meets_its_vectors() {
    check(&KERNELS[16]);
}

#[test]
fn exposure_kernel_meets_its_vectors() {
    check(&KERNELS[17]);
}

#[test]
fn bloom_filter_kernel_meets_its_vectors() {
    check(&KERNELS[18]);
}

#[test]
fn tonemappers_kernel_meets_its_vectors() {
    check(&KERNELS[19]);
}

#[test]
fn cloud_shadow_kernel_meets_its_vectors() {
    check(&KERNELS[20]);
}

#[test]
fn light_tiles_kernel_meets_its_vectors() {
    check(&KERNELS[21]);
}

#[test]
fn vertex_pose_kernel_meets_its_vectors() {
    check(&KERNELS[22]);
}

#[test]
fn gtao_kernel_meets_its_vectors() {
    check(&KERNELS[23]);
}

#[test]
fn soft_shadow_kernel_meets_its_vectors() {
    check(&KERNELS[24]);
}

#[test]
fn sun_disk_kernel_meets_its_vectors() {
    check(&KERNELS[25]);
}

#[test]
fn sky_view_kernel_meets_its_vectors() {
    check(&KERNELS[26]);
}

#[test]
fn temporal_kernel_meets_its_vectors() {
    check(&KERNELS[27]);
}

#[test]
fn fog_kernel_meets_its_vectors() {
    check(&KERNELS[28]);
}

#[test]
fn specular_aa_kernel_meets_its_vectors() {
    check(&KERNELS[29]);
}

#[test]
fn contact_shadow_kernel_meets_its_vectors() {
    check(&KERNELS[30]);
}

#[test]
fn debug_view_kernel_meets_its_vectors() {
    check(&KERNELS[36]);
}

#[test]
fn thin_lens_kernel_meets_its_vectors() {
    check(&KERNELS[31]);
}

#[test]
fn color_lut_kernel_meets_its_vectors() {
    check(&KERNELS[32]);
}

#[test]
fn sky_visibility_kernel_meets_its_vectors() {
    check(&KERNELS[33]);
}

#[test]
fn denoise_kernel_meets_its_vectors() {
    check(&KERNELS[34]);
}

#[test]
fn hdr_display_kernel_meets_its_vectors() {
    check(&KERNELS[35]);
}

#[test]
fn layered_brdf_kernel_meets_its_vectors() {
    check(&KERNELS[37]);
}

#[test]
fn layered_bounce_kernel_meets_its_vectors() {
    check(&KERNELS[38]);
}

#[test]
fn sheen_kernel_meets_its_vectors() {
    check(&KERNELS[39]);
}

#[test]
fn anisotropy_kernel_meets_its_vectors() {
    check(&KERNELS[40]);
}

#[test]
fn box_cull_kernel_meets_its_vectors() {
    check(&KERNELS[41]);
}

#[test]
fn sky_table_kernel_meets_its_vectors() {
    check(&KERNELS[42]);
}

#[test]
fn bvh_walk_kernel_meets_its_vectors() {
    check(&KERNELS[43]);
}

#[test]
fn traced_occlusion_kernel_meets_its_vectors() {
    check(&KERNELS[44]);
}

#[test]
fn ray_cone_kernel_meets_its_vectors() {
    check(&KERNELS[45]);
}

#[test]
fn transmission_kernel_meets_its_vectors() {
    check(&KERNELS[46]);
}

#[test]
fn thin_film_kernel_meets_its_vectors() {
    check(&KERNELS[47]);
}

#[test]
fn blend_chance_kernel_meets_its_vectors() {
    check(&KERNELS[48]);
}

#[test]
fn emitters_kernel_meets_its_vectors() {
    check(&KERNELS[49]);
}

#[test]
fn screen_reflection_kernel_meets_its_vectors() {
    check(&KERNELS[50]);
}

#[test]
fn particles_kernel_meets_its_vectors() {
    check(&KERNELS[51]);
}

/// The names of the functions `slang` defines at file scope, overloads once.
fn defined_functions(slang: &str) -> BTreeSet<String> {
    slang
        .lines()
        .filter(|line| line.starts_with(|c: char| c.is_ascii_alphabetic()))
        .filter(|line| !line.starts_with("static ") && !line.starts_with("import "))
        .filter_map(|line| line.split_once('('))
        // A generic's name stands before its `<T : I>` parameters.
        .filter_map(|(head, _)| {
            head.split('<')
                .next()?
                .split_whitespace()
                .last()
                .map(str::to_owned)
        })
        .collect()
}

/// Every function a shared module defines has an output and every output names one, so a new function needs vectors.
#[test]
fn every_public_function_has_vectors() {
    for kernel in &KERNELS {
        let doc = document(kernel);
        let named: BTreeSet<String> = ports(&doc, "outputs")
            .iter()
            .map(|port| port.name.split('.').next().unwrap().to_owned())
            .collect();
        assert_eq!(
            named,
            defined_functions(kernel.slang),
            "{}.json's outputs against the functions common/{}.slang defines",
            kernel.module,
            kernel.module
        );
        assert_eq!(doc["module"], format!("common/{}.slang", kernel.module));
        assert!(
            cases(&doc).len() >= 12,
            "{}.json lost its cases",
            kernel.module
        );
    }
}

/// The loader fills a material without the extensions with the value the shaders name.
#[test]
fn a_plain_dielectric_is_the_shaders() {
    let [r, g, b, a] = kataglyphis_assets::scene::PLAIN_DIELECTRIC;
    let line = format!("static const float4 PLAIN_DIELECTRIC = float4({r}, {g}, {b}, {a:.1});");
    let slang = include_str!("../../../shaders/common/surface_lighting.slang");
    assert!(
        slang.contains(&line),
        "surface_lighting.slang has no `{line}`"
    );
}
