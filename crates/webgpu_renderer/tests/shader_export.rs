//! Every shader must parse, validate and emit SPIR-V, the path shared with the C++ Vulkan engine, and HLSL and MSL.

use naga::back::{hlsl, msl, spv};
use naga::valid::{Capabilities, ValidationFlags, Validator};

const SHADERS: &[(&str, &str)] = &[
    ("forward", include_str!("../src/shaders/forward.wgsl")),
    ("sky", include_str!("../src/shaders/sky.wgsl")),
    ("tonemap", include_str!("../src/shaders/tonemap.wgsl")),
    ("fxaa", include_str!("../src/shaders/fxaa.wgsl")),
    (
        "debug_lines",
        include_str!("../src/shaders/debug_lines.wgsl"),
    ),
    ("outline", include_str!("../src/shaders/outline.wgsl")),
    (
        "hdr_present",
        include_str!("../src/shaders/hdr_present.wgsl"),
    ),
    ("bloom", include_str!("../src/shaders/bloom.wgsl")),
    ("ssao", include_str!("../src/shaders/ssao.wgsl")),
    (
        "reflection_levels",
        include_str!("../src/shaders/reflection_levels.wgsl"),
    ),
    ("taa", include_str!("../src/shaders/taa.wgsl")),
    ("motion", include_str!("../src/shaders/motion.wgsl")),
    (
        "particles_simulate",
        include_str!("../src/shaders/particles_simulate.wgsl"),
    ),
    (
        "particles_sprites",
        include_str!("../src/shaders/particles_sprites.wgsl"),
    ),
    ("ibl", include_str!("../src/shaders/ibl.wgsl")),
    (
        "occlusion_bbox",
        include_str!("../src/shaders/occlusion_bbox.wgsl"),
    ),
    (
        "depth_resolve",
        include_str!("../src/shaders/depth_resolve.wgsl"),
    ),
    (
        "scene_behind",
        include_str!("../src/shaders/scene_behind.wgsl"),
    ),
    ("draw_cull", include_str!("../src/shaders/draw_cull.wgsl")),
    ("gpu_cull", include_str!("../src/shaders/gpu_cull.wgsl")),
    ("histogram", include_str!("../src/shaders/histogram.wgsl")),
    (
        "cloud_noise",
        include_str!("../src/shaders/cloud_noise.wgsl"),
    ),
    (
        "cloud_march",
        include_str!("../src/shaders/cloud_march.wgsl"),
    ),
    (
        "trace_debug",
        include_str!("../src/shaders/trace_debug.wgsl"),
    ),
    ("fog_volume", include_str!("../src/shaders/fog_volume.wgsl")),
    ("traced", include_str!("../src/shaders/traced.wgsl")),
    (
        "brdf_energy_bake",
        include_str!("../src/shaders/brdf_energy_bake.wgsl"),
    ),
    (
        "trace_resolve",
        include_str!("../src/shaders/trace_resolve.wgsl"),
    ),
    (
        "denoise_passes",
        include_str!("../src/shaders/denoise_passes.wgsl"),
    ),
    (
        "occlusion_rays",
        include_str!("../src/shaders/occlusion_rays.wgsl"),
    ),
    (
        "occlusion_passes",
        include_str!("../src/shaders/occlusion_passes.wgsl"),
    ),
];

#[test]
fn all_shaders_export_to_spirv() {
    for (name, source) in SHADERS {
        let module = naga::front::wgsl::parse_str(source)
            .unwrap_or_else(|e| panic!("{name}.wgsl must parse: {e:?}"));
        let mut validator = Validator::new(ValidationFlags::all(), Capabilities::all());
        let info = validator
            .validate(&module)
            .unwrap_or_else(|e| panic!("{name}.wgsl must validate: {e:?}"));
        let words = spv::write_vec(&module, &info, &spv::Options::default(), None)
            .unwrap_or_else(|e| panic!("{name}.wgsl must emit SPIR-V: {e:?}"));

        assert!(!words.is_empty(), "{name}: empty SPIR-V");
        // SPIR-V magic number.
        assert_eq!(words[0], 0x0723_0203, "{name}: bad SPIR-V magic");
        assert!(
            !module.entry_points.is_empty(),
            "{name}: no entry points exported"
        );
    }
}

