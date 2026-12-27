use anyhow::{anyhow, Result};
use log::info;
use ort::session::builder::SessionBuilder;
use ort::session::Session;

use super::adapters::{entries_of, Entry};
use super::devices::{DeviceKind, DeviceProbe};
use super::model_utils::validate_model_path;
use crate::ort_ext::OrtResultExt;
use crate::provider::ProviderUnavailable;
use kataglyphis_core::config;

const DEFAULT_INPUT_DIMS: (u32, u32) = (640, 640);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Device {
    Cpu,
    Auto,
    /// CUDA's number for the card; `None` is ORT's default, card 0.
    Cuda(Option<i32>),
    Migraphx,
    /// The card's place in DXGI's list; `None` is `KATAGLYPHIS_DIRECTML_DEVICE_ID`'s, else ORT's own choice.
    Directml(Option<i32>),
    Xnnpack,
    Dnnl,
    /// The AI cores of a SpacemiT K3.
    Spacemit,
    /// The NPU of a Snapdragon.
    Qnn,
}

/// Qualcomm's plugin exists for these targets only.
const HAS_QNN: bool = cfg!(all(
    target_arch = "aarch64",
    any(target_os = "linux", windows)
));

/// Every name [`Device::parse`] takes on this target but `auto`, `cpu` first.
#[cfg(all(target_os = "linux", target_arch = "aarch64"))]
pub(super) const NAMED: &[&str] = &["cpu", "qnn", "cuda", "migraphx", "xnnpack", "dnnl"];
#[cfg(all(
    target_os = "linux",
    not(any(target_arch = "riscv64", target_arch = "aarch64"))
))]
pub(super) const NAMED: &[&str] = &["cpu", "cuda", "migraphx", "xnnpack", "dnnl"];
#[cfg(all(target_os = "linux", target_arch = "riscv64"))]
pub(super) const NAMED: &[&str] = &["cpu", "spacemit", "cuda", "migraphx", "xnnpack", "dnnl"];
#[cfg(all(windows, target_arch = "aarch64"))]
pub(super) const NAMED: &[&str] = &["cpu", "qnn", "directml", "cuda", "xnnpack", "dnnl"];
#[cfg(all(windows, not(target_arch = "aarch64")))]
pub(super) const NAMED: &[&str] = &["cpu", "cuda", "directml", "xnnpack", "dnnl"];
/// The image's Android ORT carries XNNPACK alone beside the CPU (hub `build-android.sh`).
#[cfg(target_os = "android")]
pub(super) const NAMED: &[&str] = &["cpu", "xnnpack"];

/// What `auto` times against the CPU: XNNPACK on Android, untimed (TP-W5.3), DirectML on Windows (owner, M2) with a Snapdragon's
/// NPU before it, else CUDA then MIGraphX.
fn auto_devices(windows: bool) -> &'static [Device] {
    if cfg!(target_os = "android") {
        &[Device::Xnnpack]
    } else if windows && HAS_QNN {
        &[Device::Qnn, Device::Directml(None)]
    } else if windows {
        &[Device::Directml(None)]
    } else {
        &[Device::Cuda(None), Device::Migraphx]
    }
}

impl Device {
    /// A device's name, with `:N` after it for a card of CUDA's or DirectML's own.
    pub(super) fn parse(value: &str) -> Result<Self> {
        let unsupported =
            || anyhow!("Unsupported KATAGLYPHIS_ORT_DEVICE='{value}' on this platform");
        let name = value.trim().to_ascii_lowercase();
        let (name, card) = match name.split_once(':') {
            Some((name, card)) => (name, Some(card_number(card).ok_or_else(unsupported)?)),
            None => (name.as_str(), None),
        };
        match (name, card) {
            ("cpu", None) => Ok(Self::Cpu),
            ("auto", None) => Ok(Self::Auto),
            ("cuda", card) if !cfg!(target_os = "android") => Ok(Self::Cuda(card)),
            ("migraphx", None) if cfg!(target_os = "linux") => Ok(Self::Migraphx),
            ("directml", card) if cfg!(windows) => Ok(Self::Directml(card)),
            ("xnnpack", None) => Ok(Self::Xnnpack),
            ("dnnl", None) if !cfg!(target_os = "android") => Ok(Self::Dnnl),
            ("spacemit", None) if cfg!(all(target_os = "linux", target_arch = "riscv64")) => {
                Ok(Self::Spacemit)
            }
            ("qnn", None) if HAS_QNN => Ok(Self::Qnn),
            _ => Err(unsupported()),
        }
    }

    /// What a load without a named device takes: `KATAGLYPHIS_ORT_DEVICE`, or its default here.
    pub(super) fn requested() -> Result<Self> {
        Self::in_package(config::ort_device(), config::package_ort_device())
    }

    /// A package takes its own device, a card of it, `cpu` and `auto`: it carries no other provider's libraries.
    fn in_package(value: &str, package: Option<&str>) -> Result<Self> {
        let Some(package) = package else {
            return Self::parse(value);
        };
        let own = Self::parse(package).map_err(|_| {
            anyhow!("this package was built for '{package}', which is no device on this platform")
        })?;
        match Self::parse(value) {
            Ok(device)
                if matches!(device, Self::Cpu | Self::Auto)
                    || std::mem::discriminant(&device) == std::mem::discriminant(&own) =>
            {
                Ok(device)
            }
            _ => Err(anyhow!(
                "KATAGLYPHIS_ORT_DEVICE='{value}' is not in this package; it takes {}cpu and auto",
                if own == Self::Cpu {
                    String::new()
                } else {
                    format!("{package}, ")
                }
            )),
        }
    }

