//! GPU bytes read back every frame without blocking: the CPU sees them a few frames late.

use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::Arc;

use bytemuck::Pod;

use crate::render::buffer_desc;

/// Map state of one slot, shared with the `map_async` callback.
const MAP_PENDING: u8 = 0;
const MAP_READY: u8 = 1;
const MAP_FAILED: u8 = 2;
/// Frame latency 2, plus a spare so an empty poll drops no frame.
pub(crate) const SLOTS: usize = 3;

struct Slot<F> {
    buffer: wgpu::Buffer,
    /// `Some` from [`ReadbackSlots::map`] until the poll that finds the map landed.
    in_flight: Option<InFlight<F>>,
}

struct InFlight<F> {
    state: Arc<AtomicU8>,
    bytes: wgpu::BufferAddress,
    frame: F,
}

/// Map-and-read buffers filled in turn, each in flight with what its frame `F` leaves for the landing.
pub(crate) struct ReadbackSlots<F> {
    slots: [Slot<F>; SLOTS],
    /// The slot after the last one mapped, so the ring advances in order.
    next: usize,
}

impl<F> ReadbackSlots<F> {
    pub(crate) fn new(device: &wgpu::Device, label: &str, bytes: wgpu::BufferAddress) -> Self {
        Self {
            slots: std::array::from_fn(|i| Slot {
                buffer: buffer_desc::readback(device, &format!("{label}_{i}"), bytes),
                in_flight: None,
            }),
            next: 0,
        }
    }

    /// A slot with no map outstanding; `None` while every one is in flight, as a dropped frame beats a stall.
    pub(crate) fn free(&self) -> Option<usize> {
        (0..SLOTS)
            .map(|offset| (self.next + offset) % SLOTS)
            .find(|&slot| self.slots[slot].in_flight.is_none())
    }

    pub(crate) fn buffer(&self, slot: usize) -> &wgpu::Buffer {
        &self.slots[slot].buffer
    }

    /// Starts mapping the first `bytes` of a free `slot`; call after the submit that writes them.
    pub(crate) fn map(&mut self, slot: usize, bytes: wgpu::BufferAddress, frame: F) {
        let state = Arc::new(AtomicU8::new(MAP_PENDING));
        let callback_state = Arc::clone(&state);
        let Slot { buffer, in_flight } = &mut self.slots[slot];
        buffer
            .slice(..bytes)
            .map_async(wgpu::MapMode::Read, move |result| {
                let code = if result.is_ok() {
                    MAP_READY
                } else {
                    MAP_FAILED
                };
                callback_state.store(code, Ordering::Release);
            });
        *in_flight = Some(InFlight {
            state,
            bytes,
            frame,
        });
        self.next = (slot + 1) % SLOTS;
    }

    /// Frees every slot whose map landed and hands `read` its frame and bytes, but none of a range that cannot be viewed.
    pub(crate) fn poll(&mut self, device: &wgpu::Device, mut read: impl FnMut(F, &[u8])) {
        // Never a waiting poll: the values are advisory and must not stall the frame.
        let _ = device.poll(wgpu::PollType::Poll);
        for Slot { buffer, in_flight } in &mut self.slots {
            let state = |map: &InFlight<F>| map.state.load(Ordering::Acquire);
            let Some(landed) = in_flight.take_if(|map| state(map) != MAP_PENDING) else {
                continue;
            };
            if state(&landed) == MAP_FAILED {
                continue;
            }
            if let Ok(view) = buffer.slice(..landed.bytes).get_mapped_range() {
                read(landed.frame, &view);
            }
            buffer.unmap();
        }
    }

    /// What each frame in flight leaves for its landing.
    pub(crate) fn frames(&mut self) -> impl Iterator<Item = &mut F> {
        let in_flight = self.slots.iter_mut().filter_map(|s| s.in_flight.as_mut());
        in_flight.map(|map| &mut map.frame)
    }
}

/// One GPU buffer copied out every frame; of what landed only the newest counts.
pub(crate) struct NewestReadback<F> {
    slots: ReadbackSlots<(u64, F)>,
    /// This frame's copy, if a slot was free for it.
    recorded: Option<(usize, wgpu::BufferAddress, F)>,
    /// The last readback started, and the newest one that landed or was dropped.
    sequence: u64,
    applied_sequence: u64,
}

impl<F> NewestReadback<F> {
    pub(crate) fn new(device: &wgpu::Device, label: &str, bytes: wgpu::BufferAddress) -> Self {
        Self {
            slots: ReadbackSlots::new(device, label, bytes),
            recorded: None,
            sequence: 0,
            applied_sequence: 0,
        }
    }

    /// Drops every readback in flight.
    pub(crate) fn forget(&mut self) {
        self.applied_sequence = self.sequence;
    }

    /// Copies the first `bytes` of `source` out with this frame, unless every slot is still in flight.
    pub(crate) fn record(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        source: &wgpu::Buffer,
        bytes: wgpu::BufferAddress,
        frame: F,
    ) {
        self.recorded = self.slots.free().map(|slot| (slot, bytes, frame));
        if let Some((slot, ..)) = self.recorded {
            encoder.copy_buffer_to_buffer(source, 0, self.slots.buffer(slot), 0, bytes);
        }
    }

    /// Starts this frame's readback and hands `read` the ones that landed; never blocks, call after submit.
    pub(crate) fn end_frame(&mut self, device: &wgpu::Device, mut read: impl FnMut(F, &[u8])) {
        self.start();
        let applied = &mut self.applied_sequence;
        self.slots.poll(device, |(sequence, frame), bytes| {
            if newer_readback(sequence, applied) {
                read(frame, bytes);
            }
        });
    }

