//! The renderer's frame as a render graph: the passes this frame's settings record, what each reads and writes,
//! and the size-dependent targets the transient pool backs. Rows are added in a valid record order, which the
//! graph's tie-break keeps, so a frame records its passes as before the graph ordered them.

#[cfg(test)]
mod tests;

use super::cloud_pass::CLOUD_FORMAT;
use super::deferred::{RasterPath, GBUFFER_FORMATS};
use super::targets::DEPTH_SPREAD_FORMAT;
use super::{DEPTH_FORMAT, HDR_FORMAT, MSAA_SAMPLE_COUNT};
#[cfg(test)]
use crate::render::gpu_timing::TimedPass;
use crate::render::graph::{
    CompiledGraph, FrameGraph, GraphError, PassDesc, Resource, TextureDesc,
};
use crate::render::motion::MOTION_FORMAT;
use crate::render::reflections::{lit_levels, nearest_levels, NEAREST_FORMAT};
use crate::render::ssao::AO_FORMAT;
use crate::render::tracer::RenderMode;
use Resource::*;

/// One row of the frame graph, each recorded by its own `ForwardRenderer` method.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(super) enum FramePass {
    DrawCull,
    ShadowCascades,
    CloudShadow,
    FogVolume,
    Forward,
    DepthResolve,
    GBuffer,
    TracedOcclusion,
    DeferredLighting,
    OcclusionCull,
    RayTrace,
    PathTrace,
    TraceResolve,
    Histogram,
    ExposureReduce,
    CloudNoise,
    Clouds,
    Temporal,
    Particles,
    Bloom,
    Ssao,
    Tonemap,
    Fxaa,
}

impl FramePass {
    /// The row's name in the graph and its errors.
    pub(super) fn name(self) -> &'static str {
        match self {
            FramePass::DrawCull => "draw_cull",
            FramePass::ShadowCascades => "shadow",
            FramePass::CloudShadow => "cloud_shadow",
            FramePass::FogVolume => "fog_volume",
            FramePass::Forward => "forward+sky",
            FramePass::DepthResolve => "depth_resolve",
            FramePass::GBuffer => "gbuffer",
            FramePass::TracedOcclusion => "traced_occlusion",
            FramePass::DeferredLighting => "deferred_lighting+sky",
            FramePass::OcclusionCull => "occlusion_cull",
            FramePass::RayTrace => "ray_trace",
            FramePass::PathTrace => "path_trace",
            FramePass::TraceResolve => "trace_resolve",
            FramePass::Histogram => "histogram",
            FramePass::ExposureReduce => "exposure_reduce",
            FramePass::CloudNoise => "cloud_noise",
            FramePass::Clouds => "clouds",
            FramePass::Temporal => "temporal",
            FramePass::Particles => "particles",
            FramePass::Bloom => "bloom",
            FramePass::Ssao => "ssao",
            FramePass::Tonemap => "tonemap",
            FramePass::Fxaa => "fxaa",
        }
    }

    /// The profiler's scopes this row opens: the shadow row's cascades and cube faces apart, the traced kernel's span
    /// through the resolve, which opens none; the depth resolve and the one-off noise are untimed.
    #[cfg(test)]
    fn timed(self) -> &'static [TimedPass] {
        match self {
            FramePass::DrawCull => &[TimedPass::DrawCull],
            FramePass::ShadowCascades => &[TimedPass::ShadowCascades, TimedPass::PunctualShadows],
            FramePass::CloudShadow => &[TimedPass::CloudShadow],
            FramePass::FogVolume => &[TimedPass::FogVolume],
            FramePass::Forward => &[TimedPass::Forward],
            FramePass::GBuffer => &[TimedPass::GBuffer],
            FramePass::TracedOcclusion => &[TimedPass::TracedOcclusion],
            FramePass::DeferredLighting => &[TimedPass::DeferredLighting, TimedPass::Reflections],
            FramePass::OcclusionCull => &[TimedPass::OcclusionCull],
            FramePass::RayTrace => &[TimedPass::RayTrace],
            FramePass::PathTrace => &[TimedPass::PathTrace],
            FramePass::Histogram => &[TimedPass::Histogram],
            FramePass::ExposureReduce => &[TimedPass::ExposureReduce],
            FramePass::Clouds => &[TimedPass::Clouds],
            FramePass::Temporal => &[TimedPass::Temporal],
            FramePass::Particles => &[TimedPass::Particles],
            FramePass::Bloom => &[TimedPass::Bloom],
            FramePass::Ssao => &[TimedPass::Ssao],
            FramePass::Tonemap => &[TimedPass::Tonemap],
            FramePass::Fxaa => &[TimedPass::Fxaa],
            FramePass::TraceResolve | FramePass::DepthResolve | FramePass::CloudNoise => &[],
        }
    }
}