/// Direct3D 12 and Metal get naga's translation, and no lane draws with Metal.
#[test]
fn every_entry_point_translates_to_hlsl_and_msl() {
    let to_hlsl = hlsl::Options {
        fake_missing_bindings: true,
        ..Default::default()
    };
    let to_msl = msl::Options {
        lang_version: (2, 3),
        fake_missing_bindings: true,
        ..Default::default()
    };
    for (name, source) in SHADERS {
        let module = naga::front::wgsl::parse_str(source)
            .unwrap_or_else(|e| panic!("{name}.wgsl must parse: {e:?}"));
        let info = Validator::new(ValidationFlags::all(), Capabilities::all())
            .validate(&module)
            .unwrap_or_else(|e| panic!("{name}.wgsl must validate: {e:?}"));
        for entry in &module.entry_points {
            let entry_point = Some((entry.stage, entry.name.clone()));
            let which = format!("{name}.wgsl's {}", entry.name);

            let mut text = String::new();
            let options = hlsl::PipelineOptions {
                entry_point: entry_point.clone(),
            };
            let written = hlsl::Writer::new(&mut text, &to_hlsl, &options)
                .write(&module, &info, None)
                .unwrap_or_else(|e| panic!("{which} must emit HLSL: {e:?}"));
            assert!(
                written.entry_point_names.iter().any(Result::is_ok),
                "{which} is missing from the HLSL: {:?}",
                written.entry_point_names
            );

            let options = msl::PipelineOptions {
                entry_point,
                ..Default::default()
            };
            let (_, translated) = msl::write_string(&module, &info, &to_msl, &options)
                .unwrap_or_else(|e| panic!("{which} must emit MSL: {e:?}"));
            assert!(
                translated.entry_point_names.iter().any(Result::is_ok),
                "{which} is missing from the MSL: {:?}",
                translated.entry_point_names
            );
        }
    }
}

/// The local vectors `block` writes at a component only known at run time. A local array has an address, so it may.
fn run_time_writes(
    module: &naga::Module,
    function: &naga::Function,
    block: &naga::Block,
    found: &mut Vec<String>,
) {
    use naga::{Expression, Statement};
    for statement in block {
        match statement {
            Statement::Store { pointer, .. } => {
                let Expression::Access { base, .. } = function.expressions[*pointer] else {
                    continue;
                };
                let Expression::LocalVariable(local) = function.expressions[base] else {
                    continue;
                };
                let local = &function.local_variables[local];
                if let naga::TypeInner::Vector { .. } = module.types[local.ty].inner {
                    found.push(local.name.clone().unwrap_or_default());
                }
            }
            Statement::Block(inner) => run_time_writes(module, function, inner, found),
            Statement::If { accept, reject, .. } => {
                run_time_writes(module, function, accept, found);
                run_time_writes(module, function, reject, found);
            }
            Statement::Switch { cases, .. } => {
                for case in cases {
                    run_time_writes(module, function, &case.body, found);
                }
            }
            Statement::Loop {
                body, continuing, ..
            } => {
                run_time_writes(module, function, body, found);
                run_time_writes(module, function, continuing, found);
            }
            _ => {}
        }
    }
}

/// Direct3D's FXC stops at such a write inside a loop (X3500), and naga's HLSL writer passes it on.
#[test]
fn no_shader_writes_a_vector_component_picked_at_run_time() {
    let writes = |source: &str| {
        let module = naga::front::wgsl::parse_str(source).expect("the shader parses");
        let entries = module.entry_points.iter().map(|entry| &entry.function);
        let mut found = Vec::new();
        for function in module.functions.iter().map(|(_, f)| f).chain(entries) {
            run_time_writes(&module, function, &function.body, &mut found);
        }
        found
    };
    let array = "fn f(n: i32) -> f32 { var v: array<f32, 4>; for (var i = 0; i < n; i++) { v[i] = 1.0; } return v[0]; }";
    assert_eq!(writes(array), [""; 0], "an array is addressable");
    let refused = "fn f(n: i32) -> vec3f { var v: vec3f; for (var i = 0; i < n; i++) { v[i] = 1.0; } return v; }";
    assert_eq!(writes(refused), ["v"], "the check sees the write");
    for (name, source) in SHADERS {
        assert_eq!(writes(source), [""; 0], "{name}.wgsl");
    }
}