    /// What an app asks at its start. A package without a device of its own starts with any value; its load names a wrong one.
    pub(super) fn check_at_start(value: &str, package: Option<&str>) -> Result<()> {
        package.map_or(Ok(()), |_| Self::in_package(value, package).map(drop))
    }

    /// Exhaustive on purpose: a new provider must say what it runs on.
    fn kind(self) -> DeviceKind {
        match self {
            Self::Cpu | Self::Auto | Self::Xnnpack | Self::Dnnl => DeviceKind::Cpu,
            Self::Cuda(_) | Self::Migraphx | Self::Directml(_) => DeviceKind::Gpu,
            Self::Spacemit | Self::Qnn => DeviceKind::Npu,
        }
    }

    /// The card it names, for the CUDA kernel check; plain `cuda` and `auto` name none.
    fn card(self) -> Option<i32> {
        match self {
            Self::Cuda(card) | Self::Directml(card) => card,
            _ => None,
        }
    }

    /// A named provider: it runs or the load fails, never a silent CPU session.
    pub(super) fn is_explicit(self) -> bool {
        !matches!(self, Self::Cpu | Self::Auto)
    }
}

/// Digits without a sign or a leading zero, so one card has one name.
fn card_number(text: &str) -> Option<i32> {
    let number: i32 = text.parse().ok()?;
    (number >= 0 && number.to_string() == text).then_some(number)
}

/// The short label a session reports: `cpu` without a registered provider.
pub(super) fn provider_label(provider: Option<&str>) -> &'static str {
    match provider {
        None => "cpu",
        Some("CUDAExecutionProvider") => "cuda",
        Some("MIGraphX") => "migraphx",
        Some("DmlExecutionProvider") => "directml",
        Some("XnnpackExecutionProvider") => "xnnpack",
        Some("DnnlExecutionProvider") => "dnnl",
        Some("SpacemiTExecutionProvider") => "spacemit",
        Some("QNNExecutionProvider") => "qnn",
        Some(_) => "other",
    }
}

fn register_provider(
    builder: &mut SessionBuilder,
    provider: &dyn crate::ort_ext::Provider,
    card: Option<i32>,
    model: Option<&std::path::Path>,
) -> Result<()> {
    require_available(provider)?;
    if provider.name() == "CUDAExecutionProvider" {
        super::cuda_probe::require_kernel(provider, card.unwrap_or(0))?;
    }
    // Registering AMD's module already asks HIP for its devices, so the probe goes first.
    #[cfg(target_os = "linux")]
    if provider.name() == crate::ort_plugin::MIGRAPHX.name {
        super::hip_probe::require_answer(provider.name())?;
    }
    // A listed provider whose library cannot load (the image's DNNL without libdnnl.so.3) is unavailable too.
    let registered = match model {
        Some(model) => provider.register_for(builder, model),
        None => provider.register(builder),
    };
    registered.map_err(|err| ProviderUnavailable {
        provider: provider.name(),
        reason: format!("failed to register: {err}"),
    })?;
    info!("ORT {} registered", provider.name());
    Ok(())
}

/// A plugin registered as a detector session gets it, on a builder no session uses: GenAI then appends it by name.
#[cfg(any(target_os = "linux", windows))]
pub(crate) fn register_plugin(plugin: &'static crate::ort_plugin::PluginLibrary) -> Result<()> {
    let mut unused = Session::builder(crate::ort_runtime::environment()?)
        .with_ort_context("Failed to create ORT SessionBuilder")?;
    register_provider(
        &mut unused,
        &crate::ort_plugin::PluginEp::first(plugin),
        None,
        None,
    )
}

fn require_available(provider: &dyn crate::ort_ext::Provider) -> Result<()> {
    // GetAvailableProviders never lists a plugin: its module on disk makes it available.
    #[cfg(any(target_os = "linux", windows))]
    if let Some(plugin) = crate::ort_plugin::named(provider.name()) {
        return crate::ort_plugin::module(plugin).map(drop);
    }
    require_provider_available(
        provider.name(),
        provider.is_available().map_err(|err| anyhow!("{err}")),
    )
}

fn require_provider_available(name: &'static str, available: Result<bool>) -> Result<()> {
    if !available? {
        return Err(ProviderUnavailable {
            provider: name,
            reason: "is absent from the loaded ONNX Runtime".into(),
        }
        .into());
    }
    Ok(())
}

#[cfg(any(windows, test))]
fn parse_directml_device_id(value: Option<&str>) -> Result<Option<i32>> {
    let Some(value) = value else { return Ok(None) };
    let id = value
        .trim()
        .parse::<i32>()
        .map_err(|_| anyhow!("KATAGLYPHIS_DIRECTML_DEVICE_ID must be a non-negative integer"))?;
    if id < 0 {
        return Err(anyhow!(
            "KATAGLYPHIS_DIRECTML_DEVICE_ID must be a non-negative integer"
        ));
    }
    Ok(Some(id))
}

/// `KATAGLYPHIS_DIRECTML_DEVICE_ID`, the card plain `directml` takes.
#[cfg(windows)]
pub(super) fn directml_device_id() -> Result<Option<i32>> {
    match std::env::var("KATAGLYPHIS_DIRECTML_DEVICE_ID") {
        Ok(value) => parse_directml_device_id(Some(&value)),
        Err(std::env::VarError::NotPresent) => Ok(None),
        Err(std::env::VarError::NotUnicode(_)) => {
            Err(anyhow!("KATAGLYPHIS_DIRECTML_DEVICE_ID must be Unicode"))
        }
    }
}