/// How the clouds run this frame.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(super) struct CloudShape {
    /// The march writes a half-resolution target the upsample fills the full one from.
    pub(super) half: bool,
    /// The noise volume still has to be filled.
    pub(super) noise: bool,
    /// The cloud-shadow map is baked this frame, before every pass that lights the scene reads it.
    pub(super) shadow: bool,
}

/// Everything that decides a frame's passes and targets.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(super) struct FrameConfig {
    /// The scene targets' size: the output's at render scale.
    pub(super) size: (u32, u32),
    /// The output's size, which the temporal mean has, the tonemap upsamples to and FXAA filters at.
    pub(super) output_size: (u32, u32),
    /// The tonemap's target format, which FXAA's input shares.
    pub(super) output_format: wgpu::TextureFormat,
    /// The drawn mode, which rasters while a traced pick's scene is not ready.
    pub(super) mode: RenderMode,
    /// Read only while the frame rasters.
    pub(super) path: RasterPath,
    pub(super) clouds: Option<CloudShape>,
    /// Something shadows the fog, so its volume is filled; from the cascades, also on a ray-traced frame.
    pub(super) fog: bool,
    pub(super) bloom: bool,
    pub(super) ssao: bool,
    /// Rays find the sun's or the sky's share of the light; only a deferred frame that rasters.
    pub(super) traced_shares: bool,
    /// SSAO also finds where the hidden light came from; read only with `ssao`.
    pub(super) bent: bool,
    /// The deferred path's surfaces mirror the picture; no other frame reads it.
    pub(super) reflections: bool,
    /// The exposure is reduced for bloom and the tonemap; a debug view reads none, and leaves it as it was.
    pub(super) exposure: bool,
    /// Auto exposure builds the histogram; manual exposure only reduces.
    pub(super) histogram: bool,
    pub(super) occlusion: bool,
    /// Raster draws transmissive surfaces, after a copy of the lit picture they show what lies behind them from.
    pub(super) glass: bool,
    /// The picture joins the mean of the last frames' before the post chain reads it.
    pub(super) temporal: bool,
    /// Something moved by itself since the last mean, so the temporal pass draws the motion picture first.
    pub(super) motion: bool,
    /// The scene has a particle emitter.
    pub(super) particles: bool,
    pub(super) fxaa: bool,
}

impl FrameConfig {
    /// The forward path's full-resolution march reads the MSAA depth spread; no other frame has one.
    fn spread(&self) -> bool {
        !self.mode.is_traced()
            && self.path == RasterPath::Forward
            && self.clouds.is_some_and(|clouds| !clouds.half)
    }

    /// The mean of a forward frame below the output's size reads each MSAA sample at its own place.
    pub(super) fn keeps_samples(&self) -> bool {
        self.temporal
            && !self.mode.is_traced()
            && self.path == RasterPath::Forward
            && self.size != self.output_size
    }

    /// What the exposure, bloom and the tonemap read: the scene's picture, or the mean it joined.
    fn picture(&self) -> Resource {
        if self.temporal {
            Smoothed
        } else {
            HdrColor
        }
    }

