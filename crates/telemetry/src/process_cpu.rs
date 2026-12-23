//! This process's CPU share, from its own times. sysinfo needs the machine's totals for it, which Android keeps to
//! itself, and divides its first figure on Windows by the time since boot.

use std::time::{Duration, Instant};

pub(crate) struct ProcessCpu {
    cpu: Duration,
    at: Instant,
}

impl ProcessCpu {
    pub(crate) fn new() -> Self {
        Self {
            cpu: read().unwrap_or_default(),
            at: Instant::now(),
        }
    }

    /// In percent of one core since the last call, so two busy cores are 200.
    pub(crate) fn share(&mut self) -> f64 {
        let (cpu, at) = (read().unwrap_or(self.cpu), Instant::now());
        let computed = cpu.saturating_sub(self.cpu).as_secs_f64();
        let passed = at.duration_since(self.at).as_secs_f64();
        *self = Self { cpu, at };
        100.0 * computed / passed.max(0.001)
    }
}

/// Counts the threads that have ended, too. QEMU's user mode shows a time of 0 in `/proc/self/stat`.
#[cfg(any(target_os = "linux", target_os = "android"))]
fn read() -> Option<Duration> {
    let mut time = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // SAFETY: the time is this function's own.
    let timed = unsafe { libc::clock_gettime(libc::CLOCK_PROCESS_CPUTIME_ID, &raw mut time) } == 0;
    timed.then(|| Duration::new(time.tv_sec as u64, time.tv_nsec as u32))
}

#[cfg(windows)]
fn read() -> Option<Duration> {
    use windows_sys::Win32::Foundation::FILETIME;
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes};

    let [mut began, mut ended, mut kernel, mut user] = [FILETIME::default(); 4];
    // SAFETY: the four times are this function's own, and the process's own handle needs no closing.
    let timed = unsafe {
        GetProcessTimes(
            GetCurrentProcess(),
            &raw mut began,
            &raw mut ended,
            &raw mut kernel,
            &raw mut user,
        )
    } != 0;
    timed.then(|| crate::threads::duration_of(kernel) + crate::threads::duration_of(user))
}

#[cfg(not(any(target_os = "linux", target_os = "android", windows)))]
fn read() -> Option<Duration> {
    None
}

#[cfg(all(test, any(target_os = "linux", target_os = "android", windows)))]
mod tests {
    use super::*;

    #[test]
    fn every_share_counts_from_the_last_one_the_first_included() {
        let mut cpu = ProcessCpu::new();
        let most = 100.0 * std::thread::available_parallelism().map_or(1, usize::from) as f64;
        for _ in 0..2 {
            let began = Instant::now();
            while began.elapsed() < Duration::from_millis(250) {
                std::hint::spin_loop();
            }
            let share = cpu.share();
            assert!(share > 1.0 && share < most + 50.0, "{share}");
        }
    }
}
