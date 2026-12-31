//! A coat, a sheen, a stretched metal and glass in a uniform sky (`shaders/tests/layered_furnace.slang`): the bounces and a sky
//! table together bring what the bounces alone do, because `layered_towards` knows how densely `layered_bounce` draws.

use glam::{Vec3, Vec4};
use kataglyphis_assets::sky_table::SkyLuminance;
use kataglyphis_webgpu_renderer::GpuContext;
use wgpu::util::DeviceExt as _;

const FURNACE_WGSL: &str = include_str!("shaders/layered_furnace.wgsl");
/// `layered_furnace.slang`'s `FURNACE_CHUNKS`.
const CHUNKS: usize = 16;

/// `layered_furnace.slang`'s `FurnaceSurface`.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Surface {
    normal: Vec4,
    vertex_normal: Vec4,
    view: Vec4,
    lobes: Vec4,
    sheen: Vec4,
    glass: Vec4,
}

/// A white surface with `lobes` and `sheen` whose normal map bends its normal to `normal`, seen from `view`.
fn white(metallic: f32, roughness: f32, lobes: [f32; 4], sheen: [f32; 4]) -> Surface {
    Surface {
        normal: Vec4::new(0.0, 1.0, 0.0, metallic),
        vertex_normal: Vec4::new(0.0, 1.0, 0.0, roughness),
        view: Vec3::new(0.5, 0.7, 0.2).normalize().extend(1.0),
        lobes: lobes.into(),
        sheen: sheen.into(),
        glass: Vec4::new(0.0, 1.5, 0.0, 1.0),
    }
}

/// `surface` letting the share `transmission` of its light through: as a wall, or as a body seen from outside or inside.
fn glass(transmission: f32, body: Option<bool>, surface: Surface) -> Surface {
    let thickness = f32::from(u8::from(body.is_some()));
    let outside = f32::from(u8::from(body != Some(false)));
    Surface {
        glass: Vec4::new(transmission, 1.5, thickness, outside),
        ..surface
    }
}

fn seen_from(view: Vec3, surface: Surface) -> Surface {
    Surface {
        view: view.normalize().extend(1.0),
        ..surface
    }
}

fn bent(normal: Vec3, surface: Surface) -> Surface {
    Surface {
        normal: normal.normalize().extend(surface.normal.w),
        ..surface
    }
}

/// `layered_furnace.slang`'s four means for each surface under a sky table of `cells`.
fn furnace(gpu: &GpuContext, surfaces: &[Surface], cells: &[[f32; 4]]) -> Vec<[f64; 4]> {
    let device = &gpu.device;
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("layered_furnace"),
        source: wgpu::ShaderSource::Wgsl(FURNACE_WGSL.into()),
    });
    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("layered_furnace"),
        layout: None,
        module: &module,
        entry_point: Some("cs_layered_furnace"),
        compilation_options: Default::default(),
        cache: None,
    });
    let input = |contents: &[u8]| {
        device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("layered_furnace_input"),
            contents,
            usage: wgpu::BufferUsages::STORAGE,
        })
    };
    let invocations = surfaces.len() * CHUNKS;
    let size = (invocations * size_of::<Vec4>()) as u64;
    let buffer = |usage| {
        device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("layered_furnace_means"),
            size,
            usage,
            mapped_at_creation: false,
        })
    };
    let results = buffer(wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC);
    let readback = buffer(wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ);
    let buffers = [
        &input(bytemuck::cast_slice(surfaces)),
        &input(bytemuck::cast_slice(cells)),
        &results,
    ];
    let entries: Vec<wgpu::BindGroupEntry<'_>> = (0u32..)
        .zip(buffers)
        .map(|(binding, buffer)| wgpu::BindGroupEntry {
            binding,
            resource: buffer.as_entire_binding(),
        })
        .collect();
    let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("layered_furnace"),
        layout: &pipeline.get_bind_group_layout(0),
        entries: &entries,
    });
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
    {
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor::default());
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &group, &[]);
        pass.dispatch_workgroups(invocations as u32, 1, 1);
    }
    encoder.copy_buffer_to_buffer(&results, 0, &readback, 0, size);
    gpu.queue.submit(Some(encoder.finish()));
    readback
        .slice(..)
        .map_async(wgpu::MapMode::Read, |result| result.expect("maps"));
    device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("polls");
    let data = readback.slice(..).get_mapped_range().expect("mapped");
    let means: Vec<[f32; 4]> = bytemuck::pod_collect_to_vec(&data);
    means
        .chunks(CHUNKS)
        .map(|chunks| {
            [0, 1, 2, 3]
                .map(|c| chunks.iter().map(|m| f64::from(m[c])).sum::<f64>() / CHUNKS as f64)
        })
        .collect()
}

/// The table's sky has a bright patch around `towards`, so it draws there; the furnace's light is 1 everywhere all the same.
fn table_towards(towards: Vec3) -> Vec<[f32; 4]> {
    let towards = towards.normalize();
    let inside = 35.0f32.to_radians().cos();
    let sky = |dir: Vec3| Vec3::splat(if dir.dot(towards) > inside { 50.0 } else { 1.0 });
    let cells = SkyLuminance::smooth(sky).table(Vec3::ZERO);
    assert!(!cells.is_empty(), "the patch makes no table");
    cells
}