    /// [`Self::picture`] with everything that is drawn over it, which its readers wait for.
    fn finished_picture(&self) -> Vec<Resource> {
        let mut picture = vec![self.picture()];
        if self.particles {
            picture.push(Particles);
        }
        picture
    }

    /// [`Self::picture`]'s size.
    fn picture_size(&self) -> (u32, u32) {
        if self.temporal {
            self.output_size
        } else {
            self.size
        }
    }

    /// The clouds, which bloom and the tonemap composite unless the mean took them in.
    fn composited(&self) -> Option<Resource> {
        (self.clouds.is_some() && !self.temporal).then_some(CloudColor)
    }
}

/// The frame's passes in record order and the compiled graph behind them.
pub(super) struct FramePlan {
    pub(super) passes: Vec<FramePass>,
    pub(super) graph: CompiledGraph,
}

impl FramePlan {
    pub(super) fn runs(&self, pass: FramePass) -> bool {
        self.passes.contains(&pass)
    }
}

type Row = (FramePass, Vec<Resource>, Vec<Resource>);

/// Compiles `config`'s frame: the rows it records, ordered, and the transient slots behind its targets.
pub(super) fn plan(config: &FrameConfig) -> Result<FramePlan, GraphError> {
    let rows = rows(config);
    let mut graph = FrameGraph::new();
    for (pass, reads, writes) in &rows {
        graph.add_pass(PassDesc {
            name: pass.name(),
            reads,
            writes,
        });
    }
    declare_resources(&mut graph, config);
    let compiled = graph.compile()?;
    Ok(FramePlan {
        passes: compiled.order.iter().map(|&row| rows[row].0).collect(),
        graph: compiled,
    })
}

/// Every row `config` records, in record order.
fn rows(config: &FrameConfig) -> Vec<Row> {
    let mut rows = if config.mode.is_traced() {
        traced_rows(config)
    } else {
        raster_rows(config)
    };
    // Before the exposure, as in the C++ engine: the temporal mean takes the clouds in.
    if let Some(clouds) = config.clouds {
        rows.extend(cloud_rows(clouds, config.spread()));
    }
    if config.temporal {
        rows.push(temporal_row(config));
    }
    if config.particles {
        rows.push(particle_row(config));
    }
    if config.histogram {
        rows.push((
            FramePass::Histogram,
            config.finished_picture(),
            vec![Histogram],
        ));
    }
    let bins = if config.histogram {
        vec![Histogram]
    } else {
        vec![]
    };
    if config.exposure {
        rows.push((FramePass::ExposureReduce, bins, vec![Exposure]));
    }
    rows.extend(post_rows(config));
    rows
}

/// The noise and the cloud-shadow bake on a frame that bakes, before the scene passes that read the map.
fn cloud_shadow_rows(config: &FrameConfig) -> Vec<Row> {
    let Some(clouds) = config.clouds.filter(|clouds| clouds.shadow) else {
        return Vec::new();
    };
    let mut rows = Vec::new();
    if clouds.noise {
        rows.push((FramePass::CloudNoise, vec![], vec![NoiseVolume]));
    }
    rows.push((FramePass::CloudShadow, vec![NoiseVolume], vec![CloudShadow]));
    rows
}

/// What a pass that lights the scene reads of the clouds: the map, on a frame that bakes it.
fn cloud_shadow_reads(config: &FrameConfig) -> &'static [Resource] {
    if config.clouds.is_some_and(|clouds| clouds.shadow) {
        &[CloudShadow]
    } else {
        &[]
    }
}

/// The cascades, and the draw cull their casters come from.
fn cascade_rows() -> [Row; 2] {
    [
        (FramePass::DrawCull, vec![], vec![DrawArgs]),
        (FramePass::ShadowCascades, vec![DrawArgs], vec![ShadowMap]),
    ]
}

