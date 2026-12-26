use super::super::traced::{records, FrameKind};
use super::*;

/// The headless readback's format, 4 bytes a pixel.
const OUTPUT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;

/// Every optional pass on, so each mode and path records its maximal frame.
fn maximal(mode: RenderMode, path: RasterPath) -> FrameConfig {
    FrameConfig {
        size: (1920, 1080),
        output_size: (1920, 1080),
        output_format: OUTPUT,
        mode,
        path,
        clouds: Some(CloudShape {
            half: false,
            noise: true,
            shadow: true,
        }),
        fog: mode != RenderMode::PathTraced,
        bloom: true,
        ssao: true,
        traced_shares: mode == RenderMode::Raster && path == RasterPath::Deferred,
        bent: true,
        reflections: true,
        exposure: true,
        histogram: true,
        occlusion: true,
        glass: false,
        temporal: mode != RenderMode::PathTraced,
        motion: mode != RenderMode::PathTraced,
        particles: true,
        fxaa: true,
    }
}

/// Forward, deferred, ray traced, path traced.
fn every_maximal_frame() -> [FrameConfig; 4] {
    [
        maximal(RenderMode::Raster, RasterPath::Forward),
        maximal(RenderMode::Raster, RasterPath::Deferred),
        maximal(RenderMode::RayTraced, RasterPath::Forward),
        maximal(RenderMode::PathTraced, RasterPath::Forward),
    ]
}

fn names(config: &FrameConfig) -> Vec<&'static str> {
    let plan = plan(config).expect("every frame's graph compiles");
    plan.passes.iter().map(|pass| pass.name()).collect()
}

/// Every combination of the settings that change the frame's rows.
fn every_config() -> Vec<FrameConfig> {
    let mut configs = Vec::new();
    let mut clouds = vec![None];
    for bits in 0u8..8 {
        clouds.push(Some((bits & 1 != 0, bits & 2 != 0, bits & 4 != 0)));
    }
    for mode in RenderMode::ALL {
        for path in RasterPath::ALL {
            for &cloud in &clouds {
                for flags in 0u16..8192 {
                    let bit = |n: u16| flags & (1 << n) != 0;
                    configs.push(FrameConfig {
                        size: (640, 360),
                        output_size: (640, 360),
                        output_format: OUTPUT,
                        mode,
                        path,
                        clouds: cloud.map(|(half, noise, shadow)| CloudShape {
                            half,
                            noise,
                            shadow,
                        }),
                        bloom: bit(0),
                        ssao: bit(1),
                        exposure: true,
                        histogram: bit(2),
                        occlusion: bit(3),
                        fxaa: bit(4),
                        temporal: bit(5),
                        fog: bit(6),
                        motion: bit(7),
                        traced_shares: bit(8) && !mode.is_traced() && path == RasterPath::Deferred,
                        bent: bit(9),
                        reflections: bit(10),
                        glass: bit(11),
                        particles: bit(12),
                    });
                }
            }
        }
    }
    configs
}

#[test]
fn every_frame_compiles_and_culls_nothing_it_records() {
    for config in every_config() {
        let rows = rows(&config);
        let plan = plan(&config).unwrap_or_else(|error| panic!("{config:?}: {error}"));
        let recorded: Vec<FramePass> = rows.iter().map(|row| row.0).collect();
        assert_eq!(
            plan.passes, recorded,
            "{config:?}: the graph reordered or culled a row the frame records"
        );
    }
}

