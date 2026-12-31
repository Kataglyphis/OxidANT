//! One frame: acquire, egui pass, its actions, the scene with the camera on the free rect, egui paint, present.

use kataglyphis_render_core::hdr_display::HdrSurface;
use winit::window::Window;

use super::{AppSignal, StudioApp};
use crate::context::{AcquireRetry, GpuContext};
use crate::render::forward::{readback, OutlinedPart};
use crate::render::gpu_memory::GpuMemory;
use crate::render::hdr_present::{HdrPresent, HDR_FORMAT};
use crate::render::render_scale::FrameCost;
use crate::render::texture::create_viewable_2d_texture;
use crate::render::tracer::RenderMode;
use crate::ui::editor::{
    EditorAction, EditorContext, RendererSettings, SceneStats, SceneStatus, PARTICLE_STEP_S,
};

/// Frames whose median frame time Auto reads when nothing is GPU-timed.
const AUTO_SCALE_WINDOW: usize = 15;

/// Auto-orbit turn rate until the first drag.
const AUTO_ORBIT_DEG_PER_S: f32 = 30.0;

/// One frame without a window: its size in pixels, its scale, its time and the input it receives.
#[derive(Clone, Debug)]
pub struct OffscreenFrame {
    pub size_px: [u32; 2],
    pub pixels_per_point: f32,
    pub now_s: f64,
    pub events: Vec<egui::Event>,
}

impl OffscreenFrame {
    /// What egui-winit would hand egui for a window of this size and scale.
    fn raw_input(&self) -> egui::RawInput {
        let [width, height] = self.size_px;
        let points = egui::vec2(width as f32, height as f32) / self.pixels_per_point;
        let mut raw = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, points)),
            time: Some(self.now_s),
            focused: true,
            events: self.events.clone(),
            ..Default::default()
        };
        let root = raw.viewports.entry(egui::ViewportId::ROOT).or_default();
        root.native_pixels_per_point = Some(self.pixels_per_point);
        raw
    }
}

/// egui lays out over the surface's asked size, not winit's: Chrome's device emulation reports a canvas in the host's pixels,
/// which left a phone's editor in the top left third of its three-times canvas.
fn fit_screen(raw: &mut egui::RawInput, requested: Option<(u32, u32)>, pixels_per_point: f32) {
    let Some((width, height)) = requested else {
        return;
    };
    if pixels_per_point.is_finite() && pixels_per_point > 0.0 {
        let points = egui::vec2(width as f32, height as f32) / pixels_per_point;
        raw.screen_rect = Some(egui::Rect::from_min_size(egui::Pos2::ZERO, points));
    }
}

impl StudioApp {
    /// Draws one frame and returns what the shell must do; a frame without a surface texture is skipped whole.
    pub fn frame(&mut self, window: &Window, now_s: f64) -> Vec<AppSignal> {
        if let Some(lost) = self.device_lost_signal() {
            return lost;
        }
        // Acquired before the egui pass, so a skipped frame never strands a font atlas delta.
        let frame = match self.gpu.acquire() {
            Ok(frame) => frame,
            Err(retry) => {
                // An occluded window asks again when it shows (`Occluded(false)`); every other failure next frame.
                if retry == AcquireRetry::NextFrame {
                    window.request_redraw();
                }
                return Vec::new();
            }
        };
        let size = [frame.texture.width(), frame.texture.height()];
        let mut raw = self.overlay.take_input(window);
        let points_per_pixel = self.overlay.context().zoom_factor() * window.scale_factor() as f32;
        fit_screen(&mut raw, self.gpu.requested_size(), points_per_pixel);
        let (mut output, signals) = self.pass(raw, now_s, size);
        let platform = std::mem::take(&mut output.platform_output);
        self.overlay.handle_platform_output(window, platform);
        // A surface the texture limit shrank is stretched over the window, so egui paints at the same shrink.
        output.pixels_per_point *= self.gpu.surface_scale();
        self.draw(&frame.texture, output);
        window.pre_present_notify();
        self.gpu.present(frame);
        window.request_redraw();
        signals
    }

    /// After a loss, no frame: [`AppSignal::DeviceLost`] once, then nothing, since every wgpu call would fail.
    fn device_lost_signal(&mut self) -> Option<Vec<AppSignal>> {
        if !self.gpu.is_lost() {
            return None;
        }
        let first = !std::mem::replace(&mut self.lost_reported, true);
        Some(if first {
            vec![AppSignal::DeviceLost]
        } else {
            Vec::new()
        })
    }

