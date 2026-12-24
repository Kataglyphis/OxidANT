pub(crate) mod inference;
pub(crate) mod inference_bridge;
pub(crate) mod look;
pub(crate) mod overlay;
pub(crate) mod overlay_stats;
pub(crate) mod pipeline;
pub(crate) mod renderer;
pub(crate) mod wgpu_init;

use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::Context;
use kataglyphis_media::{CaptureSession, FrameSlot};
use kataglyphis_telemetry::resource_monitor;
use pollster::block_on;
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::{Window, WindowAttributes, WindowId};

use pipeline::{camera_config, Frame};
pub use pipeline::{media_check, MediaReport};
use renderer::WgpuState;

const REDRAW_INTERVAL_MS: u64 = 16;

/// WGPU backend selection for the GUI.
#[derive(Clone, Debug, PartialEq, Eq, clap::ValueEnum)]
pub enum GpuBackend {
    /// Automatically pick the best backend for the platform.
    Auto,
    /// Vulkan.
    Vulkan,
    /// DirectX 12 (Windows only).
    Dx12,
}

impl std::fmt::Display for GpuBackend {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GpuBackend::Auto => write!(f, "auto"),
            GpuBackend::Vulkan => write!(f, "vulkan"),
            GpuBackend::Dx12 => write!(f, "dx12"),
        }
    }
}

fn backends_for(backend: &GpuBackend) -> wgpu::Backends {
    match backend {
        GpuBackend::Vulkan => wgpu::Backends::VULKAN,
        GpuBackend::Auto => wgpu::Backends::PRIMARY,
        GpuBackend::Dx12 => {
            #[cfg(target_os = "windows")]
            {
                wgpu::Backends::DX12
            }
            #[cfg(not(target_os = "windows"))]
            {
                eprintln!(
                    "--backend dx12 is only available on Windows; falling back to primary. Valid: vulkan | auto"
                );
                wgpu::Backends::PRIMARY
            }
        }
    }
}

pub fn run_with_backend(backend: &GpuBackend) -> anyhow::Result<()> {
    let label = backend.to_string();
    run_inner(backends_for(backend), &label)
}

fn run_inner(backends: wgpu::Backends, backend_label: &str) -> anyhow::Result<()> {
    // Not a bare gst::init(): the packaged plugins must win over a host's GStreamer install.
    kataglyphis_media::ensure_gst_initialized().context("Failed to initialize GStreamer")?;

    let session = CaptureSession::start_observed(
        camera_config(),
        Some(Box::new(|_| resource_monitor::record_camera_frame())),
    )
    .context("Failed to start the camera")?;

    let window_result = start_window(session.frames(), backends, backend_label);

    // Always stop the camera, even if the window loop failed.
    session.stop();

    window_result
}

// GuiApp

struct GuiApp {
    frames: FrameSlot,
    backends: wgpu::Backends,
    backend_label: String,
    window: Option<Arc<Window>>,
    state: Option<WgpuState>,
    latest_frame: Option<Frame>,
    latest_frame_id: u64,
    uploaded_frame_id: u64,
    next_redraw_deadline: Instant,
    redraw_interval: Duration,
    /// Why the window ended by itself: it or WGPU did not start, or the camera ended, failed or went silent.
    init_error: Option<String>,
}

impl GuiApp {
    /// Takes the newest frame, `true` if one came; a closed slot leaves its reason in `init_error`.
    fn drain_frames(&mut self) -> bool {
        if let Some(frame) = self.frames.take_latest(Duration::ZERO) {
            self.latest_frame = Some(Frame::from(frame));
            self.latest_frame_id = self.latest_frame_id.wrapping_add(1);
            return true;
        }
        if self.frames.is_closed() && self.init_error.is_none() {
            let reason = self.frames.error();
            self.init_error = Some(reason.unwrap_or_else(|| "the camera stream ended".into()));
        }
        false
    }
}