#[test]
fn the_maximal_frames_record_their_passes_in_the_hand_written_order() {
    let post = ["particles", "histogram", "exposure_reduce", "bloom"];
    let smoothed = ["clouds", "temporal"];
    // The noise and the bake before the first pass that lights the scene, or the fog, which read the map.
    let bake = ["cloud_noise", "cloud_shadow"];
    let shadowed = ["draw_cull", "shadow", bake[0], bake[1], "fog_volume"];
    let tail = ["tonemap", "fxaa"];
    // SSAO before the pass that lights the scene, whose ambient it scales.
    let forward = ["ssao", "forward+sky", "depth_resolve", "occlusion_cull"];
    let deferred = [
        "gbuffer",
        "traced_occlusion",
        "ssao",
        "deferred_lighting+sky",
        "occlusion_cull",
    ];
    let [f, d, r, p] = every_maximal_frame().map(|config| names(&config));
    let after = [&smoothed[..], &post, &tail].concat();
    assert_eq!(f, [&shadowed[..], &forward, &after].concat());
    assert_eq!(d, [&shadowed[..], &deferred, &after].concat());
    // The cascades shadow the fog alone.
    let traced = ["ray_trace", "trace_resolve"];
    assert_eq!(r, [&shadowed[..], &traced, &after].concat());
    // The path tracer keeps a mean of its own, and asks its rays how much of the Sun reaches the fog.
    let traced = ["path_trace", "trace_resolve", "clouds"];
    assert_eq!(p, [&bake[..], &traced, &post, &tail].concat());
}

/// The pass that draws the glass resolves the depth it reads itself, and everything after it reads that depth without glass.
#[test]
fn a_frame_with_glass_keeps_what_lies_behind_it_apart() {
    for config in every_config() {
        let rows = rows(&config);
        let raster = !config.mode.is_traced();
        let graph = plan(&config).expect("compiles").graph;
        let has = |resource| graph.slot(resource).is_some();
        let glass = raster && config.glass;
        assert_eq!(has(SceneBehind), glass, "{config:?}");
        let deferred = config.path == RasterPath::Deferred;
        assert_eq!(has(GlassDepth), glass && deferred, "{config:?}");
        let resolves = rows.iter().any(|row| row.0 == FramePass::DepthResolve);
        assert_eq!(resolves, raster && !deferred && !glass, "{config:?}");
        if !glass {
            continue;
        }
        let shows = rows.iter().position(|row| row.2.contains(&SceneBehind));
        let lit = rows.iter().position(|row| row.2.contains(&HdrColor));
        assert_eq!(shows, lit, "{config:?}");
    }
    let forward = maximal(RenderMode::Raster, RasterPath::Forward);
    let glass = FrameConfig {
        glass: true,
        ..forward
    };
    let without: Vec<&str> = names(&forward)
        .into_iter()
        .filter(|name| *name != "depth_resolve")
        .collect();
    assert_eq!(names(&glass), without);
}

#[test]
fn the_picture_behind_glass_goes_down_to_one_texel() {
    let size = (1920, 1080);
    let targets = transient_targets((size, size, size), OUTPUT);
    let behind = targets.iter().find(|(r, _)| *r == SceneBehind);
    let (_, desc) = behind.expect("declared");
    assert_eq!(desc.mip_levels, 11);
    // 1920x1080 and its halves, rounded down: a third more than the finest level.
    let texels = [1080, 540, 270, 135, 67, 33, 16, 8, 4, 2, 1]
        .into_iter()
        .enumerate()
        .map(|(mip, height)| (1920u64 >> mip) * height);
    assert_eq!(desc.bytes(), 8 * texels.sum::<u64>());
}

/// Whether one of `passes` opens `timed`'s scope, or for `Main` one of the scopes it spans.
fn times(passes: &[FramePass], timed: TimedPass) -> bool {
    passes.iter().any(|pass| {
        pass.timed()
            .iter()
            .any(|&t| t == timed || t.nested_in() == Some(timed))
    })
}

#[test]
fn every_timed_pass_has_a_row_and_a_traced_one_only_in_traced_frames() {
    let frames = every_maximal_frame().map(|config| plan(&config).expect("compiles").passes);
    for timed in TimedPass::ALL {
        assert!(
            frames.iter().any(|passes| times(passes, timed)),
            "TimedPass::{timed:?} has no row"
        );
        let traced_only = !times(&frames[0], timed) && !times(&frames[1], timed);
        assert_eq!(timed.is_traced(), traced_only, "{timed:?}");
    }
    for passes in &frames {
        assert!(times(passes, TimedPass::Main), "{passes:?} draws no scene");
    }
}