    /// One frame of scene and editor into an offscreen target, read back as tightly packed RGBA8 rows.
    pub fn render_offscreen(
        &mut self,
        frame: &OffscreenFrame,
    ) -> anyhow::Result<(Vec<u8>, Vec<AppSignal>)> {
        if self.gpu.is_lost() {
            anyhow::bail!("the GPU device was lost");
        }
        let (output, signals) = self.pass(frame.raw_input(), frame.now_s, frame.size_px);
        let [width, height] = frame.size_px;
        let usage = wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC;
        let twin = [self.ui_format];
        let views: &[wgpu::TextureFormat] = if self.ui_format == self.format {
            &[]
        } else {
            &twin
        };
        let texture = create_viewable_2d_texture(
            &self.gpu.device,
            Some("studio_offscreen"),
            (width, height),
            (self.format, usage),
            views,
        );
        self.draw(&texture, output);
        let pixels = readback::read_rgba8(&self.gpu, &texture, width, height)?;
        Ok((pixels, signals))
    }

    /// The editor pass between the renderer's settings read and written back; its rect becomes the camera's.
    fn pass(
        &mut self,
        raw: egui::RawInput,
        now_s: f64,
        surface_px: [u32; 2],
    ) -> (egui::FullOutput, Vec<AppSignal>) {
        // Recorded before the pass, so the editor is a pure function of what it is handed.
        self.frames.tick(now_s);
        self.poll_scene();
        let ctx = self.overlay.context();
        let delay = self.frames.double_click_delay_s();
        // A click's down, up and down reach egui a frame apart, so at software-rendering rates 0.3 s is never a double-click.
        ctx.options_mut(|options| options.input_options.max_double_click_delay = delay);
        let esc_armed = self.editor.esc_armed(ctx);
        let mut settings = RendererSettings::of(&self.renderer, &self.gpu);
        // What the last frame left, so a value the renderer clamps is one step and not two.
        let held = ctx.input(|input| input.pointer.any_down()) || ctx.egui_wants_keyboard_input();
        self.tools.history.observe(&settings.lasting(), held);
        self.device.hdr = self.gpu.hdr_surface().is_some();
        let mut stats = SceneStats::of(&self.renderer);
        let device = &self.gpu.device;
        stats.memory = self.memory.follow(self.editor.shows_memory(), now_s, || {
            GpuMemory::read(device)
        });
        let mut cx = EditorContext {
            settings: &mut settings,
            camera: &mut self.camera,
            fly_speed: &mut self.fly.speed,
            stats: &stats,
            frames: &self.frames,
            device: &self.device,
            model: self.model.as_ref(),
            scene: SceneStatus {
                picked: self.tools.part(&self.renderer),
                editable: self.renderer.editable_scene(),
                can_undo: self.tools.history.can_undo(),
                can_redo: self.tools.history.can_redo(),
                ..self.scene.status(&self.views)
            },
            caps: self.caps,
            surface_px,
        };
        let editor = &mut self.editor;
        let (output, editor_output) = self
            .overlay
            .run(raw, |ui| editor.show(ui, &mut cx, esc_armed));
        settings.apply(&mut self.renderer, &mut self.gpu);
        self.steer_render_scale(now_s);
        self.camera.viewport = editor_output.viewport;
        if editor_output.holds_pointer {
            self.controller.forget_pointers();
        }
        let signals = self.act(editor_output.actions);
        self.advance(now_s);
        (output, signals)
    }

    /// Does what the app does itself and hands the rest to the shell.
    pub(super) fn act(&mut self, actions: Vec<EditorAction>) -> Vec<AppSignal> {
        let mut signals = Vec::new();
        for action in actions {
            match action {
                EditorAction::LoadModel(row) => self.open_entry(row),
                // A frame the user asked for is an interaction: frame_scene ends the idle spin.
                EditorAction::FrameScene => self.frame_scene(),
                EditorAction::SaveView => self.save_view(),
                EditorAction::ShowView(row) => self.show_saved_view(row),
                EditorAction::RemoveView(row) => self.remove_view(row),
                EditorAction::ToggleFlight => self.toggle_flight(),
                EditorAction::Pick(ray) => self.pick(&ray),
                EditorAction::Undo => self.step_settings(true),
                EditorAction::Redo => self.step_settings(false),
                EditorAction::RestartParticles => self.renderer.restart_particles(),
                EditorAction::StepParticles => self.renderer.step_particles(PARTICLE_STEP_S),
                EditorAction::SavePreferences => self.save_preferences(),
                EditorAction::ForgetPreferences => self.forget_preferences(),
                EditorAction::Quit => signals.push(AppSignal::Quit),
                EditorAction::Screenshot => signals.push(AppSignal::Screenshot),
                EditorAction::SaveHdr => signals.push(AppSignal::SaveHdr),
                EditorAction::ReloadShaders => signals.push(AppSignal::ReloadShaders),
                EditorAction::UseAdapter(row) => signals.push(AppSignal::UseAdapter(row)),
            }
        }
        signals
    }

