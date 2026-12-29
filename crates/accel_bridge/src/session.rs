//! A model on ONNX Runtime for the engine, in the C++ namespace `kataglyphis::oxidant::accel::session`:
//! `kataglyphis_ort`'s `ModelSession`. The engine keeps its own types, its lock and its error codes, which a status here
//! maps to one by one; an input is borrowed, and an output stays ONNX Runtime's until the engine copied it.

use std::path::{Path, PathBuf};

use kataglyphis_core::{config, ort_dylib};
use kataglyphis_ort::device::{providers_for_device, require_available, Device};
use kataglyphis_ort::ort_plugin;
use kataglyphis_ort::ort_runtime::ensure_ort_loaded;
use kataglyphis_ort::provider::ProviderUnavailable;
use kataglyphis_ort::session::{self as ort_session, LoadError, ModelSession, RunError};

use crate::{guarded, nothing};

#[allow(unsafe_code)]
#[cxx::bridge(namespace = "kataglyphis::oxidant::accel::session")]
pub mod ffi {
    /// The engine's `ExecutionProvider`, value for value.
    #[derive(Debug)]
    enum Provider {
        Cpu = 0,
        Cuda = 1,
        MigraphX = 2,
        DirectMl = 3,
        Xnnpack = 4,
        Dnnl = 5,
        Qnn = 6,
        Spacemit = 7,
    }

    /// How a call ended, as far as the engine's `OnnxError` tells the reasons apart.
    #[derive(Debug)]
    enum Status {
        Ok = 0,
        /// ONNX Runtime did not load or refused a setting: the engine's `SessionCreationFailed`.
        Settings = 1,
        Profiling = 2,
        ProviderUnavailable = 3,
        Model = 4,
        /// No model is open.
        NotOpen = 5,
        /// An input's values are not as many as its shape says.
        InputShape = 6,
        Input = 7,
        Run = 8,
        /// An output is no dense float tensor.
        OutputType = 9,
        /// No profile is being written.
        NotProfiling = 10,
        /// OxidANT panicked; its reason says why.
        Failed = 11,
    }

    /// The engine's `SessionConfig`; an empty profile prefix writes none.
    #[derive(Clone, Copy, Debug)]
    struct Settings<'a> {
        model: &'a [u8],
        provider: Provider,
        /// The card's number, which the providers that compute on the CPU ignore.
        device_id: i32,
        intra_threads: i32,
        inter_threads: i32,
        parallel: bool,
        memory_pattern: bool,
        profile_prefix: &'a [u8],
    }

    /// `Ok` and an empty reason after a success.
    #[derive(Debug, PartialEq)]
    struct Failure {
        status: Status,
        reason: String,
    }

    /// One named input of a run, its values in row-major order.
    #[derive(Clone, Copy, Debug)]
    struct Input<'a> {
        name: &'a [u8],
        values: &'a [f32],
        shape: &'a [usize],
    }

    /// An input's or an output's shape as the model's file declares it, -1 for a dynamic side.
    #[derive(Debug, Default, PartialEq)]
    struct Declared {
        /// Whether the model has one of this name.
        known: bool,
        tensor: bool,
        sides: Vec<i64>,
    }

    /// A text the model or ONNX Runtime gave, or why there is none.
    #[derive(Debug, PartialEq)]
    struct Text {
        failure: Failure,
        text: String,
    }

    extern "Rust" {
        type Session;
        type Outputs;

        /// Names the ONNX Runtime the engine links, before anything here loads one; `false` when another one was named.
        fn host_links(library: &[u8]) -> bool;
        /// The threads of a session whose host names no count: the usable CPUs but one, 1 to 8.
        fn shipped_threads() -> i32;
        /// Whether the loaded ONNX Runtime has the provider; for a plugin, whether its module is on disk.
        fn provider_available(provider: Provider) -> bool;
        /// Makes a plugin provider known to this process's ONNX Runtime; a built-in provider needs nothing.
        fn register_plugin(provider: Provider) -> Failure;

        fn new_session() -> Box<Session>;
        /// Loads the model; whatever was open before is closed first, and a failure leaves nothing open.
        fn open(self: &mut Session, settings: &Settings) -> Failure;
        fn is_open(self: &Session) -> bool;
        /// The threads within an operator the open session was given; 0 without one.
        fn intra_threads(self: &Session) -> i32;
        /// Runs the model; several threads may call it at once.
        fn run(self: &Session, inputs: &[Input]) -> Box<Outputs>;
        fn input_names(self: &Session) -> Vec<String>;
        fn output_names(self: &Session) -> Vec<String>;
        fn input_shape(self: &Session, name: &[u8]) -> Declared;
        fn output_shape(self: &Session, name: &[u8]) -> Declared;
        /// The model's custom metadata under `key`, empty when it has none.
        fn custom_metadata(self: &Session, key: &[u8]) -> Text;
        /// Ends the profile and names its file.
        fn end_profiling(self: &mut Session) -> Text;

        fn failure(self: &Outputs) -> Failure;
        /// How long ONNX Runtime took.
        fn milliseconds(self: &Outputs) -> f64;
        fn count(self: &Outputs) -> usize;
        /// The shape of an output below `count`, in the model's order.
        fn shape(self: &Outputs, index: usize) -> &[i64];
        fn values(self: &Outputs, index: usize) -> &[f32];
    }
}