/// A browser grants WebGPU's 4 bind groups whatever the adapter has; checked here so a lane without a GPU catches a 5th.
#[test]
fn no_shader_binds_past_webgpus_bind_group_limit() {
    let max_bind_groups = wgpu::Limits::default().max_bind_groups;
    let mut past = Vec::new();
    for (name, source) in SHADERS {
        let module = naga::front::wgsl::parse_str(source)
            .unwrap_or_else(|e| panic!("{name}.wgsl must parse: {e:?}"));
        for (_, var) in module.global_variables.iter() {
            let Some(binding) = &var.binding else {
                continue;
            };
            if binding.group >= max_bind_groups {
                past.push(format!(
                    "{name}.wgsl: {} at @group({}) @binding({})",
                    var.name.as_deref().unwrap_or("?"),
                    binding.group,
                    binding.binding
                ));
            }
        }
    }
    assert!(
        past.is_empty(),
        "WebGPU allows @group(0) to @group({}); fold these into a lower group: {past:#?}",
        max_bind_groups - 1
    );
}

/// Joints and their matrices are the only arrays a vertex stage reads, and wgpu's downlevel devices bind four a stage.
#[test]
fn a_vertex_stage_reads_two_storage_buffers_at_most() {
    let mut most = 0;
    for (name, source) in SHADERS {
        let module = naga::front::wgsl::parse_str(source)
            .unwrap_or_else(|e| panic!("{name}.wgsl must parse: {e:?}"));
        let info = Validator::new(ValidationFlags::all(), Capabilities::all())
            .validate(&module)
            .unwrap_or_else(|e| panic!("{name}.wgsl must validate: {e:?}"));
        for (index, entry) in module.entry_points.iter().enumerate() {
            if entry.stage != naga::ShaderStage::Vertex {
                continue;
            }
            let uses = info.get_entry_point(index);
            let read = module.global_variables.iter().filter(|(handle, var)| {
                matches!(var.space, naga::AddressSpace::Storage { .. }) && !uses[*handle].is_empty()
            });
            let read = read.count() as u32;
            assert!(read <= 2, "{name}.wgsl: {} reads {read}", entry.name);
            most = most.max(read);
        }
    }
    let downlevel = wgpu::Limits::downlevel_defaults().max_storage_buffers_per_shader_stage;
    assert!((2..=downlevel).contains(&most), "{most} of {downlevel}");
}

/// A module that skips a group needs a pipeline layout that leaves one out, which Safari refuses and wgpu takes.
#[test]
fn no_shader_skips_a_bind_group() {
    for (name, source) in SHADERS {
        let module = naga::front::wgsl::parse_str(source)
            .unwrap_or_else(|e| panic!("{name}.wgsl must parse: {e:?}"));
        let groups: std::collections::BTreeSet<u32> = module
            .global_variables
            .iter()
            .filter_map(|(_, var)| Some(var.binding.as_ref()?.group))
            .collect();
        assert!(
            groups.iter().copied().eq(0..groups.len() as u32),
            "{name}.wgsl binds groups {groups:?}"
        );
    }
}

/// Tint, the browsers' WGSL compiler, rejects the whole module over one struct that repeats a `@location`; naga does not.
#[test]
fn no_struct_repeats_a_location() {
    let mut repeats = Vec::new();
    for (name, source) in SHADERS {
        let module = naga::front::wgsl::parse_str(source)
            .unwrap_or_else(|e| panic!("{name}.wgsl must parse: {e:?}"));
        for (_, ty) in module.types.iter() {
            let naga::TypeInner::Struct { members, .. } = &ty.inner else {
                continue;
            };
            let mut seen = std::collections::BTreeSet::new();
            for member in members {
                let Some(naga::Binding::Location { location, .. }) = member.binding else {
                    continue;
                };
                if !seen.insert(location) {
                    repeats.push(format!(
                        "{name}.wgsl: struct {} repeats @location({location}) at {}",
                        ty.name.as_deref().unwrap_or("?"),
                        member.name.as_deref().unwrap_or("?")
                    ));
                }
            }
        }
    }
    assert!(
        repeats.is_empty(),
        "a struct with a repeated @location fails CreateShaderModule in the browser: {repeats:#?}"
    );
}

