//! What kind of GPU an adapter is, without wgpu: the WebGPU renderer classifies its adapter into it, the C++ engine
//! its Vulkan device, and both start at the quality preset `quality::for_adapter` picks for it.

/// What kind of GPU an adapter is, as far as its backend tells.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AdapterClass {
    Discrete,
    Integrated,
    Virtual,
    Cpu,
    #[default]
    Unknown,
}