/// The engine's session, closed until `open`.
#[derive(Default)]
pub struct Session {
    open: Option<ModelSession>,
}

/// What a run gave: its outputs, or why there are none.
pub struct Outputs(Result<ort_session::Outputs, (ffi::Status, String)>);

/// The first library named stays, as ONNX Runtime can load once only.
pub fn host_links(library: &[u8]) -> bool {
    guarded(
        || path(library).is_some_and(|library| ort_dylib::host_links(&library)),
        nothing,
    )
}

/// The rule every OxidANT session follows, so the engine's does too.
pub fn shipped_threads() -> i32 {
    guarded(
        || i32::try_from(config::family_threads(config::usable_cpus())).unwrap_or(1),
        |_| 1,
    )
}

/// `false` too when no ONNX Runtime loads.
pub fn provider_available(provider: ffi::Provider) -> bool {
    guarded(|| available(provider).is_ok(), nothing)
}

/// The module's device is tried on session options that are thrown away; the registration stays.
pub fn register_plugin(provider: ffi::Provider) -> ffi::Failure {
    guarded(|| ended(registered(provider)), panicked)
}

/// A session with no model, as the engine's constructor leaves one.
pub fn new_session() -> Box<Session> {
    guarded(Box::default, nothing)
}

impl Session {
    pub fn open(&mut self, settings: &ffi::Settings) -> ffi::Failure {
        guarded(
            || {
                // Before the load, which may need the card's memory the old session holds.
                self.open = None;
                ended(load(settings).map(|session| self.open = Some(session)))
            },
            panicked,
        )
    }

    pub fn is_open(&self) -> bool {
        guarded(|| self.open.is_some(), nothing)
    }

    pub fn intra_threads(&self) -> i32 {
        guarded(
            || {
                let threads = self.open.as_ref().map_or(0, ModelSession::intra_threads);
                i32::try_from(threads).unwrap_or(i32::MAX)
            },
            nothing,
        )
    }

    pub fn run(&self, inputs: &[ffi::Input]) -> Box<Outputs> {
        guarded(
            || Box::new(Outputs(self.outputs(inputs))),
            |reason| Box::new(Outputs(Err((ffi::Status::Failed, reason)))),
        )
    }

    pub fn input_names(&self) -> Vec<String> {
        guarded(|| self.names(ModelSession::input_names), nothing)
    }

    pub fn output_names(&self) -> Vec<String> {
        guarded(|| self.names(ModelSession::output_names), nothing)
    }

    pub fn input_shape(&self, name: &[u8]) -> ffi::Declared {
        guarded(|| self.declared(name, ModelSession::input_shape), nothing)
    }

    pub fn output_shape(&self, name: &[u8]) -> ffi::Declared {
        guarded(|| self.declared(name, ModelSession::output_shape), nothing)
    }

    pub fn custom_metadata(&self, key: &[u8]) -> ffi::Text {
        guarded(
            || text(self.metadata(key)),
            |reason| text(Err((ffi::Status::Failed, reason))),
        )
    }

    pub fn end_profiling(&mut self) -> ffi::Text {
        guarded(
            || text(self.profile()),
            |reason| text(Err((ffi::Status::Failed, reason))),
        )
    }

