//! Renders a glTF file to a PNG without opening a window, through the golden tests' path.
//! Usage: `cargo run --example headless_render -- model.gltf out.png [width height] [options]`
//!
//! Options, for a frame another renderer drew the same way (BeschleunigerBallett's pixel comparison):
//! - `--eye X,Y,Z --yaw DEG --pitch DEG`: a camera at `eye` looking along yaw and pitch, a fly camera's
//!   angles (yaw -90 looks along -Z, pitch above the horizon), instead of the orbit around the origin;
//! - `--fov DEG --near N --far F`: the projection;
//! - `--skybox DIR`: the six cube faces in DIR as the sky and the image-based light, as the app loads them;
//! - `--plain-post`: bloom, SSAO, dither and FXAA off and a fixed exposure of 0 EV.

use glam::Vec3;
use kataglyphis_webgpu_renderer::asset::skybox::CubemapFaces;
use kataglyphis_webgpu_renderer::render::fxaa::FxaaMode;
use kataglyphis_webgpu_renderer::{
    load_gltf, EquirectImage, ForwardRenderer, GpuContext, OrbitCamera,
};

#[derive(Default)]
struct Options {
    positional: Vec<String>,
    eye: Option<Vec3>,
    yaw_deg: f32,
    pitch_deg: f32,
    fov_y_deg: Option<f32>,
    near: Option<f32>,
    far: Option<f32>,
    skybox: Option<String>,
    plain_post: bool,
}

fn number(flag: &str, value: Option<String>) -> anyhow::Result<f32> {
    let value = value.ok_or_else(|| anyhow::anyhow!("{flag} needs a value"))?;
    value
        .parse()
        .map_err(|_| anyhow::anyhow!("{flag}: {value} is not a number"))
}

fn parse_options(mut args: impl Iterator<Item = String>) -> anyhow::Result<Options> {
    let mut options = Options::default();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--eye" => {
                let value = args.next().unwrap_or_default();
                // One bad component rejects the whole value, so `1,x,2,3` never reads as (1, 2, 3).
                let xyz: Vec<f32> = value
                    .split(',')
                    .map(str::parse)
                    .collect::<Result<_, _>>()
                    .unwrap_or_default();
                let [x, y, z] = xyz[..] else {
                    anyhow::bail!("--eye takes X,Y,Z, not {value:?}");
                };
                options.eye = Some(Vec3::new(x, y, z));
            }
            "--yaw" => options.yaw_deg = number("--yaw", args.next())?,
            "--pitch" => options.pitch_deg = number("--pitch", args.next())?,
            "--fov" => options.fov_y_deg = Some(number("--fov", args.next())?),
            "--near" => options.near = Some(number("--near", args.next())?),
            "--far" => options.far = Some(number("--far", args.next())?),
            "--skybox" => {
                let dir = args.next();
                options.skybox =
                    Some(dir.ok_or_else(|| anyhow::anyhow!("--skybox needs a value"))?);
            }
            "--plain-post" => options.plain_post = true,
            flag if flag.starts_with("--") => anyhow::bail!("unknown option {flag}"),
            _ => options.positional.push(arg),
        }
    }
    if options.eye.is_none() && (options.yaw_deg != 0.0 || options.pitch_deg != 0.0) {
        anyhow::bail!("--yaw and --pitch turn the camera --eye places");
    }
    Ok(options)
}

/// The orbit that sees what a fly camera at `eye` sees: its target lies `radius` ahead, the orbit angles opposite.
fn camera_of(options: &Options) -> OrbitCamera {
    let mut camera = match options.eye {
        Some(eye) => {
            let yaw = options.yaw_deg.to_radians();
            let pitch = options.pitch_deg.to_radians();
            let front = Vec3::new(
                yaw.cos() * pitch.cos(),
                pitch.sin(),
                yaw.sin() * pitch.cos(),
            );
            let radius = eye.length().max(1.0);
            OrbitCamera {
                target: eye + radius * front,
                radius,
                yaw_deg: options.yaw_deg + 180.0,
                pitch_deg: -options.pitch_deg,
                ..OrbitCamera::default()
            }
        }
        None => OrbitCamera {
            radius: 6.0,
            pitch_deg: 25.0,
            ..OrbitCamera::default()
        },
    };
    camera.fov_y_deg = options.fov_y_deg.unwrap_or(camera.fov_y_deg);
    camera.near = options.near.unwrap_or(camera.near);
    camera.far = options.far.unwrap_or(camera.far);
    camera
}

