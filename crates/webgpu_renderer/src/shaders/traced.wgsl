struct TraceTile_std140_0
{
    @align(16) rect_0 : vec4<u32>,
    @align(16) samples_0 : vec4<u32>,
};

@binding(2) @group(0) var<uniform> traceTile_0 : TraceTile_std140_0;
struct _MatrixStorage_float4x4_ColMajorstd140_0
{
    @align(16) data_0 : array<vec4<f32>, i32(4)>,
};

struct CloudParams_std140_0
{
    @align(16) cloudMeshScale_0 : vec4<f32>,
    @align(16) cloudMeshOffset_0 : vec4<f32>,
    @align(16) cloudParameters_0 : vec4<f32>,
    @align(16) cloudLightMarch_0 : vec4<f32>,
};

struct FogParams_std140_0
{
    @align(16) air_0 : vec4<f32>,
    @align(16) sky_0 : vec4<f32>,
    @align(16) eye_0 : vec4<f32>,
    @align(16) axis_0 : vec4<f32>,
    @align(16) corner_0 : vec4<f32>,
    @align(16) across_0 : vec4<f32>,
    @align(16) down_0 : vec4<f32>,
    @align(16) to_sun_0 : vec4<f32>,
    @align(16) sun_0 : vec4<f32>,
    @align(16) far_takes_0 : vec4<f32>,
    @align(16) far_molecules_0 : vec4<f32>,
    @align(16) far_haze_0 : vec4<f32>,
    @align(16) far_glow_0 : vec4<f32>,
};

struct SkyVisibilityGrid_std140_0
{
    @align(16) across_1 : vec4<f32>,
    @align(16) up_0 : vec4<f32>,
    @align(16) along_0 : vec4<f32>,
    @align(16) extent_cell_0 : vec4<f32>,
};

struct TraceFrame_std140_0
{
    @align(16) size_0 : vec4<u32>,
    @align(16) inv_view_proj_0 : _MatrixStorage_float4x4_ColMajorstd140_0,
    @align(16) light_dir_0 : vec4<f32>,
    @align(16) light_radiance_0 : vec4<f32>,
    @align(16) furnace_0 : vec4<f32>,
    @align(16) view_proj_0 : _MatrixStorage_float4x4_ColMajorstd140_0,
    @align(16) lights_0 : vec4<u32>,
    @align(16) sky_turn_0 : vec4<f32>,
    @align(16) sky_ground_0 : vec4<f32>,
    @align(16) cloud_shadow_gate_0 : vec4<f32>,
    @align(16) cloud_params_0 : CloudParams_std140_0,
    @align(16) fog_0 : FogParams_std140_0,
    @align(16) seen_0 : SkyVisibilityGrid_std140_0,
};

@binding(0) @group(0) var<uniform> traceFrame_0 : TraceFrame_std140_0;
@binding(1) @group(2) var tracerSkybox_0 : texture_cube<f32>;

@binding(5) @group(2) var tracerIblSampler_0 : sampler;

@binding(1) @group(1) var<storage, read> tracerTriangles_0 : array<vec4<u32>>;

struct TraceSceneInfo_std140_0
{
    @align(16) tlas_root_0 : u32,
    @align(4) instance_base_0 : u32,
    @align(8) material_base_0 : u32,
    @align(4) instance_count_0 : u32,
    @align(16) material_count_0 : u32,
    @align(4) srgb_layer_size_0 : u32,
    @align(8) linear_layer_size_0 : u32,
    @align(4) emitter_base_0 : u32,
};

@binding(4) @group(1) var<uniform> tracerInfo_0 : TraceSceneInfo_std140_0;
@binding(0) @group(1) var<storage, read> tracerRecords_0 : array<vec4<f32>>;

@binding(2) @group(1) var<storage, read> tracerPositions_0 : array<vec4<f32>>;

@binding(3) @group(1) var<storage, read> tracerVertices_0 : array<vec4<u32>>;

@binding(10) @group(1) var<storage, read> tracerVertexExtras_0 : array<vec4<u32>>;

@binding(5) @group(1) var tracerSrgbLayers_0 : texture_2d_array<f32>;

@binding(8) @group(1) var tracerNearestSampler_0 : sampler;

@binding(7) @group(1) var tracerLinearSampler_0 : sampler;

@binding(6) @group(1) var tracerLinearLayers_0 : texture_2d_array<f32>;

@binding(0) @group(2) var<storage, read> tracerLights_0 : array<vec4<f32>>;

@binding(1) @group(0) var<storage, read_write> traceAccumulation_0 : array<vec4<f32>>;

@binding(9) @group(1) var<storage, read> tracerNodeMax_0 : array<vec4<f32>>;

@binding(2) @group(2) var tracerIrradiance_0 : texture_cube<f32>;

@binding(3) @group(2) var tracerPrefiltered_0 : texture_cube<f32>;

@binding(4) @group(2) var tracerBrdfLut_0 : texture_2d<f32>;

@binding(6) @group(2) var tracerCloudShadow_0 : texture_2d<f32>;

@binding(7) @group(2) var tracerSkyView_0 : texture_2d<f32>;

@binding(8) @group(2) var tracerFogVolume_0 : texture_3d<f32>;

@binding(9) @group(2) var tracerSkyVisibility_0 : texture_3d<f32>;

@binding(10) @group(2) var tracerSkyTable_0 : texture_2d<f32>;

struct EmitterPoint_0
{
     instance_0 : u32,
     triangle_0 : u32,
     barycentrics_0 : vec2<f32>,
     position_0 : vec3<f32>,
     normal_0 : vec3<f32>,
     density_0 : f32,
};

fn TracerScene_emitter_instances_0() -> u32
{
    var _S1 : u32;
    if(((traceFrame_0.sky_turn_0.w) > 0.5f))
    {
        _S1 = tracerInfo_0.instance_count_0;
    }
    else
    {
        _S1 = u32(0);
    }
    return _S1;
}

fn drawn_index_0( u_0 : f32,  count_0 : u32) -> u32
{
    return min(u32(u_0 * f32(count_0)), count_0 - u32(1));
}

struct EmitterCell_0
{
     keep_0 : f32,
     other_0 : u32,
     chance_0 : f32,
     item_0 : u32,
};

fn EmitterCell_x24init_0( keep_1 : f32,  other_1 : u32,  chance_1 : f32,  item_1 : u32) -> EmitterCell_0
{
    var _S2 : EmitterCell_0;
    _S2.keep_0 = keep_1;
    _S2.other_0 = other_1;
    _S2.chance_0 = chance_1;
    _S2.item_0 = item_1;
    return _S2;
}

fn load_emitter_0( record_0 : u32) -> EmitterCell_0
{
    var cell_0 : vec4<f32> = tracerRecords_0[record_0];
    return EmitterCell_x24init_0(cell_0.x, (bitcast<u32>((cell_0.y))), cell_0.z, (bitcast<u32>((cell_0.w))));
}

fn load_instance_emitter_0( index_0 : u32) -> EmitterCell_0
{
    return load_emitter_0(tracerInfo_0.instance_base_0 + index_0 * u32(8) + u32(8) - u32(1));
}

fn TracerScene_emitter_instance_0( index_1 : u32) -> EmitterCell_0
{
    return load_instance_emitter_0(index_1);
}

fn load_triangle_emitter_0( index_2 : u32) -> EmitterCell_0
{
    return load_emitter_0(tracerInfo_0.emitter_base_0 + index_2);
}

fn TracerScene_emitter_triangle_0( index_3 : u32) -> EmitterCell_0
{
    return load_triangle_emitter_0(index_3);
}

fn triangle_point_0( u_1 : vec2<f32>) -> vec2<f32>
{
    var _S3 : f32 = u_1.y;
    var _S4 : f32 = u_1.x;
    var _S5 : vec2<f32>;
    if((_S3 > _S4))
    {
        var _S6 : f32 = 0.5f * _S4;
        _S5 = vec2<f32>(_S6, _S3 - _S6);
    }
    else
    {
        var _S7 : f32 = 0.5f * _S3;
        _S5 = vec2<f32>(_S4 - _S7, _S7);
    }
    return _S5;
}

struct EmitterCorners_0
{
     a_0 : vec3<f32>,
     b_0 : vec3<f32>,
     c_0 : vec3<f32>,
};

struct TraceInstance_0
{
     world_to_object_0 : array<vec4<f32>, i32(3)>,
     object_to_world_0 : array<vec4<f32>, i32(3)>,
     blas_root_0 : u32,
     flags_0 : u32,
     primitive_0 : u32,
     mesh_0 : u32,
};

fn load_instance_0( index_4 : u32) -> TraceInstance_0
{
    var base_0 : u32 = tracerInfo_0.instance_base_0 + index_4 * u32(8);
    var inst_0 : TraceInstance_0;
    inst_0.world_to_object_0[i32(0)] = tracerRecords_0[base_0];
    inst_0.world_to_object_0[i32(1)] = tracerRecords_0[base_0 + u32(1)];
    inst_0.world_to_object_0[i32(2)] = tracerRecords_0[base_0 + u32(2)];
    inst_0.object_to_world_0[i32(0)] = tracerRecords_0[base_0 + u32(3)];
    inst_0.object_to_world_0[i32(1)] = tracerRecords_0[base_0 + u32(4)];
    inst_0.object_to_world_0[i32(2)] = tracerRecords_0[base_0 + u32(5)];
    var tail_0 : vec4<u32> = (bitcast<vec4<u32>>((tracerRecords_0[base_0 + u32(6)])));
    inst_0.blas_root_0 = tail_0.x;
    inst_0.flags_0 = tail_0.y;
    inst_0.primitive_0 = tail_0.z;
    inst_0.mesh_0 = tail_0.w;
    return inst_0;
}

fn trace_position_0( vertex_0 : u32) -> vec3<f32>
{
    return tracerPositions_0[vertex_0].xyz;
}

fn transform_point_0( rows_0 : array<vec4<f32>, i32(3)>,  p_0 : vec3<f32>) -> vec3<f32>
{
    var h_0 : vec4<f32> = vec4<f32>(p_0, 1.0f);
    return vec3<f32>(dot(rows_0[i32(0)], h_0), dot(rows_0[i32(1)], h_0), dot(rows_0[i32(2)], h_0));
}

fn world_corners_0( instance_1 : u32,  triangle_1 : u32) -> EmitterCorners_0
{
    var inst_1 : TraceInstance_0 = load_instance_0(instance_1);
    var tri_0 : vec4<u32> = tracerTriangles_0[triangle_1];
    var o_0 : EmitterCorners_0;
    o_0.a_0 = transform_point_0(inst_1.object_to_world_0, trace_position_0(tri_0.x));
    o_0.b_0 = transform_point_0(inst_1.object_to_world_0, trace_position_0(tri_0.y));
    o_0.c_0 = transform_point_0(inst_1.object_to_world_0, trace_position_0(tri_0.z));
    return o_0;
}

fn TracerScene_emitter_corners_0( instance_2 : u32,  triangle_2 : u32) -> EmitterCorners_0
{
    return world_corners_0(instance_2, triangle_2);
}

fn emitter_span_0( corners_0 : EmitterCorners_0) -> vec3<f32>
{
    return cross(corners_0.b_0 - corners_0.a_0, corners_0.c_0 - corners_0.a_0);
}

fn density_over_0( chance_2 : f32,  span_0 : vec3<f32>) -> f32
{
    return chance_2 / max(0.5f * length(span_0), 9.99999968265522539e-21f);
}

fn draw_emitter_0( which_0 : vec2<f32>,  part_0 : vec2<f32>,  place_0 : vec2<f32>) -> EmitterPoint_0
{
    var o_1 : EmitterPoint_0;
    var _S8 : u32 = drawn_index_0(which_0.x, TracerScene_emitter_instances_0());
    o_1.instance_0 = _S8;
    var _S9 : EmitterCell_0 = TracerScene_emitter_instance_0(_S8);
    var of_instance_0 : EmitterCell_0;
    if(((which_0.y) >= (_S9.keep_0)))
    {
        o_1.instance_0 = _S9.other_0;
        of_instance_0 = TracerScene_emitter_instance_0(_S9.other_0);
    }
    else
    {
        of_instance_0 = _S9;
    }
    var first_0 : u32 = of_instance_0.item_0 + u32(1);
    var _S10 : EmitterCell_0 = TracerScene_emitter_triangle_0(first_0 + drawn_index_0(part_0.x, TracerScene_emitter_triangle_0(of_instance_0.item_0).item_0));
    var of_triangle_0 : EmitterCell_0;
    if(((part_0.y) >= (_S10.keep_0)))
    {
        of_triangle_0 = TracerScene_emitter_triangle_0(first_0 + _S10.other_0);
    }
    else
    {
        of_triangle_0 = _S10;
    }
    o_1.triangle_0 = of_triangle_0.item_0;
    var _S11 : vec2<f32> = triangle_point_0(place_0);
    o_1.barycentrics_0 = _S11;
    var _S12 : EmitterCorners_0 = TracerScene_emitter_corners_0(o_1.instance_0, of_triangle_0.item_0);
    var _S13 : f32 = _S11.x;
    var _S14 : f32 = _S11.y;
    o_1.position_0 = _S12.a_0 * vec3<f32>((1.0f - _S13 - _S14)) + _S12.b_0 * vec3<f32>(_S13) + _S12.c_0 * vec3<f32>(_S14);
    var span_1 : vec3<f32> = emitter_span_0(_S12);
    o_1.normal_0 = span_1 / vec3<f32>(max(length(span_1), 9.99999968265522539e-21f));
    o_1.density_0 = density_over_0(of_instance_0.chance_0 * of_triangle_0.chance_0, span_1);
    return o_1;
}

struct SkyDraw_0
{
     direction_0 : vec3<f32>,
     pdf_0 : f32,
};

fn cube_direction_0( face_0 : u32,  uv_0 : vec2<f32>) -> vec3<f32>
{
    var a_1 : f32 = 2.0f * uv_0.x - 1.0f;
    var b_1 : f32 = 1.0f - 2.0f * uv_0.y;
    var dir_0 : vec3<f32>;
    switch(face_0)
    {
    case u32(0):
        {
            dir_0 = vec3<f32>(1.0f, b_1, - a_1);
        }
    case u32(1):
        {
            dir_0 = vec3<f32>(-1.0f, b_1, a_1);
        }
    case u32(2):
        {
            dir_0 = vec3<f32>(a_1, 1.0f, - b_1);
        }
    case u32(3):
        {
            dir_0 = vec3<f32>(a_1, -1.0f, b_1);
        }
    case u32(4):
        {
            dir_0 = vec3<f32>(a_1, b_1, 1.0f);
        }
    default :
        {
            dir_0 = vec3<f32>(- a_1, b_1, -1.0f);
        }
    }
    return normalize(dir_0);
}

fn turn_about_up_0( dir_1 : vec3<f32>,  yaw_0 : f32) -> vec3<f32>
{
    var c_1 : f32 = cos(yaw_0);
    var s_0 : f32 = sin(yaw_0);
    var _S15 : f32 = dir_1.x;
    var _S16 : f32 = dir_1.z;
    return vec3<f32>(c_1 * _S15 + s_0 * _S16, dir_1.y, c_1 * _S16 - s_0 * _S15);
}

fn sky_cell_density_0( share_0 : f32,  uv_1 : vec2<f32>) -> f32
{
    var at_0 : vec2<f32> = vec2<f32>(2.0f) * uv_1 - vec2<f32>(1.0f);
    var squared_0 : f32 = 1.0f + dot(at_0, at_0);
    return share_0 * squared_0 * sqrt(squared_0) / 24.0f;
}

fn draw_sky_0( pick_0 : vec2<f32>,  within_0 : vec2<f32>) -> SkyDraw_0
{
    var _S17 : u32 = u32(traceFrame_0.sky_turn_0.z);
    var index_5 : u32 = drawn_index_0(pick_0.x, u32(6) * _S17 * _S17);
    var _S18 : u32 = u32(traceFrame_0.sky_turn_0.z);
    var _S19 : u32 = index_5 % _S18;
    var _S20 : i32 = i32(_S19);
    var _S21 : u32 = index_5 / _S18;
    var _S22 : vec3<i32> = vec3<i32>(_S20, i32(_S21), i32(0));
    var _S23 : vec4<f32> = (textureLoad((tracerSkyTable_0), ((_S22)).xy, ((_S22)).z));
    var kept_0 : bool = ((pick_0.y) < (_S23.x));
    var index_6 : u32;
    if(!kept_0)
    {
        index_6 = u32(_S23.y);
    }
    else
    {
        index_6 = index_5;
    }
    var row_0 : u32 = index_6 / _S17;
    var _S24 : u32 = index_6 % _S17;
    var _S25 : f32 = f32(_S24);
    var _S26 : u32 = row_0 % _S17;
    var uv_2 : vec2<f32> = (vec2<f32>(_S25, f32(_S26)) + within_0) / vec2<f32>(f32(_S17));
    var o_2 : SkyDraw_0;
    var _S27 : u32 = row_0 / _S17;
    o_2.direction_0 = turn_about_up_0(cube_direction_0(_S27, uv_2), - traceFrame_0.sky_turn_0.x);
    var _S28 : f32;
    if(kept_0)
    {
        _S28 = _S23.z;
    }
    else
    {
        _S28 = _S23.w;
    }
    o_2.pdf_0 = sky_cell_density_0(_S28, uv_2);
    return o_2;
}

struct LightSample_0
{
     radiance_0 : vec3<f32>,
     l_0 : vec3<f32>,
     distance_0 : f32,
     blends_0 : u32,
};

struct SurfaceLayers_0
{
     coat_0 : f32,
     coat_roughness_0 : f32,
     coat_normal_0 : vec3<f32>,
     coat_energy_0 : vec2<f32>,
     sheen_0 : vec3<f32>,
     sheen_roughness_0 : f32,
     sheen_seen_0 : f32,
     anisotropy_0 : f32,
     stretch_0 : vec3<f32>,
     stretch_alpha_0 : vec2<f32>,
     transmission_0 : f32,
     through_alpha_0 : f32,
     thickness_0 : f32,
     bend_0 : f32,
     absorption_0 : vec3<f32>,
     through_0 : vec3<f32>,
     film_0 : f32,
     film_ior_0 : f32,
     film_thickness_0 : f32,
     film_seen_0 : vec4<f32>,
};

struct TracedSurface_0
{
     position_1 : vec3<f32>,
     face_normal_0 : vec3<f32>,
     normal_1 : vec3<f32>,
     albedo_0 : vec3<f32>,
     emissive_0 : vec3<f32>,
     metallic_0 : f32,
     dielectric_0 : vec4<f32>,
     roughness_0 : f32,
     occlusion_0 : f32,
     coverage_0 : f32,
     unlit_0 : bool,
     layers_0 : SurfaceLayers_0,
     emitter_density_0 : f32,
};

struct RayCone_0
{
     width_0 : f32,
     spread_0 : f32,
};

struct TracedSegment_0
{
     origin_0 : vec3<f32>,
     tmin_0 : f32,
     direction_1 : vec3<f32>,
     tmax_0 : f32,
     cone_0 : RayCone_0,
     blends_1 : u32,
};

struct PathRng_0
{
     seed_0 : u32,
     index_7 : u32,
     dimension_0 : u32,
};

fn mix_bits_0( x_0 : u32) -> u32
{
    var state_0 : u32 = x_0 * u32(747796405) + u32(2891336453);
    var word_0 : u32 = ((((state_0 >> ((((state_0 >> (u32(28)))) + u32(4))))) ^ (state_0))) * u32(277803737);
    return (((word_0 >> (u32(22)))) ^ (word_0));
}

fn owen_scramble_0( x_1 : u32,  seed_1 : u32) -> u32
{
    var _S29 : u32 = reverseBits(x_1);
    var _S30 : u32 = (((_S29 ^ ((_S29 * u32(1025551850))))) + seed_1) * ((((seed_1 >> (u32(16)))) | (u32(1))));
    var _S31 : u32 = (_S30 ^ ((_S30 * u32(89287766))));
    return reverseBits((_S31 ^ ((_S31 * u32(1403136100)))));
}

fn sobol_second_0( index_8 : u32) -> u32
{
    var x_2 : u32 = reverseBits(index_8);
    var x_3 : u32 = (x_2 ^ (((x_2 << (u32(16))))));
    var x_4 : u32 = (x_3 ^ (((((x_3 & (u32(16711935)))) << (u32(8))))));
    var x_5 : u32 = (x_4 ^ (((((x_4 & (u32(252645135)))) << (u32(4))))));
    var x_6 : u32 = (x_5 ^ (((((x_5 & (u32(858993459)))) << (u32(2))))));
    return (x_6 ^ (((((x_6 & (u32(1431655765)))) << (u32(1))))));
}

fn rng_next_0( rng_0 : ptr<function, PathRng_0>) -> f32
{
    var pair_0 : u32 = mix_bits_0((((*rng_0).seed_0) ^ ((mix_bits_0((((*rng_0).dimension_0) >> (u32(1))))))));
    var index_9 : u32 = owen_scramble_0((*rng_0).index_7, pair_0);
    var second_0 : bool = ((((*rng_0).dimension_0) & (u32(1)))) != u32(0);
    var bits_0 : u32;
    if(second_0)
    {
        bits_0 = sobol_second_0(index_9);
    }
    else
    {
        bits_0 = reverseBits(index_9);
    }
    (*rng_0).dimension_0 = (*rng_0).dimension_0 + u32(1);
    var _S32 : u32;
    if(second_0)
    {
        _S32 = u32(2);
    }
    else
    {
        _S32 = u32(1);
    }
    return f32(owen_scramble_0(bits_0, mix_bits_0((pair_0 ^ (_S32))))) / 4.294967296e+09f;
}

fn rng_next_pair_0( rng_1 : ptr<function, PathRng_0>) -> vec2<f32>
{
    (*rng_1).dimension_0 = (*rng_1).dimension_0 + ((((*rng_1).dimension_0) & (u32(1))));
    var x_7 : f32 = rng_next_0(&((*rng_1)));
    var _S33 : f32 = rng_next_0(&((*rng_1)));
    return vec2<f32>(x_7, _S33);
}

fn goes_through_0( layers_1 : SurfaceLayers_0,  n_0 : vec3<f32>,  l_1 : vec3<f32>) -> bool
{
    var _S34 : bool;
    if(((layers_1.transmission_0) > 0.0f))
    {
        _S34 = ((dot(n_0, l_1)) < 0.0f);
    }
    else
    {
        _S34 = false;
    }
    return _S34;
}

fn ray_start_0( s_1 : TracedSurface_0,  l_2 : vec3<f32>) -> vec3<f32>
{
    var side_0 : f32;
    if(goes_through_0(s_1.layers_0, s_1.normal_1, l_2))
    {
        side_0 = -1.0f;
    }
    else
    {
        side_0 = 1.0f;
    }
    return s_1.position_1 + s_1.face_normal_0 * vec3<f32>((9.9999997473787516e-05f * side_0));
}

fn surface_reflectance_0( albedo_1 : vec3<f32>,  metallic_1 : f32,  dielectric_1 : vec4<f32>) -> vec4<f32>
{
    return mix(dielectric_1, vec4<f32>(albedo_1, 1.0f), vec4<f32>(metallic_1));
}

fn filmed_0( reflectance_0 : vec4<f32>,  layers_2 : SurfaceLayers_0) -> vec4<f32>
{
    return mix(reflectance_0, layers_2.film_seen_0, vec4<f32>(layers_2.film_0));
}

fn hit_reflectance_0( s_2 : TracedSurface_0) -> vec4<f32>
{
    return filmed_0(surface_reflectance_0(s_2.albedo_0, s_2.metallic_0, s_2.dielectric_0), s_2.layers_0);
}

struct Bounce_0
{
     direction_2 : vec3<f32>,
     weight_0 : vec3<f32>,
     pdf_1 : f32,
};

fn has_sheen_0( layers_3 : SurfaceLayers_0) -> bool
{
    return ((max(layers_3.sheen_0.x, max(layers_3.sheen_0.y, layers_3.sheen_0.z))) > 0.0f);
}

fn has_layers_0( layers_4 : SurfaceLayers_0) -> bool
{
    var _S35 : bool;
    if(((layers_4.coat_0) > 0.0f))
    {
        _S35 = true;
    }
    else
    {
        _S35 = has_sheen_0(layers_4);
    }
    if(_S35)
    {
        _S35 = true;
    }
    else
    {
        _S35 = ((layers_4.anisotropy_0) > 0.0f);
    }
    if(_S35)
    {
        _S35 = true;
    }
    else
    {
        _S35 = ((layers_4.transmission_0) > 0.0f);
    }
    if(_S35)
    {
        _S35 = true;
    }
    else
    {
        _S35 = ((layers_4.film_0) > 0.0f);
    }
    return _S35;
}

fn fresnel_schlick_0( cos_theta_0 : f32,  reflectance_1 : vec4<f32>) -> vec3<f32>
{
    var _S36 : vec3<f32> = reflectance_1.xyz;
    return _S36 + (vec3<f32>(reflectance_1.w) - _S36) * vec3<f32>(pow(clamp(1.0f - cos_theta_0, 0.0f, 1.0f), 5.0f));
}

fn specular_lobe_probability_0( albedo_2 : vec3<f32>,  metallic_2 : f32,  reflectance_2 : vec4<f32>,  n_dot_v_0 : f32) -> f32
{
    const LUMA_0 : vec3<f32> = vec3<f32>(0.2125999927520752f, 0.71520000696182251f, 0.072200000286102295f);
    var fresnel_0 : vec3<f32> = fresnel_schlick_0(n_dot_v_0, reflectance_2);
    var specular_0 : f32 = dot(fresnel_0, LUMA_0);
    return clamp(specular_0 / max(specular_0 + dot((vec3<f32>(1.0f) - fresnel_0) * vec3<f32>((1.0f - metallic_2)) * albedo_2, LUMA_0), 9.99999997475242708e-07f), 0.10000000149011612f, 1.0f);
}

fn ggx_visible_normal_pdf_0( n_dot_v_1 : f32,  n_dot_h_0 : f32,  alpha_0 : f32) -> f32
{
    var a2_0 : f32 = alpha_0 * alpha_0;
    var d_0 : f32 = n_dot_h_0 * n_dot_h_0 * (a2_0 - 1.0f) + 1.0f;
    return a2_0 / (3.1415927410125732f * d_0 * d_0) * (2.0f * n_dot_v_1 / (n_dot_v_1 + sqrt(a2_0 + (1.0f - a2_0) * n_dot_v_1 * n_dot_v_1))) / (4.0f * n_dot_v_1);
}

fn smith_k_sampled_0( roughness_1 : f32) -> f32
{
    var _S37 : f32 = max(roughness_1, 0.045000001788139343f);
    return _S37 * _S37 / 2.0f;
}

fn distribution_ggx_0( n_dot_h_1 : f32,  roughness_2 : f32) -> f32
{
    var _S38 : f32 = max(roughness_2, 0.045000001788139343f);
    var a_2 : f32 = _S38 * _S38;
    var a2_1 : f32 = a_2 * a_2;
    var denom_0 : f32 = n_dot_h_1 * n_dot_h_1 * (a2_1 - 1.0f) + 1.0f;
    return a2_1 / (3.1415927410125732f * max(denom_0 * denom_0, 9.99999968265522539e-21f));
}

fn geometry_smith_k_0( n_dot_v_2 : f32,  n_dot_l_0 : f32,  k_0 : f32) -> f32
{
    var _S39 : f32 = 1.0f - k_0;
    return n_dot_v_2 / max(n_dot_v_2 * _S39 + k_0, 9.99999997475242708e-07f) * (n_dot_l_0 / max(n_dot_l_0 * _S39 + k_0, 9.99999997475242708e-07f));
}

fn ggx_single_scatter_0( n_dot_v_3 : f32,  n_dot_l_1 : f32,  n_dot_h_2 : f32,  h_dot_v_0 : f32,  roughness_3 : f32,  reflectance_3 : vec4<f32>,  k_1 : f32) -> vec3<f32>
{
    return vec3<f32>((distribution_ggx_0(n_dot_h_2, roughness_3) * geometry_smith_k_0(n_dot_v_3, n_dot_l_1, k_1))) * fresnel_schlick_0(h_dot_v_0, reflectance_3) / vec3<f32>(max(4.0f * n_dot_v_3 * n_dot_l_1, 9.99999997475242708e-07f));
}

fn multiscatter_gain_0( energy_0 : vec2<f32>,  reflectance_4 : vec4<f32>) -> vec3<f32>
{
    return vec3<f32>(1.0f) + reflectance_4.xyz * vec3<f32>((1.0f / max(energy_0.x + energy_0.y, 0.0010000000474974513f) - 1.0f));
}

fn specular_albedo_0( energy_1 : vec2<f32>,  reflectance_5 : vec4<f32>) -> vec3<f32>
{
    return multiscatter_gain_0(energy_1, reflectance_5) * (reflectance_5.xyz * vec3<f32>(energy_1.x) + vec3<f32>((reflectance_5.w * energy_1.y)));
}

fn lambert_diffuse_0( albedo_3 : vec3<f32>) -> vec3<f32>
{
    return albedo_3 / vec3<f32>(3.1415927410125732f);
}

fn brdf_smith_k_0( n_1 : vec3<f32>,  v_0 : vec3<f32>,  l_3 : vec3<f32>,  albedo_4 : vec3<f32>,  metallic_3 : f32,  roughness_4 : f32,  reflectance_6 : vec4<f32>,  radiance_1 : vec3<f32>,  k_2 : f32,  energy_2 : vec2<f32>) -> vec3<f32>
{
    var h_1 : vec3<f32> = normalize(l_3 + v_0);
    var _S40 : f32 = max(dot(n_1, l_3), 0.0f);
    return (saturate(vec3<f32>(1.0f) - specular_albedo_0(energy_2, reflectance_6)) * vec3<f32>((1.0f - metallic_3)) * lambert_diffuse_0(albedo_4) + multiscatter_gain_0(energy_2, reflectance_6) * ggx_single_scatter_0(max(dot(n_1, v_0), 9.9999997473787516e-05f), _S40, max(dot(n_1, h_1), 0.0f), max(dot(h_1, v_0), 0.0f), max(roughness_4, 0.045000001788139343f), reflectance_6, k_2)) * radiance_1 * vec3<f32>(_S40);
}

fn brdf_sampled_0( n_2 : vec3<f32>,  v_1 : vec3<f32>,  l_4 : vec3<f32>,  albedo_5 : vec3<f32>,  metallic_4 : f32,  roughness_5 : f32,  reflectance_7 : vec4<f32>,  energy_3 : vec2<f32>) -> vec3<f32>
{
    return brdf_smith_k_0(n_2, v_1, l_4, albedo_5, metallic_4, roughness_5, reflectance_7, vec3<f32>(1.0f), smith_k_sampled_0(roughness_5), energy_3);
}

fn bounce_towards_0( direction_3 : vec3<f32>,  n_3 : vec3<f32>,  face_normal_1 : vec3<f32>,  v_2 : vec3<f32>,  albedo_6 : vec3<f32>,  metallic_5 : f32,  roughness_6 : f32,  reflectance_8 : vec4<f32>,  energy_4 : vec2<f32>) -> Bounce_0
{
    var o_3 : Bounce_0;
    var _S41 : vec3<f32> = normalize(direction_3);
    o_3.direction_2 = _S41;
    o_3.weight_0 = vec3<f32>(0.0f);
    o_3.pdf_1 = 0.0f;
    var n_dot_l_2 : f32 = dot(n_3, _S41);
    var _S42 : bool;
    if((n_dot_l_2 <= 0.0f))
    {
        _S42 = true;
    }
    else
    {
        _S42 = ((dot(face_normal_1, o_3.direction_2)) <= 0.0f);
    }
    if(_S42)
    {
        return o_3;
    }
    var _S43 : f32 = max(dot(n_3, v_2), 9.9999997473787516e-05f);
    var specular_1 : f32 = specular_lobe_probability_0(albedo_6, metallic_5, reflectance_8, _S43);
    var _S44 : f32 = specular_1 * ggx_visible_normal_pdf_0(_S43, max(dot(n_3, normalize(v_2 + o_3.direction_2)), 0.0f), roughness_6 * roughness_6) + (1.0f - specular_1) * n_dot_l_2 / 3.1415927410125732f;
    o_3.pdf_1 = _S44;
    o_3.weight_0 = brdf_sampled_0(n_3, v_2, o_3.direction_2, albedo_6, metallic_5, roughness_6, reflectance_8, energy_4) / vec3<f32>(max(_S44, 9.99999997475242708e-07f));
    return o_3;
}

fn layers_face_0( layers_5 : SurfaceLayers_0,  n_4 : vec3<f32>,  l_5 : vec3<f32>) -> bool
{
    var _S45 : bool;
    if(((dot(n_4, l_5)) > 0.0f))
    {
        _S45 = true;
    }
    else
    {
        _S45 = goes_through_0(layers_5, n_4, l_5);
    }
    if(_S45)
    {
        _S45 = true;
    }
    else
    {
        if(((layers_5.coat_0) > 0.0f))
        {
            _S45 = ((dot(layers_5.coat_normal_0, l_5)) > 0.0f);
        }
        else
        {
            _S45 = false;
        }
    }
    return _S45;
}

fn coat_albedo_0( layers_6 : SurfaceLayers_0) -> f32
{
    return layers_6.coat_0 * specular_albedo_0(layers_6.coat_energy_0, vec4<f32>(0.039999999105930328f, 0.039999999105930328f, 0.039999999105930328f, 1.0f)).x;
}

fn coat_transmission_0( layers_7 : SurfaceLayers_0) -> f32
{
    return 1.0f - coat_albedo_0(layers_7);
}

fn sheen_albedo_0( layers_8 : SurfaceLayers_0) -> vec3<f32>
{
    return layers_8.sheen_0 * vec3<f32>(min(layers_8.sheen_seen_0, 1.0f));
}

fn sheen_transmission_0( layers_9 : SurfaceLayers_0) -> f32
{
    var kept_1 : vec3<f32> = sheen_albedo_0(layers_9);
    return 1.0f - max(kept_1.x, max(kept_1.y, kept_1.z));
}

fn layers_transmission_0( layers_10 : SurfaceLayers_0) -> f32
{
    return coat_transmission_0(layers_10) * sheen_transmission_0(layers_10);
}

fn through_share_0( albedo_7 : vec3<f32>,  metallic_6 : f32,  reflectance_9 : vec4<f32>,  energy_5 : vec2<f32>,  layers_11 : SurfaceLayers_0) -> vec3<f32>
{
    return saturate(vec3<f32>(1.0f) - specular_albedo_0(energy_5, reflectance_9)) * vec3<f32>(((1.0f - metallic_6) * layers_11.transmission_0)) * albedo_7;
}

fn layered_chances_0( albedo_8 : vec3<f32>,  metallic_7 : f32,  reflectance_10 : vec4<f32>,  energy_6 : vec2<f32>,  layers_12 : SurfaceLayers_0) -> vec4<f32>
{
    const LUMA_1 : vec3<f32> = vec3<f32>(0.2125999927520752f, 0.71520000696182251f, 0.072200000286102295f);
    var mirrored_0 : vec3<f32> = specular_albedo_0(energy_6, reflectance_10);
    var under_all_0 : f32 = layers_transmission_0(layers_12);
    var _S46 : f32 = coat_albedo_0(layers_12);
    var _S47 : f32 = under_all_0 * dot(mirrored_0, LUMA_1);
    var _S48 : f32 = under_all_0 * dot(saturate(vec3<f32>(1.0f) - mirrored_0) * vec3<f32>((1.0f - metallic_7)) * albedo_8 * vec3<f32>((1.0f - layers_12.transmission_0)), LUMA_1);
    var _S49 : f32 = coat_transmission_0(layers_12) * dot(sheen_albedo_0(layers_12), LUMA_1);
    var _S50 : f32;
    if((_S46 > 0.0f))
    {
        _S50 = max(_S46, 0.10000000149011612f);
    }
    else
    {
        _S50 = 0.0f;
    }
    var _S51 : f32;
    if((_S47 > 0.0f))
    {
        _S51 = max(_S47, 0.10000000149011612f);
    }
    else
    {
        _S51 = 0.0f;
    }
    var _S52 : f32;
    if((_S48 > 0.0f))
    {
        _S52 = max(_S48, 0.10000000149011612f);
    }
    else
    {
        _S52 = 0.0f;
    }
    var _S53 : f32;
    if((_S49 > 0.0f))
    {
        _S53 = max(_S49, 0.10000000149011612f);
    }
    else
    {
        _S53 = 0.0f;
    }
    var chances_0 : vec4<f32> = vec4<f32>(_S50, _S51, _S52, _S53);
    var through_1 : f32 = under_all_0 * dot(through_share_0(albedo_8, metallic_7, reflectance_10, energy_6, layers_12), LUMA_1);
    var _S54 : f32 = _S50 + _S51 + _S52 + _S53;
    if((through_1 > 0.0f))
    {
        _S50 = max(through_1, 0.10000000149011612f);
    }
    else
    {
        _S50 = 0.0f;
    }
    return chances_0 / vec4<f32>((_S54 + _S50));
}