#[test]
fn each_frame_times_the_passes_its_timings_report_and_no_others() {
    let mode_of = [
        (RenderMode::Raster, RasterPath::Forward),
        (RenderMode::Raster, RasterPath::Deferred),
        (RenderMode::RayTraced, RasterPath::Forward),
        (RenderMode::PathTraced, RasterPath::Forward),
    ];
    for (config, (mode, path)) in every_maximal_frame().iter().zip(mode_of) {
        let passes = plan(config).expect("compiles").passes;
        let mut timed: Vec<TimedPass> = passes
            .iter()
            .flat_map(|pass| pass.timed().iter().copied())
            // A traced frame's shadow row draws the cascades alone, for the fog.
            .filter(|&pass| !(mode.is_traced() && pass == TimedPass::PunctualShadows))
            .collect();
        // Main has no row: it reports where its nested scopes do, ahead of them.
        let first_nested = timed
            .iter()
            .position(|pass| pass.nested_in() == Some(TimedPass::Main))
            .expect("every frame draws its scene in a scope Main spans");
        timed.insert(first_nested, TimedPass::Main);
        let kind = FrameKind {
            mode,
            path,
            temporal: config.temporal,
            particles: config.particles,
            reflections: config.reflections,
            fxaa: true,
            fog: config.fog,
            lit: true,
            traced_shares: config.traced_shares,
        };
        let expected: Vec<TimedPass> = TimedPass::ALL
            .into_iter()
            .filter(|&pass| records(pass, kind))
            .collect();
        assert_eq!(timed, expected, "{kind:?}");
    }
}

/// A debug view's frame: the scene passes, and the tonemap that encodes them. Every pass that belongs to light is gone.
#[test]
fn a_debug_views_frame_draws_the_scene_and_only_encodes_it() {
    let scene = [
        (
            RasterPath::Forward,
            &["draw_cull", "shadow", "forward+sky", "depth_resolve"][..],
        ),
        (
            RasterPath::Deferred,
            &["draw_cull", "shadow", "gbuffer", "deferred_lighting+sky"][..],
        ),
    ];
    for (path, passes) in scene {
        let config = FrameConfig {
            clouds: None,
            fog: false,
            bloom: false,
            ssao: false,
            traced_shares: false,
            exposure: false,
            histogram: false,
            temporal: false,
            motion: false,
            particles: false,
            reflections: false,
            fxaa: false,
            ..maximal(RenderMode::Raster, path)
        };
        let expected = [passes, &["occlusion_cull", "tonemap"]].concat();
        assert_eq!(names(&config), expected, "{path:?}");
        let kind = FrameKind {
            mode: RenderMode::Raster,
            path,
            temporal: false,
            particles: false,
            reflections: false,
            fxaa: false,
            fog: false,
            lit: false,
            traced_shares: false,
        };
        let recorded = plan(&config).expect("compiles").passes;
        for timed in TimedPass::ALL {
            // Their rows draw them only with a light or a mirror to draw for.
            let optional = matches!(timed, TimedPass::PunctualShadows | TimedPass::Reflections);
            assert!(
                optional || times(&recorded, timed) == records(timed, kind),
                "{path:?}: {timed:?}"
            );
        }
    }
}

