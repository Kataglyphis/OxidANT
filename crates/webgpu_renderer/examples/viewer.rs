//! The Studio editor: `cargo run -p kataglyphis_webgpu_renderer --example viewer [model] [--adapter <name>]
//! [--view <file>#<name>] [--no-preferences]`; without a model the fetched Colosseum, without a view the scene's own, and
//! unless told otherwise with the settings the user saved as their defaults.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

use winit::application::ApplicationHandler;
use winit::event::{DeviceEvent, DeviceId, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::window::{Window, WindowId};

use kataglyphis_assets::hdr_export::encode_hdr;
use kataglyphis_render_core::preference_book::user_folder;
use kataglyphis_render_core::views::View;
use kataglyphis_webgpu_renderer::adapter::{
    first_positional, relaunch_args, split_adapter_arg, split_switch, split_value_arg,
    AdapterRequest, AdapterRow,
};
use kataglyphis_webgpu_renderer::app::discovery::{native_startup, skybox_dir, COLOR_LUT};
use kataglyphis_webgpu_renderer::app::library::EMBEDDED_SCENES;
use kataglyphis_webgpu_renderer::app::loader::load_options_from_env;
use kataglyphis_webgpu_renderer::asset::gltf_loader::load_gltf_slice_with;
use kataglyphis_webgpu_renderer::render::forward::ShaderSources;
use kataglyphis_webgpu_renderer::render::shot;
use kataglyphis_webgpu_renderer::ui::ModelSource;
use kataglyphis_webgpu_renderer::{
    AppSignal, GpuContext, HostCaps, Notice, OrbitCamera, StudioApp,
};

/// The C++ editor's start size, in logical pixels.
const WINDOW_SIZE: winit::dpi::LogicalSize<u32> = winit::dpi::LogicalSize::new(1600, 900);

/// The first free `screenshots/screenshot-NNN.<extension>`; the folder is made.
fn next_file(extension: &str) -> PathBuf {
    let dir = Path::new("screenshots");
    let _ = std::fs::create_dir_all(dir);
    (0..)
        .map(|index| dir.join(format!("screenshot-{index:03}.{extension}")))
        .find(|path| !path.exists())
        .expect("a free number")
}

/// What the command line asks for.
struct Asked {
    /// The model, first in the startup chain.
    model_path: Option<PathBuf>,
    /// `--adapter`, over `KATAGLYPHIS_ADAPTER`.
    adapter: Option<String>,
    /// `--view`, shown once its scene is loaded.
    view: Option<View>,
    /// Not `--no-preferences`: start from the user's own defaults.
    preferences: bool,
}

struct Viewer {
    asked: Asked,
    window: Option<Arc<Window>>,
    app: Option<StudioApp>,
    started: Instant,
    frame: u64,
    shader_mtimes: Vec<(PathBuf, std::time::SystemTime)>,
    /// The GPU device was lost, so the viewer exits with a failure, as C++ ends its run.
    device_lost: bool,
}

fn shader_paths() -> Vec<PathBuf> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/shaders");
    ShaderSources::FILES.map(|file| dir.join(file)).to_vec()
}

fn shader_mtimes() -> Vec<(PathBuf, std::time::SystemTime)> {
    shader_paths()
        .into_iter()
        .filter_map(|p| {
            let mtime = std::fs::metadata(&p).and_then(|m| m.modified()).ok()?;
            Some((p, mtime))
        })
        .collect()
}

impl Viewer {
    fn new(asked: Asked) -> Self {
        Self {
            asked,
            window: None,
            app: None,
            started: Instant::now(),
            frame: 0,
            shader_mtimes: shader_mtimes(),
            device_lost: false,
        }
    }

    /// Hot shader reload; invalid WGSL keeps the previous pipelines running.
    fn reload_shaders(&mut self) {
        let Some(app) = self.app.as_mut() else {
            return;
        };
        let read: Result<Vec<String>, _> =
            shader_paths().iter().map(std::fs::read_to_string).collect();
        let files = read
            .ok()
            .and_then(|files| <[String; ShaderSources::FILES.len()]>::try_from(files).ok());
        let Some(files) = files else {
            log::error!("Failed to read shader sources for reload");
            return;
        };
        let sources = ShaderSources::from_files(&files);
        match app.renderer.reload_shaders(&app.gpu, &sources) {
            Ok(()) => log::info!("Shaders reloaded"),
            Err(err) => log::error!("{err:#}"),
        }
        self.shader_mtimes = shader_mtimes();
    }

