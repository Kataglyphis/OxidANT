//! The path tracer's denoiser on a real adapter: how much closer it brings a young picture to its grown mean, what it keeps
//! of the last view, and that it leaves alone what it must not touch.

use std::sync::Arc;
use std::time::Duration;

use glam::Vec4;
use kataglyphis_webgpu_renderer::render::ibl::half_to_f32;
use kataglyphis_webgpu_renderer::render::tracer::{RenderMode, TraceSettings};
use kataglyphis_webgpu_renderer::{load_gltf, ForwardRenderer, GpuContext, OrbitCamera};

const SIZE: u32 = 96;

/// The cube on its plane, path-traced in a flat sky with the sun low beside it.
struct Rig {
    gpu: GpuContext,
    renderer: ForwardRenderer,
    camera: OrbitCamera,
}

impl Rig {
    fn new() -> Option<Self> {
        let gpu = GpuContext::headless_or_skip()?;
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../assets/tests/assets/cube_on_plane.gltf");
        let scene = load_gltf(&path).expect("loads");
        let mut renderer = ForwardRenderer::new(&gpu, SIZE, SIZE);
        renderer.upload_scene(&gpu, &scene);
        renderer.set_trace_source(Arc::new(scene));
        renderer.bloom_strength = 0.0;
        renderer.light_dir_ambient = Vec4::new(-1.0, 0.7, -0.3, 0.6);
        renderer.render_mode = RenderMode::PathTraced;
        let built = renderer
            .tracer_mut()
            .finish_build(&gpu, Duration::from_secs(120));
        assert!(built, "{:?}", renderer.trace_status());
        let camera = OrbitCamera {
            radius: 6.0,
            pitch_deg: 40.0,
            ..OrbitCamera::default()
        };
        Some(Self {
            gpu,
            renderer,
            camera,
        })
    }

    /// The HDR picture after `frames` more frames of `per_frame` samples.
    fn picture(&mut self, denoise: bool, per_frame: u32, frames: u32) -> Vec<[f32; 3]> {
        self.renderer.trace_settings = TraceSettings {
            samples_per_pixel: per_frame,
            max_bounces: 4,
            denoise,
            ..TraceSettings::default()
        };
        for _ in 0..frames {
            self.renderer
                .render_to_pixels(&self.gpu, SIZE, SIZE, &self.camera)
                .expect("renders");
        }
        let bits = self
            .renderer
            .read_hdr_target(&self.gpu)
            .expect("reads back");
        bits.as_chunks::<4>()
            .0
            .iter()
            .map(|p| [half_to_f32(p[0]), half_to_f32(p[1]), half_to_f32(p[2])])
            .collect()
    }
}

/// The root of the mean squared difference of two pictures' channels.
fn error(a: &[[f32; 3]], b: &[[f32; 3]]) -> f32 {
    error_where(a, b, |_| true)
}

/// [`error`] over the pixels that `counts` takes.
fn error_where(a: &[[f32; 3]], b: &[[f32; 3]], counts: impl Fn(usize) -> bool) -> f32 {
    let squares: Vec<f32> = (0..a.len())
        .filter(|&pixel| counts(pixel))
        .flat_map(|pixel| [0, 1, 2].map(|c| (a[pixel][c] - b[pixel][c]).powi(2)))
        .collect();
    (squares.iter().sum::<f32>() / squares.len() as f32).sqrt()
}

/// Whether a pixel of `picture` looks like all those around it: no edge runs beside it.
fn inside(picture: &[[f32; 3]], pixel: usize) -> bool {
    let size = SIZE as i32;
    let (x, y) = (pixel as i32 % size, pixel as i32 / size);
    (0..9).all(|i| {
        let near = |at: i32| at.clamp(0, size - 1);
        let other = near(y + i / 3 - 1) * size + near(x + i % 3 - 1);
        (0..3).all(|c| (picture[other as usize][c] - picture[pixel][c]).abs() < 0.08)
    })
}