/// Behind the mean, which would smear them, and before all that reads the picture; without an emitter no row at all.
#[test]
fn the_particles_go_between_the_mean_and_whatever_reads_the_picture() {
    let mut frames = 0;
    for config in every_config() {
        let names = names(&config);
        let at = |name: &str| names.iter().position(|n| *n == name);
        let Some(particles) = at("particles") else {
            assert!(!config.particles);
            continue;
        };
        assert!(config.particles);
        frames += 1;
        for before in [
            "trace_resolve",
            "deferred_lighting+sky",
            "depth_resolve",
            "temporal",
        ] {
            assert!(
                at(before).is_none_or(|at| at < particles),
                "{before}: {names:?}"
            );
        }
        for after in ["histogram", "bloom", "tonemap"] {
            assert!(
                at(after).is_none_or(|at| at > particles),
                "{after}: {names:?}"
            );
        }
    }
    assert!(frames > 0);
}

#[test]
fn the_clouds_march_after_the_depth_and_before_bloom_and_the_tonemap() {
    for config in every_maximal_frame() {
        let names = names(&config);
        let at = |name: &str| names.iter().position(|n| *n == name).expect(name);
        let depth = ["depth_resolve", "gbuffer", "trace_resolve"]
            .iter()
            .find_map(|name| names.iter().position(|n| n == name))
            .expect("a pass writes the single-sample depth");
        let clouds = at("clouds");
        assert!(depth < clouds && at("cloud_noise") < clouds);
        assert!(clouds < at("histogram"), "the C++ engine's order");
        assert!(clouds < at("bloom") && at("bloom") < at("tonemap"));
    }
}

/// The mean takes in the scene under its clouds, and everything after it reads the mean alone, so no pass composites the
/// clouds a second time or measures a picture that is not shown.
#[test]
fn a_temporal_mean_stands_between_the_picture_and_the_post_chain() {
    for config in every_config() {
        let rows = rows(&config);
        let at = |pass| rows.iter().position(|row| row.0 == pass);
        assert_eq!(at(FramePass::Temporal).is_some(), config.temporal);
        let Some(mean) = at(FramePass::Temporal) else {
            continue;
        };
        assert_eq!(rows[mean].1.contains(&CloudColor), config.clouds.is_some());
        for (index, (pass, reads, _)) in rows.iter().enumerate() {
            let raw = reads.contains(&HdrColor) || reads.contains(&CloudColor);
            assert_eq!(raw, index == mean, "{config:?}: {pass:?} reads {reads:?}");
        }
    }
}

/// The motion picture belongs to the frames whose mean reads it, and its depth takes over the prepass's texture.
#[test]
fn a_motion_picture_comes_with_the_mean_alone() {
    for config in every_config() {
        let rows = rows(&config);
        let drawn = rows.iter().any(|row| row.2.contains(&Motion));
        assert_eq!(drawn, config.temporal && config.motion, "{config:?}");
    }
    let forward = maximal(RenderMode::Raster, RasterPath::Forward);
    let graph = plan(&forward).expect("compiles").graph;
    assert_eq!(graph.slot(MotionDepth), graph.slot(PrepassDepth));
}

/// The MSAA colour outlives its pass only for the mean of a forward frame below the output's size.
#[test]
fn a_smaller_forward_frames_mean_reads_its_samples() {
    for mut config in every_config() {
        for output in [config.size, (1280, 720)] {
            config.output_size = output;
            let forward = !config.mode.is_traced() && config.path == RasterPath::Forward;
            let expected = config.temporal && forward && output != config.size;
            assert_eq!(config.keeps_samples(), expected, "{config:?}");
            let reads = rows(&config).iter().any(|row| row.1.contains(&HdrMsaa));
            assert_eq!(reads, expected, "{config:?}");
            plan(&config).unwrap_or_else(|error| panic!("{config:?}: {error}"));
        }
    }
}

/// Its target takes over a G-buffer texture, so a deferred frame allocates none for it.
#[test]
fn a_deferred_frames_mean_lands_in_a_gbuffer_texture() {
    let mut config = maximal(RenderMode::Raster, RasterPath::Deferred);
    config.motion = false;
    let with = plan(&config).expect("compiles").graph;
    config.temporal = false;
    let without = plan(&config).expect("compiles").graph;
    assert_eq!(with.slot(Smoothed), with.slot(GBufferMaterial));
    assert_eq!(with.transient_bytes(), without.transient_bytes());
}

