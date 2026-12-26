//! Throwaway: a scene from its cameras and given eyes, drawn in the file's order and in the reverse one.
use std::path::Path;

use glam::Vec3;
use kataglyphis_assets::scene_meta::SceneMeta;
use kataglyphis_render_core::framing::{frame, SceneCamera};
use kataglyphis_webgpu_renderer::scene::{CpuCameraProjection, CpuScene};
use kataglyphis_webgpu_renderer::{load_gltf, ForwardRenderer, GpuContext, OrbitCamera};

/// `x,y,z,tx,ty,tz`: a place and what it looks at.
fn given(text: &str) -> SceneCamera {
    let v: Vec<f32> = text.split(',').map(|n| n.parse().expect("a number")).collect();
    let eye = Vec3::new(v[0], v[1], v[2]);
    SceneCamera {
        eye,
        forward: Vec3::new(v[3], v[4], v[5]) - eye,
        yfov_rad: Some(0.8),
    }
}

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (model, out) = (Path::new(&args[0]), &args[1]);
    let gpu = GpuContext::headless_or_skip().expect("an adapter");
    let mut scene = load_gltf(model)?;
    // The file's 4098 lx sun would draw the frame white; the renderer's own sun lights it.
    scene.lights.clear();
    scene.light_names.clear();
    let meta = SceneMeta::read(model);
    println!("active camera {:?}", meta.active_camera);
    let world = CpuScene::compute_world_transforms(&scene.nodes);
    let mut views: Vec<(String, SceneCamera)> = scene
        .cameras
        .iter()
        .map(|camera| {
            let pose = world[camera.node];
            let yfov_rad = match camera.projection {
                CpuCameraProjection::Perspective { yfov_rad, .. } => Some(yfov_rad),
                CpuCameraProjection::Orthographic { .. } => None,
            };
            let eye = pose.transform_point3(Vec3::ZERO);
            // gltfpack drops the cameras' names, so the place names them.
            let name = format!("eye{:.0}", eye.x);
            let forward = pose.transform_vector3(Vec3::NEG_Z);
            (name, SceneCamera { eye, forward, yfov_rad })
        })
        .collect();
    views.sort_by(|a, b| a.0.cmp(&b.0));
    views.extend(args[2..].iter().enumerate().map(|(i, text)| (format!("at{i}"), given(text))));
    let (width, height) = (1200, 768);
    for order in ["file", "reversed"] {
        let mut renderer = ForwardRenderer::new(&gpu, width, height);
        renderer.upload_scene(&gpu, &scene);
        renderer.auto_exposure = false;
        for (name, view) in &views {
            let one = [*view];
            let active = Some((0, name.clone()));
            let framing = frame(&one, active, renderer.scene_bounds(), &OrbitCamera::default());
            let camera = framing.camera;
            if order == "file" {
                println!("{name}: eye {} near {} far {}", camera.eye(), camera.near, camera.far);
            }
            renderer.shadows.distance = framing.shadow_distance;
            let pixels = renderer.render_to_pixels(&gpu, width, height, &camera)?;
            std::fs::write(format!("{out}-{name}-{order}.rgba"), pixels)?;
        }
        // Back to front in both: the meshes, and the triangles within each.
        scene.primitives.reverse();
        for primitive in &mut scene.primitives {
            let turned: Vec<u32> = primitive.indices.rchunks(3).flatten().copied().collect();
            primitive.indices = turned;
        }
    }
    Ok(())
}
