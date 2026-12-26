//! What the browser shell shares with its page, kept where a native test can still check it.

use super::StudioApp;
use crate::render::forward::RasterPath;
use crate::render::render_scale::RENDER_SCALE_RANGE;
use crate::render::tracer::{RenderMode, TraceStatus};
use crate::scene::viewport::SceneViewport;

/// The page's hook for a running demo: enable the scene picker, show the controls.
pub(crate) const PAGE_READY: &str = "webgpuDemoReady";
/// The page's hook for a browser with no usable adapter or device; its argument says why.
pub(crate) const PAGE_FAILED: &str = "webgpuDemoFailed";
/// The page's hook for a GPU device lost while the demo ran; only a reload makes a new one.
pub(crate) const PAGE_LOST: &str = "webgpuDemoLost";
/// The page's hook for the end of a load, good or failed: its argument is the model on screen, which the picker then names.
pub(crate) const PAGE_SCENE: &str = "webgpuDemoScene";

/// More device pixels per CSS pixel than this, a phone's canvas, steers the render scale whatever the preset.
pub(crate) const DENSE_PIXEL_RATIO: f64 = 2.0;

/// A phone's backing store, three times its CSS size: nine times the pixels a desktop canvas of that size shades.
pub(crate) fn dense_backing_store(device_pixel_ratio: f64) -> bool {
    device_pixel_ratio > DENSE_PIXEL_RATIO
}

/// True once per load, at the first frame without it; `was_loading` keeps the last frame's answer.
pub(crate) fn load_ended(was_loading: &mut bool, loading: bool) -> bool {
    std::mem::replace(was_loading, loading) && !loading
}

/// `set_demo_view`'s mode names, in the editor's order.
const MODE_NAMES: [(&str, RenderMode); 3] = [
    ("raster", RenderMode::Raster),
    ("ray", RenderMode::RayTraced),
    ("path", RenderMode::PathTraced),
];
/// `set_demo_view`'s raster path names.
const PATH_NAMES: [(&str, RasterPath); 2] = [
    ("forward", RasterPath::Forward),
    ("deferred", RasterPath::Deferred),
];

/// What a browser test asks the demo to draw through `set_demo_view(mode, path, clouds)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct DemoView {
    pub(crate) mode: RenderMode,
    pub(crate) path: RasterPath,
    pub(crate) clouds: bool,
}

impl DemoView {
    /// `mode` is raster, ray or path; `path` forward or deferred.
    pub(crate) fn parse(mode: &str, path: &str, clouds: bool) -> Result<Self, String> {
        Ok(Self {
            mode: named(&MODE_NAMES, mode)
                .ok_or_else(|| format!("unknown render mode '{mode}': raster, ray or path"))?,
            path: named(&PATH_NAMES, path)
                .ok_or_else(|| format!("unknown raster path '{path}': forward or deferred"))?,
            clouds,
        })
    }
}

fn named<T: Copy>(names: &[(&str, T)], name: &str) -> Option<T> {
    names.iter().find(|(n, _)| *n == name).map(|(_, v)| *v)
}

