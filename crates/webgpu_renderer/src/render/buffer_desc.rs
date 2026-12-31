//! `wgpu::BufferDescriptor` constructors, one per usage shape, so label and size stay visible.
//! The two odd shapes (`histogram.rs`'s exposure buffer, `occlusion.rs`'s instances) stay literals.

/// A uniform buffer: `UNIFORM | COPY_DST`.
pub fn uniform(device: &wgpu::Device, label: &str, size: wgpu::BufferAddress) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

/// A host-written storage buffer: `STORAGE | COPY_DST`.
pub fn storage_dst(device: &wgpu::Device, label: &str, size: wgpu::BufferAddress) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

/// A GPU-written storage buffer that is later copied out: `STORAGE | COPY_SRC`.
pub fn storage_src(device: &wgpu::Device, label: &str, size: wgpu::BufferAddress) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    })
}

/// A buffer of `count` items written in place, or of one zeroed item for none: wgpu panics slicing an empty buffer.
pub fn filled<T: bytemuck::Pod>(
    device: &wgpu::Device,
    label: &str,
    usage: wgpu::BufferUsages,
    (count, items): (usize, impl Iterator<Item = T>),
) -> wgpu::Buffer {
    // Items copied at once; a whole mesh would stand in memory twice.
    const BLOCK: usize = 1024;
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size: (count.max(1) * std::mem::size_of::<T>()) as wgpu::BufferAddress,
        usage,
        mapped_at_creation: true,
    });
    let mut mapped = buffer
        .get_mapped_range_mut(..)
        .expect("a buffer mapped at creation");
    let mut items = items.take(count);
    let mut block = Vec::with_capacity(BLOCK.min(count));
    let mut start = 0;
    loop {
        block.clear();
        block.extend(items.by_ref().take(BLOCK));
        if block.is_empty() {
            break;
        }
        let bytes: &[u8] = bytemuck::cast_slice(&block);
        mapped
            .slice(start..start + bytes.len())
            .copy_from_slice(bytes);
        start += bytes.len();
    }
    drop(mapped);
    buffer.unmap();
    buffer
}

/// A vertex buffer the host writes anew each frame: `VERTEX | COPY_DST`.
pub fn vertex_dst(device: &wgpu::Device, label: &str, size: wgpu::BufferAddress) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size,
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

/// A host-mappable readback buffer: `COPY_DST | MAP_READ`.
pub fn readback(device: &wgpu::Device, label: &str, size: wgpu::BufferAddress) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    })
}

/// A timestamp/occlusion query resolve target: `QUERY_RESOLVE | COPY_SRC`.
pub fn query_resolve(
    device: &wgpu::Device,
    label: &str,
    size: wgpu::BufferAddress,
) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size,
        usage: wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    })
}

/// Per-draw arguments a compute pass writes and indirect draws read: `STORAGE | INDIRECT | COPY_SRC`.
pub fn indirect_args(
    device: &wgpu::Device,
    label: &str,
    size: wgpu::BufferAddress,
) -> wgpu::Buffer {
    indirect(device, label, size, wgpu::BufferUsages::empty())
}

/// [`indirect_args`] that the host resets each frame: `COPY_DST` as well.
pub fn indirect_args_dst(
    device: &wgpu::Device,
    label: &str,
    size: wgpu::BufferAddress,
) -> wgpu::Buffer {
    indirect(device, label, size, wgpu::BufferUsages::COPY_DST)
}

fn indirect(
    device: &wgpu::Device,
    label: &str,
    size: wgpu::BufferAddress,
    more: wgpu::BufferUsages,
) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size,
        usage: wgpu::BufferUsages::STORAGE
            | wgpu::BufferUsages::INDIRECT
            | wgpu::BufferUsages::COPY_SRC
            | more,
        mapped_at_creation: false,
    })
}

/// GPU counters cleared each frame and copied out: `STORAGE | COPY_DST | COPY_SRC`.
pub fn storage_counters(
    device: &wgpu::Device,
    label: &str,
    size: wgpu::BufferAddress,
) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size,
        usage: wgpu::BufferUsages::STORAGE
            | wgpu::BufferUsages::COPY_DST
            | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    })
}

/// An occlusion query resolve target a compute pass reads: `QUERY_RESOLVE | STORAGE | COPY_SRC`.
pub fn query_resolve_storage(
    device: &wgpu::Device,
    label: &str,
    size: wgpu::BufferAddress,
) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size,
        usage: wgpu::BufferUsages::QUERY_RESOLVE
            | wgpu::BufferUsages::STORAGE
            | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    })
}