#[test]
fn fxaa_filters_the_tonemapped_frame_last_and_off_the_tonemap_writes_the_output() {
    for mut config in every_maximal_frame() {
        assert_eq!(names(&config).last(), Some(&"fxaa"));
        config.fxaa = false;
        assert_eq!(names(&config).last(), Some(&"tonemap"));
    }
}

#[test]
fn only_the_forward_path_allocates_msaa_and_only_the_deferred_one_a_gbuffer() {
    for config in every_config() {
        let graph = plan(&config).expect("compiles").graph;
        let has = |resource| graph.slot(resource).is_some();
        let forward = !config.mode.is_traced() && config.path == RasterPath::Forward;
        let deferred = !config.mode.is_traced() && config.path == RasterPath::Deferred;
        assert_eq!(has(HdrMsaa) && has(DepthMsaa), forward, "{config:?}");
        assert_eq!(has(GBufferNormal), deferred, "{config:?}");
        assert_eq!(has(CloudColor), config.clouds.is_some(), "{config:?}");
        assert!(has(HdrColor) && has(Depth), "{config:?}");
    }
}

#[test]
fn a_deferred_frame_marches_its_clouds_into_a_gbuffer_texture() {
    let mut config = maximal(RenderMode::Raster, RasterPath::Deferred);
    let graph = plan(&config).expect("compiles").graph;
    assert_eq!(graph.slot(CloudColor), graph.slot(GBufferNormal));
    config.clouds = Some(CloudShape {
        half: true,
        noise: false,
        shadow: false,
    });
    let graph = plan(&config).expect("compiles").graph;
    assert_eq!(graph.slot(CloudColor), graph.slot(GBufferNormal));
    assert!(graph.slot(CloudHalf).is_some());
}

#[test]
fn the_post_chain_allocates_only_the_targets_of_its_running_rows() {
    for config in every_config() {
        let graph = plan(&config).expect("compiles").graph;
        let has = |resource| graph.slot(resource).is_some();
        let ssao = config.ssao && !config.mode.is_traced();
        assert_eq!(has(Bloom) && has(BloomScratch), config.bloom, "{config:?}");
        assert_eq!(has(Bloom) || has(BloomScratch), config.bloom, "{config:?}");
        assert_eq!(has(AmbientRaw) && has(Ambient), ssao, "{config:?}");
        assert_eq!(has(AmbientRaw) || has(Ambient), ssao, "{config:?}");
        let bent = ssao && config.bent;
        assert_eq!(has(HiddenWayRaw) && has(HiddenWay), bent, "{config:?}");
        assert_eq!(has(HiddenWayRaw) || has(HiddenWay), bent, "{config:?}");
        // Only the forward path draws a depth for SSAO; the deferred one has the G-buffer's.
        let prepass = ssao && config.path == RasterPath::Forward;
        assert_eq!(has(PrepassDepth), prepass, "{config:?}");
        assert_eq!(has(Tonemapped), config.fxaa, "{config:?}");
    }
}

/// The pyramids belong to the deferred path's reflections, and a level of them is half the one before it.
#[test]
fn only_a_deferred_frame_with_reflections_allocates_their_pyramids() {
    for config in every_config() {
        let graph = plan(&config).expect("compiles").graph;
        let deferred = !config.mode.is_traced() && config.path == RasterPath::Deferred;
        for pyramid in [NearestDepths, LitLevels] {
            let backed = graph.slot(pyramid).is_some();
            assert_eq!(backed, deferred && config.reflections, "{config:?}");
        }
    }
    let size = (64, 36);
    let of = |resource| {
        let targets = transient_targets((size, size, size), OUTPUT);
        let found = targets.into_iter().find(|(r, _)| *r == resource);
        found.expect("declared").1
    };
    // 32x18, 16x9, 8x4, 4x2, 2x1 and 1x1 texels of four bytes; the picture's seven levels of eight.
    let depths = 576 + 144 + 32 + 8 + 2 + 1;
    assert_eq!(of(NearestDepths).bytes(), 4 * depths);
    assert_eq!(of(LitLevels).bytes(), 8 * (2304 + depths));
}

