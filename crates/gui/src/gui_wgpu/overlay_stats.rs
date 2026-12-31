use std::collections::VecDeque;
use std::time::{Duration, Instant};

use sysinfo::{Pid, ProcessesToUpdate, System};

use kataglyphis_telemetry::resource_monitor::{self, CounterSnapshot};

/// Cached overlay statistics from atomic counters and sysinfo.
/// Call `update()` every frame; it samples at most every 500 ms to amortise the sysinfo refresh.
pub(crate) struct OverlayStats {
    /// `None` where sysinfo cannot read the system: the overlay then shows no CPU and memory use.
    sysinfo: Option<System>,
    pid: Pid,
    last_sample_at: Instant,
    counters: CounterSnapshot,
    pub cam_fps: f32,
    pub infer_fps: f32,
    pub infer_latency_ms: f32,
    pub infer_capacity_fps: f32,
    pub proc_cpu_pct: f32,
    pub proc_rss_mib: f32,
    pub cpu_history: VecDeque<f32>,
    cpu_history_cap: usize,
}

impl Default for OverlayStats {
    fn default() -> Self {
        Self::new()
    }
}

impl OverlayStats {
    pub fn new() -> Self {
        let pid = Pid::from_u32(std::process::id());
        Self {
            sysinfo: System::new()
                .inspect_err(|e| log::warn!("No CPU and memory use in the overlay: {e}"))
                .ok(),
            pid,
            last_sample_at: Instant::now(),
            counters: CounterSnapshot::new(),
            cam_fps: 0.0,
            infer_fps: 0.0,
            infer_latency_ms: 0.0,
            infer_capacity_fps: 0.0,
            proc_cpu_pct: 0.0,
            proc_rss_mib: 0.0,
            cpu_history: VecDeque::new(),
            cpu_history_cap: 120,
        }
    }

    pub fn update(&mut self) {
        let now = Instant::now();
        if now.duration_since(self.last_sample_at) < Duration::from_millis(500) {
            return;
        }
        self.last_sample_at = now;

        if let Some(system) = &mut self.sysinfo {
            // No refresh_memory(): the overlay needs only per-process CPU% and RSS.
            system.refresh_processes(ProcessesToUpdate::Some(&[self.pid]), true);
        }

        let (cpu_pct, rss_bytes) = self
            .sysinfo
            .as_ref()
            .and_then(|system| system.process(self.pid))
            .map(|p| (p.cpu_usage(), p.memory()))
            .unwrap_or((0.0, 0));

        self.proc_cpu_pct = cpu_pct;
        self.proc_rss_mib = resource_monitor::bytes_to_mib(rss_bytes) as f32;

        // Delegate all counter-based rate computation to the shared snapshot.
        let rates = self.counters.tick(now);
        self.cam_fps = rates.cam_fps as f32;
        self.infer_fps = rates.infer_fps as f32;
        self.infer_latency_ms = rates.infer_latency_ms as f32;
        self.infer_capacity_fps = rates.infer_capacity_fps as f32;

        self.cpu_history.push_back(cpu_pct);
        while self.cpu_history.len() > self.cpu_history_cap {
            self.cpu_history.pop_front();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(stats: &mut OverlayStats) {
        stats.last_sample_at = Instant::now() - Duration::from_secs(1);
        stats.update();
    }

    #[test]
    fn a_sample_reads_this_process_and_keeps_a_bounded_history() {
        let mut stats = OverlayStats::new();
        stats.update();
        assert!(stats.cpu_history.is_empty(), "sampled before 500 ms passed");

        stats.cpu_history_cap = 2;
        for _ in 0..3 {
            sample(&mut stats);
        }
        assert_eq!(stats.cpu_history.len(), 2);
        assert!(stats.proc_rss_mib > 0.0, "{}", stats.proc_rss_mib);
    }
}
