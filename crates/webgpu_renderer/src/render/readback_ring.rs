//! A small GPU value read back every frame without blocking: the CPU sees it a few frames late.

use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::Arc;

use bytemuck::Pod;

use crate::render::buffer_desc;
use crate::render::occlusion::newer_readback;

/// Map state of one slot, shared with the `map_async` callback.
const MAP_PENDING: u8 = 0;
const MAP_READY: u8 = 1;
const MAP_FAILED: u8 = 2;
/// Frame latency 2, plus a spare so an empty poll drops no frame.
const SLOTS: usize = 3;

struct Slot {
    buffer: wgpu::Buffer,
    map_state: Option<Arc<AtomicU8>>,
    generation: u64,
    sequence: u64,
}

/// The newest `T` that landed from a GPU buffer holding one.
pub(crate) struct ReadbackRing<T> {
    slots: Vec<Slot>,
    /// The slot this frame copied into, if one was free.
    recorded: Option<usize>,
    generation: u64,
    sequence: u64,
    applied_sequence: u64,
    latest: Option<T>,
}

impl<T: Pod> ReadbackRing<T> {
    const BYTES: wgpu::BufferAddress = std::mem::size_of::<T>() as wgpu::BufferAddress;

    pub(crate) fn new(device: &wgpu::Device, label: &str) -> Self {
        let slots = (0..SLOTS)
            .map(|i| Slot {
                buffer: buffer_desc::readback(device, &format!("{label}_{i}"), Self::BYTES),
                map_state: None,
                generation: 0,
                sequence: 0,
            })
            .collect();
        Self {
            slots,
            recorded: None,
            generation: 0,
            sequence: 0,
            applied_sequence: 0,
            latest: None,
        }
    }

    /// The newest value that landed, `None` until one does after [`Self::forget`].
    pub(crate) fn latest(&self) -> Option<T> {
        self.latest
    }

    /// Drops the value and every readback in flight.
    pub(crate) fn forget(&mut self) {
        self.generation += 1;
        self.latest = None;
    }

    /// Copies `source` out with this frame, unless every slot is still in flight.
    pub(crate) fn record(&mut self, encoder: &mut wgpu::CommandEncoder, source: &wgpu::Buffer) {
        self.recorded = self.slots.iter().position(|slot| slot.map_state.is_none());
        if let Some(index) = self.recorded {
            encoder.copy_buffer_to_buffer(source, 0, &self.slots[index].buffer, 0, Self::BYTES);
        }
    }

    /// Starts this frame's readback and takes any that landed; never blocks, call after submit.
    pub(crate) fn end_frame(&mut self, device: &wgpu::Device) {
        if let Some(index) = self.recorded.take() {
            let state = Arc::new(AtomicU8::new(MAP_PENDING));
            let callback_state = Arc::clone(&state);
            self.slots[index]
                .buffer
                .slice(..)
                .map_async(wgpu::MapMode::Read, move |result| {
                    let code = if result.is_ok() {
                        MAP_READY
                    } else {
                        MAP_FAILED
                    };
                    callback_state.store(code, Ordering::Release);
                });
            self.sequence += 1;
            let slot = &mut self.slots[index];
            slot.map_state = Some(state);
            slot.generation = self.generation;
            slot.sequence = self.sequence;
        }
        // Never a waiting poll: the value is advisory and must not stall the frame.
        let _ = device.poll(wgpu::PollType::Poll);
        for index in 0..self.slots.len() {
            self.drain(index);
        }
    }

    fn drain(&mut self, index: usize) {
        let slot = &mut self.slots[index];
        let Some(state) = slot.map_state.as_ref() else {
            return;
        };
        match state.load(Ordering::Acquire) {
            MAP_READY => {
                let value = slot
                    .buffer
                    .slice(..)
                    .get_mapped_range()
                    .map(|view| *bytemuck::from_bytes::<T>(&view))
                    .ok();
                slot.buffer.unmap();
                slot.map_state = None;
                let current = slot.generation == self.generation;
                if current && newer_readback(slot.sequence, &mut self.applied_sequence) {
                    self.latest = value.or(self.latest);
                }
            }
            MAP_FAILED => slot.map_state = None,
            _ => {}
        }
    }
}