/// The fog's volume, filled from everything that shadows the Sun.
fn fog_row(config: &FrameConfig) -> Option<Row> {
    let reads = [&[ShadowMap][..], cloud_shadow_reads(config)].concat();
    config
        .fog
        .then(|| (FramePass::FogVolume, reads, vec![FogVolume]))
}

/// What a pass that draws into the picture reads of what the air does to the light: the clouds' shadow and the fog.
fn air_reads(config: &FrameConfig) -> Vec<Resource> {
    let fog: &[Resource] = if config.fog { &[FogVolume] } else { &[] };
    [cloud_shadow_reads(config), fog].concat()
}

/// The draw cull, the shadow cascades, the path's scene passes with SSAO before their lighting, and the occlusion cull.
fn raster_rows(config: &FrameConfig) -> Vec<Row> {
    let mut rows = Vec::from(cascade_rows());
    rows.extend(cloud_shadow_rows(config));
    rows.extend(fog_row(config));
    let air = air_reads(config);
    // SSAO scales the ambient light only, so its occlusion exists before the pass that lights the scene.
    let (ambient, raw): (&[Resource], &[Resource]) = match (config.ssao, config.bent) {
        (false, _) => (&[], &[]),
        (true, false) => (&[Ambient], &[AmbientRaw]),
        (true, true) => (&[Ambient, HiddenWay], &[AmbientRaw, HiddenWayRaw]),
    };
    if config.path == RasterPath::Deferred {
        let gbuffer = [
            GBufferNormal,
            GBufferAlbedo,
            GBufferMaterial,
            GBufferDielectric,
        ];
        rows.push((
            FramePass::GBuffer,
            vec![DrawArgs],
            [&gbuffer[..], &[Depth]].concat(),
        ));
        let mut shares: &[Resource] = &[];
        if config.traced_shares {
            shares = &[TracedShares];
            rows.push((FramePass::TracedOcclusion, vec![Depth], shares.to_vec()));
        }
        if config.ssao {
            rows.push((FramePass::Ssao, vec![Depth], [raw, ambient].concat()));
        }
        let scene = [Depth, ShadowMap, DrawArgs];
        let reads = [&gbuffer[..], &scene, shares, ambient, &air].concat();
        // One row, as the picture has one writer: the pyramids are filled from it, and it is finished from them.
        let pyramids: &[Resource] = if config.reflections {
            &[NearestDepths, LitLevels]
        } else {
            &[]
        };
        let behind: &[Resource] = if config.glass {
            &[SceneBehind, GlassDepth]
        } else {
            &[]
        };
        let writes = [&[HdrColor][..], pyramids, behind].concat();
        rows.push((FramePass::DeferredLighting, reads, writes));
    } else {
        if config.ssao {
            // Its own depth prepass: the forward pass shades as it draws, before any depth of its own exists.
            let writes = [&[PrepassDepth][..], raw, ambient].concat();
            rows.push((FramePass::Ssao, vec![DrawArgs], writes));
        }
        let mut writes = vec![HdrMsaa, HdrColor, DepthMsaa];
        let reads = [&[ShadowMap, DrawArgs][..], ambient, &air].concat();
        let resolved = [Depth, DepthSpread];
        if config.glass {
            // Resolved between the opaque draws and the glass, whose depth is nobody else's.
            writes.extend(resolved);
            writes.push(SceneBehind);
            rows.push((FramePass::Forward, reads, writes));
        } else {
            rows.push((FramePass::Forward, reads, writes));
            let writes = Vec::from(resolved);
            rows.push((FramePass::DepthResolve, vec![DepthMsaa], writes));
        }
    }
    if config.occlusion {
        rows.push((FramePass::OcclusionCull, vec![Depth], vec![Visibility]));
    }
    rows
}