fn stretched_frame_0( n_5 : vec3<f32>,  stretch_1 : vec3<f32>,  direction_4 : vec3<f32>) -> vec3<f32>
{
    return vec3<f32>(dot(direction_4, stretch_1), dot(direction_4, cross(n_5, stretch_1)), dot(direction_4, n_5));
}

fn stretched_distribution_0( h_2 : vec3<f32>,  alpha_1 : vec2<f32>) -> f32
{
    var slope_0 : vec2<f32> = h_2.xy / alpha_1;
    var _S55 : f32 = h_2.z;
    var d_1 : f32 = dot(slope_0, slope_0) + _S55 * _S55;
    return 1.0f / (3.1415927410125732f * alpha_1.x * alpha_1.y * d_1 * d_1);
}

fn stretched_pdf_0( v_3 : vec3<f32>,  h_3 : vec3<f32>,  alpha_2 : vec2<f32>) -> f32
{
    var aside_0 : vec2<f32> = alpha_2 * v_3.xy;
    var _S56 : f32 = max(v_3.z, 9.9999997473787516e-05f);
    return stretched_distribution_0(h_3, alpha_2) / (2.0f * (_S56 + sqrt(dot(aside_0, aside_0) + _S56 * _S56)));
}

fn base_pdf_0( n_6 : vec3<f32>,  v_4 : vec3<f32>,  h_4 : vec3<f32>,  roughness_7 : f32,  layers_13 : SurfaceLayers_0) -> f32
{
    if(((layers_13.anisotropy_0) > 0.0f))
    {
        return stretched_pdf_0(stretched_frame_0(n_6, layers_13.stretch_0, v_4), stretched_frame_0(n_6, layers_13.stretch_0, h_4), layers_13.stretch_alpha_0);
    }
    return ggx_visible_normal_pdf_0(max(dot(n_6, v_4), 9.9999997473787516e-05f), max(dot(n_6, h_4), 0.0f), roughness_7 * roughness_7);
}

fn through_chance_0( chances_1 : vec4<f32>,  layers_14 : SurfaceLayers_0) -> f32
{
    var _S57 : bool;
    if(((layers_14.transmission_0) <= 0.0f))
    {
        _S57 = true;
    }
    else
    {
        var _S58 : vec3<f32> = layers_14.through_0;
        _S57 = ((dot(_S58, _S58)) <= 0.0f);
    }
    if(_S57)
    {
        return 0.0f;
    }
    return saturate(1.0f - (chances_1.x + chances_1.y + chances_1.z + chances_1.w));
}

fn narrow_mirror_density_0( n_7 : vec3<f32>,  u_2 : vec3<f32>,  l_6 : vec3<f32>,  alpha_3 : f32) -> f32
{
    var h_5 : vec3<f32> = u_2 + l_6;
    var size_1 : f32 = dot(h_5, h_5);
    var _S59 : bool;
    if((size_1 < 9.999999960041972e-13f))
    {
        _S59 = true;
    }
    else
    {
        _S59 = ((dot(n_7, h_5)) <= 0.0f);
    }
    if(_S59)
    {
        return 0.0f;
    }
    var h_6 : vec3<f32> = h_5 / vec3<f32>(sqrt(size_1));
    var aside_1 : vec3<f32> = cross(n_7, h_6);
    var n_dot_h_3 : f32 = dot(n_7, h_6);
    var _S60 : f32 = max(dot(n_7, u_2), 9.9999997473787516e-05f);
    var a2_2 : f32 = alpha_3 * alpha_3;
    var d_2 : f32 = n_dot_h_3 * n_dot_h_3 * a2_2 + dot(aside_1, aside_1);
    return a2_2 * (2.0f / (_S60 + sqrt(a2_2 + (1.0f - a2_2) * _S60 * _S60))) / (12.566370964050293f * d_2 * d_2);
}

fn through_density_0( layers_15 : SurfaceLayers_0,  n_8 : vec3<f32>,  l_7 : vec3<f32>) -> f32
{
    var down_1 : f32 = - dot(n_8, l_7);
    var _S61 : bool;
    if((down_1 <= 0.0f))
    {
        _S61 = true;
    }
    else
    {
        _S61 = ((layers_15.through_alpha_0) <= 0.0f);
    }
    if(_S61)
    {
        _S61 = true;
    }
    else
    {
        _S61 = ((dot(n_8, layers_15.through_0)) <= 0.0f);
    }
    if(_S61)
    {
        return 0.0f;
    }
    return narrow_mirror_density_0(n_8, layers_15.through_0, l_7 + vec3<f32>((2.0f * down_1)) * n_8, layers_15.through_alpha_0) + narrow_mirror_density_0(n_8, layers_15.through_0, l_7, layers_15.through_alpha_0);
}

fn layered_pdf_0( n_9 : vec3<f32>,  v_5 : vec3<f32>,  l_8 : vec3<f32>,  roughness_8 : f32,  layers_16 : SurfaceLayers_0,  chances_2 : vec4<f32>) -> f32
{
    var h_7 : vec3<f32> = normalize(v_5 + l_8);
    var mirrored_1 : f32;
    if(((dot(n_9, h_7)) > 0.0f))
    {
        mirrored_1 = chances_2.y * base_pdf_0(n_9, v_5, h_7, roughness_8, layers_16);
    }
    else
    {
        mirrored_1 = 0.0f;
    }
    var _S62 : f32 = dot(n_9, l_8);
    var pdf_2 : f32 = mirrored_1 + chances_2.z * max(_S62, 0.0f) / 3.1415927410125732f;
    var pdf_3 : f32;
    if((_S62 > 0.0f))
    {
        pdf_3 = pdf_2 + chances_2.w / 6.2831854820251465f;
    }
    else
    {
        pdf_3 = pdf_2;
    }
    var _S63 : f32 = chances_2.x;
    var _S64 : bool;
    if((_S63 > 0.0f))
    {
        _S64 = ((dot(layers_16.coat_normal_0, h_7)) > 0.0f);
    }
    else
    {
        _S64 = false;
    }
    if(_S64)
    {
        var _S65 : f32 = layers_16.coat_roughness_0;
        pdf_3 = pdf_3 + _S63 * ggx_visible_normal_pdf_0(max(dot(layers_16.coat_normal_0, v_5), 9.9999997473787516e-05f), max(dot(layers_16.coat_normal_0, h_7), 0.0f), _S65 * _S65);
    }
    return pdf_3 + through_chance_0(chances_2, layers_16) * through_density_0(layers_16, n_9, l_8);
}

fn stretched_roughness_0( direction_5 : vec3<f32>,  alpha_4 : vec2<f32>) -> f32
{
    var _S66 : vec2<f32> = direction_5.xy;
    var squares_0 : vec2<f32> = _S66 * _S66;
    var aside_2 : f32 = squares_0.x + squares_0.y;
    var wide_0 : f32;
    if((aside_2 > 9.999999960041972e-13f))
    {
        wide_0 = dot(alpha_4 * alpha_4, squares_0) / aside_2;
    }
    else
    {
        wide_0 = alpha_4.x * alpha_4.y;
    }
    return sqrt(sqrt(wide_0));
}

fn smith_k_analytic_0( roughness_9 : f32) -> f32
{
    var r_0 : f32 = max(roughness_9, 0.045000001788139343f) + 1.0f;
    return r_0 * r_0 / 8.0f;
}

fn stretched_masking_0( direction_6 : vec3<f32>,  alpha_5 : vec2<f32>,  sampled_0 : bool) -> f32
{
    var roughness_10 : f32 = stretched_roughness_0(direction_6, alpha_5);
    var k_3 : f32;
    if(sampled_0)
    {
        k_3 = smith_k_sampled_0(roughness_10);
    }
    else
    {
        k_3 = smith_k_analytic_0(roughness_10);
    }
    var _S67 : f32 = max(direction_6.z, 9.9999997473787516e-05f);
    return _S67 / (_S67 * (1.0f - k_3) + k_3);
}

fn stretched_brdf_0( v_6 : vec3<f32>,  l_9 : vec3<f32>,  albedo_9 : vec3<f32>,  metallic_8 : f32,  alpha_6 : vec2<f32>,  reflectance_11 : vec4<f32>,  radiance_2 : vec3<f32>,  energy_7 : vec2<f32>,  sampled_1 : bool) -> vec3<f32>
{
    var _S68 : f32 = l_9.z;
    if((_S68 <= 0.0f))
    {
        return vec3<f32>(0.0f);
    }
    var h_8 : vec3<f32> = normalize(v_6 + l_9);
    return (saturate(vec3<f32>(1.0f) - specular_albedo_0(energy_7, reflectance_11)) * vec3<f32>((1.0f - metallic_8)) * lambert_diffuse_0(albedo_9) + multiscatter_gain_0(energy_7, reflectance_11) * fresnel_schlick_0(max(dot(h_8, v_6), 0.0f), reflectance_11) * vec3<f32>((stretched_distribution_0(h_8, alpha_6) * (stretched_masking_0(v_6, alpha_6, sampled_1) * stretched_masking_0(l_9, alpha_6, sampled_1)) / max(4.0f * max(v_6.z, 9.9999997473787516e-05f) * _S68, 9.99999997475242708e-07f)))) * radiance_2 * vec3<f32>(_S68);
}

fn base_brdf_0( n_10 : vec3<f32>,  v_7 : vec3<f32>,  l_10 : vec3<f32>,  albedo_10 : vec3<f32>,  metallic_9 : f32,  roughness_11 : f32,  reflectance_12 : vec4<f32>,  radiance_3 : vec3<f32>,  energy_8 : vec2<f32>,  layers_17 : SurfaceLayers_0,  sampled_2 : bool) -> vec3<f32>
{
    if(((layers_17.anisotropy_0) > 0.0f))
    {
        return stretched_brdf_0(stretched_frame_0(n_10, layers_17.stretch_0, v_7), stretched_frame_0(n_10, layers_17.stretch_0, l_10), albedo_10, metallic_9, layers_17.stretch_alpha_0, reflectance_12, radiance_3, energy_8, sampled_2);
    }
    var k_4 : f32;
    if(sampled_2)
    {
        k_4 = smith_k_sampled_0(roughness_11);
    }
    else
    {
        k_4 = smith_k_analytic_0(roughness_11);
    }
    return brdf_smith_k_0(n_10, v_7, l_10, albedo_10, metallic_9, roughness_11, reflectance_12, radiance_3, k_4, energy_8);
}

fn sheen_hiding_0( cosine_0 : f32,  roughness_12 : f32) -> f32
{
    var smoothness_0 : f32 = 1.0f - roughness_12 * roughness_12;
    var t_0 : f32 = smoothness_0 * smoothness_0;
    var a_3 : f32 = mix(21.547300338745117f, 25.324499130249023f, t_0);
    var b_2 : f32 = mix(3.8298699855804443f, 3.324350118637085f, t_0);
    var c_2 : f32 = mix(0.19822999835014343f, 0.16800999641418457f, t_0);
    var d_3 : f32 = mix(-1.9775999784469604f, -1.2739299535751343f, t_0);
    var e_0 : f32 = mix(-4.3205399513244629f, -4.8596701622009277f, t_0);
    var x_8 : f32 = clamp(cosine_0, 9.9999997473787516e-05f, 1.0f);
    var _S69 : bool = (x_8 < 0.5f);
    var near_0 : f32;
    if(_S69)
    {
        near_0 = x_8;
    }
    else
    {
        near_0 = 1.0f - x_8;
    }
    var curve_0 : f32 = a_3 / (1.0f + b_2 * pow(max(near_0, 1.00000001168609742e-07f), c_2)) + d_3 * near_0 + e_0;
    if(_S69)
    {
        return exp(curve_0);
    }
    return exp(2.0f * (a_3 / (1.0f + b_2 * pow(0.5f, c_2)) + d_3 * 0.5f + e_0) - curve_0);
}

fn sheen_distribution_0( n_dot_h_4 : f32,  roughness_13 : f32) -> f32
{
    var power_0 : f32 = 1.0f / (roughness_13 * roughness_13);
    return (2.0f + power_0) * pow(max(1.0f - n_dot_h_4 * n_dot_h_4, 1.00000001168609742e-07f), 0.5f * power_0) / 6.2831854820251465f;
}

fn sheen_lobe_0( n_11 : vec3<f32>,  v_8 : vec3<f32>,  l_11 : vec3<f32>,  roughness_14 : f32) -> f32
{
    var n_dot_l_3 : f32 = dot(n_11, l_11);
    if((n_dot_l_3 <= 0.0f))
    {
        return 0.0f;
    }
    var _S70 : f32 = max(dot(n_11, v_8), 9.9999997473787516e-05f);
    return sheen_distribution_0(saturate(dot(n_11, normalize(v_8 + l_11))), roughness_14) / ((1.0f + sheen_hiding_0(_S70, roughness_14) + sheen_hiding_0(n_dot_l_3, roughness_14)) * 4.0f * _S70);
}

fn layered_brdf_0( n_12 : vec3<f32>,  v_9 : vec3<f32>,  l_12 : vec3<f32>,  albedo_11 : vec3<f32>,  metallic_10 : f32,  roughness_15 : f32,  reflectance_13 : vec4<f32>,  radiance_4 : vec3<f32>,  energy_9 : vec2<f32>,  layers_18 : SurfaceLayers_0,  sampled_3 : bool) -> vec3<f32>
{
    var below_0 : vec3<f32>;
    if(goes_through_0(layers_18, n_12, l_12))
    {
        below_0 = through_share_0(albedo_11, metallic_10, reflectance_13, energy_9, layers_18) * radiance_4 * vec3<f32>(through_density_0(layers_18, n_12, l_12));
    }
    else
    {
        below_0 = base_brdf_0(n_12, v_9, l_12, albedo_11 * vec3<f32>((1.0f - layers_18.transmission_0)), metallic_10, roughness_15, reflectance_13, radiance_4, energy_9, layers_18, sampled_3);
    }
    if(has_sheen_0(layers_18))
    {
        below_0 = below_0 * vec3<f32>(sheen_transmission_0(layers_18)) + layers_18.sheen_0 * radiance_4 * vec3<f32>((sheen_lobe_0(n_12, v_9, l_12, layers_18.sheen_roughness_0) / max(layers_18.sheen_seen_0, 1.0f)));
    }
    if(((layers_18.coat_0) <= 0.0f))
    {
        return below_0;
    }
    if(((dot(layers_18.coat_normal_0, l_12)) <= 0.0f))
    {
        return below_0 * vec3<f32>(coat_transmission_0(layers_18));
    }
    var coat_k_0 : f32;
    if(sampled_3)
    {
        coat_k_0 = smith_k_sampled_0(layers_18.coat_roughness_0);
    }
    else
    {
        coat_k_0 = smith_k_analytic_0(layers_18.coat_roughness_0);
    }
    return below_0 * vec3<f32>(coat_transmission_0(layers_18)) + brdf_smith_k_0(layers_18.coat_normal_0, v_9, l_12, vec3<f32>(0.0f), 0.0f, layers_18.coat_roughness_0, vec4<f32>(0.039999999105930328f, 0.039999999105930328f, 0.039999999105930328f, 1.0f), radiance_4, coat_k_0, layers_18.coat_energy_0) * vec3<f32>(layers_18.coat_0);
}

fn layered_sampled_0( n_13 : vec3<f32>,  v_10 : vec3<f32>,  l_13 : vec3<f32>,  albedo_12 : vec3<f32>,  metallic_11 : f32,  roughness_16 : f32,  reflectance_14 : vec4<f32>,  energy_10 : vec2<f32>,  layers_19 : SurfaceLayers_0) -> vec3<f32>
{
    return layered_brdf_0(n_13, v_10, l_13, albedo_12, metallic_11, roughness_16, reflectance_14, vec3<f32>(1.0f), energy_10, layers_19, true);
}

fn layered_towards_0( direction_7 : vec3<f32>,  n_14 : vec3<f32>,  face_normal_2 : vec3<f32>,  v_11 : vec3<f32>,  albedo_13 : vec3<f32>,  metallic_12 : f32,  roughness_17 : f32,  reflectance_15 : vec4<f32>,  energy_11 : vec2<f32>,  layers_20 : SurfaceLayers_0) -> Bounce_0
{
    if(!has_layers_0(layers_20))
    {
        return bounce_towards_0(direction_7, n_14, face_normal_2, v_11, albedo_13, metallic_12, roughness_17, reflectance_15, energy_11);
    }
    var o_4 : Bounce_0;
    var _S71 : vec3<f32> = normalize(direction_7);
    o_4.direction_2 = _S71;
    o_4.weight_0 = vec3<f32>(0.0f);
    o_4.pdf_1 = 0.0f;
    var side_1 : f32;
    if(goes_through_0(layers_20, n_14, _S71))
    {
        side_1 = -1.0f;
    }
    else
    {
        side_1 = 1.0f;
    }
    var _S72 : bool;
    if(((dot(face_normal_2, o_4.direction_2) * side_1) <= 0.0f))
    {
        _S72 = true;
    }
    else
    {
        _S72 = !layers_face_0(layers_20, n_14, o_4.direction_2);
    }
    if(_S72)
    {
        return o_4;
    }
    var _S73 : f32 = layered_pdf_0(n_14, v_11, o_4.direction_2, roughness_17, layers_20, layered_chances_0(albedo_13, metallic_12, reflectance_15, energy_11, layers_20));
    o_4.pdf_1 = _S73;
    o_4.weight_0 = layered_sampled_0(n_14, v_11, o_4.direction_2, albedo_13, metallic_12, roughness_17, reflectance_15, energy_11, layers_20) / vec3<f32>(max(_S73, 9.99999997475242708e-07f));
    return o_4;
}

fn bounced_cone_0( cone_1 : RayCone_0,  t_1 : f32,  pdf_4 : f32) -> RayCone_0
{
    var next_0 : RayCone_0;
    next_0.width_0 = cone_1.width_0 + cone_1.spread_0 * t_1;
    next_0.spread_0 = cone_1.spread_0 + 0.25f / sqrt(3.1415927410125732f * max(pdf_4, 9.9999997473787516e-05f));
    return next_0;
}

fn blend_choice_0( rng_2 : PathRng_0,  ray_0 : u32) -> u32
{
    return ((mix_bits_0(((rng_2.seed_0) ^ ((mix_bits_0(((rng_2.index_7) ^ ((mix_bits_0(rng_2.dimension_0 * u32(4) + ray_0)))))))))) | (u32(4)));
}

fn emitter_pdf_0( density_1 : f32,  normal_2 : vec3<f32>,  l_14 : vec3<f32>,  distance_1 : f32) -> f32
{
    return density_1 * distance_1 * distance_1 / max(abs(dot(normal_2, l_14)), 9.99999997475242708e-07f);
}

fn power_heuristic_0( pdf_5 : f32,  other_2 : f32) -> f32
{
    if((other_2 <= 0.0f))
    {
        return 1.0f;
    }
    var _S74 : f32 = max(pdf_5, other_2);
    var a_4 : f32 = pdf_5 / _S74;
    var b_3 : f32 = other_2 / _S74;
    var _S75 : f32 = a_4 * a_4;
    return _S75 / (_S75 + b_3 * b_3);
}

struct TraceHit_0
{
     t_2 : f32,
     instance_3 : u32,
     triangle_3 : u32,
     barycentrics_1 : vec2<f32>,
};

struct TraceRay_0
{
     origin_1 : vec3<f32>,
     tmin_1 : f32,
     direction_8 : vec3<f32>,
     tmax_1 : f32,
     blends_2 : u32,
};

struct UvFootprint_0
{
     across_2 : vec4<f32>,
     along_1 : vec4<f32>,
};

struct TraceSurface_0
{
     position_2 : vec3<f32>,
     geometric_normal_0 : vec3<f32>,
     normal_3 : vec3<f32>,
     tangent_0 : vec4<f32>,
     uvs_0 : vec4<f32>,
     footprint_0 : UvFootprint_0,
     color_0 : vec4<f32>,
     material_0 : u32,
     front_face_0 : bool,
};

struct TraceVertex_0
{
     normal_4 : vec3<f32>,
     tangent_1 : vec4<f32>,
     uv0_0 : vec2<f32>,
     uv1_0 : vec2<f32>,
     color_1 : vec4<f32>,
};

fn unpack_snorm2_0( bits_1 : u32) -> vec2<f32>
{
    return max(vec2<f32>(f32((i32((bits_1 << (u32(16)))) >> (u32(16)))), f32((i32(bits_1) >> (u32(16))))) / vec2<f32>(32767.0f), vec2<f32>(-1.0f, -1.0f));
}

fn oct_decode_0( e_1 : vec2<f32>) -> vec3<f32>
{
    var _S76 : f32 = e_1.x;
    var _S77 : f32 = e_1.y;
    var _S78 : f32 = 1.0f - abs(_S76) - abs(_S77);
    var v_12 : vec3<f32> = vec3<f32>(_S76, _S77, _S78);
    var _S79 : f32 = max(- _S78, 0.0f);
    var _S80 : f32;
    if((_S76 >= 0.0f))
    {
        _S80 = - _S79;
    }
    else
    {
        _S80 = _S79;
    }
    v_12[i32(0)] = v_12[i32(0)] + _S80;
    if(((v_12.y) >= 0.0f))
    {
        _S80 = - _S79;
    }
    else
    {
        _S80 = _S79;
    }
    v_12[i32(1)] = v_12[i32(1)] + _S80;
    return normalize(v_12);
}

fn unpack_unorm2_0( bits_2 : u32) -> vec2<f32>
{
    return vec2<f32>(f32((bits_2 & (u32(65535)))), f32((bits_2 >> (u32(16))))) / vec2<f32>(65535.0f);
}

fn load_vertex_0( index_10 : u32) -> TraceVertex_0
{
    var a_5 : vec4<u32> = tracerVertices_0[index_10];
    var b_4 : vec4<u32> = tracerVertexExtras_0[index_10];
    var v_13 : TraceVertex_0;
    v_13.normal_4 = oct_decode_0(unpack_snorm2_0(a_5.x));
    var _S81 : u32 = a_5.y;
    var handedness_0 : f32;
    if(((_S81 & (u32(65536)))) != u32(0))
    {
        handedness_0 = -1.0f;
    }
    else
    {
        handedness_0 = 1.0f;
    }
    v_13.tangent_1 = vec4<f32>(oct_decode_0(unpack_snorm2_0((_S81 & (u32(4294901759))))), handedness_0);
    v_13.uv0_0 = (bitcast<vec2<f32>>((a_5.zw)));
    v_13.uv1_0 = (bitcast<vec2<f32>>((b_4.xy)));
    v_13.color_1 = vec4<f32>(unpack_unorm2_0(b_4.z), unpack_unorm2_0(b_4.w));
    return v_13;
}

fn transform_normal_0( world_to_object_1 : array<vec4<f32>, i32(3)>,  n_15 : vec3<f32>) -> vec3<f32>
{
    return world_to_object_1[i32(0)].xyz * vec3<f32>(n_15.x) + world_to_object_1[i32(1)].xyz * vec3<f32>(n_15.y) + world_to_object_1[i32(2)].xyz * vec3<f32>(n_15.z);
}

fn transform_vector_0( rows_1 : array<vec4<f32>, i32(3)>,  v_14 : vec3<f32>) -> vec3<f32>
{
    return vec3<f32>(dot(rows_1[i32(0)].xyz, v_14), dot(rows_1[i32(1)].xyz, v_14), dot(rows_1[i32(2)].xyz, v_14));
}

fn uv_step_0( step_0 : vec3<f32>,  edge1_0 : vec3<f32>,  edge2_0 : vec3<f32>,  uv_edge1_0 : vec4<f32>,  uv_edge2_0 : vec4<f32>) -> vec4<f32>
{
    var normal_5 : vec3<f32> = cross(edge1_0, edge2_0);
    var area_0 : f32 = dot(normal_5, normal_5);
    if((area_0 < 1.00000000317107685e-30f))
    {
        return vec4<f32>(0.0f);
    }
    return uv_edge1_0 * vec4<f32>((dot(normal_5, cross(step_0, edge2_0)) / area_0)) + uv_edge2_0 * vec4<f32>((dot(normal_5, cross(edge1_0, step_0)) / area_0));
}

fn cone_footprint_0( cone_2 : RayCone_0,  t_3 : f32,  direction_9 : vec3<f32>,  edge1_1 : vec3<f32>,  edge2_1 : vec3<f32>,  uv_edge1_1 : vec4<f32>,  uv_edge2_1 : vec4<f32>) -> UvFootprint_0
{
    var width_1 : f32 = cone_2.width_0 + cone_2.spread_0 * t_3;
    var normal_6 : vec3<f32> = cross(edge1_1, edge2_1);
    var normal_7 : vec3<f32> = normal_6 * vec3<f32>((1.0f / max(length(normal_6), 9.99999968265522539e-21f)));
    var across_3 : vec3<f32> = cross(normal_7, direction_9);
    var across_4 : vec3<f32>;
    if(((dot(across_3, across_3)) < 9.99999993922529029e-09f))
    {
        across_4 = edge1_1;
    }
    else
    {
        across_4 = across_3;
    }
    var across_5 : vec3<f32> = across_4 * vec3<f32>((width_1 / max(length(across_4), 9.99999968265522539e-21f)));
    var along_2 : vec3<f32> = cross(across_5, normal_7) / vec3<f32>(max(abs(dot(normal_7, direction_9)), 0.0099999997764825821f));
    var o_5 : UvFootprint_0;
    o_5.across_2 = uv_step_0(across_5, edge1_1, edge2_1, uv_edge1_1, uv_edge2_1);
    o_5.along_1 = uv_step_0(along_2, edge1_1, edge2_1, uv_edge1_1, uv_edge2_1);
    return o_5;
}

fn shows_front_0( wound_front_0 : bool,  unsure_0 : bool,  normal_8 : vec3<f32>,  to_viewer_0 : vec3<f32>) -> bool
{
    var _S82 : bool;
    if(unsure_0)
    {
        _S82 = ((dot(normal_8, to_viewer_0)) >= 0.0f);
    }
    else
    {
        _S82 = wound_front_0;
    }
    return _S82;
}

fn trace_surface_0( ray_1 : TraceRay_0,  hit_0 : TraceHit_0,  cone_3 : RayCone_0) -> TraceSurface_0
{
    var tri_1 : vec4<u32> = tracerTriangles_0[hit_0.triangle_3];
    var inst_2 : TraceInstance_0 = load_instance_0(hit_0.instance_3);
    var _S83 : f32 = hit_0.barycentrics_1.x;
    var _S84 : f32 = hit_0.barycentrics_1.y;
    var _S85 : f32 = 1.0f - _S83 - _S84;
    var _S86 : u32 = tri_1.x;
    var p0_0 : vec3<f32> = trace_position_0(_S86);
    var _S87 : u32 = tri_1.y;
    var p1_0 : vec3<f32> = trace_position_0(_S87);
    var _S88 : u32 = tri_1.z;
    var p2_0 : vec3<f32> = trace_position_0(_S88);
    var a_6 : TraceVertex_0 = load_vertex_0(_S86);
    var b_5 : TraceVertex_0 = load_vertex_0(_S87);
    var c_3 : TraceVertex_0 = load_vertex_0(_S88);
    var s_3 : TraceSurface_0;
    s_3.position_2 = ray_1.origin_1 + ray_1.direction_8 * vec3<f32>(hit_0.t_2);
    var _S89 : vec3<f32> = p1_0 - p0_0;
    var _S90 : vec3<f32> = p2_0 - p0_0;
    s_3.geometric_normal_0 = normalize(transform_normal_0(inst_2.world_to_object_0, cross(_S89, _S90)));
    var n_16 : vec3<f32> = transform_normal_0(inst_2.world_to_object_0, a_6.normal_4 * vec3<f32>(_S85) + b_5.normal_4 * vec3<f32>(_S83) + c_3.normal_4 * vec3<f32>(_S84));
    var _S91 : vec3<f32>;
    if(((dot(n_16, n_16)) > 1.00000000317107685e-30f))
    {
        _S91 = normalize(n_16);
    }
    else
    {
        _S91 = s_3.geometric_normal_0;
    }
    s_3.normal_3 = _S91;
    var _S92 : vec4<f32> = vec4<f32>(_S85);
    var _S93 : vec4<f32> = vec4<f32>(_S83);
    var _S94 : vec4<f32> = vec4<f32>(_S84);
    var t_4 : vec4<f32> = a_6.tangent_1 * _S92 + b_5.tangent_1 * _S93 + c_3.tangent_1 * _S94;
    var tw_0 : vec3<f32> = transform_vector_0(inst_2.object_to_world_0, t_4.xyz);
    var mirror_0 : f32;
    if((((inst_2.flags_0) & (u32(1)))) != u32(0))
    {
        mirror_0 = -1.0f;
    }
    else
    {
        mirror_0 = 1.0f;
    }
    if(((dot(tw_0, tw_0)) > 1.00000000317107685e-30f))
    {
        _S91 = normalize(tw_0);
    }
    else
    {
        _S91 = vec3<f32>(0.0f, 0.0f, 0.0f);
    }
    var _S95 : f32;
    if(((t_4.w) < 0.0f))
    {
        _S95 = -1.0f;
    }
    else
    {
        _S95 = 1.0f;
    }
    s_3.tangent_0 = vec4<f32>(_S91, _S95 * mirror_0);
    var uvs_1 : vec4<f32> = vec4<f32>(a_6.uv0_0, a_6.uv1_0);
    var uv_edge1_2 : vec4<f32> = vec4<f32>(b_5.uv0_0, b_5.uv1_0) - uvs_1;
    var uv_edge2_2 : vec4<f32> = vec4<f32>(c_3.uv0_0, c_3.uv1_0) - uvs_1;
    s_3.uvs_0 = uvs_1 + uv_edge1_2 * _S93 + uv_edge2_2 * _S94;
    s_3.footprint_0 = cone_footprint_0(cone_3, hit_0.t_2, ray_1.direction_8, transform_vector_0(inst_2.object_to_world_0, _S89), transform_vector_0(inst_2.object_to_world_0, _S90), uv_edge1_2, uv_edge2_2);
    s_3.color_0 = a_6.color_1 * _S92 + b_5.color_1 * _S93 + c_3.color_1 * _S94;
    s_3.material_0 = ((tri_1.w) & (u32(16777215)));
    var wound_front_1 : bool = ((dot(s_3.geometric_normal_0, ray_1.direction_8)) < 0.0f);
    var _S96 : bool = shows_front_0(wound_front_1, (((inst_2.flags_0) & (u32(2)))) != u32(0), s_3.normal_3, - ray_1.direction_8);
    s_3.front_face_0 = _S96;
    if(_S96 != wound_front_1)
    {
        s_3.geometric_normal_0 = - s_3.geometric_normal_0;
    }
    return s_3;
}

struct TraceMaterial_0
{
     base_color_0 : vec4<f32>,
     emissive_1 : vec3<f32>,
     alpha_cutoff_0 : f32,
     metallic_13 : f32,
     roughness_18 : f32,
     occlusion_strength_0 : f32,
     normal_scale_0 : f32,
     flags_1 : u32,
     layers_21 : vec3<u32>,
     dielectric_2 : vec4<f32>,
     lobes_0 : vec4<f32>,
     sheen_1 : vec4<f32>,
     glass_0 : vec4<f32>,
     absorption_1 : vec4<f32>,
     film_1 : vec4<f32>,
};

fn load_material_0( index_11 : u32) -> TraceMaterial_0
{
    var base_1 : u32 = tracerInfo_0.material_base_0 + index_11 * u32(20);
    var emissive_2 : vec4<f32> = tracerRecords_0[base_1 + u32(1)];
    var factors_0 : vec4<f32> = tracerRecords_0[base_1 + u32(2)];
    var words_0 : vec4<u32> = (bitcast<vec4<u32>>((tracerRecords_0[base_1 + u32(3)])));
    var m_0 : TraceMaterial_0;
    m_0.base_color_0 = tracerRecords_0[base_1];
    m_0.emissive_1 = emissive_2.xyz;
    m_0.alpha_cutoff_0 = emissive_2.w;
    m_0.metallic_13 = factors_0.x;
    m_0.roughness_18 = factors_0.y;
    m_0.occlusion_strength_0 = factors_0.z;
    m_0.normal_scale_0 = factors_0.w;
    m_0.flags_1 = words_0.x;
    m_0.layers_21 = words_0.yzw;
    var _S97 : u32 = base_1 + u32(20);
    m_0.dielectric_2 = tracerRecords_0[_S97 - u32(6)];
    m_0.lobes_0 = tracerRecords_0[_S97 - u32(5)];
    m_0.sheen_1 = tracerRecords_0[_S97 - u32(4)];
    m_0.glass_0 = tracerRecords_0[_S97 - u32(3)];
    m_0.absorption_1 = tracerRecords_0[_S97 - u32(2)];
    m_0.film_1 = tracerRecords_0[_S97 - u32(1)];
    return m_0;
}

fn material_layer_0( m_1 : TraceMaterial_0,  slot_0 : u32) -> u32
{
    var word_1 : u32;
    if((slot_0 < u32(2)))
    {
        word_1 = m_1.layers_21.x;
    }
    else
    {
        if((slot_0 < u32(4)))
        {
            word_1 = m_1.layers_21.y;
        }
        else
        {
            word_1 = m_1.layers_21.z;
        }
    }
    if(((slot_0 & (u32(1)))) == u32(0))
    {
        word_1 = (word_1 & (u32(65535)));
    }
    else
    {
        word_1 = (word_1 >> (u32(16)));
    }
    return word_1;
}

fn slot_fallback_0( slot_1 : u32) -> vec4<f32>
{
    var _S98 : vec4<f32>;
    if(slot_1 == u32(2))
    {
        _S98 = vec4<f32>(0.5f, 0.5f, 1.0f, 1.0f);
    }
    else
    {
        _S98 = vec4<f32>(1.0f, 1.0f, 1.0f, 1.0f);
    }
    return _S98;
}

fn transform_uv_0( uv_3 : vec2<f32>,  row0_0 : vec3<f32>,  row1_0 : vec3<f32>) -> vec2<f32>
{
    var _S99 : vec3<f32> = vec3<f32>(uv_3, 1.0f);
    return vec2<f32>(dot(_S99, row0_0), dot(_S99, row1_0));
}

fn material_slot_uv_0( material_1 : u32,  m_2 : TraceMaterial_0,  slot_2 : u32,  uvs_2 : vec4<f32>) -> vec2<f32>
{
    var uv_4 : vec2<f32>;
    if((((((m_2.flags_1) >> ((u32(4) + slot_2)))) & (u32(1)))) != u32(0))
    {
        uv_4 = uvs_2.zw;
    }
    else
    {
        uv_4 = uvs_2.xy;
    }
    var base_2 : u32 = tracerInfo_0.material_base_0 + material_1 * u32(20) + u32(4) + u32(2) * slot_2;
    return transform_uv_0(uv_4, tracerRecords_0[base_2].xyz, tracerRecords_0[base_2 + u32(1)].xyz);
}

fn slot_is_srgb_0( slot_3 : u32) -> bool
{
    var _S100 : bool;
    if(slot_3 == u32(0))
    {
        _S100 = true;
    }
    else
    {
        _S100 = slot_3 == u32(3);
    }
    return _S100;
}

fn slot_layer_size_0( slot_4 : u32) -> f32
{
    var _S101 : u32;
    if(slot_is_srgb_0(slot_4))
    {
        _S101 = tracerInfo_0.srgb_layer_size_0;
    }
    else
    {
        _S101 = tracerInfo_0.linear_layer_size_0;
    }
    return f32(_S101);
}

struct ConeTaps_0
{
     first_1 : vec2<f32>,
     step_1 : vec2<f32>,
     level_0 : f32,
     count_1 : u32,
};

