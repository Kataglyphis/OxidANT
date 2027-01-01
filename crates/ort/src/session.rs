//! One ONNX Runtime session over a model file, on a device: built the same way for the detector here and for a host's
//! engine, which gives any float or whole-number inputs by name and reads every output ([`ModelSession`]).

use std::fmt::Debug;
use std::path::Path;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use log::info;
use ort::session::builder::SessionBuilder;
use ort::session::Session;
use ort::value::{DynValue, PrimitiveTensorElementType, TensorRef, ValueType};

use crate::device::{provider_label, providers_for_device, with_provider, Device};
use crate::ort_ext::{run_shared, OrtResultExt, Provider};

/// How a session computes, apart from its device.
#[derive(Debug, Clone, Copy)]
pub struct Settings<'a> {
    /// ONNX Runtime's threads within an operator; 0 leaves the count to ONNX Runtime.
    pub intra_threads: usize,
    /// The threads between operators, which only `parallel` uses; `None` leaves them to ONNX Runtime.
    pub inter_threads: Option<usize>,
    /// Whether the threads spin between two operators.
    pub spin: bool,
    pub parallel: bool,
    pub memory_pattern: bool,
    /// Where a profile is written: ONNX Runtime adds a time and `.json` to this path.
    pub profile: Option<&'a Path>,
}

/// Which step of a load failed, with its reason; a missing provider stays a `ProviderUnavailable` inside it.
#[derive(Debug)]
pub enum LoadError {
    Settings(anyhow::Error),
    Profile(anyhow::Error),
    Provider(anyhow::Error),
    Model(anyhow::Error),
}

impl LoadError {
    /// The reason alone, for a caller that tells no steps apart.
    pub fn into_reason(self) -> anyhow::Error {
        match self {
            Self::Settings(why) | Self::Profile(why) | Self::Provider(why) | Self::Model(why) => {
                why
            }
        }
    }
}

impl std::fmt::Display for LoadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Settings(why) | Self::Profile(why) | Self::Provider(why) | Self::Model(why) => {
                write!(f, "{why:#}")
            }
        }
    }
}

/// Spinning suits back-to-back inference runs. SpacemiT's plugin brings its own workers on the AI cores, so ORT's pool
/// would only keep ordinary cores busy: one thread, without spinning, as measured on a K3.
fn intra_op_pool(provider: Option<&str>, spin: bool, threads: usize) -> (bool, usize) {
    match provider {
        Some("SpacemiTExecutionProvider") => (false, 1),
        _ => (spin, threads),
    }
}

/// DirectML takes neither parallel operators nor memory patterns; `with_provider` switches the patterns off.
fn one_operator_at_a_time(provider: Option<&str>) -> bool {
    provider == Some("DmlExecutionProvider")
}

