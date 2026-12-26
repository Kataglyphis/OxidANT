//! One kernel first: third_party/ANTfrastructure/docs/linux-accelerator-images.md#a-card-without-a-cuda-kernel

use std::ffi::{c_char, c_int, c_uint, CStr};

use super::adapters::Adapter;
use crate::ort_ext::Provider;
use crate::ort_plugin_eps::lacks_cuda_kernel;
use anyhow::Result;
use ort::logging::LogLevel;
use ort::session::builder::SessionBuilder;
use ort::session::Session;
use ort::value::Tensor;

use crate::provider::ProviderUnavailable;

/// A single float `Relu`: ONNX Runtime's own CUDA code, not a vendor library with its own kernels.
const ONE_KERNEL: &[u8] = &[
    0x08, 0x08, 0x3a, 0x33, 0x0a, 0x0c, 0x0a, 0x01, 0x78, 0x12, 0x01, 0x79, 0x22, 0x04, 0x52, 0x65,
    0x6c, 0x75, 0x12, 0x01, 0x70, 0x5a, 0x0f, 0x0a, 0x01, 0x78, 0x12, 0x0a, 0x0a, 0x08, 0x08, 0x01,
    0x12, 0x04, 0x0a, 0x02, 0x08, 0x01, 0x62, 0x0f, 0x0a, 0x01, 0x79, 0x12, 0x0a, 0x0a, 0x08, 0x08,
    0x01, 0x12, 0x04, 0x0a, 0x02, 0x08, 0x01, 0x42, 0x02, 0x10, 0x0d,
];
#[cfg(windows)]
const CUDA_DRIVER: &str = "nvcuda.dll";
#[cfg(not(windows))]
const CUDA_DRIVER: &str = "libcuda.so.1";

/// Fails only when the card has no kernel. CUDA reports every other failure when the real session starts.
pub(super) fn require_kernel(provider: &dyn Provider, card: i32) -> Result<()> {
    verdict(
        provider.name(),
        run_one_kernel(|mut builder| {
            provider.register(&mut builder).map_err(|e| e.to_string())?;
            Ok(builder)
        }),
        || cards_on(CUDA_DRIVER).into_iter().find(|c| c.id == card),
    )
}

fn verdict(
    provider: &'static str,
    run: Result<f32, String>,
    card: impl FnOnce() -> Option<Card>,
) -> Result<()> {
    match run {
        Err(error) if lacks_cuda_kernel(&error) => Err(no_kernel(provider, card()).into()),
        _ => Ok(()),
    }
}

fn no_kernel(provider: &'static str, card: Option<Card>) -> ProviderUnavailable {
    let card = card.map_or_else(
        || "this NVIDIA GPU".into(),
        |c| format!("{} (compute capability {})", c.name, c.capability),
    );
    ProviderUnavailable {
        provider,
        reason: format!(
            "cannot run on {card}: this ONNX Runtime has no CUDA kernel for it. KATAGLYPHIS_ORT_DEVICE=cpu runs on the CPU"
        ),
    }
}

/// `Relu(-1)` on a session `prepare` gave its provider; `Ok(0.0)` when the kernel ran.
pub(super) fn run_one_kernel(
    prepare: impl FnOnce(SessionBuilder) -> Result<SessionBuilder, String>,
) -> Result<f32, String> {
    let text = |error: ort::Error| error.to_string();
    // The verdict below says it better than ONNX Runtime's red line about a failed node.
    let builder =
        Session::builder(crate::ort_runtime::environment().map_err(|e| format!("{e:#}"))?)
            .map_err(text)?
            .with_log_level(LogLevel::Fatal)
            .map_err(|error| error.to_string())?;
    let mut session = prepare(builder)?
        .commit_from_memory(ONE_KERNEL)
        .map_err(text)?;
    let input = Tensor::from_array(([1_usize], vec![-1.0_f32])).map_err(text)?;
    let outputs = session.run(ort::inputs![input]).map_err(text)?;
    let (_, values) = outputs[0].try_extract_tensor::<f32>().map_err(text)?;
    Ok(values[0])
}