fn cone_taps_0( across_6 : vec2<f32>,  along_3 : vec2<f32>,  texels_0 : vec2<f32>) -> ConeTaps_0
{
    var _S102 : f32 = length(across_6 * texels_0);
    var _S103 : f32 = length(along_3 * texels_0);
    var _S104 : f32 = max(_S102, _S103);
    var _S105 : f32 = max(max(min(_S102, _S103), _S104 / 16.0f), 1.0f);
    var taps_0 : ConeTaps_0;
    taps_0.level_0 = log2(_S105);
    var _S106 : u32 = max(u32(_S104 / _S105 + 0.5f), u32(1));
    taps_0.count_1 = _S106;
    taps_0.step_1 = vec2<f32>(0.0f);
    if((_S106 > u32(1)))
    {
        var _S107 : vec2<f32>;
        if((_S102 > _S103))
        {
            _S107 = across_6;
        }
        else
        {
            _S107 = along_3;
        }
        taps_0.step_1 = _S107 / vec2<f32>(f32(taps_0.count_1));
    }
    taps_0.first_1 = taps_0.step_1 * vec2<f32>((0.5f - 0.5f * f32(taps_0.count_1)));
    return taps_0;
}

fn wrap_coordinate_0( c_4 : f32,  mode_0 : u32,  half_texel_0 : f32) -> f32
{
    var _S108 : bool = mode_0 == u32(1);
    var _S109 : f32;
    if(_S108)
    {
        _S109 = 1.0f - abs(fract(c_4 * 0.5f) * 2.0f - 1.0f);
    }
    else
    {
        _S109 = c_4;
    }
    var _S110 : bool;
    if(_S108)
    {
        _S110 = true;
    }
    else
    {
        _S110 = mode_0 == u32(2);
    }
    if(_S110)
    {
        _S109 = clamp(_S109, half_texel_0, 1.0f - half_texel_0);
    }
    return _S109;
}

fn read_slot_layer_0( m_3 : TraceMaterial_0,  slot_5 : u32,  uv_5 : vec2<f32>,  level_1 : f32) -> vec4<f32>
{
    var half_texel_1 : f32 = 0.5f * min(exp2(ceil(level_1)) / slot_layer_size_0(slot_5), 1.0f);
    var wrap_0 : u32 = ((m_3.flags_1) >> ((u32(9) + u32(4) * slot_5)));
    var at_1 : vec3<f32> = vec3<f32>(wrap_coordinate_0(uv_5.x, (wrap_0 & (u32(3))), half_texel_1), wrap_coordinate_0(uv_5.y, (((wrap_0 >> (u32(2)))) & (u32(3))), half_texel_1), f32(material_layer_0(m_3, slot_5)));
    var nearest_0 : bool = (((((m_3.layers_21.z) >> ((u32(16) + slot_5)))) & (u32(1)))) != u32(0);
    var _S111 : vec4<f32>;
    if(slot_is_srgb_0(slot_5))
    {
        if(nearest_0)
        {
            _S111 = (textureSampleLevel((tracerSrgbLayers_0), (tracerNearestSampler_0), ((at_1)).xy, i32(((at_1)).z), (level_1)));
        }
        else
        {
            _S111 = (textureSampleLevel((tracerSrgbLayers_0), (tracerLinearSampler_0), ((at_1)).xy, i32(((at_1)).z), (level_1)));
        }
        return _S111;
    }
    if(nearest_0)
    {
        _S111 = (textureSampleLevel((tracerLinearLayers_0), (tracerNearestSampler_0), ((at_1)).xy, i32(((at_1)).z), (level_1)));
    }
    else
    {
        _S111 = (textureSampleLevel((tracerLinearLayers_0), (tracerLinearSampler_0), ((at_1)).xy, i32(((at_1)).z), (level_1)));
    }
    return _S111;
}

fn sample_material_slot_0( material_2 : u32,  m_4 : TraceMaterial_0,  slot_6 : u32,  uvs_3 : vec4<f32>,  footprint_1 : UvFootprint_0) -> vec4<f32>
{
    var _S112 : u32;
    if((material_layer_0(m_4, slot_6)) == u32(65535))
    {
        return slot_fallback_0(slot_6);
    }
    var _S113 : vec4<f32> = vec4<f32>(0.0f);
    var offset_0 : vec2<f32> = material_slot_uv_0(material_2, m_4, slot_6, _S113);
    var taps_1 : ConeTaps_0 = cone_taps_0(material_slot_uv_0(material_2, m_4, slot_6, footprint_1.across_2) - offset_0, material_slot_uv_0(material_2, m_4, slot_6, footprint_1.along_1) - offset_0, vec2<f32>(slot_layer_size_0(slot_6)));
    var _S114 : vec2<f32> = material_slot_uv_0(material_2, m_4, slot_6, uvs_3) + taps_1.first_1;
    var i_0 : u32 = u32(0);
    var sum_0 : vec4<f32> = _S113;
    loop
    {
        _S112 = taps_1.count_1;
        if((i_0 < (taps_1.count_1)))
        {
        }
        else
        {
            break;
        }
        var sum_1 : vec4<f32> = sum_0 + read_slot_layer_0(m_4, slot_6, _S114 + taps_1.step_1 * vec2<f32>(f32(i_0)), taps_1.level_0);
        i_0 = i_0 + u32(1);
        sum_0 = sum_1;
    }
    return sum_0 / vec4<f32>(f32(_S112));
}

fn tangent_space_normal_0( texel_0 : vec3<f32>,  scale_0 : f32) -> vec3<f32>
{
    var n_17 : vec3<f32> = texel_0 * vec3<f32>(2.0f) - vec3<f32>(1.0f);
    if((texel_0.z) == 0.0f)
    {
        n_17[i32(2)] = sqrt(saturate(1.0f - dot(n_17.xy, n_17.xy)));
    }
    return vec3<f32>(n_17.xy * vec2<f32>(scale_0), n_17.z);
}

fn normalize_or_0( v_15 : vec3<f32>,  fallback_0 : vec3<f32>) -> vec3<f32>
{
    var _S115 : vec3<f32>;
    if(((dot(v_15, v_15)) > 1.00000000317107685e-30f))
    {
        _S115 = normalize(v_15);
    }
    else
    {
        _S115 = fallback_0;
    }
    return _S115;
}

fn apply_normal_map_0( normal_9 : vec3<f32>,  tangent_2 : vec4<f32>,  tangent_normal_0 : vec3<f32>,  front_face_1 : bool) -> vec3<f32>
{
    var _S116 : vec3<f32> = tangent_2.xyz;
    var t_5 : vec3<f32> = normalize_or_0(_S116 - normal_9 * vec3<f32>(dot(normal_9, _S116)), vec3<f32>(0.0f));
    var mapped_0 : vec3<f32> = normalize_or_0((((mat3x3<f32>(t_5, cross(normal_9, t_5) * vec3<f32>(tangent_2.w), normal_9)) * (tangent_normal_0))), normal_9);
    var _S117 : vec3<f32>;
    if(front_face_1)
    {
        _S117 = mapped_0;
    }
    else
    {
        _S117 = - mapped_0;
    }
    return _S117;
}

fn material_metallic_0( factor_0 : f32,  sampled_4 : f32) -> f32
{
    return clamp(factor_0 * sampled_4, 0.0f, 1.0f);
}

fn material_roughness_0( factor_1 : f32,  sampled_5 : f32) -> f32
{
    return clamp(factor_1 * sampled_5, 0.045000001788139343f, 1.0f);
}

fn material_occlusion_0( strength_0 : f32,  sampled_6 : f32) -> f32
{
    return mix(1.0f, sampled_6, strength_0);
}

fn no_layers_0() -> SurfaceLayers_0
{
    var layers_22 : SurfaceLayers_0;
    layers_22.coat_0 = 0.0f;
    layers_22.coat_roughness_0 = 0.0f;
    var _S118 : vec3<f32> = vec3<f32>(0.0f);
    layers_22.coat_normal_0 = _S118;
    var _S119 : vec2<f32> = vec2<f32>(0.0f);
    layers_22.coat_energy_0 = _S119;
    layers_22.sheen_0 = _S118;
    layers_22.sheen_roughness_0 = 0.0f;
    layers_22.sheen_seen_0 = 0.0f;
    layers_22.anisotropy_0 = 0.0f;
    layers_22.stretch_0 = _S118;
    layers_22.stretch_alpha_0 = _S119;
    layers_22.transmission_0 = 0.0f;
    layers_22.through_alpha_0 = 0.0f;
    layers_22.thickness_0 = 0.0f;
    layers_22.bend_0 = 1.0f;
    layers_22.absorption_0 = _S118;
    layers_22.through_0 = _S118;
    layers_22.film_0 = 0.0f;
    layers_22.film_ior_0 = 1.0f;
    layers_22.film_thickness_0 = 0.0f;
    layers_22.film_seen_0 = vec4<f32>(0.0f);
    return layers_22;
}

fn material_layers_0( lobes_1 : vec4<f32>,  sheen_2 : vec4<f32>,  normal_10 : vec3<f32>,  tangent_3 : vec4<f32>,  front_face_2 : bool) -> SurfaceLayers_0
{
    var layers_23 : SurfaceLayers_0 = no_layers_0();
    layers_23.coat_0 = lobes_1.x;
    layers_23.coat_roughness_0 = max(lobes_1.y, 0.045000001788139343f);
    var _S120 : vec3<f32>;
    if(front_face_2)
    {
        _S120 = normal_10;
    }
    else
    {
        _S120 = - normal_10;
    }
    layers_23.coat_normal_0 = _S120;
    layers_23.sheen_0 = sheen_2.xyz;
    layers_23.sheen_roughness_0 = max(sheen_2.w, 0.070000000298023224f);
    layers_23.anisotropy_0 = lobes_1.z;
    var _S121 : vec3<f32> = tangent_3.xyz;
    var t_6 : vec3<f32> = normalize_or_0(_S121 - normal_10 * vec3<f32>(dot(normal_10, _S121)), vec3<f32>(0.0f));
    var _S122 : f32 = lobes_1.w;
    layers_23.stretch_0 = vec3<f32>(cos(_S122)) * t_6 + vec3<f32>((sin(_S122) * tangent_3.w)) * cross(normal_10, t_6);
    return layers_23;
}

fn lay_glass_0( layers_24 : ptr<function, SurfaceLayers_0>,  glass_1 : vec4<f32>,  absorption_2 : vec4<f32>,  roughness_19 : f32,  front_face_3 : bool)
{
    var _S123 : f32 = glass_1.x;
    var body_0 : bool;
    if((_S123 > 0.0f))
    {
        body_0 = ((glass_1.z) > 0.0f);
    }
    else
    {
        body_0 = false;
    }
    (*layers_24).transmission_0 = _S123;
    (*layers_24).thickness_0 = glass_1.z;
    var turned_0 : f32;
    if(!body_0)
    {
        turned_0 = 1.0f;
    }
    else
    {
        if(front_face_3)
        {
            turned_0 = glass_1.y;
        }
        else
        {
            turned_0 = 1.0f / glass_1.y;
        }
    }
    (*layers_24).bend_0 = turned_0;
    var _S124 : vec3<f32>;
    if(front_face_3)
    {
        _S124 = absorption_2.xyz;
    }
    else
    {
        _S124 = vec3<f32>(0.0f);
    }
    (*layers_24).absorption_0 = _S124;
    if(body_0)
    {
        turned_0 = 0.5f * abs(1.0f - 1.0f / (*layers_24).bend_0);
    }
    else
    {
        turned_0 = 1.0f;
    }
    var alpha_7 : f32 = roughness_19 * roughness_19 * turned_0;
    if((roughness_19 > 0.045000001788139343f))
    {
        body_0 = (alpha_7 > 9.9999997473787516e-05f);
    }
    else
    {
        body_0 = false;
    }
    if(body_0)
    {
        turned_0 = alpha_7;
    }
    else
    {
        turned_0 = 0.0f;
    }
    (*layers_24).through_alpha_0 = turned_0;
    return;
}

fn lay_film_0( layers_25 : ptr<function, SurfaceLayers_0>,  film_2 : vec4<f32>)
{
    (*layers_25).film_0 = film_2.x;
    (*layers_25).film_ior_0 = film_2.y;
    (*layers_25).film_thickness_0 = film_2.z;
    return;
}

fn shade_hit_0( ray_2 : TraceRay_0,  hit_1 : TraceHit_0,  cone_4 : RayCone_0) -> TracedSurface_0
{
    var s_4 : TraceSurface_0 = trace_surface_0(ray_2, hit_1, cone_4);
    var m_5 : TraceMaterial_0 = load_material_0(s_4.material_0);
    var base_3 : vec4<f32> = sample_material_slot_0(s_4.material_0, m_5, u32(0), s_4.uvs_0, s_4.footprint_0);
    var mr_0 : vec4<f32> = sample_material_slot_0(s_4.material_0, m_5, u32(1), s_4.uvs_0, s_4.footprint_0);
    var normal_11 : vec4<f32> = sample_material_slot_0(s_4.material_0, m_5, u32(2), s_4.uvs_0, s_4.footprint_0);
    var emission_0 : vec4<f32> = sample_material_slot_0(s_4.material_0, m_5, u32(3), s_4.uvs_0, s_4.footprint_0);
    var occlusion_1 : vec4<f32> = sample_material_slot_0(s_4.material_0, m_5, u32(4), s_4.uvs_0, s_4.footprint_0);
    var o_6 : TracedSurface_0;
    o_6.position_1 = s_4.position_2;
    var _S125 : vec3<f32>;
    if(s_4.front_face_0)
    {
        _S125 = s_4.geometric_normal_0;
    }
    else
    {
        _S125 = - s_4.geometric_normal_0;
    }
    o_6.face_normal_0 = _S125;
    o_6.normal_1 = apply_normal_map_0(s_4.normal_3, s_4.tangent_0, tangent_space_normal_0(normal_11.xyz, m_5.normal_scale_0), s_4.front_face_0);
    o_6.albedo_0 = m_5.base_color_0.xyz * base_3.xyz * s_4.color_0.xyz;
    o_6.emissive_0 = m_5.emissive_1 * emission_0.xyz;
    o_6.metallic_0 = material_metallic_0(m_5.metallic_13, mr_0.z);
    o_6.dielectric_0 = m_5.dielectric_2;
    o_6.roughness_0 = material_roughness_0(m_5.roughness_18, mr_0.y);
    o_6.occlusion_0 = material_occlusion_0(m_5.occlusion_strength_0, occlusion_1.x);
    var _S126 : f32;
    if(i32(((m_5.flags_1) & (u32(3)))) == i32(2))
    {
        _S126 = saturate(m_5.base_color_0.w * base_3.w * s_4.color_0.w);
    }
    else
    {
        _S126 = 1.0f;
    }
    o_6.coverage_0 = _S126;
    o_6.unlit_0 = (((m_5.flags_1) & (u32(8)))) != u32(0);
    var _S127 : SurfaceLayers_0 = material_layers_0(m_5.lobes_0, m_5.sheen_1, s_4.normal_3, s_4.tangent_0, s_4.front_face_0);
    lay_glass_0(&(_S127), m_5.glass_0, m_5.absorption_1, o_6.roughness_0, s_4.front_face_0);
    var _S128 : SurfaceLayers_0 = _S127;
    lay_film_0(&(_S128), m_5.film_1);
    o_6.layers_0 = _S128;
    o_6.emitter_density_0 = 0.0f;
    return o_6;
}

struct BvhCandidate_0
{
     instance_4 : u32,
     triangle_4 : u32,
     barycentrics_2 : vec2<f32>,
     front_0 : bool,
};

fn BvhCandidate_x24init_0( instance_5 : u32,  triangle_5 : u32,  barycentrics_3 : vec2<f32>,  front_1 : bool) -> BvhCandidate_0
{
    var _S129 : BvhCandidate_0;
    _S129.instance_4 = instance_5;
    _S129.triangle_4 = triangle_5;
    _S129.barycentrics_2 = barycentrics_3;
    _S129.front_0 = front_1;
    return _S129;
}

fn blend_faces_away_0( at_2 : BvhCandidate_0,  material_flags_0 : u32) -> bool
{
    var _S130 : bool;
    if(((material_flags_0 & (u32(4)))) == u32(0))
    {
        _S130 = !at_2.front_0;
    }
    else
    {
        _S130 = false;
    }
    if(_S130)
    {
        _S130 = (((load_instance_0(at_2.instance_4).flags_0) & (u32(2)))) == u32(0);
    }
    else
    {
        _S130 = false;
    }
    return _S130;
}

fn sample_material_finest_0( material_3 : u32,  m_6 : TraceMaterial_0,  slot_7 : u32,  uvs_4 : vec4<f32>) -> vec4<f32>
{
    if((material_layer_0(m_6, slot_7)) == u32(65535))
    {
        return slot_fallback_0(slot_7);
    }
    return read_slot_layer_0(m_6, slot_7, material_slot_uv_0(material_3, m_6, slot_7, uvs_4), 0.0f);
}

fn passes_blend_0( choice_0 : u32,  mesh_1 : u32,  primitive_1 : u32,  alpha_8 : f32) -> bool
{
    if(choice_0 == u32(0))
    {
        return false;
    }
    var drawn_0 : f32 = f32(((mix_bits_0((choice_0 ^ ((mix_bits_0((primitive_1 ^ ((mix_bits_0(mesh_1)))))))))) >> (u32(8)))) / 1.6777216e+07f;
    var fixed_chance_0 : f32;
    if(choice_0 == u32(1))
    {
        fixed_chance_0 = 0.5f;
    }
    else
    {
        fixed_chance_0 = 0.0f;
    }
    if((choice_0 <= u32(2)))
    {
    }
    else
    {
        fixed_chance_0 = drawn_0;
    }
    return (fixed_chance_0 >= alpha_8);
}

fn alpha_masked_out_0( alpha_mode_0 : i32,  alpha_9 : f32,  cutoff_0 : f32) -> bool
{
    var _S131 : bool;
    if(alpha_mode_0 == i32(1))
    {
        _S131 = (alpha_9 < cutoff_0);
    }
    else
    {
        _S131 = false;
    }
    return _S131;
}

fn alpha_lets_through_0( at_3 : BvhCandidate_0,  blends_3 : u32) -> bool
{
    var tri_2 : vec4<u32> = tracerTriangles_0[at_3.triangle_4];
    var material_4 : u32 = ((tri_2.w) & (u32(16777215)));
    var m_7 : TraceMaterial_0 = load_material_0(material_4);
    var mode_1 : i32 = i32(((m_7.flags_1) & (u32(3))));
    var blended_0 : bool;
    if(mode_1 == i32(2))
    {
        blended_0 = blends_3 != u32(0);
    }
    else
    {
        blended_0 = false;
    }
    var _S132 : bool;
    if(mode_1 != i32(1))
    {
        _S132 = !blended_0;
    }
    else
    {
        _S132 = false;
    }
    if(_S132)
    {
        return false;
    }
    if(blended_0)
    {
        _S132 = blend_faces_away_0(at_3, m_7.flags_1);
    }
    else
    {
        _S132 = false;
    }
    if(_S132)
    {
        return true;
    }
    var _S133 : f32 = at_3.barycentrics_2.x;
    var _S134 : f32 = at_3.barycentrics_2.y;
    var _S135 : f32 = 1.0f - _S133 - _S134;
    var a_7 : TraceVertex_0 = load_vertex_0(tri_2.x);
    var b_6 : TraceVertex_0 = load_vertex_0(tri_2.y);
    var c_5 : TraceVertex_0 = load_vertex_0(tri_2.z);
    var alpha_10 : f32 = m_7.base_color_0.w * (a_7.color_1.w * _S135 + b_6.color_1.w * _S133 + c_5.color_1.w * _S134) * sample_material_finest_0(material_4, m_7, u32(0), vec4<f32>(a_7.uv0_0, a_7.uv1_0) * vec4<f32>(_S135) + vec4<f32>(b_6.uv0_0, b_6.uv1_0) * vec4<f32>(_S133) + vec4<f32>(c_5.uv0_0, c_5.uv1_0) * vec4<f32>(_S134)).w;
    if(blended_0)
    {
        blended_0 = passes_blend_0(blends_3, at_3.instance_4, at_3.triangle_4, alpha_10);
    }
    else
    {
        blended_0 = alpha_masked_out_0(mode_1, alpha_10, m_7.alpha_cutoff_0);
    }
    return blended_0;
}

fn TracerScene_emitter_surface_0( segment_0 : TracedSegment_0,  drawn_1 : EmitterPoint_0) -> TracedSurface_0
{
    var hit_2 : TraceHit_0;
    hit_2.t_2 = segment_0.tmax_0;
    hit_2.instance_3 = drawn_1.instance_0;
    hit_2.triangle_3 = drawn_1.triangle_0;
    hit_2.barycentrics_1 = drawn_1.barycentrics_0;
    var ray_3 : TraceRay_0;
    ray_3.origin_1 = segment_0.origin_0;
    ray_3.tmin_1 = segment_0.tmin_0;
    ray_3.direction_8 = segment_0.direction_1;
    ray_3.tmax_1 = segment_0.tmax_0;
    ray_3.blends_2 = segment_0.blends_1;
    var s_5 : TracedSurface_0 = shade_hit_0(ray_3, hit_2, segment_0.cone_0);
    if(alpha_lets_through_0(BvhCandidate_x24init_0(drawn_1.instance_0, drawn_1.triangle_0, drawn_1.barycentrics_0, ((dot(drawn_1.normal_0, segment_0.direction_1)) < 0.0f) != ((((load_instance_0(drawn_1.instance_0).flags_0) & (u32(1)))) != u32(0))), segment_0.blends_1))
    {
        s_5.emissive_0 = vec3<f32>(0.0f);
    }
    return s_5;
}

fn facing_normal_0( s_6 : TracedSurface_0,  v_16 : vec3<f32>) -> vec3<f32>
{
    var _S136 : vec3<f32>;
    if(((dot(s_6.normal_1, v_16)) < 9.9999997473787516e-05f))
    {
        _S136 = s_6.face_normal_0;
    }
    else
    {
        _S136 = s_6.normal_1;
    }
    return _S136;
}

fn ggx_energy_coordinates_0( n_dot_v_4 : f32,  roughness_20 : f32) -> vec2<f32>
{
    var low_0 : vec2<f32> = vec2<f32>(pow(9.9999997473787516e-05f, 0.3333333432674408f), sqrt(0.045000001788139343f));
    return (vec2<f32>(pow(clamp(n_dot_v_4, 9.9999997473787516e-05f, 1.0f), 0.3333333432674408f), sqrt(clamp(roughness_20, 0.045000001788139343f, 1.0f))) - low_0) / (vec2<f32>(1.0f) - low_0);
}

fn ggx_energy_weights_0( f_0 : f32) -> vec4<f32>
{
    var g_0 : f32 = 1.0f - f_0;
    return vec4<f32>(g_0 * g_0 * g_0, 4.0f - 6.0f * f_0 * f_0 + 3.0f * f_0 * f_0 * f_0, 4.0f - 6.0f * g_0 * g_0 + 3.0f * g_0 * g_0 * g_0, f_0 * f_0 * f_0) / vec4<f32>(6.0f);
}

const GGX_ENERGY_COEFFICIENTS_0 : array<vec2<f32>, i32(196)> = array<vec2<f32>, i32(196)>( vec2<f32>(0.037553600966930389f, 3.0516560077667236f), vec2<f32>(0.039639599621295929f, 0.65487277507781982f), vec2<f32>(0.072967797517776489f, 0.51261270046234131f), vec2<f32>(0.17118540406227112f, 0.62788808345794678f), vec2<f32>(0.30981320142745972f, 0.50604218244552612f), vec2<f32>(0.44191190600395203f, 0.40881091356277466f), vec2<f32>(0.55946820974349976f, 0.28783369064331055f), vec2<f32>(0.65159928798675537f, 0.20042069256305695f), vec2<f32>(0.70950692892074585f, 0.12844389677047729f), vec2<f32>(0.73192507028579712f, 0.082023896276950836f), vec2<f32>(0.7161983847618103f, 0.050054199993610382f), vec2<f32>(0.66943138837814331f, 0.031127000227570534f), vec2<f32>(0.59648841619491577f, 0.01862730085849762f), vec2<f32>(0.50741302967071533f, 0.012810300104320049f), vec2<f32>(-0.0093083996325731277f, -0.050965100526809692f), vec2<f32>(0.032676901668310165f, 0.88316977024078369f), vec2<f32>(0.11045809835195541f, 0.81648111343383789f), vec2<f32>(0.20676289498806f, 0.65160852670669556f), vec2<f32>(0.32054820656776428f, 0.53221142292022705f), vec2<f32>(0.4455254077911377f, 0.40326109528541565f), vec2<f32>(0.56171208620071411f, 0.2928445041179657f), vec2<f32>(0.65319478511810303f, 0.19869279861450195f), vec2<f32>(0.71095079183578491f, 0.12985430657863617f), vec2<f32>(0.7316511869430542f, 0.081501200795173645f), vec2<f32>(0.71713531017303467f, 0.050520800054073334f), vec2<f32>(0.66998302936553955f, 0.030874399468302727f), vec2<f32>(0.59695768356323242f, 0.01905369944870472f), vec2<f32>(0.50688481330871582f, 0.011363600380718708f), vec2<f32>(0.010585299693048f, 0.99188041687011719f), vec2<f32>(0.0020731999538838863f, 0.40556570887565613f), vec2<f32>(0.058628499507904053f, 0.55259382724761963f), vec2<f32>(0.16572730243206024f, 0.58792608976364136f), vec2<f32>(0.29784908890724182f, 0.50322818756103516f), vec2<f32>(0.4318917989730835f, 0.39728268980979919f), vec2<f32>(0.55288940668106079f, 0.2878929078578949f), vec2<f32>(0.64753270149230957f, 0.19779230654239655f), vec2<f32>(0.70724570751190186f, 0.12865540385246277f), vec2<f32>(0.72979277372360229f, 0.081281803548336029f), vec2<f32>(0.71553927659988403f, 0.050132200121879578f), vec2<f32>(0.66890257596969604f, 0.030810099095106125f), vec2<f32>(0.59605568647384644f, 0.018810199573636055f), vec2<f32>(0.50637918710708618f, 0.011774799786508083f), vec2<f32>(0.045746300369501114f, 1.025954008102417f), vec2<f32>(0.037434399127960205f, 0.88119810819625854f), vec2<f32>(0.044262498617172241f, 0.52496278285980225f), vec2<f32>(0.11310549825429916f, 0.46600010991096497f), vec2<f32>(0.23485749959945679f, 0.4375700056552887f), vec2<f32>(0.37963598966598511f, 0.36149460077285767f), vec2<f32>(0.51556599140167236f, 0.27323558926582336f), vec2<f32>(0.622580885887146f, 0.18986819684505463f), vec2<f32>(0.69136160612106323f, 0.12518900632858276f), vec2<f32>(0.71929609775543213f, 0.079071700572967529f), vec2<f32>(0.70917361974716187f, 0.049000799655914307f), vec2<f32>(0.66434282064437866f, 0.029954699799418449f), vec2<f32>(0.59224581718444824f, 0.018370399251580238f), vec2<f32>(0.5022997260093689f, 0.0110470000654459f), vec2<f32>(0.1206125020980835f, 0.77379542589187622f), vec2<f32>(0.12222660332918167f, 0.83616697788238525f), vec2<f32>(0.11106769740581512f, 0.74211102724075317f), vec2<f32>(0.12635010480880737f, 0.50614690780639648f), vec2<f32>(0.20402370393276215f, 0.39524701237678528f), vec2<f32>(0.32609659433364868f, 0.32315808534622192f), vec2<f32>(0.46191799640655518f, 0.24740250408649445f), vec2<f32>(0.57957160472869873f, 0.17592360079288483f), vec2<f32>(0.66025441884994507f, 0.11711639910936356f), vec2<f32>(0.69881141185760498f, 0.074622303247451782f), vec2<f32>(0.69453942775726318f, 0.046205401420593262f), vec2<f32>(0.65352827310562134f, 0.028243200853466988f), vec2<f32>(0.582955002784729f, 0.017136299982666969f), vec2<f32>(0.49382159113883972f, 0.010423099622130394f), vec2<f32>(0.26457729935646057f, 0.79617220163345337f), vec2<f32>(0.25447279214859009f, 0.71848297119140625f), vec2<f32>(0.24372699856758118f, 0.67536389827728271f), vec2<f32>(0.22911170125007629f, 0.58072292804718018f), vec2<f32>(0.24631629884243011f, 0.4128555953502655f), vec2<f32>(0.32152768969535828f, 0.3022313117980957f), vec2<f32>(0.42885839939117432f, 0.22238540649414062f), vec2<f32>(0.53810352087020874f, 0.157231405377388f), vec2<f32>(0.6227080225944519f, 0.10510919988155365f), vec2<f32>(0.66763401031494141f, 0.067231200635433197f), vec2<f32>(0.67200499773025513f, 0.041613798588514328f), vec2<f32>(0.63588422536849976f, 0.025304500013589859f), vec2<f32>(0.56762188673019409f, 0.015184500254690647f), vec2<f32>(0.47794249653816223f, 0.0090939002111554146f), vec2<f32>(0.43767940998077393f, 0.52778768539428711f), vec2<f32>(0.43497830629348755f, 0.55565857887268066f), vec2<f32>(0.42141589522361755f, 0.53836488723754883f), vec2<f32>(0.4008432924747467f, 0.49193951487541199f), vec2<f32>(0.37870550155639648f, 0.40763860940933228f), vec2<f32>(0.38813981413841248f, 0.28910300135612488f), vec2<f32>(0.44539439678192139f, 0.20043960213661194f), vec2<f32>(0.52257758378982544f, 0.13623130321502686f), vec2<f32>(0.59163397550582886f, 0.08995489776134491f), vec2<f32>(0.63798898458480835f, 0.057067699730396271f), vec2<f32>(0.64467430114746094f, 0.035208698362112045f), vec2<f32>(0.61179417371749878f, 0.021161999553442001f), vec2<f32>(0.5443912148475647f, 0.01255400013178587f), vec2<f32>(0.45556539297103882f, 0.0071943001821637154f), vec2<f32>(0.63681560754776001f, 0.37943580746650696f), vec2<f32>(0.63195270299911499f, 0.36018449068069458f), vec2<f32>(0.62122827768325806f, 0.35363009572029114f), vec2<f32>(0.59902858734130859f, 0.34027791023254395f), vec2<f32>(0.56643378734588623f, 0.30496558547019958f), vec2<f32>(0.5314096212387085f, 0.24438419938087463f), vec2<f32>(0.52357661724090576f, 0.16980840265750885f), vec2<f32>(0.5474010705947876f, 0.11221110075712204f), vec2<f32>(0.58856910467147827f, 0.071839697659015656f), vec2<f32>(0.61636549234390259f, 0.044951301068067551f), vec2<f32>(0.61752068996429443f, 0.027303200215101242f), vec2<f32>(0.58241552114486694f, 0.016233699396252632f), vec2<f32>(0.51425069570541382f, 0.0093830004334449768f), vec2<f32>(0.42317068576812744f, 0.0054049999453127384f), vec2<f32>(0.81267541646957397f, 0.17737489938735962f), vec2<f32>(0.81089460849761963f, 0.18592619895935059f), vec2<f32>(0.80203372240066528f, 0.18450069427490234f), vec2<f32>(0.78451091051101685f, 0.17923450469970703f), vec2<f32>(0.75236481428146362f, 0.17097190022468567f), vec2<f32>(0.70702672004699707f, 0.15113990008831024f), vec2<f32>(0.65327489376068115f, 0.11831910163164139f), vec2<f32>(0.62291878461837769f, 0.080542996525764465f), vec2<f32>(0.61463671922683716f, 0.051355399191379547f), vec2<f32>(0.61291992664337158f, 0.031513098627328873f), vec2<f32>(0.59584552049636841f, 0.018898999318480492f), vec2<f32>(0.5510483980178833f, 0.011001300066709518f), vec2<f32>(0.4772191047668457f, 0.0062648002058267593f), vec2<f32>(0.38401719927787781f, 0.0033825000282377005f), vec2<f32>(0.93769299983978271f, 0.067987002432346344f), vec2<f32>(0.93442130088806152f, 0.062844499945640564f), vec2<f32>(0.92932981252670288f, 0.062490198761224747f), vec2<f32>(0.91649138927459717f, 0.062854699790477753f), vec2<f32>(0.89388298988342285f, 0.061788100749254227f), vec2<f32>(0.85349130630493164f, 0.060242399573326111f), vec2<f32>(0.79553717374801636f, 0.054342899471521378f), vec2<f32>(0.72840338945388794f, 0.042959801852703094f), vec2<f32>(0.67323261499404907f, 0.029264500364661217f), vec2<f32>(0.63030177354812622f, 0.01836870051920414f), vec2<f32>(0.58399122953414917f, 0.010949400253593922f), vec2<f32>(0.5202292799949646f, 0.0063193999230861664f), vec2<f32>(0.43539279699325562f, 0.0035077000502496958f), vec2<f32>(0.33793559670448303f, 0.0019296000245958567f), vec2<f32>(0.99163192510604858f, 0.0048468997702002525f), vec2<f32>(0.99116522073745728f, 0.0079667996615171432f), vec2<f32>(0.98792862892150879f, 0.0080693000927567482f), vec2<f32>(0.98114508390426636f, 0.0078320000320672989f), vec2<f32>(0.96755552291870117f, 0.0086650997400283813f), vec2<f32>(0.94221091270446777f, 0.0096126003190875053f), vec2<f32>(0.89904522895812988f, 0.011190500110387802f), vec2<f32>(0.83300900459289551f, 0.011757499538362026f), vec2<f32>(0.75132989883422852f, 0.010313199833035469f), vec2<f32>(0.66817468404769897f, 0.0073938998393714428f), vec2<f32>(0.58449500799179077f, 0.0046966997906565666f), vec2<f32>(0.49239379167556763f, 0.0027479999698698521f), vec2<f32>(0.39069679379463196f, 0.0015397999668493867f), vec2<f32>(0.28739228844642639f, 0.00080069998512044549f), vec2<f32>(1.0003083944320679f, 0.001324899960309267f), vec2<f32>(1.0005995035171509f, -0.0010415000142529607f), vec2<f32>(0.99918842315673828f, -0.001095099956728518f), vec2<f32>(0.99662727117538452f, -0.00078689999645575881f), vec2<f32>(0.99067902565002441f, -0.00099460000637918711f), vec2<f32>(0.9789891242980957f, -0.00078649999340996146f), vec2<f32>(0.95506691932678223f, -0.00063089997274801135f), vec2<f32>(0.90853261947631836f, -4.8499998229090124e-05f), vec2<f32>(0.83005660772323608f, 0.00064739998197183013f), vec2<f32>(0.72199207544326782f, 0.0010636999504640698f), vec2<f32>(0.59814202785491943f, 0.00094429997261613607f), vec2<f32>(0.46943360567092896f, 0.00065719999838620424f), vec2<f32>(0.34491020441055298f, 0.00038939999649301171f), vec2<f32>(0.23603999614715576f, 0.00023839999630581588f), vec2<f32>(0.99982082843780518f, -0.0022625999990850687f), vec2<f32>(0.99921691417694092f, 0.00083259999519214034f), vec2<f32>(0.99951702356338501f, 0.00091000000247731805f), vec2<f32>(0.99938511848449707f, 0.00050560000818222761f), vec2<f32>(0.9986388087272644f, 0.00080109998816624284f), vec2<f32>(0.99591022729873657f, 0.00060789997223764658f), vec2<f32>(0.98590642213821411f, 0.00062870001420378685f), vec2<f32>(0.95896798372268677f, 0.00030819998937658966f), vec2<f32>(0.89731162786483765f, -5.1099999836878851e-05f), vec2<f32>(0.78470510244369507f, -0.00027940000290982425f), vec2<f32>(0.62571001052856445f, -0.00019700000120792538f), vec2<f32>(0.45251798629760742f, -0.00010209999891230837f), vec2<f32>(0.29973480105400085f, -3.3299998904112726e-05f), vec2<f32>(0.18639770150184631f, -3.4600001526996493e-05f), vec2<f32>(1.0049622058868408f, 0.0091308001428842545f), vec2<f32>(1.0013868808746338f, -0.0024170998949557543f), vec2<f32>(1.0036776065826416f, -0.0027135000564157963f), vec2<f32>(1.0048162937164307f, -0.0012006999459117651f), vec2<f32>(1.008644700050354f, -0.0023252000100910664f), vec2<f32>(1.0113898515701294f, -0.0016758999554440379f), vec2<f32>(1.0123437643051147f, -0.0019672000780701637f), vec2<f32>(0.99929207563400269f, -0.0011944000143557787f), vec2<f32>(0.95524948835372925f, -0.00035449999268166721f), vec2<f32>(0.85058838129043579f, 0.00027970000519417226f), vec2<f32>(0.6671786904335022f, 0.00011629999789875001f), vec2<f32>(0.44304949045181274f, 1.5300000086426735e-05f), vec2<f32>(0.25579911470413208f, -5.6400000175926834e-05f), vec2<f32>(0.14276920258998871f, 4.659999831346795e-05f) );
fn ggx_energy_fit_0( t_7 : vec2<f32>) -> vec2<f32>
{
    var x_9 : vec2<f32> = t_7 * vec2<f32>(11.0f) + vec2<f32>(1.0f);
    var cell_1 : vec2<f32> = clamp(floor(x_9), vec2<f32>(1.0f), vec2<f32>(11.0f));
    var _S137 : f32 = cell_1.x;
    var _S138 : vec4<f32> = ggx_energy_weights_0(x_9.x - _S137);
    var _S139 : f32 = cell_1.y;
    var _S140 : vec4<f32> = ggx_energy_weights_0(x_9.y - _S139);
    var _S141 : i32 = i32(_S137 - 1.0f) * i32(14) + i32(_S139 - 1.0f);
    var _S142 : vec2<f32> = vec2<f32>(0.0f);
    var i_1 : i32 = i32(0);
    var e_2 : vec2<f32> = _S142;
    loop
    {
        if((i_1 < i32(4)))
        {
        }
        else
        {
            break;
        }
        var j_0 : i32 = i32(0);
        var row_1 : vec2<f32> = _S142;
        loop
        {
            if((j_0 < i32(4)))
            {
            }
            else
            {
                break;
            }
            var row_2 : vec2<f32> = row_1 + GGX_ENERGY_COEFFICIENTS_0[_S141 + i_1 * i32(14) + j_0] * vec2<f32>(_S140[j_0]);
            j_0 = j_0 + i32(1);
            row_1 = row_2;
        }
        var e_3 : vec2<f32> = e_2 + row_1 * vec2<f32>(_S138[i_1]);
        i_1 = i_1 + i32(1);
        e_2 = e_3;
    }
    return e_2;
}

