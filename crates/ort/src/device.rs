//! The devices a session runs on: their names, the ONNX Runtime provider behind each, and its place in a session's
//! options. A named device runs or fails with [`ProviderUnavailable`], never a silent CPU session.

use anyhow::{anyhow, Result};
use kataglyphis_core::config;
use log::info;
use ort::session::builder::SessionBuilder;

use crate::ort_ext::{OrtResultExt, Provider};
use crate::provider::{DeviceKind, ProviderUnavailable};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Device {
    Cpu,
    Auto,
    /// CUDA's number for the card; `None` is ORT's default, card 0.
    Cuda(Option<i32>),
    /// CUDA's number for the card, as [`Self::Cuda`]'s.
    Tensorrt(Option<i32>),
    /// HIP's number for the card; `None` is card 0.
    Migraphx(Option<i32>),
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

/// NVIDIA builds no TensorRT for riscv64, for Windows on arm64 or for Android.
const HAS_TENSORRT: bool = cfg!(any(
    all(target_os = "linux", not(target_arch = "riscv64")),
    all(windows, not(target_arch = "aarch64"))
));

/// Every name [`Device::parse`] takes on this target but `auto`, `cpu` first.
#[cfg(all(target_os = "linux", target_arch = "aarch64"))]
pub const NAMED: &[&str] = &[
    "cpu", "qnn", "cuda", "tensorrt", "migraphx", "xnnpack", "dnnl",
];
#[cfg(all(
    target_os = "linux",
    not(any(target_arch = "riscv64", target_arch = "aarch64"))
))]
pub const NAMED: &[&str] = &["cpu", "cuda", "tensorrt", "migraphx", "xnnpack", "dnnl"];
#[cfg(all(target_os = "linux", target_arch = "riscv64"))]
pub const NAMED: &[&str] = &["cpu", "spacemit", "cuda", "migraphx", "xnnpack", "dnnl"];
#[cfg(all(windows, target_arch = "aarch64"))]
pub const NAMED: &[&str] = &["cpu", "qnn", "directml", "cuda", "xnnpack", "dnnl"];
#[cfg(all(windows, not(target_arch = "aarch64")))]
pub const NAMED: &[&str] = &["cpu", "cuda", "tensorrt", "directml", "xnnpack", "dnnl"];
/// The image's Android ORT carries XNNPACK alone beside the CPU (hub `build-android.sh`).
#[cfg(target_os = "android")]
pub const NAMED: &[&str] = &["cpu", "xnnpack"];

/// What `auto` times against the CPU: XNNPACK on Android, untimed (TP-W5.3), DirectML on Windows (owner, M2) with a Snapdragon's
/// NPU before it, else CUDA then MIGraphX. Never TensorRT, which builds an engine for the model at every load.
pub fn auto_devices(windows: bool) -> &'static [Device] {
    if cfg!(target_os = "android") {
        &[Device::Xnnpack]
    } else if windows && HAS_QNN {
        &[Device::Qnn, Device::Directml(None)]
    } else if windows {
        &[Device::Directml(None)]
    } else {
        &[Device::Cuda(None), Device::Migraphx(None)]
    }
}