fn providers_for_device(device: Device) -> Result<Vec<Box<dyn crate::ort_ext::Provider>>> {
    use crate::ort_ext::Builtin;

    if matches!(device, Device::Directml(_)) && !cfg!(windows) {
        return Err(anyhow!("DirectML is available only on Windows"));
    }
    if device == Device::Migraphx && !cfg!(target_os = "linux") {
        return Err(anyhow!("MIGraphX is available only on Linux"));
    }
    if device == Device::Spacemit && !cfg!(target_os = "linux") {
        return Err(anyhow!("SpacemiT's AI cores are available only on Linux"));
    }
    if device == Device::Qnn && !HAS_QNN {
        return Err(anyhow!("a Snapdragon's NPU is available only on arm64"));
    }
    // The chain ONNX Runtime builds oneDNN on x86_64 only.
    if device == Device::Dnnl && !cfg!(target_arch = "x86_64") {
        return Err(ProviderUnavailable {
            provider: "DnnlExecutionProvider",
            reason: "is built only into the x86_64 chain ONNX Runtime".into(),
        }
        .into());
    }
    let mut providers: Vec<Box<dyn crate::ort_ext::Provider>> = Vec::new();
    if device == Device::Auto {
        for named in auto_devices(cfg!(windows)) {
            providers.extend(providers_for_device(*named)?);
        }
        return Ok(providers);
    }
    #[cfg(any(target_os = "linux", windows))]
    if let Device::Cuda(card) = device {
        let card = usize::try_from(card.unwrap_or(0))?;
        providers.push(Box::new(crate::ort_plugin::PluginEp::on(
            &crate::ort_plugin::CUDA,
            card,
        )));
    }
    #[cfg(target_os = "linux")]
    if device == Device::Migraphx {
        providers.push(Box::new(crate::ort_plugin::PluginEp::first(
            &crate::ort_plugin::MIGRAPHX,
        )));
    }
    #[cfg(target_os = "linux")]
    if device == Device::Spacemit {
        providers.push(Box::new(crate::ort_plugin::PluginEp::first(
            &crate::ort_plugin::SPACEMIT,
        )));
    }
    #[cfg(any(target_os = "linux", windows))]
    if device == Device::Qnn {
        providers.push(Box::new(crate::ort_plugin::PluginEp::first(
            &crate::ort_plugin::QNN,
        )));
    }
    if device == Device::Xnnpack {
        providers.push(Box::new(Builtin(ort::ep::XNNPACK::default())));
    }
    if device == Device::Dnnl {
        providers.push(Box::new(Builtin(ort::ep::OneDNN::default())));
    }
    #[cfg(windows)]
    if let Device::Directml(card) = device {
        let card = match card {
            Some(card) => Some(card),
            None => directml_device_id()?,
        };
        let mut provider = ort::ep::DirectML::default();
        if let Some(id) = card {
            provider = provider.with_device_id(id);
        }
        providers.push(Box::new(Builtin(provider)));
    }

    Ok(providers)
}

fn try_device<T>(
    device: Device,
    mut attempt: impl FnMut(Option<&dyn crate::ort_ext::Provider>) -> Result<T>,
) -> Result<T> {
    match providers_for_device(device)?.first() {
        Some(provider) => attempt(Some(provider.as_ref())),
        None => attempt(None),
    }
}

/// The session of `auto`: the fastest device here, timed once and then kept; on Android the first that loads.
fn load_fastest(path: &std::path::Path) -> Result<(Session, &'static str)> {
    static MEASURING: std::sync::Mutex<()> = std::sync::Mutex::new(());
    // Two loads at once would slow each other's runs.
    let _alone = MEASURING
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let providers = providers_for_device(Device::Auto)?;
    let names: Vec<_> = providers
        .iter()
        .map(|provider| provider_label(Some(provider.name())))
        .chain([provider_label(None)])
        .collect();
    let load =
        |index: usize| create_session(path, providers.get(index).map(|p| p.as_ref()), None, None);
    // Android has no graphics card to choose, and an emulator needs minutes for the runs.
    let (session, index) = if cfg!(target_os = "android") {
        super::fastest::first_that_loads(&names, load)?
    } else {
        let kept = super::fastest::Kept {
            file: auto_device_file(),
            key: auto_key(path, &names),
        };
        super::fastest::fastest(&names, &kept, load, time_session)?
    };
    Ok((session, names[index]))
}

/// In the user's cache directory.
fn auto_device_file() -> Option<std::path::PathBuf> {
    config::user_cache_dir().map(|cache| cache.join("kataglyphis").join("auto-device"))
}

/// What the timed answer depends on, in one line.
fn auto_key(path: &std::path::Path, names: &[&str]) -> String {
    let size = std::fs::metadata(path).map_or(0, |file| file.len());
    let cards: Vec<_> = names.iter().flat_map(|name| entries_of(name)).collect();
    format!(
        "{} {} {size} {cards:?} {} threads {}",
        env!("CARGO_PKG_VERSION"),
        // Not its folder: an AppImage mounts itself under a new name at every start.
        super::model_file_name(&path.to_string_lossy()),
        config::ort_intra_threads(),
        ort::info(),
    )
    .replace(['\n', '\r'], " ")
}

fn time_session(session: &mut Session) -> Result<std::time::Duration> {
    let (width, height) = extract_ort_input_dims(session).unwrap_or(DEFAULT_INPUT_DIMS);
    let (width, height) = (width as usize, height as usize);
    let empty = vec![0.0_f32; 3 * width * height];
    super::fastest::median_run(|| {
        let input = ort::value::TensorRef::from_array_view(([1, 3, height, width], &*empty))
            .with_ort_context("Failed to create ORT input tensor")?;
        session
            .run(ort::inputs![input])
            .map(drop)
            .with_ort_context("Failed to run ONNX model (ort)")
    })
}