fn ggx_energy_0( n_dot_v_5 : f32,  roughness_21 : f32) -> vec2<f32>
{
    return ggx_energy_fit_0(ggx_energy_coordinates_0(n_dot_v_5, roughness_21));
}

fn coat_toward_0( layers_26 : ptr<function, SurfaceLayers_0>,  n_18 : vec3<f32>,  v_17 : vec3<f32>)
{
    if((((*layers_26).coat_0) <= 0.0f))
    {
        return;
    }
    if(((dot((*layers_26).coat_normal_0, v_17)) < 9.9999997473787516e-05f))
    {
        (*layers_26).coat_normal_0 = n_18;
    }
    (*layers_26).coat_energy_0 = ggx_energy_0(dot((*layers_26).coat_normal_0, v_17), (*layers_26).coat_roughness_0);
    return;
}

fn emission_towards_0( s_7 : TracedSurface_0,  v_18 : vec3<f32>) -> vec3<f32>
{
    var layers_27 : SurfaceLayers_0 = s_7.layers_0;
    coat_toward_0(&(layers_27), facing_normal_0(s_7, v_18), v_18);
    return s_7.emissive_0 * vec3<f32>(coat_transmission_0(layers_27));
}

fn emitter_light_sample_0( s_8 : TracedSurface_0,  arrived_0 : TracedSegment_0,  energy_12 : vec2<f32>,  rng_3 : ptr<function, PathRng_0>) -> LightSample_0
{
    var o_7 : LightSample_0;
    o_7.radiance_0 = vec3<f32>(0.0f);
    o_7.l_0 = vec3<f32>(0.0f, 1.0f, 0.0f);
    o_7.distance_0 = 0.0f;
    o_7.blends_0 = u32(0);
    var o_8 : LightSample_0 = o_7;
    if((TracerScene_emitter_instances_0()) == u32(0))
    {
        return o_8;
    }
    var which_1 : vec2<f32> = rng_next_pair_0(&((*rng_3)));
    var part_1 : vec2<f32> = rng_next_pair_0(&((*rng_3)));
    var _S143 : vec2<f32> = rng_next_pair_0(&((*rng_3)));
    var _S144 : EmitterPoint_0 = draw_emitter_0(which_1, part_1, _S143);
    var ray_4 : TracedSegment_0;
    var _S145 : vec3<f32> = ray_start_0(s_8, _S144.position_0 - s_8.position_1);
    ray_4.origin_0 = _S145;
    ray_4.tmin_0 = 0.0010000000474974513f;
    var _S146 : f32 = distance(_S144.position_0, _S145);
    ray_4.tmax_0 = _S146;
    var _S147 : bool;
    if((_S146 <= 0.0010000000474974513f))
    {
        _S147 = true;
    }
    else
    {
        _S147 = ((ray_4.tmax_0) >= 10000.0f);
    }
    if(_S147)
    {
        return o_8;
    }
    var bounce_0 : Bounce_0 = layered_towards_0(_S144.position_0 - ray_4.origin_0, s_8.normal_1, s_8.face_normal_0, - arrived_0.direction_1, s_8.albedo_0, s_8.metallic_0, s_8.roughness_0, hit_reflectance_0(s_8), energy_12, s_8.layers_0);
    ray_4.direction_1 = bounce_0.direction_2;
    ray_4.cone_0 = bounced_cone_0(arrived_0.cone_0, distance(arrived_0.origin_0, s_8.position_1), bounce_0.pdf_1);
    var _S148 : u32 = blend_choice_0((*rng_3), u32(2));
    ray_4.blends_1 = _S148;
    o_8.blends_0 = _S148;
    o_8.l_0 = bounce_0.direction_2;
    o_8.distance_0 = ray_4.tmax_0 * 0.99989998340606689f;
    var pdf_6 : f32 = emitter_pdf_0(_S144.density_0, _S144.normal_0, bounce_0.direction_2, ray_4.tmax_0);
    if(((bounce_0.pdf_1) <= 0.0f))
    {
        _S147 = true;
    }
    else
    {
        _S147 = (pdf_6 <= 0.0f);
    }
    if(_S147)
    {
        return o_8;
    }
    o_8.radiance_0 = bounce_0.weight_0 * vec3<f32>((bounce_0.pdf_1 / pdf_6 * power_heuristic_0(pdf_6, bounce_0.pdf_1))) * emission_towards_0(TracerScene_emitter_surface_0(ray_4, _S144), - o_8.l_0);
    return o_8;
}

fn share_below_horizon_0( height_0 : f32,  roughness_22 : f32) -> f32
{
    var sharpness_0 : f32 = 0.5f * (1.0f / max(roughness_22 * roughness_22, 9.9999997473787516e-05f) + sqrt(roughness_22));
    return 0.5f - 0.5f * sharpness_0 * height_0 / sqrt(1.0f + (sharpness_0 * sharpness_0 - 1.0f) * height_0 * height_0);
}

fn sky_gradient_0( dir_2 : vec3<f32>) -> vec3<f32>
{
    var _S149 : f32 = dir_2.y;
    if((_S149 >= 0.0f))
    {
        return mix(vec3<f32>(0.55000001192092896f, 0.62000000476837158f, 0.72000002861022949f), vec3<f32>(0.090000003576278687f, 0.15999999642372131f, 0.34999999403953552f), vec3<f32>(pow(clamp(_S149, 0.0f, 1.0f), 0.69999998807907104f)));
    }
    else
    {
        return mix(vec3<f32>(0.55000001192092896f, 0.62000000476837158f, 0.72000002861022949f), vec3<f32>(0.18000000715255737f, 0.15999999642372131f, 0.15000000596046448f), vec3<f32>(clamp(- _S149 * 3.0f, 0.0f, 1.0f)));
    }
}

struct Clouds_0
{
     num_march_steps_0 : i32,
     num_march_steps_to_light_0 : i32,
     radius_0 : vec3<f32>,
     offset_1 : vec3<f32>,
     threshold_0 : f32,
     scale_1 : f32,
     pillowness_0 : f32,
     cirrus_effect_0 : f32,
     powder_effect_0 : bool,
     wind_offset_0 : vec3<f32>,
};

fn cloud_unpack_0( scene_0 : ptr<function, CloudParams_std140_0>) -> Clouds_0
{
    var cloud_0 : Clouds_0;
    cloud_0.num_march_steps_0 = i32(clamp((*scene_0).cloudParameters_0.w, 4.0f, 128.0f));
    cloud_0.num_march_steps_to_light_0 = i32(clamp((*scene_0).cloudLightMarch_0.x, 1.0f, 128.0f));
    cloud_0.scale_1 = (*scene_0).cloudMeshScale_0.w;
    cloud_0.threshold_0 = (*scene_0).cloudMeshOffset_0.w;
    cloud_0.pillowness_0 = (*scene_0).cloudParameters_0.x;
    cloud_0.cirrus_effect_0 = (*scene_0).cloudParameters_0.y;
    cloud_0.powder_effect_0 = (((*scene_0).cloudParameters_0.z) > 0.5f);
    cloud_0.radius_0 = (*scene_0).cloudMeshScale_0.xyz * vec3<f32>(10.0f);
    cloud_0.offset_1 = (*scene_0).cloudMeshOffset_0.xyz;
    cloud_0.wind_offset_0 = (*scene_0).cloudLightMarch_0.yzw;
    return cloud_0;
}

fn box_intersect_0( ro_0 : vec3<f32>,  rd_0 : vec3<f32>,  cloud_1 : Clouds_0,  oT_0 : ptr<function, vec2<f32>>) -> bool
{
    (*oT_0) = vec2<f32>(0.0f, 0.0f);
    var m_8 : vec3<f32> = vec3<f32>(1.0f) / select(rd_0, vec3<f32>(1.00000000317107685e-30f), rd_0 == vec3<f32>(0.0f));
    var k_5 : vec3<f32> = abs(m_8) * cloud_1.radius_0;
    var _S150 : vec3<f32> = - (m_8 * (ro_0 - cloud_1.offset_1));
    var t1_0 : vec3<f32> = _S150 - k_5;
    var t2_0 : vec3<f32> = _S150 + k_5;
    var _S151 : f32 = max(max(t1_0.x, t1_0.y), t1_0.z);
    var _S152 : f32 = min(min(t2_0.x, t2_0.y), t2_0.z);
    var _S153 : bool;
    if((_S151 > _S152))
    {
        _S153 = true;
    }
    else
    {
        _S153 = (_S152 < 0.0f);
    }
    if(_S153)
    {
        return false;
    }
    (*oT_0) = vec2<f32>(_S151, _S152);
    return true;
}

struct CloudShadowSpace_0
{
     u_3 : vec3<f32>,
     v_19 : vec3<f32>,
     centre_0 : vec2<f32>,
     half_extent_0 : vec2<f32>,
};

fn cloud_shadow_space_0( cloud_2 : Clouds_0,  toLight_0 : vec3<f32>) -> CloudShadowSpace_0
{
    var reference_0 : vec3<f32>;
    if(((abs(toLight_0.y)) > 0.99900001287460327f))
    {
        reference_0 = vec3<f32>(1.0f, 0.0f, 0.0f);
    }
    else
    {
        reference_0 = vec3<f32>(0.0f, 1.0f, 0.0f);
    }
    var space_0 : CloudShadowSpace_0;
    var _S154 : vec3<f32> = normalize(cross(reference_0, toLight_0));
    space_0.u_3 = _S154;
    var _S155 : vec3<f32> = cross(toLight_0, _S154);
    space_0.v_19 = _S155;
    space_0.centre_0 = vec2<f32>(dot(_S154, cloud_2.offset_1), dot(_S155, cloud_2.offset_1));
    space_0.half_extent_0 = vec2<f32>(dot(abs(_S154), cloud_2.radius_0), dot(abs(_S155), cloud_2.radius_0));
    return space_0;
}

fn cloud_shadow_texel_position_0( space_1 : CloudShadowSpace_0,  position_3 : vec3<f32>) -> vec2<f32>
{
    var _S156 : vec2<f32> = vec2<f32>(0.5f);
    return ((vec2<f32>(dot(space_1.u_3, position_3), dot(space_1.v_19, position_3)) - space_1.centre_0) / space_1.half_extent_0 * _S156 + _S156) * vec2<f32>(512.0f) - _S156;
}

fn TracerCloudShadowTexels_optical_depth_0( texel_1 : vec2<i32>) -> f32
{
    var _S157 : vec3<i32> = vec3<i32>(texel_1, i32(0));
    return (textureLoad((tracerCloudShadow_0), ((_S157)).xy, ((_S157)).z).x);
}

fn cloud_shadow_bilinear_0( position_4 : vec2<f32>) -> f32
{
    var base_4 : vec2<f32> = floor(position_4);
    var f_1 : vec2<f32> = position_4 - base_4;
    var _S158 : vec2<i32> = vec2<i32>(base_4);
    var _S159 : vec2<i32> = vec2<i32>(i32(0));
    var _S160 : vec2<i32> = vec2<i32>(i32(511));
    var lo_0 : vec2<i32> = clamp(_S158, _S159, _S160);
    var hi_0 : vec2<i32> = clamp(_S158 + vec2<i32>(i32(1)), _S159, _S160);
    var _S161 : f32 = f_1.x;
    return mix(mix(TracerCloudShadowTexels_optical_depth_0(lo_0), TracerCloudShadowTexels_optical_depth_0(vec2<i32>(hi_0.x, lo_0.y)), _S161), mix(TracerCloudShadowTexels_optical_depth_0(vec2<i32>(lo_0.x, hi_0.y)), TracerCloudShadowTexels_optical_depth_0(hi_0), _S161), f_1.y);
}

fn is_finite_0( x_10 : f32) -> bool
{
    return (((bitcast<u32>((x_10))) & (u32(2139095040)))) != u32(2139095040);
}

fn cloud_sunward_depth_0( cloud_3 : Clouds_0,  toLight_1 : vec3<f32>,  position_5 : vec3<f32>) -> f32
{
    var _S162 : f32 = cloud_shadow_bilinear_0(cloud_shadow_texel_position_0(cloud_shadow_space_0(cloud_3, toLight_1), position_5));
    var _S163 : bool;
    if(is_finite_0(_S162))
    {
        _S163 = (_S162 > 0.0f);
    }
    else
    {
        _S163 = false;
    }
    var _S164 : f32;
    if(_S163)
    {
        _S164 = _S162;
    }
    else
    {
        _S164 = 0.0f;
    }
    return _S164;
}

fn cloud_sky_transmittance_0( cloud_4 : Clouds_0,  toLight_2 : vec3<f32>,  position_6 : vec3<f32>,  dir_3 : vec3<f32>) -> f32
{
    var oT_1 : vec2<f32>;
    var _S165 : bool = box_intersect_0(position_6, dir_3, cloud_4, &(oT_1));
    if(!_S165)
    {
        return 1.0f;
    }
    var _S166 : f32 = max(oT_1.x, 0.0f);
    var ahead_0 : f32 = oT_1.y - _S166;
    var middle_0 : vec3<f32> = position_6 + dir_3 * vec3<f32>((_S166 + 0.5f * ahead_0));
    var sunward_0 : vec2<f32>;
    var _S167 : bool = box_intersect_0(middle_0, toLight_2, cloud_4, &(sunward_0));
    if(!_S167)
    {
        return 1.0f;
    }
    return 1.0f / (1.0f + 0.375f * (cloud_sunward_depth_0(cloud_4, toLight_2, middle_0) * ahead_0 / max(sunward_0.y - sunward_0.x, 9.99999997475242708e-07f)));
}

fn sky_light_sample_0( s_9 : TracedSurface_0,  v_20 : vec3<f32>,  energy_13 : vec2<f32>,  rng_4 : ptr<function, PathRng_0>) -> LightSample_0
{
    var o_9 : LightSample_0;
    o_9.radiance_0 = vec3<f32>(0.0f);
    o_9.l_0 = vec3<f32>(0.0f, 1.0f, 0.0f);
    o_9.distance_0 = 0.0f;
    o_9.blends_0 = u32(0);
    var o_10 : LightSample_0 = o_9;
    if(u32(traceFrame_0.sky_turn_0.z) == u32(0))
    {
        return o_10;
    }
    var pick_1 : vec2<f32> = rng_next_pair_0(&((*rng_4)));
    var _S168 : vec2<f32> = rng_next_pair_0(&((*rng_4)));
    var _S169 : SkyDraw_0 = draw_sky_0(pick_1, _S168);
    var bounce_1 : Bounce_0 = layered_towards_0(_S169.direction_0, s_9.normal_1, s_9.face_normal_0, v_20, s_9.albedo_0, s_9.metallic_0, s_9.roughness_0, hit_reflectance_0(s_9), energy_13, s_9.layers_0);
    o_10.l_0 = bounce_1.direction_2;
    o_10.distance_0 = 10000.0f;
    o_10.blends_0 = blend_choice_0((*rng_4), u32(1));
    var _S170 : bool;
    if(((bounce_1.pdf_1) <= 0.0f))
    {
        _S170 = true;
    }
    else
    {
        _S170 = ((_S169.pdf_0) <= 0.0f);
    }
    if(_S170)
    {
        return o_10;
    }
    var _S171 : vec3<f32> = bounce_1.weight_0 * vec3<f32>((bounce_1.pdf_1 / _S169.pdf_0 * power_heuristic_0(_S169.pdf_0, bounce_1.pdf_1)));
    var _S172 : vec3<f32> = o_10.l_0;
    var baked_0 : vec3<f32> = (textureSampleLevel((tracerPrefiltered_0), (tracerIblSampler_0), (turn_about_up_0(_S172, traceFrame_0.sky_turn_0.x)), (0.0f))).xyz + traceFrame_0.sky_ground_0.xyz * vec3<f32>(share_below_horizon_0(_S172.y, 0.0f));
    var sky_1 : vec3<f32>;
    if((traceFrame_0.lights_0.y) != u32(0))
    {
        sky_1 = baked_0;
    }
    else
    {
        sky_1 = sky_gradient_0(_S172);
    }
    if(((traceFrame_0.cloud_shadow_gate_0.x) >= 0.5f))
    {
        var _S173 : CloudParams_std140_0 = traceFrame_0.cloud_params_0;
        var _S174 : Clouds_0 = cloud_unpack_0(&(_S173));
        sky_1 = sky_1 * vec3<f32>(cloud_sky_transmittance_0(_S174, traceFrame_0.light_dir_0.xyz, s_9.position_1, _S172));
    }
    var _S175 : vec3<f32> = sky_1 * vec3<f32>(traceFrame_0.light_radiance_0.w);
    o_10.radiance_0 = _S171 * _S175;
    return o_10;
}

struct PunctualLight_0
{
     position_7 : vec3<f32>,
     kind_0 : f32,
     radiance_5 : vec3<f32>,
     range_0 : f32,
     direction_10 : vec3<f32>,
     cos_inner_0 : f32,
     cos_outer_0 : f32,
};

fn unpack_punctual_light_0( a_8 : vec4<f32>,  b_7 : vec4<f32>,  c_6 : vec4<f32>,  d_4 : vec4<f32>) -> PunctualLight_0
{
    var light_0 : PunctualLight_0;
    light_0.position_7 = a_8.xyz;
    light_0.kind_0 = a_8.w;
    light_0.radiance_5 = b_7.xyz;
    light_0.range_0 = b_7.w;
    light_0.direction_10 = c_6.xyz;
    light_0.cos_inner_0 = c_6.w;
    light_0.cos_outer_0 = d_4.x;
    return light_0;
}

struct PunctualIncidence_0
{
     l_15 : vec3<f32>,
     distance_2 : f32,
     attenuation_0 : f32,
};

fn punctual_incidence_0( light_1 : PunctualLight_0,  position_8 : vec3<f32>) -> PunctualIncidence_0
{
    var o_11 : PunctualIncidence_0;
    o_11.attenuation_0 = 1.0f;
    if(((light_1.kind_0) > 2.5f))
    {
        o_11.l_15 = normalize(- light_1.direction_10);
        o_11.distance_2 = 3.00000000549775576e+38f;
        return o_11;
    }
    var toLight_3 : vec3<f32> = light_1.position_7 - position_8;
    var _S176 : f32 = max(length(toLight_3), 9.9999997473787516e-05f);
    o_11.distance_2 = _S176;
    o_11.l_15 = toLight_3 / vec3<f32>(_S176);
    o_11.attenuation_0 = 1.0f / (_S176 * _S176);
    if(((light_1.range_0) > 0.0f))
    {
        var k_6 : f32 = clamp(1.0f - pow(o_11.distance_2 / light_1.range_0, 4.0f), 0.0f, 1.0f);
        o_11.attenuation_0 = o_11.attenuation_0 * (k_6 * k_6);
    }
    if(((light_1.kind_0) > 1.5f))
    {
        o_11.attenuation_0 = o_11.attenuation_0 * smoothstep(light_1.cos_outer_0, light_1.cos_inner_0, dot(normalize(light_1.direction_10), - o_11.l_15));
    }
    return o_11;
}

fn layered_direct_0( n_19 : vec3<f32>,  v_21 : vec3<f32>,  l_16 : vec3<f32>,  albedo_14 : vec3<f32>,  metallic_14 : f32,  roughness_23 : f32,  reflectance_16 : vec4<f32>,  radiance_6 : vec3<f32>,  energy_14 : vec2<f32>,  layers_28 : SurfaceLayers_0) -> vec3<f32>
{
    return layered_brdf_0(n_19, v_21, l_16, albedo_14, metallic_14, roughness_23, reflectance_16, radiance_6, energy_14, layers_28, false);
}

fn punctual_sample_0( s_10 : TracedSurface_0,  v_22 : vec3<f32>,  energy_15 : vec2<f32>,  light_2 : PunctualLight_0) -> LightSample_0
{
    var o_12 : LightSample_0;
    o_12.radiance_0 = vec3<f32>(0.0f);
    o_12.l_0 = vec3<f32>(0.0f, 1.0f, 0.0f);
    o_12.distance_0 = 0.0f;
    o_12.blends_0 = u32(0);
    var o_13 : LightSample_0 = o_12;
    var incidence_0 : PunctualIncidence_0 = punctual_incidence_0(light_2, s_10.position_1);
    o_13.l_0 = incidence_0.l_15;
    o_13.distance_0 = incidence_0.distance_2 * 0.99989998340606689f;
    var _S177 : bool;
    if(((incidence_0.attenuation_0) <= 0.0f))
    {
        _S177 = true;
    }
    else
    {
        _S177 = !layers_face_0(s_10.layers_0, s_10.normal_1, incidence_0.l_15);
    }
    if(_S177)
    {
        return o_13;
    }
    o_13.radiance_0 = layered_direct_0(s_10.normal_1, v_22, incidence_0.l_15, s_10.albedo_0, s_10.metallic_0, s_10.roughness_0, hit_reflectance_0(s_10), light_2.radiance_5 * vec3<f32>(incidence_0.attenuation_0), energy_15, s_10.layers_0);
    return o_13;
}

fn picked_punctual_sample_0( s_11 : TracedSurface_0,  v_23 : vec3<f32>,  energy_16 : vec2<f32>,  rng_5 : ptr<function, PathRng_0>) -> LightSample_0
{
    const _S178 : vec3<f32> = vec3<f32>(0.2125999927520752f, 0.71520000696182251f, 0.072200000286102295f);
    var o_14 : LightSample_0;
    o_14.radiance_0 = vec3<f32>(0.0f);
    o_14.l_0 = vec3<f32>(0.0f, 1.0f, 0.0f);
    o_14.distance_0 = 0.0f;
    o_14.blends_0 = u32(0);
    var picked_0 : LightSample_0 = o_14;
    var _S179 : u32 = traceFrame_0.lights_0.x;
    if(_S179 == u32(0))
    {
        return picked_0;
    }
    var _S180 : u32 = min(_S179, u32(16));
    var _S181 : vec2<f32> = rng_next_pair_0(&((*rng_5)));
    var u_4 : vec2<f32> = _S181;
    var chosen_0 : f32 = 1.0f;
    var i_2 : u32 = u32(0);
    var total_0 : f32 = 0.0f;
    loop
    {
        if((i_2 < _S180))
        {
        }
        else
        {
            break;
        }
        var first_2 : u32 = i_2 * _S179 / _S180;
        var _S182 : u32 = i_2 + u32(1);
        var _S183 : u32 = _S182 * _S179 / _S180;
        var stretch_2 : u32 = _S183 - first_2;
        var _S184 : u32 = (first_2 + drawn_index_0(u_4.y, stretch_2)) * u32(4);
        var light_3 : LightSample_0 = punctual_sample_0(s_11, v_23, energy_16, unpack_punctual_light_0(tracerLights_0[_S184], tracerLights_0[_S184 + u32(1)], tracerLights_0[_S184 + u32(2)], tracerLights_0[_S184 + u32(3)]));
        var _S185 : vec3<f32> = light_3.radiance_0 * vec3<f32>(f32(stretch_2));
        light_3.radiance_0 = _S185;
        var weight_1 : f32 = dot(_S185, _S178);
        if((weight_1 <= 0.0f))
        {
            i_2 = _S182;
            continue;
        }
        var total_1 : f32 = total_0 + weight_1;
        var share_1 : f32 = weight_1 / total_1;
        var chosen_1 : f32;
        if(((u_4.x) <= share_1))
        {
            picked_0 = light_3;
            u_4[i32(0)] = u_4[i32(0)] / share_1;
            chosen_1 = weight_1;
        }
        else
        {
            u_4[i32(0)] = (u_4.x - share_1) / (1.0f - share_1);
            chosen_1 = chosen_0;
        }
        chosen_0 = chosen_1;
        total_0 = total_1;
        i_2 = _S182;
    }
    picked_0.radiance_0 = picked_0.radiance_0 * vec3<f32>((total_0 / chosen_0));
    return picked_0;
}

struct CubePlace_0
{
     face_1 : u32,
     uv_6 : vec2<f32>,
};

fn cube_place_0( dir_4 : vec3<f32>) -> CubePlace_0
{
    var along_4 : vec3<f32> = abs(dir_4);
    var o_15 : CubePlace_0;
    var _S186 : f32 = along_4.x;
    var _S187 : f32 = along_4.y;
    var _S188 : bool;
    if((_S186 >= _S187))
    {
        _S188 = (_S186 >= (along_4.z));
    }
    else
    {
        _S188 = false;
    }
    var _S189 : u32;
    var _S190 : f32;
    var at_4 : vec2<f32>;
    if(_S188)
    {
        var _S191 : bool = ((dir_4.x) > 0.0f);
        if(_S191)
        {
            _S189 = u32(0);
        }
        else
        {
            _S189 = u32(1);
        }
        o_15.face_1 = _S189;
        if(_S191)
        {
            _S190 = - dir_4.z;
        }
        else
        {
            _S190 = dir_4.z;
        }
        at_4 = vec2<f32>(_S190, - dir_4.y) / vec2<f32>(_S186);
    }
    else
    {
        var _S192 : f32 = along_4.z;
        if((_S187 >= _S192))
        {
            var _S193 : bool = ((dir_4.y) > 0.0f);
            if(_S193)
            {
                _S189 = u32(2);
            }
            else
            {
                _S189 = u32(3);
            }
            o_15.face_1 = _S189;
            var _S194 : f32 = dir_4.x;
            if(_S193)
            {
                _S190 = dir_4.z;
            }
            else
            {
                _S190 = - dir_4.z;
            }
            at_4 = vec2<f32>(_S194, _S190) / vec2<f32>(_S187);
        }
        else
        {
            var _S195 : bool = ((dir_4.z) > 0.0f);
            if(_S195)
            {
                _S189 = u32(4);
            }
            else
            {
                _S189 = u32(5);
            }
            o_15.face_1 = _S189;
            if(_S195)
            {
                _S190 = dir_4.x;
            }
            else
            {
                _S190 = - dir_4.x;
            }
            at_4 = vec2<f32>(_S190, - dir_4.y) / vec2<f32>(_S192);
        }
    }
    var _S196 : vec2<f32> = vec2<f32>(0.5f);
    o_15.uv_6 = _S196 * at_4 + _S196;
    return o_15;
}

fn sky_table_pdf_0( dir_5 : vec3<f32>) -> f32
{
    var _S197 : u32 = u32(traceFrame_0.sky_turn_0.z);
    if(_S197 == u32(0))
    {
        return 0.0f;
    }
    var place_1 : CubePlace_0 = cube_place_0(turn_about_up_0(dir_5, traceFrame_0.sky_turn_0.x));
    var _S198 : vec2<u32> = min(vec2<u32>(place_1.uv_6 * vec2<f32>(f32(_S197))), vec2<u32>((_S197 - u32(1))));
    var _S199 : u32 = (place_1.face_1 * _S197 + _S198.y) * _S197 + _S198.x;
    var _S200 : u32 = u32(traceFrame_0.sky_turn_0.z);
    var _S201 : u32 = _S199 % _S200;
    var _S202 : i32 = i32(_S201);
    var _S203 : u32 = _S199 / _S200;
    var _S204 : vec3<i32> = vec3<i32>(_S202, i32(_S203), i32(0));
    return sky_cell_density_0((textureLoad((tracerSkyTable_0), ((_S204)).xy, ((_S204)).z)).z, place_1.uv_6);
}

fn unit_disk_point_0( u_5 : vec2<f32>) -> vec2<f32>
{
    var angle_0 : f32 = 6.2831854820251465f * u_5.y;
    return vec2<f32>(sqrt(u_5.x)) * vec2<f32>(cos(angle_0), sin(angle_0));
}

fn orthonormal_basis_0( n_20 : vec3<f32>,  t_8 : ptr<function, vec3<f32>>,  b_8 : ptr<function, vec3<f32>>)
{
    var _S205 : f32 = n_20.z;
    var s_12 : f32;
    if((_S205 >= 0.0f))
    {
        s_12 = 1.0f;
    }
    else
    {
        s_12 = -1.0f;
    }
    var a_9 : f32 = -1.0f / (s_12 + _S205);
    var _S206 : f32 = n_20.x;
    var _S207 : f32 = n_20.y;
    var c_7 : f32 = _S206 * _S207 * a_9;
    (*t_8) = vec3<f32>(1.0f + s_12 * _S206 * _S206 * a_9, s_12 * c_7, - s_12 * _S206);
    (*b_8) = vec3<f32>(c_7, s_12 + _S207 * _S207 * a_9, - _S207);
    return;
}

fn sun_disk_direction_0( l_17 : vec3<f32>,  tan_radius_0 : f32,  at_5 : vec2<f32>) -> vec3<f32>
{
    var t_9 : vec3<f32>;
    var b_9 : vec3<f32>;
    orthonormal_basis_0(l_17, &(t_9), &(b_9));
    return normalize(l_17 + (t_9 * vec3<f32>(at_5.x) + b_9 * vec3<f32>(at_5.y)) * vec3<f32>(tan_radius_0));
}

fn drawn_sun_direction_0( rng_6 : ptr<function, PathRng_0>) -> vec3<f32>
{
    var _S208 : vec3<f32> = traceFrame_0.light_dir_0.xyz;
    var _S209 : f32 = traceFrame_0.sky_turn_0.y;
    var l_18 : vec3<f32>;
    if((_S209 > 0.0f))
    {
        var _S210 : vec2<f32> = rng_next_pair_0(&((*rng_6)));
        l_18 = sun_disk_direction_0(_S208, _S209, unit_disk_point_0(_S210));
    }
    else
    {
        l_18 = _S208;
    }
    return l_18;
}

struct PathFog_0
{
     left_0 : vec3<f32>,
     sky_2 : vec3<f32>,
     point_0 : TracedSurface_0,
     sun_1 : LightSample_0,
};

fn TracerScene_sun_radiance_0() -> vec3<f32>
{
    return traceFrame_0.light_radiance_0.xyz;
}

fn cloud_sun_transmittance_0( cloud_5 : Clouds_0,  toLight_4 : vec3<f32>,  position_9 : vec3<f32>) -> f32
{
    var oT_2 : vec2<f32>;
    var _S211 : bool = box_intersect_0(position_9, toLight_4, cloud_5, &(oT_2));
    if(!_S211)
    {
        return 1.0f;
    }
    var chord_0 : f32 = oT_2.y - oT_2.x;
    var ahead_1 : f32;
    if((chord_0 > 0.0f))
    {
        ahead_1 = saturate((oT_2.y - max(oT_2.x, 0.0f)) / chord_0);
    }
    else
    {
        ahead_1 = 0.0f;
    }
    return exp(- cloud_sunward_depth_0(cloud_5, toLight_4, position_9) * ahead_1);
}

fn sun_sample_0( s_13 : TracedSurface_0,  v_24 : vec3<f32>,  energy_17 : vec2<f32>,  l_19 : vec3<f32>,  radiance_7 : vec3<f32>) -> LightSample_0
{
    var o_16 : LightSample_0;
    o_16.radiance_0 = vec3<f32>(0.0f);
    o_16.l_0 = vec3<f32>(0.0f, 1.0f, 0.0f);
    o_16.distance_0 = 0.0f;
    o_16.blends_0 = u32(0);
    var o_17 : LightSample_0 = o_16;
    o_17.l_0 = l_19;
    o_17.distance_0 = 10000.0f;
    if(!layers_face_0(s_13.layers_0, s_13.normal_1, l_19))
    {
        return o_17;
    }
    o_17.radiance_0 = layered_direct_0(s_13.normal_1, v_24, l_19, s_13.albedo_0, s_13.metallic_0, s_13.roughness_0, hit_reflectance_0(s_13), radiance_7, energy_17, s_13.layers_0);
    return o_17;
}

fn sun_light_sample_0( s_14 : TracedSurface_0,  v_25 : vec3<f32>,  energy_18 : vec2<f32>,  l_20 : vec3<f32>) -> LightSample_0
{
    var _S212 : f32;
    var _S213 : vec3<f32> = TracerScene_sun_radiance_0();
    loop
    {
        if(((traceFrame_0.cloud_shadow_gate_0.x) < 0.5f))
        {
            _S212 = 1.0f;
            break;
        }
        var _S214 : CloudParams_std140_0 = traceFrame_0.cloud_params_0;
        var _S215 : Clouds_0 = cloud_unpack_0(&(_S214));
        _S212 = cloud_sun_transmittance_0(_S215, traceFrame_0.light_dir_0.xyz, s_14.position_1);
        break;
    }
    return sun_sample_0(s_14, v_25, energy_18, l_20, _S213 * vec3<f32>(_S212));
}

fn medium_along_0( layers_29 : SurfaceLayers_0,  n_21 : vec3<f32>,  l_21 : vec3<f32>,  medium_0 : vec3<f32>) -> vec3<f32>
{
    var _S216 : bool;
    if(goes_through_0(layers_29, n_21, l_21))
    {
        _S216 = ((layers_29.thickness_0) > 0.0f);
    }
    else
    {
        _S216 = false;
    }
    var _S217 : vec3<f32>;
    if(_S216)
    {
        _S217 = layers_29.absorption_0;
    }
    else
    {
        _S217 = medium_0;
    }
    return _S217;
}

fn body_left_0( absorption_3 : vec3<f32>,  length_0 : f32) -> vec3<f32>
{
    return exp(- absorption_3 * vec3<f32>(length_0));
}

fn body_left_of_0( light_4 : LightSample_0,  s_15 : TracedSurface_0,  medium_1 : vec3<f32>) -> vec3<f32>
{
    var _S218 : vec3<f32>;
    if(((light_4.distance_0) < 10000.0f))
    {
        _S218 = body_left_0(medium_along_0(s_15.layers_0, s_15.normal_1, light_4.l_0, medium_1), light_4.distance_0);
    }
    else
    {
        _S218 = vec3<f32>(1.0f);
    }
    return _S218;
}

struct LevelRay_0
{
     origin_2 : vec3<f32>,
     direction_11 : vec3<f32>,
     inv_0 : vec3<f32>,
     slant_0 : vec3<f32>,
     axis_1 : u32,
};

fn trace_miss_0( tmax_2 : f32) -> TraceHit_0
{
    var hit_3 : TraceHit_0;
    hit_3.t_2 = tmax_2;
    hit_3.instance_3 = u32(4294967295);
    hit_3.triangle_3 = u32(0);
    hit_3.barycentrics_1 = vec2<f32>(0.0f, 0.0f);
    return hit_3;
}