    /// Auto render scale on a raster frame: against the GPU's pass time where it is timed, else the median frame.
    fn steer_render_scale(&mut self, now_s: f64) {
        let settings = self.renderer.render_scale;
        let raster = self.renderer.drawn_mode() == RenderMode::Raster;
        if !settings.auto || !raster || self.is_loading() {
            return;
        }
        let gpu_ms = self.renderer.gpu_frame_ms();
        let cost = if gpu_ms > 0.0 {
            FrameCost::Gpu(gpu_ms)
        } else if let Some(ms) = self.frames.median_ms(AUTO_SCALE_WINDOW) {
            FrameCost::Frame(ms)
        } else {
            return;
        };
        if let Some(scale) = self.scaler.update(&settings, cost, now_s) {
            log::info!(
                "Auto render scale {:.2} -> {scale:.2} ({cost:?})",
                settings.scale
            );
            self.renderer.render_scale.scale = scale;
        }
    }

    /// The frame's time step: the fly camera's held keys, the idle spin, the animation and particle clocks and the clouds' wind.
    pub(super) fn advance(&mut self, now_s: f64) {
        let elapsed_s = now_s - *self.epoch_s.get_or_insert(now_s);
        let step_s = self.clock.tick_at(now_s);
        self.renderer.frame_delta_seconds = step_s;
        // A spinning camera starts the path tracer's mean over every frame, so picking it stops the spin as a drag does.
        if self.fly.is_engaged() || self.renderer.render_mode == RenderMode::PathTraced {
            self.controller.auto_orbit = false;
        }
        self.advance_flight(now_s);
        self.fly.advance(&mut self.camera, step_s);
        if self.controller.auto_orbit {
            self.camera.yaw_deg = auto_orbit_yaw(self.home.yaw_deg, elapsed_s);
        }
        self.renderer.advance_animation(step_s);
        self.renderer.advance_particles(step_s);
        self.renderer.cloud_time_seconds = elapsed_s;
    }

    /// The frame's view egui paints through, [`Overlay::format`].
    fn ui_view(&self, texture: &wgpu::Texture) -> wgpu::TextureView {
        texture.create_view(&wgpu::TextureViewDescriptor {
            format: Some(self.ui_format),
            ..Default::default()
        })
    }

    /// The line round the picked part, which belongs to the editor and goes with it.
    fn outlined(&self, pixels_per_point: f32) -> Option<OutlinedPart> {
        let outlined = self.tools.outlined(self.ui_format, pixels_per_point);
        outlined.filter(|_| self.editor.is_visible())
    }

    /// The scene into `target`, then the editor over it.
    fn draw(&mut self, target: &wgpu::Texture, output: egui::FullOutput) {
        let view = target.create_view(&wgpu::TextureViewDescriptor::default());
        // The texture says which it is: a switch reaches the surface a frame after the setting.
        if target.format() == HDR_FORMAT {
            return self.draw_hdr(&view, [target.width(), target.height()], output);
        }
        self.hdr = None;
        let (width, height) = (target.width(), target.height());
        let ui_view = self.ui_view(target);
        self.renderer.render_tonemapped(
            &self.gpu,
            &mut self.tonemap,
            &view,
            width,
            height,
            &self.camera,
        );
        let mut encoder = overlay_encoder(&self.gpu);
        let outlined = self.outlined(output.pixels_per_point);
        self.renderer.encode_outline(
            &self.gpu,
            &mut encoder,
            (&ui_view, self.ui_format, (width, height)),
            &self.camera,
            outlined.as_ref(),
        );
        self.overlay
            .paint(&self.gpu, &mut encoder, &ui_view, [width, height], output);
        self.gpu.queue.submit(Some(encoder.finish()));
    }