    /// Polls shader file mtimes (~every 30 frames) and reloads on change.
    fn poll_shader_changes(&mut self) {
        self.frame += 1;
        if !self.frame.is_multiple_of(30) {
            return;
        }
        let current = shader_mtimes();
        if current != self.shader_mtimes {
            log::info!("Shader change detected - reloading");
            self.reload_shaders();
        }
    }

    /// F12: renders a shot offscreen and writes screenshots/NNN.png.
    fn save_screenshot(&mut self) {
        let Some(app) = self.app.as_mut() else {
            return;
        };
        let (width, height) = shot::SIZE;
        // The whole frame: no dock covers an offscreen shot, so the camera must not centre on the free rect.
        let camera = app.full_frame_camera();
        match app.renderer.render_shot(&app.gpu, (width, height), &camera) {
            Ok(pixels) => {
                let path = next_file("png");
                match image::save_buffer(&path, &pixels, width, height, image::ColorType::Rgba8) {
                    Ok(()) => log::info!("Saved {}", path.display()),
                    Err(err) => log::error!("Failed to save screenshot: {err}"),
                }
            }
            Err(err) => log::error!("Screenshot render failed: {err:#}"),
        }
    }

    /// The scene view as it is on screen, before exposure and tonemap: a path-traced mean keeps all its samples.
    fn save_hdr(&self) {
        let Some(app) = self.app.as_ref() else {
            return;
        };
        let saved = app
            .renderer
            .read_linear_picture(&app.gpu)
            .and_then(|((width, height), rgb)| encode_hdr(width, height, &rgb))
            .and_then(|bytes| {
                let path = next_file("hdr");
                std::fs::write(&path, bytes)?;
                Ok(path)
            });
        match saved {
            Ok(path) => log::info!("Saved {}", path.display()),
            Err(err) => log::error!("Failed to save the .hdr file: {err:#}"),
        }
    }

    fn redraw(&mut self, event_loop: &ActiveEventLoop) {
        self.poll_shader_changes();
        let (Some(window), Some(app)) = (self.window.as_ref(), self.app.as_mut()) else {
            return;
        };
        for signal in app.frame(window, self.started.elapsed().as_secs_f64()) {
            match signal {
                AppSignal::Quit => event_loop.exit(),
                AppSignal::Screenshot => self.save_screenshot(),
                AppSignal::SaveHdr => self.save_hdr(),
                AppSignal::ReloadShaders => self.reload_shaders(),
                AppSignal::UseAdapter(row) => self.relaunch(event_loop, row),
                AppSignal::DeviceLost => {
                    self.device_lost = true;
                    event_loop.exit();
                }
            }
        }
    }

    /// Starts this viewer again on adapter `row` with the same arguments, then exits; a failed start keeps it running.
    fn relaunch(&mut self, event_loop: &ActiveEventLoop, row: usize) {
        let Some(app) = self.app.as_mut() else {
            return;
        };
        let Some(AdapterRow { entry, saved }) = app.gpu.adapter_rows.get(row).cloned() else {
            return;
        };
        let args: Vec<String> = std::env::args().skip(1).collect();
        let started = std::env::current_exe().and_then(|exe| {
            std::process::Command::new(exe)
                .args(relaunch_args(&args, &saved))
                .spawn()
        });
        match started {
            Ok(_) => {
                log::info!("Restarting on {entry}");
                event_loop.exit();
            }
            Err(err) => {
                let text = format!("Could not restart on {entry}: {err}");
                log::error!("{text}");
                app.set_notice(Some(Notice::Error(text)));
            }
        }
    }
}