#[test]
fn bloom_takes_the_half_resolution_cloud_march_when_the_sizes_agree() {
    let mut config = maximal(RenderMode::Raster, RasterPath::Deferred);
    config.clouds = Some(CloudShape {
        half: true,
        noise: false,
        shadow: false,
    });
    let graph = plan(&config).expect("compiles").graph;
    assert_eq!(graph.slot(Bloom), graph.slot(CloudHalf));
    assert_ne!(graph.slot(BloomScratch), graph.slot(Bloom));
    // An odd output's march rounds up and bloom rounds down, so they cannot share a texture.
    config.size = (1919, 1079);
    config.output_size = config.size;
    let graph = plan(&config).expect("compiles").graph;
    assert_ne!(graph.slot(Bloom), graph.slot(CloudHalf));
}

/// What the targets took before the graph: the forward targets always, the G-buffer after the first deferred
/// frame, the cloud target after the first cloud frame, bloom's pair, SSAO's pair and FXAA's input, each its own texture.
fn before_the_graph(size: (u32, u32), half_clouds: bool) -> u64 {
    let targets = transient_targets((size, size, size), OUTPUT);
    let bytes = |resource| {
        let (_, desc) = targets
            .iter()
            .find(|(r, _)| *r == resource)
            .expect("declared");
        desc.bytes()
    };
    let always = [HdrMsaa, DepthMsaa, HdrColor, Depth, DepthSpread];
    let deferred = [GBufferNormal, GBufferAlbedo, GBufferMaterial, CloudColor];
    let post = [Bloom, BloomScratch, AmbientRaw, Ambient, Tonemapped];
    let half = if half_clouds { bytes(CloudHalf) } else { 0 };
    always
        .into_iter()
        .chain(deferred)
        .chain(post)
        .map(bytes)
        .sum::<u64>()
        + half
}

/// The rays start from the G-buffer's depth, and the lighting waits for what they find.
#[test]
fn the_rays_shares_come_between_the_gbuffer_and_the_lighting() {
    for config in every_config() {
        let rows = rows(&config);
        let at = |pass| rows.iter().position(|row| row.0 == pass);
        let rays = at(FramePass::TracedOcclusion);
        assert_eq!(rays.is_some(), config.traced_shares, "{config:?}");
        let Some(rays) = rays else {
            continue;
        };
        assert_eq!(rows[rays].1, [Depth]);
        assert!(at(FramePass::GBuffer).is_some_and(|gbuffer| gbuffer < rays));
        let lighting = at(FramePass::DeferredLighting).expect("the frame lights a G-buffer");
        assert!(rays < lighting && rows[lighting].1.contains(&TracedShares));
    }
}

/// Bytes of the transients `resources` name, as the graph backs them, each counted once per slot.
fn slot_bytes(graph: &CompiledGraph, resources: &[Resource]) -> u64 {
    let mut slots: Vec<usize> = resources.iter().filter_map(|&r| graph.slot(r)).collect();
    slots.sort_unstable();
    slots.dedup();
    slots.iter().map(|&slot| graph.slots[slot].bytes()).sum()
}