/// Which file a session reads, for a provider that keeps a compiled model.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Source<'a> {
    /// The model itself.
    Model,
    /// The model, and what the provider makes of it goes to this file.
    ModelInto(&'a Path),
    /// What an earlier load wrote.
    Compiled(&'a Path),
}

/// Loads the compiled model in `kept`, or compiles it anew when there is none or it does not load.
fn kept_or_compiled<T, E: std::fmt::Display>(
    kept: &Path,
    mut load: impl FnMut(Source) -> Result<T, E>,
) -> Result<T, E> {
    if kept.is_file() {
        match load(Source::Compiled(kept)) {
            Ok(loaded) => return Ok(loaded),
            Err(err) => log::warn!("{} is compiled anew: {err:#}", kept.display()),
        }
    }
    info!("the model is compiled for this device once; it takes some seconds");
    // Renamed when it is whole: a program that ends in between leaves no half model under the name.
    let part = kept.with_extension(format!("{}.part", std::process::id()));
    let loaded = load(Source::ModelInto(&part));
    let moved = loaded.is_ok().then(|| std::fs::rename(&part, kept));
    if let Some(Err(err)) = moved {
        log::warn!(
            "the compiled model is not kept in {}: {err}",
            kept.display()
        );
    }
    let _ = std::fs::remove_file(&part);
    loaded
}

/// The session of `model` on `provider`, whose compiled model is used or made where it keeps one.
pub fn create_session(
    model: &Path,
    provider: Option<&dyn Provider>,
    card: Option<i32>,
    settings: &Settings,
) -> Result<Session, LoadError> {
    let open = |source: Source| open_session(model, source, provider, card, settings);
    match provider.and_then(|provider| provider.compiled_model(model)) {
        Some(kept) => kept_or_compiled(&kept, open),
        None => open(Source::Model),
    }
}

fn open_session(
    model: &Path,
    source: Source,
    provider: Option<&dyn Provider>,
    card: Option<i32>,
    settings: &Settings,
) -> Result<Session, LoadError> {
    // A new builder for each provider: a failed append leaves its options behind, and AMD's plugin refuses another provider's.
    let mut builder = crate::ort_runtime::session_builder().map_err(LoadError::Settings)?;
    if let Some(prefix) = settings.profile {
        builder = builder
            .with_profiling(prefix)
            .with_ort_context("Failed to enable ORT profiling")
            .map_err(LoadError::Profile)?;
    }
    builder = with_settings(builder, provider.map(|p| p.name()), settings)
        .map_err(LoadError::Settings)?;
    if let Some(provider) = provider {
        builder =
            with_provider(builder, provider, card, Some(model)).map_err(LoadError::Provider)?;
    }
    if let Source::ModelInto(file) = source {
        builder = keeping_the_compiled_model(builder, file).map_err(LoadError::Settings)?;
    }
    builder
        .commit_from_file(match source {
            Source::Compiled(file) => file,
            Source::Model | Source::ModelInto(_) => model,
        })
        .with_ort_context("Failed to load ONNX model (ort)")
        .map_err(LoadError::Model)
}

fn with_settings(
    mut builder: SessionBuilder,
    provider: Option<&str>,
    settings: &Settings,
) -> anyhow::Result<SessionBuilder> {
    let (spin, threads) = intra_op_pool(provider, settings.spin, settings.intra_threads);
    builder = builder
        .with_intra_op_spinning(spin)
        .with_ort_context("Failed to set ORT intra-op spinning")?;
    if threads > 0 {
        builder = builder
            .with_intra_threads(threads)
            .with_ort_context("Failed to set ORT intra-op threads")?;
    }
    if let Some(threads) = settings.inter_threads {
        builder = builder
            .with_inter_threads(threads)
            .with_ort_context("Failed to set ORT inter-op threads")?;
    }
    builder
        .with_parallel_execution(settings.parallel && !one_operator_at_a_time(provider))
        .with_ort_context("Failed to set the ORT execution mode")?
        .with_memory_pattern(settings.memory_pattern)
        .with_ort_context("Failed to set the ORT memory patterns")
}

fn keeping_the_compiled_model(
    mut builder: SessionBuilder,
    file: &Path,
) -> anyhow::Result<SessionBuilder> {
    for (key, value) in [
        ("ep.context_enable", "1"),
        ("ep.context_embed_mode", "1"),
        ("ep.context_file_path", &file.to_string_lossy()),
    ] {
        builder = builder
            .with_config_entry(key, value)
            .with_ort_context("Failed to ask ONNX Runtime for the compiled model")?;
    }
    Ok(builder)
}

/// What an input may hold: `f32`, or `i64` for the tokens of a text.
pub trait Number: PrimitiveTensorElementType + Copy + Debug + 'static {}

impl Number for f32 {}
impl Number for i64 {}

/// One named input: `values` in row-major order, as many as `shape` has elements.
#[derive(Debug, Clone, Copy)]
pub struct Input<'a, T = f32> {
    pub name: &'a str,
    pub values: &'a [T],
    pub shape: &'a [usize],
}

/// Why a run gave no outputs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RunError {
    /// An input's values are not as many as its shape says.
    InputShape,
    /// ONNX Runtime refused an input as a tensor.
    Input(String),
    /// ONNX Runtime refused or failed the run, an unknown input name among it.
    Run(String),
    /// An output is no dense float tensor.
    OutputType,
}

/// The shape a model's file declares for an input or an output, `None` for a dynamic side.
pub type DeclaredShape = Vec<Option<usize>>;

/// A model on a device for a host with its own types; [`ModelSession::run`] may be called from several threads.
pub struct ModelSession {
    session: Session,
    device: Device,
    label: &'static str,
    intra_threads: usize,
    profiling: bool,
    /// Held during a run on a device of [`runs_one_by_one`].
    alone: Mutex<()>,
}

/// The outputs of one run in the model's order, each a dense float tensor.
#[derive(Debug)]
pub struct Outputs {
    values: Vec<DynValue>,
    pub took: Duration,
}

impl Outputs {
    pub fn len(&self) -> usize {
        self.values.len()
    }

    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    /// The shape and the values of output `index`, where ONNX Runtime wrote them; `None` past the last one.
    pub fn get(&self, index: usize) -> Option<(&[i64], &[f32])> {
        let (shape, values) = self.values.get(index)?.try_extract_tensor::<f32>().ok()?;
        Some((shape, values))
    }
}

impl std::fmt::Debug for ModelSession {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ModelSession")
            .field("device", &self.device)
            .field("profiling", &self.profiling)
            .finish_non_exhaustive()
    }
}

