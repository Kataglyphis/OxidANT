//! The compute-shader ray tracer's core: BVHs built on the CPU, traversed by `shaders/tracer/bvh_traverse.slang`.
//! Layout, limits, build times and the kernel API: `../../../docs/tracer.md`.

pub mod build;
pub mod debug;
pub mod deform;
mod emitters;
pub mod geometry;
pub mod gpu;
pub mod job;
pub mod layers;
pub mod limits;
pub mod material;
pub mod modes;
pub mod query;
pub mod scene;
pub mod upload;

pub use kataglyphis_assets::bvh;

pub use build::{TraceBuildOptions, TraceProgress, TraceSceneBuilder, TraceStage};
pub use debug::{DebugHit, TraceDebugPass};
pub use gpu::{TraceGpuScene, TraceSceneInfo, TRACE_SCENE_GROUP};
pub use job::{RenderMode, TraceStatus, Tracer};
pub use limits::TraceLimitError;
pub use modes::{FurnaceSettings, TraceSettings};
pub use query::{TraceHit, TraceRay, NO_HIT};
pub use scene::{TraceScene, TraceStats};
pub use upload::{TraceUpload, UPLOAD_BYTES_PER_FRAME};

#[cfg(test)]
mod tests;

#[cfg(test)]
mod bvh_layout {
    use super::bvh::BvhNode;
    use crate::render::pod_layout::pod_layout;

    /// The upload writes words 0..4 to `tracerRecords` and 4..8 to `tracerNodeMax`, which `load_node` reads as
    /// (lo, first) and (hi, count); naga has no buffer struct to compare, so both halves are pinned here.
    #[test]
    fn bvh_node_halves_are_the_ones_load_node_reads() {
        let layout = pod_layout!(BvhNode {
            min,
            first,
            max,
            count
        });
        let offsets: Vec<(usize, usize)> = layout.fields.iter().map(|f| (f.1, f.2)).collect();
        assert_eq!(offsets, [(0, 12), (12, 4), (16, 12), (28, 4)]);
        assert_eq!(layout.size, 32);
        // Embedded, as a staged test binary runs where the Slang sources are not.
        let source = include_str!("../../../../../shaders/tracer/bvh_traverse.slang");
        let body = &source[source
            .find("BvhNode load_node(uint index)")
            .expect("load_node")..];
        let body = &body[..body.find("return node;").expect("load_node returns")];
        for line in [
            "float4 a = tracerRecords[index];",
            "float4 b = tracerNodeMax[index];",
            "node.lo = a.xyz;",
            "node.first = asuint(a.w);",
            "node.hi = b.xyz;",
            "node.count = asuint(b.w);",
        ] {
            assert!(
                body.lines().any(|l| l.trim() == line),
                "load_node lacks `{line}`"
            );
        }
        let upload = include_str!("upload.rs");
        assert!(
            upload.contains("halves(half, &b.records, &b.node_max)"),
            "half 0 must go to tracerRecords"
        );
    }
}
