//! Renders a glTF file to a PNG without opening a window, through the golden tests' path. An output named `*.hdr` holds
//! the scene's radiance before exposure and tonemap instead.
//! Usage: `cargo run --example headless_render -- model.gltf out.png [width height] [options]`
//!
//! Options, for a frame another renderer drew the same way (BeschleunigerBallett's pixel comparison):
//! - `--eye X,Y,Z --yaw DEG --pitch DEG`: a camera at `eye` looking along yaw and pitch, a fly camera's
//!   angles (yaw -90 looks along -Z, pitch above the horizon), instead of the orbit around the origin;
//! - `--fov DEG --near N --far F`: the projection;
//! - `--view FILE#NAME`: a saved view's camera, sun and mode, the file's first without a name; later options change it;
//! - `--skybox DIR`: the six cube faces in DIR as the sky and the image-based light, as the app loads them;
//! - `--lut FILE.cube`: a colour table that grades the picture;
//! - `--open-sky`: light every place as if nothing in the scene hid the sky from it;
//! - `--shadow-distance D`: how far from the camera the raster paths' sun shadows reach;
//! - `--atmosphere HAZE`: the sky computed from the air instead, 1 being a clear day's haze;
//! - `--distance KM`: how many kilometres of that air the scene's size stands for;
//! - `--fog DENSITY`: height fog that hides this share of what stands a scene's size away;
//! - `--sun X,Y,Z --sun-size DEG`: the direction towards the Sun and how wide it looks;
//! - `--plain-post`: bloom, SSAO, dither and FXAA off and a fixed exposure of 0 EV;
//! - `--reflections`: with `--mode deferred`, smooth surfaces mirror the picture;
//! - `--bent-normals`: SSAO also turns the sky's light to where it is open;
//! - `--mode forward|deferred|raytraced|pathtraced`: how the scene is drawn, forward by default;
//! - `--samples N --bounces N`: a path-traced pixel's paths, over as many frames as they take, and their longest length;
//! - `--denoise`: filter a path-traced picture along its surfaces;
//! - `--temporal N`: temporal anti-aliasing over N frames from one place, in place of FXAA;
//! - `--debug-view NAME`: one value of the surfaces, or their edges, in place of the lit picture, such as `normal`.

use std::sync::Arc;
use std::time::Duration;

use glam::Vec3;
use kataglyphis_assets::color_lut::ColorLut;
use kataglyphis_assets::hdr_export::encode_hdr;
use kataglyphis_render_core::atmosphere::AtmosphereSettings;
use kataglyphis_render_core::debug_view::DebugView;
use kataglyphis_render_core::fog::FogSettings;
use kataglyphis_render_core::views::{View, ViewCamera, ViewMode};
use kataglyphis_webgpu_renderer::app::views::set_mode;
use kataglyphis_webgpu_renderer::asset::skybox::CubemapFaces;
use kataglyphis_webgpu_renderer::render::fxaa::FxaaMode;
use kataglyphis_webgpu_renderer::render::tracer::modes::SAMPLES_PER_PIXEL;
use kataglyphis_webgpu_renderer::render::tracer::TraceSettings;
use kataglyphis_webgpu_renderer::scene::CpuScene;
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
    lut: Option<String>,
    open_sky: bool,
    shadow_distance: Option<f32>,
    atmosphere: Option<f32>,
    distance: Option<f32>,
    fog: Option<f32>,
    sun: Option<Vec3>,
    sun_size: Option<f32>,
    plain_post: bool,
    bent_normals: bool,
    reflections: bool,
    mode: ViewMode,
    samples: Option<u32>,
    bounces: Option<u32>,
    denoise: bool,
    temporal: Option<u32>,
    debug_view: DebugView,
}

fn number(flag: &str, value: Option<String>) -> anyhow::Result<f32> {
    let value = value.ok_or_else(|| anyhow::anyhow!("{flag} needs a value"))?;
    value
        .parse()
        .map_err(|_| anyhow::anyhow!("{flag}: {value} is not a number"))
}

/// One bad component rejects the whole value, so `1,x,2,3` never reads as (1, 2, 3).
fn triple(flag: &str, value: Option<String>) -> anyhow::Result<Vec3> {
    let value = value.unwrap_or_default();
    let xyz: Vec<f32> = value
        .split(',')
        .map(str::parse)
        .collect::<Result<_, _>>()
        .unwrap_or_default();
    let [x, y, z] = xyz[..] else {
        anyhow::bail!("{flag} takes X,Y,Z, not {value:?}");
    };
    Ok(Vec3::new(x, y, z))
}