    fn outputs(
        &self,
        inputs: &[ffi::Input],
    ) -> Result<ort_session::Outputs, (ffi::Status, String)> {
        let session = self.open.as_ref().ok_or_else(not_open)?;
        let mut named = Vec::with_capacity(inputs.len());
        for input in inputs {
            let name = std::str::from_utf8(input.name)
                .map_err(|_| (ffi::Status::Run, "an input's name is not UTF-8".to_owned()))?;
            named.push(ort_session::Input {
                name,
                values: input.values,
                shape: input.shape,
            });
        }
        session.run(&named).map_err(|refused| match refused {
            RunError::InputShape => (
                ffi::Status::InputShape,
                "an input's values are not as many as its shape says".to_owned(),
            ),
            RunError::Input(why) => (ffi::Status::Input, why),
            RunError::Run(why) => (ffi::Status::Run, why),
            RunError::OutputType => (
                ffi::Status::OutputType,
                "an output is no dense float tensor".to_owned(),
            ),
        })
    }

    fn names(&self, of: impl Fn(&ModelSession) -> Vec<String>) -> Vec<String> {
        self.open.as_ref().map(of).unwrap_or_default()
    }

    fn declared(
        &self,
        name: &[u8],
        of: impl Fn(&ModelSession, &str) -> Option<Option<ort_session::DeclaredShape>>,
    ) -> ffi::Declared {
        let found = self
            .open
            .as_ref()
            .zip(std::str::from_utf8(name).ok())
            .and_then(|(session, name)| of(session, name));
        let Some(shape) = found else {
            return ffi::Declared::default();
        };
        let side = |side: Option<usize>| side.and_then(|s| i64::try_from(s).ok()).unwrap_or(-1);
        ffi::Declared {
            known: true,
            tensor: shape.is_some(),
            sides: shape.into_iter().flatten().map(side).collect(),
        }
    }

    fn metadata(&self, key: &[u8]) -> Result<String, (ffi::Status, String)> {
        let session = self.open.as_ref().ok_or_else(not_open)?;
        let key = std::str::from_utf8(key).unwrap_or_default();
        match session.custom_metadata(key) {
            Ok(value) => Ok(value.unwrap_or_default()),
            Err(why) => Err((ffi::Status::Model, why.to_string())),
        }
    }

    fn profile(&mut self) -> Result<String, (ffi::Status, String)> {
        let session = self.open.as_mut().ok_or_else(not_open)?;
        match session.end_profiling() {
            Some(Ok(file)) => Ok(file),
            Some(Err(why)) => Err((ffi::Status::Profiling, why.to_string())),
            None => Err((
                ffi::Status::NotProfiling,
                "no profile is being written".to_owned(),
            )),
        }
    }
}

impl Outputs {
    pub fn failure(&self) -> ffi::Failure {
        guarded(
            || match &self.0 {
                Ok(_) => ended(Ok(())),
                Err((status, reason)) => ended(Err((*status, reason.clone()))),
            },
            panicked,
        )
    }

    pub fn milliseconds(&self) -> f64 {
        guarded(
            || {
                self.0
                    .as_ref()
                    .map_or(0.0, |outputs| outputs.took.as_secs_f64() * 1e3)
            },
            nothing,
        )
    }

    pub fn count(&self) -> usize {
        guarded(
            || self.0.as_ref().map_or(0, ort_session::Outputs::len),
            nothing,
        )
    }

    pub fn shape(&self, index: usize) -> &[i64] {
        guarded(
            || self.output(index).map_or(&[][..], |(shape, _)| shape),
            nothing,
        )
    }

    pub fn values(&self, index: usize) -> &[f32] {
        guarded(
            || self.output(index).map_or(&[][..], |(_, values)| values),
            nothing,
        )
    }

    fn output(&self, index: usize) -> Option<(&[i64], &[f32])> {
        self.0.as_ref().ok().and_then(|outputs| outputs.get(index))
    }
}

/// A path from C++: any bytes where the system takes any, else UTF-8.
#[cfg(unix)]
fn path(bytes: &[u8]) -> Option<PathBuf> {
    use std::os::unix::ffi::OsStrExt;
    Some(Path::new(std::ffi::OsStr::from_bytes(bytes)).to_path_buf())
}

#[cfg(not(unix))]
fn path(bytes: &[u8]) -> Option<PathBuf> {
    std::str::from_utf8(bytes)
        .ok()
        .map(|text| Path::new(text).to_path_buf())
}

