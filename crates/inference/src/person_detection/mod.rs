#[cfg(any(target_os = "linux", target_os = "android", windows))]
mod adapters;
mod devices;
mod model_lock;
mod model_says;
mod model_utils;
// Moved to the crate without ORT, tract or environment reads; these paths stay for every caller of the old ones.
pub use kataglyphis_vision_core::{overlap, postprocess, preprocess};

mod stopper;
mod tract_backend;

pub use devices::{
    check_requested_device, engine_device, known_device, ort_devices, probe_devices,
    probed_devices, DeviceKind, DeviceProbe, AUTO,
};
pub use stopper::{RunStopped, RunStopper};

#[cfg(any(target_os = "linux", target_os = "android", windows))]
mod fastest;
#[cfg(any(target_os = "linux", target_os = "android", windows))]
mod ort_backend;

use anyhow::{bail, Context, Result};
use log::info;

#[cfg(any(target_os = "linux", target_os = "android", windows))]
use kataglyphis_ort::ort_ext::{extract_first_f32_output, OrtResultExt};

use kataglyphis_core::coco;
use kataglyphis_core::config::{self, PreprocessMode};
use kataglyphis_core::detection::Detection;
use kataglyphis_probes::{self as probes, Stage};
use preprocess::{rgba_to_nchw_f32_letterboxed, rgba_to_nchw_f32_stretched};

/// The model's file name, in the checkout's `resources/models/` and in every package's.
pub const MODEL_FILE: &str =
    model_lock::onnx_row(include_str!("../../../../resources/models/models.lock"));

/// The model an app ships itself and names once at start, such as an APK's copy in its files directory (TP-W5.3).
static APP_MODEL: std::sync::OnceLock<String> = std::sync::OnceLock::new();

/// Names the app's own model file for every later load; a second call may repeat the path, never change it.
pub fn set_app_model_path(path: &str) -> Result<()> {
    set_once(&APP_MODEL, path)
}

fn set_once(cell: &std::sync::OnceLock<String>, path: &str) -> Result<()> {
    if !std::path::Path::new(path).is_file() {
        bail!("the app model {path} is no file");
    }
    let set = cell.get_or_init(|| path.to_string());
    if set != path {
        bail!("the app model is {set} already; it cannot become {path}");
    }
    Ok(())
}

/// The model to load: `explicit` when it is not blank, else `KATAGLYPHIS_ONNX_MODEL`, else the app's own
/// ([`set_app_model_path`]), else the model beside the running exe, else the checkout's.
pub fn resolve_model_path(explicit: Option<&str>) -> String {
    if let Some(p) = explicit {
        if !p.trim().is_empty() {
            return p.to_string();
        }
    }
    kataglyphis_core::config::onnx_model_override()
        .clone()
        .or_else(|| APP_MODEL.get().cloned())
        .or_else(bundled_model_path)
        .unwrap_or_else(default_model_path)
}

/// The model's file name, such as `yolov8n.onnx`: what the apps' chips name the model by.
pub fn model_file_name(path: &str) -> String {
    std::path::Path::new(path)
        .file_name()
        .map_or_else(String::new, |name| name.to_string_lossy().into_owned())
}

/// The model beside the running exe, so a packaged app needs nothing set.
fn bundled_model_path() -> Option<String> {
    let exe = std::env::current_exe().ok()?;
    bundled_model_in(exe.parent()?)
}

/// `resources/models/<MODEL_FILE>` in `directory`, as in every Windows package, or in its `data`, where a Flutter
/// bundle on Linux keeps the app's files.
fn bundled_model_in(directory: &std::path::Path) -> Option<String> {
    existing_model_under(directory).or_else(|| existing_model_under(&directory.join("data")))
}

/// [`model_under`] `root`, when it is a file.
fn existing_model_under(root: &std::path::Path) -> Option<String> {
    let path = model_under(root);
    path.is_file().then(|| path.to_string_lossy().into_owned())
}

/// `<root>/resources/models/<MODEL_FILE>`: the checkout's layout, and every package's.
fn model_under(root: &std::path::Path) -> std::path::PathBuf {
    root.join("resources").join("models").join(MODEL_FILE)
}