/// Every `.wgsl` in `src/shaders/` must appear in the hand-maintained `SHADERS` list.
#[test]
fn every_shader_file_is_covered() {
    let shaders_dir = concat!(env!("CARGO_MANIFEST_DIR"), "/src/shaders");
    let mut missing = Vec::new();
    for entry in std::fs::read_dir(shaders_dir)
        .unwrap_or_else(|e| panic!("failed to read {shaders_dir}: {e:?}"))
    {
        let path = entry
            .unwrap_or_else(|e| panic!("failed to read entry in {shaders_dir}: {e:?}"))
            .path();
        if path.extension().and_then(|ext| ext.to_str()) != Some("wgsl") {
            continue;
        }
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or_else(|| panic!("non-UTF8 shader filename: {path:?}"))
            .to_string();
        if !SHADERS.iter().any(|(name, _)| *name == stem) {
            missing.push(stem);
        }
    }
    assert!(
        missing.is_empty(),
        "src/shaders/ has .wgsl file(s) not covered by SHADERS in shader_export.rs: {missing:?}"
    );
}

/// Slang emits no comments, so a `//` in generated WGSL is a hand-edit the next regenerate drops.
#[test]
fn generated_wgsl_has_no_hand_edits() {
    let shaders_dir = concat!(env!("CARGO_MANIFEST_DIR"), "/src/shaders");
    let mut hand_edits = Vec::new();
    for entry in std::fs::read_dir(shaders_dir)
        .unwrap_or_else(|e| panic!("failed to read {shaders_dir}: {e:?}"))
    {
        let path = entry
            .unwrap_or_else(|e| panic!("failed to read entry in {shaders_dir}: {e:?}"))
            .path();
        if path.extension().and_then(|ext| ext.to_str()) != Some("wgsl") {
            continue;
        }
        let contents = std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("failed to read {path:?}: {e:?}"));
        for (line_number, line) in contents.lines().enumerate() {
            if line.contains("//") {
                hand_edits.push(format!("{path:?}:{}: {line}", line_number + 1));
            }
        }
    }
    assert!(
        hand_edits.is_empty(),
        "generated WGSL must not be hand-edited - put the change in the .slang source, or in \
         the post-emit patch table in Build-SlangShaders.ps1 / compile-slang-shaders.sh: {hand_edits:#?}"
    );
}

/// Entry points `src/render/*.rs` names by string, which otherwise fail only at pipeline creation.
const REQUIRED_ENTRY_POINTS: &[(&str, &[&str])] = &[
    (
        "forward",
        &[
            "vs_main",
            "fs_main",
            "fs_reflections",
            "vs_shadow_masked",
            "fs_shadow_masked",
            "vs_shadow",
        ],
    ),
    ("sky", &["vs_main", "fs_main"]),
    ("tonemap", &["vs_main", "fs_main"]),
    (
        "bloom",
        &["vs_main", "fs_brightpass", "fs_blur_h", "fs_blur_v"],
    ),
    (
        "ssao",
        &[
            "vs_main",
            "fs_ssao",
            "fs_blur",
            "fs_ssao_bent",
            "fs_blur_bent",
        ],
    ),
    (
        "reflection_levels",
        &[
            "vs_main",
            "fs_nearest_first",
            "fs_nearest",
            "fs_lit_first",
            "fs_lit",
        ],
    ),
    ("taa", &["vs_main", "fs_main", "fs_clouds"]),
    ("motion", &["vs_main", "fs_main"]),
    (
        "particles_simulate",
        &["cs_simulate", "cs_sort", "cs_sort_local"],
    ),
    ("particles_sprites", &["vs_main", "fs_main"]),
    (
        "ibl",
        &[
            "vs_fullscreen",
            "fs_equirect_to_cube",
            "fs_find_sun",
            "fs_downsample_cube",
            "fs_irradiance",
            "fs_prefilter",
            "fs_brdf_lut",
        ],
    ),
    ("occlusion_bbox", &["vs_main", "fs_main"]),
    ("depth_resolve", &["vs_main", "fs_main"]),
    ("scene_behind", &["vs_main", "fs_copy", "fs_half"]),
    ("draw_cull", &["cs_main"]),
    ("gpu_cull", &["cs_main"]),
    (
        "histogram",
        &[
            "cs_build_histogram",
            "cs_reduce_exposure",
            "cs_clear_histogram",
        ],
    ),
    ("trace_debug", &["cs_trace_closest", "cs_trace_any"]),
    (
        "traced",
        &[
            "cs_ray_trace",
            "cs_ray_trace_solid",
            "cs_path_trace",
            "cs_path_trace_plain",
        ],
    ),
    ("trace_resolve", &["vs_main", "fs_main", "fs_denoised"]),
    ("denoise_passes", &["cs_join", "cs_filter"]),
    ("occlusion_rays", &["cs_occlusion_rays"]),
    ("occlusion_passes", &["cs_join", "cs_filter"]),
];

