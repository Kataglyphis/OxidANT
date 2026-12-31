//! The whole machine's CPU share, from the totals the system keeps. On Windows sysinfo asks the performance
//! counters instead, which take a second to open and are broken on some machines.

/// Idle and whole time of all cores so far, in the system's own unit.
#[derive(Clone, Copy)]
struct Times {
    idle: u64,
    whole: u64,
}

pub(crate) struct MachineCpu {
    last: Option<Times>,
}

impl MachineCpu {
    pub(crate) fn new() -> Self {
        Self { last: read() }
    }

    /// In percent of all cores since the last call; None where the system keeps its totals to itself, as Android does.
    pub(crate) fn share(&mut self) -> Option<f64> {
        self.share_until(read()?)
    }

    fn share_until(&mut self, now: Times) -> Option<f64> {
        let last = self.last.replace(now)?;
        let whole = now.whole.checked_sub(last.whole).filter(|&time| time > 0)?;
        let idle = now.idle.saturating_sub(last.idle).min(whole);
        Some(100.0 * (whole - idle) as f64 / whole as f64)
    }
}

#[cfg(any(target_os = "linux", target_os = "android"))]
fn read() -> Option<Times> {
    parse_stat(&std::fs::read_to_string("/proc/stat").ok()?)
}

/// The first line: user, nice, system, idle, iowait, irq, softirq and steal; the guests' times are in user already.
#[cfg(any(target_os = "linux", target_os = "android"))]
fn parse_stat(stat: &str) -> Option<Times> {
    let times: Vec<u64> = stat
        .lines()
        .next()?
        .strip_prefix("cpu ")?
        .split_whitespace()
        .take(8)
        .map_while(|time| time.parse().ok())
        .collect();
    Some(Times {
        idle: times.get(3)? + times.get(4)?,
        whole: times.iter().sum(),
    })
}

#[cfg(windows)]
fn read() -> Option<Times> {
    use windows_sys::Win32::Foundation::FILETIME;
    use windows_sys::Win32::System::Threading::GetSystemTimes;

    let [mut idle, mut kernel, mut user] = [FILETIME::default(); 3];
    // SAFETY: the three times are this function's own.
    if unsafe { GetSystemTimes(&raw mut idle, &raw mut kernel, &raw mut user) } == 0 {
        return None;
    }
    let ticks = |t: FILETIME| (u64::from(t.dwHighDateTime) << 32) | u64::from(t.dwLowDateTime);
    // The kernel's time holds the idle one.
    Some(Times {
        idle: ticks(idle),
        whole: ticks(kernel) + ticks(user),
    })
}

#[cfg(not(any(target_os = "linux", target_os = "android", windows)))]
fn read() -> Option<Times> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_share_is_what_was_not_idle_since_the_last_reading() {
        let mut cpu = MachineCpu { last: None };
        assert!(cpu
            .share_until(Times {
                idle: 900,
                whole: 1000
            })
            .is_none());
        assert_eq!(
            cpu.share_until(Times {
                idle: 960,
                whole: 1200
            }),
            Some(70.0)
        );
        // Nothing passed, or a counter that went back.
        assert!(cpu
            .share_until(Times {
                idle: 960,
                whole: 1200
            })
            .is_none());
        assert!(cpu.share_until(Times { idle: 0, whole: 10 }).is_none());
        assert_eq!(cpu.share_until(Times { idle: 0, whole: 20 }), Some(100.0));
    }

    #[cfg(any(target_os = "linux", target_os = "android"))]
    #[test]
    fn a_stat_file_gives_idle_and_whole_time() {
        let stat = "cpu  10 1 5 70 4 2 3 5 9 9\ncpu0 1 1 1 1 1 1 1 1 1 1\n";
        let times = parse_stat(stat).unwrap();
        assert_eq!((times.idle, times.whole), (74, 100));
        assert!(parse_stat("cpu  10 1").is_none());
        assert!(parse_stat("intr 5").is_none());
    }

    #[cfg(any(target_os = "linux", windows))]
    #[test]
    fn this_machine_tells_its_share() {
        let mut cpu = MachineCpu::new();
        let began = std::time::Instant::now();
        while began.elapsed() < std::time::Duration::from_millis(300) {
            std::hint::spin_loop();
        }
        let share = cpu.share().expect("the system's totals");
        assert!(share > 0.0 && share <= 100.0, "{share}");
    }
}