/// The dev-checkout fallback `<workspace>/resources/models/<MODEL_FILE>` (`scripts/linux/fetch-models.sh`).
fn default_model_path() -> String {
    // `ancestors().nth(2)` rather than `parent()` unwraps, so a moved crate cannot panic.
    let manifest = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let root = manifest.ancestors().nth(2).unwrap_or(manifest);
    model_under(root).to_string_lossy().to_string()
}

enum Backend {
    // tract's `run` takes `self: &Arc<Self>`, so the plan must live in an Arc.
    Tract {
        model: std::sync::Arc<TractPlan>,
    },

    #[cfg(any(target_os = "linux", target_os = "android", windows))]
    Ort {
        session: ort::session::Session,
    },
}

// See tract_backend.rs: tract 0.23 renamed `SimplePlan` to `RunnableModel`.
type TractPlan = tract_onnx::prelude::TypedRunnableModel;

struct BackendLoad {
    backend: Backend,
    input_dims: (u32, u32),
    provider: &'static str,
    /// Why ORT did not load, when tract runs in its place.
    fallback: Option<String>,
}

pub struct PersonDetector {
    backend: Backend,
    provider: &'static str,
    fallback: Option<String>,
    input_w: u32,
    input_h: u32,
    preprocess: PreprocessMode,
    swap_xy: bool,
    preprocess_buf: Vec<f32>,
    stopper: RunStopper,
}

impl PersonDetector {
    fn from_parts(load: BackendLoad, preprocess: PreprocessMode, swap_xy: bool) -> Self {
        let BackendLoad {
            backend,
            input_dims: (input_w, input_h),
            provider,
            fallback,
        } = load;
        let buf_len = 3 * (input_w as usize) * (input_h as usize);
        Self {
            backend,
            provider,
            fallback,
            input_w,
            input_h,
            preprocess,
            swap_xy,
            preprocess_buf: vec![0.0; buf_len],
            stopper: RunStopper::default(),
        }
    }

    /// Lets `stopper` end this detector's runs; one stopper may serve several detectors that run one after the other.
    pub fn stopped_by(mut self, stopper: &RunStopper) -> Self {
        self.stopper = stopper.clone();
        self
    }

    /// [`Self::with_backend`] with `KATAGLYPHIS_ONNX_BACKEND`.
    pub fn new(model_path: &str) -> Result<Self> {
        Self::with_backend(model_path, config::onnx_backend().as_deref())
    }

    /// Loads `model_path` with `backend`: `"ort"`, `"tract"`, or `None` for ORT with tract as its fallback.
    pub fn with_backend(model_path: &str, backend: Option<&str>) -> Result<Self> {
        let (preprocess, swap_xy) = Self::prepare(model_path)?;
        let load = Self::load_backend(model_path, backend)?;
        Ok(Self::from_parts(load, preprocess, swap_xy))
    }

    /// [`Self::new`] on `device` instead of `KATAGLYPHIS_ORT_DEVICE`: a named device runs or fails, `cpu` and `auto` fall back to tract.
    #[cfg(any(target_os = "linux", target_os = "android", windows))]
    pub fn on_device(model_path: &str, device: &str) -> Result<Self> {
        let device = kataglyphis_ort::device::Device::parse(device)?;
        let (preprocess, swap_xy) = Self::prepare(model_path)?;
        let load = Self::load_on(model_path, device)?;
        Ok(Self::from_parts(load, preprocess, swap_xy))
    }

    fn prepare(model_path: &str) -> Result<(PreprocessMode, bool)> {
        info!("Loading ONNX model: {model_path}");
        // Checked first: a backend that cannot open the file would report itself missing instead.
        if !std::path::Path::new(model_path).is_file() {
            bail!("no ONNX model at {model_path}");
        }
        let preprocess = config::preprocess_mode();
        let swap_xy = config::swap_xy_enabled();
        log::debug!("Preprocess mode: {:?}, swap_xy: {}", preprocess, swap_xy);
        // Before the backend loads: a model that wants another fitting must not start at all.
        model_says::ModelSays::read(model_path).check(preprocess)?;
        Ok((preprocess, swap_xy))
    }