#[test]
fn a_young_picture_comes_closer_to_its_grown_mean() {
    let Some(mut rig) = Rig::new() else { return };
    let grown = rig.picture(false, 64, 32);
    let raw = error(&rig.picture(false, 4, 1), &grown);
    let denoised = error(&rig.picture(true, 4, 1), &grown);
    eprintln!("4 samples: {raw:.4} raw, {denoised:.4} denoised");
    assert!(denoised < 0.6 * raw, "{denoised} against {raw}");
}

/// The filter must not cost the edges more than it brings the surfaces, where a mean already has its edges.
#[test]
fn a_growing_picture_is_never_worse_for_the_filter() {
    let Some(mut rig) = Rig::new() else { return };
    let grown = rig.picture(false, 64, 32);
    for samples in [16, 64] {
        let raw = error(&rig.picture(false, samples, 1), &grown);
        let denoised = error(&rig.picture(true, samples, 1), &grown);
        eprintln!("{samples} samples: {raw:.4} raw, {denoised:.4} denoised");
        assert!(denoised < raw, "{samples}: {denoised} against {raw}");
    }
}

#[test]
fn a_grown_mean_passes_nearly_unchanged() {
    let Some(mut rig) = Rig::new() else { return };
    let raw = rig.picture(false, 64, 32);
    let off = error(&rig.picture(true, 64, 32), &raw);
    let noise = error(&rig.picture(false, 4, 1), &raw);
    eprintln!("2048 samples: {off:.5} off the raw mean, where 4 samples are {noise:.4} off");
    assert!(off < 0.05 * noise, "{off} against {noise}");
}

/// A camera that moves keeps what it found: on the surfaces the new view's first frame beats one that starts from nothing.
/// Which surfaces share an edge's pixels one sample cannot tell, whatever the views before knew of their light.
#[test]
fn the_last_views_help_the_next_one() {
    let Some(mut rig) = Rig::new() else { return };
    let last = rig.camera.yaw_deg + 6.0;
    rig.camera.yaw_deg = last;
    let grown = rig.picture(false, 64, 32);
    let on_surfaces = |picture: &[[f32; 3]]| error_where(picture, &grown, |p| inside(&grown, p));
    let fresh = on_surfaces(&rig.picture(true, 1, 1));
    for step in 0..=12u8 {
        rig.camera.yaw_deg = last - 6.0 + 0.5 * f32::from(step);
        rig.picture(true, 1, 1);
    }
    let moved = on_surfaces(&rig.picture(true, 1, 0));
    eprintln!("one sample: {fresh:.4} from nothing, {moved:.4} after 12 views");
    // Mesa measures 0.70 and Direct3D 12's WARP 0.72; without the views before it is 1.
    assert!(moved < 0.8 * fresh, "{moved} against {fresh}");
}

/// Another light makes the last view's light wrong, so the picture is the one a new renderer would draw.
#[test]
fn another_light_leaves_no_trace_of_the_last() {
    let Some(mut rig) = Rig::new() else { return };
    let light = rig.renderer.light_dir_ambient;
    let alone = rig.picture(true, 2, 1);
    rig.renderer.light_dir_ambient = Vec4::new(1.0, 0.3, 0.6, 0.6);
    rig.picture(true, 2, 4);
    rig.renderer.light_dir_ambient = light;
    assert!(
        rig.picture(true, 2, 1) == alone,
        "the other light's picture shows"
    );
}

/// Where the device holds the mean but not the denoiser's pictures, the raw mean is drawn.
#[test]
fn a_device_too_small_for_the_denoiser_draws_the_raw_mean() {
    let Some(mut rig) = Rig::new() else { return };
    let raw = rig.picture(false, 2, 1);
    assert!(rig.picture(true, 2, 1) != raw, "the denoiser did nothing");
    assert!(rig.renderer.denoises());
    rig.renderer
        .cap_accumulation_bytes(u64::from(SIZE * SIZE) * 16);
    assert!(!rig.renderer.denoises());
    assert!(rig.picture(true, 2, 1) == raw, "not the raw mean");
    assert_eq!(rig.renderer.drawn_mode(), RenderMode::PathTraced);
}