fn apply_look(
    renderer: &mut ForwardRenderer,
    gpu: &GpuContext,
    options: &Options,
) -> anyhow::Result<()> {
    if let Some(dir) = &options.skybox {
        let faces = CubemapFaces::load_dir(std::path::Path::new(dir))?;
        renderer.set_skybox(gpu, &faces);
        renderer.set_environment(gpu, &EquirectImage::from_cubemap(&faces, 256, 128));
    }
    if options.plain_post {
        renderer.bloom_strength = 0.0;
        renderer.ssao_strength = 0.0;
        renderer.dither = false;
        renderer.fxaa = FxaaMode::Off;
        renderer.exposure_ev = 0.0;
        renderer.auto_exposure = false;
    }
    Ok(())
}

fn main() -> anyhow::Result<()> {
    env_logger::init();
    let options = parse_options(std::env::args().skip(1))?;
    let mut positional = options.positional.iter().cloned();

    let model = positional.next().unwrap_or_else(|| {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../assets/tests/assets/cube_on_plane.gltf")
            .to_string_lossy()
            .into_owned()
    });
    let output = positional
        .next()
        .unwrap_or_else(|| "headless.png".to_string());
    let width: u32 = positional
        .next()
        .and_then(|s| s.parse().ok())
        .unwrap_or(1280);
    let height: u32 = positional
        .next()
        .and_then(|s| s.parse().ok())
        .unwrap_or(720);

    let gpu = GpuContext::new_headless()?;
    gpu.check_target_size(width, height)?;
    let scene = load_gltf(&model)?;
    println!(
        "loaded {model}: {} primitives, {} triangles",
        scene.primitives.len(),
        scene.triangle_count()
    );

    let mut renderer = ForwardRenderer::new(&gpu, width, height);
    renderer.upload_scene(&gpu, &scene);
    if renderer.has_animations() {
        renderer.set_animation_time(0.0);
    }
    apply_look(&mut renderer, &gpu, &options)?;

    let pixels = renderer.render_to_pixels(&gpu, width, height, &camera_of(&options))?;
    image::save_buffer(&output, &pixels, width, height, image::ColorType::Rgba8)?;
    println!("wrote {output} ({width}x{height})");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> anyhow::Result<Options> {
        parse_options(args.iter().map(|arg| (*arg).to_string()))
    }

    #[test]
    fn eye_takes_exactly_three_numbers() {
        let options = parse(&["--eye", "0,6,26", "--yaw", "-90", "--pitch", "-10"]).unwrap();
        assert_eq!(options.eye, Some(Vec3::new(0.0, 6.0, 26.0)));
        for bad in ["1,x,2,3", "1,2", "1,2,3,4", "", "1,,2,3"] {
            assert!(parse(&["--eye", bad]).is_err(), "--eye {bad:?} parsed");
        }
    }

    #[test]
    fn yaw_and_pitch_need_an_eye() {
        assert!(parse(&["--yaw", "-90"]).is_err());
        assert!(parse(&["--pitch", "5"]).is_err());
        assert!(parse(&["model.gltf", "out.png"]).is_ok());
    }

    #[test]
    fn the_orbit_puts_the_camera_back_at_the_eye() {
        let options = parse(&["--eye", "0,6,26", "--yaw", "-90", "--pitch", "-10"]).unwrap();
        let eye = camera_of(&options).eye();
        assert!(eye.distance(Vec3::new(0.0, 6.0, 26.0)) < 1e-4, "eye {eye}");
    }
}