/// A card under CUDA's number for it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Card {
    id: i32,
    name: String,
    capability: String,
}

/// The cards CUDA counts here, `CUDA_VISIBLE_DEVICES` applied; none without the driver.
pub(super) fn cards() -> Vec<Adapter> {
    cards_on(CUDA_DRIVER)
        .into_iter()
        .map(|Card { id, name, .. }| Adapter { id, name })
        .collect()
}

/// Each card's name and compute capability, as the driver reports them.
fn cards_on(driver: &str) -> Vec<Card> {
    // SAFETY: the signatures are those of NVIDIA's cuda.h, and the library outlives the calls.
    unsafe {
        let Ok(cuda) = libloading::Library::new(driver) else {
            return Vec::new();
        };
        Driver::of(&cuda).map_or_else(Vec::new, |driver| driver.cards())
    }
}

type Init = unsafe extern "C" fn(c_uint) -> c_int;
type DeviceCount = unsafe extern "C" fn(*mut c_int) -> c_int;
type DeviceGet = unsafe extern "C" fn(*mut c_int, c_int) -> c_int;
type DeviceName = unsafe extern "C" fn(*mut c_char, c_int, c_int) -> c_int;
type Capability = unsafe extern "C" fn(*mut c_int, *mut c_int, c_int) -> c_int;

struct Driver {
    init: Init,
    count: DeviceCount,
    get: DeviceGet,
    name: DeviceName,
    capability: Capability,
}

impl Driver {
    /// # Safety
    /// `cuda` must be NVIDIA's driver library, and outlive what this returns.
    unsafe fn of(cuda: &libloading::Library) -> Option<Self> {
        Some(Self {
            init: *cuda.get(b"cuInit\0").ok()?,
            count: *cuda.get(b"cuDeviceGetCount\0").ok()?,
            get: *cuda.get(b"cuDeviceGet\0").ok()?,
            name: *cuda.get(b"cuDeviceGetName\0").ok()?,
            capability: *cuda.get(b"cuDeviceComputeCapability\0").ok()?,
        })
    }

    /// # Safety
    /// The functions must follow cuda.h.
    unsafe fn cards(&self) -> Vec<Card> {
        let mut count = 0;
        if (self.init)(0) != 0 || (self.count)(&raw mut count) != 0 {
            return Vec::new();
        }
        (0..count).filter_map(|id| self.card(id)).collect()
    }