impl Device {
    /// A device's name, with `:N` after it for a card of CUDA's, TensorRT's or DirectML's own.
    pub fn parse(value: &str) -> Result<Self> {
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
            ("tensorrt", card) if HAS_TENSORRT => Ok(Self::Tensorrt(card)),
            ("migraphx", None) if cfg!(target_os = "linux") => Ok(Self::Migraphx(None)),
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
    pub fn requested() -> Result<Self> {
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
    pub fn check_at_start(value: &str, package: Option<&str>) -> Result<()> {
        package.map_or(Ok(()), |_| Self::in_package(value, package).map(drop))
    }

    /// Exhaustive on purpose: a new provider must say what it runs on.
    pub fn kind(self) -> DeviceKind {
        match self {
            Self::Cpu | Self::Auto | Self::Xnnpack | Self::Dnnl => DeviceKind::Cpu,
            Self::Cuda(_) | Self::Tensorrt(_) | Self::Migraphx(_) | Self::Directml(_) => {
                DeviceKind::Gpu
            }
            Self::Spacemit | Self::Qnn => DeviceKind::Npu,
        }
    }

    /// The card it names, for the checks that run before its provider registers; a plain name and `auto` name none.
    pub fn card(self) -> Option<i32> {
        match self {
            Self::Cuda(card)
            | Self::Tensorrt(card)
            | Self::Migraphx(card)
            | Self::Directml(card) => card,
            _ => None,
        }
    }

    /// A named provider: it runs or the load fails, never a silent CPU session.
    pub fn is_explicit(self) -> bool {
        !matches!(self, Self::Cpu | Self::Auto)
    }
}

/// Digits without a sign or a leading zero, so one card has one name.
fn card_number(text: &str) -> Option<i32> {
    let number: i32 = text.parse().ok()?;
    (number >= 0 && number.to_string() == text).then_some(number)
}

/// The short label a session reports: `cpu` without a registered provider.
pub fn provider_label(provider: Option<&str>) -> &'static str {
    match provider {
        None => "cpu",
        Some("CUDAExecutionProvider") => "cuda",
        Some("TensorRTPluginExecutionProvider") => "tensorrt",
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
    provider: &dyn Provider,
    card: Option<i32>,
    model: Option<&std::path::Path>,
) -> Result<()> {
    require_available(provider)?;
    if provider.name() == "CUDAExecutionProvider" {
        crate::cuda_probe::require_kernel(provider, card.unwrap_or(0))?;
    }
    // Registering AMD's module already asks HIP for its devices, so the probe goes first.
    #[cfg(target_os = "linux")]
    if provider.name() == crate::ort_plugin::MIGRAPHX.name {
        crate::hip_probe::require_answer(provider.name(), card.unwrap_or(0))?;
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
pub fn register_plugin(plugin: &'static crate::ort_plugin::PluginLibrary) -> Result<()> {
    let mut unused = crate::ort_runtime::session_builder()?;
    register_provider(
        &mut unused,
        &crate::ort_plugin::PluginEp::first(plugin),
        None,
        None,
    )
}

pub fn require_available(provider: &dyn Provider) -> Result<()> {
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
pub fn directml_device_id() -> Result<Option<i32>> {
    match std::env::var("KATAGLYPHIS_DIRECTML_DEVICE_ID") {
        Ok(value) => parse_directml_device_id(Some(&value)),
        Err(std::env::VarError::NotPresent) => Ok(None),
        Err(std::env::VarError::NotUnicode(_)) => {
            Err(anyhow!("KATAGLYPHIS_DIRECTML_DEVICE_ID must be Unicode"))
        }
    }
}

/// The provider of a device that this target can never have, and why.
fn never_here(device: Device) -> Option<(&'static str, &'static str)> {
    match device {
        Device::Directml(_) if !cfg!(windows) => {
            Some(("DmlExecutionProvider", "is available only on Windows"))
        }
        Device::Tensorrt(_) if !HAS_TENSORRT => Some((
            "TensorRTPluginExecutionProvider",
            "is available only on x64 and on arm64 Linux",
        )),
        Device::Migraphx(_) if !cfg!(target_os = "linux") => {
            Some(("MIGraphX", "is available only on Linux"))
        }
        Device::Spacemit if !cfg!(target_os = "linux") => {
            Some(("SpacemiTExecutionProvider", "is available only on Linux"))
        }
        Device::Qnn if !HAS_QNN => Some(("QNNExecutionProvider", "is available only on arm64")),
        // The chain ONNX Runtime builds oneDNN on x86_64 only.
        Device::Dnnl if !cfg!(target_arch = "x86_64") => Some((
            "DnnlExecutionProvider",
            "is built only into the x86_64 chain ONNX Runtime",
        )),
        _ => None,
    }
}

/// CUDA's or TensorRT's plugin on the card the device names, else on card 0.
#[cfg(any(target_os = "linux", windows))]
fn nvidia_plugin(device: Device) -> Result<Option<crate::ort_plugin::PluginEp>> {
    let (plugin, card) = match device {
        Device::Cuda(card) => (&crate::ort_plugin::CUDA, card),
        Device::Tensorrt(card) => (&crate::ort_plugin::TENSORRT, card),
        _ => return Ok(None),
    };
    let card = usize::try_from(card.unwrap_or(0))?;
    Ok(Some(crate::ort_plugin::PluginEp::on(plugin, card)))
}

/// XNNPACK with a pool of its own, as ONNX Runtime recommends: without the option it computes on one thread.
fn xnnpack(threads: usize) -> ort::ep::XNNPACK {
    let provider = ort::ep::XNNPACK::default();
    match std::num::NonZeroUsize::new(threads) {
        Some(threads) => provider.with_intra_op_num_threads(threads),
        None => provider,
    }
}

/// `device`'s providers, best first and none for the CPU; those that compute on the CPU get `threads`, 0 for their own count.
pub fn providers_for_device(device: Device, threads: usize) -> Result<Vec<Box<dyn Provider>>> {
    use crate::ort_ext::{Builtin, Dnnl};

    if let Some((provider, reason)) = never_here(device) {
        return Err(ProviderUnavailable {
            provider,
            reason: reason.into(),
        }
        .into());
    }
    let mut providers: Vec<Box<dyn Provider>> = Vec::new();
    if device == Device::Auto {
        for named in auto_devices(cfg!(windows)) {
            providers.extend(providers_for_device(*named, threads)?);
        }
        return Ok(providers);
    }
    #[cfg(any(target_os = "linux", windows))]
    if let Some(plugin) = nvidia_plugin(device)? {
        providers.push(Box::new(plugin));
    }
    #[cfg(target_os = "linux")]
    if let Device::Migraphx(card) = device {
        let card = usize::try_from(card.unwrap_or(0))?;
        providers.push(Box::new(crate::ort_plugin::PluginEp::on(
            &crate::ort_plugin::MIGRAPHX,
            card,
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
        providers.push(Box::new(Builtin(xnnpack(threads))));
    }
    if device == Device::Dnnl {
        providers.push(Box::new(Dnnl::with_threads(threads)));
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

/// Calls `attempt` once, with `device`'s provider or with none for the CPU: no second try on another device.
pub fn try_device<T>(
    device: Device,
    threads: usize,
    mut attempt: impl FnMut(Option<&dyn Provider>) -> Result<T>,
) -> Result<T> {
    match providers_for_device(device, threads)?.first() {
        Some(provider) => attempt(Some(provider.as_ref())),
        None => attempt(None),
    }
}

pub fn with_provider(
    mut builder: SessionBuilder,
    provider: &dyn Provider,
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

#[cfg(test)]
mod device_tests {
    use super::*;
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
            assert_eq!(
                auto_devices(false),
                [Device::Cuda(None), Device::Migraphx(None)]
            );
        }
        let names: Vec<_> = providers_for_device(Device::Auto, 0)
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
    fn a_number_names_a_card_of_cuda_tensorrt_and_directml_only() {
        assert_eq!(Device::parse("cuda").unwrap(), Device::Cuda(None));
        assert_eq!(Device::parse(" CUDA:1 ").unwrap(), Device::Cuda(Some(1)));
        assert_eq!(Device::parse("directml:1").is_ok(), cfg!(windows));
        assert!(Device::parse("cuda:0").unwrap().is_explicit());
        let named = providers_for_device(Device::Cuda(Some(1)), 0).unwrap();
        assert_eq!(named[0].name(), "CUDAExecutionProvider");
        for bad in [
            "tensorrt:01",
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
            Device::Migraphx(None)
        );
        // OmniAccelerANT's Windows build may fix the CPU too.
        assert_eq!(
            Device::in_package("auto", Some("cpu")).unwrap(),
            Device::Auto
        );
        for (foreign, package, takes) in [
            ("xnnpack", "cuda", "cuda, cpu and auto"),
            ("dnnl", "cuda", "cuda, cpu and auto"),
            // An NVIDIA package carries CUDA's plugin alone.
            ("tensorrt", "cuda", "cuda, cpu and auto"),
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
        assert!(providers_for_device(Device::Cpu, 0).unwrap().is_empty());
        assert_eq!(
            providers_for_device(Device::Cuda(None), 0).unwrap()[0].name(),
            "CUDAExecutionProvider"
        );
        if cfg!(target_os = "linux") {
            assert_eq!(
                providers_for_device(Device::Migraphx(None), 0).unwrap()[0].name(),
                "MIGraphX"
            );
        }
        if cfg!(windows) {
            assert_eq!(
                providers_for_device(Device::Directml(None), 0).unwrap()[0].name(),
                "DmlExecutionProvider"
            );
        } else {
            assert!(providers_for_device(Device::Directml(None), 0).is_err());
        }
        assert!(!Device::Auto.is_explicit());
        assert!(Device::parse("cuda").unwrap().is_explicit());
        assert!(Device::parse("unknown").is_err());
        assert_eq!(Device::parse("migraphx").is_ok(), cfg!(target_os = "linux"));
        assert_eq!(Device::parse("directml").is_ok(), cfg!(windows));
    }

    #[test]
    fn tensorrt_is_a_gpu_with_cuda_s_numbers_that_a_person_must_name() {
        assert_eq!(Device::parse("tensorrt").is_ok(), HAS_TENSORRT);
        assert_eq!(NAMED.contains(&"tensorrt"), HAS_TENSORRT);
        assert_eq!(Device::parse(" TensorRT:1 ").is_ok(), HAS_TENSORRT);
        assert_eq!(Device::Tensorrt(Some(1)).card(), Some(1));
        assert_eq!(Device::Tensorrt(None).card(), None);
        assert_eq!(Device::Tensorrt(None).kind(), DeviceKind::Gpu);
        assert!(Device::Tensorrt(None).is_explicit());
        for windows in [false, true] {
            assert!(!auto_devices(windows).contains(&Device::Tensorrt(None)));
        }
        let provider =
            providers_for_device(Device::Tensorrt(None), 0).map(|providers| providers[0].name());
        assert_eq!(provider.is_ok(), HAS_TENSORRT);
        assert_eq!(
            provider.unwrap_or("TensorRTPluginExecutionProvider"),
            "TensorRTPluginExecutionProvider"
        );
    }

    #[cfg(any(target_os = "linux", windows))]
    #[test]
    fn nvidia_s_plugins_take_the_card_the_device_names() {
        for (device, plugin, card) in [
            (
                Device::Tensorrt(Some(1)),
                "TensorRTPluginExecutionProvider",
                1,
            ),
            (Device::Tensorrt(None), "TensorRTPluginExecutionProvider", 0),
            (Device::Cuda(Some(1)), "CUDAExecutionProvider", 1),
        ] {
            assert_eq!(
                format!("{:?}", nvidia_plugin(device).unwrap().unwrap()),
                format!("PluginEp {{ plugin: {plugin:?}, device: {card} }}")
            );
        }
        assert!(nvidia_plugin(Device::Cpu).unwrap().is_none());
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
        let provider =
            providers_for_device(Device::Spacemit, 0).map(|providers| providers[0].name());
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
        let provider = providers_for_device(Device::Qnn, 0).map(|providers| providers[0].name());
        assert_eq!(provider.is_ok(), HAS_QNN);
        assert_eq!(
            provider.unwrap_or("QNNExecutionProvider"),
            "QNNExecutionProvider"
        );
    }

    #[test]
    fn a_card_without_a_kernel_stops_a_named_cuda() {
        let attempt_without_a_gpu = |attempts: &mut Vec<Option<&'static str>>,
                                     p: Option<&dyn Provider>|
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
        let named = try_device(Device::Cuda(None), 0, |p| {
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
            let result: anyhow::Result<()> = try_device(device, 0, |p| {
                attempts.push(p.map(|p| p.name()));
                Err(anyhow::anyhow!("session initialization failed"))
            });
            assert!(result.is_err());
            match providers_for_device(device, 0) {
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
        assert_eq!(
            provider_label(Some("TensorRTPluginExecutionProvider")),
            "tensorrt"
        );
        // The in-tree provider, which no family build carries any more.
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
        let manifest = include_str!("../../inference/Cargo.toml");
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
        assert_eq!(devices, ["cuda", "tensorrt", "migraphx", "directml"]);
        for (name, supported, provider) in [
            ("cuda", true, "CUDAExecutionProvider"),
            ("tensorrt", HAS_TENSORRT, "TensorRTPluginExecutionProvider"),
            ("migraphx", cfg!(target_os = "linux"), "MIGraphX"),
            ("directml", cfg!(windows), "DmlExecutionProvider"),
        ] {
            let parsed = Device::parse(name);
            assert_eq!(parsed.is_ok(), supported, "incorrect support for {name}");
            if let Ok(device) = parsed {
                assert!(device.is_explicit());
                assert_eq!(providers_for_device(device, 0).unwrap()[0].name(), provider);
            }
        }
    }

    #[test]
    fn a_named_gpu_is_tried_once_and_never_becomes_the_cpu() {
        for (device, here) in [
            (Device::Cuda(None), true),
            (Device::Tensorrt(None), HAS_TENSORRT),
            (Device::Migraphx(None), cfg!(target_os = "linux")),
        ] {
            if !here {
                continue;
            }
            let mut attempts = 0;
            let result: anyhow::Result<()> = try_device(device, 0, |_| {
                attempts += 1;
                Err(anyhow::anyhow!("session initialization failed"))
            });
            assert!(result.is_err());
            assert_eq!(attempts, 1);
        }
    }

    #[test]
    fn every_device_says_what_it_runs_on() {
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
}
