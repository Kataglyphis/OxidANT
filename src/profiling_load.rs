//! The app's load while its Profiling page records: CPU, memory, graphics card and the CPU time of each thread.

use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use kataglyphis_probes as probes;
use kataglyphis_telemetry::{bytes_to_mib, Sampling, ThreadTimes, Usage};

use crate::api::profiling::{LoadSample, ThreadLoad};

const INTERVAL: Duration = Duration::from_secs(1);

static SAMPLING: Mutex<Option<Sampling>> = Mutex::new(None);
static LOAD: Mutex<Load> = Mutex::new(Load::NONE);

struct Load {
    samples: Vec<LoadSample>,
    threads: Vec<ThreadLoad>,
}

impl Load {
    const NONE: Self = Self {
        samples: Vec::new(),
        threads: Vec::new(),
    };
}

/// Runs on the UI thread, so it does not wait for the thread it ends.
pub(crate) fn set_recording(on: bool) {
    let mut sampling = locked(&SAMPLING);
    *sampling = None;
    if !on {
        return;
    }
    *locked(&LOAD) = Load::NONE;
    let mut times: Option<ThreadTimes> = None;
    *sampling = Sampling::start(INTERVAL, true, move |usage| {
        // The first sample names no thread: right after the start, one 10 ms tick would read as several cores.
        let threads = match &mut times {
            Some(times) => {
                times.refresh();
                threads_of(times)
            }
            None => {
                times = Some(ThreadTimes::start());
                Vec::new()
            }
        };
        let mut load = locked(&LOAD);
        load.samples.push(sample_of(probes::clock_us(), &usage));
        load.threads = threads;
    });
}

/// Every sample since the last call.
pub(crate) fn drain() -> Vec<LoadSample> {
    std::mem::take(&mut locked(&LOAD).samples)
}

/// Empty until the second sample.
pub(crate) fn threads() -> Vec<ThreadLoad> {
    locked(&LOAD).threads.clone()
}

fn sample_of(at_us: f64, usage: &Usage) -> LoadSample {
    let gpu = usage.gpu.as_ref();
    // A card that shares the machine's memory holds little of its own.
    let gpu_bytes = gpu.and_then(|gpu| {
        [gpu.dedicated_used_bytes, gpu.shared_used_bytes]
            .into_iter()
            .flatten()
            .reduce(|a, b| a + b)
    });
    LoadSample {
        at_us,
        // The process's time and the clock are read a moment apart, so a full machine can come out above 100.
        app_cpu: (usage.process_cpu_pct / usage.cores as f64).min(100.0),
        machine_cpu: usage.machine_cpu_pct,
        app_memory_mib: bytes_to_mib(usage.process_memory_bytes),
        gpu: gpu.and_then(|gpu| gpu.utilization_pct),
        gpu_memory_mib: gpu_bytes.map(bytes_to_mib),
    }
}

fn threads_of(times: &ThreadTimes) -> Vec<ThreadLoad> {
    let measured_ms = times.elapsed.as_secs_f64() * 1000.0;
    times
        .by_name()
        .into_iter()
        .map(|load| {
            let cpu_ms = load.cpu.as_secs_f64() * 1000.0;
            ThreadLoad {
                name: load.name,
                threads: u32::try_from(load.threads).unwrap_or(u32::MAX),
                cpu_ms,
                core_share: 100.0 * cpu_ms / measured_ms.max(1.0),
            }
        })
        .collect()
}

fn locked<T>(state: &Mutex<T>) -> MutexGuard<'_, T> {
    state.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
mod tests {
    use super::*;
    use kataglyphis_telemetry::GpuSample;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;
    use std::time::Instant;

    #[test]
    fn a_recording_samples_the_load_and_names_the_busy_thread() {
        let stop = Arc::new(AtomicBool::new(false));
        let stopped = stop.clone();
        let busy = std::thread::Builder::new()
            .name("busy-thread".into())
            .spawn(move || {
                while !stopped.load(Ordering::Relaxed) {
                    std::hint::spin_loop();
                }
            })
            .unwrap();

        set_recording(true);
        let mut samples = Vec::new();
        let mut tables = Vec::new();
        let until = Instant::now() + Duration::from_secs(60);
        while samples.len() < 2 {
            assert!(Instant::now() < until, "no two samples within 60 s");
            std::thread::sleep(Duration::from_millis(50));
            // One lock for both, so the table belongs to the sample.
            let mut load = locked(&LOAD);
            if !load.samples.is_empty() {
                samples.append(&mut load.samples);
                tables.push(load.threads.clone());
            }
        }
        let threads = tables.pop().unwrap();
        set_recording(false);
        stop.store(true, Ordering::Relaxed);
        busy.join().unwrap();

        // The probes' clock stands still in a release build.
        assert_eq!(samples[0].at_us < samples[1].at_us, probes::ENABLED);
        assert!(
            tables.iter().all(Vec::is_empty),
            "a table with the first sample"
        );
        for sample in &samples {
            assert!(
                (0.0..=100.0).contains(&sample.app_cpu),
                "{}",
                sample.app_cpu
            );
            assert!(sample.app_memory_mib > 0.0);
        }
        let busy = threads.iter().find(|thread| thread.name == "busy-thread");
        let busy = busy.expect("the busy thread");
        assert_eq!(busy.threads, 1);
        assert!(
            busy.cpu_ms > 0.0 && busy.core_share > 1.0 && busy.core_share < 110.0,
            "{}",
            busy.core_share
        );
    }

    #[test]
    fn a_sample_counts_the_app_like_the_machine_and_all_of_the_cards_memory() {
        let usage = Usage {
            process_cpu_pct: 200.0,
            machine_cpu_pct: Some(40.0),
            cores: 8,
            process_memory_bytes: 512 << 20,
            used_memory_bytes: 0,
            total_memory_bytes: 0,
            gpu: Some(GpuSample {
                utilization_pct: Some(75.0),
                dedicated_used_bytes: Some(256 << 20),
                shared_used_bytes: Some(1 << 30),
                total_committed_bytes: None,
            }),
        };
        let sample = sample_of(7.0, &usage);
        assert_eq!(
            (sample.at_us, sample.app_cpu, sample.machine_cpu),
            (7.0, 25.0, Some(40.0))
        );
        assert_eq!(sample.app_memory_mib, 512.0);
        assert_eq!(
            (sample.gpu, sample.gpu_memory_mib),
            (Some(75.0), Some(1280.0))
        );

        let full = Usage {
            process_cpu_pct: 804.4,
            gpu: None,
            ..usage
        };
        let full = sample_of(0.0, &full);
        assert_eq!(full.app_cpu, 100.0);
        assert_eq!((full.gpu, full.gpu_memory_mib), (None, None));
    }
}
