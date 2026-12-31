//! This renderer's GPU memory as wgpu's own allocator reports it, for the profiler's Memory tab. Vulkan and Direct3D 12
//! report; Metal and a browser do not. No backend tells the card's size or what other programs hold.

use std::collections::BTreeMap;

/// How many kinds the largest list keeps.
const LARGEST: usize = 12;
/// A report copies the name of every allocation, so it is read this seldom.
const PERIOD_S: f64 = 1.0;

/// One report, in bytes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GpuMemory {
    /// What buffers and textures use.
    pub allocated: u64,
    /// What the driver gave wgpu for them, in blocks that fill over time.
    pub reserved: u64,
    pub allocations: usize,
    pub blocks: usize,
    /// The largest kinds first: a label without its number, and the bytes of all that carry it.
    pub largest: Vec<(String, u64)>,
}

impl GpuMemory {
    /// `None` where wgpu's backend reports nothing.
    pub fn read(device: &wgpu::Device) -> Option<Self> {
        let report = device.generate_allocator_report()?;
        let named = report.allocations.iter().map(|a| (a.name.as_str(), a.size));
        Some(Self {
            allocated: report.total_allocated_bytes,
            reserved: report.total_reserved_bytes,
            allocations: report.allocations.len(),
            blocks: report.blocks.len(),
            largest: largest_kinds(named),
        })
    }
}

/// The bytes of each kind of label, the largest first and equal ones by name.
fn largest_kinds<'a>(named: impl Iterator<Item = (&'a str, u64)>) -> Vec<(String, u64)> {
    let mut kinds: BTreeMap<&str, u64> = BTreeMap::new();
    for (name, bytes) in named {
        *kinds.entry(kind_of(name)).or_default() += bytes;
    }
    let mut kinds: Vec<(String, u64)> = kinds
        .into_iter()
        .map(|(kind, bytes)| (kind.to_owned(), bytes))
        .collect();
    kinds.sort_by_key(|(_, bytes)| std::cmp::Reverse(*bytes));
    kinds.truncate(LARGEST);
    kinds
}

/// `vertices` of `vertices_12_lod_1`: a label up to its first number.
fn kind_of(name: &str) -> &str {
    let end = name.find(|c: char| c.is_ascii_digit());
    let kind = name[..end.unwrap_or(name.len())].trim_end_matches(['_', ' ']);
    if kind.is_empty() {
        name
    } else {
        kind
    }
}

/// The last report, read again once a second while someone looks at it.
#[derive(Debug, Default)]
pub struct MemoryMeter {
    read_at_s: Option<f64>,
    last: Option<GpuMemory>,
}

impl MemoryMeter {
    /// The report to show at `now_s`; `None` while nobody looks, or where wgpu reports nothing.
    pub fn follow(
        &mut self,
        looked_at: bool,
        now_s: f64,
        read: impl FnOnce() -> Option<GpuMemory>,
    ) -> Option<GpuMemory> {
        if !looked_at {
            *self = Self::default();
            return None;
        }
        // A clock that steps back reads again too.
        let fresh = self
            .read_at_s
            .is_some_and(|at| (0.0..PERIOD_S).contains(&(now_s - at)));
        if !fresh {
            self.read_at_s = Some(now_s);
            self.last = read();
        }
        self.last.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_that_differ_by_a_number_are_one_kind_and_the_largest_comes_first() {
        let named = [
            ("vertices_0", 10),
            ("indices_0_lod_1", 7),
            ("vertices_12", 30),
            ("shadow_map", 40),
            ("indices_3", 33),
            ("2D", 1),
        ];
        let kinds = largest_kinds(named.into_iter());
        let expected = [
            ("indices", 40),
            ("shadow_map", 40),
            ("vertices", 40),
            ("2D", 1),
        ];
        let kinds: Vec<(&str, u64)> = kinds.iter().map(|(k, b)| (k.as_str(), *b)).collect();
        assert_eq!(kinds, expected);
        let many: Vec<String> = ('a'..='z').map(String::from).collect();
        let kinds = largest_kinds(
            many.iter()
                .zip(0..)
                .map(|(name, bytes)| (name.as_str(), bytes)),
        );
        assert_eq!(kinds.len(), LARGEST);
        assert_eq!(kinds[0], ("z".to_owned(), 25));
    }

    #[test]
    fn a_report_is_read_once_a_second_and_only_while_looked_at() {
        let mut meter = MemoryMeter::default();
        let mut reads = 0;
        let mut follow = |looked_at, now_s| {
            let read = || {
                reads += 1;
                Some(GpuMemory {
                    allocated: reads,
                    ..GpuMemory::default()
                })
            };
            meter
                .follow(looked_at, now_s, read)
                .map(|memory| memory.allocated)
        };
        assert_eq!(follow(false, 0.0), None);
        assert_eq!(follow(true, 0.1), Some(1));
        assert_eq!(follow(true, 1.0), Some(1));
        assert_eq!(follow(true, 1.2), Some(2));
        assert_eq!(follow(true, 0.5), Some(3), "a clock that steps back");
        assert_eq!(follow(false, 0.6), None);
        assert_eq!(follow(true, 0.7), Some(4), "looked at again");
    }

    /// On Vulkan a buffer of a megabyte shows in the total and under its label.
    #[test]
    fn a_new_buffer_shows_in_the_report() {
        let Some(gpu) = crate::GpuContext::headless_or_skip() else {
            return;
        };
        let Some(before) = GpuMemory::read(&gpu.device) else {
            assert_ne!(gpu.adapter_info.backend, wgpu::Backend::Vulkan);
            return;
        };
        let bytes = 1 << 20;
        let buffer = crate::render::buffer_desc::uniform(&gpu.device, "memory_probe_7", bytes);
        let after = GpuMemory::read(&gpu.device).expect("reported before");
        assert!(after.allocated >= before.allocated + bytes);
        assert!(after.reserved >= after.allocated);
        assert_eq!(after.allocations, before.allocations + 1);
        assert!(after.blocks > 0);
        let probe = after
            .largest
            .iter()
            .find(|(kind, _)| kind == "memory_probe");
        assert!(probe.is_some_and(|(_, size)| *size >= bytes), "{after:?}");
        drop(buffer);
    }
}