fn with_provider(
    mut builder: SessionBuilder,
    provider: &dyn crate::ort_ext::Provider,
    card: Option<i32>,
    model: Option<&std::path::Path>,
) -> Result<SessionBuilder> {
    if provider.name() == "DmlExecutionProvider" {
        builder = builder
            .with_memory_pattern(false)
            .with_ort_context("Failed to disable ORT memory patterns for DirectML")?;
    }
    register_provider(&mut builder, provider, card, model)?;
    Ok(builder)
}

/// Each device of this host on a one-kernel session, no model: it loads when it registers and computes `Relu(-1)`.
pub(super) fn probe() -> Vec<DeviceProbe> {
    probe_entries(NAMED.iter().flat_map(|name| entries_of(name)), probe_one)
}

fn probe_entries(
    entries: impl IntoIterator<Item = Entry>,
    loads: impl Fn(Device) -> Result<()>,
) -> Vec<DeviceProbe> {
    entries
        .into_iter()
        .filter_map(|(name, adapter)| {
            let device = Device::parse(&name).ok()?;
            Some(DeviceProbe {
                name,
                kind: device.kind(),
                adapter,
                error: loads(device).err().map(|e| format!("{e:#}")),
            })
        })
        .collect()
}

fn probe_one(device: Device) -> Result<()> {
    crate::ort_runtime::ensure_ort_loaded()?;
    let providers = providers_for_device(device)?;
    let ran = super::cuda_probe::run_one_kernel(|builder| match providers.first() {
        Some(provider) => with_provider(builder, provider.as_ref(), device.card(), None)
            .map_err(|e| format!("{e:#}")),
        None => Ok(builder),
    });
    one_kernel_verdict(ran)
}