impl ApplicationHandler for Viewer {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let window = Arc::new(
            event_loop
                .create_window(
                    Window::default_attributes()
                        .with_title(
                            "BeschleunigerBallett WebGPU (drop a .gltf, .glb or .obj to load)",
                        )
                        .with_inner_size(WINDOW_SIZE),
                )
                .expect("failed to create window"),
        );
        let request = AdapterRequest::from_env().with_name(self.asked.adapter.clone());
        let gpu = GpuContext::new_windowed_with(Arc::clone(&window), &request)
            .expect("failed to init wgpu");
        let caps = HostCaps {
            quit: true,
            screenshot: true,
            hot_reload: true,
            relaunch: true,
            vsync: true,
            touch: false,
        };
        // The environment is read here, at the start, and nowhere in the shared loader.
        let load_options = load_options_from_env();
        // The embedded cube shows at once; the startup scene replaces it when its load is done.
        let (name, cube) = EMBEDDED_SCENES[0];
        let scene = load_gltf_slice_with(cube, &load_options).unwrap_or_default();
        let mut app = StudioApp::new(&window, gpu, &scene, OrbitCamera::default(), caps)
            .expect("failed to set up the renderer");
        app.set_load_options(load_options);
        app.model = Some(ModelSource {
            name: name.to_owned(),
            path: format!("{name}.gltf (embedded)"),
        });
        app.set_view_store(Box::new(PathBuf::from("views")));
        start_scene(&mut app, self.asked.model_path.as_deref());
        match user_folder() {
            Some(folder) => app.set_preference_store(Box::new(folder), self.asked.preferences),
            None => log::warn!("This environment names no folder to keep settings in"),
        }
        if let Some(view) = self.asked.view.take() {
            app.start_at_view(view);
        }
        self.app = Some(app);
        self.window = Some(window);
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        if let (Some(app), Some(window)) = (self.app.as_mut(), self.window.as_ref()) {
            app.window_event(window, &event);
        }
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::DroppedFile(path) => {
                if let Some(app) = self.app.as_mut() {
                    app.open_path(&path);
                }
            }
            WindowEvent::RedrawRequested => self.redraw(event_loop),
            _ => {}
        }
    }

    /// Raw mouse motion turns a right-drag look where the platform holds the cursor still.
    fn device_event(&mut self, _event_loop: &ActiveEventLoop, _id: DeviceId, event: DeviceEvent) {
        if let Some(app) = self.app.as_mut() {
            app.device_event(&event);
        }
    }
}

/// The library, the C++ skybox and the startup chain: the command line, `KATAGLYPHIS_MODEL_OVERRIDE`, the fetched Colosseum.
fn start_scene(app: &mut StudioApp, model_path: Option<&Path>) {
    let (library, startup) = native_startup(model_path);
    app.set_library(library, None);
    if let Some(dir) = skybox_dir(&std::env::current_dir().unwrap_or_default()) {
        app.load_skybox(&dir);
    }
    if let Some(path) = std::env::var_os(COLOR_LUT).filter(|path| !path.is_empty()) {
        app.load_color_table(std::path::Path::new(&path));
    }
    if let Some(path) = &startup.path {
        app.open_path(path);
    }
    if !startup.notes.is_empty() {
        app.set_notice(Some(Notice::Hint(startup.notes.join("  ·  "))));
    }
}

fn main() -> anyhow::Result<()> {
    env_logger::init();

    let args: Vec<String> = std::env::args().skip(1).collect();
    let (adapter, rest) = split_adapter_arg(&args);
    let (view, rest) = split_value_arg(&rest, "--view");
    let view = view
        .map(|address| View::load(&address))
        .transpose()
        .map_err(|problem| anyhow::anyhow!("--view {problem}"))?;
    let (no_preferences, rest) = split_switch(&rest, "--no-preferences");
    let asked = Asked {
        model_path: first_positional(&rest).map(PathBuf::from),
        adapter,
        view,
        preferences: !no_preferences,
    };

    let event_loop = EventLoop::new()?;
    let mut viewer = Viewer::new(asked);
    event_loop.run_app(&mut viewer)?;
    if viewer.device_lost {
        anyhow::bail!("the GPU device was lost; start the viewer again");
    }
    Ok(())
}
