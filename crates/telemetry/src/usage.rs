//! What this process, the machine and its graphics card use, sampled on a thread of its own.

use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use sysinfo::{
    CpuRefreshKind, Pid, ProcessRefreshKind, ProcessesToUpdate, System, MINIMUM_CPU_UPDATE_INTERVAL,
};

use crate::gpu::{self, GpuReader, GpuSample};
use crate::machine_cpu::MachineCpu;

#[derive(Clone, Debug)]
pub struct Usage {
    /// In percent of one core, so two busy cores are 200.
    pub process_cpu_pct: f64,
    /// In percent of all cores together; None where the system keeps it to itself.
    pub machine_cpu_pct: Option<f64>,
    pub cores: usize,
    pub process_memory_bytes: u64,
    pub used_memory_bytes: u64,
    pub total_memory_bytes: u64,
    pub gpu: Option<GpuSample>,
}

struct UsageSampler {
    system: System,
    pid: Pid,
    machine: MachineCpu,
    gpu: Option<GpuReader>,
}

impl UsageSampler {
    /// Reads once: a CPU share is the difference between two readings.
    fn new(gpu: bool) -> Self {
        let mut sampler = Self {
            system: System::new(),
            pid: Pid::from_u32(std::process::id()),
            machine: MachineCpu::new(),
            gpu: gpu.then(gpu::open).flatten(),
        };
        sampler.system.refresh_cpu_list(CpuRefreshKind::nothing());
        sampler.refresh();
        sampler
    }

    fn refresh(&mut self) {
        self.system.refresh_memory();
        self.system.refresh_processes_specifics(
            ProcessesToUpdate::Some(&[self.pid]),
            true,
            ProcessRefreshKind::nothing().with_cpu().with_memory(),
        );
    }

    fn sample(&mut self) -> Usage {
        self.refresh();
        let process = self.system.process(self.pid);
        Usage {
            process_cpu_pct: process.map_or(0.0, |p| f64::from(p.cpu_usage())),
            machine_cpu_pct: self.machine.share(),
            cores: self.system.cpus().len().max(1),
            process_memory_bytes: process.map_or(0, sysinfo::Process::memory),
            used_memory_bytes: self.system.used_memory(),
            total_memory_bytes: self.system.total_memory(),
            gpu: self.gpu.as_mut().and_then(|read| read()),
        }
    }
}

/// Samples until it is dropped, which does not wait for the thread; [`Sampling::finish`] does.
pub struct Sampling {
    running: mpsc::Sender<()>,
    thread: JoinHandle<()>,
}

impl Sampling {
    /// Hands the first sample to `sink` as soon as a CPU share means something, then one every `interval`.
    pub fn start(
        interval: Duration,
        gpu: bool,
        mut sink: impl FnMut(Usage) + Send + 'static,
    ) -> Option<Self> {
        let (running, stopped) = mpsc::channel();
        let thread = thread::Builder::new()
            .name("resource-monitor".into())
            .spawn(move || {
                let mut sampler = UsageSampler::new(gpu);
                let mut next = Instant::now() + MINIMUM_CPU_UPDATE_INTERVAL;
                // Nothing is ever sent, so the wait ends early only when the sender is gone.
                while stopped.recv_timeout(next.saturating_duration_since(Instant::now()))
                    == Err(RecvTimeoutError::Timeout)
                {
                    sink(sampler.sample());
                    next += interval;
                }
            })
            .inspect_err(|e| log::warn!("Failed to spawn resource-monitor thread: {e}"))
            .ok()?;
        Some(Self { running, thread })
    }

    /// Ends the thread after the sample it is taking.
    pub fn finish(self) {
        drop(self.running);
        if let Err(e) = self.thread.join() {
            log::warn!("Resource monitor thread panicked: {e:?}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_busy_process_shows_in_its_samples_until_the_sampling_ends() {
        let (samples, seen) = mpsc::channel();
        let sampling = Sampling::start(Duration::from_millis(250), false, move |usage| {
            let _ = samples.send(usage);
        })
        .expect("a thread");
        let busy_until = Instant::now() + Duration::from_millis(900);
        while Instant::now() < busy_until {
            std::hint::spin_loop();
        }
        sampling.finish();

        let seen: Vec<Usage> = seen.iter().collect();
        assert!(seen.len() >= 2, "{seen:?}");
        let last = &seen[seen.len() - 1];
        assert!(last.process_cpu_pct > 20.0, "{last:?}");
        assert!(
            last.process_cpu_pct <= 100.0 * last.cores as f64 + 1.0,
            "{last:?}"
        );
        assert!(
            last.machine_cpu_pct
                .is_some_and(|pct| pct > 0.0 && pct <= 100.0),
            "{last:?}"
        );
        assert!(last.process_memory_bytes > 0, "{last:?}");
        assert!(last.used_memory_bytes < last.total_memory_bytes, "{last:?}");
        assert!(last.gpu.is_none(), "{last:?}");
    }

    #[test]
    fn dropping_it_ends_the_thread_without_waiting_for_the_interval() {
        let (samples, seen) = mpsc::channel();
        let sampling = Sampling::start(Duration::from_secs(60), false, move |usage| {
            let _ = samples.send(usage);
        })
        .expect("a thread");
        seen.recv_timeout(Duration::from_secs(10))
            .expect("the first sample");
        let dropped = Instant::now();
        drop(sampling);
        assert!(dropped.elapsed() < Duration::from_millis(100));
        assert_eq!(
            seen.recv_timeout(Duration::from_secs(10)).err(),
            Some(RecvTimeoutError::Disconnected)
        );
    }
}
