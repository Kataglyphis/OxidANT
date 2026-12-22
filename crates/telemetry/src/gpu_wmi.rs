// src/gpu_wmi.rs — Windows GPU metrics via WMI.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::gpu::GpuSample;

pub(crate) fn gpu_connect() -> Option<wmi::WMIConnection> {
    static WARNED_WMI_GPU: AtomicBool = AtomicBool::new(false);

    match wmi::WMIConnection::new() {
        Ok(wmi) => Some(wmi),
        Err(_) => {
            warn_wmi_once(
                &WARNED_WMI_GPU,
                "WMI connection failed; GPU metrics disabled",
            );
            None
        }
    }
}

pub(crate) fn gpu_sample_wmi(wmi: &wmi::WMIConnection) -> Option<GpuSample> {
    use serde::Deserialize;

    #[derive(Deserialize, Debug)]
    #[serde(rename_all = "PascalCase")]
    struct GpuAdapter {
        dedicated_usage: Option<u64>,
        shared_usage: Option<u64>,
        total_committed: Option<u64>,
    }

    #[derive(Deserialize, Debug)]
    #[serde(rename_all = "PascalCase")]
    struct GpuEngine {
        name: String,
        utilization_percentage: Option<u64>,
    }

    let adapters: Vec<GpuAdapter> = wmi
        .raw_query(
            "SELECT DedicatedUsage, SharedUsage, TotalCommitted FROM Win32_PerfFormattedData_GPUPerformanceCounters_GPUAdapter",
        )
        .unwrap_or_default();

    let engines: Vec<GpuEngine> = wmi
        .raw_query(
            "SELECT Name, UtilizationPercentage FROM Win32_PerfFormattedData_GPUPerformanceCounters_GPUEngine",
        )
        .unwrap_or_default();

    let adapter = adapters
        .into_iter()
        .find(|a| a.dedicated_usage.is_some() || a.shared_usage.is_some());

    let mut sample = GpuSample {
        utilization_pct: busiest_engine(
            engines
                .iter()
                .filter_map(|e| Some((e.name.as_str(), e.utilization_percentage?))),
        ),
        ..Default::default()
    };

    if let Some(a) = adapter {
        sample.dedicated_used_bytes = a.dedicated_usage;
        sample.shared_used_bytes = a.shared_usage;
        sample.total_committed_bytes = a.total_committed;
    }

    if sample.utilization_pct.is_none()
        && sample.dedicated_used_bytes.is_none()
        && sample.shared_used_bytes.is_none()
        && sample.total_committed_bytes.is_none()
    {
        None
    } else {
        Some(sample)
    }
}

/// In percent. There is one row per program and engine, named like `pid_4_luid_0x0_0x1_phys_0_eng_3_engtype_3D`.
fn busiest_engine<'a>(rows: impl IntoIterator<Item = (&'a str, u64)>) -> Option<f64> {
    let mut engines: HashMap<&str, u64> = HashMap::new();
    for (name, percent) in rows {
        let engine = name.split_once("_luid_").map_or(name, |(_, engine)| engine);
        *engines.entry(engine).or_default() += percent;
    }
    engines.into_values().max().map(|sum| sum.min(100) as f64)
}

fn warn_wmi_once(flag: &AtomicBool, msg: &str) {
    if !flag.swap(true, Ordering::Relaxed) {
        log::warn!("{msg}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_programs_on_one_engine_add_up_and_the_engines_do_not() {
        let rows = [
            ("pid_10_luid_0x0_0xA_phys_0_eng_0_engtype_3D", 60),
            ("pid_20_luid_0x0_0xA_phys_0_eng_0_engtype_3D", 30),
            ("pid_10_luid_0x0_0xA_phys_0_eng_1_engtype_Copy", 50),
            ("pid_10_luid_0x0_0xB_phys_0_eng_0_engtype_3D", 40),
        ];
        assert_eq!(busiest_engine(rows), Some(90.0));
        assert_eq!(
            busiest_engine([(rows[0].0, 70), (rows[1].0, 70)]),
            Some(100.0)
        );
        assert_eq!(busiest_engine([]), None);
    }
}