#[test]
fn every_pipeline_entry_point_is_exported() {
    for (name, source) in SHADERS {
        let Some((_, required)) = REQUIRED_ENTRY_POINTS.iter().find(|(n, _)| n == name) else {
            continue;
        };
        let module = naga::front::wgsl::parse_str(source)
            .unwrap_or_else(|e| panic!("{name}.wgsl must parse: {e:?}"));
        for entry_point in *required {
            assert!(
                module.entry_points.iter().any(|ep| ep.name == *entry_point),
                "{name}.wgsl must export `{entry_point}` - a src/render/*.rs pipeline names it"
            );
        }
    }
}

/// Pins `fs_main`'s outputs: the nearest sample to `@builtin(frag_depth)`, the spread to the one colour target.
#[test]
fn depth_resolve_fragment_writes_frag_depth() {
    let source = include_str!("../src/shaders/depth_resolve.wgsl");
    let module = naga::front::wgsl::parse_str(source)
        .unwrap_or_else(|e| panic!("depth_resolve.wgsl must parse: {e:?}"));
    let fs_main = module
        .entry_points
        .iter()
        .find(|ep| ep.name == "fs_main")
        .expect("depth_resolve.wgsl must export fs_main");
    let result = fs_main
        .function
        .result
        .as_ref()
        .expect("fs_main must return a value");
    let members = match &module.types[result.ty].inner {
        naga::TypeInner::Struct { members, .. } => members,
        other => panic!("fs_main result type must be a struct, got {other:?}"),
    };
    assert!(
        members.iter().any(|m| matches!(
            m.binding,
            Some(naga::Binding::BuiltIn(naga::BuiltIn::FragDepth))
        )),
        "fs_main must write @builtin(frag_depth); result members are {members:?}"
    );
    let colours: Vec<_> = members
        .iter()
        .filter_map(|m| match m.binding {
            Some(naga::Binding::Location { location, .. }) => Some(location),
            _ => None,
        })
        .collect();
    assert_eq!(
        colours,
        [0],
        "fs_main must write the depth spread to its one colour target; result members are {members:?}"
    );
}

/// The shaders that draw into the HDR target, and the colours each of them writes there.
const HDR_WRITERS: &[(&str, &str, usize)] = &[
    (
        "forward.slang",
        include_str!("../../../shaders/forward/forward.slang"),
        8,
    ),
    (
        "sky.slang",
        include_str!("../../../shaders/sky/sky.slang"),
        1,
    ),
    (
        "trace_resolve.slang",
        include_str!("../../../shaders/tracer/trace_resolve.slang"),
        2,
    ),
];

/// What may stand in such a write in place of `hdr_safe`: constants, a debug view's codes, and what is clamped where it is made.
const CLAMPED: [&str; 5] = [
    "hdr_safe(",
    "return float4(1.0);",
    "debug_co",
    // fog.slang's, over drawn_sky's: both end in hdr_safe.
    "float4(fogged(volume, fog, color,",
    // traced.slang clamps each sample that it adds.
    "float4(traced.rgb, 1.0)",
];

/// Radiance past fp16's reach stores as infinity, which ACES turns into NaN, and one such texel blooms over the picture.
#[test]
fn every_hdr_target_write_goes_through_hdr_safe() {
    for (file, source, colours) in HDR_WRITERS {
        let writes: Vec<&str> = source
            .lines()
            .map(|line| line.split("//").next().unwrap_or_default().trim())
            .filter(|line| line.starts_with("return float4(") || line.contains(".colour ="))
            .collect();
        assert_eq!(
            writes.len(),
            *colours,
            "{file} writes other colours: {writes:#?}"
        );
        let open: Vec<_> = writes
            .iter()
            .filter(|line| !CLAMPED.iter().any(|clamped| line.contains(clamped)))
            .collect();
        assert!(open.is_empty(), "{file} writes without hdr_safe: {open:#?}");
    }
    let traced = include_str!("../../../shaders/tracer/traced.slang");
    for clamped in ["= float4(hdr_safe(traced.rgb)", "clamp_sample(hdr_safe("] {
        assert!(traced.contains(clamped), "traced.slang lost {clamped}");
    }
}