fn count(flag: &str, value: Option<String>) -> anyhow::Result<u32> {
    let value = value.ok_or_else(|| anyhow::anyhow!("{flag} needs a value"))?;
    match value.parse() {
        Ok(n) if n > 0 => Ok(n),
        _ => anyhow::bail!("{flag}: {value} is not a positive whole number"),
    }
}

/// An unknown name lists the known ones.
fn debug_view(name: &str) -> anyhow::Result<DebugView> {
    DebugView::named(name).ok_or_else(|| {
        let known = DebugView::ALL.map(DebugView::name).join(", ");
        anyhow::anyhow!("--debug-view takes {known}, not {name:?}")
    })
}

/// An unknown name lists the known ones.
fn mode(name: &str) -> anyhow::Result<ViewMode> {
    ViewMode::named(name).ok_or_else(|| {
        let known = ViewMode::ALL.map(ViewMode::name).join(", ");
        anyhow::anyhow!("--mode takes {known}, not {name:?}")
    })
}

/// The view as the options that would say the same.
fn take_view(options: &mut Options, address: Option<String>) -> anyhow::Result<()> {
    let address = address.ok_or_else(|| anyhow::anyhow!("--view needs a value"))?;
    let view = View::load(&address).map_err(|problem| anyhow::anyhow!("--view {problem}"))?;
    options.eye = Some(view.camera.eye.into());
    options.yaw_deg = view.camera.yaw_deg;
    options.pitch_deg = view.camera.pitch_deg;
    options.fov_y_deg = Some(view.camera.fov_y_deg);
    options.near = Some(view.camera.near);
    options.far = Some(view.camera.far);
    options.sun = view.sun.map_or(options.sun, |sun| Some(sun.toward.into()));
    options.mode = view.mode.unwrap_or(options.mode);
    Ok(())
}

