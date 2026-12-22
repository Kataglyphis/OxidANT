//! The CPU time of this process's threads, read from the system on Linux, Android and Windows.

use std::collections::HashMap;
use std::time::{Duration, Instant};

/// A thread's CPU time since it began.
#[derive(Clone, Debug, PartialEq)]
struct ThreadTime {
    id: u32,
    name: String,
    cpu: Duration,
}

/// What all threads of one name computed.
#[derive(Clone, Debug, PartialEq)]
pub struct ThreadLoad {
    pub name: String,
    pub threads: usize,
    pub cpu: Duration,
}

/// What each thread computed since [`ThreadTimes::start`].
pub struct ThreadTimes {
    before: HashMap<u32, Duration>,
    latest: HashMap<u32, ThreadTime>,
    started: Instant,
    /// How long the latest reading covers.
    pub elapsed: Duration,
}

impl ThreadTimes {
    pub fn start() -> Self {
        Self::since(read())
    }

    fn since(threads: Vec<ThreadTime>) -> Self {
        Self {
            before: threads.into_iter().map(|t| (t.id, t.cpu)).collect(),
            latest: HashMap::new(),
            started: Instant::now(),
            elapsed: Duration::ZERO,
        }
    }

    pub fn refresh(&mut self) {
        self.update(read());
        self.elapsed = self.started.elapsed();
    }

    /// A thread that has ended keeps its last time.
    fn update(&mut self, threads: Vec<ThreadTime>) {
        self.latest.extend(threads.into_iter().map(|t| (t.id, t)));
    }

    /// Per name, the busiest first; names that computed nothing are left out.
    pub fn by_name(&self) -> Vec<ThreadLoad> {
        let mut names: HashMap<&str, (usize, Duration)> = HashMap::new();
        for thread in self.latest.values() {
            let before = self.before.get(&thread.id).copied().unwrap_or_default();
            let (threads, cpu) = names.entry(&thread.name).or_default();
            *threads += 1;
            *cpu += thread.cpu.saturating_sub(before);
        }
        let mut loads: Vec<ThreadLoad> = names
            .into_iter()
            .filter(|(_, (_, cpu))| !cpu.is_zero())
            .map(|(name, (threads, cpu))| ThreadLoad {
                name: name.to_string(),
                threads,
                cpu,
            })
            .collect();
        loads.sort_by(|a, b| b.cpu.cmp(&a.cpu).then_with(|| a.name.cmp(&b.name)));
        loads
    }
}

#[cfg(any(target_os = "linux", target_os = "android"))]
fn read() -> Vec<ThreadTime> {
    let Ok(threads) = std::fs::read_dir("/proc/self/task") else {
        return Vec::new();
    };
    threads
        .flatten()
        .filter_map(|thread| {
            let id = thread.file_name().to_str()?.parse().ok()?;
            let stat = std::fs::read_to_string(thread.path().join("stat")).ok()?;
            let (name, cpu) = parse_stat(&stat)?;
            Some(ThreadTime { id, name, cpu })
        })
        .collect()
}

/// The name stands in parentheses and may hold some itself; user and system time follow as fields 14 and 15.
#[cfg(any(target_os = "linux", target_os = "android"))]
pub(crate) fn parse_stat(stat: &str) -> Option<(String, Duration)> {
    /// `USER_HZ`, the same on every architecture the family builds for.
    const TICK: Duration = Duration::from_millis(10);
    let (head, fields) = stat.rsplit_once(") ")?;
    let (_, name) = head.split_once('(')?;
    let mut times = fields.split(' ').skip(11).map(str::parse::<u32>);
    let ticks = times.next()?.ok()? + times.next()?.ok()?;
    Some((name.to_string(), TICK * ticks))
}

#[cfg(windows)]
fn read() -> Vec<ThreadTime> {
    use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Thread32First, Thread32Next, TH32CS_SNAPTHREAD, THREADENTRY32,
    };

    let own = std::process::id();
    let mut threads = Vec::new();
    // SAFETY: the snapshot is valid until it is closed, and the entry carries its size as the API asks.
    unsafe {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0);
        if snapshot == INVALID_HANDLE_VALUE {
            return threads;
        }
        let mut entry = THREADENTRY32 {
            dwSize: size_of::<THREADENTRY32>() as u32,
            ..Default::default()
        };
        let mut more = Thread32First(snapshot, &raw mut entry);
        while more != 0 {
            if entry.th32OwnerProcessID == own {
                threads.extend(thread_time(entry.th32ThreadID));
            }
            more = Thread32Next(snapshot, &raw mut entry);
        }
        CloseHandle(snapshot);
    }
    threads
}