/// Text from `start_idx`'s first `open` to its match; naga's AST loses the identifier names.
fn extract_balanced(source: &str, start_idx: usize, open: char, close: char) -> &str {
    let mut depth = 0i32;
    let mut body_start = None;
    for (i, c) in source[start_idx..].char_indices() {
        if c == open {
            if depth == 0 {
                body_start = Some(start_idx + i);
            }
            depth += 1;
        } else if c == close {
            depth -= 1;
            if depth == 0 {
                let start = body_start.expect("close before open");
                return &source[start..=start_idx + i];
            }
        }
    }
    panic!("unbalanced '{open}'/'{close}' starting at byte {start_idx}");
}

/// Prefix of the shared base-colour UV selector, before the compiler's mangling suffix.
const UV_SELECTOR_PREFIX: &str = "base_color_uv_select";

/// The mangled name of the UV selector `body` calls, when it is not inlined.
fn uv_selector_called_in(body: &str) -> Option<String> {
    let start = body.find(UV_SELECTOR_PREFIX)?;
    let rest = &body[start..];
    let end = rest.find('(')?;
    Some(rest[..end].trim().to_string())
}

fn fn_body<'a>(source: &'a str, fn_name: &str) -> &'a str {
    let needle = format!("fn {fn_name}(");
    let idx = source
        .find(&needle)
        .unwrap_or_else(|| panic!("`{needle}` not found in forward.wgsl"));
    extract_balanced(source, idx, '{', '}')
}

/// The masked-shadow pass alpha-tests with the forward pass's UV set and vertex alpha.
#[test]
fn shadow_masked_uses_the_forward_pass_uv_set() {
    let source = include_str!("../src/shaders/forward.wgsl");

    let vs_body = fn_body(source, "vs_shadow_masked");
    assert!(
        vs_body.contains("uv1"),
        "vs_shadow_masked must reference the uv1 input member to pick the base-colour UV set the same way fs_main does; body:\n{vs_body}"
    );

    // The selection may be inlined or a shared helper; either way it must branch on material_flags.
    if !vs_body.contains("material_flags") {
        let selector = uv_selector_called_in(vs_body).unwrap_or_else(|| {
            panic!(
                "vs_shadow_masked neither branches on material_flags itself nor calls a \
                 `{UV_SELECTOR_PREFIX}*` helper - the masked-shadow pass is no longer picking the \
                 base-colour UV set; body:\n{vs_body}"
            )
        });

        let selector_body = fn_body(source, &selector);
        assert!(
            selector_body.contains("material_flags"),
            "`{selector}`, the UV selector vs_shadow_masked calls, must branch on material_flags; body:\n{selector_body}"
        );
        assert!(
            selector_body.contains("uv1"),
            "`{selector}` must be able to return the uv1 set; body:\n{selector_body}"
        );

        // Definition plus two call sites; one would mean the passes drifted apart.
        let mentions = source.matches(&format!("{selector}(")).count();
        assert!(
            mentions >= 3,
            "`{selector}` is referenced {mentions} time(s) (definition + call sites); the masked-shadow \
             pass and the forward pass must share ONE selector, so at least two call sites are expected"
        );
    }

    let fs_body = fn_body(source, "fs_shadow_masked");
    let if_idx = fs_body.find("if(").unwrap_or_else(|| {
        panic!("fs_shadow_masked must contain the discard test; body:\n{fs_body}")
    });
    let mut condition = extract_balanced(fs_body, if_idx + 2, '(', ')');
    // The outline's silhouette asks the same helper.
    if condition.contains("cut_out_0(") {
        condition = fn_body(source, "cut_out_0");
    }
    assert!(
        condition.contains("base_color"),
        "fs_shadow_masked's discard test must include the base-colour alpha factor; condition:\n{condition}"
    );
    assert!(
        condition.contains("textureSample"),
        "fs_shadow_masked's discard test must include the base-colour texture sample; condition:\n{condition}"
    );
    assert!(
        condition.contains("alpha"),
        "fs_shadow_masked's discard test must multiply in the vertex-colour alpha, matching fs_main's three-factor product; condition:\n{condition}"
    );
}