#[test]
fn a_deferred_frame_with_clouds_and_post_holds_two_fifths_of_the_old_target_memory() {
    let mib = |bytes: u64| bytes as f64 / (1024.0 * 1024.0);
    let (pixels, quarter) = (1920 * 1080, 960 * 540);
    for half in [false, true] {
        let mut config = maximal(RenderMode::Raster, RasterPath::Deferred);
        config.temporal = false;
        // They came later.
        (config.bent, config.reflections) = (false, false);
        config.clouds = Some(CloudShape {
            half,
            noise: false,
            shadow: false,
        });
        let graph = plan(&config).expect("compiles").graph;
        let before = before_the_graph(config.size, half);
        let (unaliased, after) = (graph.unaliased_bytes(), graph.transient_bytes());
        eprintln!(
            "1920x1080 deferred + clouds (half {half}) + post: {:.1} MiB before, {:.1} MiB unaliased, {:.1} MiB aliased",
            mib(before),
            mib(unaliased),
            mib(after)
        );
        let rows = [
            (
                "scene + clouds",
                &[
                    HdrColor,
                    Depth,
                    GBufferNormal,
                    GBufferAlbedo,
                    GBufferMaterial,
                    GBufferDielectric,
                    CloudColor,
                ][..],
            ),
            ("bloom", &[Bloom, BloomScratch][..]),
            ("ssao", &[AmbientRaw, Ambient][..]),
            ("fxaa", &[Tonemapped][..]),
        ];
        for (name, resources) in rows {
            eprintln!("  {name}: {:.1} MiB", mib(slot_bytes(&graph, resources)));
        }
        let half_march = if half { 8 * quarter } else { 0 };
        // Bytes a pixel: HDR 8, depth 4, G-buffer 24, FXAA 4; a half pixel: bloom 16, SSAO 16; clouds alias.
        assert_eq!(after, 40 * pixels + 32 * quarter);
        assert_eq!(unaliased - after, 8 * pixels + half_march);
        assert_eq!(before, 100 * pixels + 32 * quarter + half_march);
    }
}

#[test]
fn a_scaled_frame_renders_the_scene_small_and_filters_at_the_output_size() {
    let (small, output) = ((964, 604), (1928, 1207));
    let size_in = |picture, resource| {
        transient_targets((small, picture, output), OUTPUT)
            .into_iter()
            .find(|(r, _)| *r == resource)
            .map(|(_, desc)| desc.size)
            .expect("declared")
    };
    let size = |resource| size_in(small, resource);
    assert_eq!(
        size(Tonemapped),
        (1928, 1207),
        "FXAA reads the output's pixels"
    );
    for scene in [
        HdrMsaa,
        DepthMsaa,
        HdrColor,
        Depth,
        GBufferAlbedo,
        CloudColor,
    ] {
        assert_eq!(size(scene), small, "{scene:?}");
        assert_eq!(size_in(output, scene), small, "{scene:?} under a mean");
    }
    assert_eq!(size(Bloom), (482, 302));
    // A mean has the output's pixels, and so has what is made of it.
    assert_eq!(size_in(output, Smoothed), output);
    assert_eq!(size_in(output, Bloom), (964, 603));
    assert_eq!(size_in(output, Ambient), (482, 302));
}

#[test]
fn the_cloud_shadow_bakes_only_when_asked_and_before_every_pass_that_lights_the_scene() {
    let lit = [
        "forward+sky",
        "deferred_lighting+sky",
        "ray_trace",
        "path_trace",
    ];
    for config in every_config() {
        let names = names(&config);
        let baking = config.clouds.is_some_and(|clouds| clouds.shadow);
        assert_eq!(names.contains(&"cloud_shadow"), baking, "{config:?}");
        if !baking {
            continue;
        }
        let at = |name: &str| names.iter().position(|n| *n == name);
        let bake = at("cloud_shadow").expect("the bake row");
        if let Some(noise) = at("cloud_noise") {
            assert!(
                noise < bake,
                "{config:?}: the bake reads the noise before it is filled"
            );
        }
        let shading = lit
            .iter()
            .find_map(|name| at(name))
            .expect("a pass lights the scene");
        assert!(
            bake < shading,
            "{config:?}: the scene is lit before the map is baked"
        );
        assert_eq!(
            names.iter().filter(|n| **n == "cloud_noise").count(),
            usize::from(config.clouds.is_some_and(|c| c.noise))
        );
    }
}