/// FILETIME counts 100 ns.
#[cfg(windows)]
pub(crate) fn duration_of(time: windows_sys::Win32::Foundation::FILETIME) -> Duration {
    let ticks = (u64::from(time.dwHighDateTime) << 32) | u64::from(time.dwLowDateTime);
    Duration::from_nanos(ticks * 100)
}

#[cfg(windows)]
fn thread_time(id: u32) -> Option<ThreadTime> {
    use windows_sys::Win32::Foundation::{CloseHandle, LocalFree, FILETIME};
    use windows_sys::Win32::System::Threading::{
        GetThreadDescription, GetThreadTimes, OpenThread, THREAD_QUERY_LIMITED_INFORMATION,
    };

    // SAFETY: the handle is checked and closed, and the description is NUL-terminated and freed as its page asks.
    unsafe {
        let thread = OpenThread(THREAD_QUERY_LIMITED_INFORMATION, 0, id);
        if thread.is_null() {
            return None;
        }
        let [mut began, mut ended, mut kernel, mut user] = [FILETIME::default(); 4];
        let timed = GetThreadTimes(
            thread,
            &raw mut began,
            &raw mut ended,
            &raw mut kernel,
            &raw mut user,
        ) != 0;
        let mut text = std::ptr::null_mut();
        let mut name = String::new();
        if GetThreadDescription(thread, &raw mut text) >= 0 && !text.is_null() {
            let length = (0..).take_while(|&i| *text.add(i) != 0).count();
            name = String::from_utf16_lossy(std::slice::from_raw_parts(text, length));
            LocalFree(text.cast());
        }
        CloseHandle(thread);
        timed.then(|| ThreadTime {
            id,
            name,
            cpu: duration_of(kernel) + duration_of(user),
        })
    }
}

#[cfg(not(any(target_os = "linux", target_os = "android", windows)))]
fn read() -> Vec<ThreadTime> {
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn thread(id: u32, name: &str, ms: u64) -> ThreadTime {
        ThreadTime {
            id,
            name: name.into(),
            cpu: Duration::from_millis(ms),
        }
    }

    #[test]
    fn threads_of_one_name_add_up_from_where_they_stood() {
        let mut times = ThreadTimes::since(vec![
            thread(1, "main", 500),
            thread(2, "pool", 100),
            thread(3, "idle", 40),
        ]);
        times.update(vec![
            thread(1, "main", 530),
            thread(2, "pool", 300),
            thread(3, "idle", 40),
            thread(4, "pool", 50),
        ]);
        // Thread 4 has ended by the next reading and still counts.
        times.update(vec![thread(1, "main", 540), thread(2, "pool", 310)]);
        let load = |name: &str, threads, ms| ThreadLoad {
            name: name.into(),
            threads,
            cpu: Duration::from_millis(ms),
        };
        assert_eq!(times.by_name(), [load("pool", 2, 260), load("main", 1, 40)]);
    }

    #[cfg(any(target_os = "linux", target_os = "android"))]
    #[test]
    fn a_stat_line_gives_the_name_and_both_times() {
        let stat = "4711 (a (b) c) S 1 2 3 0 -1 4194368 10 0 0 0 150 25 0 0 20 0 9 0 1 2 3\n";
        assert_eq!(
            parse_stat(stat),
            Some(("a (b) c".into(), Duration::from_millis(1750)))
        );
        assert_eq!(parse_stat("4711 (cut off) S 1 2 3"), None);
        assert_eq!(parse_stat(""), None);
    }

    #[cfg(any(target_os = "linux", target_os = "android", windows))]
    #[test]
    fn a_named_thread_that_computes_is_found_with_its_time() {
        let mut times = ThreadTimes::start();
        std::thread::Builder::new()
            .name("busy-thread".into())
            .spawn(move || {
                let began = Instant::now();
                while began.elapsed() < Duration::from_millis(400) {
                    std::hint::spin_loop();
                }
                times.refresh();
                let loads = times.by_name();
                let busy = loads.iter().find(|load| load.name == "busy-thread");
                let cpu = busy.unwrap_or_else(|| panic!("{loads:?}")).cpu;
                assert!(cpu > Duration::from_millis(50), "{loads:?}");
                assert!(
                    cpu <= times.elapsed + Duration::from_millis(20),
                    "{loads:?}"
                );
            })
            .unwrap()
            .join()
            .unwrap();
    }
}