/// The kernel into the accumulation, and the resolve of it, with the sky the rays missed, into the HDR target and the
/// primary hit's depth; before them the cascades, when they shadow the fog.
fn traced_rows(config: &FrameConfig) -> Vec<Row> {
    let kernel = if config.mode == RenderMode::PathTraced {
        FramePass::PathTrace
    } else {
        FramePass::RayTrace
    };
    let mut rows = Vec::new();
    if config.fog {
        rows.extend(cascade_rows());
    }
    rows.extend(cloud_shadow_rows(config));
    rows.extend(fog_row(config));
    let air = air_reads(config);
    rows.extend([
        (kernel, air.clone(), vec![Accumulation]),
        (
            FramePass::TraceResolve,
            [&[Accumulation][..], &air].concat(),
            vec![HdrColor, Depth],
        ),
    ]);
    rows
}

/// The noise on the first cloud frame, unless the shadow bake filled it, then the march to the scene depth.
fn cloud_rows(clouds: CloudShape, spread: bool) -> Vec<Row> {
    let mut rows = Vec::new();
    if clouds.noise && !clouds.shadow {
        rows.push((FramePass::CloudNoise, vec![], vec![NoiseVolume]));
    }
    let mut reads = vec![Depth, NoiseVolume];
    if spread {
        reads.push(DepthSpread);
    }
    let mut writes = vec![CloudColor];
    if clouds.half {
        writes.push(CloudHalf);
    }
    rows.push((FramePass::Clouds, reads, writes));
    rows
}

/// The picture and its clouds into the mean. It names neither the history nor the exposure as read: it wants the last
/// frame's of both, which this row and the reduce behind it write anew.
fn temporal_row(config: &FrameConfig) -> Row {
    let mut reads = vec![HdrColor, Depth];
    if config.clouds.is_some() {
        reads.push(CloudColor);
    }
    if config.keeps_samples() {
        reads.push(HdrMsaa);
    }
    let mut writes = vec![Smoothed, History];
    if config.motion {
        writes.extend([Motion, MotionDepth]);
    }
    (FramePass::Temporal, reads, writes)
}

/// The particles into the picture that is there, behind the mean, so that none enters the history.
fn particle_row(config: &FrameConfig) -> Row {
    let mut reads = vec![config.picture(), Depth];
    if config.fog {
        reads.push(FogVolume);
    }
    (FramePass::Particles, reads, vec![Particles])
}

/// Bloom and the tonemap of everything before it, through FXAA when the frame filters.
fn post_rows(config: &FrameConfig) -> Vec<Row> {
    let mut rows = Vec::new();
    let mut tonemap_reads = config.finished_picture();
    if config.exposure {
        tonemap_reads.push(Exposure);
    }
    tonemap_reads.extend(config.composited());
    if config.bloom {
        let reads = tonemap_reads.clone();
        rows.push((FramePass::Bloom, reads, vec![Bloom, BloomScratch]));
        tonemap_reads.push(Bloom);
    }
    let tonemapped = if config.fxaa { Tonemapped } else { Output };
    rows.push((FramePass::Tonemap, tonemap_reads, vec![tonemapped]));
    if config.fxaa {
        rows.push((FramePass::Fxaa, vec![Tonemapped], vec![Output]));
    }
    rows
}

/// What the frame keeps or reads back afterwards, and the transient targets at their sizes.
fn declare_resources(graph: &mut FrameGraph<'_>, config: &FrameConfig) {
    graph.import(NoiseVolume);
    graph.import(CloudShadow);
    // The test and diagnostic readbacks read HDR, depth and clouds after the frame.
    for kept in [
        Output,
        Visibility,
        Accumulation,
        NoiseVolume,
        CloudShadow,
        HdrColor,
        Smoothed,
        History,
        Depth,
        CloudColor,
    ] {
        graph.export(kept);
    }
    let sizes = (config.size, config.picture_size(), config.output_size);
    let targets = transient_targets(sizes, config.output_format);
    for (resource, desc) in targets {
        graph.transient(resource, desc);
    }
}

