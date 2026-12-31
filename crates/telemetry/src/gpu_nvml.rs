//! NVIDIA's management library, which comes with the driver: the first card's load and memory.

use std::ffi::{c_int, c_uint, c_void};

use crate::gpu::GpuSample;

#[cfg(windows)]
pub(crate) const LIBRARY: &str = "nvml.dll";
#[cfg(not(windows))]
pub(crate) const LIBRARY: &str = "libnvidia-ml.so.1";

type Device = *mut c_void;

#[repr(C)]
#[derive(Default)]
struct Utilization {
    gpu: c_uint,
    memory: c_uint,
}

#[repr(C)]
#[derive(Default)]
struct Memory {
    total: u64,
    free: u64,
    used: u64,
}

type Plain = unsafe extern "C" fn() -> c_int;
type DeviceAt = unsafe extern "C" fn(c_uint, *mut Device) -> c_int;
type ReadUtilization = unsafe extern "C" fn(Device, *mut Utilization) -> c_int;
type ReadMemory = unsafe extern "C" fn(Device, *mut Memory) -> c_int;

struct Functions {
    init: Plain,
    shutdown: Plain,
    device_at: DeviceAt,
    utilization: ReadUtilization,
    memory: ReadMemory,
}

pub(crate) struct Nvml {
    functions: Functions,
    device: Device,
    /// Unloaded last: a field drops after the ones above it, and after `Drop::drop`.
    _library: Option<libloading::Library>,
}

impl Nvml {
    /// None without the driver, or without a card it answers for.
    pub(crate) fn open(library: &str) -> Option<Self> {
        // SAFETY: the signatures are those of NVIDIA's nvml.h, and the library outlives the calls.
        unsafe {
            let library = libloading::Library::new(library).ok()?;
            let functions = Functions {
                init: *library.get(b"nvmlInit_v2\0").ok()?,
                shutdown: *library.get(b"nvmlShutdown\0").ok()?,
                device_at: *library.get(b"nvmlDeviceGetHandleByIndex_v2\0").ok()?,
                utilization: *library.get(b"nvmlDeviceGetUtilizationRates\0").ok()?,
                memory: *library.get(b"nvmlDeviceGetMemoryInfo\0").ok()?,
            };
            Self::first_card(functions, Some(library))
        }
    }

    /// # Safety
    /// The functions must follow nvml.h, and `library` must be where they live.
    unsafe fn first_card(
        functions: Functions,
        library: Option<libloading::Library>,
    ) -> Option<Self> {
        if (functions.init)() != 0 {
            return None;
        }
        // Built before the card is asked for: its drop shuts the library down again.
        let mut nvml = Self {
            functions,
            device: std::ptr::null_mut(),
            _library: library,
        };
        let found = (nvml.functions.device_at)(0, &raw mut nvml.device) == 0;
        found.then_some(nvml)
    }

    pub(crate) fn sample(&self) -> Option<GpuSample> {
        let mut load = Utilization::default();
        let mut memory = Memory::default();
        // SAFETY: the device came from this library, and both structs are nvml.h's.
        let (load_known, memory_known) = unsafe {
            (
                (self.functions.utilization)(self.device, &raw mut load) == 0,
                (self.functions.memory)(self.device, &raw mut memory) == 0,
            )
        };
        (load_known || memory_known).then(|| GpuSample {
            utilization_pct: load_known.then_some(f64::from(load.gpu)),
            dedicated_used_bytes: memory_known.then_some(memory.used),
            ..GpuSample::default()
        })
    }
}

impl Drop for Nvml {
    fn drop(&mut self) {
        // SAFETY: init succeeded before this value existed.
        unsafe { (self.functions.shutdown)() };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};

    static SHUTDOWNS: AtomicU32 = AtomicU32::new(0);

    unsafe extern "C" fn answers() -> c_int {
        0
    }
    unsafe extern "C" fn refuses() -> c_int {
        9
    }
    unsafe extern "C" fn counts_shutdown() -> c_int {
        SHUTDOWNS.fetch_add(1, Ordering::Relaxed);
        0
    }
    unsafe extern "C" fn one_card(index: c_uint, device: *mut Device) -> c_int {
        assert_eq!(index, 0);
        *device = std::ptr::without_provenance_mut(7);
        0
    }
    unsafe extern "C" fn no_card(_: c_uint, _: *mut Device) -> c_int {
        2
    }
    unsafe extern "C" fn half_busy(device: Device, load: *mut Utilization) -> c_int {
        assert_eq!(device.addr(), 7);
        *load = Utilization { gpu: 50, memory: 3 };
        0
    }
    unsafe extern "C" fn load_unsupported(_: Device, _: *mut Utilization) -> c_int {
        3
    }
    unsafe extern "C" fn two_of_eight(_: Device, memory: *mut Memory) -> c_int {
        *memory = Memory {
            total: 8 << 30,
            free: 6 << 30,
            used: 2 << 30,
        };
        0
    }
    unsafe extern "C" fn memory_unsupported(_: Device, _: *mut Memory) -> c_int {
        3
    }

    const CARD: Functions = Functions {
        init: answers,
        shutdown: answers,
        device_at: one_card,
        utilization: half_busy,
        memory: two_of_eight,
    };

    fn first_card(functions: Functions) -> Option<Nvml> {
        // SAFETY: the fakes above follow nvml.h.
        unsafe { Nvml::first_card(functions, None) }
    }

    #[test]
    fn a_card_reports_its_load_and_memory() {
        assert_eq!(
            first_card(CARD).and_then(|card| card.sample()),
            Some(GpuSample {
                utilization_pct: Some(50.0),
                dedicated_used_bytes: Some(2 << 30),
                ..GpuSample::default()
            })
        );
    }

    #[test]
    fn a_figure_the_card_does_not_have_is_left_out() {
        let memory_only = first_card(Functions {
            utilization: load_unsupported,
            ..CARD
        });
        let sample = memory_only.and_then(|card| card.sample()).unwrap();
        assert_eq!(sample.utilization_pct, None);
        assert_eq!(sample.dedicated_used_bytes, Some(2 << 30));

        let silent = first_card(Functions {
            utilization: load_unsupported,
            memory: memory_unsupported,
            ..CARD
        });
        assert_eq!(silent.unwrap().sample(), None);
    }

    #[test]
    fn a_driver_that_refuses_is_no_card_and_one_without_a_card_is_shut_down() {
        assert!(first_card(Functions {
            init: refuses,
            shutdown: counts_shutdown,
            ..CARD
        })
        .is_none());
        assert_eq!(SHUTDOWNS.load(Ordering::Relaxed), 0);
        assert!(first_card(Functions {
            device_at: no_card,
            shutdown: counts_shutdown,
            ..CARD
        })
        .is_none());
        assert_eq!(SHUTDOWNS.load(Ordering::Relaxed), 1);
    }

    #[test]
    fn no_driver_or_one_without_the_functions_is_no_card() {
        assert!(Nvml::open("libnot-an-nvidia-driver.so").is_none());
        #[cfg(target_os = "linux")]
        assert!(Nvml::open("libc.so.6").is_none());
        #[cfg(windows)]
        assert!(Nvml::open("kernel32.dll").is_none());
    }

    #[test]
    fn a_real_card_answers_within_its_limits() {
        let Some(card) = Nvml::open(LIBRARY) else {
            return;
        };
        let sample = card.sample().expect("a card with a driver answers");
        assert!(
            sample.utilization_pct.is_none_or(|pct| pct <= 100.0),
            "{sample:?}"
        );
        assert!(sample.dedicated_used_bytes.unwrap_or(1) > 0, "{sample:?}");
    }
}