fn one_kernel_verdict(ran: Result<f32, String>) -> Result<()> {
    match ran {
        Ok(value) if value.abs() <= f32::EPSILON => Ok(()),
        Ok(value) => Err(anyhow!("computed Relu(-1) = {value}, not 0")),
        Err(reason) => Err(anyhow!(reason)),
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

/// Which file a session reads, for a provider that keeps a compiled model.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Source<'a> {
    /// The model itself.
    Model,
    /// The model, and what the provider makes of it goes to this file.
    ModelInto(&'a std::path::Path),
    /// What an earlier load wrote.
    Compiled(&'a std::path::Path),
}

/// Loads the compiled model in `kept`, or compiles it anew when there is none or it does not load.
fn kept_or_compiled<T>(
    kept: &std::path::Path,
    mut load: impl FnMut(Source) -> Result<T>,
) -> Result<T> {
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

fn create_session(
    path: &std::path::Path,
    provider: Option<&dyn crate::ort_ext::Provider>,
    card: Option<i32>,
    profile: Option<&std::path::Path>,
) -> Result<Session> {
    let open = |source: Source| open_session(path, source, provider, card, profile);
    match provider.and_then(|provider| provider.compiled_model(path)) {
        Some(kept) => kept_or_compiled(&kept, open),
        None => open(Source::Model),
    }
}

fn open_session(
    path: &std::path::Path,
    source: Source,
    provider: Option<&dyn crate::ort_ext::Provider>,
    card: Option<i32>,
    profile: Option<&std::path::Path>,
) -> Result<Session> {
    // A new builder for each provider: a failed append leaves its options behind, and AMD's plugin refuses another provider's.
    let mut builder = Session::builder(crate::ort_runtime::environment()?)
        .with_ort_context("Failed to create ORT SessionBuilder")?;
    if let Some(prefix) = profile {
        builder = builder
            .with_profiling(prefix)
            .with_ort_context("Failed to enable ORT profiling")?;
    }
    if let Some(provider) = provider {
        builder = with_provider(builder, provider, card, Some(path))?;
    }
    let (spin, threads) = intra_op_pool(
        provider.map(|provider| provider.name()),
        config::ort_spin_enabled(),
        config::ort_intra_threads(),
    );
    builder = builder
        .with_intra_op_spinning(spin)
        .with_ort_context("Failed to set ORT intra-op spinning")?;
    if threads > 0 {
        builder = builder
            .with_intra_threads(threads)
            .with_ort_context("Failed to set ORT intra-op threads")?;
    }
    if let Source::ModelInto(file) = source {
        for (key, value) in [
            ("ep.context_enable", "1"),
            ("ep.context_embed_mode", "1"),
            ("ep.context_file_path", &file.to_string_lossy()),
        ] {
            builder = builder
                .with_config_entry(key, value)
                .with_ort_context("Failed to ask ONNX Runtime for the compiled model")?;
        }
    }
    builder
        .commit_from_file(match source {
            Source::Compiled(file) => file,
            Source::Model | Source::ModelInto(_) => path,
        })
        .with_ort_context("Failed to load ONNX model (ort)")
}

pub(super) struct OrtLoad {
    pub(super) session: Session,
    pub(super) input_dims: (u32, u32),
    /// [`provider_label`] of the provider the session runs on.
    pub(super) provider: &'static str,
}

pub(super) fn load_ort_session(
    model_path: &str,
    profile: Option<&std::path::Path>,
    device: Device,
) -> Result<OrtLoad> {
    let canonical_path = validate_model_path(model_path)?;
    crate::ort_runtime::ensure_ort_loaded()?;

    info!("ORT device request: {device:?}");
    let on = |device: Device| {
        try_device(device, |provider| {
            let session = create_session(&canonical_path, provider, device.card(), profile)?;
            Ok((session, provider_label(provider.map(|p| p.name()))))
        })
    };
    let (session, provider) = match (device, profile) {
        (Device::Auto, None) => load_fastest(&canonical_path)?,
        // A profile covers the session's whole life, so the timed one cannot be the profiled one.
        (Device::Auto, Some(_)) => {
            let (timed, name) = load_fastest(&canonical_path)?;
            drop(timed);
            on(Device::parse(name)?)?
        }
        _ => on(device)?,
    };
    info!(
        "ORT session created on {provider} from model file: {}",
        canonical_path.display()
    );

    let input_dims = extract_ort_input_dims(&session).unwrap_or_else(|| {
        log::warn!(
            "the model names no fixed input size; {}x{} assumed",
            DEFAULT_INPUT_DIMS.0,
            DEFAULT_INPUT_DIMS.1
        );
        DEFAULT_INPUT_DIMS
    });

    Ok(OrtLoad {
        session,
        input_dims,
        provider,
    })
}

/// The model's fixed input size as (width, height), or `None` when its first input names none.
fn extract_ort_input_dims(session: &Session) -> Option<(u32, u32)> {
    let shape = session.inputs().first()?.dtype().tensor_shape()?;
    dims_from_nchw(shape)
}

/// Width and height of a fixed NCHW shape; a dynamic (-1) or missing side is `None`.
fn dims_from_nchw(shape: &[i64]) -> Option<(u32, u32)> {
    let [_, _, h, w] = shape else {
        return None;
    };
    let (h, w) = (u32::try_from(*h).ok()?, u32::try_from(*w).ok()?);
    (h > 0 && w > 0).then_some((w, h))
}

#[cfg(test)]
mod dims_tests {
    use super::dims_from_nchw;

    #[test]
    fn a_fixed_nchw_shape_gives_its_size_and_a_dynamic_or_odd_one_none() {
        assert_eq!(dims_from_nchw(&[1, 3, 480, 640]), Some((640, 480)));
        // None makes the load log say that 640x640 was assumed.
        assert_eq!(dims_from_nchw(&[1, 3, -1, -1]), None);
        assert_eq!(dims_from_nchw(&[1, 3, 0, 640]), None);
        assert_eq!(dims_from_nchw(&[3, 640, 640]), None);
    }
}

#[cfg(test)]
mod device_tests {
    use super::{
        auto_devices, intra_op_pool, kept_or_compiled, one_kernel_verdict,
        parse_directml_device_id, probe, probe_entries, provider_label, providers_for_device,
        require_provider_available, try_device, Device, Source, HAS_QNN, NAMED,
    };
    use crate::person_detection::DeviceKind;
    use crate::provider::ProviderUnavailable;

    #[test]
    fn auto_is_directml_on_windows_after_an_npu_and_cuda_then_migraphx_elsewhere() {
        if HAS_QNN {
            assert_eq!(auto_devices(true), [Device::Qnn, Device::Directml(None)]);
        } else if !cfg!(target_os = "android") {
            assert_eq!(auto_devices(true), [Device::Directml(None)]);
        }
        if cfg!(target_os = "android") {
            assert_eq!(auto_devices(false), [Device::Xnnpack]);
        } else {
            assert_eq!(auto_devices(false), [Device::Cuda(None), Device::Migraphx]);
        }
        let names: Vec<_> = providers_for_device(Device::Auto)
            .unwrap()
            .iter()
            .map(|p| p.name())
            .collect();
        let expected: &[&str] = if cfg!(windows) && HAS_QNN {
            &["QNNExecutionProvider", "DmlExecutionProvider"]
        } else if cfg!(windows) {
            &["DmlExecutionProvider"]
        } else {
            &["CUDAExecutionProvider", "MIGraphX"]
        };
        assert_eq!(names, expected);
    }

    #[test]
    fn the_probe_passes_only_a_kernel_that_computed_zero() {
        assert!(one_kernel_verdict(Ok(0.0)).is_ok());
        let wrong = one_kernel_verdict(Ok(-1.0)).unwrap_err().to_string();
        assert!(wrong.contains("Relu(-1) = -1"), "{wrong}");
        let failed = one_kernel_verdict(Err("no kernel image".into())).unwrap_err();
        assert_eq!(failed.to_string(), "no kernel image");
    }

    #[test]
    fn the_probe_tries_every_named_device_and_the_cpu_loads() {
        let probes = probe();
        // A host with a second card has more entries; the plain names are always there, in their order.
        let plain = probes.iter().map(|p| p.name.as_str());
        let plain: Vec<_> = plain.filter(|name| !name.contains(':')).collect();
        assert_eq!(plain, NAMED);
        assert_eq!(NAMED[0], "cpu");
        for name in NAMED.iter().filter(|&&n| n != "cpu") {
            assert!(Device::parse(name).unwrap().is_explicit(), "{name}");
        }
        match crate::ort_runtime::ensure_ort_loaded() {
            Ok(_) => assert_eq!(probes[0].error, None),
            // Without the chain ORT nothing loads, the CPU neither.
            Err(_) => assert!(probes.iter().all(|p| p.error.is_some())),
        }
    }

    #[test]
    fn the_probe_refuses_a_device_this_onnx_runtime_cannot_register() {
        let probes = probe();
        for probe in &probes {
            let refused_before_a_session =
                providers_for_device(Device::parse(&probe.name).unwrap())
                    .map(|providers| {
                        providers
                            .first()
                            .is_some_and(|p| super::require_available(p.as_ref()).is_err())
                    })
                    .unwrap_or(true);
            if refused_before_a_session {
                assert!(
                    probe.error.as_ref().is_some_and(|e| !e.is_empty()),
                    "{probe:?}"
                );
            }
        }
    }

    #[test]
    fn a_probe_names_the_kind_the_card_and_each_device_s_own_reason() {
        let entries = [
            ("cpu".to_owned(), None),
            ("cuda".to_owned(), Some("RTX 2080".to_owned())),
            ("cuda:1".to_owned(), Some("RTX 5090".to_owned())),
        ];
        let probes = probe_entries(entries, |device| match device {
            Device::Cuda(None) => Err(anyhow::anyhow!("no kernel for this card")),
            _ => Ok(()),
        });
        let said: Vec<_> = probes
            .iter()
            .map(|p| {
                (
                    p.name.as_str(),
                    p.kind,
                    p.adapter.as_deref(),
                    p.error.as_deref(),
                )
            })
            .collect();
        assert_eq!(
            said,
            [
                ("cpu", DeviceKind::Cpu, None, None),
                (
                    "cuda",
                    DeviceKind::Gpu,
                    Some("RTX 2080"),
                    Some("no kernel for this card")
                ),
                ("cuda:1", DeviceKind::Gpu, Some("RTX 5090"), None),
            ]
        );
        for name in NAMED {
            let cpu = ["cpu", "xnnpack", "dnnl"].contains(name);
            let expected = if cpu {
                DeviceKind::Cpu
            } else if ["qnn", "spacemit"].contains(name) {
                DeviceKind::Npu
            } else {
                DeviceKind::Gpu
            };
            assert_eq!(Device::parse(name).unwrap().kind(), expected, "{name}");
        }
    }

    #[test]
    fn a_number_names_a_card_of_cuda_and_directml_only() {
        assert_eq!(Device::parse("cuda").unwrap(), Device::Cuda(None));
        assert_eq!(Device::parse(" CUDA:1 ").unwrap(), Device::Cuda(Some(1)));
        assert_eq!(Device::parse("directml:1").is_ok(), cfg!(windows));
        assert!(Device::parse("cuda:0").unwrap().is_explicit());
        let named = providers_for_device(Device::Cuda(Some(1))).unwrap();
        assert_eq!(named[0].name(), "CUDAExecutionProvider");
        for bad in [
            "cuda:",
            "cuda:x",
            "cuda:-1",
            "cuda:+1",
            "cuda:01",
            "cuda:1:2",
            "cpu:0",
            "auto:1",
            "migraphx:1",
            "xnnpack:0",
            "dnnl:0",
        ] {
            let error = Device::parse(bad).unwrap_err().to_string();
            assert!(
                error.contains("Unsupported") && error.contains(bad),
                "{error}"
            );
        }
    }

    #[test]
    fn a_package_takes_its_own_device_the_cpu_and_auto() {
        for free in ["cpu", "auto", "cuda", "cuda:1", "dnnl"] {
            assert!(Device::in_package(free, None).is_ok(), "{free}");
        }
        for (taken, device) in [
            ("cuda", Device::Cuda(None)),
            (" CUDA:1 ", Device::Cuda(Some(1))),
            ("cpu", Device::Cpu),
            ("auto", Device::Auto),
        ] {
            assert_eq!(Device::in_package(taken, Some("cuda")).unwrap(), device);
        }
        #[cfg(windows)]
        assert_eq!(
            Device::in_package("DirectML:0", Some("directml")).unwrap(),
            Device::Directml(Some(0))
        );
        #[cfg(target_os = "linux")]
        assert_eq!(
            Device::in_package("MiGraphX", Some("migraphx")).unwrap(),
            Device::Migraphx
        );
        // OmniAccelerANT's Windows build may fix the CPU too.
        assert_eq!(
            Device::in_package("auto", Some("cpu")).unwrap(),
            Device::Auto
        );
        for (foreign, package, takes) in [
            ("xnnpack", "cuda", "cuda, cpu and auto"),
            ("dnnl", "cuda", "cuda, cpu and auto"),
            ("cuda:1", "cpu", "cpu and auto"),
            // No device at all, a card's wrong form and an empty value get the same help.
            ("gpu", "cuda", "cuda, cpu and auto"),
            ("cuda:01", "cuda", "cuda, cpu and auto"),
            ("", "cuda", "cuda, cpu and auto"),
        ] {
            let error = Device::in_package(foreign, Some(package)).unwrap_err();
            assert_eq!(
                error.to_string(),
                format!(
                    "KATAGLYPHIS_ORT_DEVICE='{foreign}' is not in this package; it takes {takes}"
                )
            );
        }
        for (value, package, starts) in [
            ("hailo", None, true),
            ("hailo", Some("cuda"), false),
            ("dnnl", Some("cuda"), false),
            ("cuda", Some("cuda"), true),
        ] {
            let checked = Device::check_at_start(value, package);
            assert_eq!(checked.is_ok(), starts, "{value} in {package:?}");
        }
        // A build with a wrong package value must not run on another device without a word, nor blame the user's setting.
        for value in ["cpu", "cdua"] {
            let wrong = Device::in_package(value, Some("cdua")).unwrap_err();
            assert_eq!(
                wrong.to_string(),
                "this package was built for 'cdua', which is no device on this platform"
            );
        }
    }

    #[test]
    fn unavailable_provider_or_availability_error_is_rejected() {
        assert!(require_provider_available("test", Ok(true)).is_ok());
        let absent = require_provider_available("test", Ok(false)).unwrap_err();
        assert!(absent.to_string().contains("absent"));
        assert_eq!(
            absent
                .downcast_ref::<ProviderUnavailable>()
                .unwrap()
                .provider,
            "test"
        );
        assert!(
            require_provider_available("test", Err(anyhow::anyhow!("availability failed")))
                .unwrap_err()
                .to_string()
                .contains("availability failed")
        );
    }

    #[test]
    fn selects_cpu_or_explicit_gpu_without_silent_fallback() {
        assert_eq!(Device::parse("cpu").unwrap(), Device::Cpu);
        assert_eq!(Device::parse("auto").unwrap(), Device::Auto);
        assert!(!Device::Cpu.is_explicit());
        assert!(providers_for_device(Device::Cpu).unwrap().is_empty());
        assert_eq!(
            providers_for_device(Device::Cuda(None)).unwrap()[0].name(),
            "CUDAExecutionProvider"
        );
        if cfg!(target_os = "linux") {
            assert_eq!(
                providers_for_device(Device::Migraphx).unwrap()[0].name(),
                "MIGraphX"
            );
        }
        if cfg!(windows) {
            assert_eq!(
                providers_for_device(Device::Directml(None)).unwrap()[0].name(),
                "DmlExecutionProvider"
            );
        } else {
            assert!(providers_for_device(Device::Directml(None)).is_err());
        }
        assert!(!Device::Auto.is_explicit());
        assert!(Device::parse("cuda").unwrap().is_explicit());
        assert!(Device::parse("unknown").is_err());
        assert_eq!(Device::parse("migraphx").is_ok(), cfg!(target_os = "linux"));
        assert_eq!(Device::parse("directml").is_ok(), cfg!(windows));
    }

    #[test]
    fn spacemit_is_an_npu_a_person_must_name() {
        let on_riscv64_linux = cfg!(all(target_os = "linux", target_arch = "riscv64"));
        assert_eq!(Device::parse("spacemit").is_ok(), on_riscv64_linux);
        assert_eq!(NAMED.contains(&"spacemit"), on_riscv64_linux);
        assert!(Device::parse("spacemit:1").is_err());
        assert_eq!(Device::Spacemit.kind(), DeviceKind::Npu);
        assert!(Device::Spacemit.is_explicit());
        for windows in [false, true] {
            assert!(!auto_devices(windows).contains(&Device::Spacemit));
        }
        let provider = providers_for_device(Device::Spacemit).map(|providers| providers[0].name());
        assert_eq!(provider.is_ok(), cfg!(target_os = "linux"));
        assert_eq!(
            provider.unwrap_or("SpacemiTExecutionProvider"),
            "SpacemiTExecutionProvider"
        );
    }

    #[test]
    fn qnn_is_an_npu_of_arm64_alone_and_never_the_cpu() {
        assert_eq!(Device::parse("qnn").is_ok(), HAS_QNN);
        assert_eq!(NAMED.contains(&"qnn"), HAS_QNN);
        assert!(Device::parse("qnn:1").is_err());
        assert_eq!(Device::Qnn.kind(), DeviceKind::Npu);
        assert!(Device::Qnn.is_explicit());
        assert!(!auto_devices(false).contains(&Device::Qnn));
        assert_eq!(provider_label(Some("QNNExecutionProvider")), "qnn");
        let provider = providers_for_device(Device::Qnn).map(|providers| providers[0].name());
        assert_eq!(provider.is_ok(), HAS_QNN);
        assert_eq!(
            provider.unwrap_or("QNNExecutionProvider"),
            "QNNExecutionProvider"
        );
    }

    #[test]
    fn a_compiled_model_is_kept_whole_and_made_anew_when_it_does_not_load() {
        let folder = std::env::temp_dir().join(format!("kataglyphis-kept-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let kept = folder.join("model.onnx");
        let files = || std::fs::read_dir(&folder).unwrap().count();
        // Reads what it finds, and says "compiled" when it had to write it.
        let load = |source: Source| match source {
            Source::Compiled(file) => match std::fs::read_to_string(file)?.as_str() {
                "good" => Ok("kept"),
                other => anyhow::bail!("{other} does not load"),
            },
            Source::ModelInto(file) => {
                assert_ne!(file, kept, "half a file must not have the name");
                std::fs::write(file, "good")?;
                Ok("compiled")
            }
            Source::Model => unreachable!(),
        };
        assert_eq!(kept_or_compiled(&kept, load).unwrap(), "compiled");
        assert_eq!(kept_or_compiled(&kept, load).unwrap(), "kept");
        std::fs::write(&kept, "damaged").unwrap();
        assert_eq!(kept_or_compiled(&kept, load).unwrap(), "compiled");
        assert_eq!(std::fs::read_to_string(&kept).unwrap(), "good");
        std::fs::remove_file(&kept).unwrap();
        let failed: anyhow::Result<()> = kept_or_compiled(&kept, |source| {
            if let Source::ModelInto(file) = source {
                std::fs::write(file, "half")?;
            }
            anyhow::bail!("no NPU")
        });
        assert_eq!(failed.unwrap_err().to_string(), "no NPU");
        assert_eq!(files(), 0, "a failed load leaves nothing behind");
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn spacemits_workers_replace_ort_s_own_pool() {
        assert_eq!(
            intra_op_pool(Some("SpacemiTExecutionProvider"), true, 7),
            (false, 1)
        );
        assert_eq!(
            intra_op_pool(Some("CUDAExecutionProvider"), true, 7),
            (true, 7)
        );
        assert_eq!(intra_op_pool(None, false, 3), (false, 3));
    }

    #[test]
    fn a_card_without_a_kernel_stops_a_named_cuda() {
        let attempt_without_a_gpu = |attempts: &mut Vec<Option<&'static str>>,
                                     p: Option<&dyn crate::ort_ext::Provider>|
         -> anyhow::Result<()> {
            attempts.push(p.map(|p| p.name()));
            match p {
                Some(p) => Err(ProviderUnavailable {
                    provider: p.name(),
                    reason: "has no kernel".into(),
                }
                .into()),
                None => Ok(()),
            }
        };
        let mut attempts = Vec::new();
        let named = try_device(Device::Cuda(None), |p| {
            attempt_without_a_gpu(&mut attempts, p)
        });
        assert!(named.unwrap_err().to_string().contains("has no kernel"));
        assert_eq!(attempts, [Some("CUDAExecutionProvider")]);
    }

    #[test]
    fn cpu_accelerators_are_explicit_and_never_fall_back() {
        for (name, device, provider) in [
            ("xnnpack", Device::Xnnpack, "XnnpackExecutionProvider"),
            ("dnnl", Device::Dnnl, "DnnlExecutionProvider"),
        ] {
            assert_eq!(Device::parse(name).unwrap(), device);
            assert!(device.is_explicit());
            let mut attempts = Vec::new();
            let result: anyhow::Result<()> = try_device(device, |p| {
                attempts.push(p.map(|p| p.name()));
                Err(anyhow::anyhow!("session initialization failed"))
            });
            assert!(result.is_err());
            match providers_for_device(device) {
                Ok(providers) => {
                    assert_eq!(providers.len(), 1);
                    assert_eq!(providers[0].name(), provider);
                    assert_eq!(attempts, [Some(provider)], "no CPU retry for {name}");
                }
                Err(error) => {
                    assert_eq!(name, "dnnl");
                    assert_ne!(std::env::consts::ARCH, "x86_64", "{error:#}");
                    assert_eq!(
                        error
                            .downcast_ref::<ProviderUnavailable>()
                            .unwrap()
                            .provider,
                        provider
                    );
                    assert!(attempts.is_empty());
                }
            }
        }
        assert!(Device::Cuda(None).is_explicit() && !Device::Auto.is_explicit());
    }

    #[test]
    fn sessions_name_their_provider_and_plain_sessions_are_cpu() {
        assert_eq!(provider_label(None), "cpu");
        assert_eq!(provider_label(Some("XnnpackExecutionProvider")), "xnnpack");
        assert_eq!(provider_label(Some("DnnlExecutionProvider")), "dnnl");
        assert_eq!(provider_label(Some("CUDAExecutionProvider")), "cuda");
        assert_eq!(provider_label(Some("MIGraphX")), "migraphx");
        assert_eq!(provider_label(Some("MIGraphXExecutionProvider")), "other");
        assert_eq!(provider_label(Some("DmlExecutionProvider")), "directml");
        assert_eq!(
            provider_label(Some("SpacemiTExecutionProvider")),
            "spacemit"
        );
        assert_eq!(provider_label(Some("TensorrtExecutionProvider")), "other");
    }

    #[test]
    fn directml_device_id_is_optional_and_strict() {
        assert_eq!(parse_directml_device_id(None).unwrap(), None);
        assert_eq!(parse_directml_device_id(Some("0")).unwrap(), Some(0));
        assert_eq!(parse_directml_device_id(Some(" 2 ")).unwrap(), Some(2));
        for invalid in ["", "-1", "x", "2147483648"] {
            assert!(
                parse_directml_device_id(Some(invalid)).is_err(),
                "{invalid}"
            );
        }
    }

    #[test]
    fn advertised_gpu_devices_match_the_platform_provider_implementation() {
        let manifest = include_str!("../../Cargo.toml");
        let entry = manifest
            .lines()
            .skip_while(|line| line.trim() != "[package.metadata.kataglyphis]")
            .skip(1)
            .take_while(|line| !line.trim().starts_with('['))
            .find_map(|line| line.trim().strip_prefix("ort-devices = "))
            .expect("missing GPU device capability marker");
        let devices: Vec<&str> = entry
            .strip_prefix('[')
            .and_then(|value| value.strip_suffix(']'))
            .expect("GPU device marker must be a TOML string array")
            .split(',')
            .map(|value| {
                value
                    .trim()
                    .strip_prefix('"')
                    .and_then(|value| value.strip_suffix('"'))
                    .expect("GPU device marker must contain quoted strings")
            })
            .collect();
        assert_eq!(devices, ["cuda", "migraphx", "directml"]);
        for (name, supported, provider) in [
            ("cuda", true, "CUDAExecutionProvider"),
            ("migraphx", cfg!(target_os = "linux"), "MIGraphX"),
            ("directml", cfg!(windows), "DmlExecutionProvider"),
        ] {
            let parsed = Device::parse(name);
            assert_eq!(parsed.is_ok(), supported, "incorrect support for {name}");
            if let Ok(device) = parsed {
                assert!(device.is_explicit());
                assert_eq!(providers_for_device(device).unwrap()[0].name(), provider);
            }
        }
    }

    #[test]
    fn a_named_gpu_is_tried_once_and_never_becomes_the_cpu() {
        for device in [Device::Cuda(None), Device::Migraphx] {
            if device == Device::Migraphx && !cfg!(target_os = "linux") {
                continue;
            }
            let mut attempts = 0;
            let result: anyhow::Result<()> = try_device(device, |_| {
                attempts += 1;
                Err(anyhow::anyhow!("session initialization failed"))
            });
            assert!(result.is_err());
            assert_eq!(attempts, 1);
        }
    }
}