    /// # Safety
    /// The functions must follow cuda.h: `name` writes a NUL-terminated name of at most the length it is given.
    unsafe fn card(&self, id: i32) -> Option<Card> {
        let mut device = 0;
        let mut name: [c_char; 256] = [0; 256];
        let (mut major, mut minor) = (0, 0);
        if (self.get)(&raw mut device, id) != 0
            || (self.name)(name.as_mut_ptr(), 256, device) != 0
            || (self.capability)(&raw mut major, &raw mut minor, device) != 0
        {
            return None;
        }
        Some(Card {
            id,
            name: CStr::from_ptr(name.as_ptr()).to_string_lossy().into_owned(),
            capability: format!("{major}.{minor}"),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(any(target_os = "linux", windows))]
    use crate::ort_plugin::{PluginEp, CUDA};

    fn rtx_2080() -> Card {
        Card {
            id: 0,
            name: "NVIDIA GeForce RTX 2080".into(),
            capability: "7.5".into(),
        }
    }

    const ON_THE_CARD: &str = "Non-zero status code returned while running Relu node. Status Message: CUDA error: no kernel image is available for execution on the device";

    #[test]
    fn no_kernel_names_the_card_and_the_way_out() {
        let error = verdict("CUDAExecutionProvider", Err(ON_THE_CARD.into()), || {
            Some(rtx_2080())
        })
        .unwrap_err();
        let unavailable = error.downcast_ref::<ProviderUnavailable>().unwrap();
        assert_eq!(unavailable.provider, "CUDAExecutionProvider");
        let message = error.to_string();
        assert!(message.contains("NVIDIA GeForce RTX 2080"), "{message}");
        assert!(message.contains("compute capability 7.5"), "{message}");
        assert!(message.contains("KATAGLYPHIS_ORT_DEVICE=cpu"), "{message}");
    }

    #[test]
    fn a_card_the_driver_does_not_name_still_fails() {
        for text in [ON_THE_CARD, "CUDA error cudaErrorNoKernelImageForDevice"] {
            let error = verdict("CUDAExecutionProvider", Err(text.into()), || None).unwrap_err();
            assert!(error.to_string().contains("this NVIDIA GPU"), "{error}");
        }
    }

    #[test]
    fn every_other_outcome_is_left_to_the_real_session() {
        let never = || -> Option<Card> { panic!("only a missing kernel asks for the card") };
        assert!(verdict("CUDAExecutionProvider", Ok(0.0), never).is_ok());
        assert!(verdict(
            "CUDAExecutionProvider",
            Err("CUDA failure 999: Unknown error".into()),
            never
        )
        .is_ok());
    }

    #[test]
    fn no_driver_or_one_without_the_symbols_names_nothing() {
        assert_eq!(cards_on("libnot-a-cuda-driver.so"), []);
        #[cfg(target_os = "linux")]
        assert_eq!(cards_on("libc.so.6"), []);
    }

    unsafe extern "C" fn answers(_: c_uint) -> c_int {
        0
    }
    unsafe extern "C" fn refuses(_: c_uint) -> c_int {
        1
    }
    unsafe extern "C" fn two_cards(count: *mut c_int) -> c_int {
        *count = 2;
        0
    }
    unsafe extern "C" fn device_at(device: *mut c_int, ordinal: c_int) -> c_int {
        *device = ordinal + 3;
        0
    }
    unsafe extern "C" fn fake_name(name: *mut c_char, _: c_int, device: c_int) -> c_int {
        let text = if device == 3 {
            c"Fake GPU"
        } else {
            c"Next GPU"
        };
        std::ptr::copy_nonoverlapping(text.as_ptr(), name, 9);
        0
    }
    unsafe extern "C" fn fake_capability(major: *mut c_int, minor: *mut c_int, _: c_int) -> c_int {
        *major = 12;
        *minor = 0;
        0
    }

    fn fake(init: Init) -> Driver {
        Driver {
            init,
            count: two_cards,
            get: device_at,
            name: fake_name,
            capability: fake_capability,
        }
    }

    #[test]
    fn a_driver_that_answers_names_every_card_under_its_number() {
        // SAFETY: the fakes above follow cuda.h.
        let cards = unsafe { fake(answers).cards() };
        let named: Vec<_> = cards.iter().map(|c| (c.id, c.name.as_str())).collect();
        assert_eq!(named, [(0, "Fake GPU"), (1, "Next GPU")]);
        assert_eq!(cards[0].capability, "12.0");
    }

    #[test]
    fn a_driver_that_refuses_names_nothing() {
        // SAFETY: the fakes above follow cuda.h.
        assert_eq!(unsafe { fake(refuses).cards() }, []);
    }

    #[cfg(any(target_os = "linux", windows))]
    #[test]
    fn the_check_fails_only_with_the_way_out() {
        if crate::ort_runtime::ensure_ort_loaded().is_err() {
            return;
        }
        if let Err(error) = require_kernel(&PluginEp::first(&CUDA), 0) {
            let message = error.to_string();
            assert!(message.contains("KATAGLYPHIS_ORT_DEVICE=cpu"), "{message}");
        }
    }

    #[test]
    fn the_model_runs_its_one_kernel_where_onnx_runtime_loads() {
        if crate::ort_runtime::ensure_ort_loaded().is_err() {
            return;
        }
        assert_eq!(run_one_kernel(Ok), Ok(0.0));
    }
}
