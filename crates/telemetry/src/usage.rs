//! What this process, the machine and its graphics card use, sampled on a thread of its own.

use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use sysinfo::{CpuRefreshKind, Pid, ProcessRefreshKind, ProcessesToUpdate, System};

use crate::gpu::{self, GpuReader, GpuSample};
use crate::machine_cpu::MachineCpu;
use crate::process_cpu::ProcessCpu;

/// How long the first CPU shares cover: the systems count CPU time in steps of up to 16 ms.
const FIRST_SHARES: Duration = Duration::from_millis(200);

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
    process: ProcessCpu,
    machine: MachineCpu,
    cores: usize,
    gpu: Option<GpuReader>,
}

impl UsageSampler {
    /// The first CPU shares count from here.
    fn new(gpu: bool) -> Result<Self, sysinfo::Error> {
        let mut system = System::new()?;
        system.refresh_cpu_list(CpuRefreshKind::nothing());
        Ok(Self {
            // Android keeps the list to itself, but lets an app use every core.
            cores: match system.cpus().len() {
                0 => thread::available_parallelism().map_or(1, usize::from),
                cores => cores,
            },
            system,
            pid: Pid::from_u32(std::process::id()),
            process: ProcessCpu::new(),
            machine: MachineCpu::new(),
            gpu: gpu.then(gpu::open).flatten(),
        })
    }

    fn sample(&mut self) -> Usage {
        self.system.refresh_memory();
        self.system.refresh_processes_specifics(
            ProcessesToUpdate::Some(&[self.pid]),
            true,
            ProcessRefreshKind::nothing().with_memory(),
        );
        let process = self.system.process(self.pid);
        Usage {
            process_cpu_pct: self.process.share(),
            machine_cpu_pct: self.machine.share(),
            cores: self.cores,
            process_memory_bytes: process.map_or(0, sysinfo::Process::memory),
            used_memory_bytes: self.system.used_memory(),
            total_memory_bytes: self.system.total_memory(),
            gpu: self.gpu.as_mut().and_then(|read| read()),
        }
    }
}

/// When the sample after the one due at `due` is due. A machine that slept has none to catch up on.
fn next_due(due: Instant, now: Instant, interval: Duration) -> Instant {
    let next = due + interval;
    if next < now {
        now + interval
    } else {
        next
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
                let mut sampler = match UsageSampler::new(gpu) {
                    Ok(sampler) => sampler,
                    Err(e) => return log::warn!("No resource samples on this system: {e}"),
                };
                let mut next = Instant::now() + FIRST_SHARES;
                // Nothing is ever sent, so the wait ends early only when the sender is gone.
                while stopped.recv_timeout(next.saturating_duration_since(Instant::now()))
                    == Err(RecvTimeoutError::Timeout)
                {
                    sink(sampler.sample());
                    next = next_due(next, Instant::now(), interval);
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
        // The first one is on the page too, and in its mean.
        assert!(seen[0].process_cpu_pct > 1.0, "{seen:?}");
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
    fn a_machine_that_slept_has_no_samples_to_catch_up_on() {
        let second = Duration::from_secs(1);
        let due = Instant::now();
        assert_eq!(next_due(due, due + second / 4, second), due + second);
        let awake = due + 3600 * second;
        assert_eq!(next_due(due, awake, second), awake + second);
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
