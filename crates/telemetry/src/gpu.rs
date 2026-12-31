//! The graphics card's load, from whatever this machine has for it.

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GpuSample {
    pub utilization_pct: Option<f64>,
    pub dedicated_used_bytes: Option<u64>,
    pub shared_used_bytes: Option<u64>,
    pub total_committed_bytes: Option<u64>,
}

pub(crate) type GpuReader = Box<dyn FnMut() -> Option<GpuSample>>;

/// The first NVIDIA card; else the first AMD one on Linux, and what WMI knows on Windows.
pub(crate) fn open() -> Option<GpuReader> {
    #[cfg(any(target_os = "linux", windows))]
    if let Some(card) = crate::gpu_nvml::Nvml::open(crate::gpu_nvml::LIBRARY) {
        return Some(Box::new(move || card.sample()));
    }
    #[cfg(target_os = "linux")]
    if let Some(card) = crate::gpu_amd::first_card(std::path::Path::new("/sys/class/drm")) {
        return Some(Box::new(move || crate::gpu_amd::sample(&card)));
    }
    #[cfg(windows)]
    if let Some(wmi) = crate::gpu_wmi::gpu_connect() {
        return Some(Box::new(move || crate::gpu_wmi::gpu_sample_wmi(&wmi)));
    }
    None
}