    /// The scene and the editor into pictures of their own, then both into `surface`.
    fn draw_hdr(&mut self, surface: &wgpu::TextureView, size: [u32; 2], output: egui::FullOutput) {
        let outlined = self.outlined(output.pixels_per_point);
        let gpu = &self.gpu;
        let ui_format = self.ui_format;
        let sdr_tonemap = &mut self.tonemap;
        let hdr = self.hdr.get_or_insert_with(|| {
            sdr_tonemap.release_inputs();
            HdrPresent::new(gpu, ui_format, size)
        });
        hdr.resize(gpu, size);
        let settings = gpu.hdr();
        hdr.tonemap.set_hdr_peak(settings.peak_over_white());
        let scene = hdr.scene();
        self.renderer.render_tonemapped(
            gpu,
            &mut hdr.tonemap,
            &scene,
            size[0],
            size[1],
            &self.camera,
        );
        let mut encoder = overlay_encoder(gpu);
        hdr.clear_editor(&mut encoder);
        self.renderer.encode_outline(
            gpu,
            &mut encoder,
            (hdr.editor(), ui_format, (size[0], size[1])),
            &self.camera,
            outlined.as_ref(),
        );
        self.overlay
            .paint(gpu, &mut encoder, hdr.editor(), size, output);
        let white = settings.surface_white(gpu.hdr_surface().unwrap_or(HdrSurface::Scrgb));
        hdr.encode(&gpu.queue, &mut encoder, surface, white);
        gpu.queue.submit(Some(encoder.finish()));
    }
}

fn overlay_encoder(gpu: &GpuContext) -> wgpu::CommandEncoder {
    gpu.device
        .create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("overlay_encoder"),
        })
}

/// The idle spin's yaw `elapsed_s` after it began, wrapped in f64: f32 degrees step visibly after a few hours.
fn auto_orbit_yaw(home_yaw_deg: f32, elapsed_s: f64) -> f32 {
    let yaw = f64::from(home_yaw_deg) + elapsed_s * f64::from(AUTO_ORBIT_DEG_PER_S);
    yaw.rem_euclid(360.0) as f32
}

#[cfg(test)]
pub(in crate::app) mod tests {
    use kataglyphis_render_core::particles;

    use super::*;
    use crate::app::HostCaps;