impl ApplicationHandler for GuiApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }

        let window_attributes = WindowAttributes::default()
            .with_title(format!("GStreamer + WGPU [{}]", self.backend_label))
            .with_inner_size(winit::dpi::LogicalSize::new(800.0, 600.0));

        let window = match event_loop.create_window(window_attributes) {
            Ok(w) => w,
            Err(e) => {
                self.init_error = Some(format!("Failed to create window: {e}"));
                event_loop.exit();
                return;
            }
        };

        let window = Arc::new(window);
        let state = match block_on(WgpuState::new(
            Arc::clone(&window),
            event_loop,
            self.backends,
        )) {
            Ok(s) => s,
            Err(e) => {
                self.init_error = Some(format!("Failed to initialise WGPU: {e:#}"));
                event_loop.exit();
                return;
            }
        };

        self.window = Some(Arc::clone(&window));
        self.state = Some(state);

        self.next_redraw_deadline = Instant::now();

        window.request_redraw();
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: WindowId,
        event: WindowEvent,
    ) {
        // Drain frames before borrowing window to avoid borrow conflicts
        if matches!(event, WindowEvent::RedrawRequested) {
            self.drain_frames();
        }

        let Some(window) = self.window.as_ref() else {
            return;
        };
        if window_id != window.id() {
            return;
        }

        if let Some(s) = self.state.as_mut() {
            s.handle_window_event(window, &event);
        }

        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => {
                if let Some(state) = self.state.as_mut() {
                    state.resize(size);
                }
                window.request_redraw();
            }
            WindowEvent::ScaleFactorChanged { .. } => {
                let size = window.inner_size();
                if let Some(state) = self.state.as_mut() {
                    state.resize(size);
                }
                window.request_redraw();
            }
            WindowEvent::RedrawRequested => {
                if let Some(frame) = self.latest_frame.as_ref() {
                    if self.uploaded_frame_id != self.latest_frame_id {
                        if let Some(state) = self.state.as_mut() {
                            state.upload_frame(frame);
                            self.uploaded_frame_id = self.latest_frame_id;
                        }
                    }
                }
                if let Some(state) = self.state.as_mut() {
                    if let Err(err) = state.render(window) {
                        eprintln!("Render error: {err:?}");
                        event_loop.exit();
                    }
                }
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        // Redraw at a steady cadence so egui stays smooth even with a low-FPS video source.
        let got_frame = self.drain_frames();
        if self.init_error.is_some() {
            event_loop.exit();
            return;
        }

        let Some(window) = self.window.as_ref() else {
            return;
        };

        let now = Instant::now();
        if now >= self.next_redraw_deadline {
            self.next_redraw_deadline = now + self.redraw_interval;
            window.request_redraw();
        } else if got_frame {
            window.request_redraw();
        }

        event_loop.set_control_flow(ControlFlow::WaitUntil(self.next_redraw_deadline));
    }
}

fn start_window(
    frames: FrameSlot,
    backends: wgpu::Backends,
    backend_label: &str,
) -> anyhow::Result<()> {
    let event_loop = EventLoop::new().context("Failed to create event loop")?;
    let mut app = GuiApp {
        frames,
        backends,
        backend_label: backend_label.to_string(),
        window: None,
        state: None,
        latest_frame: None,
        latest_frame_id: 0,
        uploaded_frame_id: 0,
        next_redraw_deadline: Instant::now(),
        redraw_interval: Duration::from_millis(REDRAW_INTERVAL_MS),
        init_error: None,
    };

    event_loop
        .run_app(&mut app)
        .context("Failed to run event loop")?;

    if let Some(err) = app.init_error {
        anyhow::bail!("{err}");
    }

    Ok(())
}
pub(crate) mod egui_overlay;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_backend_has_its_command_line_name() {
        let names: Vec<String> = [GpuBackend::Auto, GpuBackend::Vulkan, GpuBackend::Dx12]
            .iter()
            .map(ToString::to_string)
            .collect();
        assert_eq!(names, ["auto", "vulkan", "dx12"]);
    }

    #[test]
    fn a_backend_picks_its_wgpu_backends() {
        assert_eq!(backends_for(&GpuBackend::Vulkan), wgpu::Backends::VULKAN);
        assert_eq!(backends_for(&GpuBackend::Auto), wgpu::Backends::PRIMARY);
        let dx12 = if cfg!(windows) {
            wgpu::Backends::DX12
        } else {
            wgpu::Backends::PRIMARY
        };
        assert_eq!(backends_for(&GpuBackend::Dx12), dx12);
    }
}