    /// Load ORT with profiling enabled, on `device` or else `KATAGLYPHIS_ORT_DEVICE`; call
    /// [`Self::end_ort_profiling`] after inference.
    #[cfg(any(target_os = "linux", target_os = "android", windows))]
    pub fn with_ort_profiling(
        model_path: &str,
        profile_prefix: &std::path::Path,
        device: Option<&str>,
    ) -> Result<Self> {
        let device = device.map_or_else(
            kataglyphis_ort::device::Device::requested,
            kataglyphis_ort::device::Device::parse,
        )?;
        model_says::ModelSays::read(model_path).check(config::preprocess_mode())?;
        let load = Self::load_ort_on(model_path, Some(profile_prefix), device)?;
        Ok(Self::from_parts(
            load,
            config::preprocess_mode(),
            config::swap_xy_enabled(),
        ))
    }

    /// Load ORT on `device`, a `KATAGLYPHIS_ORT_DEVICE` value, ignoring the environment's.
    #[cfg(any(target_os = "linux", target_os = "android", windows))]
    pub fn with_ort_device(model_path: &str, device: &str) -> Result<Self> {
        if !std::path::Path::new(model_path).is_file() {
            bail!("no ONNX model at {model_path}");
        }
        model_says::ModelSays::read(model_path).check(config::preprocess_mode())?;
        let load = Self::load_ort_on(
            model_path,
            None,
            kataglyphis_ort::device::Device::parse(device)?,
        )?;
        Ok(Self::from_parts(
            load,
            config::preprocess_mode(),
            config::swap_xy_enabled(),
        ))
    }

    /// Finish an ORT profile and return its generated JSON path.
    #[cfg(any(target_os = "linux", target_os = "android", windows))]
    pub fn end_ort_profiling(&mut self) -> Result<String> {
        match &mut self.backend {
            Backend::Ort { session } => session
                .end_profiling()
                .with_ort_context("Failed to finish ORT profiling"),
            Backend::Tract { .. } => bail!("ORT profiling requires the ORT backend"),
        }
    }