/// Each surface's name, whether it returns the whole sky, and the surface. A bent normal turns some of the light away.
fn surfaces() -> Vec<(&'static str, bool, Surface)> {
    let bare = [0.0, 0.2, 0.0, 0.0];
    let none = [0.0, 0.0, 0.0, 0.5];
    let coat = white(0.0, 0.6, [1.0, 0.4, 0.0, 0.0], none);
    let rough_coat = white(0.0, 0.5, [1.0, 0.9, 0.0, 0.0], none);
    let sheen = white(0.0, 0.8, bare, [1.0, 1.0, 1.0, 0.4]);
    let stretched = white(1.0, 0.4, [0.0, 0.2, 0.8, 0.6], none);
    let all = white(1.0, 0.5, [0.7, 0.4, 0.5, 0.3], [0.5, 0.5, 0.5, 0.6]);
    let aside = Vec3::new(0.9, 0.35, 0.1);
    vec![
        ("no layer", true, white(0.0, 0.5, bare, none)),
        ("a coat", true, coat),
        ("a coat from the side", true, seen_from(aside, coat)),
        ("a sheen", true, sheen),
        ("a sheen from the side", true, seen_from(aside, sheen)),
        ("a stretched metal", true, stretched),
        (
            "a stretched metal from the side",
            true,
            seen_from(aside, stretched),
        ),
        ("every layer", true, all),
        (
            "a rough coat over a bent base",
            false,
            bent(Vec3::new(0.6, 0.7, 0.0), seen_from(aside, rough_coat)),
        ),
        (
            "every layer over a bent base",
            false,
            bent(Vec3::new(-0.3, 0.8, 0.3), all),
        ),
    ]
}

/// Frosted glass of every kind; of what goes through, as of what comes back, nothing is lost.
fn frosted() -> Vec<(&'static str, bool, Surface)> {
    let bare = |roughness| white(0.0, roughness, [0.0, 0.2, 0.0, 0.0], [0.0, 0.0, 0.0, 0.5]);
    let layered = white(0.0, 0.5, [0.7, 0.4, 0.0, 0.0], [0.5, 0.5, 0.5, 0.6]);
    let aside = Vec3::new(0.9, 0.35, 0.1);
    let steep = Vec3::new(0.2, 0.9, 0.1);
    vec![
        ("a pane", true, glass(1.0, None, bare(0.5))),
        ("half a pane", true, glass(0.5, None, bare(0.8))),
        (
            "a pane from the side",
            true,
            seen_from(aside, glass(1.0, None, bare(0.5))),
        ),
        ("a layered pane", true, glass(1.0, None, layered)),
        ("a body", true, glass(1.0, Some(true), bare(0.7))),
        (
            "a body from inside",
            true,
            seen_from(steep, glass(1.0, Some(false), bare(0.7))),
        ),
        (
            "a body from inside, past total reflection",
            true,
            glass(1.0, Some(false), bare(0.7)),
        ),
    ]
}

#[test]
fn the_sky_table_and_the_bounces_share_a_furnace_whatever_lies_on_the_surface() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    let named = [surfaces(), frosted()].concat();
    let rows: Vec<Surface> = named.iter().map(|(_, _, surface)| *surface).collect();
    let mut off = Vec::new();
    // Where the lobes mirror the views, and low over the surface, where a sheen shines.
    for towards in [Vec3::new(-0.6, 0.6, -0.2), Vec3::new(0.2, 0.25, -0.9)] {
        let cells = table_towards(towards);
        for ((name, whole, surface), means) in named.iter().zip(furnace(&gpu, &rows, &cells)) {
            let [bounces, both, leave, density] = means;
            let line = format!(
                "{name}, a table towards {towards}: {bounces:.4} by bounces, {both:.4} with the table; \
                 {leave:.4} of the bounces leave, by their density {density:.4}"
            );
            eprintln!("{line}");
            // `stretched_energy` misses the lobe's energy by up to 3.5 %, on a metal the whole picture.
            let energy = if surface.lobes.z > 0.0 { 0.035 } else { 0.01 };
            let lost = *whole && (both - 1.0).abs() > energy;
            if (both - bounces).abs() > 0.003 || (density - leave).abs() > 0.003 || lost {
                off.push(line);
            }
        }
    }
    assert!(off.is_empty(), "{off:#?}");
}

/// No table's sample finds clear glass's one way through, so its bounces bring that light whole, and count for no density.
#[test]
fn clear_glass_returns_the_furnace_whole() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    let clear = |lobes| white(0.0, 0.045, lobes, [0.0, 0.0, 0.0, 0.5]);
    let bare = clear([0.0, 0.2, 0.0, 0.0]);
    let named = [
        ("a pane", glass(1.0, None, bare)),
        ("half a pane", glass(0.5, None, bare)),
        (
            "a coated pane",
            glass(1.0, None, clear([1.0, 0.4, 0.0, 0.0])),
        ),
        ("a body", glass(1.0, Some(true), bare)),
        ("a body from inside", {
            let inside = glass(1.0, Some(false), bare);
            seen_from(Vec3::new(0.2, 0.9, 0.1), inside)
        }),
        ("past total reflection", glass(1.0, Some(false), bare)),
    ];
    let rows: Vec<Surface> = named.iter().map(|(_, surface)| *surface).collect();
    let cells = table_towards(Vec3::new(-0.6, 0.6, -0.2));
    let mut off = Vec::new();
    for ((name, _), means) in named.iter().zip(furnace(&gpu, &rows, &cells)) {
        let [bounces, both, ..] = means;
        let line = format!("clear, {name}: {bounces:.4} by bounces, {both:.4} with the table");
        eprintln!("{line}");
        if (both - 1.0).abs() > 0.01 || (both - bounces).abs() > 0.003 {
            off.push(line);
        }
    }
    assert!(off.is_empty(), "{off:#?}");
}