    #[test]
    fn egui_covers_the_surface_asked_for_whatever_the_window_reports() {
        // An emulated phone: winit says 844 x 333 pixels at a scale of 3, the canvas is asked at 2532 x 999.
        let mut raw = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(281.3, 111.0),
            )),
            ..Default::default()
        };
        fit_screen(&mut raw, Some((2532, 999)), 3.0);
        assert_eq!(
            raw.screen_rect.map(|r| r.size()),
            Some(egui::vec2(844.0, 333.0))
        );
        let before = raw.screen_rect;
        fit_screen(&mut raw, None, 3.0);
        fit_screen(&mut raw, Some((2532, 999)), 0.0);
        assert_eq!(
            raw.screen_rect, before,
            "no size asked or no scale keeps what egui-winit said"
        );
    }
    use crate::app::scene_meta::SceneMeta;
    use crate::render::fxaa::FxaaMode;
    use crate::render::ibl::half_to_f32;
    use crate::render::playback::Playback;
    use crate::scene::camera::OrbitCamera;
    use crate::scene::viewport::SceneViewport;
    use crate::{load_gltf, GpuContext};
    use kataglyphis_render_core::hdr_display::HdrSettings;

    pub(in crate::app) fn studio() -> Option<StudioApp> {
        studio_of("cube_on_plane.gltf")
    }

    fn studio_of(asset: &str) -> Option<StudioApp> {
        studio_in(asset, wgpu::TextureFormat::Rgba8UnormSrgb)
    }

    fn studio_in(asset: &str, format: wgpu::TextureFormat) -> Option<StudioApp> {
        let gpu = GpuContext::headless_or_skip()?;
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../assets/tests/assets")
            .join(asset);
        let scene = load_gltf(&path).expect("the test scene loads");
        let caps = HostCaps {
            quit: true,
            screenshot: true,
            hot_reload: true,
            relaunch: true,
            vsync: true,
            touch: false,
        };
        Some(StudioApp::headless(
            gpu,
            &scene,
            OrbitCamera::default(),
            caps,
            format,
        ))
    }

    /// `destroy` fires the device-lost callback with reason `Destroyed`; nothing is submitted after it.
    #[test]
    fn a_lost_device_stops_the_frames_and_says_so_once() {
        let Some(mut app) = studio() else { return };
        assert!(app.render_offscreen(&frame(0.0, Vec::new())).is_ok());
        assert!(!app.gpu.is_lost());
        app.gpu.device.destroy();
        let _ = app.gpu.device.poll(wgpu::PollType::wait_indefinitely());
        assert!(
            app.gpu.is_lost(),
            "destroy must reach the device-lost callback"
        );
        let err = app.render_offscreen(&frame(0.1, Vec::new())).unwrap_err();
        assert!(err.to_string().contains("lost"), "{err:#}");
        assert_eq!(app.device_lost_signal(), Some(vec![AppSignal::DeviceLost]));
        assert_eq!(
            app.device_lost_signal(),
            Some(Vec::new()),
            "once, then nothing"
        );
    }

    pub(in crate::app) fn frame(now_s: f64, events: Vec<egui::Event>) -> OffscreenFrame {
        OffscreenFrame {
            size_px: [800, 450],
            pixels_per_point: 1.0,
            now_s,
            events,
        }
    }

    /// One frame as [`StudioApp::render_offscreen`] draws it, into an HDR surface's format, as linear RGBA.
    fn hdr_frame(app: &mut StudioApp, frame: &OffscreenFrame) -> Vec<[f32; 4]> {
        let (output, _) = app.pass(frame.raw_input(), frame.now_s, frame.size_px);
        let usage = wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC;
        let size = (frame.size_px[0], frame.size_px[1]);
        let target =
            create_viewable_2d_texture(&app.gpu.device, None, size, (HDR_FORMAT, usage), &[]);
        app.draw(&target, output);
        let halves = readback::read_rgba16f(&app.gpu, &target).expect("reads back");
        let texels = halves.as_chunks::<4>().0.iter();
        texels.map(|texel| texel.map(half_to_f32)).collect()
    }

    /// Below the knee an HDR surface shows the SDR frame at paper white's nits, above it brighter, and the editor as it is.
    #[test]
    fn an_hdr_surface_shows_the_same_frame_with_room_above_white() {
        let Some(mut app) = studio() else { return };
        app.renderer.dither = false;
        app.renderer.fxaa = FxaaMode::Off;
        app.renderer.exposure_ev = 0.0;
        // The profiler prints new times each frame, and the chip over the scene lets highlights through.
        app.editor_mut().set_visible(false);
        app.gpu.set_hdr(HdrSettings {
            enabled: true,
            paper_white: 200.0,
            peak: 1000.0,
        });
        for step in 0..3 {
            app.render_offscreen(&frame(f64::from(step) / 60.0, Vec::new()))
                .expect("renders");
        }
        let still = frame(2.0 / 60.0, Vec::new());
        let (sdr, _) = app.render_offscreen(&still).expect("renders");
        let hdr = hdr_frame(&mut app, &still);
        let decode = |code: u8| {
            let c = f32::from(code) / 255.0;
            if c < 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        let (mut same, mut brighter) = (0, 0);
        for (codes, shown) in sdr.as_chunks::<4>().0.iter().zip(&hdr) {
            let linear = [0, 1, 2].map(|c| decode(codes[c]));
            // scRGB's 1 is 80 nits, so paper white at 200 nits is 2.5.
            let shown = [0, 1, 2].map(|c| shown[c] / 2.5);
            let peak = linear.iter().copied().fold(0.0, f32::max);
            if peak < 0.49 {
                for (a, b) in linear.iter().zip(shown) {
                    assert!((a - b).abs() < 0.012, "SDR {linear:?}, HDR {shown:?}");
                }
                same += 1;
            } else if peak > 0.8 && shown.iter().any(|c| *c > 1.05) {
                brighter += 1;
            }
            assert!(shown.iter().all(|c| *c <= 5.01), "past the peak: {shown:?}");
        }
        assert!(same > 50_000, "{same} pixels below the knee");
        assert!(brighter > 200, "{brighter} highlights above paper white");
        app.editor_mut().set_visible(true);
        let shown = hdr_frame(&mut app, &still);
        let panel = crate::ui::palette::PANEL.to_array();
        for (c, code) in panel[..3].iter().enumerate() {
            let menu_bar = shown[14 * 800 + 4][c] / 2.5;
            assert!(
                (menu_bar - decode(*code)).abs() < 0.004,
                "the menu bar is the panel colour at paper white: {menu_bar}"
            );
        }
        app.render_offscreen(&still).expect("SDR again");
        assert!(app.hdr.is_none(), "an SDR surface keeps no HDR pictures");
    }

    fn f1() -> Vec<egui::Event> {
        [true, false]
            .map(|pressed| egui::Event::Key {
                key: egui::Key::F1,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            })
            .to_vec()
    }

    #[test]
    fn an_offscreen_frame_paints_the_editor_and_centres_the_camera_on_the_scene() {
        let Some(mut app) = studio() else {
            return;
        };
        for step in 0..2 {
            app.render_offscreen(&frame(f64::from(step) / 60.0, Vec::new()))
                .expect("renders");
        }
        let (pixels, signals) = app
            .render_offscreen(&frame(2.0 / 60.0, Vec::new()))
            .expect("renders");
        assert!(signals.is_empty());
        assert_eq!(pixels.len(), 800 * 450 * 4);
        // 800 points drop the scene dock; menu bar 29, status bar 23, the inspector at its 320-point cap, profiler 172.
        let expected = SceneViewport {
            x0: 0.0,
            y0: 29.0 / 450.0,
            x1: 480.0 / 800.0,
            y1: (450.0 - 23.0 - 172.0) / 450.0,
        };
        assert_eq!(app.camera.viewport, expected);
        let pixel = |x: usize, y: usize| {
            let at = (y * 800 + x) * 4;
            [pixels[at], pixels[at + 1], pixels[at + 2]]
        };
        let panel = crate::ui::palette::PANEL.to_array();
        let near = |rgb: [u8; 3]| rgb.iter().zip(panel).all(|(a, b)| a.abs_diff(b) <= 1);
        assert!(
            near(pixel(4, 14)),
            "the menu bar is the panel colour: {:?}",
            pixel(4, 14)
        );
        assert!(!near(pixel(200, 200)), "the scene shows through");
    }

    /// The menu bar's rows of the third offscreen frame in `format`.
    fn menu_bar_in(format: wgpu::TextureFormat) -> Option<Vec<u8>> {
        let mut app = studio_in("cube_on_plane.gltf", format)?;
        let mut pixels = Vec::new();
        for step in 0..3 {
            pixels = app
                .render_offscreen(&frame(f64::from(step) / 60.0, Vec::new()))
                .expect("renders")
                .0;
        }
        pixels.truncate(800 * 29 * 4);
        Some(pixels)
    }

    /// Text over the panel on the sRGB target matches the browser's linear canvas: egui blends its coverage in sRGB on both.
    #[test]
    fn editor_text_on_an_srgb_target_weighs_what_it_does_on_a_linear_one() {
        let Some(srgb) = menu_bar_in(wgpu::TextureFormat::Rgba8UnormSrgb) else {
            return;
        };
        let linear = menu_bar_in(wgpu::TextureFormat::Rgba8Unorm).expect("the adapter exists");
        let panel = crate::ui::palette::PANEL.to_array();
        let ink = |pixels: &[u8]| -> u64 {
            let texels = pixels.as_chunks::<4>().0;
            let lift = texels
                .iter()
                .flat_map(|px| (0..3).map(move |c| px[c].abs_diff(panel[c])));
            lift.map(u64::from).sum()
        };
        let worst = srgb.iter().zip(&linear).map(|(a, b)| a.abs_diff(*b)).max();
        let (ink_srgb, ink_linear) = (ink(&srgb), ink(&linear));
        eprintln!(
            "menu bar ink: {ink_srgb} on sRGB, {ink_linear} on linear; worst texel {worst:?}"
        );
        assert!(
            ink_linear > 20_000,
            "the menu bar shows too little text to compare"
        );
        assert!(
            worst <= Some(2),
            "a menu bar texel differs by {worst:?} levels between the targets"
        );
    }

    #[test]
    fn the_clouds_wind_follows_the_app_clock_from_its_first_frame() {
        let Some(mut app) = studio() else {
            return;
        };
        app.render_offscreen(&frame(100.0, Vec::new()))
            .expect("renders");
        assert_eq!(app.renderer.cloud_time_seconds, 0.0);
        app.render_offscreen(&frame(102.5, Vec::new()))
            .expect("renders");
        assert_eq!(app.renderer.cloud_time_seconds, 2.5);
        assert_ne!(
            app.renderer.clouds.wind,
            glam::Vec3::ZERO,
            "the app's clouds drift by default"
        );
    }

    #[test]
    fn a_path_traced_pick_stops_the_idle_spin() {
        let Some(mut app) = studio() else {
            return;
        };
        app.render_offscreen(&frame(0.0, Vec::new()))
            .expect("renders");
        let spinning = app.camera.yaw_deg;
        app.render_offscreen(&frame(0.5, Vec::new()))
            .expect("renders");
        assert_ne!(app.camera.yaw_deg, spinning, "the camera spins while idle");
        app.renderer.render_mode = RenderMode::PathTraced;
        let stopped = app.camera.yaw_deg;
        app.render_offscreen(&frame(1.0, Vec::new()))
            .expect("renders");
        assert_eq!(
            app.camera.yaw_deg, stopped,
            "the spin restarts the mean every frame"
        );
    }

    /// The profiler's pass rows scroll, so the scene rect stays put while a traced frame times fewer passes than raster:
    /// a rect that moved as rows left would restart the path tracer's mean every frame until the docks settled.
    #[test]
    fn a_mode_switch_keeps_the_scene_rect_so_the_path_tracers_mean_keeps_growing() {
        let Some(mut app) = studio() else {
            return;
        };
        let mut now_s = 0.0;
        let mut step = |app: &mut StudioApp| {
            let shot = OffscreenFrame {
                size_px: [1600, 900],
                ..frame(now_s, Vec::new())
            };
            now_s += 1.0 / 60.0;
            app.render_offscreen(&shot).expect("renders");
            (
                app.camera.viewport,
                SceneStats::of(&app.renderer).gpu_passes.len(),
            )
        };
        let mut raster = (SceneViewport::FULL, 0);
        for _ in 0..8 {
            raster = step(&mut app);
        }
        app.renderer.render_mode = RenderMode::PathTraced;
        app.renderer.trace_settings.samples_per_pixel = 1;
        app.renderer.trace_settings.max_bounces = 1;
        let built = app
            .renderer
            .tracer_mut()
            .finish_build(&app.gpu, std::time::Duration::from_secs(120));
        assert!(built, "{:?}", app.trace_status());
        // Its grid restarts the mean once when it arrives, on a slow run in the middle of the frames below.
        assert!(app
            .renderer
            .finish_sky_visibility(&app.gpu, std::time::Duration::from_secs(120)));
        let mut traced = raster;
        // Past the timing window, so the raster passes' rows have left the profiler.
        for frame in 1..=40u64 {
            traced = step(&mut app);
            assert_eq!(traced.0, raster.0, "frame {frame} moved the scene rect");
            assert_eq!(
                app.renderer.accumulated_samples(),
                frame,
                "the mean restarted"
            );
        }
        assert!(
            raster.1 > traced.1,
            "the profiler lists {} passes in both modes",
            raster.1
        );
    }

    #[test]
    fn f1_gives_the_camera_the_whole_frame_and_back() {
        let Some(mut app) = studio() else {
            return;
        };
        app.render_offscreen(&frame(0.0, Vec::new()))
            .expect("renders");
        app.render_offscreen(&frame(0.1, f1())).expect("renders");
        assert_eq!(app.camera.viewport, SceneViewport::FULL);
        assert!(!app.editor().is_visible());
        app.render_offscreen(&frame(0.2, f1())).expect("renders");
        assert_ne!(app.camera.viewport, SceneViewport::FULL);
    }

    #[test]
    fn the_idle_spin_turns_smoothly_after_days_of_uptime() {
        // Twelve days in, f32 seconds are 1/8 s apart: a 144 Hz spin would stall, then jump 3.75 degrees.
        let base = f64::from(1u32 << 20);
        let yaws: Vec<f32> = (0..8)
            .map(|k| auto_orbit_yaw(45.0, base + f64::from(k) / 144.0))
            .collect();
        for pair in yaws.windows(2) {
            let step = (pair[1] - pair[0]).rem_euclid(360.0);
            assert!(
                (step - AUTO_ORBIT_DEG_PER_S / 144.0).abs() < 1e-3,
                "{yaws:?}"
            );
        }
        assert_eq!(auto_orbit_yaw(45.0, 0.0), 45.0);
        assert_eq!(auto_orbit_yaw(350.0, 1.0), 20.0);
        // Negative control: the old f32 seconds and degrees repeat a frame's yaw.
        let old: Vec<f32> = (0..8)
            .map(|k| 45.0 + (base + f64::from(k) / 144.0) as f32 * AUTO_ORBIT_DEG_PER_S)
            .collect();
        assert!(old.windows(2).any(|pair| pair[1] == pair[0]), "{old:?}");
    }

    #[test]
    fn the_animation_clock_keeps_its_fraction_after_days_of_uptime() {
        let Some(mut app) = studio_of("cube_animated.gltf") else {
            return;
        };
        // Twelve days in, f32 seconds are 1/8 s apart: frames at 144 Hz posed the slide's cube alike.
        app.epoch_s = Some(0.0);
        let base = f64::from(1u32 << 20);
        let lefts: Vec<f32> = (0..4)
            .map(|k| {
                app.advance(base + f64::from(k) / 144.0);
                app.renderer
                    .scene_bounds()
                    .expect("the cube has bounds")
                    .0
                    .x
            })
            .collect();
        for pair in lefts.windows(2) {
            // The cube slides 1.5 m/s, about 10 mm a frame.
            let step = pair[1] - pair[0];
            assert!((step - 1.5 / 144.0).abs() < 1e-3, "{lefts:?}");
        }
    }

    #[test]
    fn a_paused_clip_holds_its_pose_and_a_new_scene_plays_its_own_from_the_start() {
        let Some(mut app) = studio_of("cube_animated.gltf") else {
            return;
        };
        let left = |app: &StudioApp| app.renderer.scene_bounds().expect("bounds").0.x;
        app.advance(0.0);
        app.advance(0.1);
        let playing = left(&app);
        app.renderer.playback.playing = false;
        app.advance(0.2);
        assert_eq!(left(&app), playing, "paused");
        app.renderer.playback.time_s = 1.0;
        app.advance(0.3);
        // The 2 s clip slides the unit cube's centre from -1.5 to 1.5.
        assert!((left(&app) + 0.5).abs() < 1e-5, "scrubbed to the middle");
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../assets/tests/assets/cube_animated.gltf");
        app.upload(&load_gltf(path).expect("loads"), SceneMeta::default());
        assert_eq!(app.renderer.playback, Playback::default());
    }

    #[test]
    fn the_particle_clock_runs_pauses_and_steps_and_a_load_drops_the_emitters() {
        let Some(mut app) = studio() else {
            return;
        };
        let sparks = particles::Emitter {
            rate: 100.0,
            ..particles::Emitter::sparks(glam::Vec3::ZERO, 1.0)
        };
        app.renderer.particles.emitters.push(sparks);
        let mut now = 0.0;
        let mut alive = |app: &mut StudioApp, step_s: f64| {
            now += step_s;
            app.render_offscreen(&frame(now, Vec::new()))
                .expect("renders");
            let (slots, drawn) = app.renderer.read_particles(&app.gpu).expect("reads back");
            assert_eq!(
                slots.iter().filter(|p| p.is_alive()).count(),
                drawn as usize
            );
            drawn
        };
        alive(&mut app, 0.0);
        let first = alive(&mut app, 0.1);
        assert!((9..=11).contains(&first), "{first} born in 0.1 s");
        app.renderer.particles.playing = false;
        assert_eq!(alive(&mut app, 0.1), first, "paused");
        app.act(vec![EditorAction::StepParticles]);
        let stepped = alive(&mut app, 0.1);
        assert!((1..=2).contains(&(stepped - first)), "a step of a 60th");
        app.act(vec![EditorAction::RestartParticles]);
        assert_eq!(alive(&mut app, 0.1), 0);
        app.renderer
            .upload_scene(&app.gpu, &crate::scene::CpuScene::default());
        assert!(app.renderer.particles.emitters.is_empty());
    }

    #[test]
    fn held_keys_fly_the_camera_and_end_the_idle_spin() {
        use crate::scene::fly::{FlyInput, FlyKey};
        let Some(mut app) = studio() else {
            return;
        };
        app.render_offscreen(&frame(0.0, Vec::new()))
            .expect("renders");
        let target = app.camera.target;
        let w = FlyInput::Key {
            key: FlyKey::Forward,
            pressed: true,
        };
        app.fly.handle(w, false, &mut app.camera);
        app.render_offscreen(&frame(0.05, Vec::new()))
            .expect("renders");
        assert!(!app.controller.auto_orbit);
        let flown = app.camera.target.distance(target);
        assert!(
            (flown - app.fly_speed() * 0.05).abs() < 1e-4,
            "flew {flown} at {} units/s",
            app.fly_speed()
        );
    }

    #[test]
    fn framing_brings_the_camera_home_and_fits_the_fly_speed_to_the_scene() {
        let Some(mut app) = studio() else {
            return;
        };
        let framing = app.scene_framing().cloned().expect("the cube is framed");
        let expected = framing.fly_speed;
        assert_eq!(
            app.fly_speed(),
            expected,
            "the speed fits the scene from the start"
        );
        assert_eq!(
            expected,
            crate::scene::fly::speed_for_bounds(app.renderer.scene_bounds()),
            "a bounds fit flies a quarter of the diagonal per second"
        );
        assert_ne!(expected, crate::scene::fly::DEFAULT_SPEED);
        app.fly.speed = 123.0;
        app.camera.target = glam::Vec3::splat(50.0);
        app.camera.viewport = SceneViewport {
            x0: 0.2,
            ..SceneViewport::FULL
        };
        let signals = app.act(vec![
            EditorAction::FrameScene,
            EditorAction::Quit,
            EditorAction::Screenshot,
            EditorAction::SaveHdr,
            EditorAction::ReloadShaders,
            EditorAction::UseAdapter(1),
        ]);
        let shell = [
            AppSignal::Quit,
            AppSignal::Screenshot,
            AppSignal::SaveHdr,
            AppSignal::ReloadShaders,
            AppSignal::UseAdapter(1),
        ];
        assert_eq!(signals, shell);
        assert_eq!(app.camera.target, framing.camera.target);
        assert_eq!(
            app.camera.viewport.x0, 0.2,
            "the docks still frame the view"
        );
        assert_eq!(app.fly_speed(), expected);
        assert_eq!(app.controller.radius_range, framing.radius_range);
        assert!(
            !app.controller.auto_orbit,
            "a frame asked for ends the idle spin"
        );
    }
}
