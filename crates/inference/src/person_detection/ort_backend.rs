use anyhow::{anyhow, Result};
use log::info;
use ort::session::Session;

use super::adapters::{entries_of, Entry};
use super::devices::DeviceProbe;
use super::model_utils::validate_model_path;
use kataglyphis_core::config;
use kataglyphis_ort::device::{
    provider_label, providers_for_device, try_device, with_provider, Device, NAMED,
};
use kataglyphis_ort::ort_ext::{OrtResultExt, Provider};
use kataglyphis_ort::session::{create_session, LoadError, Settings};

const DEFAULT_INPUT_DIMS: (u32, u32) = (640, 640);

/// The threads for `device`'s provider's own pool. XNNPACK keeps the one it computes on without a count: nobody has
/// measured more of them beside ONNX Runtime's spinning pool yet.
fn provider_threads(device: Device) -> usize {
    match device {
        Device::Dnnl => config::ort_intra_threads(),
        _ => 0,
    }
}

/// The detector's session, its threads and spinning from the environment.
fn detector_session(
    path: &std::path::Path,
    provider: Option<&dyn Provider>,
    card: Option<i32>,
    profile: Option<&std::path::Path>,
) -> Result<Session> {
    let settings = Settings {
        intra_threads: config::ort_intra_threads(),
        inter_threads: None,
        spin: config::ort_spin_enabled(),
        parallel: false,
        memory_pattern: true,
        profile,
    };
    create_session(path, provider, card, &settings).map_err(LoadError::into_reason)
}

/// The session of `auto`: the fastest device here, timed once and then kept; on Android the first that loads.
fn load_fastest(path: &std::path::Path) -> Result<(Session, &'static str)> {
    static MEASURING: std::sync::Mutex<()> = std::sync::Mutex::new(());
    // Two loads at once would slow each other's runs.
    let _alone = MEASURING
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let providers = providers_for_device(Device::Auto, 0)?;
    let names: Vec<_> = providers
        .iter()
        .map(|provider| provider_label(Some(provider.name())))
        .chain([provider_label(None)])
        .collect();
    let load =
        |index: usize| detector_session(path, providers.get(index).map(|p| p.as_ref()), None, None);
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
    kataglyphis_ort::ort_runtime::ensure_ort_loaded()?;
    let providers = providers_for_device(device, 0)?;
    let ran = kataglyphis_ort::run_one_kernel(|builder| match providers.first() {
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
    kataglyphis_ort::ort_runtime::ensure_ort_loaded()?;

    info!("ORT device request: {device:?}");
    let on = |device: Device| {
        try_device(device, provider_threads(device), |provider| {
            let session = detector_session(&canonical_path, provider, device.card(), profile)?;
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
    use super::{one_kernel_verdict, probe, probe_entries, provider_threads, Device, NAMED};
    use crate::person_detection::DeviceKind;
    use kataglyphis_ort::device::{providers_for_device, require_available};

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
        match kataglyphis_ort::ort_runtime::ensure_ort_loaded() {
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
                providers_for_device(Device::parse(&probe.name).unwrap(), 0)
                    .map(|providers| {
                        providers
                            .first()
                            .is_some_and(|p| require_available(p.as_ref()).is_err())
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
    }

    #[test]
    fn onednn_gets_the_detector_s_threads_and_xnnpack_keeps_its_one() {
        let ours = kataglyphis_core::config::ort_intra_threads();
        assert_eq!(provider_threads(Device::Dnnl), ours);
        assert_eq!(provider_threads(Device::Xnnpack), 0);
    }
}
