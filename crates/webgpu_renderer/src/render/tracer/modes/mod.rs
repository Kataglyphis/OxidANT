//! The ray-traced and path-traced modes over the tracer's scene: settings, accumulation, dispatch plan and GPU passes.
//! What each mode computes and how it differs from the C++ engine: `../../../../docs/tracer.md` § The modes.

pub mod accumulation;
pub mod denoise;
pub mod dispatch;
pub mod passes;
// Moved to kataglyphis_render_core, which the C++ engine links without wgpu.
pub use kataglyphis_render_core::trace_settings as settings;

pub use accumulation::{cloud_shadow_shape, Accumulation, AccumulationKey};
pub use denoise::DenoiseFrame;
pub use dispatch::{plan, TraceDispatch, DISPATCH_SEGMENTS, TILE_SIZE};
pub use passes::{
    accumulation_bytes, accumulation_limit, AccumulationBuffer, AfterResolve, Kernel,
    TraceFrameUniforms, TraceLights, TraceResolve, TraceTileUniforms, TracedFrame, TracedPasses,
    TracedSources, KERNEL_GROUP_SIZE, TRACE_LIGHTS_GROUP,
};
pub use settings::{
    FurnaceSettings, TraceSettings, CLAMP_SAMPLE, FOCUS_DISTANCE, LENS_RADIUS, MAX_BOUNCES,
    SAMPLES_PER_PIXEL,
};
