// src/gpu_wmi.rs — Windows GPU metrics via WMI.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::gpu::GpuSample;

/// Windows' counter sets "GPU Adapter Memory" and "GPU Engine"; there is no class for a "GPU Adapter".
const ADAPTER_MEMORY: &str = "SELECT DedicatedUsage, SharedUsage, TotalCommitted FROM Win32_PerfFormattedData_GPUPerformanceCounters_GPUAdapterMemory";
const ENGINES: &str = "SELECT Name, UtilizationPercentage FROM Win32_PerfFormattedData_GPUPerformanceCounters_GPUEngine";

#[derive(serde::Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "PascalCase")]
struct AdapterMemory {
    dedicated_usage: Option<u64>,
    shared_usage: Option<u64>,
    total_committed: Option<u64>,
}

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
    #[derive(serde::Deserialize, Debug)]
    #[serde(rename_all = "PascalCase")]
    struct GpuEngine {
        name: String,
        utilization_percentage: Option<u64>,
    }

    static WARNED_MEMORY: AtomicBool = AtomicBool::new(false);
    static WARNED_ENGINES: AtomicBool = AtomicBool::new(false);
    let adapter = fullest_adapter(rows(wmi, ADAPTER_MEMORY, &WARNED_MEMORY));
    let engines: Vec<GpuEngine> = rows(wmi, ENGINES, &WARNED_ENGINES);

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

/// A failed query is no reason to stop sampling, but a silent one hid a misspelt class: the first failure warns.
fn rows<T: serde::de::DeserializeOwned>(
    wmi: &wmi::WMIConnection,
    query: &str,
    warned: &AtomicBool,
) -> Vec<T> {
    wmi.raw_query(query).unwrap_or_else(|err| {
        warn_wmi_once(warned, &format!("WMI query failed: {err} ({query})"));
        Vec::new()
    })
}

/// There is one row per adapter, Windows' software one too: the card at work is the one that holds the most.
fn fullest_adapter(rows: Vec<AdapterMemory>) -> Option<AdapterMemory> {
    rows.into_iter()
        .filter(|a| a.dedicated_usage.is_some() || a.shared_usage.is_some())
        .max_by_key(|a| (a.dedicated_usage, a.shared_usage))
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
    fn the_adapter_that_holds_the_most_is_the_card() {
        let row = |dedicated, shared| AdapterMemory {
            dedicated_usage: dedicated,
            shared_usage: shared,
            total_committed: Some(1),
        };
        let (idle, card, software) = (
            row(Some(0), Some(9)),
            row(Some(5), Some(1)),
            row(None, None),
        );
        let picked = fullest_adapter(vec![idle.clone(), card.clone(), software.clone()]);
        assert_eq!(picked, Some(card));
        assert_eq!(
            fullest_adapter(vec![software.clone(), idle.clone()]),
            Some(idle)
        );
        assert_eq!(fullest_adapter(vec![software]), None);
    }

    /// Windows brings both classes or, as in a container, neither; a misspelt one is missing alone.
    #[test]
    fn windows_knows_both_classes_or_neither() {
        let Ok(wmi) = wmi::WMIConnection::new() else {
            return;
        };
        let known = |query| {
            wmi.raw_query::<HashMap<String, wmi::Variant>>(query)
                .is_ok()
        };
        assert_eq!(known(ADAPTER_MEMORY), known(ENGINES));
    }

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