    /// The backend that loaded the model: `"ort"` or `"tract"`.
    pub fn backend_name(&self) -> &'static str {
        match self.backend {
            Backend::Tract { .. } => "tract",
            #[cfg(any(target_os = "linux", target_os = "android", windows))]
            Backend::Ort { .. } => "ort",
        }
    }

    /// ORT's reason when tract runs in its place; `None` for ORT and for a tract that was asked for.
    pub fn fallback_reason(&self) -> Option<&str> {
        self.fallback.as_deref()
    }

    /// The execution provider the model runs on: `"cpu"` for tract and plain ORT, else e.g. `"xnnpack"` or `"cuda"`.
    pub fn execution_provider(&self) -> &'static str {
        self.provider
    }

    #[cfg(any(target_os = "linux", target_os = "android", windows))]
    fn load_ort_on(
        model_path: &str,
        profile: Option<&std::path::Path>,
        device: kataglyphis_ort::device::Device,
    ) -> Result<BackendLoad> {
        let load = ort_backend::load_ort_session(model_path, profile, device)
            .with_context(|| format!("ORT could not load {model_path}"))?;
        let dims = load.input_dims;
        info!(
            "ONNX backend: ort on {} ({}x{})",
            load.provider, dims.0, dims.1
        );
        Ok(BackendLoad {
            backend: Backend::Ort {
                session: load.session,
            },
            input_dims: dims,
            provider: load.provider,
            fallback: None,
        })
    }

    #[cfg(any(target_os = "linux", target_os = "android", windows))]
    fn load_ort(model_path: &str) -> Result<BackendLoad> {
        Self::load_ort_on(
            model_path,
            None,
            kataglyphis_ort::device::Device::requested()?,
        )
    }

    #[cfg(not(any(target_os = "linux", target_os = "android", windows)))]
    fn load_ort(model_path: &str) -> Result<BackendLoad> {
        bail!("ORT could not load {model_path}: the family builds no ONNX Runtime for this target")
    }

    fn load_tract(model_path: &str) -> Result<BackendLoad> {
        let (model, dims) = tract_backend::load_tract_model(model_path)
            .with_context(|| format!("tract could not load {model_path}"))?;
        info!("ONNX backend: tract ({}x{})", dims.0, dims.1);
        Ok(BackendLoad {
            backend: Backend::Tract { model },
            input_dims: dims,
            provider: "cpu",
            fallback: None,
        })
    }

    /// ORT first; when it fails, a warning with ORT's reason, then tract.
    #[cfg(any(target_os = "linux", target_os = "android", windows))]
    fn load_ort_or_tract(
        model_path: &str,
        device: kataglyphis_ort::device::Device,
    ) -> Result<BackendLoad> {
        let ort_err = match Self::load_ort_on(model_path, None, device) {
            Ok(load) => return Ok(load),
            Err(err) => err,
        };
        log::warn!("Falling back to tract: {ort_err:#}");
        match Self::load_tract(model_path) {
            Ok(load) => Ok(BackendLoad {
                fallback: Some(format!("{ort_err:#}")),
                ..load
            }),
            Err(tract_err) => Err(anyhow::anyhow!("{ort_err:#}; {tract_err:#}")),
        }
    }

    #[cfg(any(target_os = "linux", target_os = "android", windows))]
    fn load_on(model_path: &str, device: kataglyphis_ort::device::Device) -> Result<BackendLoad> {
        if device.is_explicit() {
            Self::load_ort_on(model_path, None, device)
        } else {
            Self::load_ort_or_tract(model_path, device)
        }
    }

    fn load_backend(model_path: &str, requested: Option<&str>) -> Result<BackendLoad> {
        match requested {
            Some("ort") | Some("onnxruntime") => Self::load_ort(model_path),
            Some("tract") => {
                #[cfg(any(target_os = "linux", target_os = "android", windows))]
                if kataglyphis_ort::device::Device::requested()?.is_explicit() {
                    bail!("KATAGLYPHIS_ONNX_BACKEND=tract conflicts with the requested ORT device");
                }
                Self::load_tract(model_path)
            }
            Some(other) => {
                bail!("Unsupported KATAGLYPHIS_ONNX_BACKEND='{other}'. Use 'tract' or 'ort'.")
            }
            #[cfg(any(target_os = "linux", target_os = "android", windows))]
            None => Self::load_on(model_path, kataglyphis_ort::device::Device::requested()?),
            // No chain ORT exists here, so tract is the backend, not a fallback.
            #[cfg(not(any(target_os = "linux", target_os = "android", windows)))]
            None => Self::load_tract(model_path),
        }
    }

    /// Person-only convenience wrapper (COCO class 0) over [`Self::infer_rgba`].
    pub fn infer_persons_rgba(
        &mut self,
        rgba: &[u8],
        width: u32,
        height: u32,
        score_threshold: f32,
    ) -> Result<Vec<Detection>> {
        self.infer_rgba(rgba, width, height, score_threshold, Some(&[0]))
    }

    /// Run detection, one box per object, and keep only the given COCO class ids; a run that was ended is the error [`RunStopped`].
    /// `None` keeps every class the model emits (e.g. 15 = cat, 16 = dog).
    pub fn infer_rgba(
        &mut self,
        rgba: &[u8],
        width: u32,
        height: u32,
        score_threshold: f32,
        class_filter: Option<&[i64]>,
    ) -> Result<Vec<Detection>> {
        self.infer_every_box(rgba, width, height, score_threshold, class_filter)
            .map(overlap::without_extra_boxes)
    }

    /// [`Self::infer_rgba`] with the extra boxes left in. A caller that drops boxes by a rule of its own takes these and
    /// calls [`overlap::without_extra_boxes`] last: else a box it drops has already removed the ones under it.
    pub fn infer_every_box(
        &mut self,
        rgba: &[u8],
        width: u32,
        height: u32,
        score_threshold: f32,
        class_filter: Option<&[i64]>,
    ) -> Result<Vec<Detection>> {
        let preprocessing = probes::span(Stage::Preprocess);
        let mapping = match self.preprocess {
            PreprocessMode::Letterbox => rgba_to_nchw_f32_letterboxed(
                rgba,
                width,
                height,
                self.input_w,
                self.input_h,
                &mut self.preprocess_buf,
            )?,
            PreprocessMode::Stretch => rgba_to_nchw_f32_stretched(
                rgba,
                width,
                height,
                self.input_w,
                self.input_h,
                &mut self.preprocess_buf,
            )?,
        };
        drop(preprocessing);

        let running = probes::span(Stage::Model);
        let (shape, data) = Self::infer_raw_nchw_f32(
            &mut self.backend,
            &self.preprocess_buf,
            self.input_h,
            self.input_w,
            &self.stopper,
        )
        .context("Failed to run ONNX model")?;
        drop(running);

        let _span = probes::span(Stage::Postprocess);
        let mut detections = postprocess::parse_yolo_like_detections(
            &shape,
            &data,
            score_threshold,
            mapping,
            self.swap_xy,
            coco::NAMES.len(),
        )?;

        if let Some(ids) = class_filter {
            detections.retain(|d| ids.contains(&d.class_id));
        }
        Ok(detections)
    }

    fn infer_raw_nchw_f32(
        backend: &mut Backend,
        input: &[f32],
        input_h: u32,
        input_w: u32,
        stopper: &RunStopper,
    ) -> Result<(Vec<usize>, Vec<f32>)> {
        match backend {
            Backend::Tract { model } => {
                use tract_onnx::prelude::*;

                // tract takes no request to end a run.
                let _ = stopper;

                let shape = [1usize, 3usize, input_h as usize, input_w as usize];
                let tensor = Tensor::from_shape(&shape, input)?;
                let outputs = model
                    .run(tvec!(tensor.into()))
                    .context("Failed to run ONNX model (tract)")?;

                let out = outputs.first().context("Model returned no outputs")?;

                let shape = out.shape().to_vec();
                // `to_plain_array_view` errors unless the storage is plain and really f32.
                let view = out
                    .to_plain_array_view::<f32>()
                    .context("Model output is not plain f32")?;
                let data = view
                    .as_slice()
                    .context("Model output view is not contiguous")?;

                Ok((shape, data.to_vec()))
            }

            #[cfg(any(target_os = "linux", target_os = "android", windows))]
            Backend::Ort { session } => {
                // A view of the preprocess buffer: an owned tensor would copy all of it for every frame.
                let input_tensor = ort::value::TensorRef::from_array_view((
                    [1usize, 3usize, input_h as usize, input_w as usize],
                    input,
                ))
                .context("Failed to create ORT input tensor")?;

                stopper.during(|options| {
                    let outputs = session
                        .run_with_options(ort::inputs![input_tensor], options)
                        .context("Failed to run ONNX model (ort)")?;
                    extract_first_f32_output(&outputs)
                })
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_app_model_is_set_once_to_a_file_and_may_only_repeat() {
        let cell = std::sync::OnceLock::new();
        let file =
            std::env::temp_dir().join(format!("oxidant-app-model-{}.onnx", std::process::id()));
        std::fs::write(&file, b"onnx").unwrap();
        let path = file.to_string_lossy().into_owned();
        assert!(set_once(&cell, "/no/such/model.onnx").is_err());
        assert!(cell.get().is_none(), "a missing file sets nothing");
        set_once(&cell, &path).unwrap();
        set_once(&cell, &path).unwrap();
        let other = std::env::temp_dir().join(format!(
            "oxidant-app-model-other-{}.onnx",
            std::process::id()
        ));
        std::fs::write(&other, b"onnx").unwrap();
        let refused = set_once(&cell, &other.to_string_lossy()).unwrap_err();
        assert!(refused.to_string().contains("already"), "{refused}");
        std::fs::remove_file(file).unwrap();
        std::fs::remove_file(other).unwrap();
    }

    #[test]
    fn an_explicit_path_wins_and_a_blank_one_does_not() {
        assert_eq!(resolve_model_path(Some("models/x.onnx")), "models/x.onnx");
        assert_ne!(resolve_model_path(Some("  ")), "  ");
    }

    #[test]
    fn the_model_beside_an_exe_counts_only_when_it_exists() {
        let root = std::env::temp_dir().join(format!("oxidant-model-{}", std::process::id()));
        assert_eq!(bundled_model_in(&root), None);
        let mut found = Vec::new();
        // The Linux bundle's folder first: the one beside the exe wins once it is there too.
        for model in [model_under(&root.join("data")), model_under(&root)] {
            std::fs::create_dir_all(model.parent().expect("models dir")).expect("create it");
            std::fs::write(&model, b"onnx").expect("write model");
            found.push((
                bundled_model_in(&root),
                model.to_string_lossy().into_owned(),
            ));
        }
        std::fs::remove_dir_all(&root).expect("remove temp root");
        for (path, model) in found {
            assert_eq!(path, Some(model));
        }
    }

    #[test]
    fn the_checkout_fallback_is_the_workspace_model() {
        let path = default_model_path();
        assert!(std::path::Path::new(&path)
            .ends_with(std::path::Path::new("resources/models").join(MODEL_FILE)));
    }
}