/// Every target the pool may back, by resource; a frame allocates only those its running passes use.
/// The scene's at `size`, what is made of the picture at `picture_size`, FXAA's input at the output's.
pub(super) fn transient_targets(
    (size, picture_size, output_size): ((u32, u32), (u32, u32), (u32, u32)),
    output: wgpu::TextureFormat,
) -> [(Resource, TextureDesc); 26] {
    use wgpu::TextureUsages as U;
    let sampled = U::RENDER_ATTACHMENT | U::TEXTURE_BINDING;
    // One usage for every single-sample colour target, so a G-buffer target and the clouds can share a texture.
    let read_back = sampled | U::COPY_SRC;
    let target = |format, sample_count, usage| TextureDesc {
        size,
        format,
        sample_count,
        mip_levels: 1,
        usage,
    };
    let pyramid = |mip_levels| TextureDesc {
        mip_levels,
        ..target(HDR_FORMAT, 1, sampled)
    };
    let (nearest_size, nearest_count) = nearest_levels(size);
    let half = TextureDesc {
        size: (size.0.div_ceil(2), size.1.div_ceil(2)),
        ..target(CLOUD_FORMAT, 1, read_back)
    };
    // Bloom and SSAO round down, so an even output's bloom chain can take the cloud march's half target.
    let half_of = |whole: (u32, u32), format, usage| TextureDesc {
        size: ((whole.0 / 2).max(1), (whole.1 / 2).max(1)),
        ..target(format, 1, usage)
    };
    [
        (HdrMsaa, target(HDR_FORMAT, MSAA_SAMPLE_COUNT, sampled)),
        (DepthMsaa, target(DEPTH_FORMAT, MSAA_SAMPLE_COUNT, sampled)),
        (HdrColor, target(HDR_FORMAT, 1, read_back)),
        (
            Smoothed,
            TextureDesc {
                size: picture_size,
                ..target(HDR_FORMAT, 1, read_back)
            },
        ),
        (Depth, target(DEPTH_FORMAT, 1, read_back)),
        (DepthSpread, target(DEPTH_SPREAD_FORMAT, 1, sampled)),
        (SceneBehind, pyramid(size.0.max(size.1).max(1).ilog2() + 1)),
        (
            GlassDepth,
            target(DEPTH_FORMAT, 1, U::RENDER_ATTACHMENT | U::COPY_DST),
        ),
        (GBufferNormal, target(GBUFFER_FORMATS[0], 1, read_back)),
        (GBufferAlbedo, target(GBUFFER_FORMATS[1], 1, read_back)),
        (GBufferMaterial, target(GBUFFER_FORMATS[2], 1, read_back)),
        (GBufferDielectric, target(GBUFFER_FORMATS[3], 1, read_back)),
        (CloudColor, target(CLOUD_FORMAT, 1, read_back)),
        (CloudHalf, half),
        (Bloom, half_of(picture_size, HDR_FORMAT, read_back)),
        (BloomScratch, half_of(picture_size, HDR_FORMAT, read_back)),
        (AmbientRaw, half_of(size, AO_FORMAT, sampled)),
        (Ambient, half_of(size, AO_FORMAT, sampled)),
        (HiddenWayRaw, half_of(size, AO_FORMAT, sampled)),
        (HiddenWay, half_of(size, AO_FORMAT, sampled)),
        (
            NearestDepths,
            TextureDesc {
                size: nearest_size,
                mip_levels: nearest_count,
                ..target(NEAREST_FORMAT, 1, sampled)
            },
        ),
        (LitLevels, pyramid(lit_levels(size))),
        (PrepassDepth, target(DEPTH_FORMAT, 1, sampled)),
        (Motion, target(MOTION_FORMAT, 1, sampled)),
        (MotionDepth, target(DEPTH_FORMAT, 1, sampled)),
        (
            Tonemapped,
            TextureDesc {
                size: output_size,
                ..target(output, 1, sampled)
            },
        ),
    ]
}