fn parse_options(mut args: impl Iterator<Item = String>) -> anyhow::Result<Options> {
    let mut options = Options::default();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--eye" => options.eye = Some(triple("--eye", args.next())?),
            "--yaw" => options.yaw_deg = number("--yaw", args.next())?,
            "--pitch" => options.pitch_deg = number("--pitch", args.next())?,
            "--fov" => options.fov_y_deg = Some(number("--fov", args.next())?),
            "--near" => options.near = Some(number("--near", args.next())?),
            "--far" => options.far = Some(number("--far", args.next())?),
            "--view" => take_view(&mut options, args.next())?,
            "--skybox" => {
                let dir = args.next();
                options.skybox =
                    Some(dir.ok_or_else(|| anyhow::anyhow!("--skybox needs a value"))?);
            }
            "--lut" => {
                let file = args.next();
                options.lut = Some(file.ok_or_else(|| anyhow::anyhow!("--lut needs a value"))?);
            }
            "--open-sky" => options.open_sky = true,
            "--shadow-distance" => {
                options.shadow_distance = Some(number("--shadow-distance", args.next())?);
            }
            "--atmosphere" => options.atmosphere = Some(number("--atmosphere", args.next())?),
            "--distance" => options.distance = Some(number("--distance", args.next())?),
            "--fog" => options.fog = Some(number("--fog", args.next())?),
            "--sun" => options.sun = Some(triple("--sun", args.next())?),
            "--sun-size" => options.sun_size = Some(number("--sun-size", args.next())?),
            "--plain-post" => options.plain_post = true,
            "--bent-normals" => options.bent_normals = true,
            "--reflections" => options.reflections = true,
            "--mode" => options.mode = mode(&args.next().unwrap_or_default())?,
            "--samples" => options.samples = Some(count("--samples", args.next())?),
            "--bounces" => options.bounces = Some(count("--bounces", args.next())?),
            "--denoise" => options.denoise = true,
            "--temporal" => options.temporal = Some(count("--temporal", args.next())?),
            "--debug-view" => options.debug_view = debug_view(&args.next().unwrap_or_default())?,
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
            let defaults = OrbitCamera::default();
            let camera = ViewCamera {
                eye: eye.to_array(),
                yaw_deg: options.yaw_deg,
                pitch_deg: options.pitch_deg,
                fov_y_deg: defaults.fov_y_deg,
                near: defaults.near,
                far: defaults.far,
            };
            camera.orbit(eye.length().max(1.0), &defaults)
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
    if let Some(file) = &options.lut {
        let table = ColorLut::load(std::path::Path::new(file))?;
        renderer.set_color_table(gpu, Some(&table));
    }
    if let Some(haze) = options.atmosphere {
        renderer.atmosphere = AtmosphereSettings {
            enabled: true,
            haze,
            distance: options.distance.unwrap_or_default(),
        };
    }
    if let Some(density) = options.fog {
        renderer.fog = FogSettings {
            enabled: true,
            density,
            ..FogSettings::default()
        };
    }
    if let Some(sun) = options.sun {
        renderer.light_dir_ambient = sun.extend(renderer.light_dir_ambient.w);
    }
    renderer.sun_angular_size = options.sun_size.unwrap_or(renderer.sun_angular_size);
    renderer.temporal = options.temporal.is_some();
    renderer.debug_view = options.debug_view;
    renderer.bent_normals |= options.bent_normals;
    renderer.reflections.enabled |= options.reflections;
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

/// `samples` as the frames that accumulate them and each frame's share, which the settings cap; rounded up to whole frames.
fn split_samples(samples: u32) -> (u32, u32) {
    let per_frame = samples.min(*SAMPLES_PER_PIXEL.end());
    (samples.div_ceil(per_frame), per_frame)
}

/// The mode's switches; the scene's sky visibility or, for a traced mode, the traced scene, so the first frame holds it.
/// Returns the frames to draw.
fn apply_mode(
    renderer: &mut ForwardRenderer,
    gpu: &GpuContext,
    options: &Options,
    scene: Arc<CpuScene>,
) -> anyhow::Result<u32> {
    renderer.sky_visibility = !options.open_sky;
    if let Some(distance) = options.shadow_distance {
        renderer.shadows.distance = distance;
    }
    if options.mode != ViewMode::PathTraced {
        renderer.set_sky_visibility_source(Arc::clone(&scene));
        renderer.finish_sky_visibility(gpu, Duration::from_secs(600));
    }
    set_mode(renderer, options.mode);
    if !renderer.render_mode.is_traced() {
        return Ok(1);
    }
    let defaults = TraceSettings::default();
    let (frames, samples_per_pixel) =
        split_samples(options.samples.unwrap_or(defaults.samples_per_pixel));
    renderer.trace_settings = TraceSettings {
        samples_per_pixel,
        max_bounces: options.bounces.unwrap_or(defaults.max_bounces),
        denoise: options.denoise,
        ..defaults
    };
    renderer.set_trace_source(scene);
    let built = renderer
        .tracer_mut()
        .finish_build(gpu, Duration::from_secs(600));
    anyhow::ensure!(built, "the traced scene: {:?}", renderer.trace_status());
    Ok(if options.mode == ViewMode::PathTraced {
        frames
    } else {
        1
    })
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
    let mut scene = load_gltf(&model)?;
    let sun = scene.take_sun();
    println!(
        "loaded {model}: {} primitives, {} triangles",
        scene.primitives.len(),
        scene.triangle_count()
    );

    let mut renderer = ForwardRenderer::new(&gpu, width, height);
    renderer.upload_scene(&gpu, &scene);
    if let Some(sun) = &sun {
        renderer.adopt_sun(sun);
    }
    if renderer.has_animations() {
        renderer.set_animation_time(0.0);
    }
    apply_look(&mut renderer, &gpu, &options)?;
    let frames = apply_mode(&mut renderer, &gpu, &options, Arc::new(scene))?
        .max(options.temporal.unwrap_or(1));

    let camera = camera_of(&options);
    let mut pixels = renderer.render_to_pixels(&gpu, width, height, &camera)?;
    for _ in 1..frames {
        pixels = renderer.render_to_pixels(&gpu, width, height, &camera)?;
    }
    if options.mode == ViewMode::PathTraced {
        println!("{} samples per pixel", renderer.accumulated_samples());
    }
    // Scene radiance for an `.hdr`, the displayed picture for the rest.
    if output.ends_with(".hdr") {
        let ((width, height), rgb) = renderer.read_linear_picture(&gpu)?;
        std::fs::write(&output, encode_hdr(width, height, &rgb)?)?;
    } else {
        image::save_buffer(&output, &pixels, width, height, image::ColorType::Rgba8)?;
    }
    println!("wrote {output} ({width}x{height})");
    Ok(())
}

#[cfg(test)]
mod tests {
    use kataglyphis_render_core::views::{ViewFile, ViewSun};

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
    fn the_sky_the_fog_and_the_sun_parse() {
        let options = parse(&["--atmosphere", "2", "--sun", "1,0.2,0", "--sun-size", "5"]).unwrap();
        assert_eq!(options.atmosphere, Some(2.0));
        assert_eq!(
            parse(&["--lut", "x.cube"]).unwrap().lut.as_deref(),
            Some("x.cube")
        );
        assert!(parse(&["--lut"]).is_err());
        assert_eq!(parse(&["--distance", "9"]).unwrap().distance, Some(9.0));
        assert_eq!(parse(&["--fog", "0.5"]).unwrap().fog, Some(0.5));
        assert_eq!(options.sun, Some(Vec3::new(1.0, 0.2, 0.0)));
        assert_eq!(options.sun_size, Some(5.0));
        assert!(parse(&["--sun", "1,2"]).is_err());
    }

    #[test]
    fn yaw_and_pitch_need_an_eye() {
        assert!(parse(&["--yaw", "-90"]).is_err());
        assert!(parse(&["--pitch", "5"]).is_err());
        assert!(parse(&["model.gltf", "out.png"]).is_ok());
    }

    #[test]
    fn a_mode_and_its_counts_parse_or_say_why_not() {
        let options =
            parse(&["--mode", "pathtraced", "--samples", "64", "--bounces", "5"]).unwrap();
        assert_eq!(options.mode, ViewMode::PathTraced);
        assert_eq!((options.samples, options.bounces), (Some(64), Some(5)));
        assert_eq!(split_samples(1), (1, 1));
        assert_eq!(split_samples(64), (1, 64));
        assert_eq!(split_samples(1000), (16, 64), "rounded up to whole frames");
        assert_eq!(parse(&[]).unwrap().mode, ViewMode::Forward);
        assert_eq!(parse(&["--temporal", "64"]).unwrap().temporal, Some(64));
        assert!(parse(&["--bent-normals"]).unwrap().bent_normals);
        assert!(parse(&["--reflections"]).unwrap().reflections);
        assert!(parse(&["--denoise"]).unwrap().denoise && !parse(&[]).unwrap().denoise);
        for bad in [["--mode", "raster"], ["--samples", "0"], ["--bounces", "x"]] {
            assert!(parse(&bad).is_err(), "{bad:?} parsed");
        }
    }

    #[test]
    fn a_view_says_what_its_options_would_and_later_ones_change_it() {
        let camera = ViewCamera {
            eye: [0.0, 6.0, 26.0],
            yaw_deg: -90.0,
            pitch_deg: -10.0,
            fov_y_deg: 50.0,
            near: 0.2,
            far: 300.0,
        };
        let gate = View {
            name: "gate".to_owned(),
            camera,
            sun: Some(ViewSun {
                toward: [0.0, 1.0, 0.5],
            }),
            mode: Some(ViewMode::RayTraced),
            seconds: View::SECONDS,
        };
        let mut plain = gate.clone();
        plain.name = "plain".to_owned();
        (plain.sun, plain.mode) = (None, None);
        let name = format!("kataglyphis-headless-{}.json", std::process::id());
        let path = std::env::temp_dir().join(name);
        let file = ViewFile::new("", vec![gate, plain]);
        std::fs::write(&path, file.to_json().unwrap()).unwrap();
        let path = path.to_str().unwrap();
        let options = parse(&["--view", path, "--fov", "40"]).unwrap();
        assert_eq!(options.mode, ViewMode::RayTraced);
        assert_eq!(options.sun, Some(Vec3::new(0.0, 1.0, 0.5)));
        let seen = camera_of(&options);
        assert!(seen.eye().distance(Vec3::new(0.0, 6.0, 26.0)) < 1e-4);
        assert_eq!((seen.fov_y_deg, seen.near, seen.far), (40.0, 0.2, 300.0));
        let named = format!("{path}#plain");
        let options = parse(&["--mode", "deferred", "--view", &named]).unwrap();
        assert_eq!((options.sun, options.mode), (None, ViewMode::Deferred));
        let unknown = format!("{path}#none");
        for bad in [&["--view"][..], &["--view", &unknown]] {
            assert!(parse(bad).is_err(), "{bad:?} parsed");
        }
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn a_debug_view_parses_by_name_or_lists_the_names() {
        assert_eq!(parse(&[]).unwrap().debug_view, DebugView::Off);
        let options = parse(&["--debug-view", "base-color"]).unwrap();
        assert_eq!(options.debug_view, DebugView::BaseColor);
        for bad in [&["--debug-view", "albedo"][..], &["--debug-view"]] {
            let error = parse(bad).err().expect("refused").to_string();
            assert!(error.contains("shadow-cascades, wireframe"), "{error}");
        }
    }

    #[test]
    fn the_orbit_puts_the_camera_back_at_the_eye() {
        let options = parse(&["--eye", "0,6,26", "--yaw", "-90", "--pitch", "-10"]).unwrap();
        let eye = camera_of(&options).eye();
        assert!(eye.distance(Vec3::new(0.0, 6.0, 26.0)) < 1e-4, "eye {eye}");
    }
}