    fn start(&mut self) {
        if let Some((slot, bytes, frame)) = self.recorded.take() {
            self.sequence += 1;
            self.slots.map(slot, bytes, (self.sequence, frame));
        }
    }
}

/// Whether a drained readback recorded at `sequence` is newer than the last applied one; if so
/// it becomes that one. Slots drain in index order, which after a wrap is not age order.
fn newer_readback(sequence: u64, applied: &mut u64) -> bool {
    let newer = sequence > *applied;
    if newer {
        *applied = sequence;
    }
    newer
}

/// The newest `T` that landed from a GPU buffer holding one.
pub(crate) struct ReadbackRing<T> {
    readback: NewestReadback<()>,
    latest: Option<T>,
}

impl<T: Pod> ReadbackRing<T> {
    const BYTES: wgpu::BufferAddress = std::mem::size_of::<T>() as wgpu::BufferAddress;

    pub(crate) fn new(device: &wgpu::Device, label: &str) -> Self {
        Self {
            readback: NewestReadback::new(device, label, Self::BYTES),
            latest: None,
        }
    }

    /// The newest value that landed, `None` until one does after [`Self::forget`].
    pub(crate) fn latest(&self) -> Option<T> {
        self.latest
    }

    /// Drops the value and every readback in flight.
    pub(crate) fn forget(&mut self) {
        self.readback.forget();
        self.latest = None;
    }

    /// Copies `source` out with this frame, unless every slot is still in flight.
    pub(crate) fn record(&mut self, encoder: &mut wgpu::CommandEncoder, source: &wgpu::Buffer) {
        self.readback.record(encoder, source, Self::BYTES, ());
    }

    /// Starts this frame's readback and takes any that landed; never blocks, call after submit.
    pub(crate) fn end_frame(&mut self, device: &wgpu::Device) {
        let latest = &mut self.latest;
        self.readback.end_frame(device, |(), bytes| {
            *latest = Some(*bytemuck::from_bytes(bytes));
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::context::GpuContext;

    /// Waits until every map outstanding has landed, which no frame does.
    fn land(gpu: &GpuContext) {
        let waited = gpu.device.poll(wgpu::PollType::wait_indefinitely());
        waited.expect("the maps land");
    }

    #[test]
    fn a_late_older_readback_never_overwrites_a_newer_one() {
        // After a wrap, slot 0 holds frame 4 and slot 2 frame 3; index order drains 4 first.
        let mut applied = 2;
        let drained_in_index_order = [4, 3];
        let applied_frames: Vec<u64> = drained_in_index_order
            .into_iter()
            .filter(|&sequence| newer_readback(sequence, &mut applied))
            .collect();
        assert_eq!(
            applied_frames,
            [4],
            "frame 3 must be skipped once frame 4 applied"
        );
        assert_eq!(applied, 4);
        assert!(
            !newer_readback(4, &mut applied),
            "the same frame never applies twice"
        );
    }

    #[test]
    fn a_frame_finds_no_slot_until_one_of_the_ring_lands_and_every_landing_is_read() {
        let Some(gpu) = GpuContext::headless_or_skip() else {
            return;
        };
        let mut slots = ReadbackSlots::new(&gpu.device, "readback_test", 4);
        for frame in 0..SLOTS {
            assert_eq!(slots.free(), Some(frame));
            slots.map(frame, 4, frame);
        }
        assert_eq!(slots.free(), None, "every slot is in flight");
        land(&gpu);
        let mut read = Vec::new();
        slots.poll(&gpu.device, |frame, bytes| read.push((frame, bytes.len())));
        assert_eq!(read, [(0, 4), (1, 4), (2, 4)]);
        assert_eq!(slots.free(), Some(0));
    }

    #[test]
    fn a_landed_range_that_cannot_be_viewed_goes_unread_and_frees_its_slot() {
        let Some(gpu) = GpuContext::headless_or_skip() else {
            return;
        };
        let mut slots = ReadbackSlots::new(&gpu.device, "readback_test", 8);
        let mut read = Vec::new();
        for (frame, viewed) in [4, 8, 4, 4, 4].into_iter().enumerate() {
            let slot = slots.free().expect("every slot has landed");
            assert_eq!(slot, frame % SLOTS, "the ring advances in order");
            slots.map(slot, 4, frame);
            // Past the four bytes mapped, which wgpu refuses to view.
            slots.slots[slot].in_flight.as_mut().unwrap().bytes = viewed;
            land(&gpu);
            slots.poll(&gpu.device, |frame, _| read.push(frame));
        }
        assert_eq!(
            read,
            [0, 2, 3, 4],
            "the last one maps the lost one's buffer"
        );
        assert_eq!(slots.frames().count(), 0);
    }

    #[test]
    fn forgetting_drops_what_is_in_flight_and_takes_the_next_frame() {
        let Some(gpu) = GpuContext::headless_or_skip() else {
            return;
        };
        let source = buffer_desc::storage_src(&gpu.device, "readback_test_source", 4);
        let mut readback = NewestReadback::new(&gpu.device, "readback_test", 4);
        let mut read = Vec::new();
        for (frame, forget) in [("old scene", true), ("new scene", false)] {
            let mut encoder = gpu.device.create_command_encoder(&Default::default());
            readback.record(&mut encoder, &source, 4, frame);
            gpu.queue.submit(Some(encoder.finish()));
            // Not `end_frame`, whose poll could already take a map that lands at once.
            readback.start();
            if forget {
                readback.forget();
            }
            land(&gpu);
            readback.end_frame(&gpu.device, |frame, _| read.push(frame));
        }
        assert_eq!(read, ["new scene"]);
    }
}