impl ModelSession {
    /// Loads `model` on `device`, which runs or fails; `auto` belongs to the detector, which knows an input to time.
    pub fn load(model: &Path, device: Device, settings: &Settings) -> Result<Self, LoadError> {
        if device == Device::Auto {
            let why = anyhow::anyhow!("a model of unknown inputs needs a named device, not auto");
            return Err(LoadError::Settings(why));
        }
        crate::ort_runtime::ensure_ort_loaded().map_err(LoadError::Settings)?;
        let providers =
            providers_for_device(device, settings.intra_threads).map_err(LoadError::Provider)?;
        let provider = providers.first().map(|provider| provider.as_ref());
        let session = create_session(model, provider, device.card(), settings)?;
        let name = provider.map(|provider| provider.name());
        let label = provider_label(name);
        info!("ORT session created on {label} from {}", model.display());
        Ok(Self {
            session,
            device,
            label,
            intra_threads: intra_op_pool(name, settings.spin, settings.intra_threads).1,
            profiling: settings.profile.is_some(),
            alone: Mutex::new(()),
        })
    }

    /// The device's short name, `cpu` for a session without a provider.
    pub fn device(&self) -> &'static str {
        self.label
    }

    /// The intra-op threads the session was given.
    pub fn intra_threads(&self) -> usize {
        self.intra_threads
    }

    /// Runs the model on `inputs`, all of one type and borrowed, never copied, and returns every output.
    pub fn run<T: Number>(&self, inputs: &[Input<T>]) -> Result<Outputs, RunError> {
        self.run_and(inputs, false)
    }

    /// [`Self::run`] for an input much larger than the usual ones: what the run took of the processor's memory goes back to
    /// the system, which a session else keeps until it is dropped. The next run takes its memory anew.
    pub fn run_large<T: Number>(&self, inputs: &[Input<T>]) -> Result<Outputs, RunError> {
        self.run_and(inputs, true)
    }

    fn run_and<T: Number>(
        &self,
        inputs: &[Input<T>],
        gives_back: bool,
    ) -> Result<Outputs, RunError> {
        let mut tensors = Vec::with_capacity(inputs.len());
        for input in inputs {
            let elements = input
                .shape
                .iter()
                .try_fold(1_usize, |all, side| all.checked_mul(*side));
            if elements != Some(input.values.len()) {
                return Err(RunError::InputShape);
            }
            let tensor = TensorRef::from_array_view((input.shape, input.values))
                .map_err(|why| RunError::Input(why.to_string()))?;
            tensors.push((input.name, tensor));
        }
        let _alone = runs_one_by_one(self.device)
            .then(|| self.alone.lock().unwrap_or_else(PoisonError::into_inner));
        let started = Instant::now();
        let values = run_shared(&self.session, &tensors, gives_back)
            .map_err(|why| RunError::Run(why.to_string()))?;
        let took = started.elapsed();
        if values
            .iter()
            .any(|value| value.try_extract_tensor::<f32>().is_err())
        {
            return Err(RunError::OutputType);
        }
        Ok(Outputs { values, took })
    }

    pub fn input_names(&self) -> Vec<String> {
        names(self.session.inputs())
    }

    pub fn output_names(&self) -> Vec<String> {
        names(self.session.outputs())
    }

    /// The declared shape of input `name`: `None` without such an input, `Some(None)` for one that is no tensor.
    pub fn input_shape(&self, name: &str) -> Option<Option<DeclaredShape>> {
        declared(self.session.inputs(), name)
    }

    /// [`Self::input_shape`] for an output.
    pub fn output_shape(&self, name: &str) -> Option<Option<DeclaredShape>> {
        declared(self.session.outputs(), name)
    }

    /// The model's custom metadata under `key`; `None` when it has none.
    pub fn custom_metadata(&self, key: &str) -> ort::Result<Option<String>> {
        Ok(self.session.metadata()?.custom(key))
    }

    /// Ends the profile and names its file; `None` when none is running.
    pub fn end_profiling(&mut self) -> Option<ort::Result<String>> {
        std::mem::take(&mut self.profiling).then(|| self.session.end_profiling())
    }
}

/// Whether two runs of a session must not overlap: DirectML forbids it, and MIGraphX compiles a model with dynamic sides
/// in its first run, where a second one crashes the process.
fn runs_one_by_one(device: Device) -> bool {
    matches!(device, Device::Directml(_) | Device::Migraphx(_))
}

fn names(outlets: &[ort::value::Outlet]) -> Vec<String> {
    outlets.iter().map(|o| o.name().to_owned()).collect()
}

fn declared(outlets: &[ort::value::Outlet], name: &str) -> Option<Option<DeclaredShape>> {
    let outlet = outlets.iter().find(|outlet| outlet.name() == name)?;
    Some(match outlet.dtype() {
        ValueType::Tensor { shape, .. } => Some(
            shape
                .iter()
                .map(|side| usize::try_from(*side).ok())
                .collect(),
        ),
        _ => None,
    })
}

#[cfg(test)]
mod tests;