fn TracerBvh_top_root_0() -> u32
{
    var _S219 : u32;
    if((tracerInfo_0.instance_count_0) == u32(0))
    {
        _S219 = u32(4294967295);
    }
    else
    {
        _S219 = tracerInfo_0.tlas_root_0;
    }
    return _S219;
}

fn nudge_0( c_8 : f32) -> f32
{
    var _S220 : f32;
    if(((abs(c_8)) > 1.00000000317107685e-30f))
    {
        _S220 = c_8;
    }
    else
    {
        if((c_8 < 0.0f))
        {
            _S220 = -1.00000000317107685e-30f;
        }
        else
        {
            _S220 = 1.00000000317107685e-30f;
        }
    }
    return _S220;
}

fn safe_inverse_0( d_5 : vec3<f32>) -> vec3<f32>
{
    return vec3<f32>(1.0f / nudge_0(d_5.x), 1.0f / nudge_0(d_5.y), 1.0f / nudge_0(d_5.z));
}

fn longest_axis_0( d_6 : vec3<f32>) -> u32
{
    var a_10 : vec3<f32> = abs(d_6);
    var _S221 : f32 = a_10.z;
    var _S222 : f32 = a_10.x;
    var _S223 : bool;
    if((_S221 >= _S222))
    {
        _S223 = (_S221 >= (a_10.y));
    }
    else
    {
        _S223 = false;
    }
    var _S224 : u32;
    if(_S223)
    {
        _S224 = u32(2);
    }
    else
    {
        if((_S222 >= (a_10.y)))
        {
            _S224 = u32(0);
        }
        else
        {
            _S224 = u32(1);
        }
    }
    return _S224;
}

fn axis_last_0( v_26 : vec3<f32>,  axis_2 : u32) -> vec3<f32>
{
    var _S225 : vec3<f32>;
    if(axis_2 == u32(2))
    {
        _S225 = v_26;
    }
    else
    {
        if(axis_2 == u32(0))
        {
            _S225 = v_26.yzx;
        }
        else
        {
            _S225 = v_26.zxy;
        }
    }
    return _S225;
}

fn level_ray_0( origin_3 : vec3<f32>,  direction_12 : vec3<f32>) -> LevelRay_0
{
    var ray_5 : LevelRay_0;
    ray_5.origin_2 = origin_3;
    ray_5.direction_11 = direction_12;
    var _S226 : vec3<f32> = safe_inverse_0(direction_12);
    ray_5.inv_0 = _S226;
    var _S227 : u32 = longest_axis_0(direction_12);
    ray_5.axis_1 = _S227;
    var steep_0 : f32 = axis_last_0(_S226, _S227).z;
    ray_5.slant_0 = vec3<f32>(axis_last_0(direction_12, _S227).xy * vec2<f32>(steep_0), steep_0);
    return ray_5;
}

struct BvhNode_0
{
     lo_1 : vec3<f32>,
     first_3 : u32,
     hi_1 : vec3<f32>,
     count_2 : u32,
};

fn load_node_0( index_12 : u32) -> BvhNode_0
{
    var a_11 : vec4<f32> = tracerRecords_0[index_12];
    var b_10 : vec4<f32> = tracerNodeMax_0[index_12];
    var node_0 : BvhNode_0;
    node_0.lo_1 = a_11.xyz;
    node_0.first_3 = (bitcast<u32>((a_11.w)));
    node_0.hi_1 = b_10.xyz;
    node_0.count_2 = (bitcast<u32>((b_10.w)));
    return node_0;
}

fn TracerBvh_node_0( index_13 : u32,  in_mesh_0 : bool) -> BvhNode_0
{
    return load_node_0(index_13);
}

fn box_entry_0( node_1 : BvhNode_0,  origin_4 : vec3<f32>,  inv_1 : vec3<f32>,  tmin_2 : f32,  tmax_3 : f32) -> f32
{
    var t0_0 : vec3<f32> = (node_1.lo_1 - origin_4) * inv_1;
    var t1_1 : vec3<f32> = (node_1.hi_1 - origin_4) * inv_1;
    var _S228 : vec3<f32> = min(t0_0, t1_1);
    var _S229 : vec3<f32> = max(t0_0, t1_1);
    var _S230 : f32 = max(max(_S228.x, _S228.y), max(_S228.z, tmin_2));
    var _S231 : f32;
    if((_S230 <= (min(min(_S229.x, _S229.y), min(_S229.z, tmax_3)) * 1.0000009536743164f)))
    {
        _S231 = _S230;
    }
    else
    {
        _S231 = 3.00000000549775576e+38f;
    }
    return _S231;
}

struct BvhEntry_0
{
     origin_5 : vec3<f32>,
     direction_13 : vec3<f32>,
     root_0 : u32,
};

fn TracerBvh_enter_0( instance_6 : u32,  ray_6 : TraceRay_0) -> BvhEntry_0
{
    var inst_3 : TraceInstance_0 = load_instance_0(instance_6);
    var entry_0 : BvhEntry_0;
    entry_0.origin_5 = transform_point_0(inst_3.world_to_object_0, ray_6.origin_1);
    entry_0.direction_13 = transform_vector_0(inst_3.world_to_object_0, ray_6.direction_8);
    entry_0.root_0 = inst_3.blas_root_0;
    return entry_0;
}

struct BvhCorners_0
{
     p0_1 : vec3<f32>,
     p1_1 : vec3<f32>,
     p2_1 : vec3<f32>,
     masked_0 : bool,
};

fn TracerBvh_corners_0( triangle_6 : u32) -> BvhCorners_0
{
    var tri_3 : vec4<u32> = tracerTriangles_0[triangle_6];
    var c_9 : BvhCorners_0;
    c_9.p0_1 = trace_position_0(tri_3.x);
    c_9.p1_1 = trace_position_0(tri_3.y);
    c_9.p2_1 = trace_position_0(tri_3.z);
    c_9.masked_0 = (((tri_3.w) & (u32(2147483648)))) != u32(0);
    return c_9;
}

fn seen_corner_0( ray_7 : LevelRay_0,  p_1 : vec3<f32>) -> vec3<f32>
{
    var c_10 : vec3<f32> = axis_last_0(p_1 - ray_7.origin_2, ray_7.axis_1);
    var _S232 : f32 = c_10.z;
    return vec3<f32>(c_10.xy - ray_7.slant_0.xy * vec2<f32>(_S232), _S232 * ray_7.slant_0.z);
}

fn edge_side_0( a_12 : vec2<f32>,  b_11 : vec2<f32>) -> f32
{
    var _S233 : f32 = b_11.x;
    var _S234 : f32 = a_12.x;
    var turned_1 : bool;
    if((_S233 < _S234))
    {
        turned_1 = true;
    }
    else
    {
        if(_S233 == _S234)
        {
            turned_1 = ((b_11.y) < (a_12.y));
        }
        else
        {
            turned_1 = false;
        }
    }
    var first_4 : vec2<f32>;
    if(turned_1)
    {
        first_4 = b_11;
    }
    else
    {
        first_4 = a_12;
    }
    var last_0 : vec2<f32>;
    if(turned_1)
    {
        last_0 = a_12;
    }
    else
    {
        last_0 = b_11;
    }
    var area_1 : f32 = first_4.x * last_0.y - first_4.y * last_0.x;
    var area_2 : f32;
    if(area_1 == 0.0f)
    {
        area_2 = 1.00000000317107685e-30f;
    }
    else
    {
        area_2 = area_1;
    }
    if(turned_1)
    {
        area_2 = - area_2;
    }
    return area_2;
}

fn intersect_triangle_0( ray_8 : LevelRay_0,  p0_2 : vec3<f32>,  p1_2 : vec3<f32>,  p2_2 : vec3<f32>) -> vec3<f32>
{
    var a_13 : vec3<f32> = seen_corner_0(ray_8, p0_2);
    var b_12 : vec3<f32> = seen_corner_0(ray_8, p1_2);
    var c_11 : vec3<f32> = seen_corner_0(ray_8, p2_2);
    var _S235 : vec2<f32> = b_12.xy;
    var _S236 : vec2<f32> = c_11.xy;
    var _S237 : f32 = edge_side_0(_S235, _S236);
    var _S238 : vec2<f32> = a_13.xy;
    var _S239 : f32 = edge_side_0(_S236, _S238);
    var _S240 : f32 = edge_side_0(_S238, _S235);
    var w_0 : vec3<f32> = vec3<f32>(_S237, _S239, _S240);
    var inside_0 : bool;
    if(((min(_S237, min(_S239, _S240))) > 0.0f))
    {
        inside_0 = true;
    }
    else
    {
        inside_0 = ((max(_S237, max(_S239, _S240))) < 0.0f);
    }
    if(!inside_0)
    {
        return vec3<f32>(-1.0f, 0.0f, 0.0f);
    }
    var inv_2 : f32 = 1.0f / (_S237 + _S239 + _S240);
    return vec3<f32>(dot(w_0, vec3<f32>(a_13.z, b_12.z, c_11.z)) * inv_2, vec2<f32>(_S239, _S240) * vec2<f32>(inv_2));
}

fn trace_closer_0( t_10 : f32,  instance_7 : u32,  triangle_7 : u32,  best_0 : TraceHit_0) -> bool
{
    var earlier_0 : bool;
    if((instance_7 < (best_0.instance_3)))
    {
        earlier_0 = true;
    }
    else
    {
        if(instance_7 == (best_0.instance_3))
        {
            earlier_0 = (triangle_7 < (best_0.triangle_3));
        }
        else
        {
            earlier_0 = false;
        }
    }
    if((t_10 < (best_0.t_2)))
    {
        earlier_0 = true;
    }
    else
    {
        if(t_10 == (best_0.t_2))
        {
        }
        else
        {
            earlier_0 = false;
        }
    }
    return earlier_0;
}

fn TracerBvh_lets_through_0( candidate_0 : BvhCandidate_0,  ray_9 : TraceRay_0) -> bool
{
    return alpha_lets_through_0(candidate_0, ray_9.blends_2);
}

fn walk_bvh_0( ray_10 : TraceRay_0,  any_hit_0 : bool) -> TraceHit_0
{
    var blas_floor_0 : u32;
    var level_2 : LevelRay_0;
    var best_1 : TraceHit_0 = trace_miss_0(ray_10.tmax_1);
    var _S241 : u32 = TracerBvh_top_root_0();
    if(_S241 == u32(4294967295))
    {
        return best_1;
    }
    var world_0 : LevelRay_0 = level_ray_0(ray_10.origin_1, ray_10.direction_8);
    var stack_0 : array<u32, i32(96)>;
    var _S242 : BvhNode_0 = TracerBvh_node_0(_S241, false);
    var live_0 : bool = ((box_entry_0(_S242, world_0.origin_2, world_0.inv_0, ray_10.tmin_1, best_1.t_2)) < 3.00000000549775576e+38f);
    var node_2 : BvhNode_0 = _S242;
    var blas_floor_1 : u32 = u32(4294967295);
    var level_3 : LevelRay_0 = world_0;
    var instance_8 : u32 = u32(0);
    var sp_0 : u32 = u32(0);
    loop
    {
        if(live_0)
        {
        }
        else
        {
            break;
        }
        var _S243 : BvhNode_0 = node_2;
        var _S244 : bool;
        var node_3 : BvhNode_0;
        var blas_floor_2 : u32;
        var blas_floor_3 : u32;
        var level_4 : LevelRay_0;
        if((node_2.count_2) == u32(0))
        {
            var _S245 : BvhNode_0 = node_2;
            var _S246 : bool = blas_floor_1 != u32(4294967295);
            var _S247 : BvhNode_0 = TracerBvh_node_0(node_2.first_3, _S246);
            var _S248 : u32 = node_2.first_3 + u32(1);
            var _S249 : BvhNode_0 = TracerBvh_node_0(_S248, _S246);
            var ta_0 : f32 = box_entry_0(_S247, level_3.origin_2, level_3.inv_0, ray_10.tmin_1, best_1.t_2);
            var tb_0 : f32 = box_entry_0(_S249, level_3.origin_2, level_3.inv_0, ray_10.tmin_1, best_1.t_2);
            var flip_0 : bool = (tb_0 < ta_0);
            var t_near_0 : f32;
            if(flip_0)
            {
                t_near_0 = tb_0;
            }
            else
            {
                t_near_0 = ta_0;
            }
            var t_far_0 : f32;
            if(flip_0)
            {
                t_far_0 = ta_0;
            }
            else
            {
                t_far_0 = tb_0;
            }
            if((t_near_0 < 3.00000000549775576e+38f))
            {
                if((t_far_0 < 3.00000000549775576e+38f))
                {
                    _S244 = (sp_0 < u32(96));
                }
                else
                {
                    _S244 = false;
                }
                if(_S244)
                {
                    var _S250 : u32 = sp_0;
                    if(flip_0)
                    {
                        blas_floor_2 = _S245.first_3;
                    }
                    else
                    {
                        blas_floor_2 = _S248;
                    }
                    stack_0[_S250] = blas_floor_2;
                    sp_0 = sp_0 + u32(1);
                }
                if(flip_0)
                {
                    node_2 = _S249;
                }
                else
                {
                    node_2 = _S247;
                }
                continue;
            }
            blas_floor_2 = blas_floor_1;
            level_4 = level_3;
            node_3 = node_2;
        }
        else
        {
            if(blas_floor_1 == u32(4294967295))
            {
                var _S251 : BvhNode_0 = node_2;
                var _S252 : BvhEntry_0 = TracerBvh_enter_0(node_2.first_3, ray_10);
                var level_5 : LevelRay_0 = level_ray_0(_S252.origin_5, _S252.direction_13);
                var _S253 : BvhNode_0 = TracerBvh_node_0(_S252.root_0, true);
                if(((box_entry_0(_S253, level_5.origin_2, level_5.inv_0, ray_10.tmin_1, best_1.t_2)) < 3.00000000549775576e+38f))
                {
                    node_2 = _S253;
                    blas_floor_1 = sp_0;
                    level_3 = level_5;
                    instance_8 = _S251.first_3;
                    continue;
                }
                blas_floor_2 = sp_0;
                level_4 = level_5;
                node_3 = _S253;
                blas_floor_3 = _S251.first_3;
            }
            else
            {
                blas_floor_2 = u32(0);
                loop
                {
                    if((blas_floor_2 < (_S243.count_2)))
                    {
                    }
                    else
                    {
                        break;
                    }
                    var triangle_8 : u32 = node_2.first_3 + blas_floor_2;
                    var _S254 : BvhCorners_0 = TracerBvh_corners_0(triangle_8);
                    var hit_4 : vec3<f32> = intersect_triangle_0(level_3, _S254.p0_1, _S254.p1_1, _S254.p2_1);
                    var _S255 : f32 = hit_4.x;
                    if((_S255 < (ray_10.tmin_1)))
                    {
                        _S244 = true;
                    }
                    else
                    {
                        _S244 = !trace_closer_0(_S255, instance_8, triangle_8, best_1);
                    }
                    if(_S244)
                    {
                        blas_floor_2 = blas_floor_2 + u32(1);
                        continue;
                    }
                    if(_S254.masked_0)
                    {
                        if(TracerBvh_lets_through_0(BvhCandidate_x24init_0(instance_8, triangle_8, hit_4.yz, ((dot(cross(_S254.p1_1 - _S254.p0_1, _S254.p2_1 - _S254.p0_1), level_3.direction_11)) < 0.0f)), ray_10))
                        {
                            blas_floor_2 = blas_floor_2 + u32(1);
                            continue;
                        }
                    }
                    best_1.t_2 = _S255;
                    best_1.instance_3 = instance_8;
                    best_1.triangle_3 = triangle_8;
                    best_1.barycentrics_1 = hit_4.yz;
                    if(any_hit_0)
                    {
                        return best_1;
                    }
                    blas_floor_2 = blas_floor_2 + u32(1);
                }
                blas_floor_2 = blas_floor_1;
                level_4 = level_3;
                node_3 = node_2;
                blas_floor_3 = instance_8;
            }
            instance_8 = blas_floor_3;
        }
        blas_floor_3 = blas_floor_2;
        var level_6 : LevelRay_0 = level_4;
        var node_4 : BvhNode_0 = node_3;
        var sp_1 : u32 = sp_0;
        loop
        {
            if(sp_1 == blas_floor_3)
            {
                blas_floor_0 = u32(4294967295);
                level_2 = world_0;
            }
            else
            {
                blas_floor_0 = blas_floor_3;
                level_2 = level_6;
            }
            if(sp_1 == u32(0))
            {
                live_0 = false;
                node_2 = node_4;
                sp_0 = sp_1;
                break;
            }
            var sp_2 : u32 = sp_1 - u32(1);
            var _S256 : BvhNode_0 = TracerBvh_node_0(stack_0[sp_2], blas_floor_0 != u32(4294967295));
            if(((box_entry_0(_S256, level_2.origin_2, level_2.inv_0, ray_10.tmin_1, best_1.t_2)) < 3.00000000549775576e+38f))
            {
                live_0 = true;
                node_2 = _S256;
                sp_0 = sp_2;
                break;
            }
            blas_floor_3 = blas_floor_0;
            level_6 = level_2;
            node_4 = _S256;
            sp_1 = sp_2;
        }
        blas_floor_1 = blas_floor_0;
        level_3 = level_2;
    }
    return best_1;
}

fn trace_any_0( ray_11 : TraceRay_0) -> bool
{
    return (walk_bvh_0(ray_11, true).instance_3) != u32(4294967295);
}

fn shadowed_0( s_16 : TracedSurface_0,  light_5 : LightSample_0) -> vec3<f32>
{
    var _S257 : bool;
    if((any((((light_5.radiance_0) > vec3<f32>(0.0f))))))
    {
        var ray_12 : TraceRay_0;
        ray_12.origin_1 = ray_start_0(s_16, light_5.l_0);
        ray_12.tmin_1 = 0.0010000000474974513f;
        ray_12.direction_8 = light_5.l_0;
        ray_12.tmax_1 = min(light_5.distance_0, 10000.0f);
        ray_12.blends_2 = light_5.blends_0;
        _S257 = !trace_any_0(ray_12);
    }
    else
    {
        _S257 = false;
    }
    var _S258 : vec3<f32>;
    if(_S257)
    {
        _S258 = light_5.radiance_0;
    }
    else
    {
        _S258 = vec3<f32>(0.0f);
    }
    return _S258;
}

fn next_event_0( s_17 : TracedSurface_0,  takes_light_0 : bool,  bounces_0 : bool,  arrived_1 : TracedSegment_0,  energy_19 : vec2<f32>,  throughput_0 : vec3<f32>,  medium_2 : vec3<f32>,  fog_1 : PathFog_0,  rng_7 : ptr<function, PathRng_0>) -> vec3<f32>
{
    var v_27 : vec3<f32> = - arrived_1.direction_1;
    if(((traceFrame_0.furnace_0.w) > 0.5f))
    {
        return vec3<f32>(0.0f);
    }
    var o_18 : LightSample_0;
    var _S259 : vec3<f32> = vec3<f32>(0.0f);
    o_18.radiance_0 = _S259;
    o_18.l_0 = vec3<f32>(0.0f, 1.0f, 0.0f);
    o_18.distance_0 = 0.0f;
    o_18.blends_0 = u32(0);
    var lights_1 : array<LightSample_0, i32(5)>;
    lights_1[i32(0)] = o_18;
    lights_1[i32(1)] = o_18;
    lights_1[i32(2)] = o_18;
    lights_1[i32(3)] = o_18;
    lights_1[i32(4)] = fog_1.sun_1;
    if(takes_light_0)
    {
        var _S260 : vec3<f32> = drawn_sun_direction_0(&((*rng_7)));
        lights_1[i32(0)] = sun_light_sample_0(s_17, v_27, energy_19, _S260);
        var _S261 : LightSample_0 = picked_punctual_sample_0(s_17, v_27, energy_19, &((*rng_7)));
        lights_1[i32(1)] = _S261;
        if(bounces_0)
        {
            var _S262 : LightSample_0 = sky_light_sample_0(s_17, v_27, energy_19, &((*rng_7)));
            lights_1[i32(2)] = _S262;
            var _S263 : LightSample_0 = emitter_light_sample_0(s_17, arrived_1, energy_19, &((*rng_7)));
            lights_1[i32(3)] = _S263;
        }
        lights_1[i32(0)].radiance_0 = lights_1[i32(0)].radiance_0 * throughput_0;
        lights_1[i32(1)].radiance_0 = lights_1[i32(1)].radiance_0 * (throughput_0 * body_left_of_0(lights_1[i32(1)], s_17, medium_2));
        lights_1[i32(2)].radiance_0 = lights_1[i32(2)].radiance_0 * throughput_0;
        lights_1[i32(3)].radiance_0 = lights_1[i32(3)].radiance_0 * (throughput_0 * body_left_of_0(lights_1[i32(3)], s_17, medium_2));
    }
    var i_3 : u32 = u32(0);
    var lit_0 : vec3<f32> = _S259;
    loop
    {
        if((i_3 < u32(5)))
        {
        }
        else
        {
            break;
        }
        var from_0 : TracedSurface_0;
        if(i_3 == u32(4))
        {
            from_0 = fog_1.point_0;
        }
        else
        {
            from_0 = s_17;
        }
        var lit_1 : vec3<f32> = lit_0 + shadowed_0(from_0, lights_1[i_3]);
        i_3 = i_3 + u32(1);
        lit_0 = lit_1;
    }
    return lit_0;
}

fn sky_is_computed_0( mode_2 : f32) -> bool
{
    return (mode_2 > 2.5f);
}

fn over_horizon_0( dir_6 : vec3<f32>) -> f32
{
    return atan2(dir_6.y, length(dir_6.xz)) + 0.012538833543658257f;
}

fn sky_view_place_0( dir_7 : vec3<f32>,  sun_2 : vec3<f32>) -> vec2<f32>
{
    var _S264 : vec2<f32> = dir_7.xz;
    var _S265 : vec2<f32> = sun_2.xz;
    var column_0 : f32 = min(0.5f * length(_S264 / vec2<f32>(max(length(_S264), 9.99999997475242708e-07f)) - _S265 / vec2<f32>(max(length(_S265), 9.99999997475242708e-07f))), 1.0f) * 63.0f;
    var over_0 : f32 = over_horizon_0(dir_7);
    if((over_0 < 0.0f))
    {
        return vec2<f32>(column_0, 47.0f - 47.0f * sqrt(min(- over_0 / 1.5582575798034668f, 1.0f)));
    }
    return vec2<f32>(column_0, 48.0f + 47.0f * sqrt(min(over_0 / 1.5833351612091064f, 1.0f)));
}

fn TracerSkyViewTexels_texel_0( at_6 : vec2<i32>) -> vec3<f32>
{
    var _S266 : vec3<i32> = vec3<i32>(at_6, i32(0));
    return (textureLoad((tracerSkyView_0), ((_S266)).xy, ((_S266)).z)).xyz;
}

fn sky_view_radiance_0( dir_8 : vec3<f32>,  sun_3 : vec3<f32>) -> vec3<f32>
{
    var place_2 : vec2<f32> = sky_view_place_0(dir_8, sun_3);
    var last_row_0 : i32;
    if(((place_2.y) < 48.0f))
    {
        last_row_0 = i32(46);
    }
    else
    {
        last_row_0 = i32(94);
    }
    var _S267 : vec2<i32> = min(vec2<i32>(place_2), vec2<i32>(i32(62), last_row_0));
    var blend_0 : vec2<f32> = place_2 - vec2<f32>(_S267);
    var _S268 : vec3<f32> = vec3<f32>(blend_0.x);
    return mix(mix(TracerSkyViewTexels_texel_0(_S267), TracerSkyViewTexels_texel_0(_S267 + vec2<i32>(i32(1), i32(0))), _S268), mix(TracerSkyViewTexels_texel_0(_S267 + vec2<i32>(i32(0), i32(1))), TracerSkyViewTexels_texel_0(_S267 + vec2<i32>(i32(1), i32(1))), _S268), vec3<f32>(blend_0.y));
}

fn sky_view_sun_0( dir_9 : vec3<f32>,  sun_4 : vec3<f32>,  light_6 : vec3<f32>,  tan_radius_1 : f32) -> vec3<f32>
{
    var along_5 : f32 = dot(dir_9, sun_4);
    var _S269 : bool;
    if((tan_radius_1 <= 0.0f))
    {
        _S269 = true;
    }
    else
    {
        _S269 = (along_5 <= 0.0f);
    }
    if(_S269)
    {
        _S269 = true;
    }
    else
    {
        _S269 = ((over_horizon_0(dir_9)) < 0.0f);
    }
    if(_S269)
    {
        return vec3<f32>(0.0f);
    }
    return light_6 * vec3<f32>((10.0f * (1.0f - smoothstep(0.89999997615814209f, 1.1000000238418579f, length(cross(dir_9, sun_4)) / (along_5 * tan_radius_1)))));
}

fn computed_sky_0( dir_10 : vec3<f32>,  sun_5 : vec3<f32>,  light_7 : vec3<f32>,  tan_radius_2 : f32) -> vec3<f32>
{
    return sky_view_radiance_0(dir_10, sun_5) + sky_view_sun_0(dir_10, sun_5, light_7, tan_radius_2);
}

fn hdr_safe_0( radiance_8 : vec3<f32>) -> vec3<f32>
{
    var _S270 : vec3<f32> = vec3<f32>(0.0f);
    return clamp(select(radiance_8, _S270, ((((bitcast<vec3<u32>>((radiance_8))) & (vec3<u32>(u32(2147483647))))) > vec3<u32>(u32(2139095040)))), _S270, vec3<f32>(65000.0f));
}

fn aces_tonemap_inverse_0( display_0 : vec3<f32>) -> vec3<f32>
{
    var y_0 : vec3<f32> = clamp(display_0, vec3<f32>(0.0f), vec3<f32>(1.0f));
    var qa_0 : vec3<f32> = vec3<f32>(2.5099999904632568f) - vec3<f32>(2.4300000667572021f) * y_0;
    var qb_0 : vec3<f32> = vec3<f32>(0.029999999329447746f) - vec3<f32>(0.5899999737739563f) * y_0;
    return (- qb_0 + sqrt(qb_0 * qb_0 + vec3<f32>(4.0f) * qa_0 * vec3<f32>(0.14000000059604645f) * y_0)) / (vec3<f32>(2.0f) * qa_0);
}

fn sun_disk_0( dir_11 : vec3<f32>,  lightDir_0 : vec3<f32>,  intensity_0 : f32) -> vec3<f32>
{
    var _S271 : f32 = max(dot(dir_11, normalize(lightDir_0)), 0.0f);
    return vec3<f32>(1.0f, 0.94999998807907104f, 0.85000002384185791f) * vec3<f32>((pow(_S271, 1200.0f) * 24.0f + pow(_S271, 48.0f) * 0.5f)) * vec3<f32>((intensity_0 * 0.40000000596046448f));
}

fn drawn_sky_0( mode_3 : f32,  image_0 : vec3<f32>,  dir_12 : vec3<f32>,  light_dir_1 : vec3<f32>,  sun_intensity_0 : f32) -> vec3<f32>
{
    if(sky_is_computed_0(mode_3))
    {
        return hdr_safe_0(image_0);
    }
    if((mode_3 > 1.5f))
    {
        return aces_tonemap_inverse_0(vec3<f32>(0.0f, 0.0f, 0.5f));
    }
    if((mode_3 > 0.5f))
    {
        return aces_tonemap_inverse_0(image_0);
    }
    return hdr_safe_0(sky_gradient_0(dir_12) + sun_disk_0(dir_12, light_dir_1, sun_intensity_0));
}

fn path_miss_0( origin_6 : vec3<f32>,  dir_13 : vec3<f32>,  bounce_2 : u32,  pdf_7 : f32) -> vec3<f32>
{
    var sky_3 : vec3<f32>;
    if(((traceFrame_0.furnace_0.w) > 0.5f))
    {
        sky_3 = vec3<f32>(traceFrame_0.furnace_0.x);
    }
    else
    {
        if(bounce_2 == u32(0))
        {
            var mode_4 : f32 = f32(traceFrame_0.lights_0.w);
            var sun_6 : vec3<f32> = traceFrame_0.light_dir_0.xyz;
            if(sky_is_computed_0(mode_4))
            {
                sky_3 = computed_sky_0(dir_13, sun_6, traceFrame_0.light_radiance_0.xyz, traceFrame_0.sky_turn_0.y);
            }
            else
            {
                sky_3 = (textureSampleLevel((tracerSkybox_0), (tracerIblSampler_0), (turn_about_up_0(dir_13, traceFrame_0.sky_turn_0.x)), (0.0f))).xyz;
            }
            var _S272 : vec3<f32> = drawn_sky_0(mode_4, sky_3, dir_13, sun_6, traceFrame_0.light_dir_0.w);
            sky_3 = _S272;
        }
        else
        {
            var baked_1 : vec3<f32> = (textureSampleLevel((tracerPrefiltered_0), (tracerIblSampler_0), (turn_about_up_0(dir_13, traceFrame_0.sky_turn_0.x)), (0.0f))).xyz + traceFrame_0.sky_ground_0.xyz * vec3<f32>(share_below_horizon_0(dir_13.y, 0.0f));
            if((traceFrame_0.lights_0.y) != u32(0))
            {
                sky_3 = baked_1;
            }
            else
            {
                sky_3 = sky_gradient_0(dir_13);
            }
            if(((traceFrame_0.cloud_shadow_gate_0.x) >= 0.5f))
            {
                var _S273 : CloudParams_std140_0 = traceFrame_0.cloud_params_0;
                var _S274 : Clouds_0 = cloud_unpack_0(&(_S273));
                sky_3 = sky_3 * vec3<f32>(cloud_sky_transmittance_0(_S274, traceFrame_0.light_dir_0.xyz, origin_6, dir_13));
            }
            var _S275 : vec3<f32> = sky_3 * vec3<f32>(traceFrame_0.light_radiance_0.w);
            var _S276 : f32 = sky_table_pdf_0(dir_13);
            sky_3 = _S275 * vec3<f32>(power_heuristic_0(pdf_7, _S276));
        }
    }
    return sky_3;
}

fn SurfaceLayers_x24init_0( coat_1 : f32,  coat_roughness_1 : f32,  coat_normal_1 : vec3<f32>,  coat_energy_1 : vec2<f32>,  sheen_3 : vec3<f32>,  sheen_roughness_1 : f32,  sheen_seen_1 : f32,  anisotropy_1 : f32,  stretch_3 : vec3<f32>,  stretch_alpha_1 : vec2<f32>,  transmission_1 : f32,  through_alpha_1 : f32,  thickness_1 : f32,  bend_1 : f32,  absorption_4 : vec3<f32>,  through_2 : vec3<f32>,  film_3 : f32,  film_ior_1 : f32,  film_thickness_1 : f32,  film_seen_1 : vec4<f32>) -> SurfaceLayers_0
{
    var _S277 : SurfaceLayers_0;
    _S277.coat_0 = coat_1;
    _S277.coat_roughness_0 = coat_roughness_1;
    _S277.coat_normal_0 = coat_normal_1;
    _S277.coat_energy_0 = coat_energy_1;
    _S277.sheen_0 = sheen_3;
    _S277.sheen_roughness_0 = sheen_roughness_1;
    _S277.sheen_seen_0 = sheen_seen_1;
    _S277.anisotropy_0 = anisotropy_1;
    _S277.stretch_0 = stretch_3;
    _S277.stretch_alpha_0 = stretch_alpha_1;
    _S277.transmission_0 = transmission_1;
    _S277.through_alpha_0 = through_alpha_1;
    _S277.thickness_0 = thickness_1;
    _S277.bend_0 = bend_1;
    _S277.absorption_0 = absorption_4;
    _S277.through_0 = through_2;
    _S277.film_0 = film_3;
    _S277.film_ior_0 = film_ior_1;
    _S277.film_thickness_0 = film_thickness_1;
    _S277.film_seen_0 = film_seen_1;
    return _S277;
}

fn TracedSurface_x24init_0( position_10 : vec3<f32>,  face_normal_3 : vec3<f32>,  normal_12 : vec3<f32>,  albedo_15 : vec3<f32>,  emissive_3 : vec3<f32>,  metallic_15 : f32,  dielectric_3 : vec4<f32>,  roughness_24 : f32,  occlusion_2 : f32,  coverage_1 : f32,  unlit_1 : bool,  layers_30 : SurfaceLayers_0,  emitter_density_1 : f32) -> TracedSurface_0
{
    var _S278 : TracedSurface_0;
    _S278.position_1 = position_10;
    _S278.face_normal_0 = face_normal_3;
    _S278.normal_1 = normal_12;
    _S278.albedo_0 = albedo_15;
    _S278.emissive_0 = emissive_3;
    _S278.metallic_0 = metallic_15;
    _S278.dielectric_0 = dielectric_3;
    _S278.roughness_0 = roughness_24;
    _S278.occlusion_0 = occlusion_2;
    _S278.coverage_0 = coverage_1;
    _S278.unlit_0 = unlit_1;
    _S278.layers_0 = layers_30;
    _S278.emitter_density_0 = emitter_density_1;
    return _S278;
}

fn no_path_fog_0() -> PathFog_0
{
    var o_19 : PathFog_0;
    o_19.left_0 = vec3<f32>(1.0f);
    var _S279 : vec3<f32> = vec3<f32>(0.0f);
    o_19.sky_2 = _S279;
    var _S280 : vec4<f32> = vec4<f32>(0.0f);
    var _S281 : vec2<f32> = vec2<f32>(0.0f);
    o_19.point_0 = TracedSurface_x24init_0(_S279, _S279, _S279, _S279, _S279, 0.0f, _S280, 0.0f, 0.0f, 0.0f, false, SurfaceLayers_x24init_0(0.0f, 0.0f, _S279, _S281, _S279, 0.0f, 0.0f, 0.0f, _S279, _S281, 0.0f, 0.0f, 0.0f, 0.0f, _S279, _S279, 0.0f, 0.0f, 0.0f, _S280), 0.0f);
    var o_20 : LightSample_0;
    o_20.radiance_0 = _S279;
    o_20.l_0 = vec3<f32>(0.0f, 1.0f, 0.0f);
    o_20.distance_0 = 0.0f;
    o_20.blends_0 = u32(0);
    o_19.sun_1 = o_20;
    return o_19;
}

struct Fog_0
{
     density_2 : f32,
     eye_height_0 : f32,
     inverse_height_0 : f32,
     reach_0 : f32,
     sky_4 : vec3<f32>,
     anisotropy_2 : f32,
     eye_1 : vec3<f32>,
     shade_0 : f32,
     axis_3 : vec3<f32>,
     corner_1 : vec3<f32>,
     across_7 : vec4<f32>,
     down_2 : vec4<f32>,
     to_sun_1 : vec3<f32>,
     sun_7 : vec3<f32>,
     far_takes_1 : vec3<f32>,
     far_molecules_1 : vec3<f32>,
     far_haze_1 : vec3<f32>,
     far_glow_1 : vec3<f32>,
};

fn fog_unpack_0() -> Fog_0
{
    var fog_2 : Fog_0;
    fog_2.density_2 = traceFrame_0.fog_0.air_0.x;
    fog_2.eye_height_0 = traceFrame_0.fog_0.air_0.y;
    fog_2.inverse_height_0 = traceFrame_0.fog_0.air_0.z;
    fog_2.reach_0 = traceFrame_0.fog_0.air_0.w;
    fog_2.sky_4 = traceFrame_0.fog_0.sky_0.xyz;
    fog_2.anisotropy_2 = traceFrame_0.fog_0.sky_0.w;
    fog_2.eye_1 = traceFrame_0.fog_0.eye_0.xyz;
    fog_2.shade_0 = traceFrame_0.fog_0.eye_0.w;
    fog_2.axis_3 = traceFrame_0.fog_0.axis_0.xyz;
    fog_2.corner_1 = traceFrame_0.fog_0.corner_0.xyz;
    fog_2.across_7 = traceFrame_0.fog_0.across_0;
    fog_2.down_2 = traceFrame_0.fog_0.down_0;
    fog_2.to_sun_1 = traceFrame_0.fog_0.to_sun_0.xyz;
    fog_2.sun_7 = traceFrame_0.fog_0.sun_0.xyz;
    fog_2.far_takes_1 = traceFrame_0.fog_0.far_takes_0.xyz;
    fog_2.far_molecules_1 = traceFrame_0.fog_0.far_molecules_0.xyz;
    fog_2.far_haze_1 = traceFrame_0.fog_0.far_haze_0.xyz;
    fog_2.far_glow_1 = traceFrame_0.fog_0.far_glow_0.xyz;
    return fog_2;
}