fn name_of<T: PartialEq + Copy>(names: &[(&'static str, T)], value: T) -> &'static str {
    names
        .iter()
        .find(|(_, v)| *v == value)
        .map_or("?", |(n, _)| n)
}

/// What the demo draws now, in `set_demo_view`'s names, for a browser test to check against what it asked.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct DemoReport {
    pub(crate) drawn: &'static str,
    pub(crate) picked: &'static str,
    pub(crate) path: &'static str,
    pub(crate) clouds: bool,
    /// The fetched cube map is the sky; false while the procedural one stands in.
    pub(crate) skybox: bool,
    /// Whether the drawn frame runs FXAA.
    pub(crate) fxaa: bool,
    /// The effects of [`StudioApp::apply_demo_effects`] are all on.
    pub(crate) effects: bool,
    /// idle, building, ready or failed.
    pub(crate) trace: &'static str,
    /// The tracer's status line, or why a traced pick rasters.
    pub(crate) detail: String,
    pub(crate) samples: u64,
    pub(crate) viewport: SceneViewport,
    /// The loaded model's library name, and whether another one is loading.
    pub(crate) model: String,
    pub(crate) loading: bool,
    /// The running load's fetched share, when its length is known.
    pub(crate) progress: Option<f32>,
    /// The last load's error, or empty.
    pub(crate) notice: String,
    /// The editor's layout: docked, compact or hidden.
    pub(crate) layout: &'static str,
    /// The editor took the finger-sized style.
    pub(crate) touch: bool,
    /// The compact bar's Menu button as laid out, in points: what a finger hits, 0 when docked.
    pub(crate) menu_height: f32,
    pub(crate) auto_scale: bool,
    pub(crate) scale: f32,
    /// The orbit camera: yaw and pitch in degrees, radius and target in world units.
    pub(crate) camera: (f32, f32, f32, [f32; 3]),
}

impl StudioApp {
    /// Sets what the editor's mode, path and clouds controls set, and stops the idle spin so frames compare.
    pub(crate) fn apply_demo_view(&mut self, view: DemoView) {
        self.renderer.render_mode = view.mode;
        self.renderer.raster_path = view.path;
        self.renderer.clouds.enabled = view.clouds;
        self.controller.auto_orbit = false;
    }

    /// The effects that no default draws, all on or all off: the computed sky, height fog and temporal anti-aliasing.
    pub(crate) fn apply_demo_effects(&mut self, on: bool) {
        self.renderer.atmosphere.enabled = on;
        self.renderer.fog.enabled = on;
        self.renderer.temporal = on;
    }

    /// Turns the orbit camera to `yaw_deg` and `pitch_deg` and stops the idle spin, so a test frames the sky too.
    pub(crate) fn apply_demo_camera(&mut self, yaw_deg: f32, pitch_deg: f32) {
        self.camera.yaw_deg = yaw_deg;
        self.camera.pitch_deg = pitch_deg;
        self.controller.auto_orbit = false;
    }

    /// A fixed render scale; the preset's auto scale would shrink SwiftShader's frames to a quarter.
    pub(crate) fn apply_demo_render_scale(&mut self, scale: f32) -> Result<(), String> {
        if !RENDER_SCALE_RANGE.contains(&scale) {
            return Err(format!(
                "render scale {scale} is outside {RENDER_SCALE_RANGE:?}"
            ));
        }
        self.renderer.render_scale.scale = scale;
        self.renderer.render_scale.auto = false;
        Ok(())
    }

    /// Auto render scale on a phone's dense canvas, from the preset's scale; a desktop keeps its preset's choice.
    pub(crate) fn steer_dense_canvas(&mut self, device_pixel_ratio: f64) {
        if dense_backing_store(device_pixel_ratio) {
            self.renderer.render_scale.auto = true;
        }
    }

    pub(crate) fn demo_report(&self) -> DemoReport {
        let status = self.renderer.trace_status();
        let trace = match status {
            TraceStatus::Idle => "idle",
            TraceStatus::Building(_) => "building",
            TraceStatus::Ready(_) => "ready",
            TraceStatus::Failed(_) => "failed",
        };
        DemoReport {
            drawn: name_of(&MODE_NAMES, self.renderer.drawn_mode()),
            picked: name_of(&MODE_NAMES, self.renderer.render_mode),
            path: name_of(&PATH_NAMES, self.renderer.raster_path),
            clouds: self.renderer.clouds.enabled,
            skybox: self.renderer.skybox_loaded(),
            fxaa: self.renderer.fxaa_runs(),
            effects: self.renderer.atmosphere.enabled
                && self.renderer.fog.enabled
                && self.renderer.temporal,
            trace,
            detail: self
                .renderer
                .traced_fallback()
                .unwrap_or_else(|| status.text()),
            samples: self.renderer.accumulated_samples(),
            viewport: self.camera.viewport,
            model: self
                .model
                .as_ref()
                .map(|model| model.name.clone())
                .unwrap_or_default(),
            loading: self.is_loading(),
            progress: self.load_progress().and_then(|load| load.fraction),
            notice: match self.notice() {
                Some(super::Notice::Error(text)) => text.clone(),
                _ => String::new(),
            },
            layout: match (self.editor.is_visible(), self.editor.is_compact()) {
                (false, _) => "hidden",
                (true, true) => "compact",
                (true, false) => "docked",
            },
            touch: self.editor.is_touch_sized(),
            menu_height: self.editor.menu_height(),
            auto_scale: self.renderer.render_scale.auto,
            scale: self.renderer.render_scale.scale,
            camera: (
                self.camera.yaw_deg,
                self.camera.pitch_deg,
                self.camera.radius,
                self.camera.target.to_array(),
            ),
        }
    }
}

/// Keys the browser acts on that winit would cancel: Tab leaves the canvas, F5 and Ctrl+R reload, Ctrl +/-/0 zoom.
pub(crate) fn is_browser_key(key: &str, command: bool) -> bool {
    match key {
        "Tab" | "F5" => true,
        "r" | "R" | "+" | "=" | "-" | "_" | "0" => command,
        _ => false,
    }
}

#[cfg(target_arch = "wasm32")]
pub(crate) use dom::{adapter_info, coarse_pointer, leave_browser_keys, notify_page, report_to_js};

#[cfg(target_arch = "wasm32")]
mod dom {
    use std::cell::Cell;
    use std::rc::Rc;

    use wasm_bindgen::prelude::*;

    /// Calls the page's `name(argument)` hook when it defines one: the page owns its DOM, the demo only reports.
    pub(crate) fn notify_page(name: &str, argument: &str) {
        let Some(window) = web_sys::window() else {
            return;
        };
        let hook = js_sys::Reflect::get(&window, &JsValue::from_str(name)).ok();
        if let Some(hook) = hook.and_then(|hook| hook.dyn_into::<js_sys::Function>().ok()) {
            if let Err(err) = hook.call1(&JsValue::NULL, &JsValue::from_str(argument)) {
                log::error!("The page's {name} hook failed: {err:?}");
            }
        }
    }

    /// The page's primary pointer is a finger: `(pointer: coarse)`, a phone's or a tablet's.
    pub(crate) fn coarse_pointer() -> bool {
        web_sys::window()
            .and_then(|window| window.match_media("(pointer: coarse)").ok().flatten())
            .is_some_and(|query| query.matches())
    }

    /// `GPUAdapterInfo`'s vendor and architecture, which wgpu drops; a second `requestAdapter` returns the same GPU.
    pub(crate) async fn adapter_info() -> Option<crate::adapter::WebAdapterInfo> {
        let get = |target: &JsValue, key: &str| {
            js_sys::Reflect::get(target, &JsValue::from_str(key)).ok()
        };
        let gpu = get(&get(&js_sys::global(), "navigator")?, "gpu")?;
        let request = get(&gpu, "requestAdapter")?
            .dyn_into::<js_sys::Function>()
            .ok()?;
        let options = js_sys::Object::new();
        let preference = JsValue::from_str("high-performance");
        js_sys::Reflect::set(&options, &JsValue::from_str("powerPreference"), &preference).ok()?;
        let promise = request
            .call1(&gpu, &options)
            .ok()?
            .dyn_into::<js_sys::Promise>()
            .ok()?;
        let adapter = wasm_bindgen_futures::JsFuture::from(promise).await.ok()?;
        let info = get(&adapter, "info").filter(|info| info.is_object())?;
        let field = |key: &str| {
            get(&info, key)
                .and_then(|v| v.as_string())
                .unwrap_or_default()
        };
        Some(crate::adapter::WebAdapterInfo {
            vendor: field("vendor"),
            architecture: field("architecture"),
            device: field("device"),
            description: field("description"),
        })
    }

    /// A [`super::DemoReport`] as a plain object; `viewport` is `[x0, y0, x1, y1]` in fractions of the canvas.
    pub(crate) fn report_to_js(report: &super::DemoReport) -> JsValue {
        let object = js_sys::Object::new();
        let v = report.viewport;
        let viewport: js_sys::Array = [v.x0, v.y0, v.x1, v.y1]
            .into_iter()
            .map(|f| JsValue::from_f64(f64::from(f)))
            .collect();
        let (yaw, pitch, radius, target) = report.camera;
        let camera = js_sys::Object::new();
        let target: js_sys::Array = target
            .into_iter()
            .map(|v| JsValue::from_f64(f64::from(v)))
            .collect();
        let camera_fields: [(&str, JsValue); 4] = [
            ("yaw", JsValue::from_f64(f64::from(yaw))),
            ("pitch", JsValue::from_f64(f64::from(pitch))),
            ("radius", JsValue::from_f64(f64::from(radius))),
            ("target", target.into()),
        ];
        for (key, value) in camera_fields {
            let _ = js_sys::Reflect::set(&camera, &JsValue::from_str(key), &value);
        }
        let progress = report.progress.map(f64::from);
        let fields: [(&str, JsValue); 21] = [
            ("drawn", report.drawn.into()),
            ("picked", report.picked.into()),
            ("path", report.path.into()),
            ("clouds", report.clouds.into()),
            ("skybox", report.skybox.into()),
            ("fxaa", report.fxaa.into()),
            ("effects", report.effects.into()),
            ("trace", report.trace.into()),
            ("detail", report.detail.as_str().into()),
            ("samples", JsValue::from_f64(report.samples as f64)),
            ("viewport", viewport.into()),
            ("model", report.model.as_str().into()),
            ("loading", report.loading.into()),
            (
                "progress",
                progress.map_or(JsValue::NULL, JsValue::from_f64),
            ),
            ("notice", report.notice.as_str().into()),
            ("layout", report.layout.into()),
            ("touch", report.touch.into()),
            (
                "menu_height",
                JsValue::from_f64(f64::from(report.menu_height)),
            ),
            ("auto_scale", report.auto_scale.into()),
            ("scale", JsValue::from_f64(f64::from(report.scale))),
            ("camera", camera.into()),
        ];
        for (key, value) in fields {
            let _ = js_sys::Reflect::set(&object, &JsValue::from_str(key), &value);
        }
        object.into()
    }

    /// Stops the browser's keys before winit's canvas listener cancels them, unless egui has a field to type into.
    pub(crate) fn leave_browser_keys(mount: &web_sys::Element, egui_wants_keys: Rc<Cell<bool>>) {
        let listener = Closure::<dyn FnMut(web_sys::KeyboardEvent)>::new(
            move |event: web_sys::KeyboardEvent| {
                let command = event.ctrl_key() || event.meta_key();
                if !egui_wants_keys.get() && super::is_browser_key(&event.key(), command) {
                    event.stop_immediate_propagation();
                }
            },
        );
        // The capture phase on the canvas's parent runs before the canvas's own listeners.
        let _ = mount.add_event_listener_with_callback_and_bool(
            "keydown",
            listener.as_ref().unchecked_ref(),
            true,
        );
        listener.forget();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::palette as pal;

    const PAGE: &str = include_str!("../../web/index.html");
    const WORKER: &str = include_str!("../../web/sw.js");
    const MANIFEST: &str = include_str!("../../web/manifest.json");

    #[test]
    fn the_page_defines_every_hook_the_demo_calls() {
        for hook in [PAGE_READY, PAGE_FAILED, PAGE_SCENE, PAGE_LOST] {
            assert!(PAGE.contains(&format!("window.{hook} = ")), "{hook}");
        }
    }

    #[test]
    fn the_page_lists_the_library_in_its_order_and_one_place_for_a_visitors_file() {
        let values: Vec<&str> = PAGE
            .lines()
            .filter_map(|line| {
                line.trim()
                    .strip_prefix(r#"<option value=""#)?
                    .split('"')
                    .next()
            })
            .collect();
        let library = crate::app::library::ModelLibrary::web("");
        let rows: Vec<&str> = library
            .entries()
            .iter()
            .map(|e| e.display.as_str())
            .collect();
        assert_eq!(
            values, rows,
            "the page asks for a row by its option's index and names the loaded one by its value"
        );
        assert!(
            PAGE.contains(r#"<option id="own" hidden disabled></option>"#),
            "a visitor's file is no row: without an option of its own the startup scene could not be picked again"
        );
    }

    #[test]
    fn the_page_and_its_manifest_wear_the_brands_dark_colours() {
        assert!(PAGE.contains(":root { color-scheme: dark; }"));
        for own in ["--kg-page:", "--kg-panel:", "--kg-text:", "border-radius"] {
            assert!(
                !PAGE.contains(own),
                "brand.css sets {own}, for the editor too"
            );
        }
        let [r, g, b, _] = pal::BASE.to_array();
        let base = format!("#{r:02x}{g:02x}{b:02x}");
        assert!(PAGE.contains(&format!(r#"<meta name="theme-color" content="{base}">"#)));
        let manifest: serde_json::Value =
            serde_json::from_str(MANIFEST).expect("manifest.json parses");
        for key in ["background_color", "theme_color"] {
            assert_eq!(manifest[key], base.as_str(), "{key}");
        }
    }

    #[test]
    fn a_load_ends_once_and_only_after_it_ran() {
        let mut was_loading = false;
        let ends: Vec<bool> = [false, true, true, false, false, true, false]
            .into_iter()
            .map(|loading| load_ended(&mut was_loading, loading))
            .collect();
        assert_eq!(ends, [false, false, false, true, false, false, true]);
    }

    #[test]
    fn the_page_links_its_manifest_and_worker_and_versions_what_they_cache() {
        assert!(PAGE.contains(r#"<link rel="manifest" href="manifest.json">"#));
        assert!(PAGE.contains(r#"<meta name="demo-version" content="__DEMO_VERSION__">"#));
        assert!(PAGE.contains("register('./sw.js', { updateViaCache: 'none' })"));
        assert!(PAGE.contains("import(`./pkg/kataglyphis_webgpu_renderer.js${query}`)"));
        assert!(PAGE.contains("fetch(`./pkg/kataglyphis_webgpu_renderer_bg.wasm${query}`)"));
        assert!(
            PAGE.contains(r#"<meta name="demo-wasm-bytes" content="__DEMO_WASM_BYTES__">"#),
            "the start screen counts towards the size the stage script stamps"
        );
        assert!(WORKER.contains("`./pkg/kataglyphis_webgpu_renderer.js?v=${VERSION}`"));
        assert!(WORKER.contains("`./pkg/kataglyphis_webgpu_renderer_bg.wasm?v=${VERSION}`"));
        assert!(
            PAGE.contains("touch-action: none"),
            "a finger on the canvas would scroll the page"
        );
    }

    const MASKABLE_ICON: &[u8] = include_bytes!("../../web/icons/icon-maskable-512.png");

    /// Android cuts it to a shape of its own, which keeps the circle four fifths wide and nothing else for sure.
    #[test]
    fn the_maskable_icon_fills_its_square_and_draws_inside_the_safe_circle() {
        let icon = image::load_from_memory(MASKABLE_ICON)
            .expect("a PNG")
            .into_rgba8();
        let (width, height) = icon.dimensions();
        // The steel and the ant are lighter than any place of the tile behind them.
        let drawn = |pixel: &image::Rgba<u8>| pixel.0[..3].iter().any(|value| *value > 0x48);
        let safe = 0.4 * f64::from(width);
        let mut inside = 0;
        for (x, y, pixel) in icon.enumerate_pixels() {
            assert_eq!(pixel.0[3], 255, "a hole at {x}, {y}");
            let from = |at: u32, side: u32| f64::from(at) + 0.5 - f64::from(side) / 2.0;
            if drawn(pixel) {
                inside += 1;
                let reach = from(x, width).hypot(from(y, height));
                assert!(reach < safe, "{x}, {y} is {reach:.1} from the middle");
            }
        }
        assert!(inside > 10_000, "only {inside} pixels are drawn");
    }

    #[test]
    fn every_file_the_worker_precaches_ships_and_each_icon_has_its_declared_size() {
        // Embedded, not read from CARGO_MANIFEST_DIR: a staged cross-built suite runs without the tree.
        const SHIPPED: [(&str, &[u8]); 8] = [
            ("index.html", include_bytes!("../../web/index.html")),
            ("manifest.json", include_bytes!("../../web/manifest.json")),
            ("brand.css", include_bytes!("../../web/brand.css")),
            ("sky-compass.js", include_bytes!("../../web/sky-compass.js")),
            (
                "icons/icon-192.png",
                include_bytes!("../../web/icons/icon-192.png"),
            ),
            (
                "icons/icon-512.png",
                include_bytes!("../../web/icons/icon-512.png"),
            ),
            ("icons/icon-maskable-512.png", MASKABLE_ICON),
            ("icons/icon.svg", include_bytes!("../../web/icons/icon.svg")),
        ];
        let shipped = |path: &str| SHIPPED.iter().find(|(name, _)| *name == path).map(|f| f.1);
        let precached: Vec<&str> = WORKER
            .lines()
            .filter_map(|line| line.trim().strip_prefix("'./")?.strip_suffix("',"))
            .collect();
        for file in ["index.html", "brand.css", "sky-compass.js"] {
            assert!(precached.contains(&file), "{file} in {precached:?}");
        }
        for path in &precached {
            assert!(
                shipped(path).is_some(),
                "sw.js precaches {path}, which SHIPPED lacks"
            );
        }
        let manifest: serde_json::Value =
            serde_json::from_str(MANIFEST).expect("manifest.json parses");
        assert_eq!(manifest["display"], "standalone");
        assert_eq!(
            (manifest["start_url"].as_str(), manifest["scope"].as_str()),
            (Some("./index.html"), Some("./"))
        );
        let icons = manifest["icons"].as_array().expect("icons");
        for icon in icons {
            let src = icon["src"].as_str().expect("src");
            assert!(precached.contains(&src), "sw.js precaches the icon {src}");
            let bytes = shipped(src).expect("the icon ships");
            if icon["type"] == "image/png" {
                let side =
                    |at: usize| u32::from_be_bytes(bytes[at..at + 4].try_into().expect("IHDR"));
                assert_eq!(icon["sizes"], format!("{}x{}", side(16), side(20)), "{src}");
            }
        }
        // Chrome installs a page whose manifest has a 192 and a 512 PNG.
        for size in ["192x192", "512x512"] {
            assert!(
                icons
                    .iter()
                    .any(|icon| icon["sizes"] == size && icon["type"] == "image/png"),
                "{size}"
            );
        }
    }

    #[test]
    fn a_demo_view_parses_every_mode_and_path_and_names_a_wrong_one() {
        for (mode, want) in MODE_NAMES {
            for (path, want_path) in PATH_NAMES {
                let view = DemoView::parse(mode, path, true).expect("parses");
                assert_eq!((view.mode, view.path, view.clouds), (want, want_path, true));
                assert_eq!(name_of(&MODE_NAMES, view.mode), mode);
                assert_eq!(name_of(&PATH_NAMES, view.path), path);
            }
        }
        let err = DemoView::parse("traced", "forward", false).unwrap_err();
        assert!(err.contains("'traced'"), "{err}");
        let err = DemoView::parse("ray", "Deferred", false).unwrap_err();
        assert!(err.contains("'Deferred'"), "{err}");
    }

    #[test]
    fn a_demo_view_switches_the_renderer_and_the_camera_and_reports_what_it_draws() {
        let Some(mut app) = super::super::frame::tests::studio() else {
            return;
        };
        let raster = app.demo_report();
        assert_eq!(
            (raster.drawn, raster.picked, raster.path),
            ("raster", "raster", "forward")
        );
        assert_eq!(
            (raster.clouds, raster.fxaa, raster.trace, raster.samples),
            (false, true, "idle", 0),
            "FXAA's default, Always, filters the forward frame too"
        );
        assert!(
            app.controller.auto_orbit,
            "the demo spins until a view is set"
        );
        let view = DemoView::parse("path", "deferred", true).expect("parses");
        app.apply_demo_view(view);
        assert!(!app.controller.auto_orbit);
        let waiting = app.demo_report();
        assert_eq!(
            (waiting.drawn, waiting.picked, waiting.path, waiting.clouds),
            ("raster", "path", "deferred", true),
            "a traced pick rasters until its scene is built"
        );
        assert!(waiting.fxaa, "the deferred raster frame runs FXAA");
        let built = app
            .renderer
            .tracer_mut()
            .finish_build(&app.gpu, std::time::Duration::from_secs(120));
        assert!(built, "{:?}", app.trace_status());
        app.apply_demo_camera(10.0, 5.0);
        assert_eq!((app.camera.yaw_deg, app.camera.pitch_deg), (10.0, 5.0));
        app.renderer.render_scale.auto = true;
        app.apply_demo_render_scale(1.0).expect("1 is in range");
        assert_eq!(
            (
                app.renderer.render_scale.scale,
                app.renderer.render_scale.auto
            ),
            (1.0, false)
        );
        assert!(app.apply_demo_render_scale(0.1).is_err(), "under the range");
        assert_eq!(
            app.renderer.render_scale.scale, 1.0,
            "a refused scale changes nothing"
        );
        let ready = app.demo_report();
        assert_eq!(
            (ready.drawn, ready.trace, ready.fxaa),
            ("path", "ready", true)
        );
        assert!(ready.detail.starts_with("Tracer ready"), "{}", ready.detail);
    }

    #[test]
    fn the_demos_effects_switch_together_and_the_mean_takes_fxaas_place() {
        let Some(mut app) = super::super::frame::tests::studio() else {
            return;
        };
        for on in [true, false] {
            app.apply_demo_effects(on);
            let report = app.demo_report();
            assert_eq!((report.effects, report.fxaa), (on, !on));
        }
    }

    #[test]
    fn a_phones_dense_canvas_steers_the_scale_and_a_desktop_keeps_its_preset() {
        assert!(!dense_backing_store(1.0));
        assert!(!dense_backing_store(DENSE_PIXEL_RATIO), "a 200 % laptop");
        assert!(dense_backing_store(2.625));
        assert!(dense_backing_store(3.0));
        let Some(mut app) = super::super::frame::tests::studio() else {
            return;
        };
        app.renderer.render_scale.auto = false;
        app.steer_dense_canvas(2.0);
        assert!(!app.demo_report().auto_scale);
        app.steer_dense_canvas(3.0);
        let report = app.demo_report();
        assert!(report.auto_scale);
        assert_eq!(report.scale, app.renderer.render_scale.scale);
    }

    #[test]
    fn the_report_names_the_model_the_layout_and_the_camera() {
        let Some(mut app) = super::super::frame::tests::studio() else {
            return;
        };
        app.model = Some(crate::ui::editor::ModelSource {
            name: "Colosseum".into(),
            path: "Colosseum-web.glb".into(),
        });
        app.apply_demo_camera(30.0, 10.0);
        let report = app.demo_report();
        assert_eq!(
            (
                report.model.as_str(),
                report.loading,
                report.progress,
                report.notice.as_str()
            ),
            ("Colosseum", false, None, "")
        );
        assert_eq!(
            (report.layout, report.touch, report.menu_height),
            ("docked", false, 0.0)
        );
        let (yaw, pitch, radius, target) = report.camera;
        assert_eq!((yaw, pitch), (30.0, 10.0));
        assert_eq!(
            (radius, target),
            (app.camera.radius, app.camera.target.to_array())
        );
        app.set_notice(Some(super::super::Notice::Error("Could not load x".into())));
        app.editor_mut().set_visible(false);
        let report = app.demo_report();
        assert_eq!(
            (report.notice.as_str(), report.layout),
            ("Could not load x", "hidden")
        );
    }

    #[test]
    fn the_browser_keeps_tab_reload_and_zoom_and_egui_every_other_key() {
        assert!(is_browser_key("Tab", false));
        assert!(is_browser_key("F5", false));
        for key in ["r", "R", "+", "=", "-", "_", "0"] {
            assert!(is_browser_key(key, true), "Ctrl {key}");
            assert!(
                !is_browser_key(key, false),
                "{key} alone is text or a key egui reads"
            );
        }
        for key in [
            "w", "a", "s", "d", "q", "e", "F1", "Escape", "Enter", "ArrowUp",
        ] {
            assert!(!is_browser_key(key, false), "{key}");
            assert!(!is_browser_key(key, true), "Ctrl {key}");
        }
    }
}