/// The device a provider runs on; an NPU has no second one to number.
fn device(provider: ffi::Provider, id: i32) -> Result<Device, String> {
    let only = |device: Device| match id {
        0 => Ok(device),
        _ => Err(format!(
            "ProviderUnavailable: there is one NPU, and device_id names number {id}"
        )),
    };
    match provider {
        ffi::Provider::Cpu => Ok(Device::Cpu),
        ffi::Provider::Cuda => Ok(Device::Cuda(Some(id))),
        ffi::Provider::MigraphX => Ok(Device::Migraphx(Some(id))),
        ffi::Provider::DirectMl => Ok(Device::Directml(Some(id))),
        ffi::Provider::Xnnpack => Ok(Device::Xnnpack),
        ffi::Provider::Dnnl => Ok(Device::Dnnl),
        ffi::Provider::Qnn => only(Device::Qnn),
        ffi::Provider::Spacemit => only(Device::Spacemit),
        other => Err(format!(
            "ProviderUnavailable: there is no provider {}",
            other.repr
        )),
    }
}

fn load(settings: &ffi::Settings) -> Result<ModelSession, (ffi::Status, String)> {
    let refused = |why: &str| (ffi::Status::Settings, why.to_owned());
    if settings.device_id < 0 {
        return Err(refused("device_id is negative"));
    }
    let device = device(settings.provider, settings.device_id)
        .map_err(|why| (ffi::Status::ProviderUnavailable, why))?;
    let count =
        |threads: i32| usize::try_from(threads).map_err(|_| refused("a thread count is negative"));
    let model = path(settings.model).ok_or_else(|| {
        (
            ffi::Status::Model,
            "the model's path is not UTF-8".to_owned(),
        )
    })?;
    let profile = match settings.profile_prefix {
        [] => None,
        prefix => Some(path(prefix).ok_or_else(|| {
            (
                ffi::Status::Profiling,
                "the profile's path is not UTF-8".to_owned(),
            )
        })?),
    };
    let settings = ort_session::Settings {
        intra_threads: count(settings.intra_threads)?,
        inter_threads: Some(count(settings.inter_threads)?),
        spin: true,
        parallel: settings.parallel,
        memory_pattern: settings.memory_pattern,
        profile: profile.as_deref(),
    };
    ModelSession::load(&model, device, &settings).map_err(|failed| {
        let reason = failed.to_string();
        let status = match failed {
            LoadError::Settings(_) => ffi::Status::Settings,
            LoadError::Profile(_) => ffi::Status::Profiling,
            LoadError::Provider(why) if !why.is::<ProviderUnavailable>() => ffi::Status::Settings,
            LoadError::Provider(_) => ffi::Status::ProviderUnavailable,
            LoadError::Model(_) => ffi::Status::Model,
        };
        (status, reason)
    })
}

fn available(provider: ffi::Provider) -> Result<(), String> {
    let device = device(provider, 0)?;
    ensure_ort_loaded().map_err(|why| format!("{why:#}"))?;
    for provider in providers_for_device(device, 0).map_err(|why| format!("{why:#}"))? {
        require_available(provider.as_ref()).map_err(|why| format!("{why:#}"))?;
    }
    Ok(())
}

fn registered(provider: ffi::Provider) -> Result<(), (ffi::Status, String)> {
    let refused = |why: String| (ffi::Status::ProviderUnavailable, why);
    let device = device(provider, 0).map_err(refused)?;
    ensure_ort_loaded().map_err(|why| (ffi::Status::Settings, format!("{why:#}")))?;
    for provider in providers_for_device(device, 0).map_err(|why| refused(format!("{why:#}")))? {
        if ort_plugin::named(provider.name()).is_some() {
            ort_plugin::register(provider.name()).map_err(refused)?;
        }
    }
    Ok(())
}

fn not_open() -> (ffi::Status, String) {
    (ffi::Status::NotOpen, "no model is open".to_owned())
}

fn ended(result: Result<(), (ffi::Status, String)>) -> ffi::Failure {
    let (status, reason) = result.err().unwrap_or((ffi::Status::Ok, String::new()));
    ffi::Failure { status, reason }
}

fn panicked(reason: String) -> ffi::Failure {
    ended(Err((ffi::Status::Failed, reason)))
}

fn text(result: Result<String, (ffi::Status, String)>) -> ffi::Text {
    let (text, failed) = match result {
        Ok(text) => (text, Ok(())),
        Err(failed) => (String::new(), Err(failed)),
    };
    ffi::Text {
        failure: ended(failed),
        text,
    }
}

#[cfg(test)]
mod tests;