fn TracerScene_fog_0() -> Fog_0
{
    return fog_unpack_0();
}

fn fog_sky_distance_0( fog_3 : Fog_0) -> f32
{
    return 1.0e+06f / fog_3.inverse_height_0;
}

fn far_air_left_0( fog_4 : Fog_0,  distance_3 : f32) -> vec3<f32>
{
    return exp(- fog_4.far_takes_1 * vec3<f32>(distance_3));
}

fn far_air_light_0( fog_5 : Fog_0,  dir_14 : vec3<f32>) -> vec3<f32>
{
    var cosine_1 : f32 = dot(dir_14, fog_5.to_sun_1);
    var spread_1 : f32 = 1.6400001049041748f - 1.6000000238418579f * cosine_1;
    return (fog_5.far_molecules_1 + fog_5.far_haze_1 * vec3<f32>((0.71999990940093994f / (2.6400001049041748f * spread_1 * sqrt(spread_1))))) * vec3<f32>((0.059683103114366531f * (1.0f + cosine_1 * cosine_1))) + fog_5.far_glow_1;
}

fn fog_air_0( height_1 : f32) -> f32
{
    return exp(- max(height_1, 0.0f));
}

fn fog_air_below_0( height_2 : f32) -> f32
{
    return min(height_2, 0.0f) - fog_air_0(height_2);
}

fn fog_optical_depth_0( fog_6 : Fog_0,  rise_0 : f32,  distance_4 : f32) -> f32
{
    var climb_0 : f32 = rise_0 * distance_4 * fog_6.inverse_height_0;
    var mean_0 : f32;
    if(((abs(climb_0)) < 0.0099999997764825821f))
    {
        mean_0 = fog_air_0(fog_6.eye_height_0 + 0.5f * climb_0);
    }
    else
    {
        mean_0 = (fog_air_below_0(fog_6.eye_height_0 + climb_0) - fog_air_below_0(fog_6.eye_height_0)) / climb_0;
    }
    return fog_6.density_2 * distance_4 * mean_0;
}

fn fog_distance_0( fog_7 : Fog_0,  rise_1 : f32,  depth_0 : f32) -> f32
{
    var rise_in_heights_0 : f32 = rise_1 * fog_7.inverse_height_0;
    var climb_1 : f32 = depth_0 / max(fog_7.density_2 * fog_air_0(fog_7.eye_height_0), 1.00000000317107685e-30f) * rise_in_heights_0;
    if(((abs(climb_1)) < 0.0099999997764825821f))
    {
        return depth_0 / max(fog_7.density_2 * fog_air_0(fog_7.eye_height_0 + 0.5f * climb_1), 1.00000000317107685e-30f);
    }
    var below_1 : f32 = fog_air_below_0(fog_7.eye_height_0) + depth_0 * rise_in_heights_0 / fog_7.density_2;
    var height_3 : f32;
    if((below_1 < -1.0f))
    {
        height_3 = below_1 + 1.0f;
    }
    else
    {
        height_3 = - log(max(- below_1, 1.00000000317107685e-30f));
    }
    return (height_3 - fog_7.eye_height_0) / rise_in_heights_0;
}

fn fog_drawn_distance_0( fog_8 : Fog_0,  rise_2 : f32,  distance_5 : f32,  u_6 : f32) -> f32
{
    return clamp(fog_distance_0(fog_8, rise_2, - log(max(1.0f - u_6 * (1.0f - exp(- fog_optical_depth_0(fog_8, rise_2, distance_5))), 1.00000001168609742e-07f))), 0.0f, distance_5);
}

fn phase_HG_0( cosTheta_0 : f32,  g_1 : f32) -> f32
{
    var _S282 : f32 = g_1 * g_1;
    var denom_1 : f32 = 1.0f + _S282 - 2.0f * g_1 * cosTheta_0;
    return 0.07957746833562851f * ((1.0f - _S282) / (denom_1 * sqrt(denom_1)));
}

fn fog_glow_0( fog_9 : Fog_0,  dir_15 : vec3<f32>) -> vec3<f32>
{
    return fog_9.sun_7 * vec3<f32>(phase_HG_0(dot(dir_15, fog_9.to_sun_1), fog_9.anisotropy_2));
}

fn path_fog_0( dir_16 : vec3<f32>,  hit_5 : bool,  position_11 : vec3<f32>,  rng_8 : ptr<function, PathRng_0>) -> PathFog_0
{
    var o_21 : PathFog_0 = no_path_fog_0();
    var _S283 : Fog_0 = TracerScene_fog_0();
    if(((traceFrame_0.furnace_0.w) > 0.5f))
    {
        return o_21;
    }
    var distance_6 : f32;
    if(hit_5)
    {
        distance_6 = dot(position_11 - _S283.eye_1, dir_16);
    }
    else
    {
        distance_6 = fog_sky_distance_0(_S283);
    }
    var _S284 : bool;
    if(hit_5)
    {
        _S284 = ((_S283.far_takes_1.x) > 0.0f);
    }
    else
    {
        _S284 = false;
    }
    if(_S284)
    {
        var _S285 : vec3<f32> = far_air_left_0(_S283, distance_6);
        o_21.left_0 = _S285;
        o_21.sky_2 = far_air_light_0(_S283, dir_16) * (vec3<f32>(1.0f) - _S285);
    }
    if(((_S283.density_2) <= 0.0f))
    {
        return o_21;
    }
    var _S286 : f32 = dir_16.y;
    var left_1 : f32 = exp(- fog_optical_depth_0(_S283, _S286, distance_6));
    var _S287 : vec3<f32> = vec3<f32>(left_1);
    o_21.left_0 = o_21.left_0 * _S287;
    var _S288 : f32 = 1.0f - left_1;
    o_21.sky_2 = o_21.sky_2 * _S287 + _S283.sky_4 * vec3<f32>(_S288);
    var _S289 : f32 = rng_next_0(&((*rng_8)));
    var _S290 : vec3<f32> = _S283.eye_1 + dir_16 * vec3<f32>(fog_drawn_distance_0(_S283, _S286, distance_6, _S289));
    o_21.point_0.position_1 = _S290;
    var _S291 : vec3<f32> = drawn_sun_direction_0(&((*rng_8)));
    o_21.sun_1.l_0 = _S291;
    o_21.sun_1.distance_0 = 10000.0f;
    var _S292 : vec3<f32> = fog_glow_0(_S283, dir_16);
    loop
    {
        if(((traceFrame_0.cloud_shadow_gate_0.x) < 0.5f))
        {
            distance_6 = 1.0f;
            break;
        }
        var _S293 : CloudParams_std140_0 = traceFrame_0.cloud_params_0;
        var _S294 : Clouds_0 = cloud_unpack_0(&(_S293));
        distance_6 = cloud_sun_transmittance_0(_S294, traceFrame_0.light_dir_0.xyz, _S290);
        break;
    }
    o_21.sun_1.radiance_0 = _S292 * vec3<f32>((_S288 * distance_6));
    return o_21;
}

fn furnace_surface_0( s_18 : TracedSurface_0) -> TracedSurface_0
{
    var _S295 : TracedSurface_0 = s_18;
    var _S296 : vec2<f32> = traceFrame_0.furnace_0.yz;
    _S295.albedo_0 = vec3<f32>(1.0f);
    _S295.emissive_0 = vec3<f32>(0.0f);
    _S295.unlit_0 = false;
    _S295.layers_0 = no_layers_0();
    _S295.metallic_0 = _S296.x;
    _S295.roughness_0 = clamp(_S296.y, 0.045000001788139343f, 1.0f);
    return _S295;
}

struct SkyLight_0
{
     irradiance_0 : vec3<f32>,
     reflection_0 : vec3<f32>,
     energy_20 : vec2<f32>,
};

struct SkySeen_0
{
     diffuse_0 : vec3<f32>,
     mirror_1 : vec3<f32>,
};

fn TracerAmbientMaps_energy_0( nDotV_0 : f32,  roughness_25 : f32) -> vec2<f32>
{
    return (textureSampleLevel((tracerBrdfLut_0), (tracerIblSampler_0), (vec2<f32>(nDotV_0, roughness_25)), (0.0f))).xy;
}

fn TracerAmbientMaps_irradiance_0( n_22 : vec3<f32>) -> vec3<f32>
{
    return (textureSampleLevel((tracerIrradiance_0), (tracerIblSampler_0), (n_22), (0.0f))).xyz;
}

fn TracerAmbientMaps_reflection_0( r_1 : vec3<f32>,  roughness_26 : f32) -> vec3<f32>
{
    return (textureSampleLevel((tracerPrefiltered_0), (tracerIblSampler_0), (r_1), (roughness_26 * f32(traceFrame_0.lights_0.z)))).xyz;
}

fn hemisphere_irradiance_0( n_23 : vec3<f32>) -> vec3<f32>
{
    var _S297 : f32 = n_23.y;
    return mix(vec3<f32>(0.18000000715255737f, 0.15999999642372131f, 0.15000000596046448f) * vec3<f32>(0.69999998807907104f), mix(vec3<f32>(0.55000001192092896f, 0.62000000476837158f, 0.72000002861022949f), vec3<f32>(0.090000003576278687f, 0.15999999642372131f, 0.34999999403953552f), vec3<f32>(pow(clamp(_S297, 0.0f, 1.0f), 0.69999998807907104f))), vec3<f32>(clamp(_S297 * 0.5f + 0.5f, 0.0f, 1.0f)));
}

fn sky_light_0( baked_2 : bool,  sky_yaw_0 : f32,  ground_0 : vec3<f32>,  n_24 : vec3<f32>,  r_2 : vec3<f32>,  n_dot_v_6 : f32,  roughness_27 : f32,  surfaceEnergy_0 : vec2<f32>,  seen_1 : SkySeen_0) -> SkyLight_0
{
    var down_3 : f32 = share_below_horizon_0(n_24.y, 1.0f);
    var aside_3 : f32 = share_below_horizon_0(r_2.y, roughness_27);
    var lit_2 : vec3<f32>;
    var irradiance_1 : vec3<f32>;
    var reflection_1 : vec3<f32>;
    var energy_21 : vec2<f32>;
    if(baked_2)
    {
        var _S298 : vec2<f32> = TracerAmbientMaps_energy_0(max(n_dot_v_6, 0.0f), roughness_27);
        var _S299 : vec3<f32> = TracerAmbientMaps_irradiance_0(turn_about_up_0(n_24, sky_yaw_0));
        var _S300 : vec3<f32> = TracerAmbientMaps_reflection_0(turn_about_up_0(r_2, sky_yaw_0), roughness_27);
        if((all(((ground_0 <= vec3<f32>(0.0f))))))
        {
            var irradiance_2 : vec3<f32> = _S299 * vec3<f32>(mix(seen_1.diffuse_0.x, seen_1.diffuse_0.y, down_3));
            var reflection_2 : vec3<f32> = _S300 * vec3<f32>(mix(seen_1.mirror_1.x, seen_1.mirror_1.y, aside_3));
            if(((max(seen_1.diffuse_0.z, seen_1.mirror_1.z)) > 0.0f))
            {
                lit_2 = TracerAmbientMaps_irradiance_0(vec3<f32>(0.0f, -1.0f, 0.0f));
            }
            else
            {
                lit_2 = ground_0;
            }
            irradiance_1 = irradiance_2;
            reflection_1 = reflection_2;
        }
        else
        {
            var _S301 : vec3<f32> = _S299 * vec3<f32>(seen_1.diffuse_0.x) + ground_0 * vec3<f32>((down_3 * seen_1.diffuse_0.y));
            var _S302 : vec3<f32> = _S300 * vec3<f32>(seen_1.mirror_1.x) + ground_0 * vec3<f32>((aside_3 * seen_1.mirror_1.y));
            lit_2 = ground_0;
            irradiance_1 = _S301;
            reflection_1 = _S302;
        }
        energy_21 = _S298;
    }
    else
    {
        var irradiance_3 : vec3<f32> = hemisphere_irradiance_0(n_24) * vec3<f32>(mix(seen_1.diffuse_0.x, seen_1.diffuse_0.y, down_3));
        var _S303 : vec3<f32> = mix(sky_gradient_0(r_2) * vec3<f32>(mix(seen_1.mirror_1.x, seen_1.mirror_1.y, aside_3)), irradiance_3, vec3<f32>((roughness_27 * roughness_27)));
        lit_2 = hemisphere_irradiance_0(vec3<f32>(0.0f, -1.0f, 0.0f));
        energy_21 = surfaceEnergy_0;
        irradiance_1 = irradiance_3;
        reflection_1 = _S303;
    }
    var light_8 : SkyLight_0;
    light_8.irradiance_0 = irradiance_1 + lit_2 * vec3<f32>(seen_1.diffuse_0.z);
    light_8.reflection_0 = reflection_1 + lit_2 * vec3<f32>(seen_1.mirror_1.z);
    light_8.energy_20 = energy_21;
    return light_8;
}

fn ambient_split_sum_0( irradiance_4 : vec3<f32>,  reflection_3 : vec3<f32>,  albedo_16 : vec3<f32>,  metallic_16 : f32,  reflectance_17 : vec4<f32>,  energy_22 : vec2<f32>) -> vec3<f32>
{
    var specularAlbedo_0 : vec3<f32> = specular_albedo_0(energy_22, reflectance_17);
    return saturate(vec3<f32>(1.0f) - specularAlbedo_0) * vec3<f32>((1.0f - metallic_16)) * albedo_16 * irradiance_4 + reflection_3 * specularAlbedo_0;
}

fn sky_ambient_0( baked_3 : bool,  sky_yaw_1 : f32,  ground_1 : vec3<f32>,  n_25 : vec3<f32>,  v_28 : vec3<f32>,  albedo_17 : vec3<f32>,  metallic_17 : f32,  roughness_28 : f32,  reflectance_18 : vec4<f32>,  surfaceEnergy_1 : vec2<f32>,  seen_2 : SkySeen_0) -> vec3<f32>
{
    var _S304 : SkyLight_0 = sky_light_0(baked_3, sky_yaw_1, ground_1, n_25, reflect(- v_28, n_25), dot(n_25, v_28), roughness_28, surfaceEnergy_1, seen_2);
    return ambient_split_sum_0(_S304.irradiance_0, _S304.reflection_0, albedo_17, metallic_17, reflectance_18, _S304.energy_20);
}

fn sky_all_seen_0() -> SkySeen_0
{
    var seen_3 : SkySeen_0;
    const _S305 : vec3<f32> = vec3<f32>(1.0f, 1.0f, 0.0f);
    seen_3.diffuse_0 = _S305;
    seen_3.mirror_1 = _S305;
    return seen_3;
}

fn TracerSkyVisibility_texel_0( place_3 : vec3<f32>) -> vec4<f32>
{
    return (textureSampleLevel((tracerSkyVisibility_0), (tracerIblSampler_0), (place_3), (0.0f)));
}

fn sky_mean_height_0( height_4 : f32) -> f32
{
    return mix(0.42441320419311523f, 0.66666668653488159f, height_4 * height_4);
}

fn sky_shares_0( sky_5 : vec4<f32>,  ground_2 : vec4<f32>,  lit_3 : vec4<f32>,  toward_0 : vec3<f32>,  high_0 : f32,  reach_1 : f32) -> vec3<f32>
{
    var half_moments_0 : vec4<f32> = vec4<f32>(1.0f, reach_1 * toward_0.x, 2.0f * (high_0 - 0.5f), reach_1 * toward_0.z);
    return saturate(vec3<f32>(dot(sky_5, half_moments_0), dot(ground_2, half_moments_0), dot(lit_3, vec4<f32>(1.0f, vec3<f32>(reach_1) * toward_0)))) * vec3<f32>(1.0f, 1.0f, 3.3333332538604736f);
}

fn sky_seen_0( grid_0 : ptr<function, SkyVisibilityGrid_std140_0>,  position_12 : vec3<f32>,  n_26 : vec3<f32>,  v_29 : vec3<f32>,  roughness_29 : f32) -> SkySeen_0
{
    var _S306 : vec4<f32> = (*grid_0).extent_cell_0;
    var cell_2 : f32 = (*grid_0).extent_cell_0.w;
    if((cell_2 <= 0.0f))
    {
        return sky_all_seen_0();
    }
    var extent_0 : vec3<f32> = _S306.xyz;
    var _S307 : f32 = extent_0.z;
    var turn_0 : mat3x3<f32> = mat3x3<f32>((*grid_0).across_1.xyz * vec3<f32>(extent_0.x), (*grid_0).up_0.xyz * vec3<f32>(extent_0.y), (*grid_0).along_0.xyz * vec3<f32>(_S307));
    var normal_13 : vec3<f32> = normalize((((n_26) * (turn_0))));
    var mirror_2 : vec3<f32> = normalize((((reflect(- v_29, n_26)) * (turn_0))));
    var at_7 : vec4<f32> = vec4<f32>(position_12, 1.0f);
    var _S308 : f32 = 0.5f * cell_2;
    var _S309 : vec3<f32> = vec3<f32>(dot((*grid_0).across_1, at_7), dot((*grid_0).up_0, at_7), dot((*grid_0).along_0, at_7)) + normal_13 * (vec3<f32>(_S308) / extent_0);
    var place_4 : vec3<f32> = _S309;
    var rim_0 : f32 = _S308 / _S307;
    place_4[i32(2)] = clamp(_S309.z, rim_0, 1.0f - rim_0);
    var _S310 : vec4<f32> = TracerSkyVisibility_texel_0(vec3<f32>(place_4.xy, place_4.z / 3.0f));
    var _S311 : vec4<f32> = TracerSkyVisibility_texel_0(vec3<f32>(place_4.xy, (place_4.z + 1.0f) / 3.0f));
    var _S312 : vec4<f32> = TracerSkyVisibility_texel_0(vec3<f32>(place_4.xy, (place_4.z + 2.0f) / 3.0f));
    var seen_4 : SkySeen_0;
    seen_4.diffuse_0 = sky_shares_0(_S310, _S311, _S312, normal_13, sky_mean_height_0(normal_13.y), 0.66666668653488159f);
    var _S313 : f32 = mirror_2.y;
    seen_4.mirror_1 = sky_shares_0(_S310, _S311, _S312, mirror_2, mix(abs(_S313), sky_mean_height_0(_S313), roughness_29), mix(1.0f, 0.66666668653488159f, roughness_29));
    return seen_4;
}

fn stretched_mirror_normal_0( n_27 : vec3<f32>,  v_30 : vec3<f32>,  stretch_4 : vec3<f32>,  roughness_30 : f32,  strength_1 : f32) -> vec3<f32>
{
    var across_8 : vec3<f32> = cross(n_27, stretch_4);
    var band_0 : vec3<f32> = v_30 - across_8 * vec3<f32>(dot(across_8, v_30));
    if(((dot(band_0, band_0)) < 9.9999997473787516e-05f))
    {
        return n_27;
    }
    var even_0 : f32 = 1.0f - strength_1 * (1.0f - roughness_30);
    var even_1 : f32 = even_0 * even_0;
    return normalize(mix(normalize(band_0), n_27, vec3<f32>((even_1 * even_1))));
}

fn surface_sky_0( baked_4 : bool,  sky_yaw_2 : f32,  ground_3 : vec3<f32>,  grid_1 : ptr<function, SkyVisibilityGrid_std140_0>,  position_13 : vec3<f32>,  n_28 : vec3<f32>,  v_31 : vec3<f32>,  roughness_31 : f32,  energy_23 : vec2<f32>,  layers_31 : SurfaceLayers_0,  bent_0 : vec3<f32>) -> SkyLight_0
{
    var _S314 : SkySeen_0 = sky_seen_0(&((*grid_1)), position_13, n_28, v_31, roughness_31);
    var seen_5 : SkySeen_0 = _S314;
    var _S315 : bool = ((layers_31.anisotropy_0) > 0.0f);
    var mirror_3 : vec3<f32>;
    if(_S315)
    {
        var mirror_4 : vec3<f32> = stretched_mirror_normal_0(n_28, v_31, layers_31.stretch_0, roughness_31, layers_31.anisotropy_0);
        var _S316 : SkySeen_0 = sky_seen_0(&((*grid_1)), position_13, mirror_4, v_31, roughness_31);
        seen_5.mirror_1 = _S316.mirror_1;
        mirror_3 = mirror_4;
    }
    else
    {
        mirror_3 = n_28;
    }
    var sky_6 : SkyLight_0 = sky_light_0(baked_4, sky_yaw_2, ground_3, bent_0, reflect(- v_31, mirror_3), dot(n_28, v_31), roughness_31, energy_23, seen_5);
    if(_S315)
    {
        sky_6.energy_20 = energy_23;
    }
    return sky_6;
}

fn layered_ambient_0( baked_5 : bool,  sky_yaw_3 : f32,  ground_4 : vec3<f32>,  grid_2 : ptr<function, SkyVisibilityGrid_std140_0>,  position_14 : vec3<f32>,  n_29 : vec3<f32>,  v_32 : vec3<f32>,  albedo_18 : vec3<f32>,  metallic_18 : f32,  roughness_32 : f32,  reflectance_19 : vec4<f32>,  energy_24 : vec2<f32>,  layers_32 : SurfaceLayers_0,  bent_1 : vec3<f32>) -> vec3<f32>
{
    var _S317 : SkyLight_0 = surface_sky_0(baked_5, sky_yaw_3, ground_4, &((*grid_2)), position_14, n_29, v_32, roughness_32, energy_24, layers_32, bent_1);
    var below_2 : vec3<f32> = ambient_split_sum_0(_S317.irradiance_0, _S317.reflection_0, albedo_18 * vec3<f32>((1.0f - layers_32.transmission_0)), metallic_18, reflectance_19, _S317.energy_20);
    var below_3 : vec3<f32>;
    if(has_sheen_0(layers_32))
    {
        below_3 = below_2 * vec3<f32>(sheen_transmission_0(layers_32)) + sheen_albedo_0(layers_32) * _S317.irradiance_0;
    }
    else
    {
        below_3 = below_2;
    }
    if(((layers_32.coat_0) <= 0.0f))
    {
        return below_3;
    }
    var _S318 : SkySeen_0 = sky_seen_0(&((*grid_2)), position_14, layers_32.coat_normal_0, v_32, layers_32.coat_roughness_0);
    return below_3 * vec3<f32>(coat_transmission_0(layers_32)) + sky_ambient_0(baked_5, sky_yaw_3, ground_4, layers_32.coat_normal_0, v_32, vec3<f32>(0.0f), 0.0f, layers_32.coat_roughness_0, vec4<f32>(0.039999999105930328f, 0.039999999105930328f, 0.039999999105930328f, 1.0f), layers_32.coat_energy_0, _S318) * vec3<f32>(layers_32.coat_0);
}

fn emitter_density_2( instance_9 : u32,  triangle_9 : u32) -> f32
{
    if((TracerScene_emitter_instances_0()) == u32(0))
    {
        return 0.0f;
    }
    var _S319 : EmitterCell_0 = TracerScene_emitter_instance_0(instance_9);
    if(((_S319.chance_0) <= 0.0f))
    {
        return 0.0f;
    }
    var _S320 : u32 = _S319.item_0 + u32(1);
    var count_3 : u32 = TracerScene_emitter_triangle_0(_S319.item_0).item_0;
    var low_1 : u32 = _S320;
    loop
    {
        if((count_3 > u32(1)))
        {
        }
        else
        {
            break;
        }
        var ahead_2 : u32 = count_3 / u32(2);
        var _S321 : u32 = low_1 + ahead_2;
        if(((TracerScene_emitter_triangle_0(_S321).item_0) <= triangle_9))
        {
            low_1 = _S321;
        }
        count_3 = count_3 - ahead_2;
    }
    var _S322 : EmitterCell_0 = TracerScene_emitter_triangle_0(low_1);
    if((_S322.item_0) != triangle_9)
    {
        return 0.0f;
    }
    return density_over_0(_S319.chance_0 * _S322.chance_0, emitter_span_0(TracerScene_emitter_corners_0(instance_9, triangle_9)));
}

struct PathDepth_0
{
     wanted_0 : bool,
     ray_13 : TracedSegment_0,
     hit_6 : bool,
     position_15 : vec3<f32>,
     albedo_19 : vec3<f32>,
     normal_14 : vec3<f32>,
};

fn russian_roulette_survives_0( bounce_3 : u32,  throughput_1 : ptr<function, vec3<f32>>,  rng_9 : ptr<function, PathRng_0>) -> bool
{
    if((bounce_3 < u32(3)))
    {
        return true;
    }
    var survival_0 : f32 = clamp(max((*throughput_1).x, max((*throughput_1).y, (*throughput_1).z)), 0.05000000074505806f, 0.94999998807907104f);
    var _S323 : f32 = rng_next_0(&((*rng_9)));
    if((_S323 > survival_0))
    {
        return false;
    }
    (*throughput_1) = (*throughput_1) / vec3<f32>(survival_0);
    return true;
}

fn trace_closest_0( ray_14 : TraceRay_0) -> TraceHit_0
{
    return walk_bvh_0(ray_14, false);
}

fn behind_blend_0( t_11 : f32) -> f32
{
    return t_11 * 1.0000100135803223f + 9.99999997475242708e-07f;
}

fn sheen_energy_0( n_dot_v_7 : f32,  roughness_33 : f32) -> f32
{
    var u_7 : f32 = 2.0f * sqrt(clamp(n_dot_v_7, 9.9999997473787516e-05f, 1.0f)) - 1.0f;
    var _S324 : vec4<f32> = vec4<f32>((2.7000000476837158f * sqrt(clamp(roughness_33, 0.070000000298023224f, 1.0f)) - 1.7000000476837158f));
    var _S325 : f32 = u_7 * u_7;
    return exp(dot(((((vec4<f32>(0.62050002813339233f, 1.2259500026702881f, 0.1979299932718277f, -0.2125999927520752f) * _S324 + vec4<f32>(-1.1440900564193726f, -2.0266199111938477f, -1.0843700170516968f, -0.11653999984264374f)) * _S324 + vec4<f32>(0.33842000365257263f, 1.5206600427627563f, 1.5649000406265259f, 0.45194000005722046f)) * _S324 + vec4<f32>(0.027739999815821648f, -1.8876199722290039f, -1.3797199726104736f, -0.24627000093460083f)) * _S324 + vec4<f32>(0.67765998840332031f, 2.0054600238800049f, 1.4270700216293335f, 0.49434998631477356f)) * _S324 + vec4<f32>(-1.1346999406814575f, -1.7041300535202026f, -0.94463998079299927f, -0.4380899965763092f), vec4<f32>(1.0f, u_7, _S325, _S325 * u_7)));
}

fn glass_toward_0( layers_33 : ptr<function, SurfaceLayers_0>,  n_30 : vec3<f32>,  v_33 : vec3<f32>)
{
    var _S326 : f32 = max(dot(n_30, v_33), 9.9999997473787516e-05f);
    var eta_0 : f32 = 1.0f / (*layers_33).bend_0;
    var _S327 : f32 = eta_0 * eta_0;
    var beyond_0 : f32 = 1.0f - _S327 + _S327 * _S326 * _S326;
    var _S328 : vec3<f32>;
    if((beyond_0 > 0.0f))
    {
        _S328 = normalize(v_33 * vec3<f32>(eta_0) + n_30 * vec3<f32>((sqrt(beyond_0) - eta_0 * _S326)));
    }
    else
    {
        _S328 = vec3<f32>(0.0f);
    }
    (*layers_33).through_0 = _S328;
    return;
}

fn stretched_alpha_0( roughness_34 : f32,  strength_2 : f32) -> vec2<f32>
{
    var _S329 : f32 = max(roughness_34, 0.045000001788139343f);
    var across_9 : f32 = _S329 * _S329;
    return vec2<f32>(mix(across_9, 1.0f, strength_2 * strength_2), across_9);
}

fn sample_ggx_visible_normal_0( v_34 : vec3<f32>,  alpha_11 : f32,  u_8 : vec2<f32>) -> vec3<f32>
{
    var vh_0 : vec3<f32> = normalize(vec3<f32>(alpha_11 * v_34.x, alpha_11 * v_34.y, v_34.z));
    var _S330 : f32 = vh_0.x;
    var _S331 : f32 = vh_0.y;
    var length_squared_0 : f32 = _S330 * _S330 + _S331 * _S331;
    var t1_2 : vec3<f32>;
    if((length_squared_0 > 0.0f))
    {
        t1_2 = vec3<f32>(- _S331, _S330, 0.0f) / vec3<f32>(sqrt(length_squared_0));
    }
    else
    {
        t1_2 = vec3<f32>(1.0f, 0.0f, 0.0f);
    }
    var r_3 : f32 = sqrt(u_8.x);
    var phi_0 : f32 = 6.2831854820251465f * u_8.y;
    var p1_3 : f32 = r_3 * cos(phi_0);
    var s_19 : f32 = 0.5f * (1.0f + vh_0.z);
    var _S332 : f32 = 1.0f - p1_3 * p1_3;
    var p2_3 : f32 = (1.0f - s_19) * sqrt(max(_S332, 0.0f)) + s_19 * (r_3 * sin(phi_0));
    var nh_0 : vec3<f32> = vec3<f32>(p1_3) * t1_2 + vec3<f32>(p2_3) * cross(vh_0, t1_2) + vec3<f32>(sqrt(max(_S332 - p2_3 * p2_3, 0.0f))) * vh_0;
    return normalize(vec3<f32>(alpha_11 * nh_0.x, alpha_11 * nh_0.y, max(nh_0.z, 9.99999997475242708e-07f)));
}

fn stretched_normal_0( v_35 : vec3<f32>,  alpha_12 : vec2<f32>,  u_9 : vec2<f32>) -> vec3<f32>
{
    var h_9 : vec3<f32> = sample_ggx_visible_normal_0(normalize(vec3<f32>(alpha_12 * v_35.xy, v_35.z)), 1.0f, u_9);
    return normalize(vec3<f32>(alpha_12 * h_9.xy, h_9.z));
}

fn stretched_energy_0( v_36 : vec3<f32>,  alpha_13 : vec2<f32>) -> vec2<f32>
{
    var view_0 : vec3<f32> = vec3<f32>(v_36.xy, max(v_36.z, 9.9999997473787516e-05f));
    var _S333 : vec2<f32> = vec2<f32>(0.0f);
    var i_4 : u32 = u32(0);
    var kept_2 : vec2<f32> = _S333;
    loop
    {
        if((i_4 < u32(32)))
        {
        }
        else
        {
            break;
        }
        var _S334 : f32 = f32(i_4);
        var h_10 : vec3<f32> = stretched_normal_0(view_0, alpha_13, vec2<f32>((_S334 + 0.5f) / 32.0f, fract(_S334 * 0.6180340051651001f + 0.90625f)));
        var v_dot_h_0 : f32 = dot(view_0, h_10);
        var l_22 : vec3<f32> = vec3<f32>((2.0f * v_dot_h_0)) * h_10 - view_0;
        if(((l_22.z) <= 0.0f))
        {
            i_4 = i_4 + u32(1);
            continue;
        }
        var grazing_0 : f32 = pow(clamp(1.0f - v_dot_h_0, 0.0f, 1.0f), 5.0f);
        kept_2 = kept_2 + vec2<f32>(stretched_masking_0(l_22, alpha_13, true)) * vec2<f32>(1.0f - grazing_0, grazing_0);
        i_4 = i_4 + u32(1);
    }
    var aside_4 : vec2<f32> = alpha_13 * view_0.xy;
    var _S335 : f32 = view_0.z;
    return kept_2 * vec2<f32>((stretched_masking_0(view_0, alpha_13, true) / (2.0f * _S335 / (_S335 + sqrt(dot(aside_4, aside_4) + _S335 * _S335)) * 32.0f)));
}

fn layers_toward_0( layers_34 : ptr<function, SurfaceLayers_0>,  n_31 : vec3<f32>,  v_37 : vec3<f32>,  roughness_35 : f32) -> vec2<f32>
{
    coat_toward_0(&((*layers_34)), n_31, v_37);
    if(has_sheen_0((*layers_34)))
    {
        (*layers_34).sheen_seen_0 = sheen_energy_0(dot(n_31, v_37), (*layers_34).sheen_roughness_0);
    }
    if((((*layers_34).transmission_0) > 0.0f))
    {
        glass_toward_0(&((*layers_34)), n_31, v_37);
    }
    if((((*layers_34).anisotropy_0) > 0.0f))
    {
        var stretch_5 : vec3<f32> = (*layers_34).stretch_0 - n_31 * vec3<f32>(dot(n_31, (*layers_34).stretch_0));
        if(((dot(stretch_5, stretch_5)) < 9.9999997473787516e-05f))
        {
            (*layers_34).anisotropy_0 = 0.0f;
        }
        else
        {
            var _S336 : vec3<f32> = normalize(stretch_5);
            (*layers_34).stretch_0 = _S336;
            var _S337 : vec2<f32> = stretched_alpha_0(roughness_35, (*layers_34).anisotropy_0);
            (*layers_34).stretch_alpha_0 = _S337;
            return stretched_energy_0(stretched_frame_0(n_31, _S336, v_37), _S337);
        }
    }
    return ggx_energy_0(dot(n_31, v_37), roughness_35);
}

fn film_colour_0( way_0 : f32,  shift_0 : vec3<f32>) -> vec3<f32>
{
    var turn_1 : f32 = 6.28318508333336467e-09f * way_0;
    var squared_1 : f32 = turn_1 * turn_1;
    var _S338 : vec3<f32> = cos(vec3<f32>(1.681e+06f, 1.7953e+06f, 2.2084e+06f) * vec3<f32>(turn_1) + shift_0) * exp(vec3<f32>(-4.327799808e+09f, -9.304599552e+09f, -6.612100096e+09f) * vec3<f32>(squared_1));
    var xyz_0 : vec3<f32> = _S338;
    xyz_0[i32(0)] = 0.84620201587677002f * _S338.x + 0.15379799902439117f * cos(2.2399e+06f * turn_1 + shift_0.x) * exp(-4.528200192e+09f * squared_1);
    return vec3<f32>(dot(vec3<f32>(2.689655065536499f, -1.2758619785308838f, -0.41379299759864807f), xyz_0), dot(vec3<f32>(-1.0221079587936401f, 1.9782869815826416f, 0.043820999562740326f), xyz_0), dot(vec3<f32>(0.061223998665809631f, -0.22449000179767609f, 1.1632659435272217f), xyz_0));
}

fn film_mirrors_0( base_5 : vec3<f32>,  ior_0 : f32,  thickness_2 : f32,  cosine_2 : f32) -> vec3<f32>
{
    var index_14 : f32 = mix(1.0f, ior_0, smoothstep(0.0f, 0.029999999329447746f, thickness_2));
    var inside_1 : f32 = sqrt(1.0f - (1.0f - cosine_2 * cosine_2) / (index_14 * index_14));
    var face_2 : f32 = (index_14 - 1.0f) / (index_14 + 1.0f);
    var front_2 : f32 = fresnel_schlick_0(cosine_2, vec4<f32>(vec3<f32>((face_2 * face_2)), 1.0f)).x;
    var _S339 : vec3<f32> = vec3<f32>(0.99989998340606689f);
    var root_1 : vec3<f32> = sqrt(clamp(base_5, vec3<f32>(0.0f), _S339));
    var _S340 : vec3<f32> = vec3<f32>(1.0f);
    var below_4 : vec3<f32> = (_S340 + root_1) / (_S340 - root_1);
    var _S341 : vec3<f32> = vec3<f32>(index_14);
    var step_2 : vec3<f32> = (below_4 - _S341) / (below_4 + _S341);
    var back_0 : vec3<f32> = fresnel_schlick_0(inside_1, vec4<f32>(step_2 * step_2, 1.0f));
    var shift_1 : vec3<f32> = vec3<f32>(3.1415927410125732f) * (_S340 + vec3<f32>((below_4 < _S341)));
    var _S342 : vec3<f32> = vec3<f32>(front_2);
    var _S343 : vec3<f32> = min(_S342 * back_0, _S339);
    var _S344 : f32 = 1.0f - front_2;
    var again_0 : vec3<f32> = vec3<f32>((_S344 * _S344)) * back_0 / (_S340 - _S343);
    var way_1 : f32 = 2.0f * index_14 * thickness_2 * inside_1;
    var _S345 : vec3<f32> = vec3<f32>(2.0f);
    var _S346 : vec3<f32> = sqrt(_S343);
    var swing_0 : vec3<f32> = _S345 * (again_0 - vec3<f32>(_S344)) * _S346;
    return saturate(_S342 + again_0 + swing_0 * film_colour_0(way_1, shift_1) + swing_0 * _S346 * film_colour_0(2.0f * way_1, _S345 * shift_1));
}

fn film_toward_0( layers_35 : ptr<function, SurfaceLayers_0>,  reflectance_20 : vec4<f32>,  n_32 : vec3<f32>,  v_38 : vec3<f32>)
{
    if((((*layers_35).film_0) <= 0.0f))
    {
        return;
    }
    var inside_2 : bool;
    if((((*layers_35).transmission_0) > 0.0f))
    {
        inside_2 = (((*layers_35).bend_0) < 1.0f);
    }
    else
    {
        inside_2 = false;
    }
    var cosine_3 : f32;
    if(inside_2)
    {
        cosine_3 = dot(n_32, (*layers_35).through_0);
    }
    else
    {
        cosine_3 = clamp(dot(n_32, v_38), 0.0099999997764825821f, 1.0f);
    }
    var mirrored_2 : vec3<f32>;
    if((cosine_3 > 0.0f))
    {
        mirrored_2 = film_mirrors_0(reflectance_20.xyz, (*layers_35).film_ior_0, (*layers_35).film_thickness_0, cosine_3);
    }
    else
    {
        mirrored_2 = vec3<f32>(1.0f);
    }
    var grazing_1 : f32;
    if(inside_2)
    {
        grazing_1 = 0.0f;
    }
    else
    {
        grazing_1 = pow(1.0f - cosine_3, 5.0f);
    }
    var facing_0 : vec3<f32> = saturate((mirrored_2 - vec3<f32>(grazing_1)) / vec3<f32>((1.0f - grazing_1)));
    if(inside_2)
    {
        cosine_3 = max(facing_0.x, max(facing_0.y, facing_0.z));
    }
    else
    {
        cosine_3 = 1.0f;
    }
    (*layers_35).film_seen_0 = vec4<f32>(facing_0, cosine_3);
    return;
}

fn emission_share_0( s_20 : TracedSurface_0,  ray_15 : TracedSegment_0,  bounce_4 : u32,  pdf_8 : f32) -> f32
{
    if(bounce_4 == u32(0))
    {
        return 1.0f;
    }
    return power_heuristic_0(pdf_8, emitter_pdf_0(s_20.emitter_density_0, s_20.face_normal_0, ray_15.direction_1, distance(s_20.position_1, ray_15.origin_0)));
}

fn dielectric_seen_0( dielectric_4 : vec4<f32>,  layers_36 : SurfaceLayers_0,  n_33 : vec3<f32>) -> vec4<f32>
{
    var _S347 : bool;
    if(((layers_36.transmission_0) <= 0.0f))
    {
        _S347 = true;
    }
    else
    {
        _S347 = ((layers_36.bend_0) >= 1.0f);
    }
    if(_S347)
    {
        return dielectric_4;
    }
    var outside_0 : f32 = dot(n_33, layers_36.through_0);
    if((outside_0 <= 0.0f))
    {
        return vec4<f32>(1.0f);
    }
    var mirrored_3 : vec3<f32> = fresnel_schlick_0(outside_0, dielectric_4);
    return vec4<f32>(mirrored_3, max(mirrored_3.x, max(mirrored_3.y, mirrored_3.z)));
}

fn denoise_on_plane_0( centre_1 : vec3<f32>,  position_16 : vec3<f32>,  normal_15 : vec3<f32>,  distance_7 : f32) -> bool
{
    return ((abs(dot(normal_15, centre_1 - position_16))) <= (0.0099999997764825821f * distance_7));
}

fn layered_albedo_0( below_5 : vec3<f32>,  layers_37 : SurfaceLayers_0) -> vec3<f32>
{
    return below_5 * vec3<f32>(layers_transmission_0(layers_37)) + sheen_albedo_0(layers_37) * vec3<f32>(coat_transmission_0(layers_37)) + vec3<f32>(coat_albedo_0(layers_37));
}

fn denoise_albedo_0( albedo_20 : vec3<f32>,  metallic_19 : f32,  reflectance_21 : vec3<f32>,  fog_left_0 : vec3<f32>) -> vec3<f32>
{
    var _S348 : vec3<f32> = vec3<f32>(1.0f);
    return mix(_S348, clamp(albedo_20 * vec3<f32>((1.0f - metallic_19)) + reflectance_21, vec3<f32>(0.019999999552965164f), _S348), fog_left_0);
}

fn cosine_direction_0( n_34 : vec3<f32>,  u_10 : vec2<f32>) -> vec3<f32>
{
    var theta_0 : f32 = 6.2831854820251465f * u_10.x;
    var z_0 : f32 = 2.0f * u_10.y - 1.0f;
    var r_4 : f32 = sqrt(max(1.0f - z_0 * z_0, 0.0f));
    var direction_14 : vec3<f32> = n_34 + vec3<f32>(r_4 * cos(theta_0), r_4 * sin(theta_0), z_0);
    var _S349 : vec3<f32>;
    if(((dot(direction_14, direction_14)) < 9.99999993922529029e-09f))
    {
        _S349 = n_34;
    }
    else
    {
        _S349 = direction_14;
    }
    return _S349;
}

fn sample_bounce_0( n_35 : vec3<f32>,  face_normal_4 : vec3<f32>,  v_39 : vec3<f32>,  albedo_21 : vec3<f32>,  metallic_20 : f32,  roughness_36 : f32,  reflectance_22 : vec4<f32>,  energy_25 : vec2<f32>,  rng_10 : ptr<function, PathRng_0>) -> Bounce_0
{
    var specular_2 : f32 = specular_lobe_probability_0(albedo_21, metallic_20, reflectance_22, max(dot(n_35, v_39), 9.9999997473787516e-05f));
    var alpha_14 : f32 = roughness_36 * roughness_36;
    var t_12 : vec3<f32>;
    var b_13 : vec3<f32>;
    orthonormal_basis_0(n_35, &(t_12), &(b_13));
    var _S350 : vec2<f32> = rng_next_pair_0(&((*rng_10)));
    var u_11 : vec2<f32> = _S350;
    var glossy_0 : bool = ((_S350.x) < specular_2);
    var _S351 : f32;
    if(glossy_0)
    {
        _S351 = u_11.x / specular_2;
    }
    else
    {
        _S351 = (u_11.x - specular_2) / (1.0f - specular_2);
    }
    u_11[i32(0)] = _S351;
    var direction_15 : vec3<f32>;
    if(glossy_0)
    {
        var h_11 : vec3<f32> = sample_ggx_visible_normal_0(vec3<f32>(dot(v_39, t_12), dot(v_39, b_13), dot(v_39, n_35)), alpha_14, u_11);
        direction_15 = reflect(- v_39, vec3<f32>(h_11.x) * t_12 + vec3<f32>(h_11.y) * b_13 + vec3<f32>(h_11.z) * n_35);
    }
    else
    {
        direction_15 = cosine_direction_0(n_35, u_11);
    }
    return bounce_towards_0(direction_15, n_35, face_normal_4, v_39, albedo_21, metallic_20, roughness_36, reflectance_22, energy_25);
}

fn mirrored_direction_0( n_36 : vec3<f32>,  v_40 : vec3<f32>,  alpha_15 : f32,  u_12 : vec2<f32>) -> vec3<f32>
{
    var t_13 : vec3<f32>;
    var b_14 : vec3<f32>;
    orthonormal_basis_0(n_36, &(t_13), &(b_14));
    var h_12 : vec3<f32> = sample_ggx_visible_normal_0(vec3<f32>(dot(v_40, t_13), dot(v_40, b_14), dot(v_40, n_36)), alpha_15, u_12);
    return normalize(reflect(- v_40, vec3<f32>(h_12.x) * t_13 + vec3<f32>(h_12.y) * b_14 + vec3<f32>(h_12.z) * n_36));
}

fn through_direction_0( n_37 : vec3<f32>,  layers_38 : SurfaceLayers_0,  u_13 : vec2<f32>) -> vec3<f32>
{
    var _S352 : bool;
    if(((layers_38.through_alpha_0) <= 0.0f))
    {
        _S352 = true;
    }
    else
    {
        var _S353 : vec3<f32> = layers_38.through_0;
        _S352 = ((dot(_S353, _S353)) <= 0.0f);
    }
    if(_S352)
    {
        return - layers_38.through_0;
    }
    var mirrored_4 : vec3<f32> = mirrored_direction_0(n_37, layers_38.through_0, layers_38.through_alpha_0, u_13);
    return mirrored_4 - n_37 * vec3<f32>((2.0f * max(dot(n_37, mirrored_4), 0.0f)));
}

fn base_direction_0( n_38 : vec3<f32>,  v_41 : vec3<f32>,  roughness_37 : f32,  layers_39 : SurfaceLayers_0,  u_14 : vec2<f32>) -> vec3<f32>
{
    if(((layers_39.anisotropy_0) <= 0.0f))
    {
        return mirrored_direction_0(n_38, v_41, roughness_37 * roughness_37, u_14);
    }
    var h_13 : vec3<f32> = stretched_normal_0(stretched_frame_0(n_38, layers_39.stretch_0, v_41), layers_39.stretch_alpha_0, u_14);
    return normalize(reflect(- v_41, vec3<f32>(h_13.x) * layers_39.stretch_0 + vec3<f32>(h_13.y) * cross(n_38, layers_39.stretch_0) + vec3<f32>(h_13.z) * n_38));
}

fn scattered_direction_0( n_39 : vec3<f32>,  u_15 : vec2<f32>) -> vec3<f32>
{
    var theta_1 : f32 = 6.2831854820251465f * u_15.x;
    var z_1 : f32 = 2.0f * u_15.y - 1.0f;
    var r_5 : f32 = sqrt(max(1.0f - z_1 * z_1, 0.0f));
    var direction_16 : vec3<f32> = n_39 + vec3<f32>(r_5 * cos(theta_1), r_5 * sin(theta_1), z_1);
    var _S354 : vec3<f32>;
    if(((dot(direction_16, direction_16)) < 9.99999993922529029e-09f))
    {
        _S354 = n_39;
    }
    else
    {
        _S354 = direction_16;
    }
    return normalize(_S354);
}

fn even_direction_0( n_40 : vec3<f32>,  u_16 : vec2<f32>) -> vec3<f32>
{
    var t_14 : vec3<f32>;
    var b_15 : vec3<f32>;
    orthonormal_basis_0(n_40, &(t_14), &(b_15));
    var phi_1 : f32 = 6.2831854820251465f * u_16.x;
    var _S355 : f32 = u_16.y;
    var across_10 : f32 = sqrt(max(1.0f - _S355 * _S355, 0.0f));
    return normalize(vec3<f32>((across_10 * cos(phi_1))) * t_14 + vec3<f32>((across_10 * sin(phi_1))) * b_15 + vec3<f32>(_S355) * n_40);
}

fn layered_bounce_0( n_41 : vec3<f32>,  face_normal_5 : vec3<f32>,  v_42 : vec3<f32>,  albedo_22 : vec3<f32>,  metallic_21 : f32,  roughness_38 : f32,  reflectance_23 : vec4<f32>,  energy_26 : vec2<f32>,  layers_40 : SurfaceLayers_0,  rng_11 : ptr<function, PathRng_0>) -> Bounce_0
{
    if(!has_layers_0(layers_40))
    {
        var _S356 : Bounce_0 = sample_bounce_0(n_41, face_normal_5, v_42, albedo_22, metallic_21, roughness_38, reflectance_23, energy_26, &((*rng_11)));
        return _S356;
    }
    var chances_3 : vec4<f32> = layered_chances_0(albedo_22, metallic_21, reflectance_23, energy_26, layers_40);
    var u_17 : vec2<f32> = rng_next_pair_0(&((*rng_11)));
    var _S357 : f32 = chances_3.x;
    var _S358 : f32 = chances_3.y;
    var glossy_1 : f32 = _S357 + _S358;
    var through_3 : f32 = through_chance_0(chances_3, layers_40);
    var _S359 : bool;
    if((through_3 > 0.0f))
    {
        _S359 = ((u_17.x) >= (1.0f - through_3));
    }
    else
    {
        _S359 = false;
    }
    var direction_17 : vec3<f32>;
    if(_S359)
    {
        var direction_18 : vec3<f32> = through_direction_0(n_41, layers_40, vec2<f32>(saturate((u_17.x - 1.0f + through_3) / through_3), u_17.y));
        if(((layers_40.through_alpha_0) <= 0.0f))
        {
            var clear_0 : Bounce_0;
            clear_0.direction_2 = direction_18;
            clear_0.pdf_1 = 9.99999995904e+11f;
            var _S360 : vec3<f32> = through_share_0(albedo_22, metallic_21, reflectance_23, energy_26, layers_40) * vec3<f32>((layers_transmission_0(layers_40) / through_3));
            var _S361 : f32;
            if(((dot(face_normal_5, direction_18)) < 0.0f))
            {
                _S361 = 1.0f;
            }
            else
            {
                _S361 = 0.0f;
            }
            clear_0.weight_0 = _S360 * vec3<f32>(_S361);
            return clear_0;
        }
        direction_17 = direction_18;
    }
    else
    {
        var _S362 : f32 = u_17.x;
        if((_S362 < _S357))
        {
            var _S363 : f32 = layers_40.coat_roughness_0;
            direction_17 = mirrored_direction_0(layers_40.coat_normal_0, v_42, _S363 * _S363, vec2<f32>(_S362 / _S357, u_17.y));
        }
        else
        {
            if((_S362 < glossy_1))
            {
                direction_17 = base_direction_0(n_41, v_42, roughness_38, layers_40, vec2<f32>((_S362 - _S357) / _S358, u_17.y));
            }
            else
            {
                var _S364 : f32 = chances_3.z;
                if((_S362 < (glossy_1 + _S364)))
                {
                    _S359 = true;
                }
                else
                {
                    _S359 = ((chances_3.w) <= 0.0f);
                }
                if(_S359)
                {
                    direction_17 = scattered_direction_0(n_41, vec2<f32>(saturate((_S362 - glossy_1) / max(_S364, 9.99999997475242708e-07f)), u_17.y));
                }
                else
                {
                    direction_17 = even_direction_0(n_41, vec2<f32>(saturate((_S362 - glossy_1 - _S364) / chances_3.w), u_17.y));
                }
            }
        }
    }
    return layered_towards_0(direction_17, n_41, face_normal_5, v_42, albedo_22, metallic_21, roughness_38, reflectance_23, energy_26, layers_40);
}

fn trace_path_0( camera_0 : TracedSegment_0,  max_bounces_0 : u32,  rng_12 : ptr<function, PathRng_0>,  depth_1 : ptr<function, PathDepth_0>) -> vec3<f32>
{
    var probing_0 : bool = (*depth_1).wanted_0;
    var ray_16 : TracedSegment_0;
    var _S365 : TracedSegment_0;
    if((*depth_1).wanted_0)
    {
        _S365 = (*depth_1).ray_13;
    }
    else
    {
        _S365 = camera_0;
    }
    ray_16 = _S365;
    var _S366 : vec3<f32> = vec3<f32>(1.0f);
    var throughput_2 : vec3<f32> = _S366;
    var _S367 : vec3<f32> = vec3<f32>(0.0f);
    var probing_1 : bool = probing_0;
    var medium_3 : vec3<f32> = _S367;
    var bounce_pdf_0 : f32 = 0.0f;
    var looking_0 : bool = true;
    var bounce_5 : u32 = u32(0);
    var radiance_9 : vec3<f32> = _S367;
    loop
    {
        var _S368 : bool;
        if(probing_1)
        {
            _S368 = true;
        }
        else
        {
            _S368 = (bounce_5 < max_bounces_0);
        }
        if(_S368)
        {
        }
        else
        {
            break;
        }
        var _S369 : bool = !probing_1;
        var _S370 : bool;
        if(_S369)
        {
            var _S371 : bool = russian_roulette_survives_0(bounce_5, &(throughput_2), &((*rng_12)));
            _S370 = !_S371;
        }
        else
        {
            _S370 = false;
        }
        if(_S370)
        {
            break;
        }
        if(_S369)
        {
            ray_16.blends_1 = blend_choice_0((*rng_12), u32(0));
        }
        var s_21 : TracedSurface_0;
        var _S372 : TracedSegment_0 = ray_16;
        var ray_17 : TraceRay_0;
        ray_17.origin_1 = _S372.origin_0;
        ray_17.tmin_1 = _S372.tmin_0;
        ray_17.direction_8 = _S372.direction_1;
        ray_17.tmax_1 = _S372.tmax_0;
        ray_17.blends_2 = _S372.blends_1;
        var _S373 : TraceRay_0 = ray_17;
        var hit_7 : TraceHit_0 = trace_closest_0(ray_17);
        var found_0 : bool = (hit_7.instance_3) != u32(4294967295);
        var _S374 : TracedSurface_0;
        if(found_0)
        {
            _S374 = shade_hit_0(_S373, hit_7, _S372.cone_0);
        }
        else
        {
            var _S375 : vec4<f32> = vec4<f32>(0.0f);
            var _S376 : vec2<f32> = vec2<f32>(0.0f);
            _S374 = TracedSurface_x24init_0(_S367, _S367, _S367, _S367, _S367, 0.0f, _S375, 0.0f, 0.0f, 0.0f, false, SurfaceLayers_x24init_0(0.0f, 0.0f, _S367, _S376, _S367, 0.0f, 0.0f, 0.0f, _S367, _S376, 0.0f, 0.0f, 0.0f, 0.0f, _S367, _S367, 0.0f, 0.0f, 0.0f, _S375), 0.0f);
        }
        s_21 = _S374;
        if((any((((s_21.emissive_0) > vec3<f32>(0.0f))))))
        {
            s_21.emitter_density_0 = emitter_density_2(hit_7.instance_3, hit_7.triangle_3);
        }
        var _S377 : bool;
        if(probing_1)
        {
            _S377 = found_0;
        }
        else
        {
            _S377 = false;
        }
        var _S378 : bool;
        if(_S377)
        {
            _S378 = ((s_21.layers_0.transmission_0) > 0.0f);
        }
        else
        {
            _S378 = false;
        }
        if(_S378)
        {
            ray_16.tmin_0 = behind_blend_0(distance(ray_16.origin_0, s_21.position_1));
            continue;
        }
        if(probing_1)
        {
            (*depth_1).hit_6 = found_0;
            (*depth_1).position_15 = s_21.position_1;
            ray_16 = camera_0;
            probing_1 = false;
            continue;
        }
        if(((traceFrame_0.furnace_0.w) > 0.5f))
        {
            s_21 = furnace_surface_0(s_21);
        }
        var _S379 : PathFog_0 = no_path_fog_0();
        var _S380 : bool = bounce_5 == u32(0);
        var fog_10 : PathFog_0;
        if(_S380)
        {
            var _S381 : PathFog_0 = path_fog_0(ray_16.direction_1, found_0, s_21.position_1, &((*rng_12)));
            fog_10 = _S381;
        }
        else
        {
            fog_10 = _S379;
        }
        var radiance_10 : vec3<f32> = radiance_9 + fog_10.sky_2;
        var _S382 : PathFog_0 = fog_10;
        throughput_2 = throughput_2 * fog_10.left_0;
        if(found_0)
        {
            throughput_2 = throughput_2 * body_left_0(medium_3, distance(ray_16.origin_0, s_21.position_1));
        }
        var _S383 : bool = !found_0;
        var ends_0 : bool;
        if(_S383)
        {
            ends_0 = true;
        }
        else
        {
            ends_0 = s_21.unlit_0;
        }
        var v_43 : vec3<f32> = - ray_16.direction_1;
        var _S384 : vec3<f32> = facing_normal_0(s_21, v_43);
        s_21.normal_1 = _S384;
        var layers_41 : SurfaceLayers_0 = s_21.layers_0;
        var energy_27 : vec2<f32> = layers_toward_0(&(layers_41), _S384, v_43, s_21.roughness_0);
        film_toward_0(&(layers_41), surface_reflectance_0(s_21.albedo_0, s_21.metallic_0, s_21.dielectric_0), _S384, v_43);
        s_21.layers_0 = layers_41;
        var _S385 : vec3<f32>;
        if(s_21.unlit_0)
        {
            _S385 = s_21.albedo_0;
        }
        else
        {
            _S385 = s_21.emissive_0 * vec3<f32>((coat_transmission_0(layers_41) * emission_share_0(s_21, ray_16, bounce_5, bounce_pdf_0)));
        }
        s_21.dielectric_0 = dielectric_seen_0(s_21.dielectric_0, layers_41, s_21.normal_1);
        var own_0 : vec3<f32>;
        if(_S383)
        {
            var _S386 : vec3<f32> = ray_16.origin_0;
            var _S387 : vec3<f32> = ray_16.direction_1;
            var _S388 : u32;
            if(looking_0)
            {
                _S388 = u32(0);
            }
            else
            {
                _S388 = bounce_5;
            }
            var _S389 : vec3<f32> = path_miss_0(_S386, _S387, _S388, bounce_pdf_0);
            own_0 = _S389;
        }
        else
        {
            own_0 = _S385;
        }
        var _S390 : bool;
        if(_S380)
        {
            if(found_0)
            {
                _S390 = (*depth_1).hit_6;
            }
            else
            {
                _S390 = false;
            }
            var shared_0 : bool;
            if(_S390)
            {
                shared_0 = denoise_on_plane_0((*depth_1).position_15, s_21.position_1, s_21.face_normal_0, distance((*depth_1).position_15, ray_16.origin_0));
            }
            else
            {
                shared_0 = false;
            }
            var _S391 : vec3<f32>;
            if(shared_0)
            {
                _S391 = s_21.normal_1;
            }
            else
            {
                _S391 = _S367;
            }
            (*depth_1).normal_14 = _S391;
            var mirrored_5 : vec3<f32> = layered_albedo_0(hit_reflectance_0(s_21).xyz, layers_41);
            var scattered_0 : vec3<f32> = s_21.albedo_0 * vec3<f32>(layers_transmission_0(layers_41));
            var _S392 : vec3<f32>;
            if(ends_0)
            {
                _S392 = _S366;
            }
            else
            {
                _S392 = denoise_albedo_0(scattered_0, s_21.metallic_0, mirrored_5, _S382.left_0);
            }
            (*depth_1).albedo_19 = _S392;
        }
        var _S393 : vec3<f32> = throughput_2 * own_0;
        var _S394 : u32 = bounce_5 + u32(1);
        var _S395 : vec3<f32> = next_event_0(s_21, !ends_0, (_S394 < max_bounces_0), ray_16, energy_27, throughput_2, medium_3, fog_10, &((*rng_12)));
        var radiance_11 : vec3<f32> = radiance_10 + (_S393 + _S395);
        if(ends_0)
        {
            radiance_9 = radiance_11;
            break;
        }
        var next_1 : Bounce_0 = layered_bounce_0(s_21.normal_1, s_21.face_normal_0, v_43, s_21.albedo_0, s_21.metallic_0, s_21.roughness_0, hit_reflectance_0(s_21), energy_27, layers_41, &((*rng_12)));
        if((all(((next_1.weight_0) == _S367))))
        {
            radiance_9 = radiance_11;
            break;
        }
        throughput_2 = throughput_2 * next_1.weight_0;
        var through_4 : bool = goes_through_0(layers_41, s_21.normal_1, next_1.direction_2);
        var _S396 : vec3<f32> = medium_along_0(layers_41, s_21.normal_1, next_1.direction_2, medium_3);
        if(looking_0)
        {
            _S390 = through_4;
        }
        else
        {
            _S390 = false;
        }
        if(_S390)
        {
            looking_0 = ((next_1.pdf_1) >= 9.99999995904e+11f);
        }
        else
        {
            looking_0 = false;
        }
        ray_16.cone_0 = bounced_cone_0(ray_16.cone_0, distance(ray_16.origin_0, s_21.position_1), next_1.pdf_1);
        ray_16.origin_0 = ray_start_0(s_21, next_1.direction_2);
        ray_16.tmin_0 = 0.0010000000474974513f;
        ray_16.direction_1 = next_1.direction_2;
        ray_16.tmax_0 = 10000.0f;
        medium_3 = _S396;
        bounce_pdf_0 = next_1.pdf_1;
        bounce_5 = _S394;
        radiance_9 = radiance_11;
    }
    return radiance_9;
}

fn through_far_air_0( fog_11 : Fog_0,  color_2 : vec3<f32>,  position_17 : vec3<f32>) -> vec3<f32>
{
    if(((fog_11.far_takes_1.x) <= 0.0f))
    {
        return color_2;
    }
    var way_2 : vec3<f32> = position_17 - fog_11.eye_1;
    var distance_8 : f32 = length(way_2);
    var left_2 : vec3<f32> = far_air_left_0(fog_11, distance_8);
    return hdr_safe_0(color_2 * left_2 + far_air_light_0(fog_11, way_2 / vec3<f32>(distance_8)) * (vec3<f32>(1.0f) - left_2));
}

fn fog_place_0( fog_12 : Fog_0,  position_18 : vec3<f32>) -> vec3<f32>
{
    var way_3 : vec3<f32> = position_18 - fog_12.eye_1;
    var depth_2 : f32 = dot(way_3, fog_12.axis_3);
    var aside_5 : vec3<f32> = way_3 / vec3<f32>(depth_2) - fog_12.corner_1;
    return vec3<f32>(dot(aside_5, fog_12.across_7.xyz) * fog_12.across_7.w, dot(aside_5, fog_12.down_2.xyz) * fog_12.down_2.w, log(1.0f + (exp(3.0f) - 1.0f) * saturate(depth_2 / max(fog_12.reach_0, 9.99999997475242708e-07f))) / 3.0f * 0.9921875f);
}

fn TracerFogVolume_sunlit_0( place_5 : vec3<f32>) -> f32
{
    return (textureSampleLevel((tracerFogVolume_0), (tracerIblSampler_0), (place_5), (0.0f))).x;
}

fn fogged_0( fog_13 : Fog_0,  color_3 : vec3<f32>,  position_19 : vec3<f32>) -> vec3<f32>
{
    if(((fog_13.density_2) <= 0.0f))
    {
        return color_3;
    }
    var way_4 : vec3<f32> = position_19 - fog_13.eye_1;
    var distance_9 : f32 = length(way_4);
    var dir_17 : vec3<f32> = way_4 / vec3<f32>(distance_9);
    var _S397 : f32 = dir_17.y;
    var left_3 : f32 = exp(- fog_optical_depth_0(fog_13, _S397, distance_9));
    var sunlit_0 : f32;
    var left_within_0 : f32;
    if(((fog_13.reach_0) > 0.0f))
    {
        var _S398 : f32 = exp(- fog_optical_depth_0(fog_13, _S397, distance_9 * min(fog_13.reach_0 / dot(way_4, fog_13.axis_3), 1.0f)));
        sunlit_0 = TracerFogVolume_sunlit_0(fog_place_0(fog_13, position_19));
        left_within_0 = _S398;
    }
    else
    {
        sunlit_0 = 1.0f;
        left_within_0 = 1.0f;
    }
    return hdr_safe_0(color_3 * vec3<f32>(left_3) + fog_13.sky_4 * vec3<f32>((1.0f - left_3)) + fog_glow_0(fog_13, dir_17) * vec3<f32>((sunlit_0 * (1.0f - left_within_0) + left_within_0 - left_3)));
}

fn seen_at_0( fog_14 : Fog_0,  color_4 : vec3<f32>,  position_20 : vec3<f32>) -> vec3<f32>
{
    return fogged_0(fog_14, through_far_air_0(fog_14, color_4, position_20), position_20);
}

fn layered_ambient_1( baked_6 : bool,  sky_yaw_4 : f32,  ground_5 : vec3<f32>,  grid_3 : ptr<function, SkyVisibilityGrid_std140_0>,  position_21 : vec3<f32>,  n_42 : vec3<f32>,  v_44 : vec3<f32>,  albedo_23 : vec3<f32>,  metallic_22 : f32,  roughness_39 : f32,  reflectance_24 : vec4<f32>,  energy_28 : vec2<f32>,  layers_42 : SurfaceLayers_0) -> vec3<f32>
{
    var _S399 : vec3<f32> = layered_ambient_0(baked_6, sky_yaw_4, ground_5, &((*grid_3)), position_21, n_42, v_44, albedo_23, metallic_22, roughness_39, reflectance_24, energy_28, layers_42, n_42);
    return _S399;
}

fn tile_pixel_0( thread_0 : vec2<u32>,  pixel_0 : ptr<function, vec2<u32>>) -> bool
{
    (*pixel_0) = traceTile_0.rect_0.xy + thread_0;
    var _S400 : bool;
    if(((thread_0.x) < (traceTile_0.rect_0.z)))
    {
        _S400 = ((thread_0.y) < (traceTile_0.rect_0.w));
    }
    else
    {
        _S400 = false;
    }
    return _S400;
}

fn fullscreen_uv_to_ndc_0( uv_7 : vec2<f32>) -> vec2<f32>
{
    return vec2<f32>(uv_7.x * 2.0f - 1.0f, 1.0f - uv_7.y * 2.0f);
}

struct CameraRay_0
{
     origin_7 : vec3<f32>,
     direction_19 : vec3<f32>,
     length_1 : f32,
};

fn camera_ray_0( clip_to_world_0 : mat4x4<f32>,  ndc_0 : vec2<f32>) -> CameraRay_0
{
    var near_1 : vec4<f32> = (((vec4<f32>(ndc_0, 1.0f, 1.0f)) * (clip_to_world_0)));
    var far_0 : vec4<f32> = (((vec4<f32>(ndc_0, 0.0f, 1.0f)) * (clip_to_world_0)));
    var ray_18 : CameraRay_0;
    var _S401 : vec3<f32> = near_1.xyz / vec3<f32>(near_1.w);
    ray_18.origin_7 = _S401;
    var span_2 : vec3<f32> = far_0.xyz / vec3<f32>(far_0.w) - _S401;
    ray_18.direction_19 = normalize(span_2);
    ray_18.length_1 = length(span_2);
    return ray_18;
}

fn camera_ray_through_pixel_0( clip_to_world_1 : mat4x4<f32>,  pixel_1 : vec2<f32>,  size_2 : vec2<f32>) -> CameraRay_0
{
    return camera_ray_0(clip_to_world_1, fullscreen_uv_to_ndc_0(pixel_1 / size_2));
}

fn pixel_ray_0( pixel_2 : vec2<f32>) -> TraceRay_0
{
    var camera_1 : CameraRay_0 = camera_ray_through_pixel_0(mat4x4<f32>(traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(3)]), pixel_2, vec2<f32>(traceFrame_0.size_0.xy));
    var ray_19 : TraceRay_0;
    ray_19.origin_1 = camera_1.origin_7;
    ray_19.tmin_1 = 0.0f;
    ray_19.direction_8 = camera_1.direction_19;
    ray_19.tmax_1 = camera_1.length_1;
    ray_19.blends_2 = u32(0);
    return ray_19;
}

fn CameraRay_x24init_0( origin_8 : vec3<f32>,  direction_20 : vec3<f32>,  length_2 : f32) -> CameraRay_0
{
    var _S402 : CameraRay_0;
    _S402.origin_7 = origin_8;
    _S402.direction_19 = direction_20;
    _S402.length_1 = length_2;
    return _S402;
}

fn camera_cone_0( ray_20 : CameraRay_0,  beside_0 : CameraRay_0,  share_2 : f32) -> RayCone_0
{
    var near_2 : f32 = distance(ray_20.origin_7, beside_0.origin_7);
    var far_1 : f32 = distance(ray_20.origin_7 + ray_20.direction_19 * vec3<f32>(ray_20.length_1), beside_0.origin_7 + beside_0.direction_19 * vec3<f32>(beside_0.length_1));
    var cone_5 : RayCone_0;
    cone_5.width_0 = near_2 * share_2;
    cone_5.spread_0 = (far_1 - near_2) / max(ray_20.length_1, 9.99999997475242708e-07f) * share_2;
    return cone_5;
}

fn pixel_cone_0( ray_21 : CameraRay_0,  pixel_3 : vec2<f32>,  share_3 : f32) -> RayCone_0
{
    return camera_cone_0(ray_21, camera_ray_through_pixel_0(mat4x4<f32>(traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(3)]), pixel_3 + vec2<f32>(0.0f, 1.0f), vec2<f32>(traceFrame_0.size_0.xy)), share_3);
}

fn bayer_rank_0( pixel_4 : vec2<u32>) -> u32
{
    var y_1 : u32 = ((pixel_4.y) & (u32(7)));
    var v_45 : u32 = ((((pixel_4.x) & (u32(7)))) ^ (y_1));
    return (((((((((((((v_45 & (u32(1)))) << (u32(5)))) | (((((y_1 & (u32(1)))) << (u32(4))))))) | (((((v_45 & (u32(2)))) << (u32(2))))))) | (((((y_1 & (u32(2)))) << (u32(1))))))) | (((((v_45 & (u32(4)))) >> (u32(1))))))) | (((((y_1 & (u32(4)))) >> (u32(2))))));
}

fn sky_behind_glass_0( fog_15 : Fog_0,  dir_18 : vec3<f32>) -> vec3<f32>
{
    var mode_5 : f32 = f32(traceFrame_0.lights_0.w);
    var sun_8 : vec3<f32> = traceFrame_0.light_dir_0.xyz;
    var image_1 : vec3<f32>;
    if(sky_is_computed_0(mode_5))
    {
        image_1 = computed_sky_0(dir_18, sun_8, traceFrame_0.light_radiance_0.xyz, traceFrame_0.sky_turn_0.y);
    }
    else
    {
        image_1 = (textureSampleLevel((tracerSkybox_0), (tracerIblSampler_0), (turn_about_up_0(dir_18, traceFrame_0.sky_turn_0.x)), (0.0f))).xyz;
    }
    var _S403 : vec3<f32> = drawn_sky_0(mode_5, image_1, dir_18, sun_8, traceFrame_0.light_dir_0.w);
    return fogged_0(fog_15, _S403, fog_15.eye_1 + dir_18 * vec3<f32>(fog_sky_distance_0(fog_15)));
}

fn looks_through_0( s_22 : TracedSurface_0) -> bool
{
    var _S404 : bool;
    if(!s_22.unlit_0)
    {
        _S404 = ((s_22.layers_0.transmission_0) > 0.0f);
    }
    else
    {
        _S404 = false;
    }
    if(_S404)
    {
        _S404 = (s_22.coverage_0) == 1.0f;
    }
    else
    {
        _S404 = false;
    }
    return _S404;
}

fn toward_eye_0( s_23 : ptr<function, TracedSurface_0>,  v_46 : vec3<f32>) -> vec2<f32>
{
    var _S405 : bool;
    if((((*s_23).layers_0.transmission_0) > 0.0f))
    {
        _S405 = ((dot((*s_23).normal_1, v_46)) < 9.9999997473787516e-05f);
    }
    else
    {
        _S405 = false;
    }
    if(_S405)
    {
        (*s_23).normal_1 = (*s_23).face_normal_0;
    }
    var layers_43 : SurfaceLayers_0 = (*s_23).layers_0;
    var energy_29 : vec2<f32> = layers_toward_0(&(layers_43), (*s_23).normal_1, v_46, (*s_23).roughness_0);
    film_toward_0(&(layers_43), surface_reflectance_0((*s_23).albedo_0, (*s_23).metallic_0, (*s_23).dielectric_0), (*s_23).normal_1, v_46);
    (*s_23).layers_0 = layers_43;
    return energy_29;
}

fn sun_ray_count_0( tan_radius_3 : f32) -> u32
{
    var _S406 : u32;
    if((tan_radius_3 > 0.0f))
    {
        _S406 = u32(16);
    }
    else
    {
        _S406 = u32(1);
    }
    return _S406;
}

fn sun_ray_point_0( index_15 : u32,  turn_2 : f32) -> vec2<f32>
{
    if((index_15 < u32(4)))
    {
        return unit_disk_point_0(vec2<f32>(0.875f, (f32(index_15) + turn_2) / 4.0f));
    }
    var inner_0 : f32 = f32(index_15 - u32(4));
    return unit_disk_point_0(vec2<f32>((inner_0 + 0.5f) / 16.0f, fract(inner_0 * 0.6180340051651001f + turn_2)));
}

fn sun_rays_agree_0( traced_0 : u32,  lit_4 : u32) -> bool
{
    var _S407 : bool;
    if(traced_0 == u32(5))
    {
        if(lit_4 == u32(0))
        {
            _S407 = true;
        }
        else
        {
            _S407 = lit_4 == traced_0;
        }
    }
    else
    {
        _S407 = false;
    }
    return _S407;
}

fn direct_light_0( s_24 : TracedSurface_0,  v_47 : vec3<f32>,  energy_30 : vec2<f32>,  turn_3 : f32) -> vec3<f32>
{
    var _S408 : f32 = traceFrame_0.sky_turn_0.y;
    var _S409 : LightSample_0 = sun_light_sample_0(s_24, v_47, energy_30, traceFrame_0.light_dir_0.xyz);
    var _S410 : vec3<f32> = vec3<f32>(0.0f);
    var _S411 : u32;
    if((any((((_S409.radiance_0) > _S410)))))
    {
        _S411 = sun_ray_count_0(_S408);
    }
    else
    {
        _S411 = u32(0);
    }
    var _S412 : vec3<f32> = vec3<f32>(0.0f);
    var i_5 : u32 = u32(0);
    var lit_5 : vec3<f32> = _S412;
    var traced_1 : u32 = u32(0);
    var sunlit_1 : u32 = u32(0);
    loop
    {
        if((i_5 < (_S411 + traceFrame_0.lights_0.x)))
        {
        }
        else
        {
            break;
        }
        var light_9 : LightSample_0 = _S409;
        var _S413 : bool = (i_5 >= _S411);
        if(_S413)
        {
            var _S414 : u32 = (i_5 - _S411) * u32(4);
            light_9 = punctual_sample_0(s_24, v_47, energy_30, unpack_punctual_light_0(tracerLights_0[_S414], tracerLights_0[_S414 + u32(1)], tracerLights_0[_S414 + u32(2)], tracerLights_0[_S414 + u32(3)]));
        }
        else
        {
            if((_S408 > 0.0f))
            {
                light_9.l_0 = sun_disk_direction_0(_S409.l_0, _S408, sun_ray_point_0(i_5, turn_3));
            }
        }
        var _S415 : vec3<f32> = shadowed_0(s_24, light_9);
        var i_6 : u32;
        if(_S413)
        {
            var lit_6 : vec3<f32> = lit_5 + _S415;
            i_6 = i_5;
            lit_5 = lit_6;
            i_5 = i_6 + u32(1);
            continue;
        }
        var traced_2 : u32 = traced_1 + u32(1);
        var _S416 : u32;
        if((any(((_S415 > _S410)))))
        {
            _S416 = u32(1);
        }
        else
        {
            _S416 = u32(0);
        }
        var sunlit_2 : u32 = sunlit_1 + _S416;
        if(sun_rays_agree_0(traced_2, sunlit_2))
        {
            i_6 = _S411 - u32(1);
        }
        else
        {
            i_6 = i_5;
        }
        traced_1 = traced_2;
        sunlit_1 = sunlit_2;
        i_5 = i_6 + u32(1);
    }
    return lit_5 + _S409.radiance_0 * vec3<f32>((f32(sunlit_1) / f32(max(traced_1, u32(1)))));
}

fn cloud_corner_share_0( corner_2 : vec2<f32>,  height_5 : f32) -> f32
{
    var reach_2 : vec2<f32> = sqrt(corner_2 * corner_2 + vec2<f32>((height_5 * height_5)));
    var slope_1 : vec2<f32> = corner_2 / reach_2;
    return (slope_1.x * atan(corner_2.y / reach_2.x) + slope_1.y * atan(corner_2.x / reach_2.y)) / 6.2831854820251465f;
}

fn cloud_ambient_transmittance_0( cloud_6 : Clouds_0,  toLight_5 : vec3<f32>,  position_22 : vec3<f32>,  n_43 : vec3<f32>) -> f32
{
    var centre_2 : vec3<f32> = cloud_6.offset_1 - position_22;
    var _S417 : bool = (all((((abs(centre_2)) < (cloud_6.radius_0)))));
    var _S418 : f32 = 0.0099999997764825821f * min(min(cloud_6.radius_0.x, cloud_6.radius_0.y), cloud_6.radius_0.z);
    var face_3 : i32 = i32(0);
    var lost_0 : f32 = 0.0f;
    loop
    {
        if((face_3 < i32(6)))
        {
        }
        else
        {
            break;
        }
        var axis_4 : i32 = face_3 / i32(2);
        var across_11 : i32 = (axis_4 + i32(1)) % i32(3);
        var along_6 : i32 = (axis_4 + i32(2)) % i32(3);
        var side_2 : f32;
        if((face_3 % i32(2)) == i32(0))
        {
            side_2 = 1.0f;
        }
        else
        {
            side_2 = -1.0f;
        }
        var _S419 : f32 = side_2 * centre_2[axis_4];
        var _S420 : f32;
        if(_S417)
        {
            _S420 = cloud_6.radius_0[axis_4];
        }
        else
        {
            _S420 = - cloud_6.radius_0[axis_4];
        }
        var distance_10 : f32 = _S419 + _S420;
        if((distance_10 <= 0.0f))
        {
            face_3 = face_3 + i32(1);
            continue;
        }
        var _S421 : f32 = max(distance_10, _S418);
        var middle_1 : vec2<f32> = vec2<f32>(centre_2[across_11], centre_2[along_6]);
        var half_0 : vec2<f32> = vec2<f32>(cloud_6.radius_0[across_11], cloud_6.radius_0[along_6]);
        var lo_2 : vec2<f32> = middle_1 - half_0;
        var hi_2 : vec2<f32> = middle_1 + half_0;
        var share_4 : f32 = cloud_corner_share_0(hi_2, _S421) - cloud_corner_share_0(vec2<f32>(lo_2.x, hi_2.y), _S421) - cloud_corner_share_0(vec2<f32>(hi_2.x, lo_2.y), _S421) + cloud_corner_share_0(lo_2, _S421);
        var _S422 : vec2<f32> = vec2<f32>(_S421);
        var _S423 : vec2<f32> = atan(lo_2 / _S422);
        var _S424 : vec2<f32> = atan(hi_2 / _S422);
        var i_7 : i32 = i32(0);
        var seen_6 : f32 = 0.0f;
        var faceLost_0 : f32 = 0.0f;
        loop
        {
            if((i_7 < i32(9)))
            {
            }
            else
            {
                break;
            }
            var slope_2 : vec2<f32> = tan(mix(_S423, _S424, (vec2<f32>(f32(i_7 % i32(3)), f32(i_7 / i32(3))) + vec2<f32>(0.5f)) / vec2<f32>(3.0f)));
            var towards_0 : vec3<f32>;
            if(axis_4 == i32(0))
            {
                towards_0 = vec3<f32>(side_2, slope_2.x, slope_2.y);
            }
            else
            {
                if(axis_4 == i32(1))
                {
                    towards_0 = vec3<f32>(slope_2.y, side_2, slope_2.x);
                }
                else
                {
                    towards_0 = vec3<f32>(slope_2.x, slope_2.y, side_2);
                }
            }
            var stretch_6 : vec2<f32> = vec2<f32>(1.0f) + slope_2 * slope_2;
            var reach_3 : f32 = dot(towards_0, towards_0);
            var weight_2 : f32 = stretch_6.x * stretch_6.y / (reach_3 * reach_3);
            var seen_7 : f32 = seen_6 + weight_2;
            var _S425 : f32 = max(dot(n_43, towards_0), 0.0f);
            if((_S425 > 0.0f))
            {
                faceLost_0 = faceLost_0 + weight_2 * _S425 * (1.0f - cloud_sky_transmittance_0(cloud_6, toLight_5, position_22, normalize(towards_0)));
            }
            i_7 = i_7 + i32(1);
            seen_6 = seen_7;
        }
        lost_0 = lost_0 + share_4 * faceLost_0 / seen_6;
        face_3 = face_3 + i32(1);
    }
    return 1.0f - saturate(lost_0);
}

fn traced_ambient_0( s_25 : TracedSurface_0,  v_48 : vec3<f32>,  energy_31 : vec2<f32>) -> vec3<f32>
{
    var _S426 : bool = (traceFrame_0.lights_0.y) != u32(0);
    var _S427 : f32 = traceFrame_0.sky_turn_0.x;
    var _S428 : vec3<f32> = traceFrame_0.sky_ground_0.xyz;
    var _S429 : SkyVisibilityGrid_std140_0 = traceFrame_0.seen_0;
    var _S430 : vec3<f32> = layered_ambient_1(_S426, _S427, _S428, &(_S429), s_25.position_1, s_25.normal_1, v_48, s_25.albedo_0, s_25.metallic_0, s_25.roughness_0, hit_reflectance_0(s_25), energy_31, s_25.layers_0);
    var clouds_0 : f32;
    if(((traceFrame_0.cloud_shadow_gate_0.x) >= 0.5f))
    {
        var _S431 : CloudParams_std140_0 = traceFrame_0.cloud_params_0;
        var _S432 : Clouds_0 = cloud_unpack_0(&(_S431));
        clouds_0 = cloud_ambient_transmittance_0(_S432, traceFrame_0.light_dir_0.xyz, s_25.position_1, s_25.normal_1);
    }
    else
    {
        clouds_0 = 1.0f;
    }
    return vec3<f32>((traceFrame_0.light_radiance_0.w * s_25.occlusion_0 * clouds_0)) * _S430;
}

fn ray_traced_light_0( s_26 : TracedSurface_0,  v_49 : vec3<f32>,  energy_32 : vec2<f32>,  pixel_5 : vec2<u32>) -> vec3<f32>
{
    if(s_26.unlit_0)
    {
        return s_26.albedo_0;
    }
    return direct_light_0(s_26, v_49, energy_32, (f32(bayer_rank_0(pixel_5)) + 0.5f) / 64.0f) + traced_ambient_0(s_26, v_49, energy_32) + s_26.emissive_0 * vec3<f32>(coat_transmission_0(s_26.layers_0));
}

fn ndc_depth_0( ray_22 : TraceRay_0,  hit_8 : TraceHit_0) -> f32
{
    if((hit_8.instance_3) == u32(4294967295))
    {
        return 0.0f;
    }
    var clip_0 : vec4<f32> = (((vec4<f32>(ray_22.origin_1 + ray_22.direction_8 * vec3<f32>(hit_8.t_2), 1.0f)) * (mat4x4<f32>(traceFrame_0.view_proj_0.data_0[i32(0)][i32(0)], traceFrame_0.view_proj_0.data_0[i32(1)][i32(0)], traceFrame_0.view_proj_0.data_0[i32(2)][i32(0)], traceFrame_0.view_proj_0.data_0[i32(3)][i32(0)], traceFrame_0.view_proj_0.data_0[i32(0)][i32(1)], traceFrame_0.view_proj_0.data_0[i32(1)][i32(1)], traceFrame_0.view_proj_0.data_0[i32(2)][i32(1)], traceFrame_0.view_proj_0.data_0[i32(3)][i32(1)], traceFrame_0.view_proj_0.data_0[i32(0)][i32(2)], traceFrame_0.view_proj_0.data_0[i32(1)][i32(2)], traceFrame_0.view_proj_0.data_0[i32(2)][i32(2)], traceFrame_0.view_proj_0.data_0[i32(3)][i32(2)], traceFrame_0.view_proj_0.data_0[i32(0)][i32(3)], traceFrame_0.view_proj_0.data_0[i32(1)][i32(3)], traceFrame_0.view_proj_0.data_0[i32(2)][i32(3)], traceFrame_0.view_proj_0.data_0[i32(3)][i32(3)]))));
    return saturate(clip_0.z / clip_0.w);
}

fn glass_draw_0( ray_23 : u32,  turn_4 : f32) -> vec2<f32>
{
    var _S433 : f32 = f32(ray_23);
    return vec2<f32>((_S433 + fract(64.0f * turn_4 * 0.6180340051651001f)) / 8.0f, fract(_S433 * 0.6180340051651001f + turn_4));
}

struct GlassWay_0
{
     origin_9 : vec3<f32>,
     direction_21 : vec3<f32>,
     left_4 : vec3<f32>,
     crossed_0 : bool,
     absorption_5 : vec3<f32>,
};

fn behind_glass_0( s_27 : TracedSurface_0,  v_50 : vec3<f32>,  energy_33 : vec2<f32>,  u_18 : vec2<f32>) -> GlassWay_0
{
    var _S434 : TracedSurface_0 = s_27;
    var layers_44 : SurfaceLayers_0 = _S434.layers_0;
    _S434.dielectric_0 = dielectric_seen_0(_S434.dielectric_0, _S434.layers_0, _S434.normal_1);
    var way_5 : GlassWay_0;
    way_5.left_4 = vec3<f32>(1.0f);
    way_5.crossed_0 = false;
    way_5.absorption_5 = _S434.layers_0.absorption_0;
    var _S435 : vec3<f32> = _S434.layers_0.through_0;
    if(((dot(_S435, _S435)) > 0.0f))
    {
        way_5.left_4 = through_share_0(_S434.albedo_0, _S434.metallic_0, hit_reflectance_0(_S434), energy_33, layers_44) * vec3<f32>(layers_transmission_0(layers_44));
        way_5.direction_21 = through_direction_0(_S434.normal_1, layers_44, u_18);
        way_5.crossed_0 = ((layers_44.thickness_0) > 0.0f);
    }
    else
    {
        way_5.direction_21 = reflect(- v_50, _S434.normal_1);
    }
    way_5.origin_9 = ray_start_0(_S434, way_5.direction_21);
    return way_5;
}

fn TracedSegment_x24init_0( origin_10 : vec3<f32>,  tmin_3 : f32,  direction_22 : vec3<f32>,  tmax_4 : f32,  cone_6 : RayCone_0,  blends_4 : u32) -> TracedSegment_0
{
    var _S436 : TracedSegment_0;
    _S436.origin_0 = origin_10;
    _S436.tmin_0 = tmin_3;
    _S436.direction_1 = direction_22;
    _S436.tmax_0 = tmax_4;
    _S436.cone_0 = cone_6;
    _S436.blends_1 = blends_4;
    return _S436;
}

fn ray_trace_pixel_0( pixel_6 : vec2<u32>) -> vec4<f32>
{
    var color_5 : vec3<f32>;
    var _S437 : vec2<f32> = vec2<f32>(pixel_6) + vec2<f32>(0.5f);
    var eye_2 : TraceRay_0 = pixel_ray_0(_S437);
    eye_2.blends_2 = u32(2);
    var _S438 : RayCone_0 = pixel_cone_0(CameraRay_x24init_0(eye_2.origin_1, eye_2.direction_8, eye_2.tmax_1), _S437, traceFrame_0.cloud_shadow_gate_0.w);
    var _S439 : Fog_0 = fog_unpack_0();
    var _S440 : f32 = (f32(bayer_rank_0(pixel_6)) + 0.5f) / 64.0f;
    var _S441 : vec3<f32> = vec3<f32>(0.0f);
    var rays_0 : u32 = u32(1);
    var depth_3 : f32 = 0.0f;
    var i_8 : u32 = u32(0);
    var color_6 : vec3<f32> = _S441;
    loop
    {
        if((i_8 < rays_0))
        {
        }
        else
        {
            break;
        }
        var ray_24 : TraceRay_0 = eye_2;
        var _S442 : vec3<f32> = vec3<f32>(1.0f);
        var air_1 : vec3<f32> = _S441;
        var cone_7 : RayCone_0 = _S438;
        var medium_4 : vec3<f32> = _S441;
        var walked_0 : f32 = 0.0f;
        var shared_1 : bool = true;
        var depth_4 : f32 = depth_3;
        var rays_1 : u32 = rays_0;
        var layer_0 : u32 = u32(0);
        var left_5 : vec3<f32> = _S442;
        var color_7 : vec3<f32> = color_6;
        loop
        {
            if((layer_0 < u32(8)))
            {
            }
            else
            {
                depth_3 = depth_4;
                color_5 = color_7;
                break;
            }
            var hit_9 : TraceHit_0 = trace_closest_0(ray_24);
            if((hit_9.instance_3) == u32(4294967295))
            {
                if((layer_0 > u32(0)))
                {
                    color_5 = color_7 + left_5 * max(sky_behind_glass_0(_S439, ray_24.direction_8) - air_1, _S441);
                }
                else
                {
                    color_5 = color_7;
                }
                depth_3 = depth_4;
                break;
            }
            var _S443 : TracedSurface_0 = shade_hit_0(ray_24, hit_9, cone_7);
            var s_28 : TracedSurface_0 = _S443;
            var left_6 : vec3<f32> = left_5 * body_left_0(medium_4, hit_9.t_2 - walked_0);
            var glass_2 : bool = looks_through_0(_S443);
            var _S444 : bool;
            if(glass_2)
            {
                _S444 = true;
            }
            else
            {
                _S444 = (layer_0 + u32(1)) == u32(8);
            }
            var covered_0 : f32;
            if(_S444)
            {
                covered_0 = 1.0f;
            }
            else
            {
                covered_0 = s_28.coverage_0;
            }
            var energy_34 : vec2<f32> = toward_eye_0(&(s_28), - ray_24.direction_8);
            var _S445 : bool;
            if(((s_28.layers_0.bend_0) >= 1.0f))
            {
                if(i_8 == u32(0))
                {
                    _S445 = true;
                }
                else
                {
                    _S445 = !shared_1;
                }
            }
            else
            {
                _S445 = false;
            }
            if(_S445)
            {
                color_5 = color_7 + left_6 * vec3<f32>(covered_0) * max(seen_at_0(_S439, ray_traced_light_0(s_28, - ray_24.direction_8, energy_34, pixel_6), s_28.position_1) - air_1, _S441);
            }
            else
            {
                color_5 = color_7;
            }
            var depth_5 : f32;
            var shared_2 : bool;
            if(i_8 == u32(0))
            {
                if(!glass_2)
                {
                    shared_2 = (covered_0 > 0.5f);
                }
                else
                {
                    shared_2 = false;
                }
                var _S446 : bool;
                if(shared_2)
                {
                    _S446 = (depth_4 <= 9.99999971718068537e-10f);
                }
                else
                {
                    _S446 = false;
                }
                if(_S446)
                {
                    depth_5 = ndc_depth_0(ray_24, hit_9);
                }
                else
                {
                    depth_5 = 9.99999971718068537e-10f;
                }
                depth_5 = max(depth_4, depth_5);
            }
            else
            {
                depth_5 = depth_4;
            }
            var rays_2 : u32;
            if(!glass_2)
            {
                var left_7 : vec3<f32> = left_6 * vec3<f32>((1.0f - covered_0));
                if(covered_0 == 1.0f)
                {
                    depth_3 = depth_5;
                    break;
                }
                ray_24.tmin_1 = behind_blend_0(hit_9.t_2);
                walked_0 = hit_9.t_2;
                rays_2 = rays_1;
                left_5 = left_7;
                var _S447 : u32 = layer_0 + u32(1);
                depth_4 = depth_5;
                rays_1 = rays_2;
                layer_0 = _S447;
                color_7 = color_5;
                continue;
            }
            var left_8 : vec3<f32>;
            if(shared_1)
            {
                if(((s_28.layers_0.through_alpha_0) > 0.0f))
                {
                    rays_2 = u32(8);
                }
                else
                {
                    rays_2 = u32(1);
                }
                var left_9 : vec3<f32> = left_6 / vec3<f32>(f32(rays_2));
                shared_2 = false;
                left_8 = left_9;
            }
            else
            {
                shared_2 = shared_1;
                rays_2 = rays_1;
                left_8 = left_6;
            }
            var _S448 : vec3<f32> = seen_at_0(_S439, _S441, s_28.position_1);
            var way_6 : GlassWay_0 = behind_glass_0(s_28, - ray_24.direction_8, energy_34, glass_draw_0(i_8, _S440));
            var left_10 : vec3<f32> = left_8 * way_6.left_4;
            var _S449 : vec3<f32>;
            if(way_6.crossed_0)
            {
                _S449 = way_6.absorption_5;
            }
            else
            {
                _S449 = medium_4;
            }
            var cone_8 : RayCone_0 = bounced_cone_0(cone_7, hit_9.t_2, 9.99999995904e+11f);
            var next_2 : TracedSegment_0 = TracedSegment_x24init_0(way_6.origin_9, 0.0010000000474974513f, way_6.direction_21, 10000.0f, cone_8, u32(2));
            var ray_25 : TraceRay_0;
            ray_25.origin_1 = next_2.origin_0;
            ray_25.tmin_1 = next_2.tmin_0;
            ray_25.direction_8 = next_2.direction_1;
            ray_25.tmax_1 = next_2.tmax_0;
            ray_25.blends_2 = next_2.blends_1;
            ray_24 = ray_25;
            air_1 = _S448;
            cone_7 = cone_8;
            medium_4 = _S449;
            walked_0 = 0.0f;
            shared_1 = shared_2;
            left_5 = left_10;
            var _S447 : u32 = layer_0 + u32(1);
            depth_4 = depth_5;
            rays_1 = rays_2;
            layer_0 = _S447;
            color_7 = color_5;
        }
        var _S450 : u32 = i_8 + u32(1);
        rays_0 = rays_1;
        i_8 = _S450;
        color_6 = color_5;
    }
    return vec4<f32>(color_6, depth_3);
}

fn pixel_index_0( pixel_7 : vec2<u32>) -> u32
{
    return pixel_7.y * traceFrame_0.size_0.x + pixel_7.x;
}

@compute
@workgroup_size(8, 8, 1)
fn cs_ray_trace(@builtin(global_invocation_id) id_0 : vec3<u32>)
{
    var pixel_8 : vec2<u32>;
    var _S451 : bool = tile_pixel_0(id_0.xy, &(pixel_8));
    if(!_S451)
    {
        return;
    }
    var traced_3 : vec4<f32> = ray_trace_pixel_0(pixel_8);
    traceAccumulation_0[pixel_index_0(pixel_8)] = vec4<f32>(hdr_safe_0(traced_3.xyz), traced_3.w);
    return;
}

fn no_depth_0() -> PathDepth_0
{
    var d_7 : PathDepth_0;
    d_7.wanted_0 = false;
    var _S452 : vec3<f32> = vec3<f32>(0.0f);
    d_7.ray_13.origin_0 = _S452;
    d_7.ray_13.tmin_0 = 0.0f;
    d_7.ray_13.direction_1 = vec3<f32>(0.0f, 0.0f, 1.0f);
    d_7.ray_13.tmax_0 = 0.0f;
    d_7.ray_13.cone_0.width_0 = 0.0f;
    d_7.ray_13.cone_0.spread_0 = 0.0f;
    d_7.ray_13.blends_1 = u32(1);
    d_7.hit_6 = false;
    d_7.position_15 = _S452;
    d_7.albedo_19 = vec3<f32>(1.0f);
    d_7.normal_14 = _S452;
    return d_7;
}

fn camera_segment_0( pixel_9 : vec2<f32>) -> TracedSegment_0
{
    var ray_26 : CameraRay_0 = camera_ray_through_pixel_0(mat4x4<f32>(traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(3)]), pixel_9, vec2<f32>(traceFrame_0.size_0.xy));
    return TracedSegment_x24init_0(ray_26.origin_7, 0.0f, ray_26.direction_19, ray_26.length_1, pixel_cone_0(ray_26, pixel_9, 0.25f), u32(1));
}

struct DenoiseSurface_0
{
     position_23 : vec3<f32>,
     normal_16 : vec3<f32>,
     distance_11 : f32,
     hit_10 : bool,
     whole_0 : f32,
};

fn denoise_surface_0( clip_to_world_2 : mat4x4<f32>,  ndc_1 : vec2<f32>,  depth_6 : f32,  normal_17 : vec3<f32>) -> DenoiseSurface_0
{
    var at_8 : vec4<f32> = (((vec4<f32>(ndc_1, depth_6, 1.0f)) * (clip_to_world_2)));
    var o_22 : DenoiseSurface_0;
    var _S453 : f32 = at_8.w;
    o_22.position_23 = at_8.xyz / vec3<f32>(_S453);
    o_22.normal_16 = normal_17;
    o_22.distance_11 = 1.0f / _S453;
    o_22.hit_10 = depth_6 != 0.0f;
    o_22.whole_0 = 1.0f;
    return o_22;
}

struct DenoiseGuide_0
{
     albedo_24 : vec4<f32>,
     normal_18 : vec4<f32>,
};

fn denoise_no_guide_0() -> DenoiseGuide_0
{
    var o_23 : DenoiseGuide_0;
    var _S454 : vec4<f32> = vec4<f32>(0.0f);
    o_23.albedo_24 = _S454;
    o_23.normal_18 = _S454;
    return o_23;
}

fn PathRng_x24init_0( seed_2 : u32,  index_16 : u32,  dimension_1 : u32) -> PathRng_0
{
    var _S455 : PathRng_0;
    _S455.seed_0 = seed_2;
    _S455.index_7 = index_16;
    _S455.dimension_0 = dimension_1;
    return _S455;
}

fn path_rng_seed_0( pixel_index_1 : u32,  stream_0 : u32) -> PathRng_0
{
    return PathRng_x24init_0(mix_bits_0(pixel_index_1), stream_0, u32(0));
}

fn thin_lens_ray_0( clip_to_world_3 : mat4x4<f32>,  pinhole_0 : CameraRay_0,  radius_1 : f32,  focus_0 : f32,  u_19 : vec2<f32>) -> CameraRay_0
{
    var right_0 : vec3<f32> = normalize(camera_ray_0(clip_to_world_3, vec2<f32>(1.0f, 0.0f)).origin_7 - camera_ray_0(clip_to_world_3, vec2<f32>(-1.0f, 0.0f)).origin_7);
    var up_1 : vec3<f32> = normalize(camera_ray_0(clip_to_world_3, vec2<f32>(0.0f, 1.0f)).origin_7 - camera_ray_0(clip_to_world_3, vec2<f32>(0.0f, -1.0f)).origin_7);
    var axis_5 : vec3<f32> = cross(right_0, up_1);
    var at_9 : vec2<f32> = unit_disk_point_0(u_19) * vec2<f32>(radius_1);
    var along_7 : f32 = abs(dot(pinhole_0.direction_19, axis_5));
    var offset_2 : vec3<f32> = right_0 * vec3<f32>(at_9.x) + up_1 * vec3<f32>(at_9.y);
    var ray_27 : CameraRay_0;
    ray_27.origin_7 = pinhole_0.origin_7 + offset_2;
    var _S456 : vec3<f32> = normalize(pinhole_0.direction_19 * vec3<f32>((focus_0 / along_7)) - offset_2);
    ray_27.direction_19 = _S456;
    ray_27.length_1 = pinhole_0.length_1 * along_7 / abs(dot(_S456, axis_5));
    return ray_27;
}

fn trace_pixel_path_0( pixel_10 : vec2<u32>,  rng_13 : ptr<function, PathRng_0>,  depth_7 : ptr<function, PathDepth_0>) -> vec3<f32>
{
    var jitter_0 : vec2<f32> = rng_next_pair_0(&((*rng_13)));
    var camera_2 : TracedSegment_0 = camera_segment_0(vec2<f32>(pixel_10) + jitter_0);
    var lens_0 : vec2<f32> = traceFrame_0.cloud_shadow_gate_0.yz;
    var _S457 : f32 = lens_0.x;
    if((_S457 > 0.0f))
    {
        var ray_28 : CameraRay_0 = CameraRay_x24init_0(camera_2.origin_0, camera_2.direction_1, camera_2.tmax_0);
        var _S458 : mat4x4<f32> = mat4x4<f32>(traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(3)]);
        var _S459 : f32 = lens_0.y;
        var _S460 : vec2<f32> = rng_next_pair_0(&((*rng_13)));
        var ray_29 : CameraRay_0 = thin_lens_ray_0(_S458, ray_28, _S457, _S459, _S460);
        camera_2.origin_0 = ray_29.origin_7;
        camera_2.direction_1 = ray_29.direction_19;
        camera_2.tmax_0 = ray_29.length_1;
    }
    var _S461 : vec3<f32> = trace_path_0(camera_2, traceFrame_0.size_0.z, &((*rng_13)), &((*depth_7)));
    return _S461;
}

fn clamp_sample_0( radiance_12 : vec3<f32>,  limit_0 : f32) -> vec3<f32>
{
    var _S462 : f32 = max(radiance_12.x, max(radiance_12.y, radiance_12.z));
    var _S463 : bool;
    if((limit_0 > 0.0f))
    {
        _S463 = (_S462 > limit_0);
    }
    else
    {
        _S463 = false;
    }
    var _S464 : vec3<f32>;
    if(_S463)
    {
        _S464 = radiance_12 * vec3<f32>((limit_0 / _S462));
    }
    else
    {
        _S464 = radiance_12;
    }
    return _S464;
}

fn denoise_light_0( radiance_13 : vec3<f32>,  albedo_25 : vec3<f32>) -> vec3<f32>
{
    return radiance_13 / max(albedo_25, vec3<f32>(0.019999999552965164f));
}

fn denoise_luma_0( light_10 : vec3<f32>) -> f32
{
    return dot(light_10, vec3<f32>(0.2125999927520752f, 0.71520000696182251f, 0.072200000286102295f));
}

fn denoise_added_0( sum_2 : DenoiseGuide_0,  radiance_14 : vec3<f32>,  albedo_26 : vec3<f32>,  normal_19 : vec3<f32>) -> DenoiseGuide_0
{
    var _S465 : DenoiseGuide_0 = sum_2;
    var luma_0 : f32 = denoise_luma_0(denoise_light_0(radiance_14, albedo_26));
    _S465.albedo_24 = _S465.albedo_24 + vec4<f32>(albedo_26, luma_0 * luma_0);
    _S465.normal_18 = _S465.normal_18 + vec4<f32>(normal_19, luma_0);
    return _S465;
}

fn probe_depth_0( depth_8 : PathDepth_0) -> f32
{
    var clip_1 : vec4<f32> = (((vec4<f32>(depth_8.position_15, 1.0f)) * (mat4x4<f32>(traceFrame_0.view_proj_0.data_0[i32(0)][i32(0)], traceFrame_0.view_proj_0.data_0[i32(1)][i32(0)], traceFrame_0.view_proj_0.data_0[i32(2)][i32(0)], traceFrame_0.view_proj_0.data_0[i32(3)][i32(0)], traceFrame_0.view_proj_0.data_0[i32(0)][i32(1)], traceFrame_0.view_proj_0.data_0[i32(1)][i32(1)], traceFrame_0.view_proj_0.data_0[i32(2)][i32(1)], traceFrame_0.view_proj_0.data_0[i32(3)][i32(1)], traceFrame_0.view_proj_0.data_0[i32(0)][i32(2)], traceFrame_0.view_proj_0.data_0[i32(1)][i32(2)], traceFrame_0.view_proj_0.data_0[i32(2)][i32(2)], traceFrame_0.view_proj_0.data_0[i32(3)][i32(2)], traceFrame_0.view_proj_0.data_0[i32(0)][i32(3)], traceFrame_0.view_proj_0.data_0[i32(1)][i32(3)], traceFrame_0.view_proj_0.data_0[i32(2)][i32(3)], traceFrame_0.view_proj_0.data_0[i32(3)][i32(3)]))));
    var _S466 : f32;
    if(depth_8.hit_6)
    {
        _S466 = saturate(clip_1.z / clip_1.w);
    }
    else
    {
        _S466 = 0.0f;
    }
    return _S466;
}

fn DenoiseGuide_x24init_0( albedo_27 : vec4<f32>,  normal_20 : vec4<f32>) -> DenoiseGuide_0
{
    var _S467 : DenoiseGuide_0;
    _S467.albedo_24 = albedo_27;
    _S467.normal_18 = normal_20;
    return _S467;
}

fn denoise_averaged_0( mean_1 : DenoiseGuide_0,  held_0 : f32,  sum_3 : DenoiseGuide_0,  added_0 : f32) -> DenoiseGuide_0
{
    var _S468 : DenoiseGuide_0 = sum_3;
    if((held_0 > 0.0f))
    {
        var _S469 : vec4<f32> = vec4<f32>(held_0);
        _S468.albedo_24 = _S468.albedo_24 + mean_1.albedo_24 * _S469;
        _S468.normal_18 = _S468.normal_18 + mean_1.normal_18 * _S469;
    }
    var _S470 : vec4<f32> = vec4<f32>((held_0 + added_0));
    _S468.albedo_24 = _S468.albedo_24 / _S470;
    _S468.normal_18 = _S468.normal_18 / _S470;
    return _S468;
}

@compute
@workgroup_size(8, 8, 1)
fn cs_path_trace(@builtin(global_invocation_id) id_1 : vec3<u32>)
{
    var pixel_11 : vec2<u32>;
    var _S471 : bool = tile_pixel_0(id_1.xy, &(pixel_11));
    if(!_S471)
    {
        return;
    }
    var index_17 : u32 = pixel_index_0(pixel_11);
    var probe_0 : PathDepth_0 = no_depth_0();
    var _S472 : bool = (traceTile_0.samples_0.x) == u32(0);
    probe_0.wanted_0 = _S472;
    var _S473 : vec2<f32> = vec2<f32>(0.5f);
    probe_0.ray_13 = camera_segment_0(vec2<f32>(pixel_11) + _S473);
    if(!_S472)
    {
        var middle_2 : DenoiseSurface_0 = denoise_surface_0(mat4x4<f32>(traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(3)]), fullscreen_uv_to_ndc_0((vec2<f32>(pixel_11) + _S473) / vec2<f32>(traceFrame_0.size_0.xy)), traceAccumulation_0[index_17].w, vec3<f32>(0.0f));
        probe_0.hit_6 = middle_2.hit_10;
        probe_0.position_15 = middle_2.position_23;
    }
    var _S474 : vec3<f32> = vec3<f32>(0.0f);
    var _S475 : u32 = max(traceFrame_0.size_0.w, u32(1)) - u32(1) + traceTile_0.samples_0.z;
    var seen_8 : DenoiseGuide_0 = denoise_no_guide_0();
    var i_9 : u32 = u32(0);
    var sum_4 : vec3<f32> = _S474;
    loop
    {
        if((i_9 < (traceTile_0.samples_0.y)))
        {
        }
        else
        {
            break;
        }
        var rng_14 : PathRng_0 = path_rng_seed_0(index_17, _S475 + i_9);
        var _S476 : vec3<f32> = trace_pixel_path_0(pixel_11, &(rng_14), &(probe_0));
        var path_0 : vec3<f32> = clamp_sample_0(hdr_safe_0(_S476), (bitcast<f32>((traceTile_0.samples_0.w))));
        var sum_5 : vec3<f32> = sum_4 + path_0;
        var _S477 : DenoiseGuide_0 = denoise_added_0(seen_8, path_0, probe_0.albedo_19, probe_0.normal_14);
        probe_0.wanted_0 = false;
        var _S478 : u32 = i_9 + u32(1);
        seen_8 = _S477;
        i_9 = _S478;
        sum_4 = sum_5;
    }
    var before_0 : f32 = f32(traceTile_0.samples_0.z);
    var held_1 : vec4<f32> = traceAccumulation_0[index_17];
    var previous_0 : vec3<f32>;
    if(((traceTile_0.samples_0.z) > u32(0)))
    {
        previous_0 = held_1.xyz;
    }
    else
    {
        previous_0 = _S474;
    }
    var depth_9 : f32;
    if((traceTile_0.samples_0.x) == u32(0))
    {
        depth_9 = probe_depth_0(probe_0);
    }
    else
    {
        depth_9 = held_1.w;
    }
    var added_1 : f32 = f32(traceTile_0.samples_0.y);
    traceAccumulation_0[index_17] = vec4<f32>((previous_0 * vec3<f32>(before_0) + sum_4) / vec3<f32>((before_0 + added_1)), depth_9);
    if((traceFrame_0.size_0.w) == u32(0))
    {
        return;
    }
    var pixels_0 : u32 = traceFrame_0.size_0.x * traceFrame_0.size_0.y;
    var _S479 : u32 = index_17 + pixels_0;
    var _S480 : u32 = index_17 + u32(2) * pixels_0;
    var guide_0 : DenoiseGuide_0 = denoise_averaged_0(DenoiseGuide_x24init_0(traceAccumulation_0[_S479], traceAccumulation_0[_S480]), before_0, seen_8, added_1);
    traceAccumulation_0[_S479] = guide_0.albedo_24;
    traceAccumulation_0[_S480] = guide_0.normal_18;
    return;
}

