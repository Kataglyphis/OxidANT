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

@binding(1) @group(2) var tracerSkybox_0 : texture_cube<f32>;

@binding(5) @group(2) var tracerIblSampler_0 : sampler;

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

fn surface_reflectance_0( albedo_1 : vec3<f32>,  metallic_1 : f32,  dielectric_1 : vec4<f32>) -> vec4<f32>
{
    return mix(dielectric_1, vec4<f32>(albedo_1, 1.0f), vec4<f32>(metallic_1));
}

fn hit_reflectance_0( s_1 : TracedSurface_0) -> vec4<f32>
{
    return surface_reflectance_0(s_1.albedo_0, s_1.metallic_0, s_1.dielectric_0);
}

struct Bounce_0
{
     direction_2 : vec3<f32>,
     weight_0 : vec3<f32>,
     pdf_1 : f32,
};

fn has_sheen_0( layers_1 : SurfaceLayers_0) -> bool
{
    return ((max(layers_1.sheen_0.x, max(layers_1.sheen_0.y, layers_1.sheen_0.z))) > 0.0f);
}

fn has_layers_0( layers_2 : SurfaceLayers_0) -> bool
{
    var _S34 : bool;
    if(((layers_2.coat_0) > 0.0f))
    {
        _S34 = true;
    }
    else
    {
        _S34 = has_sheen_0(layers_2);
    }
    if(_S34)
    {
        _S34 = true;
    }
    else
    {
        _S34 = ((layers_2.anisotropy_0) > 0.0f);
    }
    return _S34;
}

fn fresnel_schlick_0( cos_theta_0 : f32,  reflectance_0 : vec4<f32>) -> vec3<f32>
{
    var _S35 : vec3<f32> = reflectance_0.xyz;
    return _S35 + (vec3<f32>(reflectance_0.w) - _S35) * vec3<f32>(pow(clamp(1.0f - cos_theta_0, 0.0f, 1.0f), 5.0f));
}

fn specular_lobe_probability_0( albedo_2 : vec3<f32>,  metallic_2 : f32,  reflectance_1 : vec4<f32>,  n_dot_v_0 : f32) -> f32
{
    const LUMA_0 : vec3<f32> = vec3<f32>(0.2125999927520752f, 0.71520000696182251f, 0.072200000286102295f);
    var fresnel_0 : vec3<f32> = fresnel_schlick_0(n_dot_v_0, reflectance_1);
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
    var _S36 : f32 = max(roughness_1, 0.045000001788139343f);
    return _S36 * _S36 / 2.0f;
}

fn distribution_ggx_0( n_dot_h_1 : f32,  roughness_2 : f32) -> f32
{
    var _S37 : f32 = max(roughness_2, 0.045000001788139343f);
    var a_2 : f32 = _S37 * _S37;
    var a2_1 : f32 = a_2 * a_2;
    var denom_0 : f32 = n_dot_h_1 * n_dot_h_1 * (a2_1 - 1.0f) + 1.0f;
    return a2_1 / (3.1415927410125732f * max(denom_0 * denom_0, 9.99999968265522539e-21f));
}

fn geometry_smith_k_0( n_dot_v_2 : f32,  n_dot_l_0 : f32,  k_0 : f32) -> f32
{
    var _S38 : f32 = 1.0f - k_0;
    return n_dot_v_2 / max(n_dot_v_2 * _S38 + k_0, 9.99999997475242708e-07f) * (n_dot_l_0 / max(n_dot_l_0 * _S38 + k_0, 9.99999997475242708e-07f));
}

fn ggx_single_scatter_0( n_dot_v_3 : f32,  n_dot_l_1 : f32,  n_dot_h_2 : f32,  h_dot_v_0 : f32,  roughness_3 : f32,  reflectance_2 : vec4<f32>,  k_1 : f32) -> vec3<f32>
{
    return vec3<f32>((distribution_ggx_0(n_dot_h_2, roughness_3) * geometry_smith_k_0(n_dot_v_3, n_dot_l_1, k_1))) * fresnel_schlick_0(h_dot_v_0, reflectance_2) / vec3<f32>(max(4.0f * n_dot_v_3 * n_dot_l_1, 9.99999997475242708e-07f));
}

fn multiscatter_gain_0( energy_0 : vec2<f32>,  reflectance_3 : vec4<f32>) -> vec3<f32>
{
    return vec3<f32>(1.0f) + reflectance_3.xyz * vec3<f32>((1.0f / max(energy_0.x + energy_0.y, 0.0010000000474974513f) - 1.0f));
}

fn specular_albedo_0( energy_1 : vec2<f32>,  reflectance_4 : vec4<f32>) -> vec3<f32>
{
    return multiscatter_gain_0(energy_1, reflectance_4) * (reflectance_4.xyz * vec3<f32>(energy_1.x) + vec3<f32>((reflectance_4.w * energy_1.y)));
}

fn lambert_diffuse_0( albedo_3 : vec3<f32>) -> vec3<f32>
{
    return albedo_3 / vec3<f32>(3.1415927410125732f);
}

fn brdf_smith_k_0( n_0 : vec3<f32>,  v_0 : vec3<f32>,  l_1 : vec3<f32>,  albedo_4 : vec3<f32>,  metallic_3 : f32,  roughness_4 : f32,  reflectance_5 : vec4<f32>,  radiance_1 : vec3<f32>,  k_2 : f32,  energy_2 : vec2<f32>) -> vec3<f32>
{
    var h_1 : vec3<f32> = normalize(l_1 + v_0);
    var _S39 : f32 = max(dot(n_0, l_1), 0.0f);
    return (saturate(vec3<f32>(1.0f) - specular_albedo_0(energy_2, reflectance_5)) * vec3<f32>((1.0f - metallic_3)) * lambert_diffuse_0(albedo_4) + multiscatter_gain_0(energy_2, reflectance_5) * ggx_single_scatter_0(max(dot(n_0, v_0), 9.9999997473787516e-05f), _S39, max(dot(n_0, h_1), 0.0f), max(dot(h_1, v_0), 0.0f), max(roughness_4, 0.045000001788139343f), reflectance_5, k_2)) * radiance_1 * vec3<f32>(_S39);
}

fn brdf_sampled_0( n_1 : vec3<f32>,  v_1 : vec3<f32>,  l_2 : vec3<f32>,  albedo_5 : vec3<f32>,  metallic_4 : f32,  roughness_5 : f32,  reflectance_6 : vec4<f32>,  energy_3 : vec2<f32>) -> vec3<f32>
{
    return brdf_smith_k_0(n_1, v_1, l_2, albedo_5, metallic_4, roughness_5, reflectance_6, vec3<f32>(1.0f), smith_k_sampled_0(roughness_5), energy_3);
}

fn bounce_towards_0( direction_3 : vec3<f32>,  n_2 : vec3<f32>,  face_normal_1 : vec3<f32>,  v_2 : vec3<f32>,  albedo_6 : vec3<f32>,  metallic_5 : f32,  roughness_6 : f32,  reflectance_7 : vec4<f32>,  energy_4 : vec2<f32>) -> Bounce_0
{
    var o_3 : Bounce_0;
    var _S40 : vec3<f32> = normalize(direction_3);
    o_3.direction_2 = _S40;
    o_3.weight_0 = vec3<f32>(0.0f);
    o_3.pdf_1 = 0.0f;
    var n_dot_l_2 : f32 = dot(n_2, _S40);
    var _S41 : bool;
    if((n_dot_l_2 <= 0.0f))
    {
        _S41 = true;
    }
    else
    {
        _S41 = ((dot(face_normal_1, o_3.direction_2)) <= 0.0f);
    }
    if(_S41)
    {
        return o_3;
    }
    var _S42 : f32 = max(dot(n_2, v_2), 9.9999997473787516e-05f);
    var specular_1 : f32 = specular_lobe_probability_0(albedo_6, metallic_5, reflectance_7, _S42);
    var _S43 : f32 = specular_1 * ggx_visible_normal_pdf_0(_S42, max(dot(n_2, normalize(v_2 + o_3.direction_2)), 0.0f), roughness_6 * roughness_6) + (1.0f - specular_1) * n_dot_l_2 / 3.1415927410125732f;
    o_3.pdf_1 = _S43;
    o_3.weight_0 = brdf_sampled_0(n_2, v_2, o_3.direction_2, albedo_6, metallic_5, roughness_6, reflectance_7, energy_4) / vec3<f32>(max(_S43, 9.99999997475242708e-07f));
    return o_3;
}

fn layers_face_0( layers_3 : SurfaceLayers_0,  n_3 : vec3<f32>,  l_3 : vec3<f32>) -> bool
{
    var _S44 : bool;
    if(((dot(n_3, l_3)) > 0.0f))
    {
        _S44 = true;
    }
    else
    {
        if(((layers_3.coat_0) > 0.0f))
        {
            _S44 = ((dot(layers_3.coat_normal_0, l_3)) > 0.0f);
        }
        else
        {
            _S44 = false;
        }
    }
    return _S44;
}

fn coat_albedo_0( layers_4 : SurfaceLayers_0) -> f32
{
    return layers_4.coat_0 * specular_albedo_0(layers_4.coat_energy_0, vec4<f32>(0.039999999105930328f, 0.039999999105930328f, 0.039999999105930328f, 1.0f)).x;
}

fn coat_transmission_0( layers_5 : SurfaceLayers_0) -> f32
{
    return 1.0f - coat_albedo_0(layers_5);
}

fn sheen_albedo_0( layers_6 : SurfaceLayers_0) -> vec3<f32>
{
    return layers_6.sheen_0 * vec3<f32>(min(layers_6.sheen_seen_0, 1.0f));
}

fn sheen_transmission_0( layers_7 : SurfaceLayers_0) -> f32
{
    var kept_1 : vec3<f32> = sheen_albedo_0(layers_7);
    return 1.0f - max(kept_1.x, max(kept_1.y, kept_1.z));
}

fn layers_transmission_0( layers_8 : SurfaceLayers_0) -> f32
{
    return coat_transmission_0(layers_8) * sheen_transmission_0(layers_8);
}

fn layered_chances_0( albedo_7 : vec3<f32>,  metallic_6 : f32,  reflectance_8 : vec4<f32>,  energy_5 : vec2<f32>,  layers_9 : SurfaceLayers_0) -> vec4<f32>
{
    const LUMA_1 : vec3<f32> = vec3<f32>(0.2125999927520752f, 0.71520000696182251f, 0.072200000286102295f);
    var mirrored_0 : vec3<f32> = specular_albedo_0(energy_5, reflectance_8);
    var under_all_0 : f32 = layers_transmission_0(layers_9);
    var _S45 : f32 = coat_albedo_0(layers_9);
    var _S46 : f32 = under_all_0 * dot(mirrored_0, LUMA_1);
    var _S47 : f32 = under_all_0 * dot(saturate(vec3<f32>(1.0f) - mirrored_0) * vec3<f32>((1.0f - metallic_6)) * albedo_7, LUMA_1);
    var _S48 : f32 = coat_transmission_0(layers_9) * dot(sheen_albedo_0(layers_9), LUMA_1);
    var _S49 : f32;
    if((_S45 > 0.0f))
    {
        _S49 = max(_S45, 0.10000000149011612f);
    }
    else
    {
        _S49 = 0.0f;
    }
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
    return vec4<f32>(_S49, _S50, _S51, _S52) / vec4<f32>((_S49 + _S50 + _S51 + _S52));
}

fn stretched_frame_0( n_4 : vec3<f32>,  stretch_1 : vec3<f32>,  direction_4 : vec3<f32>) -> vec3<f32>
{
    return vec3<f32>(dot(direction_4, stretch_1), dot(direction_4, cross(n_4, stretch_1)), dot(direction_4, n_4));
}

fn stretched_distribution_0( h_2 : vec3<f32>,  alpha_1 : vec2<f32>) -> f32
{
    var slope_0 : vec2<f32> = h_2.xy / alpha_1;
    var _S53 : f32 = h_2.z;
    var d_1 : f32 = dot(slope_0, slope_0) + _S53 * _S53;
    return 1.0f / (3.1415927410125732f * alpha_1.x * alpha_1.y * d_1 * d_1);
}

fn stretched_pdf_0( v_3 : vec3<f32>,  h_3 : vec3<f32>,  alpha_2 : vec2<f32>) -> f32
{
    var aside_0 : vec2<f32> = alpha_2 * v_3.xy;
    var _S54 : f32 = max(v_3.z, 9.9999997473787516e-05f);
    return stretched_distribution_0(h_3, alpha_2) / (2.0f * (_S54 + sqrt(dot(aside_0, aside_0) + _S54 * _S54)));
}

fn base_pdf_0( n_5 : vec3<f32>,  v_4 : vec3<f32>,  h_4 : vec3<f32>,  roughness_7 : f32,  layers_10 : SurfaceLayers_0) -> f32
{
    if(((layers_10.anisotropy_0) > 0.0f))
    {
        return stretched_pdf_0(stretched_frame_0(n_5, layers_10.stretch_0, v_4), stretched_frame_0(n_5, layers_10.stretch_0, h_4), layers_10.stretch_alpha_0);
    }
    return ggx_visible_normal_pdf_0(max(dot(n_5, v_4), 9.9999997473787516e-05f), max(dot(n_5, h_4), 0.0f), roughness_7 * roughness_7);
}

fn layered_pdf_0( n_6 : vec3<f32>,  v_5 : vec3<f32>,  l_4 : vec3<f32>,  roughness_8 : f32,  layers_11 : SurfaceLayers_0,  chances_0 : vec4<f32>) -> f32
{
    var h_5 : vec3<f32> = normalize(v_5 + l_4);
    var mirrored_1 : f32;
    if(((dot(n_6, h_5)) > 0.0f))
    {
        mirrored_1 = chances_0.y * base_pdf_0(n_6, v_5, h_5, roughness_8, layers_11);
    }
    else
    {
        mirrored_1 = 0.0f;
    }
    var _S55 : f32 = dot(n_6, l_4);
    var pdf_2 : f32 = mirrored_1 + chances_0.z * max(_S55, 0.0f) / 3.1415927410125732f;
    var pdf_3 : f32;
    if((_S55 > 0.0f))
    {
        pdf_3 = pdf_2 + chances_0.w / 6.2831854820251465f;
    }
    else
    {
        pdf_3 = pdf_2;
    }
    var _S56 : f32 = chances_0.x;
    var _S57 : bool;
    if((_S56 > 0.0f))
    {
        _S57 = ((dot(layers_11.coat_normal_0, h_5)) > 0.0f);
    }
    else
    {
        _S57 = false;
    }
    if(_S57)
    {
        var _S58 : f32 = layers_11.coat_roughness_0;
        pdf_3 = pdf_3 + _S56 * ggx_visible_normal_pdf_0(max(dot(layers_11.coat_normal_0, v_5), 9.9999997473787516e-05f), max(dot(layers_11.coat_normal_0, h_5), 0.0f), _S58 * _S58);
    }
    return pdf_3;
}

fn stretched_roughness_0( direction_5 : vec3<f32>,  alpha_3 : vec2<f32>) -> f32
{
    var _S59 : vec2<f32> = direction_5.xy;
    var squares_0 : vec2<f32> = _S59 * _S59;
    var aside_1 : f32 = squares_0.x + squares_0.y;
    var wide_0 : f32;
    if((aside_1 > 9.999999960041972e-13f))
    {
        wide_0 = dot(alpha_3 * alpha_3, squares_0) / aside_1;
    }
    else
    {
        wide_0 = alpha_3.x * alpha_3.y;
    }
    return sqrt(sqrt(wide_0));
}

fn smith_k_analytic_0( roughness_9 : f32) -> f32
{
    var r_0 : f32 = max(roughness_9, 0.045000001788139343f) + 1.0f;
    return r_0 * r_0 / 8.0f;
}

fn stretched_masking_0( direction_6 : vec3<f32>,  alpha_4 : vec2<f32>,  sampled_0 : bool) -> f32
{
    var roughness_10 : f32 = stretched_roughness_0(direction_6, alpha_4);
    var k_3 : f32;
    if(sampled_0)
    {
        k_3 = smith_k_sampled_0(roughness_10);
    }
    else
    {
        k_3 = smith_k_analytic_0(roughness_10);
    }
    var _S60 : f32 = max(direction_6.z, 9.9999997473787516e-05f);
    return _S60 / (_S60 * (1.0f - k_3) + k_3);
}

fn stretched_brdf_0( v_6 : vec3<f32>,  l_5 : vec3<f32>,  albedo_8 : vec3<f32>,  metallic_7 : f32,  alpha_5 : vec2<f32>,  reflectance_9 : vec4<f32>,  radiance_2 : vec3<f32>,  energy_6 : vec2<f32>,  sampled_1 : bool) -> vec3<f32>
{
    var _S61 : f32 = l_5.z;
    if((_S61 <= 0.0f))
    {
        return vec3<f32>(0.0f);
    }
    var h_6 : vec3<f32> = normalize(v_6 + l_5);
    return (saturate(vec3<f32>(1.0f) - specular_albedo_0(energy_6, reflectance_9)) * vec3<f32>((1.0f - metallic_7)) * lambert_diffuse_0(albedo_8) + multiscatter_gain_0(energy_6, reflectance_9) * fresnel_schlick_0(max(dot(h_6, v_6), 0.0f), reflectance_9) * vec3<f32>((stretched_distribution_0(h_6, alpha_5) * (stretched_masking_0(v_6, alpha_5, sampled_1) * stretched_masking_0(l_5, alpha_5, sampled_1)) / max(4.0f * max(v_6.z, 9.9999997473787516e-05f) * _S61, 9.99999997475242708e-07f)))) * radiance_2 * vec3<f32>(_S61);
}

fn base_brdf_0( n_7 : vec3<f32>,  v_7 : vec3<f32>,  l_6 : vec3<f32>,  albedo_9 : vec3<f32>,  metallic_8 : f32,  roughness_11 : f32,  reflectance_10 : vec4<f32>,  radiance_3 : vec3<f32>,  energy_7 : vec2<f32>,  layers_12 : SurfaceLayers_0,  sampled_2 : bool) -> vec3<f32>
{
    if(((layers_12.anisotropy_0) > 0.0f))
    {
        return stretched_brdf_0(stretched_frame_0(n_7, layers_12.stretch_0, v_7), stretched_frame_0(n_7, layers_12.stretch_0, l_6), albedo_9, metallic_8, layers_12.stretch_alpha_0, reflectance_10, radiance_3, energy_7, sampled_2);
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
    return brdf_smith_k_0(n_7, v_7, l_6, albedo_9, metallic_8, roughness_11, reflectance_10, radiance_3, k_4, energy_7);
}

fn sheen_hiding_0( cosine_0 : f32,  roughness_12 : f32) -> f32
{
    var smoothness_0 : f32 = 1.0f - roughness_12 * roughness_12;
    var t_0 : f32 = smoothness_0 * smoothness_0;
    var a_3 : f32 = mix(21.547300338745117f, 25.324499130249023f, t_0);
    var b_2 : f32 = mix(3.8298699855804443f, 3.324350118637085f, t_0);
    var c_2 : f32 = mix(0.19822999835014343f, 0.16800999641418457f, t_0);
    var d_2 : f32 = mix(-1.9775999784469604f, -1.2739299535751343f, t_0);
    var e_0 : f32 = mix(-4.3205399513244629f, -4.8596701622009277f, t_0);
    var x_8 : f32 = clamp(cosine_0, 9.9999997473787516e-05f, 1.0f);
    var _S62 : bool = (x_8 < 0.5f);
    var near_0 : f32;
    if(_S62)
    {
        near_0 = x_8;
    }
    else
    {
        near_0 = 1.0f - x_8;
    }
    var curve_0 : f32 = a_3 / (1.0f + b_2 * pow(max(near_0, 1.00000001168609742e-07f), c_2)) + d_2 * near_0 + e_0;
    if(_S62)
    {
        return exp(curve_0);
    }
    return exp(2.0f * (a_3 / (1.0f + b_2 * pow(0.5f, c_2)) + d_2 * 0.5f + e_0) - curve_0);
}

fn sheen_distribution_0( n_dot_h_3 : f32,  roughness_13 : f32) -> f32
{
    var power_0 : f32 = 1.0f / (roughness_13 * roughness_13);
    return (2.0f + power_0) * pow(max(1.0f - n_dot_h_3 * n_dot_h_3, 1.00000001168609742e-07f), 0.5f * power_0) / 6.2831854820251465f;
}

fn sheen_lobe_0( n_8 : vec3<f32>,  v_8 : vec3<f32>,  l_7 : vec3<f32>,  roughness_14 : f32) -> f32
{
    var n_dot_l_3 : f32 = dot(n_8, l_7);
    if((n_dot_l_3 <= 0.0f))
    {
        return 0.0f;
    }
    var _S63 : f32 = max(dot(n_8, v_8), 9.9999997473787516e-05f);
    return sheen_distribution_0(saturate(dot(n_8, normalize(v_8 + l_7))), roughness_14) / ((1.0f + sheen_hiding_0(_S63, roughness_14) + sheen_hiding_0(n_dot_l_3, roughness_14)) * 4.0f * _S63);
}

fn layered_brdf_0( n_9 : vec3<f32>,  v_9 : vec3<f32>,  l_8 : vec3<f32>,  albedo_10 : vec3<f32>,  metallic_9 : f32,  roughness_15 : f32,  reflectance_11 : vec4<f32>,  radiance_4 : vec3<f32>,  energy_8 : vec2<f32>,  layers_13 : SurfaceLayers_0,  sampled_3 : bool) -> vec3<f32>
{
    var below_0 : vec3<f32> = base_brdf_0(n_9, v_9, l_8, albedo_10, metallic_9, roughness_15, reflectance_11, radiance_4, energy_8, layers_13, sampled_3);
    var below_1 : vec3<f32>;
    if(has_sheen_0(layers_13))
    {
        below_1 = below_0 * vec3<f32>(sheen_transmission_0(layers_13)) + layers_13.sheen_0 * radiance_4 * vec3<f32>((sheen_lobe_0(n_9, v_9, l_8, layers_13.sheen_roughness_0) / max(layers_13.sheen_seen_0, 1.0f)));
    }
    else
    {
        below_1 = below_0;
    }
    if(((layers_13.coat_0) <= 0.0f))
    {
        return below_1;
    }
    var coat_k_0 : f32;
    if(sampled_3)
    {
        coat_k_0 = smith_k_sampled_0(layers_13.coat_roughness_0);
    }
    else
    {
        coat_k_0 = smith_k_analytic_0(layers_13.coat_roughness_0);
    }
    return below_1 * vec3<f32>(coat_transmission_0(layers_13)) + brdf_smith_k_0(layers_13.coat_normal_0, v_9, l_8, vec3<f32>(0.0f), 0.0f, layers_13.coat_roughness_0, vec4<f32>(0.039999999105930328f, 0.039999999105930328f, 0.039999999105930328f, 1.0f), radiance_4, coat_k_0, layers_13.coat_energy_0) * vec3<f32>(layers_13.coat_0);
}

fn layered_sampled_0( n_10 : vec3<f32>,  v_10 : vec3<f32>,  l_9 : vec3<f32>,  albedo_11 : vec3<f32>,  metallic_10 : f32,  roughness_16 : f32,  reflectance_12 : vec4<f32>,  energy_9 : vec2<f32>,  layers_14 : SurfaceLayers_0) -> vec3<f32>
{
    return layered_brdf_0(n_10, v_10, l_9, albedo_11, metallic_10, roughness_16, reflectance_12, vec3<f32>(1.0f), energy_9, layers_14, true);
}

fn layered_towards_0( direction_7 : vec3<f32>,  n_11 : vec3<f32>,  face_normal_2 : vec3<f32>,  v_11 : vec3<f32>,  albedo_12 : vec3<f32>,  metallic_11 : f32,  roughness_17 : f32,  reflectance_13 : vec4<f32>,  energy_10 : vec2<f32>,  layers_15 : SurfaceLayers_0) -> Bounce_0
{
    if(!has_layers_0(layers_15))
    {
        return bounce_towards_0(direction_7, n_11, face_normal_2, v_11, albedo_12, metallic_11, roughness_17, reflectance_13, energy_10);
    }
    var o_4 : Bounce_0;
    var _S64 : vec3<f32> = normalize(direction_7);
    o_4.direction_2 = _S64;
    o_4.weight_0 = vec3<f32>(0.0f);
    o_4.pdf_1 = 0.0f;
    var _S65 : bool;
    if(((dot(face_normal_2, _S64)) <= 0.0f))
    {
        _S65 = true;
    }
    else
    {
        _S65 = !layers_face_0(layers_15, n_11, o_4.direction_2);
    }
    if(_S65)
    {
        return o_4;
    }
    var _S66 : f32 = layered_pdf_0(n_11, v_11, o_4.direction_2, roughness_17, layers_15, layered_chances_0(albedo_12, metallic_11, reflectance_13, energy_10, layers_15));
    o_4.pdf_1 = _S66;
    o_4.weight_0 = layered_sampled_0(n_11, v_11, o_4.direction_2, albedo_12, metallic_11, roughness_17, reflectance_13, energy_10, layers_15) / vec3<f32>(max(_S66, 9.99999997475242708e-07f));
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

fn emitter_pdf_0( density_1 : f32,  normal_2 : vec3<f32>,  l_10 : vec3<f32>,  distance_1 : f32) -> f32
{
    return density_1 * distance_1 * distance_1 / max(abs(dot(normal_2, l_10)), 9.99999997475242708e-07f);
}

fn power_heuristic_0( pdf_5 : f32,  other_2 : f32) -> f32
{
    if((other_2 <= 0.0f))
    {
        return 1.0f;
    }
    var _S67 : f32 = max(pdf_5, other_2);
    var a_4 : f32 = pdf_5 / _S67;
    var b_3 : f32 = other_2 / _S67;
    var _S68 : f32 = a_4 * a_4;
    return _S68 / (_S68 + b_3 * b_3);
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
    var _S69 : f32 = e_1.x;
    var _S70 : f32 = e_1.y;
    var _S71 : f32 = 1.0f - abs(_S69) - abs(_S70);
    var v_12 : vec3<f32> = vec3<f32>(_S69, _S70, _S71);
    var _S72 : f32 = max(- _S71, 0.0f);
    var _S73 : f32;
    if((_S69 >= 0.0f))
    {
        _S73 = - _S72;
    }
    else
    {
        _S73 = _S72;
    }
    v_12[i32(0)] = v_12[i32(0)] + _S73;
    if(((v_12.y) >= 0.0f))
    {
        _S73 = - _S72;
    }
    else
    {
        _S73 = _S72;
    }
    v_12[i32(1)] = v_12[i32(1)] + _S73;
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
    var _S74 : u32 = a_5.y;
    var handedness_0 : f32;
    if(((_S74 & (u32(65536)))) != u32(0))
    {
        handedness_0 = -1.0f;
    }
    else
    {
        handedness_0 = 1.0f;
    }
    v_13.tangent_1 = vec4<f32>(oct_decode_0(unpack_snorm2_0((_S74 & (u32(4294901759))))), handedness_0);
    v_13.uv0_0 = (bitcast<vec2<f32>>((a_5.zw)));
    v_13.uv1_0 = (bitcast<vec2<f32>>((b_4.xy)));
    v_13.color_1 = vec4<f32>(unpack_unorm2_0(b_4.z), unpack_unorm2_0(b_4.w));
    return v_13;
}

fn transform_normal_0( world_to_object_1 : array<vec4<f32>, i32(3)>,  n_12 : vec3<f32>) -> vec3<f32>
{
    return world_to_object_1[i32(0)].xyz * vec3<f32>(n_12.x) + world_to_object_1[i32(1)].xyz * vec3<f32>(n_12.y) + world_to_object_1[i32(2)].xyz * vec3<f32>(n_12.z);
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
    var _S75 : bool;
    if(unsure_0)
    {
        _S75 = ((dot(normal_8, to_viewer_0)) >= 0.0f);
    }
    else
    {
        _S75 = wound_front_0;
    }
    return _S75;
}

fn trace_surface_0( ray_1 : TraceRay_0,  hit_0 : TraceHit_0,  cone_3 : RayCone_0) -> TraceSurface_0
{
    var tri_1 : vec4<u32> = tracerTriangles_0[hit_0.triangle_3];
    var inst_2 : TraceInstance_0 = load_instance_0(hit_0.instance_3);
    var _S76 : f32 = hit_0.barycentrics_1.x;
    var _S77 : f32 = hit_0.barycentrics_1.y;
    var _S78 : f32 = 1.0f - _S76 - _S77;
    var _S79 : u32 = tri_1.x;
    var p0_0 : vec3<f32> = trace_position_0(_S79);
    var _S80 : u32 = tri_1.y;
    var p1_0 : vec3<f32> = trace_position_0(_S80);
    var _S81 : u32 = tri_1.z;
    var p2_0 : vec3<f32> = trace_position_0(_S81);
    var a_6 : TraceVertex_0 = load_vertex_0(_S79);
    var b_5 : TraceVertex_0 = load_vertex_0(_S80);
    var c_3 : TraceVertex_0 = load_vertex_0(_S81);
    var s_2 : TraceSurface_0;
    s_2.position_2 = ray_1.origin_1 + ray_1.direction_8 * vec3<f32>(hit_0.t_2);
    var _S82 : vec3<f32> = p1_0 - p0_0;
    var _S83 : vec3<f32> = p2_0 - p0_0;
    s_2.geometric_normal_0 = normalize(transform_normal_0(inst_2.world_to_object_0, cross(_S82, _S83)));
    var n_13 : vec3<f32> = transform_normal_0(inst_2.world_to_object_0, a_6.normal_4 * vec3<f32>(_S78) + b_5.normal_4 * vec3<f32>(_S76) + c_3.normal_4 * vec3<f32>(_S77));
    var _S84 : vec3<f32>;
    if(((dot(n_13, n_13)) > 1.00000000317107685e-30f))
    {
        _S84 = normalize(n_13);
    }
    else
    {
        _S84 = s_2.geometric_normal_0;
    }
    s_2.normal_3 = _S84;
    var _S85 : vec4<f32> = vec4<f32>(_S78);
    var _S86 : vec4<f32> = vec4<f32>(_S76);
    var _S87 : vec4<f32> = vec4<f32>(_S77);
    var t_4 : vec4<f32> = a_6.tangent_1 * _S85 + b_5.tangent_1 * _S86 + c_3.tangent_1 * _S87;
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
        _S84 = normalize(tw_0);
    }
    else
    {
        _S84 = vec3<f32>(0.0f, 0.0f, 0.0f);
    }
    var _S88 : f32;
    if(((t_4.w) < 0.0f))
    {
        _S88 = -1.0f;
    }
    else
    {
        _S88 = 1.0f;
    }
    s_2.tangent_0 = vec4<f32>(_S84, _S88 * mirror_0);
    var uvs_1 : vec4<f32> = vec4<f32>(a_6.uv0_0, a_6.uv1_0);
    var uv_edge1_2 : vec4<f32> = vec4<f32>(b_5.uv0_0, b_5.uv1_0) - uvs_1;
    var uv_edge2_2 : vec4<f32> = vec4<f32>(c_3.uv0_0, c_3.uv1_0) - uvs_1;
    s_2.uvs_0 = uvs_1 + uv_edge1_2 * _S86 + uv_edge2_2 * _S87;
    s_2.footprint_0 = cone_footprint_0(cone_3, hit_0.t_2, ray_1.direction_8, transform_vector_0(inst_2.object_to_world_0, _S82), transform_vector_0(inst_2.object_to_world_0, _S83), uv_edge1_2, uv_edge2_2);
    s_2.color_0 = a_6.color_1 * _S85 + b_5.color_1 * _S86 + c_3.color_1 * _S87;
    s_2.material_0 = ((tri_1.w) & (u32(16777215)));
    var wound_front_1 : bool = ((dot(s_2.geometric_normal_0, ray_1.direction_8)) < 0.0f);
    var _S89 : bool = shows_front_0(wound_front_1, (((inst_2.flags_0) & (u32(2)))) != u32(0), s_2.normal_3, - ray_1.direction_8);
    s_2.front_face_0 = _S89;
    if(_S89 != wound_front_1)
    {
        s_2.geometric_normal_0 = - s_2.geometric_normal_0;
    }
    return s_2;
}

struct TraceMaterial_0
{
     base_color_0 : vec4<f32>,
     emissive_1 : vec3<f32>,
     alpha_cutoff_0 : f32,
     metallic_12 : f32,
     roughness_18 : f32,
     occlusion_strength_0 : f32,
     normal_scale_0 : f32,
     flags_1 : u32,
     layers_16 : vec3<u32>,
     dielectric_2 : vec4<f32>,
     lobes_0 : vec4<f32>,
     sheen_1 : vec4<f32>,
};

fn load_material_0( index_11 : u32) -> TraceMaterial_0
{
    var base_1 : u32 = tracerInfo_0.material_base_0 + index_11 * u32(17);
    var emissive_2 : vec4<f32> = tracerRecords_0[base_1 + u32(1)];
    var factors_0 : vec4<f32> = tracerRecords_0[base_1 + u32(2)];
    var words_0 : vec4<u32> = (bitcast<vec4<u32>>((tracerRecords_0[base_1 + u32(3)])));
    var m_0 : TraceMaterial_0;
    m_0.base_color_0 = tracerRecords_0[base_1];
    m_0.emissive_1 = emissive_2.xyz;
    m_0.alpha_cutoff_0 = emissive_2.w;
    m_0.metallic_12 = factors_0.x;
    m_0.roughness_18 = factors_0.y;
    m_0.occlusion_strength_0 = factors_0.z;
    m_0.normal_scale_0 = factors_0.w;
    m_0.flags_1 = words_0.x;
    m_0.layers_16 = words_0.yzw;
    var _S90 : u32 = base_1 + u32(17);
    m_0.dielectric_2 = tracerRecords_0[_S90 - u32(3)];
    m_0.lobes_0 = tracerRecords_0[_S90 - u32(2)];
    m_0.sheen_1 = tracerRecords_0[_S90 - u32(1)];
    return m_0;
}

fn material_layer_0( m_1 : TraceMaterial_0,  slot_0 : u32) -> u32
{
    var word_1 : u32;
    if((slot_0 < u32(2)))
    {
        word_1 = m_1.layers_16.x;
    }
    else
    {
        if((slot_0 < u32(4)))
        {
            word_1 = m_1.layers_16.y;
        }
        else
        {
            word_1 = m_1.layers_16.z;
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
    var _S91 : vec4<f32>;
    if(slot_1 == u32(2))
    {
        _S91 = vec4<f32>(0.5f, 0.5f, 1.0f, 1.0f);
    }
    else
    {
        _S91 = vec4<f32>(1.0f, 1.0f, 1.0f, 1.0f);
    }
    return _S91;
}

fn transform_uv_0( uv_3 : vec2<f32>,  row0_0 : vec3<f32>,  row1_0 : vec3<f32>) -> vec2<f32>
{
    var _S92 : vec3<f32> = vec3<f32>(uv_3, 1.0f);
    return vec2<f32>(dot(_S92, row0_0), dot(_S92, row1_0));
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
    var base_2 : u32 = tracerInfo_0.material_base_0 + material_1 * u32(17) + u32(4) + u32(2) * slot_2;
    return transform_uv_0(uv_4, tracerRecords_0[base_2].xyz, tracerRecords_0[base_2 + u32(1)].xyz);
}

fn slot_is_srgb_0( slot_3 : u32) -> bool
{
    var _S93 : bool;
    if(slot_3 == u32(0))
    {
        _S93 = true;
    }
    else
    {
        _S93 = slot_3 == u32(3);
    }
    return _S93;
}

fn slot_layer_size_0( slot_4 : u32) -> f32
{
    var _S94 : u32;
    if(slot_is_srgb_0(slot_4))
    {
        _S94 = tracerInfo_0.srgb_layer_size_0;
    }
    else
    {
        _S94 = tracerInfo_0.linear_layer_size_0;
    }
    return f32(_S94);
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
    var _S95 : f32 = length(across_6 * texels_0);
    var _S96 : f32 = length(along_3 * texels_0);
    var _S97 : f32 = max(_S95, _S96);
    var _S98 : f32 = max(max(min(_S95, _S96), _S97 / 16.0f), 1.0f);
    var taps_0 : ConeTaps_0;
    taps_0.level_0 = log2(_S98);
    var _S99 : u32 = max(u32(_S97 / _S98 + 0.5f), u32(1));
    taps_0.count_1 = _S99;
    taps_0.step_1 = vec2<f32>(0.0f);
    if((_S99 > u32(1)))
    {
        var _S100 : vec2<f32>;
        if((_S95 > _S96))
        {
            _S100 = across_6;
        }
        else
        {
            _S100 = along_3;
        }
        taps_0.step_1 = _S100 / vec2<f32>(f32(taps_0.count_1));
    }
    taps_0.first_1 = taps_0.step_1 * vec2<f32>((0.5f - 0.5f * f32(taps_0.count_1)));
    return taps_0;
}

fn wrap_coordinate_0( c_4 : f32,  mode_0 : u32,  half_texel_0 : f32) -> f32
{
    var _S101 : bool = mode_0 == u32(1);
    var _S102 : f32;
    if(_S101)
    {
        _S102 = 1.0f - abs(fract(c_4 * 0.5f) * 2.0f - 1.0f);
    }
    else
    {
        _S102 = c_4;
    }
    var _S103 : bool;
    if(_S101)
    {
        _S103 = true;
    }
    else
    {
        _S103 = mode_0 == u32(2);
    }
    if(_S103)
    {
        _S102 = clamp(_S102, half_texel_0, 1.0f - half_texel_0);
    }
    return _S102;
}

fn read_slot_layer_0( m_3 : TraceMaterial_0,  slot_5 : u32,  uv_5 : vec2<f32>,  level_1 : f32) -> vec4<f32>
{
    var half_texel_1 : f32 = 0.5f * min(exp2(ceil(level_1)) / slot_layer_size_0(slot_5), 1.0f);
    var wrap_0 : u32 = ((m_3.flags_1) >> ((u32(9) + u32(4) * slot_5)));
    var at_1 : vec3<f32> = vec3<f32>(wrap_coordinate_0(uv_5.x, (wrap_0 & (u32(3))), half_texel_1), wrap_coordinate_0(uv_5.y, (((wrap_0 >> (u32(2)))) & (u32(3))), half_texel_1), f32(material_layer_0(m_3, slot_5)));
    var nearest_0 : bool = (((((m_3.layers_16.z) >> ((u32(16) + slot_5)))) & (u32(1)))) != u32(0);
    var _S104 : vec4<f32>;
    if(slot_is_srgb_0(slot_5))
    {
        if(nearest_0)
        {
            _S104 = (textureSampleLevel((tracerSrgbLayers_0), (tracerNearestSampler_0), ((at_1)).xy, i32(((at_1)).z), (level_1)));
        }
        else
        {
            _S104 = (textureSampleLevel((tracerSrgbLayers_0), (tracerLinearSampler_0), ((at_1)).xy, i32(((at_1)).z), (level_1)));
        }
        return _S104;
    }
    if(nearest_0)
    {
        _S104 = (textureSampleLevel((tracerLinearLayers_0), (tracerNearestSampler_0), ((at_1)).xy, i32(((at_1)).z), (level_1)));
    }
    else
    {
        _S104 = (textureSampleLevel((tracerLinearLayers_0), (tracerLinearSampler_0), ((at_1)).xy, i32(((at_1)).z), (level_1)));
    }
    return _S104;
}

fn sample_material_slot_0( material_2 : u32,  m_4 : TraceMaterial_0,  slot_6 : u32,  uvs_3 : vec4<f32>,  footprint_1 : UvFootprint_0) -> vec4<f32>
{
    var _S105 : u32;
    if((material_layer_0(m_4, slot_6)) == u32(65535))
    {
        return slot_fallback_0(slot_6);
    }
    var _S106 : vec4<f32> = vec4<f32>(0.0f);
    var offset_0 : vec2<f32> = material_slot_uv_0(material_2, m_4, slot_6, _S106);
    var taps_1 : ConeTaps_0 = cone_taps_0(material_slot_uv_0(material_2, m_4, slot_6, footprint_1.across_2) - offset_0, material_slot_uv_0(material_2, m_4, slot_6, footprint_1.along_1) - offset_0, vec2<f32>(slot_layer_size_0(slot_6)));
    var _S107 : vec2<f32> = material_slot_uv_0(material_2, m_4, slot_6, uvs_3) + taps_1.first_1;
    var i_0 : u32 = u32(0);
    var sum_0 : vec4<f32> = _S106;
    loop
    {
        _S105 = taps_1.count_1;
        if((i_0 < (taps_1.count_1)))
        {
        }
        else
        {
            break;
        }
        var sum_1 : vec4<f32> = sum_0 + read_slot_layer_0(m_4, slot_6, _S107 + taps_1.step_1 * vec2<f32>(f32(i_0)), taps_1.level_0);
        i_0 = i_0 + u32(1);
        sum_0 = sum_1;
    }
    return sum_0 / vec4<f32>(f32(_S105));
}

fn tangent_space_normal_0( texel_0 : vec3<f32>,  scale_0 : f32) -> vec3<f32>
{
    var n_14 : vec3<f32> = texel_0 * vec3<f32>(2.0f) - vec3<f32>(1.0f);
    if((texel_0.z) == 0.0f)
    {
        n_14[i32(2)] = sqrt(saturate(1.0f - dot(n_14.xy, n_14.xy)));
    }
    return vec3<f32>(n_14.xy * vec2<f32>(scale_0), n_14.z);
}

fn normalize_or_0( v_15 : vec3<f32>,  fallback_0 : vec3<f32>) -> vec3<f32>
{
    var _S108 : vec3<f32>;
    if(((dot(v_15, v_15)) > 1.00000000317107685e-30f))
    {
        _S108 = normalize(v_15);
    }
    else
    {
        _S108 = fallback_0;
    }
    return _S108;
}

fn apply_normal_map_0( normal_9 : vec3<f32>,  tangent_2 : vec4<f32>,  tangent_normal_0 : vec3<f32>,  front_face_1 : bool) -> vec3<f32>
{
    var _S109 : vec3<f32> = tangent_2.xyz;
    var t_5 : vec3<f32> = normalize_or_0(_S109 - normal_9 * vec3<f32>(dot(normal_9, _S109)), vec3<f32>(0.0f));
    var mapped_0 : vec3<f32> = normalize_or_0((((mat3x3<f32>(t_5, cross(normal_9, t_5) * vec3<f32>(tangent_2.w), normal_9)) * (tangent_normal_0))), normal_9);
    var _S110 : vec3<f32>;
    if(front_face_1)
    {
        _S110 = mapped_0;
    }
    else
    {
        _S110 = - mapped_0;
    }
    return _S110;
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
    var layers_17 : SurfaceLayers_0;
    layers_17.coat_0 = 0.0f;
    layers_17.coat_roughness_0 = 0.0f;
    var _S111 : vec3<f32> = vec3<f32>(0.0f);
    layers_17.coat_normal_0 = _S111;
    var _S112 : vec2<f32> = vec2<f32>(0.0f);
    layers_17.coat_energy_0 = _S112;
    layers_17.sheen_0 = _S111;
    layers_17.sheen_roughness_0 = 0.0f;
    layers_17.sheen_seen_0 = 0.0f;
    layers_17.anisotropy_0 = 0.0f;
    layers_17.stretch_0 = _S111;
    layers_17.stretch_alpha_0 = _S112;
    return layers_17;
}

fn material_layers_0( lobes_1 : vec4<f32>,  sheen_2 : vec4<f32>,  normal_10 : vec3<f32>,  tangent_3 : vec4<f32>,  front_face_2 : bool) -> SurfaceLayers_0
{
    var layers_18 : SurfaceLayers_0 = no_layers_0();
    layers_18.coat_0 = lobes_1.x;
    layers_18.coat_roughness_0 = max(lobes_1.y, 0.045000001788139343f);
    var _S113 : vec3<f32>;
    if(front_face_2)
    {
        _S113 = normal_10;
    }
    else
    {
        _S113 = - normal_10;
    }
    layers_18.coat_normal_0 = _S113;
    layers_18.sheen_0 = sheen_2.xyz;
    layers_18.sheen_roughness_0 = max(sheen_2.w, 0.070000000298023224f);
    layers_18.anisotropy_0 = lobes_1.z;
    var _S114 : vec3<f32> = tangent_3.xyz;
    var t_6 : vec3<f32> = normalize_or_0(_S114 - normal_10 * vec3<f32>(dot(normal_10, _S114)), vec3<f32>(0.0f));
    var _S115 : f32 = lobes_1.w;
    layers_18.stretch_0 = vec3<f32>(cos(_S115)) * t_6 + vec3<f32>((sin(_S115) * tangent_3.w)) * cross(normal_10, t_6);
    return layers_18;
}

fn shade_hit_0( ray_2 : TraceRay_0,  hit_1 : TraceHit_0,  cone_4 : RayCone_0) -> TracedSurface_0
{
    var s_3 : TraceSurface_0 = trace_surface_0(ray_2, hit_1, cone_4);
    var m_5 : TraceMaterial_0 = load_material_0(s_3.material_0);
    var base_3 : vec4<f32> = sample_material_slot_0(s_3.material_0, m_5, u32(0), s_3.uvs_0, s_3.footprint_0);
    var mr_0 : vec4<f32> = sample_material_slot_0(s_3.material_0, m_5, u32(1), s_3.uvs_0, s_3.footprint_0);
    var normal_11 : vec4<f32> = sample_material_slot_0(s_3.material_0, m_5, u32(2), s_3.uvs_0, s_3.footprint_0);
    var emission_0 : vec4<f32> = sample_material_slot_0(s_3.material_0, m_5, u32(3), s_3.uvs_0, s_3.footprint_0);
    var occlusion_1 : vec4<f32> = sample_material_slot_0(s_3.material_0, m_5, u32(4), s_3.uvs_0, s_3.footprint_0);
    var o_6 : TracedSurface_0;
    o_6.position_1 = s_3.position_2;
    var _S116 : vec3<f32>;
    if(s_3.front_face_0)
    {
        _S116 = s_3.geometric_normal_0;
    }
    else
    {
        _S116 = - s_3.geometric_normal_0;
    }
    o_6.face_normal_0 = _S116;
    o_6.normal_1 = apply_normal_map_0(s_3.normal_3, s_3.tangent_0, tangent_space_normal_0(normal_11.xyz, m_5.normal_scale_0), s_3.front_face_0);
    o_6.albedo_0 = m_5.base_color_0.xyz * base_3.xyz * s_3.color_0.xyz;
    o_6.emissive_0 = m_5.emissive_1 * emission_0.xyz;
    o_6.metallic_0 = material_metallic_0(m_5.metallic_12, mr_0.z);
    o_6.dielectric_0 = m_5.dielectric_2;
    o_6.roughness_0 = material_roughness_0(m_5.roughness_18, mr_0.y);
    o_6.occlusion_0 = material_occlusion_0(m_5.occlusion_strength_0, occlusion_1.x);
    var _S117 : f32;
    if(i32(((m_5.flags_1) & (u32(3)))) == i32(2))
    {
        _S117 = saturate(m_5.base_color_0.w * base_3.w * s_3.color_0.w);
    }
    else
    {
        _S117 = 1.0f;
    }
    o_6.coverage_0 = _S117;
    o_6.unlit_0 = (((m_5.flags_1) & (u32(8)))) != u32(0);
    o_6.layers_0 = material_layers_0(m_5.lobes_0, m_5.sheen_1, s_3.normal_3, s_3.tangent_0, s_3.front_face_0);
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
    var _S118 : BvhCandidate_0;
    _S118.instance_4 = instance_5;
    _S118.triangle_4 = triangle_5;
    _S118.barycentrics_2 = barycentrics_3;
    _S118.front_0 = front_1;
    return _S118;
}

fn blend_faces_away_0( at_2 : BvhCandidate_0,  material_flags_0 : u32) -> bool
{
    var _S119 : bool;
    if(((material_flags_0 & (u32(4)))) == u32(0))
    {
        _S119 = !at_2.front_0;
    }
    else
    {
        _S119 = false;
    }
    if(_S119)
    {
        _S119 = (((load_instance_0(at_2.instance_4).flags_0) & (u32(2)))) == u32(0);
    }
    else
    {
        _S119 = false;
    }
    return _S119;
}

fn sample_material_finest_0( material_3 : u32,  m_6 : TraceMaterial_0,  slot_7 : u32,  uvs_4 : vec4<f32>) -> vec4<f32>
{
    if((material_layer_0(m_6, slot_7)) == u32(65535))
    {
        return slot_fallback_0(slot_7);
    }
    return read_slot_layer_0(m_6, slot_7, material_slot_uv_0(material_3, m_6, slot_7, uvs_4), 0.0f);
}

fn passes_blend_0( choice_0 : u32,  mesh_1 : u32,  primitive_1 : u32,  alpha_6 : f32) -> bool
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
    return (fixed_chance_0 >= alpha_6);
}

fn alpha_masked_out_0( alpha_mode_0 : i32,  alpha_7 : f32,  cutoff_0 : f32) -> bool
{
    var _S120 : bool;
    if(alpha_mode_0 == i32(1))
    {
        _S120 = (alpha_7 < cutoff_0);
    }
    else
    {
        _S120 = false;
    }
    return _S120;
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
    var _S121 : bool;
    if(mode_1 != i32(1))
    {
        _S121 = !blended_0;
    }
    else
    {
        _S121 = false;
    }
    if(_S121)
    {
        return false;
    }
    if(blended_0)
    {
        _S121 = blend_faces_away_0(at_3, m_7.flags_1);
    }
    else
    {
        _S121 = false;
    }
    if(_S121)
    {
        return true;
    }
    var _S122 : f32 = at_3.barycentrics_2.x;
    var _S123 : f32 = at_3.barycentrics_2.y;
    var _S124 : f32 = 1.0f - _S122 - _S123;
    var a_7 : TraceVertex_0 = load_vertex_0(tri_2.x);
    var b_6 : TraceVertex_0 = load_vertex_0(tri_2.y);
    var c_5 : TraceVertex_0 = load_vertex_0(tri_2.z);
    var alpha_8 : f32 = m_7.base_color_0.w * (a_7.color_1.w * _S124 + b_6.color_1.w * _S122 + c_5.color_1.w * _S123) * sample_material_finest_0(material_4, m_7, u32(0), vec4<f32>(a_7.uv0_0, a_7.uv1_0) * vec4<f32>(_S124) + vec4<f32>(b_6.uv0_0, b_6.uv1_0) * vec4<f32>(_S122) + vec4<f32>(c_5.uv0_0, c_5.uv1_0) * vec4<f32>(_S123)).w;
    if(blended_0)
    {
        blended_0 = passes_blend_0(blends_3, at_3.instance_4, at_3.triangle_4, alpha_8);
    }
    else
    {
        blended_0 = alpha_masked_out_0(mode_1, alpha_8, m_7.alpha_cutoff_0);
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
    var s_4 : TracedSurface_0 = shade_hit_0(ray_3, hit_2, segment_0.cone_0);
    if(alpha_lets_through_0(BvhCandidate_x24init_0(drawn_1.instance_0, drawn_1.triangle_0, drawn_1.barycentrics_0, ((dot(drawn_1.normal_0, segment_0.direction_1)) < 0.0f) != ((((load_instance_0(drawn_1.instance_0).flags_0) & (u32(1)))) != u32(0))), segment_0.blends_1))
    {
        s_4.emissive_0 = vec3<f32>(0.0f);
    }
    return s_4;
}

fn facing_normal_0( s_5 : TracedSurface_0,  v_16 : vec3<f32>) -> vec3<f32>
{
    var _S125 : vec3<f32>;
    if(((dot(s_5.normal_1, v_16)) < 9.9999997473787516e-05f))
    {
        _S125 = s_5.face_normal_0;
    }
    else
    {
        _S125 = s_5.normal_1;
    }
    return _S125;
}

fn ggx_energy_coordinates_0( n_dot_v_4 : f32,  roughness_19 : f32) -> vec2<f32>
{
    var low_0 : vec2<f32> = vec2<f32>(pow(9.9999997473787516e-05f, 0.3333333432674408f), sqrt(0.045000001788139343f));
    return (vec2<f32>(pow(clamp(n_dot_v_4, 9.9999997473787516e-05f, 1.0f), 0.3333333432674408f), sqrt(clamp(roughness_19, 0.045000001788139343f, 1.0f))) - low_0) / (vec2<f32>(1.0f) - low_0);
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
    var _S126 : f32 = cell_1.x;
    var _S127 : vec4<f32> = ggx_energy_weights_0(x_9.x - _S126);
    var _S128 : f32 = cell_1.y;
    var _S129 : vec4<f32> = ggx_energy_weights_0(x_9.y - _S128);
    var _S130 : i32 = i32(_S126 - 1.0f) * i32(14) + i32(_S128 - 1.0f);
    var _S131 : vec2<f32> = vec2<f32>(0.0f);
    var i_1 : i32 = i32(0);
    var e_2 : vec2<f32> = _S131;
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
        var row_1 : vec2<f32> = _S131;
        loop
        {
            if((j_0 < i32(4)))
            {
            }
            else
            {
                break;
            }
            var row_2 : vec2<f32> = row_1 + GGX_ENERGY_COEFFICIENTS_0[_S130 + i_1 * i32(14) + j_0] * vec2<f32>(_S129[j_0]);
            j_0 = j_0 + i32(1);
            row_1 = row_2;
        }
        var e_3 : vec2<f32> = e_2 + row_1 * vec2<f32>(_S127[i_1]);
        i_1 = i_1 + i32(1);
        e_2 = e_3;
    }
    return e_2;
}

fn ggx_energy_0( n_dot_v_5 : f32,  roughness_20 : f32) -> vec2<f32>
{
    return ggx_energy_fit_0(ggx_energy_coordinates_0(n_dot_v_5, roughness_20));
}

fn coat_toward_0( layers_19 : ptr<function, SurfaceLayers_0>,  n_15 : vec3<f32>,  v_17 : vec3<f32>)
{
    if((((*layers_19).coat_0) <= 0.0f))
    {
        return;
    }
    if(((dot((*layers_19).coat_normal_0, v_17)) < 9.9999997473787516e-05f))
    {
        (*layers_19).coat_normal_0 = n_15;
    }
    (*layers_19).coat_energy_0 = ggx_energy_0(dot((*layers_19).coat_normal_0, v_17), (*layers_19).coat_roughness_0);
    return;
}

fn emission_towards_0( s_6 : TracedSurface_0,  v_18 : vec3<f32>) -> vec3<f32>
{
    var layers_20 : SurfaceLayers_0 = s_6.layers_0;
    coat_toward_0(&(layers_20), facing_normal_0(s_6, v_18), v_18);
    return s_6.emissive_0 * vec3<f32>(coat_transmission_0(layers_20));
}

fn emitter_light_sample_0( s_7 : TracedSurface_0,  arrived_0 : TracedSegment_0,  energy_11 : vec2<f32>,  rng_3 : ptr<function, PathRng_0>) -> LightSample_0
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
    var _S132 : vec2<f32> = rng_next_pair_0(&((*rng_3)));
    var _S133 : EmitterPoint_0 = draw_emitter_0(which_1, part_1, _S132);
    var ray_4 : TracedSegment_0;
    var _S134 : vec3<f32> = s_7.position_1 + s_7.face_normal_0 * vec3<f32>(9.9999997473787516e-05f);
    ray_4.origin_0 = _S134;
    ray_4.tmin_0 = 0.0010000000474974513f;
    var _S135 : f32 = distance(_S133.position_0, _S134);
    ray_4.tmax_0 = _S135;
    var _S136 : bool;
    if((_S135 <= 0.0010000000474974513f))
    {
        _S136 = true;
    }
    else
    {
        _S136 = ((ray_4.tmax_0) >= 10000.0f);
    }
    if(_S136)
    {
        return o_8;
    }
    var bounce_0 : Bounce_0 = layered_towards_0(_S133.position_0 - ray_4.origin_0, s_7.normal_1, s_7.face_normal_0, - arrived_0.direction_1, s_7.albedo_0, s_7.metallic_0, s_7.roughness_0, hit_reflectance_0(s_7), energy_11, s_7.layers_0);
    ray_4.direction_1 = bounce_0.direction_2;
    ray_4.cone_0 = bounced_cone_0(arrived_0.cone_0, distance(arrived_0.origin_0, s_7.position_1), bounce_0.pdf_1);
    var _S137 : u32 = blend_choice_0((*rng_3), u32(2));
    ray_4.blends_1 = _S137;
    o_8.blends_0 = _S137;
    o_8.l_0 = bounce_0.direction_2;
    o_8.distance_0 = ray_4.tmax_0 * 0.99989998340606689f;
    var pdf_6 : f32 = emitter_pdf_0(_S133.density_0, _S133.normal_0, bounce_0.direction_2, ray_4.tmax_0);
    if(((bounce_0.pdf_1) <= 0.0f))
    {
        _S136 = true;
    }
    else
    {
        _S136 = (pdf_6 <= 0.0f);
    }
    if(_S136)
    {
        return o_8;
    }
    o_8.radiance_0 = bounce_0.weight_0 * vec3<f32>((bounce_0.pdf_1 / pdf_6 * power_heuristic_0(pdf_6, bounce_0.pdf_1))) * emission_towards_0(TracerScene_emitter_surface_0(ray_4, _S133), - o_8.l_0);
    return o_8;
}

fn share_below_horizon_0( height_0 : f32,  roughness_21 : f32) -> f32
{
    var sharpness_0 : f32 = 0.5f * (1.0f / max(roughness_21 * roughness_21, 9.9999997473787516e-05f) + sqrt(roughness_21));
    return 0.5f - 0.5f * sharpness_0 * height_0 / sqrt(1.0f + (sharpness_0 * sharpness_0 - 1.0f) * height_0 * height_0);
}

fn sky_gradient_0( dir_2 : vec3<f32>) -> vec3<f32>
{
    var _S138 : f32 = dir_2.y;
    if((_S138 >= 0.0f))
    {
        return mix(vec3<f32>(0.55000001192092896f, 0.62000000476837158f, 0.72000002861022949f), vec3<f32>(0.090000003576278687f, 0.15999999642372131f, 0.34999999403953552f), vec3<f32>(pow(clamp(_S138, 0.0f, 1.0f), 0.69999998807907104f)));
    }
    else
    {
        return mix(vec3<f32>(0.55000001192092896f, 0.62000000476837158f, 0.72000002861022949f), vec3<f32>(0.18000000715255737f, 0.15999999642372131f, 0.15000000596046448f), vec3<f32>(clamp(- _S138 * 3.0f, 0.0f, 1.0f)));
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
    var _S139 : vec3<f32> = - (m_8 * (ro_0 - cloud_1.offset_1));
    var t1_0 : vec3<f32> = _S139 - k_5;
    var t2_0 : vec3<f32> = _S139 + k_5;
    var _S140 : f32 = max(max(t1_0.x, t1_0.y), t1_0.z);
    var _S141 : f32 = min(min(t2_0.x, t2_0.y), t2_0.z);
    var _S142 : bool;
    if((_S140 > _S141))
    {
        _S142 = true;
    }
    else
    {
        _S142 = (_S141 < 0.0f);
    }
    if(_S142)
    {
        return false;
    }
    (*oT_0) = vec2<f32>(_S140, _S141);
    return true;
}

struct CloudShadowSpace_0
{
     u_2 : vec3<f32>,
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
    var _S143 : vec3<f32> = normalize(cross(reference_0, toLight_0));
    space_0.u_2 = _S143;
    var _S144 : vec3<f32> = cross(toLight_0, _S143);
    space_0.v_19 = _S144;
    space_0.centre_0 = vec2<f32>(dot(_S143, cloud_2.offset_1), dot(_S144, cloud_2.offset_1));
    space_0.half_extent_0 = vec2<f32>(dot(abs(_S143), cloud_2.radius_0), dot(abs(_S144), cloud_2.radius_0));
    return space_0;
}

fn cloud_shadow_texel_position_0( space_1 : CloudShadowSpace_0,  position_3 : vec3<f32>) -> vec2<f32>
{
    var _S145 : vec2<f32> = vec2<f32>(0.5f);
    return ((vec2<f32>(dot(space_1.u_2, position_3), dot(space_1.v_19, position_3)) - space_1.centre_0) / space_1.half_extent_0 * _S145 + _S145) * vec2<f32>(512.0f) - _S145;
}

fn TracerCloudShadowTexels_optical_depth_0( texel_1 : vec2<i32>) -> f32
{
    var _S146 : vec3<i32> = vec3<i32>(texel_1, i32(0));
    return (textureLoad((tracerCloudShadow_0), ((_S146)).xy, ((_S146)).z).x);
}

fn cloud_shadow_bilinear_0( position_4 : vec2<f32>) -> f32
{
    var base_4 : vec2<f32> = floor(position_4);
    var f_1 : vec2<f32> = position_4 - base_4;
    var _S147 : vec2<i32> = vec2<i32>(base_4);
    var _S148 : vec2<i32> = vec2<i32>(i32(0));
    var _S149 : vec2<i32> = vec2<i32>(i32(511));
    var lo_0 : vec2<i32> = clamp(_S147, _S148, _S149);
    var hi_0 : vec2<i32> = clamp(_S147 + vec2<i32>(i32(1)), _S148, _S149);
    var _S150 : f32 = f_1.x;
    return mix(mix(TracerCloudShadowTexels_optical_depth_0(lo_0), TracerCloudShadowTexels_optical_depth_0(vec2<i32>(hi_0.x, lo_0.y)), _S150), mix(TracerCloudShadowTexels_optical_depth_0(vec2<i32>(lo_0.x, hi_0.y)), TracerCloudShadowTexels_optical_depth_0(hi_0), _S150), f_1.y);
}

fn is_finite_0( x_10 : f32) -> bool
{
    return (((bitcast<u32>((x_10))) & (u32(2139095040)))) != u32(2139095040);
}

fn cloud_sunward_depth_0( cloud_3 : Clouds_0,  toLight_1 : vec3<f32>,  position_5 : vec3<f32>) -> f32
{
    var _S151 : f32 = cloud_shadow_bilinear_0(cloud_shadow_texel_position_0(cloud_shadow_space_0(cloud_3, toLight_1), position_5));
    var _S152 : bool;
    if(is_finite_0(_S151))
    {
        _S152 = (_S151 > 0.0f);
    }
    else
    {
        _S152 = false;
    }
    var _S153 : f32;
    if(_S152)
    {
        _S153 = _S151;
    }
    else
    {
        _S153 = 0.0f;
    }
    return _S153;
}

fn cloud_sky_transmittance_0( cloud_4 : Clouds_0,  toLight_2 : vec3<f32>,  position_6 : vec3<f32>,  dir_3 : vec3<f32>) -> f32
{
    var oT_1 : vec2<f32>;
    var _S154 : bool = box_intersect_0(position_6, dir_3, cloud_4, &(oT_1));
    if(!_S154)
    {
        return 1.0f;
    }
    var _S155 : f32 = max(oT_1.x, 0.0f);
    var ahead_0 : f32 = oT_1.y - _S155;
    var middle_0 : vec3<f32> = position_6 + dir_3 * vec3<f32>((_S155 + 0.5f * ahead_0));
    var sunward_0 : vec2<f32>;
    var _S156 : bool = box_intersect_0(middle_0, toLight_2, cloud_4, &(sunward_0));
    if(!_S156)
    {
        return 1.0f;
    }
    return 1.0f / (1.0f + 0.375f * (cloud_sunward_depth_0(cloud_4, toLight_2, middle_0) * ahead_0 / max(sunward_0.y - sunward_0.x, 9.99999997475242708e-07f)));
}

fn sky_light_sample_0( s_8 : TracedSurface_0,  v_20 : vec3<f32>,  energy_12 : vec2<f32>,  rng_4 : ptr<function, PathRng_0>) -> LightSample_0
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
    var _S157 : vec2<f32> = rng_next_pair_0(&((*rng_4)));
    var _S158 : SkyDraw_0 = draw_sky_0(pick_1, _S157);
    var bounce_1 : Bounce_0 = layered_towards_0(_S158.direction_0, s_8.normal_1, s_8.face_normal_0, v_20, s_8.albedo_0, s_8.metallic_0, s_8.roughness_0, hit_reflectance_0(s_8), energy_12, s_8.layers_0);
    o_10.l_0 = bounce_1.direction_2;
    o_10.distance_0 = 10000.0f;
    o_10.blends_0 = blend_choice_0((*rng_4), u32(1));
    var _S159 : bool;
    if(((bounce_1.pdf_1) <= 0.0f))
    {
        _S159 = true;
    }
    else
    {
        _S159 = ((_S158.pdf_0) <= 0.0f);
    }
    if(_S159)
    {
        return o_10;
    }
    var _S160 : vec3<f32> = bounce_1.weight_0 * vec3<f32>((bounce_1.pdf_1 / _S158.pdf_0 * power_heuristic_0(_S158.pdf_0, bounce_1.pdf_1)));
    var _S161 : vec3<f32> = o_10.l_0;
    var baked_0 : vec3<f32> = (textureSampleLevel((tracerPrefiltered_0), (tracerIblSampler_0), (turn_about_up_0(_S161, traceFrame_0.sky_turn_0.x)), (0.0f))).xyz + traceFrame_0.sky_ground_0.xyz * vec3<f32>(share_below_horizon_0(_S161.y, 0.0f));
    var sky_1 : vec3<f32>;
    if((traceFrame_0.lights_0.y) != u32(0))
    {
        sky_1 = baked_0;
    }
    else
    {
        sky_1 = sky_gradient_0(_S161);
    }
    if(((traceFrame_0.cloud_shadow_gate_0.x) >= 0.5f))
    {
        var _S162 : CloudParams_std140_0 = traceFrame_0.cloud_params_0;
        var _S163 : Clouds_0 = cloud_unpack_0(&(_S162));
        sky_1 = sky_1 * vec3<f32>(cloud_sky_transmittance_0(_S163, traceFrame_0.light_dir_0.xyz, s_8.position_1, _S161));
    }
    var _S164 : vec3<f32> = sky_1 * vec3<f32>(traceFrame_0.light_radiance_0.w);
    o_10.radiance_0 = _S160 * _S164;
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

fn unpack_punctual_light_0( a_8 : vec4<f32>,  b_7 : vec4<f32>,  c_6 : vec4<f32>,  d_3 : vec4<f32>) -> PunctualLight_0
{
    var light_0 : PunctualLight_0;
    light_0.position_7 = a_8.xyz;
    light_0.kind_0 = a_8.w;
    light_0.radiance_5 = b_7.xyz;
    light_0.range_0 = b_7.w;
    light_0.direction_10 = c_6.xyz;
    light_0.cos_inner_0 = c_6.w;
    light_0.cos_outer_0 = d_3.x;
    return light_0;
}

struct PunctualIncidence_0
{
     l_11 : vec3<f32>,
     distance_2 : f32,
     attenuation_0 : f32,
};

fn punctual_incidence_0( light_1 : PunctualLight_0,  position_8 : vec3<f32>) -> PunctualIncidence_0
{
    var o_11 : PunctualIncidence_0;
    o_11.attenuation_0 = 1.0f;
    if(((light_1.kind_0) > 2.5f))
    {
        o_11.l_11 = normalize(- light_1.direction_10);
        o_11.distance_2 = 3.00000000549775576e+38f;
        return o_11;
    }
    var toLight_3 : vec3<f32> = light_1.position_7 - position_8;
    var _S165 : f32 = max(length(toLight_3), 9.9999997473787516e-05f);
    o_11.distance_2 = _S165;
    o_11.l_11 = toLight_3 / vec3<f32>(_S165);
    o_11.attenuation_0 = 1.0f / (_S165 * _S165);
    if(((light_1.range_0) > 0.0f))
    {
        var k_6 : f32 = clamp(1.0f - pow(o_11.distance_2 / light_1.range_0, 4.0f), 0.0f, 1.0f);
        o_11.attenuation_0 = o_11.attenuation_0 * (k_6 * k_6);
    }
    if(((light_1.kind_0) > 1.5f))
    {
        o_11.attenuation_0 = o_11.attenuation_0 * smoothstep(light_1.cos_outer_0, light_1.cos_inner_0, dot(normalize(light_1.direction_10), - o_11.l_11));
    }
    return o_11;
}

fn layered_direct_0( n_16 : vec3<f32>,  v_21 : vec3<f32>,  l_12 : vec3<f32>,  albedo_13 : vec3<f32>,  metallic_13 : f32,  roughness_22 : f32,  reflectance_14 : vec4<f32>,  radiance_6 : vec3<f32>,  energy_13 : vec2<f32>,  layers_21 : SurfaceLayers_0) -> vec3<f32>
{
    return layered_brdf_0(n_16, v_21, l_12, albedo_13, metallic_13, roughness_22, reflectance_14, radiance_6, energy_13, layers_21, false);
}

fn punctual_sample_0( s_9 : TracedSurface_0,  v_22 : vec3<f32>,  energy_14 : vec2<f32>,  light_2 : PunctualLight_0) -> LightSample_0
{
    var o_12 : LightSample_0;
    o_12.radiance_0 = vec3<f32>(0.0f);
    o_12.l_0 = vec3<f32>(0.0f, 1.0f, 0.0f);
    o_12.distance_0 = 0.0f;
    o_12.blends_0 = u32(0);
    var o_13 : LightSample_0 = o_12;
    var incidence_0 : PunctualIncidence_0 = punctual_incidence_0(light_2, s_9.position_1);
    o_13.l_0 = incidence_0.l_11;
    o_13.distance_0 = incidence_0.distance_2 * 0.99989998340606689f;
    var _S166 : bool;
    if(((incidence_0.attenuation_0) <= 0.0f))
    {
        _S166 = true;
    }
    else
    {
        _S166 = !layers_face_0(s_9.layers_0, s_9.normal_1, incidence_0.l_11);
    }
    if(_S166)
    {
        return o_13;
    }
    o_13.radiance_0 = layered_direct_0(s_9.normal_1, v_22, incidence_0.l_11, s_9.albedo_0, s_9.metallic_0, s_9.roughness_0, hit_reflectance_0(s_9), light_2.radiance_5 * vec3<f32>(incidence_0.attenuation_0), energy_14, s_9.layers_0);
    return o_13;
}

fn picked_punctual_sample_0( s_10 : TracedSurface_0,  v_23 : vec3<f32>,  energy_15 : vec2<f32>,  rng_5 : ptr<function, PathRng_0>) -> LightSample_0
{
    const _S167 : vec3<f32> = vec3<f32>(0.2125999927520752f, 0.71520000696182251f, 0.072200000286102295f);
    var o_14 : LightSample_0;
    o_14.radiance_0 = vec3<f32>(0.0f);
    o_14.l_0 = vec3<f32>(0.0f, 1.0f, 0.0f);
    o_14.distance_0 = 0.0f;
    o_14.blends_0 = u32(0);
    var picked_0 : LightSample_0 = o_14;
    var _S168 : u32 = traceFrame_0.lights_0.x;
    if(_S168 == u32(0))
    {
        return picked_0;
    }
    var _S169 : u32 = min(_S168, u32(16));
    var _S170 : vec2<f32> = rng_next_pair_0(&((*rng_5)));
    var u_3 : vec2<f32> = _S170;
    var chosen_0 : f32 = 1.0f;
    var i_2 : u32 = u32(0);
    var total_0 : f32 = 0.0f;
    loop
    {
        if((i_2 < _S169))
        {
        }
        else
        {
            break;
        }
        var first_2 : u32 = i_2 * _S168 / _S169;
        var _S171 : u32 = i_2 + u32(1);
        var _S172 : u32 = _S171 * _S168 / _S169;
        var stretch_2 : u32 = _S172 - first_2;
        var _S173 : u32 = (first_2 + drawn_index_0(u_3.y, stretch_2)) * u32(4);
        var light_3 : LightSample_0 = punctual_sample_0(s_10, v_23, energy_15, unpack_punctual_light_0(tracerLights_0[_S173], tracerLights_0[_S173 + u32(1)], tracerLights_0[_S173 + u32(2)], tracerLights_0[_S173 + u32(3)]));
        var _S174 : vec3<f32> = light_3.radiance_0 * vec3<f32>(f32(stretch_2));
        light_3.radiance_0 = _S174;
        var weight_1 : f32 = dot(_S174, _S167);
        if((weight_1 <= 0.0f))
        {
            i_2 = _S171;
            continue;
        }
        var total_1 : f32 = total_0 + weight_1;
        var share_1 : f32 = weight_1 / total_1;
        var chosen_1 : f32;
        if(((u_3.x) <= share_1))
        {
            picked_0 = light_3;
            u_3[i32(0)] = u_3[i32(0)] / share_1;
            chosen_1 = weight_1;
        }
        else
        {
            u_3[i32(0)] = (u_3.x - share_1) / (1.0f - share_1);
            chosen_1 = chosen_0;
        }
        chosen_0 = chosen_1;
        total_0 = total_1;
        i_2 = _S171;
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
    var _S175 : f32 = along_4.x;
    var _S176 : f32 = along_4.y;
    var _S177 : bool;
    if((_S175 >= _S176))
    {
        _S177 = (_S175 >= (along_4.z));
    }
    else
    {
        _S177 = false;
    }
    var _S178 : u32;
    var _S179 : f32;
    var at_4 : vec2<f32>;
    if(_S177)
    {
        var _S180 : bool = ((dir_4.x) > 0.0f);
        if(_S180)
        {
            _S178 = u32(0);
        }
        else
        {
            _S178 = u32(1);
        }
        o_15.face_1 = _S178;
        if(_S180)
        {
            _S179 = - dir_4.z;
        }
        else
        {
            _S179 = dir_4.z;
        }
        at_4 = vec2<f32>(_S179, - dir_4.y) / vec2<f32>(_S175);
    }
    else
    {
        var _S181 : f32 = along_4.z;
        if((_S176 >= _S181))
        {
            var _S182 : bool = ((dir_4.y) > 0.0f);
            if(_S182)
            {
                _S178 = u32(2);
            }
            else
            {
                _S178 = u32(3);
            }
            o_15.face_1 = _S178;
            var _S183 : f32 = dir_4.x;
            if(_S182)
            {
                _S179 = dir_4.z;
            }
            else
            {
                _S179 = - dir_4.z;
            }
            at_4 = vec2<f32>(_S183, _S179) / vec2<f32>(_S176);
        }
        else
        {
            var _S184 : bool = ((dir_4.z) > 0.0f);
            if(_S184)
            {
                _S178 = u32(4);
            }
            else
            {
                _S178 = u32(5);
            }
            o_15.face_1 = _S178;
            if(_S184)
            {
                _S179 = dir_4.x;
            }
            else
            {
                _S179 = - dir_4.x;
            }
            at_4 = vec2<f32>(_S179, - dir_4.y) / vec2<f32>(_S181);
        }
    }
    var _S185 : vec2<f32> = vec2<f32>(0.5f);
    o_15.uv_6 = _S185 * at_4 + _S185;
    return o_15;
}

fn sky_table_pdf_0( dir_5 : vec3<f32>) -> f32
{
    var _S186 : u32 = u32(traceFrame_0.sky_turn_0.z);
    if(_S186 == u32(0))
    {
        return 0.0f;
    }
    var place_1 : CubePlace_0 = cube_place_0(turn_about_up_0(dir_5, traceFrame_0.sky_turn_0.x));
    var _S187 : vec2<u32> = min(vec2<u32>(place_1.uv_6 * vec2<f32>(f32(_S186))), vec2<u32>((_S186 - u32(1))));
    var _S188 : u32 = (place_1.face_1 * _S186 + _S187.y) * _S186 + _S187.x;
    var _S189 : u32 = u32(traceFrame_0.sky_turn_0.z);
    var _S190 : u32 = _S188 % _S189;
    var _S191 : i32 = i32(_S190);
    var _S192 : u32 = _S188 / _S189;
    var _S193 : vec3<i32> = vec3<i32>(_S191, i32(_S192), i32(0));
    return sky_cell_density_0((textureLoad((tracerSkyTable_0), ((_S193)).xy, ((_S193)).z)).z, place_1.uv_6);
}

fn unit_disk_point_0( u_4 : vec2<f32>) -> vec2<f32>
{
    var angle_0 : f32 = 6.2831854820251465f * u_4.y;
    return vec2<f32>(sqrt(u_4.x)) * vec2<f32>(cos(angle_0), sin(angle_0));
}

fn orthonormal_basis_0( n_17 : vec3<f32>,  t_8 : ptr<function, vec3<f32>>,  b_8 : ptr<function, vec3<f32>>)
{
    var _S194 : f32 = n_17.z;
    var s_11 : f32;
    if((_S194 >= 0.0f))
    {
        s_11 = 1.0f;
    }
    else
    {
        s_11 = -1.0f;
    }
    var a_9 : f32 = -1.0f / (s_11 + _S194);
    var _S195 : f32 = n_17.x;
    var _S196 : f32 = n_17.y;
    var c_7 : f32 = _S195 * _S196 * a_9;
    (*t_8) = vec3<f32>(1.0f + s_11 * _S195 * _S195 * a_9, s_11 * c_7, - s_11 * _S195);
    (*b_8) = vec3<f32>(c_7, s_11 + _S196 * _S196 * a_9, - _S196);
    return;
}

fn sun_disk_direction_0( l_13 : vec3<f32>,  tan_radius_0 : f32,  at_5 : vec2<f32>) -> vec3<f32>
{
    var t_9 : vec3<f32>;
    var b_9 : vec3<f32>;
    orthonormal_basis_0(l_13, &(t_9), &(b_9));
    return normalize(l_13 + (t_9 * vec3<f32>(at_5.x) + b_9 * vec3<f32>(at_5.y)) * vec3<f32>(tan_radius_0));
}

fn drawn_sun_direction_0( rng_6 : ptr<function, PathRng_0>) -> vec3<f32>
{
    var _S197 : vec3<f32> = traceFrame_0.light_dir_0.xyz;
    var _S198 : f32 = traceFrame_0.sky_turn_0.y;
    var l_14 : vec3<f32>;
    if((_S198 > 0.0f))
    {
        var _S199 : vec2<f32> = rng_next_pair_0(&((*rng_6)));
        l_14 = sun_disk_direction_0(_S197, _S198, unit_disk_point_0(_S199));
    }
    else
    {
        l_14 = _S197;
    }
    return l_14;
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
    var _S200 : bool = box_intersect_0(position_9, toLight_4, cloud_5, &(oT_2));
    if(!_S200)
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

fn sun_sample_0( s_12 : TracedSurface_0,  v_24 : vec3<f32>,  energy_16 : vec2<f32>,  l_15 : vec3<f32>,  radiance_7 : vec3<f32>) -> LightSample_0
{
    var o_16 : LightSample_0;
    o_16.radiance_0 = vec3<f32>(0.0f);
    o_16.l_0 = vec3<f32>(0.0f, 1.0f, 0.0f);
    o_16.distance_0 = 0.0f;
    o_16.blends_0 = u32(0);
    var o_17 : LightSample_0 = o_16;
    o_17.l_0 = l_15;
    o_17.distance_0 = 10000.0f;
    if(!layers_face_0(s_12.layers_0, s_12.normal_1, l_15))
    {
        return o_17;
    }
    o_17.radiance_0 = layered_direct_0(s_12.normal_1, v_24, l_15, s_12.albedo_0, s_12.metallic_0, s_12.roughness_0, hit_reflectance_0(s_12), radiance_7, energy_16, s_12.layers_0);
    return o_17;
}

fn sun_light_sample_0( s_13 : TracedSurface_0,  v_25 : vec3<f32>,  energy_17 : vec2<f32>,  l_16 : vec3<f32>) -> LightSample_0
{
    var _S201 : f32;
    var _S202 : vec3<f32> = TracerScene_sun_radiance_0();
    loop
    {
        if(((traceFrame_0.cloud_shadow_gate_0.x) < 0.5f))
        {
            _S201 = 1.0f;
            break;
        }
        var _S203 : CloudParams_std140_0 = traceFrame_0.cloud_params_0;
        var _S204 : Clouds_0 = cloud_unpack_0(&(_S203));
        _S201 = cloud_sun_transmittance_0(_S204, traceFrame_0.light_dir_0.xyz, s_13.position_1);
        break;
    }
    return sun_sample_0(s_13, v_25, energy_17, l_16, _S202 * vec3<f32>(_S201));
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
    var _S205 : u32;
    if((tracerInfo_0.instance_count_0) == u32(0))
    {
        _S205 = u32(4294967295);
    }
    else
    {
        _S205 = tracerInfo_0.tlas_root_0;
    }
    return _S205;
}

fn nudge_0( c_8 : f32) -> f32
{
    var _S206 : f32;
    if(((abs(c_8)) > 1.00000000317107685e-30f))
    {
        _S206 = c_8;
    }
    else
    {
        if((c_8 < 0.0f))
        {
            _S206 = -1.00000000317107685e-30f;
        }
        else
        {
            _S206 = 1.00000000317107685e-30f;
        }
    }
    return _S206;
}

fn safe_inverse_0( d_4 : vec3<f32>) -> vec3<f32>
{
    return vec3<f32>(1.0f / nudge_0(d_4.x), 1.0f / nudge_0(d_4.y), 1.0f / nudge_0(d_4.z));
}

fn longest_axis_0( d_5 : vec3<f32>) -> u32
{
    var a_10 : vec3<f32> = abs(d_5);
    var _S207 : f32 = a_10.z;
    var _S208 : f32 = a_10.x;
    var _S209 : bool;
    if((_S207 >= _S208))
    {
        _S209 = (_S207 >= (a_10.y));
    }
    else
    {
        _S209 = false;
    }
    var _S210 : u32;
    if(_S209)
    {
        _S210 = u32(2);
    }
    else
    {
        if((_S208 >= (a_10.y)))
        {
            _S210 = u32(0);
        }
        else
        {
            _S210 = u32(1);
        }
    }
    return _S210;
}

fn axis_last_0( v_26 : vec3<f32>,  axis_2 : u32) -> vec3<f32>
{
    var _S211 : vec3<f32>;
    if(axis_2 == u32(2))
    {
        _S211 = v_26;
    }
    else
    {
        if(axis_2 == u32(0))
        {
            _S211 = v_26.yzx;
        }
        else
        {
            _S211 = v_26.zxy;
        }
    }
    return _S211;
}

fn level_ray_0( origin_3 : vec3<f32>,  direction_12 : vec3<f32>) -> LevelRay_0
{
    var ray_5 : LevelRay_0;
    ray_5.origin_2 = origin_3;
    ray_5.direction_11 = direction_12;
    var _S212 : vec3<f32> = safe_inverse_0(direction_12);
    ray_5.inv_0 = _S212;
    var _S213 : u32 = longest_axis_0(direction_12);
    ray_5.axis_1 = _S213;
    var steep_0 : f32 = axis_last_0(_S212, _S213).z;
    ray_5.slant_0 = vec3<f32>(axis_last_0(direction_12, _S213).xy * vec2<f32>(steep_0), steep_0);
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
    var _S214 : vec3<f32> = min(t0_0, t1_1);
    var _S215 : vec3<f32> = max(t0_0, t1_1);
    var _S216 : f32 = max(max(_S214.x, _S214.y), max(_S214.z, tmin_2));
    var _S217 : f32;
    if((_S216 <= (min(min(_S215.x, _S215.y), min(_S215.z, tmax_3)) * 1.0000009536743164f)))
    {
        _S217 = _S216;
    }
    else
    {
        _S217 = 3.00000000549775576e+38f;
    }
    return _S217;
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
    var _S218 : f32 = c_10.z;
    return vec3<f32>(c_10.xy - ray_7.slant_0.xy * vec2<f32>(_S218), _S218 * ray_7.slant_0.z);
}

fn edge_side_0( a_12 : vec2<f32>,  b_11 : vec2<f32>) -> f32
{
    var _S219 : f32 = b_11.x;
    var _S220 : f32 = a_12.x;
    var turned_0 : bool;
    if((_S219 < _S220))
    {
        turned_0 = true;
    }
    else
    {
        if(_S219 == _S220)
        {
            turned_0 = ((b_11.y) < (a_12.y));
        }
        else
        {
            turned_0 = false;
        }
    }
    var first_4 : vec2<f32>;
    if(turned_0)
    {
        first_4 = b_11;
    }
    else
    {
        first_4 = a_12;
    }
    var last_0 : vec2<f32>;
    if(turned_0)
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
    if(turned_0)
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
    var _S221 : vec2<f32> = b_12.xy;
    var _S222 : vec2<f32> = c_11.xy;
    var _S223 : f32 = edge_side_0(_S221, _S222);
    var _S224 : vec2<f32> = a_13.xy;
    var _S225 : f32 = edge_side_0(_S222, _S224);
    var _S226 : f32 = edge_side_0(_S224, _S221);
    var w_0 : vec3<f32> = vec3<f32>(_S223, _S225, _S226);
    var inside_0 : bool;
    if(((min(_S223, min(_S225, _S226))) > 0.0f))
    {
        inside_0 = true;
    }
    else
    {
        inside_0 = ((max(_S223, max(_S225, _S226))) < 0.0f);
    }
    if(!inside_0)
    {
        return vec3<f32>(-1.0f, 0.0f, 0.0f);
    }
    var inv_2 : f32 = 1.0f / (_S223 + _S225 + _S226);
    return vec3<f32>(dot(w_0, vec3<f32>(a_13.z, b_12.z, c_11.z)) * inv_2, vec2<f32>(_S225, _S226) * vec2<f32>(inv_2));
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
    var _S227 : u32 = TracerBvh_top_root_0();
    if(_S227 == u32(4294967295))
    {
        return best_1;
    }
    var world_0 : LevelRay_0 = level_ray_0(ray_10.origin_1, ray_10.direction_8);
    var stack_0 : array<u32, i32(96)>;
    var _S228 : BvhNode_0 = TracerBvh_node_0(_S227, false);
    var live_0 : bool = ((box_entry_0(_S228, world_0.origin_2, world_0.inv_0, ray_10.tmin_1, best_1.t_2)) < 3.00000000549775576e+38f);
    var node_2 : BvhNode_0 = _S228;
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
        var _S229 : BvhNode_0 = node_2;
        var _S230 : bool;
        var node_3 : BvhNode_0;
        var blas_floor_2 : u32;
        var blas_floor_3 : u32;
        var level_4 : LevelRay_0;
        if((node_2.count_2) == u32(0))
        {
            var _S231 : BvhNode_0 = node_2;
            var _S232 : bool = blas_floor_1 != u32(4294967295);
            var _S233 : BvhNode_0 = TracerBvh_node_0(node_2.first_3, _S232);
            var _S234 : u32 = node_2.first_3 + u32(1);
            var _S235 : BvhNode_0 = TracerBvh_node_0(_S234, _S232);
            var ta_0 : f32 = box_entry_0(_S233, level_3.origin_2, level_3.inv_0, ray_10.tmin_1, best_1.t_2);
            var tb_0 : f32 = box_entry_0(_S235, level_3.origin_2, level_3.inv_0, ray_10.tmin_1, best_1.t_2);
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
                    _S230 = (sp_0 < u32(96));
                }
                else
                {
                    _S230 = false;
                }
                if(_S230)
                {
                    var _S236 : u32 = sp_0;
                    if(flip_0)
                    {
                        blas_floor_2 = _S231.first_3;
                    }
                    else
                    {
                        blas_floor_2 = _S234;
                    }
                    stack_0[_S236] = blas_floor_2;
                    sp_0 = sp_0 + u32(1);
                }
                if(flip_0)
                {
                    node_2 = _S235;
                }
                else
                {
                    node_2 = _S233;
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
                var _S237 : BvhNode_0 = node_2;
                var _S238 : BvhEntry_0 = TracerBvh_enter_0(node_2.first_3, ray_10);
                var level_5 : LevelRay_0 = level_ray_0(_S238.origin_5, _S238.direction_13);
                var _S239 : BvhNode_0 = TracerBvh_node_0(_S238.root_0, true);
                if(((box_entry_0(_S239, level_5.origin_2, level_5.inv_0, ray_10.tmin_1, best_1.t_2)) < 3.00000000549775576e+38f))
                {
                    node_2 = _S239;
                    blas_floor_1 = sp_0;
                    level_3 = level_5;
                    instance_8 = _S237.first_3;
                    continue;
                }
                blas_floor_2 = sp_0;
                level_4 = level_5;
                node_3 = _S239;
                blas_floor_3 = _S237.first_3;
            }
            else
            {
                blas_floor_2 = u32(0);
                loop
                {
                    if((blas_floor_2 < (_S229.count_2)))
                    {
                    }
                    else
                    {
                        break;
                    }
                    var triangle_8 : u32 = node_2.first_3 + blas_floor_2;
                    var _S240 : BvhCorners_0 = TracerBvh_corners_0(triangle_8);
                    var hit_4 : vec3<f32> = intersect_triangle_0(level_3, _S240.p0_1, _S240.p1_1, _S240.p2_1);
                    var _S241 : f32 = hit_4.x;
                    if((_S241 < (ray_10.tmin_1)))
                    {
                        _S230 = true;
                    }
                    else
                    {
                        _S230 = !trace_closer_0(_S241, instance_8, triangle_8, best_1);
                    }
                    if(_S230)
                    {
                        blas_floor_2 = blas_floor_2 + u32(1);
                        continue;
                    }
                    if(_S240.masked_0)
                    {
                        if(TracerBvh_lets_through_0(BvhCandidate_x24init_0(instance_8, triangle_8, hit_4.yz, ((dot(cross(_S240.p1_1 - _S240.p0_1, _S240.p2_1 - _S240.p0_1), level_3.direction_11)) < 0.0f)), ray_10))
                        {
                            blas_floor_2 = blas_floor_2 + u32(1);
                            continue;
                        }
                    }
                    best_1.t_2 = _S241;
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
            var _S242 : BvhNode_0 = TracerBvh_node_0(stack_0[sp_2], blas_floor_0 != u32(4294967295));
            if(((box_entry_0(_S242, level_2.origin_2, level_2.inv_0, ray_10.tmin_1, best_1.t_2)) < 3.00000000549775576e+38f))
            {
                live_0 = true;
                node_2 = _S242;
                sp_0 = sp_2;
                break;
            }
            blas_floor_3 = blas_floor_0;
            level_6 = level_2;
            node_4 = _S242;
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

fn shadowed_0( s_14 : TracedSurface_0,  light_4 : LightSample_0) -> vec3<f32>
{
    var _S243 : bool;
    if((any((((light_4.radiance_0) > vec3<f32>(0.0f))))))
    {
        var ray_12 : TraceRay_0;
        ray_12.origin_1 = s_14.position_1 + s_14.face_normal_0 * vec3<f32>(9.9999997473787516e-05f);
        ray_12.tmin_1 = 0.0010000000474974513f;
        ray_12.direction_8 = light_4.l_0;
        ray_12.tmax_1 = min(light_4.distance_0, 10000.0f);
        ray_12.blends_2 = light_4.blends_0;
        _S243 = !trace_any_0(ray_12);
    }
    else
    {
        _S243 = false;
    }
    var _S244 : vec3<f32>;
    if(_S243)
    {
        _S244 = light_4.radiance_0;
    }
    else
    {
        _S244 = vec3<f32>(0.0f);
    }
    return _S244;
}

fn next_event_0( s_15 : TracedSurface_0,  takes_light_0 : bool,  bounces_0 : bool,  arrived_1 : TracedSegment_0,  energy_18 : vec2<f32>,  throughput_0 : vec3<f32>,  fog_1 : PathFog_0,  rng_7 : ptr<function, PathRng_0>) -> vec3<f32>
{
    var v_27 : vec3<f32> = - arrived_1.direction_1;
    if(((traceFrame_0.furnace_0.w) > 0.5f))
    {
        return vec3<f32>(0.0f);
    }
    var o_18 : LightSample_0;
    var _S245 : vec3<f32> = vec3<f32>(0.0f);
    o_18.radiance_0 = _S245;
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
        var _S246 : vec3<f32> = drawn_sun_direction_0(&((*rng_7)));
        lights_1[i32(0)] = sun_light_sample_0(s_15, v_27, energy_18, _S246);
        var _S247 : LightSample_0 = picked_punctual_sample_0(s_15, v_27, energy_18, &((*rng_7)));
        lights_1[i32(1)] = _S247;
        if(bounces_0)
        {
            var _S248 : LightSample_0 = sky_light_sample_0(s_15, v_27, energy_18, &((*rng_7)));
            lights_1[i32(2)] = _S248;
            var _S249 : LightSample_0 = emitter_light_sample_0(s_15, arrived_1, energy_18, &((*rng_7)));
            lights_1[i32(3)] = _S249;
        }
        lights_1[i32(0)].radiance_0 = lights_1[i32(0)].radiance_0 * throughput_0;
        lights_1[i32(1)].radiance_0 = lights_1[i32(1)].radiance_0 * throughput_0;
        lights_1[i32(2)].radiance_0 = lights_1[i32(2)].radiance_0 * throughput_0;
        lights_1[i32(3)].radiance_0 = lights_1[i32(3)].radiance_0 * throughput_0;
    }
    var i_3 : u32 = u32(0);
    var lit_0 : vec3<f32> = _S245;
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
            from_0 = s_15;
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
    var _S250 : vec2<f32> = dir_7.xz;
    var _S251 : vec2<f32> = sun_2.xz;
    var column_0 : f32 = min(0.5f * length(_S250 / vec2<f32>(max(length(_S250), 9.99999997475242708e-07f)) - _S251 / vec2<f32>(max(length(_S251), 9.99999997475242708e-07f))), 1.0f) * 63.0f;
    var over_0 : f32 = over_horizon_0(dir_7);
    if((over_0 < 0.0f))
    {
        return vec2<f32>(column_0, 47.0f - 47.0f * sqrt(min(- over_0 / 1.5582575798034668f, 1.0f)));
    }
    return vec2<f32>(column_0, 48.0f + 47.0f * sqrt(min(over_0 / 1.5833351612091064f, 1.0f)));
}

fn TracerSkyViewTexels_texel_0( at_6 : vec2<i32>) -> vec3<f32>
{
    var _S252 : vec3<i32> = vec3<i32>(at_6, i32(0));
    return (textureLoad((tracerSkyView_0), ((_S252)).xy, ((_S252)).z)).xyz;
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
    var _S253 : vec2<i32> = min(vec2<i32>(place_2), vec2<i32>(i32(62), last_row_0));
    var blend_0 : vec2<f32> = place_2 - vec2<f32>(_S253);
    var _S254 : vec3<f32> = vec3<f32>(blend_0.x);
    return mix(mix(TracerSkyViewTexels_texel_0(_S253), TracerSkyViewTexels_texel_0(_S253 + vec2<i32>(i32(1), i32(0))), _S254), mix(TracerSkyViewTexels_texel_0(_S253 + vec2<i32>(i32(0), i32(1))), TracerSkyViewTexels_texel_0(_S253 + vec2<i32>(i32(1), i32(1))), _S254), vec3<f32>(blend_0.y));
}

fn sky_view_sun_0( dir_9 : vec3<f32>,  sun_4 : vec3<f32>,  light_5 : vec3<f32>,  tan_radius_1 : f32) -> vec3<f32>
{
    var along_5 : f32 = dot(dir_9, sun_4);
    var _S255 : bool;
    if((tan_radius_1 <= 0.0f))
    {
        _S255 = true;
    }
    else
    {
        _S255 = (along_5 <= 0.0f);
    }
    if(_S255)
    {
        _S255 = true;
    }
    else
    {
        _S255 = ((over_horizon_0(dir_9)) < 0.0f);
    }
    if(_S255)
    {
        return vec3<f32>(0.0f);
    }
    return light_5 * vec3<f32>((10.0f * (1.0f - smoothstep(0.89999997615814209f, 1.1000000238418579f, length(cross(dir_9, sun_4)) / (along_5 * tan_radius_1)))));
}

fn computed_sky_0( dir_10 : vec3<f32>,  sun_5 : vec3<f32>,  light_6 : vec3<f32>,  tan_radius_2 : f32) -> vec3<f32>
{
    return sky_view_radiance_0(dir_10, sun_5) + sky_view_sun_0(dir_10, sun_5, light_6, tan_radius_2);
}

fn hdr_safe_0( radiance_8 : vec3<f32>) -> vec3<f32>
{
    var _S256 : vec3<f32> = vec3<f32>(0.0f);
    return clamp(select(radiance_8, _S256, ((((bitcast<vec3<u32>>((radiance_8))) & (vec3<u32>(u32(2147483647))))) > vec3<u32>(u32(2139095040)))), _S256, vec3<f32>(65000.0f));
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
    var _S257 : f32 = max(dot(dir_11, normalize(lightDir_0)), 0.0f);
    return vec3<f32>(1.0f, 0.94999998807907104f, 0.85000002384185791f) * vec3<f32>((pow(_S257, 1200.0f) * 24.0f + pow(_S257, 48.0f) * 0.5f)) * vec3<f32>((intensity_0 * 0.40000000596046448f));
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
            var _S258 : vec3<f32> = drawn_sky_0(mode_4, sky_3, dir_13, sun_6, traceFrame_0.light_dir_0.w);
            sky_3 = _S258;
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
                var _S259 : CloudParams_std140_0 = traceFrame_0.cloud_params_0;
                var _S260 : Clouds_0 = cloud_unpack_0(&(_S259));
                sky_3 = sky_3 * vec3<f32>(cloud_sky_transmittance_0(_S260, traceFrame_0.light_dir_0.xyz, origin_6, dir_13));
            }
            var _S261 : vec3<f32> = sky_3 * vec3<f32>(traceFrame_0.light_radiance_0.w);
            var _S262 : f32 = sky_table_pdf_0(dir_13);
            sky_3 = _S261 * vec3<f32>(power_heuristic_0(pdf_7, _S262));
        }
    }
    return sky_3;
}

fn SurfaceLayers_x24init_0( coat_1 : f32,  coat_roughness_1 : f32,  coat_normal_1 : vec3<f32>,  coat_energy_1 : vec2<f32>,  sheen_3 : vec3<f32>,  sheen_roughness_1 : f32,  sheen_seen_1 : f32,  anisotropy_1 : f32,  stretch_3 : vec3<f32>,  stretch_alpha_1 : vec2<f32>) -> SurfaceLayers_0
{
    var _S263 : SurfaceLayers_0;
    _S263.coat_0 = coat_1;
    _S263.coat_roughness_0 = coat_roughness_1;
    _S263.coat_normal_0 = coat_normal_1;
    _S263.coat_energy_0 = coat_energy_1;
    _S263.sheen_0 = sheen_3;
    _S263.sheen_roughness_0 = sheen_roughness_1;
    _S263.sheen_seen_0 = sheen_seen_1;
    _S263.anisotropy_0 = anisotropy_1;
    _S263.stretch_0 = stretch_3;
    _S263.stretch_alpha_0 = stretch_alpha_1;
    return _S263;
}

fn TracedSurface_x24init_0( position_10 : vec3<f32>,  face_normal_3 : vec3<f32>,  normal_12 : vec3<f32>,  albedo_14 : vec3<f32>,  emissive_3 : vec3<f32>,  metallic_14 : f32,  dielectric_3 : vec4<f32>,  roughness_23 : f32,  occlusion_2 : f32,  coverage_1 : f32,  unlit_1 : bool,  layers_22 : SurfaceLayers_0,  emitter_density_1 : f32) -> TracedSurface_0
{
    var _S264 : TracedSurface_0;
    _S264.position_1 = position_10;
    _S264.face_normal_0 = face_normal_3;
    _S264.normal_1 = normal_12;
    _S264.albedo_0 = albedo_14;
    _S264.emissive_0 = emissive_3;
    _S264.metallic_0 = metallic_14;
    _S264.dielectric_0 = dielectric_3;
    _S264.roughness_0 = roughness_23;
    _S264.occlusion_0 = occlusion_2;
    _S264.coverage_0 = coverage_1;
    _S264.unlit_0 = unlit_1;
    _S264.layers_0 = layers_22;
    _S264.emitter_density_0 = emitter_density_1;
    return _S264;
}

fn no_path_fog_0() -> PathFog_0
{
    var o_19 : PathFog_0;
    o_19.left_0 = vec3<f32>(1.0f);
    var _S265 : vec3<f32> = vec3<f32>(0.0f);
    o_19.sky_2 = _S265;
    var _S266 : vec2<f32> = vec2<f32>(0.0f);
    o_19.point_0 = TracedSurface_x24init_0(_S265, _S265, _S265, _S265, _S265, 0.0f, vec4<f32>(0.0f), 0.0f, 0.0f, 0.0f, false, SurfaceLayers_x24init_0(0.0f, 0.0f, _S265, _S266, _S265, 0.0f, 0.0f, 0.0f, _S265, _S266), 0.0f);
    var o_20 : LightSample_0;
    o_20.radiance_0 = _S265;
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
     down_1 : vec4<f32>,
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
    fog_2.down_1 = traceFrame_0.fog_0.down_0;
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
    var below_2 : f32 = fog_air_below_0(fog_7.eye_height_0) + depth_0 * rise_in_heights_0 / fog_7.density_2;
    var height_3 : f32;
    if((below_2 < -1.0f))
    {
        height_3 = below_2 + 1.0f;
    }
    else
    {
        height_3 = - log(max(- below_2, 1.00000000317107685e-30f));
    }
    return (height_3 - fog_7.eye_height_0) / rise_in_heights_0;
}

fn fog_drawn_distance_0( fog_8 : Fog_0,  rise_2 : f32,  distance_5 : f32,  u_5 : f32) -> f32
{
    return clamp(fog_distance_0(fog_8, rise_2, - log(max(1.0f - u_5 * (1.0f - exp(- fog_optical_depth_0(fog_8, rise_2, distance_5))), 1.00000001168609742e-07f))), 0.0f, distance_5);
}

fn phase_HG_0( cosTheta_0 : f32,  g_1 : f32) -> f32
{
    var _S267 : f32 = g_1 * g_1;
    var denom_1 : f32 = 1.0f + _S267 - 2.0f * g_1 * cosTheta_0;
    return 0.07957746833562851f * ((1.0f - _S267) / (denom_1 * sqrt(denom_1)));
}

fn fog_glow_0( fog_9 : Fog_0,  dir_15 : vec3<f32>) -> vec3<f32>
{
    return fog_9.sun_7 * vec3<f32>(phase_HG_0(dot(dir_15, fog_9.to_sun_1), fog_9.anisotropy_2));
}

fn path_fog_0( dir_16 : vec3<f32>,  hit_5 : bool,  position_11 : vec3<f32>,  rng_8 : ptr<function, PathRng_0>) -> PathFog_0
{
    var o_21 : PathFog_0 = no_path_fog_0();
    var _S268 : Fog_0 = TracerScene_fog_0();
    if(((traceFrame_0.furnace_0.w) > 0.5f))
    {
        return o_21;
    }
    var distance_6 : f32;
    if(hit_5)
    {
        distance_6 = dot(position_11 - _S268.eye_1, dir_16);
    }
    else
    {
        distance_6 = fog_sky_distance_0(_S268);
    }
    var _S269 : bool;
    if(hit_5)
    {
        _S269 = ((_S268.far_takes_1.x) > 0.0f);
    }
    else
    {
        _S269 = false;
    }
    if(_S269)
    {
        var _S270 : vec3<f32> = far_air_left_0(_S268, distance_6);
        o_21.left_0 = _S270;
        o_21.sky_2 = far_air_light_0(_S268, dir_16) * (vec3<f32>(1.0f) - _S270);
    }
    if(((_S268.density_2) <= 0.0f))
    {
        return o_21;
    }
    var _S271 : f32 = dir_16.y;
    var left_1 : f32 = exp(- fog_optical_depth_0(_S268, _S271, distance_6));
    var _S272 : vec3<f32> = vec3<f32>(left_1);
    o_21.left_0 = o_21.left_0 * _S272;
    var _S273 : f32 = 1.0f - left_1;
    o_21.sky_2 = o_21.sky_2 * _S272 + _S268.sky_4 * vec3<f32>(_S273);
    var _S274 : f32 = rng_next_0(&((*rng_8)));
    var _S275 : vec3<f32> = _S268.eye_1 + dir_16 * vec3<f32>(fog_drawn_distance_0(_S268, _S271, distance_6, _S274));
    o_21.point_0.position_1 = _S275;
    var _S276 : vec3<f32> = drawn_sun_direction_0(&((*rng_8)));
    o_21.sun_1.l_0 = _S276;
    o_21.sun_1.distance_0 = 10000.0f;
    var _S277 : vec3<f32> = fog_glow_0(_S268, dir_16);
    loop
    {
        if(((traceFrame_0.cloud_shadow_gate_0.x) < 0.5f))
        {
            distance_6 = 1.0f;
            break;
        }
        var _S278 : CloudParams_std140_0 = traceFrame_0.cloud_params_0;
        var _S279 : Clouds_0 = cloud_unpack_0(&(_S278));
        distance_6 = cloud_sun_transmittance_0(_S279, traceFrame_0.light_dir_0.xyz, _S275);
        break;
    }
    o_21.sun_1.radiance_0 = _S277 * vec3<f32>((_S273 * distance_6));
    return o_21;
}

fn furnace_surface_0( s_16 : TracedSurface_0) -> TracedSurface_0
{
    var _S280 : TracedSurface_0 = s_16;
    var _S281 : vec2<f32> = traceFrame_0.furnace_0.yz;
    _S280.albedo_0 = vec3<f32>(1.0f);
    _S280.emissive_0 = vec3<f32>(0.0f);
    _S280.unlit_0 = false;
    _S280.layers_0 = no_layers_0();
    _S280.metallic_0 = _S281.x;
    _S280.roughness_0 = clamp(_S281.y, 0.045000001788139343f, 1.0f);
    return _S280;
}

struct SkySeen_0
{
     diffuse_0 : vec3<f32>,
     mirror_1 : vec3<f32>,
};

struct SkyLight_0
{
     irradiance_0 : vec3<f32>,
     reflection_0 : vec3<f32>,
     energy_19 : vec2<f32>,
};

fn TracerAmbientMaps_energy_0( nDotV_0 : f32,  roughness_24 : f32) -> vec2<f32>
{
    return (textureSampleLevel((tracerBrdfLut_0), (tracerIblSampler_0), (vec2<f32>(nDotV_0, roughness_24)), (0.0f))).xy;
}

fn TracerAmbientMaps_irradiance_0( n_18 : vec3<f32>) -> vec3<f32>
{
    return (textureSampleLevel((tracerIrradiance_0), (tracerIblSampler_0), (n_18), (0.0f))).xyz;
}

fn TracerAmbientMaps_reflection_0( r_1 : vec3<f32>,  roughness_25 : f32) -> vec3<f32>
{
    return (textureSampleLevel((tracerPrefiltered_0), (tracerIblSampler_0), (r_1), (roughness_25 * f32(traceFrame_0.lights_0.z)))).xyz;
}

fn hemisphere_irradiance_0( n_19 : vec3<f32>) -> vec3<f32>
{
    var _S282 : f32 = n_19.y;
    return mix(vec3<f32>(0.18000000715255737f, 0.15999999642372131f, 0.15000000596046448f) * vec3<f32>(0.69999998807907104f), mix(vec3<f32>(0.55000001192092896f, 0.62000000476837158f, 0.72000002861022949f), vec3<f32>(0.090000003576278687f, 0.15999999642372131f, 0.34999999403953552f), vec3<f32>(pow(clamp(_S282, 0.0f, 1.0f), 0.69999998807907104f))), vec3<f32>(clamp(_S282 * 0.5f + 0.5f, 0.0f, 1.0f)));
}

fn sky_light_0( baked_2 : bool,  sky_yaw_0 : f32,  ground_0 : vec3<f32>,  n_20 : vec3<f32>,  r_2 : vec3<f32>,  n_dot_v_6 : f32,  roughness_26 : f32,  surfaceEnergy_0 : vec2<f32>,  seen_1 : SkySeen_0) -> SkyLight_0
{
    var down_2 : f32 = share_below_horizon_0(n_20.y, 1.0f);
    var aside_2 : f32 = share_below_horizon_0(r_2.y, roughness_26);
    var lit_2 : vec3<f32>;
    var irradiance_1 : vec3<f32>;
    var reflection_1 : vec3<f32>;
    var energy_20 : vec2<f32>;
    if(baked_2)
    {
        var _S283 : vec2<f32> = TracerAmbientMaps_energy_0(max(n_dot_v_6, 0.0f), roughness_26);
        var _S284 : vec3<f32> = TracerAmbientMaps_irradiance_0(turn_about_up_0(n_20, sky_yaw_0));
        var _S285 : vec3<f32> = TracerAmbientMaps_reflection_0(turn_about_up_0(r_2, sky_yaw_0), roughness_26);
        if((all(((ground_0 <= vec3<f32>(0.0f))))))
        {
            var irradiance_2 : vec3<f32> = _S284 * vec3<f32>(mix(seen_1.diffuse_0.x, seen_1.diffuse_0.y, down_2));
            var reflection_2 : vec3<f32> = _S285 * vec3<f32>(mix(seen_1.mirror_1.x, seen_1.mirror_1.y, aside_2));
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
            var _S286 : vec3<f32> = _S284 * vec3<f32>(seen_1.diffuse_0.x) + ground_0 * vec3<f32>((down_2 * seen_1.diffuse_0.y));
            var _S287 : vec3<f32> = _S285 * vec3<f32>(seen_1.mirror_1.x) + ground_0 * vec3<f32>((aside_2 * seen_1.mirror_1.y));
            lit_2 = ground_0;
            irradiance_1 = _S286;
            reflection_1 = _S287;
        }
        energy_20 = _S283;
    }
    else
    {
        var irradiance_3 : vec3<f32> = hemisphere_irradiance_0(n_20) * vec3<f32>(mix(seen_1.diffuse_0.x, seen_1.diffuse_0.y, down_2));
        var _S288 : vec3<f32> = mix(sky_gradient_0(r_2) * vec3<f32>(mix(seen_1.mirror_1.x, seen_1.mirror_1.y, aside_2)), irradiance_3, vec3<f32>((roughness_26 * roughness_26)));
        lit_2 = hemisphere_irradiance_0(vec3<f32>(0.0f, -1.0f, 0.0f));
        energy_20 = surfaceEnergy_0;
        irradiance_1 = irradiance_3;
        reflection_1 = _S288;
    }
    var light_7 : SkyLight_0;
    light_7.irradiance_0 = irradiance_1 + lit_2 * vec3<f32>(seen_1.diffuse_0.z);
    light_7.reflection_0 = reflection_1 + lit_2 * vec3<f32>(seen_1.mirror_1.z);
    light_7.energy_19 = energy_20;
    return light_7;
}

fn ambient_split_sum_0( irradiance_4 : vec3<f32>,  reflection_3 : vec3<f32>,  albedo_15 : vec3<f32>,  metallic_15 : f32,  reflectance_15 : vec4<f32>,  energy_21 : vec2<f32>) -> vec3<f32>
{
    var specularAlbedo_0 : vec3<f32> = specular_albedo_0(energy_21, reflectance_15);
    return saturate(vec3<f32>(1.0f) - specularAlbedo_0) * vec3<f32>((1.0f - metallic_15)) * albedo_15 * irradiance_4 + reflection_3 * specularAlbedo_0;
}

fn sky_ambient_0( baked_3 : bool,  sky_yaw_1 : f32,  ground_1 : vec3<f32>,  n_21 : vec3<f32>,  v_28 : vec3<f32>,  albedo_16 : vec3<f32>,  metallic_16 : f32,  roughness_27 : f32,  reflectance_16 : vec4<f32>,  surfaceEnergy_1 : vec2<f32>,  seen_2 : SkySeen_0) -> vec3<f32>
{
    var _S289 : SkyLight_0 = sky_light_0(baked_3, sky_yaw_1, ground_1, n_21, reflect(- v_28, n_21), dot(n_21, v_28), roughness_27, surfaceEnergy_1, seen_2);
    return ambient_split_sum_0(_S289.irradiance_0, _S289.reflection_0, albedo_16, metallic_16, reflectance_16, _S289.energy_19);
}

fn sky_all_seen_0() -> SkySeen_0
{
    var seen_3 : SkySeen_0;
    const _S290 : vec3<f32> = vec3<f32>(1.0f, 1.0f, 0.0f);
    seen_3.diffuse_0 = _S290;
    seen_3.mirror_1 = _S290;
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

fn sky_seen_0( grid_0 : ptr<function, SkyVisibilityGrid_std140_0>,  position_12 : vec3<f32>,  n_22 : vec3<f32>,  v_29 : vec3<f32>,  roughness_28 : f32) -> SkySeen_0
{
    var _S291 : vec4<f32> = (*grid_0).extent_cell_0;
    var cell_2 : f32 = (*grid_0).extent_cell_0.w;
    if((cell_2 <= 0.0f))
    {
        return sky_all_seen_0();
    }
    var extent_0 : vec3<f32> = _S291.xyz;
    var _S292 : f32 = extent_0.z;
    var turn_0 : mat3x3<f32> = mat3x3<f32>((*grid_0).across_1.xyz * vec3<f32>(extent_0.x), (*grid_0).up_0.xyz * vec3<f32>(extent_0.y), (*grid_0).along_0.xyz * vec3<f32>(_S292));
    var normal_13 : vec3<f32> = normalize((((n_22) * (turn_0))));
    var mirror_2 : vec3<f32> = normalize((((reflect(- v_29, n_22)) * (turn_0))));
    var at_7 : vec4<f32> = vec4<f32>(position_12, 1.0f);
    var _S293 : f32 = 0.5f * cell_2;
    var _S294 : vec3<f32> = vec3<f32>(dot((*grid_0).across_1, at_7), dot((*grid_0).up_0, at_7), dot((*grid_0).along_0, at_7)) + normal_13 * (vec3<f32>(_S293) / extent_0);
    var place_4 : vec3<f32> = _S294;
    var rim_0 : f32 = _S293 / _S292;
    place_4[i32(2)] = clamp(_S294.z, rim_0, 1.0f - rim_0);
    var _S295 : vec4<f32> = TracerSkyVisibility_texel_0(vec3<f32>(place_4.xy, place_4.z / 3.0f));
    var _S296 : vec4<f32> = TracerSkyVisibility_texel_0(vec3<f32>(place_4.xy, (place_4.z + 1.0f) / 3.0f));
    var _S297 : vec4<f32> = TracerSkyVisibility_texel_0(vec3<f32>(place_4.xy, (place_4.z + 2.0f) / 3.0f));
    var seen_4 : SkySeen_0;
    seen_4.diffuse_0 = sky_shares_0(_S295, _S296, _S297, normal_13, sky_mean_height_0(normal_13.y), 0.66666668653488159f);
    var _S298 : f32 = mirror_2.y;
    seen_4.mirror_1 = sky_shares_0(_S295, _S296, _S297, mirror_2, mix(abs(_S298), sky_mean_height_0(_S298), roughness_28), mix(1.0f, 0.66666668653488159f, roughness_28));
    return seen_4;
}

fn emitter_density_2( instance_9 : u32,  triangle_9 : u32) -> f32
{
    if((TracerScene_emitter_instances_0()) == u32(0))
    {
        return 0.0f;
    }
    var _S299 : EmitterCell_0 = TracerScene_emitter_instance_0(instance_9);
    if(((_S299.chance_0) <= 0.0f))
    {
        return 0.0f;
    }
    var _S300 : u32 = _S299.item_0 + u32(1);
    var count_3 : u32 = TracerScene_emitter_triangle_0(_S299.item_0).item_0;
    var low_1 : u32 = _S300;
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
        var _S301 : u32 = low_1 + ahead_2;
        if(((TracerScene_emitter_triangle_0(_S301).item_0) <= triangle_9))
        {
            low_1 = _S301;
        }
        count_3 = count_3 - ahead_2;
    }
    var _S302 : EmitterCell_0 = TracerScene_emitter_triangle_0(low_1);
    if((_S302.item_0) != triangle_9)
    {
        return 0.0f;
    }
    return density_over_0(_S299.chance_0 * _S302.chance_0, emitter_span_0(TracerScene_emitter_corners_0(instance_9, triangle_9)));
}

struct PathDepth_0
{
     wanted_0 : bool,
     ray_13 : TracedSegment_0,
     hit_6 : bool,
     position_13 : vec3<f32>,
     albedo_17 : vec3<f32>,
     normal_14 : vec3<f32>,
};

fn russian_roulette_survives_0( bounce_3 : u32,  throughput_1 : ptr<function, vec3<f32>>,  rng_9 : ptr<function, PathRng_0>) -> bool
{
    if((bounce_3 < u32(3)))
    {
        return true;
    }
    var survival_0 : f32 = clamp(max((*throughput_1).x, max((*throughput_1).y, (*throughput_1).z)), 0.05000000074505806f, 0.94999998807907104f);
    var _S303 : f32 = rng_next_0(&((*rng_9)));
    if((_S303 > survival_0))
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

fn sheen_energy_0( n_dot_v_7 : f32,  roughness_29 : f32) -> f32
{
    var u_6 : f32 = 2.0f * sqrt(clamp(n_dot_v_7, 9.9999997473787516e-05f, 1.0f)) - 1.0f;
    var _S304 : vec4<f32> = vec4<f32>((2.7000000476837158f * sqrt(clamp(roughness_29, 0.070000000298023224f, 1.0f)) - 1.7000000476837158f));
    var _S305 : f32 = u_6 * u_6;
    return exp(dot(((((vec4<f32>(0.62050002813339233f, 1.2259500026702881f, 0.1979299932718277f, -0.2125999927520752f) * _S304 + vec4<f32>(-1.1440900564193726f, -2.0266199111938477f, -1.0843700170516968f, -0.11653999984264374f)) * _S304 + vec4<f32>(0.33842000365257263f, 1.5206600427627563f, 1.5649000406265259f, 0.45194000005722046f)) * _S304 + vec4<f32>(0.027739999815821648f, -1.8876199722290039f, -1.3797199726104736f, -0.24627000093460083f)) * _S304 + vec4<f32>(0.67765998840332031f, 2.0054600238800049f, 1.4270700216293335f, 0.49434998631477356f)) * _S304 + vec4<f32>(-1.1346999406814575f, -1.7041300535202026f, -0.94463998079299927f, -0.4380899965763092f), vec4<f32>(1.0f, u_6, _S305, _S305 * u_6)));
}

fn stretched_alpha_0( roughness_30 : f32,  strength_1 : f32) -> vec2<f32>
{
    var _S306 : f32 = max(roughness_30, 0.045000001788139343f);
    var across_8 : f32 = _S306 * _S306;
    return vec2<f32>(mix(across_8, 1.0f, strength_1 * strength_1), across_8);
}

fn sample_ggx_visible_normal_0( v_30 : vec3<f32>,  alpha_9 : f32,  u_7 : vec2<f32>) -> vec3<f32>
{
    var vh_0 : vec3<f32> = normalize(vec3<f32>(alpha_9 * v_30.x, alpha_9 * v_30.y, v_30.z));
    var _S307 : f32 = vh_0.x;
    var _S308 : f32 = vh_0.y;
    var length_squared_0 : f32 = _S307 * _S307 + _S308 * _S308;
    var t1_2 : vec3<f32>;
    if((length_squared_0 > 0.0f))
    {
        t1_2 = vec3<f32>(- _S308, _S307, 0.0f) / vec3<f32>(sqrt(length_squared_0));
    }
    else
    {
        t1_2 = vec3<f32>(1.0f, 0.0f, 0.0f);
    }
    var r_3 : f32 = sqrt(u_7.x);
    var phi_0 : f32 = 6.2831854820251465f * u_7.y;
    var p1_3 : f32 = r_3 * cos(phi_0);
    var s_17 : f32 = 0.5f * (1.0f + vh_0.z);
    var _S309 : f32 = 1.0f - p1_3 * p1_3;
    var p2_3 : f32 = (1.0f - s_17) * sqrt(max(_S309, 0.0f)) + s_17 * (r_3 * sin(phi_0));
    var nh_0 : vec3<f32> = vec3<f32>(p1_3) * t1_2 + vec3<f32>(p2_3) * cross(vh_0, t1_2) + vec3<f32>(sqrt(max(_S309 - p2_3 * p2_3, 0.0f))) * vh_0;
    return normalize(vec3<f32>(alpha_9 * nh_0.x, alpha_9 * nh_0.y, max(nh_0.z, 9.99999997475242708e-07f)));
}

fn stretched_normal_0( v_31 : vec3<f32>,  alpha_10 : vec2<f32>,  u_8 : vec2<f32>) -> vec3<f32>
{
    var h_7 : vec3<f32> = sample_ggx_visible_normal_0(normalize(vec3<f32>(alpha_10 * v_31.xy, v_31.z)), 1.0f, u_8);
    return normalize(vec3<f32>(alpha_10 * h_7.xy, h_7.z));
}

fn stretched_energy_0( v_32 : vec3<f32>,  alpha_11 : vec2<f32>) -> vec2<f32>
{
    var view_0 : vec3<f32> = vec3<f32>(v_32.xy, max(v_32.z, 9.9999997473787516e-05f));
    var _S310 : vec2<f32> = vec2<f32>(0.0f);
    var i_4 : u32 = u32(0);
    var kept_2 : vec2<f32> = _S310;
    loop
    {
        if((i_4 < u32(32)))
        {
        }
        else
        {
            break;
        }
        var _S311 : f32 = f32(i_4);
        var h_8 : vec3<f32> = stretched_normal_0(view_0, alpha_11, vec2<f32>((_S311 + 0.5f) / 32.0f, fract(_S311 * 0.6180340051651001f + 0.90625f)));
        var v_dot_h_0 : f32 = dot(view_0, h_8);
        var l_17 : vec3<f32> = vec3<f32>((2.0f * v_dot_h_0)) * h_8 - view_0;
        if(((l_17.z) <= 0.0f))
        {
            i_4 = i_4 + u32(1);
            continue;
        }
        var grazing_0 : f32 = pow(clamp(1.0f - v_dot_h_0, 0.0f, 1.0f), 5.0f);
        kept_2 = kept_2 + vec2<f32>(stretched_masking_0(l_17, alpha_11, true)) * vec2<f32>(1.0f - grazing_0, grazing_0);
        i_4 = i_4 + u32(1);
    }
    var aside_3 : vec2<f32> = alpha_11 * view_0.xy;
    var _S312 : f32 = view_0.z;
    return kept_2 * vec2<f32>((stretched_masking_0(view_0, alpha_11, true) / (2.0f * _S312 / (_S312 + sqrt(dot(aside_3, aside_3) + _S312 * _S312)) * 32.0f)));
}

fn layers_toward_0( layers_23 : ptr<function, SurfaceLayers_0>,  n_23 : vec3<f32>,  v_33 : vec3<f32>,  roughness_31 : f32) -> vec2<f32>
{
    coat_toward_0(&((*layers_23)), n_23, v_33);
    if(has_sheen_0((*layers_23)))
    {
        (*layers_23).sheen_seen_0 = sheen_energy_0(dot(n_23, v_33), (*layers_23).sheen_roughness_0);
    }
    if((((*layers_23).anisotropy_0) > 0.0f))
    {
        var stretch_4 : vec3<f32> = (*layers_23).stretch_0 - n_23 * vec3<f32>(dot(n_23, (*layers_23).stretch_0));
        if(((dot(stretch_4, stretch_4)) < 9.9999997473787516e-05f))
        {
            (*layers_23).anisotropy_0 = 0.0f;
        }
        else
        {
            var _S313 : vec3<f32> = normalize(stretch_4);
            (*layers_23).stretch_0 = _S313;
            var _S314 : vec2<f32> = stretched_alpha_0(roughness_31, (*layers_23).anisotropy_0);
            (*layers_23).stretch_alpha_0 = _S314;
            return stretched_energy_0(stretched_frame_0(n_23, _S313, v_33), _S314);
        }
    }
    return ggx_energy_0(dot(n_23, v_33), roughness_31);
}

fn emission_share_0( s_18 : TracedSurface_0,  ray_15 : TracedSegment_0,  bounce_4 : u32,  pdf_8 : f32) -> f32
{
    if(bounce_4 == u32(0))
    {
        return 1.0f;
    }
    return power_heuristic_0(pdf_8, emitter_pdf_0(s_18.emitter_density_0, s_18.face_normal_0, ray_15.direction_1, distance(s_18.position_1, ray_15.origin_0)));
}

fn denoise_on_plane_0( centre_1 : vec3<f32>,  position_14 : vec3<f32>,  normal_15 : vec3<f32>,  distance_7 : f32) -> bool
{
    return ((abs(dot(normal_15, centre_1 - position_14))) <= (0.0099999997764825821f * distance_7));
}

fn layered_albedo_0( below_3 : vec3<f32>,  layers_24 : SurfaceLayers_0) -> vec3<f32>
{
    return below_3 * vec3<f32>(layers_transmission_0(layers_24)) + sheen_albedo_0(layers_24) * vec3<f32>(coat_transmission_0(layers_24)) + vec3<f32>(coat_albedo_0(layers_24));
}

fn denoise_albedo_0( albedo_18 : vec3<f32>,  metallic_17 : f32,  reflectance_17 : vec3<f32>,  fog_left_0 : vec3<f32>) -> vec3<f32>
{
    var _S315 : vec3<f32> = vec3<f32>(1.0f);
    return mix(_S315, clamp(albedo_18 * vec3<f32>((1.0f - metallic_17)) + reflectance_17, vec3<f32>(0.019999999552965164f), _S315), fog_left_0);
}

fn cosine_direction_0( n_24 : vec3<f32>,  u_9 : vec2<f32>) -> vec3<f32>
{
    var theta_0 : f32 = 6.2831854820251465f * u_9.x;
    var z_0 : f32 = 2.0f * u_9.y - 1.0f;
    var r_4 : f32 = sqrt(max(1.0f - z_0 * z_0, 0.0f));
    var direction_14 : vec3<f32> = n_24 + vec3<f32>(r_4 * cos(theta_0), r_4 * sin(theta_0), z_0);
    var _S316 : vec3<f32>;
    if(((dot(direction_14, direction_14)) < 9.99999993922529029e-09f))
    {
        _S316 = n_24;
    }
    else
    {
        _S316 = direction_14;
    }
    return _S316;
}

fn sample_bounce_0( n_25 : vec3<f32>,  face_normal_4 : vec3<f32>,  v_34 : vec3<f32>,  albedo_19 : vec3<f32>,  metallic_18 : f32,  roughness_32 : f32,  reflectance_18 : vec4<f32>,  energy_22 : vec2<f32>,  rng_10 : ptr<function, PathRng_0>) -> Bounce_0
{
    var specular_2 : f32 = specular_lobe_probability_0(albedo_19, metallic_18, reflectance_18, max(dot(n_25, v_34), 9.9999997473787516e-05f));
    var alpha_12 : f32 = roughness_32 * roughness_32;
    var t_11 : vec3<f32>;
    var b_13 : vec3<f32>;
    orthonormal_basis_0(n_25, &(t_11), &(b_13));
    var _S317 : vec2<f32> = rng_next_pair_0(&((*rng_10)));
    var u_10 : vec2<f32> = _S317;
    var glossy_0 : bool = ((_S317.x) < specular_2);
    var _S318 : f32;
    if(glossy_0)
    {
        _S318 = u_10.x / specular_2;
    }
    else
    {
        _S318 = (u_10.x - specular_2) / (1.0f - specular_2);
    }
    u_10[i32(0)] = _S318;
    var direction_15 : vec3<f32>;
    if(glossy_0)
    {
        var h_9 : vec3<f32> = sample_ggx_visible_normal_0(vec3<f32>(dot(v_34, t_11), dot(v_34, b_13), dot(v_34, n_25)), alpha_12, u_10);
        direction_15 = reflect(- v_34, vec3<f32>(h_9.x) * t_11 + vec3<f32>(h_9.y) * b_13 + vec3<f32>(h_9.z) * n_25);
    }
    else
    {
        direction_15 = cosine_direction_0(n_25, u_10);
    }
    return bounce_towards_0(direction_15, n_25, face_normal_4, v_34, albedo_19, metallic_18, roughness_32, reflectance_18, energy_22);
}

fn mirrored_direction_0( n_26 : vec3<f32>,  v_35 : vec3<f32>,  alpha_13 : f32,  u_11 : vec2<f32>) -> vec3<f32>
{
    var t_12 : vec3<f32>;
    var b_14 : vec3<f32>;
    orthonormal_basis_0(n_26, &(t_12), &(b_14));
    var h_10 : vec3<f32> = sample_ggx_visible_normal_0(vec3<f32>(dot(v_35, t_12), dot(v_35, b_14), dot(v_35, n_26)), alpha_13, u_11);
    return normalize(reflect(- v_35, vec3<f32>(h_10.x) * t_12 + vec3<f32>(h_10.y) * b_14 + vec3<f32>(h_10.z) * n_26));
}

fn base_direction_0( n_27 : vec3<f32>,  v_36 : vec3<f32>,  roughness_33 : f32,  layers_25 : SurfaceLayers_0,  u_12 : vec2<f32>) -> vec3<f32>
{
    if(((layers_25.anisotropy_0) <= 0.0f))
    {
        return mirrored_direction_0(n_27, v_36, roughness_33 * roughness_33, u_12);
    }
    var h_11 : vec3<f32> = stretched_normal_0(stretched_frame_0(n_27, layers_25.stretch_0, v_36), layers_25.stretch_alpha_0, u_12);
    return normalize(reflect(- v_36, vec3<f32>(h_11.x) * layers_25.stretch_0 + vec3<f32>(h_11.y) * cross(n_27, layers_25.stretch_0) + vec3<f32>(h_11.z) * n_27));
}

fn scattered_direction_0( n_28 : vec3<f32>,  u_13 : vec2<f32>) -> vec3<f32>
{
    var theta_1 : f32 = 6.2831854820251465f * u_13.x;
    var z_1 : f32 = 2.0f * u_13.y - 1.0f;
    var r_5 : f32 = sqrt(max(1.0f - z_1 * z_1, 0.0f));
    var direction_16 : vec3<f32> = n_28 + vec3<f32>(r_5 * cos(theta_1), r_5 * sin(theta_1), z_1);
    var _S319 : vec3<f32>;
    if(((dot(direction_16, direction_16)) < 9.99999993922529029e-09f))
    {
        _S319 = n_28;
    }
    else
    {
        _S319 = direction_16;
    }
    return normalize(_S319);
}

fn even_direction_0( n_29 : vec3<f32>,  u_14 : vec2<f32>) -> vec3<f32>
{
    var t_13 : vec3<f32>;
    var b_15 : vec3<f32>;
    orthonormal_basis_0(n_29, &(t_13), &(b_15));
    var phi_1 : f32 = 6.2831854820251465f * u_14.x;
    var _S320 : f32 = u_14.y;
    var across_9 : f32 = sqrt(max(1.0f - _S320 * _S320, 0.0f));
    return normalize(vec3<f32>((across_9 * cos(phi_1))) * t_13 + vec3<f32>((across_9 * sin(phi_1))) * b_15 + vec3<f32>(_S320) * n_29);
}

fn layered_bounce_0( n_30 : vec3<f32>,  face_normal_5 : vec3<f32>,  v_37 : vec3<f32>,  albedo_20 : vec3<f32>,  metallic_19 : f32,  roughness_34 : f32,  reflectance_19 : vec4<f32>,  energy_23 : vec2<f32>,  layers_26 : SurfaceLayers_0,  rng_11 : ptr<function, PathRng_0>) -> Bounce_0
{
    if(!has_layers_0(layers_26))
    {
        var _S321 : Bounce_0 = sample_bounce_0(n_30, face_normal_5, v_37, albedo_20, metallic_19, roughness_34, reflectance_19, energy_23, &((*rng_11)));
        return _S321;
    }
    var chances_1 : vec4<f32> = layered_chances_0(albedo_20, metallic_19, reflectance_19, energy_23, layers_26);
    var u_15 : vec2<f32> = rng_next_pair_0(&((*rng_11)));
    var _S322 : f32 = chances_1.x;
    var _S323 : f32 = chances_1.y;
    var glossy_1 : f32 = _S322 + _S323;
    var _S324 : f32 = u_15.x;
    var direction_17 : vec3<f32>;
    if((_S324 < _S322))
    {
        var _S325 : f32 = layers_26.coat_roughness_0;
        direction_17 = mirrored_direction_0(layers_26.coat_normal_0, v_37, _S325 * _S325, vec2<f32>(_S324 / _S322, u_15.y));
    }
    else
    {
        if((_S324 < glossy_1))
        {
            direction_17 = base_direction_0(n_30, v_37, roughness_34, layers_26, vec2<f32>((_S324 - _S322) / _S323, u_15.y));
        }
        else
        {
            var _S326 : f32 = chances_1.z;
            var _S327 : bool;
            if((_S324 < (glossy_1 + _S326)))
            {
                _S327 = true;
            }
            else
            {
                _S327 = ((chances_1.w) <= 0.0f);
            }
            if(_S327)
            {
                direction_17 = scattered_direction_0(n_30, vec2<f32>(saturate((_S324 - glossy_1) / max(_S326, 9.99999997475242708e-07f)), u_15.y));
            }
            else
            {
                direction_17 = even_direction_0(n_30, vec2<f32>(saturate((_S324 - glossy_1 - _S326) / chances_1.w), u_15.y));
            }
        }
    }
    return layered_towards_0(direction_17, n_30, face_normal_5, v_37, albedo_20, metallic_19, roughness_34, reflectance_19, energy_23, layers_26);
}

fn trace_path_0( camera_0 : TracedSegment_0,  max_bounces_0 : u32,  rng_12 : ptr<function, PathRng_0>,  depth_1 : ptr<function, PathDepth_0>) -> vec3<f32>
{
    var probing_0 : bool = (*depth_1).wanted_0;
    var ray_16 : TracedSegment_0;
    var _S328 : TracedSegment_0;
    if((*depth_1).wanted_0)
    {
        _S328 = (*depth_1).ray_13;
    }
    else
    {
        _S328 = camera_0;
    }
    ray_16 = _S328;
    var _S329 : vec3<f32> = vec3<f32>(1.0f);
    var throughput_2 : vec3<f32> = _S329;
    var _S330 : vec3<f32> = vec3<f32>(0.0f);
    var probing_1 : bool = probing_0;
    var bounce_pdf_0 : f32 = 0.0f;
    var bounce_5 : u32 = u32(0);
    var radiance_9 : vec3<f32> = _S330;
    loop
    {
        var _S331 : bool;
        if(probing_1)
        {
            _S331 = true;
        }
        else
        {
            _S331 = (bounce_5 < max_bounces_0);
        }
        if(_S331)
        {
        }
        else
        {
            break;
        }
        var _S332 : bool = !probing_1;
        var _S333 : bool;
        if(_S332)
        {
            var _S334 : bool = russian_roulette_survives_0(bounce_5, &(throughput_2), &((*rng_12)));
            _S333 = !_S334;
        }
        else
        {
            _S333 = false;
        }
        if(_S333)
        {
            break;
        }
        if(_S332)
        {
            ray_16.blends_1 = blend_choice_0((*rng_12), u32(0));
        }
        var s_19 : TracedSurface_0;
        var _S335 : TracedSegment_0 = ray_16;
        var ray_17 : TraceRay_0;
        ray_17.origin_1 = _S335.origin_0;
        ray_17.tmin_1 = _S335.tmin_0;
        ray_17.direction_8 = _S335.direction_1;
        ray_17.tmax_1 = _S335.tmax_0;
        ray_17.blends_2 = _S335.blends_1;
        var _S336 : TraceRay_0 = ray_17;
        var hit_7 : TraceHit_0 = trace_closest_0(ray_17);
        var found_0 : bool = (hit_7.instance_3) != u32(4294967295);
        var _S337 : TracedSurface_0;
        if(found_0)
        {
            _S337 = shade_hit_0(_S336, hit_7, _S335.cone_0);
        }
        else
        {
            var _S338 : vec2<f32> = vec2<f32>(0.0f);
            _S337 = TracedSurface_x24init_0(_S330, _S330, _S330, _S330, _S330, 0.0f, vec4<f32>(0.0f), 0.0f, 0.0f, 0.0f, false, SurfaceLayers_x24init_0(0.0f, 0.0f, _S330, _S338, _S330, 0.0f, 0.0f, 0.0f, _S330, _S338), 0.0f);
        }
        s_19 = _S337;
        if((any((((s_19.emissive_0) > vec3<f32>(0.0f))))))
        {
            s_19.emitter_density_0 = emitter_density_2(hit_7.instance_3, hit_7.triangle_3);
        }
        if(probing_1)
        {
            (*depth_1).hit_6 = found_0;
            (*depth_1).position_13 = s_19.position_1;
            ray_16 = camera_0;
            probing_1 = false;
            continue;
        }
        if(((traceFrame_0.furnace_0.w) > 0.5f))
        {
            s_19 = furnace_surface_0(s_19);
        }
        var _S339 : PathFog_0 = no_path_fog_0();
        var _S340 : bool = bounce_5 == u32(0);
        var fog_10 : PathFog_0;
        if(_S340)
        {
            var _S341 : PathFog_0 = path_fog_0(ray_16.direction_1, found_0, s_19.position_1, &((*rng_12)));
            fog_10 = _S341;
        }
        else
        {
            fog_10 = _S339;
        }
        var radiance_10 : vec3<f32> = radiance_9 + fog_10.sky_2;
        var _S342 : PathFog_0 = fog_10;
        throughput_2 = throughput_2 * fog_10.left_0;
        var _S343 : bool = !found_0;
        var ends_0 : bool;
        if(_S343)
        {
            ends_0 = true;
        }
        else
        {
            ends_0 = s_19.unlit_0;
        }
        var v_38 : vec3<f32> = - ray_16.direction_1;
        var _S344 : vec3<f32> = facing_normal_0(s_19, v_38);
        s_19.normal_1 = _S344;
        var layers_27 : SurfaceLayers_0 = s_19.layers_0;
        var energy_24 : vec2<f32> = layers_toward_0(&(layers_27), _S344, v_38, s_19.roughness_0);
        s_19.layers_0 = layers_27;
        var _S345 : vec3<f32>;
        if(s_19.unlit_0)
        {
            _S345 = s_19.albedo_0;
        }
        else
        {
            _S345 = s_19.emissive_0 * vec3<f32>((coat_transmission_0(layers_27) * emission_share_0(s_19, ray_16, bounce_5, bounce_pdf_0)));
        }
        var own_0 : vec3<f32>;
        if(_S343)
        {
            var _S346 : vec3<f32> = path_miss_0(ray_16.origin_0, ray_16.direction_1, bounce_5, bounce_pdf_0);
            own_0 = _S346;
        }
        else
        {
            own_0 = _S345;
        }
        if(_S340)
        {
            var _S347 : bool;
            if(found_0)
            {
                _S347 = (*depth_1).hit_6;
            }
            else
            {
                _S347 = false;
            }
            var shared_0 : bool;
            if(_S347)
            {
                shared_0 = denoise_on_plane_0((*depth_1).position_13, s_19.position_1, s_19.face_normal_0, distance((*depth_1).position_13, ray_16.origin_0));
            }
            else
            {
                shared_0 = false;
            }
            var _S348 : vec3<f32>;
            if(shared_0)
            {
                _S348 = s_19.normal_1;
            }
            else
            {
                _S348 = _S330;
            }
            (*depth_1).normal_14 = _S348;
            var mirrored_2 : vec3<f32> = layered_albedo_0(hit_reflectance_0(s_19).xyz, layers_27);
            var scattered_0 : vec3<f32> = s_19.albedo_0 * vec3<f32>(layers_transmission_0(layers_27));
            var _S349 : vec3<f32>;
            if(ends_0)
            {
                _S349 = _S329;
            }
            else
            {
                _S349 = denoise_albedo_0(scattered_0, s_19.metallic_0, mirrored_2, _S342.left_0);
            }
            (*depth_1).albedo_17 = _S349;
        }
        var _S350 : vec3<f32> = throughput_2 * own_0;
        var _S351 : u32 = bounce_5 + u32(1);
        var _S352 : vec3<f32> = next_event_0(s_19, !ends_0, (_S351 < max_bounces_0), ray_16, energy_24, throughput_2, fog_10, &((*rng_12)));
        var radiance_11 : vec3<f32> = radiance_10 + (_S350 + _S352);
        if(ends_0)
        {
            radiance_9 = radiance_11;
            break;
        }
        var next_1 : Bounce_0 = layered_bounce_0(s_19.normal_1, s_19.face_normal_0, v_38, s_19.albedo_0, s_19.metallic_0, s_19.roughness_0, hit_reflectance_0(s_19), energy_24, layers_27, &((*rng_12)));
        if((all(((next_1.weight_0) == _S330))))
        {
            radiance_9 = radiance_11;
            break;
        }
        throughput_2 = throughput_2 * next_1.weight_0;
        ray_16.cone_0 = bounced_cone_0(ray_16.cone_0, distance(ray_16.origin_0, s_19.position_1), next_1.pdf_1);
        ray_16.origin_0 = s_19.position_1 + s_19.face_normal_0 * vec3<f32>(9.9999997473787516e-05f);
        ray_16.tmin_0 = 0.0010000000474974513f;
        ray_16.direction_1 = next_1.direction_2;
        ray_16.tmax_0 = 10000.0f;
        bounce_pdf_0 = next_1.pdf_1;
        bounce_5 = _S351;
        radiance_9 = radiance_11;
    }
    return radiance_9;
}

fn fog_place_0( fog_11 : Fog_0,  position_15 : vec3<f32>) -> vec3<f32>
{
    var way_0 : vec3<f32> = position_15 - fog_11.eye_1;
    var depth_2 : f32 = dot(way_0, fog_11.axis_3);
    var aside_4 : vec3<f32> = way_0 / vec3<f32>(depth_2) - fog_11.corner_1;
    return vec3<f32>(dot(aside_4, fog_11.across_7.xyz) * fog_11.across_7.w, dot(aside_4, fog_11.down_1.xyz) * fog_11.down_1.w, log(1.0f + (exp(3.0f) - 1.0f) * saturate(depth_2 / max(fog_11.reach_0, 9.99999997475242708e-07f))) / 3.0f * 0.9921875f);
}

fn TracerFogVolume_sunlit_0( place_5 : vec3<f32>) -> f32
{
    return (textureSampleLevel((tracerFogVolume_0), (tracerIblSampler_0), (place_5), (0.0f))).x;
}

fn fogged_0( fog_12 : Fog_0,  color_2 : vec3<f32>,  position_16 : vec3<f32>) -> vec3<f32>
{
    if(((fog_12.density_2) <= 0.0f))
    {
        return color_2;
    }
    var way_1 : vec3<f32> = position_16 - fog_12.eye_1;
    var distance_8 : f32 = length(way_1);
    var dir_17 : vec3<f32> = way_1 / vec3<f32>(distance_8);
    var _S353 : f32 = dir_17.y;
    var left_2 : f32 = exp(- fog_optical_depth_0(fog_12, _S353, distance_8));
    var sunlit_0 : f32;
    var left_within_0 : f32;
    if(((fog_12.reach_0) > 0.0f))
    {
        var _S354 : f32 = exp(- fog_optical_depth_0(fog_12, _S353, distance_8 * min(fog_12.reach_0 / dot(way_1, fog_12.axis_3), 1.0f)));
        sunlit_0 = TracerFogVolume_sunlit_0(fog_place_0(fog_12, position_16));
        left_within_0 = _S354;
    }
    else
    {
        sunlit_0 = 1.0f;
        left_within_0 = 1.0f;
    }
    return hdr_safe_0(color_2 * vec3<f32>(left_2) + fog_12.sky_4 * vec3<f32>((1.0f - left_2)) + fog_glow_0(fog_12, dir_17) * vec3<f32>((sunlit_0 * (1.0f - left_within_0) + left_within_0 - left_2)));
}

fn through_far_air_0( fog_13 : Fog_0,  color_3 : vec3<f32>,  position_17 : vec3<f32>) -> vec3<f32>
{
    if(((fog_13.far_takes_1.x) <= 0.0f))
    {
        return color_3;
    }
    var way_2 : vec3<f32> = position_17 - fog_13.eye_1;
    var distance_9 : f32 = length(way_2);
    var left_3 : vec3<f32> = far_air_left_0(fog_13, distance_9);
    return hdr_safe_0(color_3 * left_3 + far_air_light_0(fog_13, way_2 / vec3<f32>(distance_9)) * (vec3<f32>(1.0f) - left_3));
}

fn seen_at_0( fog_14 : Fog_0,  color_4 : vec3<f32>,  position_18 : vec3<f32>) -> vec3<f32>
{
    return fogged_0(fog_14, through_far_air_0(fog_14, color_4, position_18), position_18);
}

fn stretched_mirror_normal_0( n_31 : vec3<f32>,  v_39 : vec3<f32>,  stretch_5 : vec3<f32>,  roughness_35 : f32,  strength_2 : f32) -> vec3<f32>
{
    var across_10 : vec3<f32> = cross(n_31, stretch_5);
    var band_0 : vec3<f32> = v_39 - across_10 * vec3<f32>(dot(across_10, v_39));
    if(((dot(band_0, band_0)) < 9.9999997473787516e-05f))
    {
        return n_31;
    }
    var even_0 : f32 = 1.0f - strength_2 * (1.0f - roughness_35);
    var even_1 : f32 = even_0 * even_0;
    return normalize(mix(normalize(band_0), n_31, vec3<f32>((even_1 * even_1))));
}

fn layered_ambient_0( baked_4 : bool,  sky_yaw_2 : f32,  ground_3 : vec3<f32>,  grid_1 : ptr<function, SkyVisibilityGrid_std140_0>,  position_19 : vec3<f32>,  n_32 : vec3<f32>,  v_40 : vec3<f32>,  albedo_21 : vec3<f32>,  metallic_20 : f32,  roughness_36 : f32,  reflectance_20 : vec4<f32>,  energy_25 : vec2<f32>,  layers_28 : SurfaceLayers_0) -> vec3<f32>
{
    var _S355 : SkySeen_0 = sky_seen_0(&((*grid_1)), position_19, n_32, v_40, roughness_36);
    var seen_5 : SkySeen_0 = _S355;
    var _S356 : bool = ((layers_28.anisotropy_0) > 0.0f);
    var mirror_3 : vec3<f32>;
    if(_S356)
    {
        var mirror_4 : vec3<f32> = stretched_mirror_normal_0(n_32, v_40, layers_28.stretch_0, roughness_36, layers_28.anisotropy_0);
        var _S357 : SkySeen_0 = sky_seen_0(&((*grid_1)), position_19, mirror_4, v_40, roughness_36);
        seen_5.mirror_1 = _S357.mirror_1;
        mirror_3 = mirror_4;
    }
    else
    {
        mirror_3 = n_32;
    }
    var sky_6 : SkyLight_0 = sky_light_0(baked_4, sky_yaw_2, ground_3, n_32, reflect(- v_40, mirror_3), dot(n_32, v_40), roughness_36, energy_25, seen_5);
    if(_S356)
    {
        sky_6.energy_19 = energy_25;
    }
    var below_4 : vec3<f32> = ambient_split_sum_0(sky_6.irradiance_0, sky_6.reflection_0, albedo_21, metallic_20, reflectance_20, sky_6.energy_19);
    var below_5 : vec3<f32>;
    if(has_sheen_0(layers_28))
    {
        below_5 = below_4 * vec3<f32>(sheen_transmission_0(layers_28)) + sheen_albedo_0(layers_28) * sky_6.irradiance_0;
    }
    else
    {
        below_5 = below_4;
    }
    if(((layers_28.coat_0) <= 0.0f))
    {
        return below_5;
    }
    var _S358 : SkySeen_0 = sky_seen_0(&((*grid_1)), position_19, layers_28.coat_normal_0, v_40, layers_28.coat_roughness_0);
    seen_5 = _S358;
    return below_5 * vec3<f32>(coat_transmission_0(layers_28)) + sky_ambient_0(baked_4, sky_yaw_2, ground_3, layers_28.coat_normal_0, v_40, vec3<f32>(0.0f), 0.0f, layers_28.coat_roughness_0, vec4<f32>(0.039999999105930328f, 0.039999999105930328f, 0.039999999105930328f, 1.0f), layers_28.coat_energy_0, _S358) * vec3<f32>(layers_28.coat_0);
}

fn tile_pixel_0( thread_0 : vec2<u32>,  pixel_0 : ptr<function, vec2<u32>>) -> bool
{
    (*pixel_0) = traceTile_0.rect_0.xy + thread_0;
    var _S359 : bool;
    if(((thread_0.x) < (traceTile_0.rect_0.z)))
    {
        _S359 = ((thread_0.y) < (traceTile_0.rect_0.w));
    }
    else
    {
        _S359 = false;
    }
    return _S359;
}

fn fullscreen_uv_to_ndc_0( uv_7 : vec2<f32>) -> vec2<f32>
{
    return vec2<f32>(uv_7.x * 2.0f - 1.0f, 1.0f - uv_7.y * 2.0f);
}

struct CameraRay_0
{
     origin_7 : vec3<f32>,
     direction_18 : vec3<f32>,
     length_0 : f32,
};

fn camera_ray_0( clip_to_world_0 : mat4x4<f32>,  ndc_0 : vec2<f32>) -> CameraRay_0
{
    var near_1 : vec4<f32> = (((vec4<f32>(ndc_0, 1.0f, 1.0f)) * (clip_to_world_0)));
    var far_0 : vec4<f32> = (((vec4<f32>(ndc_0, 0.0f, 1.0f)) * (clip_to_world_0)));
    var ray_18 : CameraRay_0;
    var _S360 : vec3<f32> = near_1.xyz / vec3<f32>(near_1.w);
    ray_18.origin_7 = _S360;
    var span_2 : vec3<f32> = far_0.xyz / vec3<f32>(far_0.w) - _S360;
    ray_18.direction_18 = normalize(span_2);
    ray_18.length_0 = length(span_2);
    return ray_18;
}

fn camera_ray_through_pixel_0( clip_to_world_1 : mat4x4<f32>,  pixel_1 : vec2<f32>,  size_1 : vec2<f32>) -> CameraRay_0
{
    return camera_ray_0(clip_to_world_1, fullscreen_uv_to_ndc_0(pixel_1 / size_1));
}

fn pixel_ray_0( pixel_2 : vec2<f32>) -> TraceRay_0
{
    var camera_1 : CameraRay_0 = camera_ray_through_pixel_0(mat4x4<f32>(traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(3)]), pixel_2, vec2<f32>(traceFrame_0.size_0.xy));
    var ray_19 : TraceRay_0;
    ray_19.origin_1 = camera_1.origin_7;
    ray_19.tmin_1 = 0.0f;
    ray_19.direction_8 = camera_1.direction_18;
    ray_19.tmax_1 = camera_1.length_0;
    ray_19.blends_2 = u32(0);
    return ray_19;
}

fn CameraRay_x24init_0( origin_8 : vec3<f32>,  direction_19 : vec3<f32>,  length_1 : f32) -> CameraRay_0
{
    var _S361 : CameraRay_0;
    _S361.origin_7 = origin_8;
    _S361.direction_18 = direction_19;
    _S361.length_0 = length_1;
    return _S361;
}

fn camera_cone_0( ray_20 : CameraRay_0,  beside_0 : CameraRay_0,  share_2 : f32) -> RayCone_0
{
    var near_2 : f32 = distance(ray_20.origin_7, beside_0.origin_7);
    var far_1 : f32 = distance(ray_20.origin_7 + ray_20.direction_18 * vec3<f32>(ray_20.length_0), beside_0.origin_7 + beside_0.direction_18 * vec3<f32>(beside_0.length_0));
    var cone_5 : RayCone_0;
    cone_5.width_0 = near_2 * share_2;
    cone_5.spread_0 = (far_1 - near_2) / max(ray_20.length_0, 9.99999997475242708e-07f) * share_2;
    return cone_5;
}

fn pixel_cone_0( ray_21 : CameraRay_0,  pixel_3 : vec2<f32>,  share_3 : f32) -> RayCone_0
{
    return camera_cone_0(ray_21, camera_ray_through_pixel_0(mat4x4<f32>(traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(3)]), pixel_3 + vec2<f32>(0.0f, 1.0f), vec2<f32>(traceFrame_0.size_0.xy)), share_3);
}

fn bayer_rank_0( pixel_4 : vec2<u32>) -> u32
{
    var y_1 : u32 = ((pixel_4.y) & (u32(7)));
    var v_41 : u32 = ((((pixel_4.x) & (u32(7)))) ^ (y_1));
    return (((((((((((((v_41 & (u32(1)))) << (u32(5)))) | (((((y_1 & (u32(1)))) << (u32(4))))))) | (((((v_41 & (u32(2)))) << (u32(2))))))) | (((((y_1 & (u32(2)))) << (u32(1))))))) | (((((v_41 & (u32(4)))) >> (u32(1))))))) | (((((y_1 & (u32(4)))) >> (u32(2))))));
}

fn sun_ray_count_0( tan_radius_3 : f32) -> u32
{
    var _S362 : u32;
    if((tan_radius_3 > 0.0f))
    {
        _S362 = u32(16);
    }
    else
    {
        _S362 = u32(1);
    }
    return _S362;
}

fn sun_ray_point_0( index_14 : u32,  turn_1 : f32) -> vec2<f32>
{
    if((index_14 < u32(4)))
    {
        return unit_disk_point_0(vec2<f32>(0.875f, (f32(index_14) + turn_1) / 4.0f));
    }
    var inner_0 : f32 = f32(index_14 - u32(4));
    return unit_disk_point_0(vec2<f32>((inner_0 + 0.5f) / 16.0f, fract(inner_0 * 0.6180340051651001f + turn_1)));
}

fn sun_rays_agree_0( traced_0 : u32,  lit_4 : u32) -> bool
{
    var _S363 : bool;
    if(traced_0 == u32(5))
    {
        if(lit_4 == u32(0))
        {
            _S363 = true;
        }
        else
        {
            _S363 = lit_4 == traced_0;
        }
    }
    else
    {
        _S363 = false;
    }
    return _S363;
}

fn direct_light_0( s_20 : TracedSurface_0,  v_42 : vec3<f32>,  energy_26 : vec2<f32>,  turn_2 : f32) -> vec3<f32>
{
    var _S364 : f32 = traceFrame_0.sky_turn_0.y;
    var _S365 : LightSample_0 = sun_light_sample_0(s_20, v_42, energy_26, traceFrame_0.light_dir_0.xyz);
    var _S366 : vec3<f32> = vec3<f32>(0.0f);
    var _S367 : u32;
    if((any((((_S365.radiance_0) > _S366)))))
    {
        _S367 = sun_ray_count_0(_S364);
    }
    else
    {
        _S367 = u32(0);
    }
    var _S368 : vec3<f32> = vec3<f32>(0.0f);
    var i_5 : u32 = u32(0);
    var lit_5 : vec3<f32> = _S368;
    var traced_1 : u32 = u32(0);
    var sunlit_1 : u32 = u32(0);
    loop
    {
        if((i_5 < (_S367 + traceFrame_0.lights_0.x)))
        {
        }
        else
        {
            break;
        }
        var light_8 : LightSample_0 = _S365;
        var _S369 : bool = (i_5 >= _S367);
        if(_S369)
        {
            var _S370 : u32 = (i_5 - _S367) * u32(4);
            light_8 = punctual_sample_0(s_20, v_42, energy_26, unpack_punctual_light_0(tracerLights_0[_S370], tracerLights_0[_S370 + u32(1)], tracerLights_0[_S370 + u32(2)], tracerLights_0[_S370 + u32(3)]));
        }
        else
        {
            if((_S364 > 0.0f))
            {
                light_8.l_0 = sun_disk_direction_0(_S365.l_0, _S364, sun_ray_point_0(i_5, turn_2));
            }
        }
        var _S371 : vec3<f32> = shadowed_0(s_20, light_8);
        var i_6 : u32;
        if(_S369)
        {
            var lit_6 : vec3<f32> = lit_5 + _S371;
            i_6 = i_5;
            lit_5 = lit_6;
            i_5 = i_6 + u32(1);
            continue;
        }
        var traced_2 : u32 = traced_1 + u32(1);
        var _S372 : u32;
        if((any(((_S371 > _S366)))))
        {
            _S372 = u32(1);
        }
        else
        {
            _S372 = u32(0);
        }
        var sunlit_2 : u32 = sunlit_1 + _S372;
        if(sun_rays_agree_0(traced_2, sunlit_2))
        {
            i_6 = _S367 - u32(1);
        }
        else
        {
            i_6 = i_5;
        }
        traced_1 = traced_2;
        sunlit_1 = sunlit_2;
        i_5 = i_6 + u32(1);
    }
    return lit_5 + _S365.radiance_0 * vec3<f32>((f32(sunlit_1) / f32(max(traced_1, u32(1)))));
}

fn cloud_corner_share_0( corner_2 : vec2<f32>,  height_5 : f32) -> f32
{
    var reach_2 : vec2<f32> = sqrt(corner_2 * corner_2 + vec2<f32>((height_5 * height_5)));
    var slope_1 : vec2<f32> = corner_2 / reach_2;
    return (slope_1.x * atan(corner_2.y / reach_2.x) + slope_1.y * atan(corner_2.x / reach_2.y)) / 6.2831854820251465f;
}

fn cloud_ambient_transmittance_0( cloud_6 : Clouds_0,  toLight_5 : vec3<f32>,  position_20 : vec3<f32>,  n_33 : vec3<f32>) -> f32
{
    var centre_2 : vec3<f32> = cloud_6.offset_1 - position_20;
    var _S373 : bool = (all((((abs(centre_2)) < (cloud_6.radius_0)))));
    var _S374 : f32 = 0.0099999997764825821f * min(min(cloud_6.radius_0.x, cloud_6.radius_0.y), cloud_6.radius_0.z);
    var face_2 : i32 = i32(0);
    var lost_0 : f32 = 0.0f;
    loop
    {
        if((face_2 < i32(6)))
        {
        }
        else
        {
            break;
        }
        var axis_4 : i32 = face_2 / i32(2);
        var across_11 : i32 = (axis_4 + i32(1)) % i32(3);
        var along_6 : i32 = (axis_4 + i32(2)) % i32(3);
        var side_0 : f32;
        if((face_2 % i32(2)) == i32(0))
        {
            side_0 = 1.0f;
        }
        else
        {
            side_0 = -1.0f;
        }
        var _S375 : f32 = side_0 * centre_2[axis_4];
        var _S376 : f32;
        if(_S373)
        {
            _S376 = cloud_6.radius_0[axis_4];
        }
        else
        {
            _S376 = - cloud_6.radius_0[axis_4];
        }
        var distance_10 : f32 = _S375 + _S376;
        if((distance_10 <= 0.0f))
        {
            face_2 = face_2 + i32(1);
            continue;
        }
        var _S377 : f32 = max(distance_10, _S374);
        var middle_1 : vec2<f32> = vec2<f32>(centre_2[across_11], centre_2[along_6]);
        var half_0 : vec2<f32> = vec2<f32>(cloud_6.radius_0[across_11], cloud_6.radius_0[along_6]);
        var lo_2 : vec2<f32> = middle_1 - half_0;
        var hi_2 : vec2<f32> = middle_1 + half_0;
        var share_4 : f32 = cloud_corner_share_0(hi_2, _S377) - cloud_corner_share_0(vec2<f32>(lo_2.x, hi_2.y), _S377) - cloud_corner_share_0(vec2<f32>(hi_2.x, lo_2.y), _S377) + cloud_corner_share_0(lo_2, _S377);
        var _S378 : vec2<f32> = vec2<f32>(_S377);
        var _S379 : vec2<f32> = atan(lo_2 / _S378);
        var _S380 : vec2<f32> = atan(hi_2 / _S378);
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
            var slope_2 : vec2<f32> = tan(mix(_S379, _S380, (vec2<f32>(f32(i_7 % i32(3)), f32(i_7 / i32(3))) + vec2<f32>(0.5f)) / vec2<f32>(3.0f)));
            var towards_0 : vec3<f32>;
            if(axis_4 == i32(0))
            {
                towards_0 = vec3<f32>(side_0, slope_2.x, slope_2.y);
            }
            else
            {
                if(axis_4 == i32(1))
                {
                    towards_0 = vec3<f32>(slope_2.y, side_0, slope_2.x);
                }
                else
                {
                    towards_0 = vec3<f32>(slope_2.x, slope_2.y, side_0);
                }
            }
            var stretch_6 : vec2<f32> = vec2<f32>(1.0f) + slope_2 * slope_2;
            var reach_3 : f32 = dot(towards_0, towards_0);
            var weight_2 : f32 = stretch_6.x * stretch_6.y / (reach_3 * reach_3);
            var seen_7 : f32 = seen_6 + weight_2;
            var _S381 : f32 = max(dot(n_33, towards_0), 0.0f);
            if((_S381 > 0.0f))
            {
                faceLost_0 = faceLost_0 + weight_2 * _S381 * (1.0f - cloud_sky_transmittance_0(cloud_6, toLight_5, position_20, normalize(towards_0)));
            }
            i_7 = i_7 + i32(1);
            seen_6 = seen_7;
        }
        lost_0 = lost_0 + share_4 * faceLost_0 / seen_6;
        face_2 = face_2 + i32(1);
    }
    return 1.0f - saturate(lost_0);
}

fn traced_ambient_0( s_21 : TracedSurface_0,  v_43 : vec3<f32>,  energy_27 : vec2<f32>) -> vec3<f32>
{
    var _S382 : bool = (traceFrame_0.lights_0.y) != u32(0);
    var _S383 : f32 = traceFrame_0.sky_turn_0.x;
    var _S384 : vec3<f32> = traceFrame_0.sky_ground_0.xyz;
    var _S385 : SkyVisibilityGrid_std140_0 = traceFrame_0.seen_0;
    var _S386 : vec3<f32> = layered_ambient_0(_S382, _S383, _S384, &(_S385), s_21.position_1, s_21.normal_1, v_43, s_21.albedo_0, s_21.metallic_0, s_21.roughness_0, hit_reflectance_0(s_21), energy_27, s_21.layers_0);
    var clouds_0 : f32;
    if(((traceFrame_0.cloud_shadow_gate_0.x) >= 0.5f))
    {
        var _S387 : CloudParams_std140_0 = traceFrame_0.cloud_params_0;
        var _S388 : Clouds_0 = cloud_unpack_0(&(_S387));
        clouds_0 = cloud_ambient_transmittance_0(_S388, traceFrame_0.light_dir_0.xyz, s_21.position_1, s_21.normal_1);
    }
    else
    {
        clouds_0 = 1.0f;
    }
    return vec3<f32>((traceFrame_0.light_radiance_0.w * s_21.occlusion_0 * clouds_0)) * _S386;
}

fn ray_traced_light_0( s_22 : TracedSurface_0,  v_44 : vec3<f32>,  pixel_5 : vec2<u32>) -> vec3<f32>
{
    var _S389 : TracedSurface_0 = s_22;
    if(_S389.unlit_0)
    {
        return _S389.albedo_0;
    }
    var layers_29 : SurfaceLayers_0 = _S389.layers_0;
    var energy_28 : vec2<f32> = layers_toward_0(&(layers_29), _S389.normal_1, v_44, _S389.roughness_0);
    _S389.layers_0 = layers_29;
    return direct_light_0(_S389, v_44, energy_28, (f32(bayer_rank_0(pixel_5)) + 0.5f) / 64.0f) + traced_ambient_0(_S389, v_44, energy_28) + _S389.emissive_0 * vec3<f32>(coat_transmission_0(layers_29));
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

fn behind_blend_0( t_14 : f32) -> f32
{
    return t_14 * 1.0000100135803223f + 9.99999997475242708e-07f;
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
    var _S390 : vec3<f32> = drawn_sky_0(mode_5, image_1, dir_18, sun_8, traceFrame_0.light_dir_0.w);
    return fogged_0(fog_15, _S390, fog_15.eye_1 + dir_18 * vec3<f32>(fog_sky_distance_0(fog_15)));
}

fn ray_trace_pixel_0( pixel_6 : vec2<u32>) -> vec4<f32>
{
    var _S391 : vec2<f32> = vec2<f32>(pixel_6) + vec2<f32>(0.5f);
    var ray_23 : TraceRay_0 = pixel_ray_0(_S391);
    ray_23.blends_2 = u32(2);
    var _S392 : RayCone_0 = pixel_cone_0(CameraRay_x24init_0(ray_23.origin_1, ray_23.direction_8, ray_23.tmax_1), _S391, traceFrame_0.cloud_shadow_gate_0.w);
    var _S393 : Fog_0 = fog_unpack_0();
    var _S394 : vec3<f32> = vec3<f32>(0.0f);
    var depth_3 : f32 = 0.0f;
    var layer_0 : u32 = u32(0);
    var left_4 : f32 = 1.0f;
    var color_5 : vec3<f32> = _S394;
    loop
    {
        var _S395 : bool;
        if((layer_0 < u32(8)))
        {
            _S395 = (left_4 > 0.0f);
        }
        else
        {
            _S395 = false;
        }
        if(_S395)
        {
        }
        else
        {
            break;
        }
        var hit_9 : TraceHit_0 = trace_closest_0(ray_23);
        if((hit_9.instance_3) == u32(4294967295))
        {
            break;
        }
        var s_23 : TracedSurface_0 = shade_hit_0(ray_23, hit_9, _S392);
        var _S396 : u32 = layer_0 + u32(1);
        var covered_0 : f32;
        if((_S396 < u32(8)))
        {
            covered_0 = s_23.coverage_0;
        }
        else
        {
            covered_0 = 1.0f;
        }
        var color_6 : vec3<f32> = color_5 + vec3<f32>((left_4 * covered_0)) * seen_at_0(_S393, ray_traced_light_0(s_23, - ray_23.direction_8, pixel_6), s_23.position_1);
        var _S397 : bool;
        if(depth_3 == 0.0f)
        {
            _S397 = (covered_0 > 0.5f);
        }
        else
        {
            _S397 = false;
        }
        if(_S397)
        {
            depth_3 = ndc_depth_0(ray_23, hit_9);
        }
        var left_5 : f32 = left_4 * (1.0f - covered_0);
        ray_23.tmin_1 = behind_blend_0(hit_9.t_2);
        layer_0 = _S396;
        left_4 = left_5;
        color_5 = color_6;
    }
    if(left_4 == 1.0f)
    {
        return vec4<f32>(0.0f, 0.0f, 0.0f, 0.0f);
    }
    if((left_4 > 0.0f))
    {
        color_5 = color_5 + vec3<f32>(left_4) * sky_behind_glass_0(_S393, ray_23.direction_8);
    }
    return vec4<f32>(color_5, max(depth_3, 9.99999971718068537e-10f));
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
    var _S398 : bool = tile_pixel_0(id_0.xy, &(pixel_8));
    if(!_S398)
    {
        return;
    }
    var traced_3 : vec4<f32> = ray_trace_pixel_0(pixel_8);
    traceAccumulation_0[pixel_index_0(pixel_8)] = vec4<f32>(hdr_safe_0(traced_3.xyz), traced_3.w);
    return;
}

fn no_depth_0() -> PathDepth_0
{
    var d_6 : PathDepth_0;
    d_6.wanted_0 = false;
    var _S399 : vec3<f32> = vec3<f32>(0.0f);
    d_6.ray_13.origin_0 = _S399;
    d_6.ray_13.tmin_0 = 0.0f;
    d_6.ray_13.direction_1 = vec3<f32>(0.0f, 0.0f, 1.0f);
    d_6.ray_13.tmax_0 = 0.0f;
    d_6.ray_13.cone_0.width_0 = 0.0f;
    d_6.ray_13.cone_0.spread_0 = 0.0f;
    d_6.ray_13.blends_1 = u32(1);
    d_6.hit_6 = false;
    d_6.position_13 = _S399;
    d_6.albedo_17 = vec3<f32>(1.0f);
    d_6.normal_14 = _S399;
    return d_6;
}

fn TracedSegment_x24init_0( origin_9 : vec3<f32>,  tmin_3 : f32,  direction_20 : vec3<f32>,  tmax_4 : f32,  cone_6 : RayCone_0,  blends_4 : u32) -> TracedSegment_0
{
    var _S400 : TracedSegment_0;
    _S400.origin_0 = origin_9;
    _S400.tmin_0 = tmin_3;
    _S400.direction_1 = direction_20;
    _S400.tmax_0 = tmax_4;
    _S400.cone_0 = cone_6;
    _S400.blends_1 = blends_4;
    return _S400;
}

fn camera_segment_0( pixel_9 : vec2<f32>) -> TracedSegment_0
{
    var ray_24 : CameraRay_0 = camera_ray_through_pixel_0(mat4x4<f32>(traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(3)]), pixel_9, vec2<f32>(traceFrame_0.size_0.xy));
    return TracedSegment_x24init_0(ray_24.origin_7, 0.0f, ray_24.direction_18, ray_24.length_0, pixel_cone_0(ray_24, pixel_9, 0.25f), u32(1));
}

struct DenoiseSurface_0
{
     position_21 : vec3<f32>,
     normal_16 : vec3<f32>,
     distance_11 : f32,
     hit_10 : bool,
     whole_0 : f32,
};

fn denoise_surface_0( clip_to_world_2 : mat4x4<f32>,  ndc_1 : vec2<f32>,  depth_4 : f32,  normal_17 : vec3<f32>) -> DenoiseSurface_0
{
    var at_8 : vec4<f32> = (((vec4<f32>(ndc_1, depth_4, 1.0f)) * (clip_to_world_2)));
    var o_22 : DenoiseSurface_0;
    var _S401 : f32 = at_8.w;
    o_22.position_21 = at_8.xyz / vec3<f32>(_S401);
    o_22.normal_16 = normal_17;
    o_22.distance_11 = 1.0f / _S401;
    o_22.hit_10 = depth_4 != 0.0f;
    o_22.whole_0 = 1.0f;
    return o_22;
}

struct DenoiseGuide_0
{
     albedo_22 : vec4<f32>,
     normal_18 : vec4<f32>,
};

fn denoise_no_guide_0() -> DenoiseGuide_0
{
    var o_23 : DenoiseGuide_0;
    var _S402 : vec4<f32> = vec4<f32>(0.0f);
    o_23.albedo_22 = _S402;
    o_23.normal_18 = _S402;
    return o_23;
}

fn PathRng_x24init_0( seed_2 : u32,  index_15 : u32,  dimension_1 : u32) -> PathRng_0
{
    var _S403 : PathRng_0;
    _S403.seed_0 = seed_2;
    _S403.index_7 = index_15;
    _S403.dimension_0 = dimension_1;
    return _S403;
}

fn path_rng_seed_0( pixel_index_1 : u32,  stream_0 : u32) -> PathRng_0
{
    return PathRng_x24init_0(mix_bits_0(pixel_index_1), stream_0, u32(0));
}

fn thin_lens_ray_0( clip_to_world_3 : mat4x4<f32>,  pinhole_0 : CameraRay_0,  radius_1 : f32,  focus_0 : f32,  u_16 : vec2<f32>) -> CameraRay_0
{
    var right_0 : vec3<f32> = normalize(camera_ray_0(clip_to_world_3, vec2<f32>(1.0f, 0.0f)).origin_7 - camera_ray_0(clip_to_world_3, vec2<f32>(-1.0f, 0.0f)).origin_7);
    var up_1 : vec3<f32> = normalize(camera_ray_0(clip_to_world_3, vec2<f32>(0.0f, 1.0f)).origin_7 - camera_ray_0(clip_to_world_3, vec2<f32>(0.0f, -1.0f)).origin_7);
    var axis_5 : vec3<f32> = cross(right_0, up_1);
    var at_9 : vec2<f32> = unit_disk_point_0(u_16) * vec2<f32>(radius_1);
    var along_7 : f32 = abs(dot(pinhole_0.direction_18, axis_5));
    var offset_2 : vec3<f32> = right_0 * vec3<f32>(at_9.x) + up_1 * vec3<f32>(at_9.y);
    var ray_25 : CameraRay_0;
    ray_25.origin_7 = pinhole_0.origin_7 + offset_2;
    var _S404 : vec3<f32> = normalize(pinhole_0.direction_18 * vec3<f32>((focus_0 / along_7)) - offset_2);
    ray_25.direction_18 = _S404;
    ray_25.length_0 = pinhole_0.length_0 * along_7 / abs(dot(_S404, axis_5));
    return ray_25;
}

fn trace_pixel_path_0( pixel_10 : vec2<u32>,  rng_13 : ptr<function, PathRng_0>,  depth_5 : ptr<function, PathDepth_0>) -> vec3<f32>
{
    var jitter_0 : vec2<f32> = rng_next_pair_0(&((*rng_13)));
    var camera_2 : TracedSegment_0 = camera_segment_0(vec2<f32>(pixel_10) + jitter_0);
    var lens_0 : vec2<f32> = traceFrame_0.cloud_shadow_gate_0.yz;
    var _S405 : f32 = lens_0.x;
    if((_S405 > 0.0f))
    {
        var ray_26 : CameraRay_0 = CameraRay_x24init_0(camera_2.origin_0, camera_2.direction_1, camera_2.tmax_0);
        var _S406 : mat4x4<f32> = mat4x4<f32>(traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(3)]);
        var _S407 : f32 = lens_0.y;
        var _S408 : vec2<f32> = rng_next_pair_0(&((*rng_13)));
        var ray_27 : CameraRay_0 = thin_lens_ray_0(_S406, ray_26, _S405, _S407, _S408);
        camera_2.origin_0 = ray_27.origin_7;
        camera_2.direction_1 = ray_27.direction_18;
        camera_2.tmax_0 = ray_27.length_0;
    }
    var _S409 : vec3<f32> = trace_path_0(camera_2, traceFrame_0.size_0.z, &((*rng_13)), &((*depth_5)));
    return _S409;
}

fn clamp_sample_0( radiance_12 : vec3<f32>,  limit_0 : f32) -> vec3<f32>
{
    var _S410 : f32 = max(radiance_12.x, max(radiance_12.y, radiance_12.z));
    var _S411 : bool;
    if((limit_0 > 0.0f))
    {
        _S411 = (_S410 > limit_0);
    }
    else
    {
        _S411 = false;
    }
    var _S412 : vec3<f32>;
    if(_S411)
    {
        _S412 = radiance_12 * vec3<f32>((limit_0 / _S410));
    }
    else
    {
        _S412 = radiance_12;
    }
    return _S412;
}

fn denoise_light_0( radiance_13 : vec3<f32>,  albedo_23 : vec3<f32>) -> vec3<f32>
{
    return radiance_13 / max(albedo_23, vec3<f32>(0.019999999552965164f));
}

fn denoise_luma_0( light_9 : vec3<f32>) -> f32
{
    return dot(light_9, vec3<f32>(0.2125999927520752f, 0.71520000696182251f, 0.072200000286102295f));
}

fn denoise_added_0( sum_2 : DenoiseGuide_0,  radiance_14 : vec3<f32>,  albedo_24 : vec3<f32>,  normal_19 : vec3<f32>) -> DenoiseGuide_0
{
    var _S413 : DenoiseGuide_0 = sum_2;
    var luma_0 : f32 = denoise_luma_0(denoise_light_0(radiance_14, albedo_24));
    _S413.albedo_22 = _S413.albedo_22 + vec4<f32>(albedo_24, luma_0 * luma_0);
    _S413.normal_18 = _S413.normal_18 + vec4<f32>(normal_19, luma_0);
    return _S413;
}

fn probe_depth_0( depth_6 : PathDepth_0) -> f32
{
    var clip_1 : vec4<f32> = (((vec4<f32>(depth_6.position_13, 1.0f)) * (mat4x4<f32>(traceFrame_0.view_proj_0.data_0[i32(0)][i32(0)], traceFrame_0.view_proj_0.data_0[i32(1)][i32(0)], traceFrame_0.view_proj_0.data_0[i32(2)][i32(0)], traceFrame_0.view_proj_0.data_0[i32(3)][i32(0)], traceFrame_0.view_proj_0.data_0[i32(0)][i32(1)], traceFrame_0.view_proj_0.data_0[i32(1)][i32(1)], traceFrame_0.view_proj_0.data_0[i32(2)][i32(1)], traceFrame_0.view_proj_0.data_0[i32(3)][i32(1)], traceFrame_0.view_proj_0.data_0[i32(0)][i32(2)], traceFrame_0.view_proj_0.data_0[i32(1)][i32(2)], traceFrame_0.view_proj_0.data_0[i32(2)][i32(2)], traceFrame_0.view_proj_0.data_0[i32(3)][i32(2)], traceFrame_0.view_proj_0.data_0[i32(0)][i32(3)], traceFrame_0.view_proj_0.data_0[i32(1)][i32(3)], traceFrame_0.view_proj_0.data_0[i32(2)][i32(3)], traceFrame_0.view_proj_0.data_0[i32(3)][i32(3)]))));
    var _S414 : f32;
    if(depth_6.hit_6)
    {
        _S414 = saturate(clip_1.z / clip_1.w);
    }
    else
    {
        _S414 = 0.0f;
    }
    return _S414;
}

fn DenoiseGuide_x24init_0( albedo_25 : vec4<f32>,  normal_20 : vec4<f32>) -> DenoiseGuide_0
{
    var _S415 : DenoiseGuide_0;
    _S415.albedo_22 = albedo_25;
    _S415.normal_18 = normal_20;
    return _S415;
}

fn denoise_averaged_0( mean_1 : DenoiseGuide_0,  held_0 : f32,  sum_3 : DenoiseGuide_0,  added_0 : f32) -> DenoiseGuide_0
{
    var _S416 : DenoiseGuide_0 = sum_3;
    if((held_0 > 0.0f))
    {
        var _S417 : vec4<f32> = vec4<f32>(held_0);
        _S416.albedo_22 = _S416.albedo_22 + mean_1.albedo_22 * _S417;
        _S416.normal_18 = _S416.normal_18 + mean_1.normal_18 * _S417;
    }
    var _S418 : vec4<f32> = vec4<f32>((held_0 + added_0));
    _S416.albedo_22 = _S416.albedo_22 / _S418;
    _S416.normal_18 = _S416.normal_18 / _S418;
    return _S416;
}

@compute
@workgroup_size(8, 8, 1)
fn cs_path_trace(@builtin(global_invocation_id) id_1 : vec3<u32>)
{
    var pixel_11 : vec2<u32>;
    var _S419 : bool = tile_pixel_0(id_1.xy, &(pixel_11));
    if(!_S419)
    {
        return;
    }
    var index_16 : u32 = pixel_index_0(pixel_11);
    var probe_0 : PathDepth_0 = no_depth_0();
    var _S420 : bool = (traceTile_0.samples_0.x) == u32(0);
    probe_0.wanted_0 = _S420;
    var _S421 : vec2<f32> = vec2<f32>(0.5f);
    probe_0.ray_13 = camera_segment_0(vec2<f32>(pixel_11) + _S421);
    if(!_S420)
    {
        var middle_2 : DenoiseSurface_0 = denoise_surface_0(mat4x4<f32>(traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(3)]), fullscreen_uv_to_ndc_0((vec2<f32>(pixel_11) + _S421) / vec2<f32>(traceFrame_0.size_0.xy)), traceAccumulation_0[index_16].w, vec3<f32>(0.0f));
        probe_0.hit_6 = middle_2.hit_10;
        probe_0.position_13 = middle_2.position_21;
    }
    var _S422 : vec3<f32> = vec3<f32>(0.0f);
    var _S423 : u32 = max(traceFrame_0.size_0.w, u32(1)) - u32(1) + traceTile_0.samples_0.z;
    var seen_8 : DenoiseGuide_0 = denoise_no_guide_0();
    var i_8 : u32 = u32(0);
    var sum_4 : vec3<f32> = _S422;
    loop
    {
        if((i_8 < (traceTile_0.samples_0.y)))
        {
        }
        else
        {
            break;
        }
        var rng_14 : PathRng_0 = path_rng_seed_0(index_16, _S423 + i_8);
        var _S424 : vec3<f32> = trace_pixel_path_0(pixel_11, &(rng_14), &(probe_0));
        var path_0 : vec3<f32> = clamp_sample_0(hdr_safe_0(_S424), (bitcast<f32>((traceTile_0.samples_0.w))));
        var sum_5 : vec3<f32> = sum_4 + path_0;
        var _S425 : DenoiseGuide_0 = denoise_added_0(seen_8, path_0, probe_0.albedo_17, probe_0.normal_14);
        probe_0.wanted_0 = false;
        var _S426 : u32 = i_8 + u32(1);
        seen_8 = _S425;
        i_8 = _S426;
        sum_4 = sum_5;
    }
    var before_0 : f32 = f32(traceTile_0.samples_0.z);
    var held_1 : vec4<f32> = traceAccumulation_0[index_16];
    var previous_0 : vec3<f32>;
    if(((traceTile_0.samples_0.z) > u32(0)))
    {
        previous_0 = held_1.xyz;
    }
    else
    {
        previous_0 = _S422;
    }
    var depth_7 : f32;
    if((traceTile_0.samples_0.x) == u32(0))
    {
        depth_7 = probe_depth_0(probe_0);
    }
    else
    {
        depth_7 = held_1.w;
    }
    var added_1 : f32 = f32(traceTile_0.samples_0.y);
    traceAccumulation_0[index_16] = vec4<f32>((previous_0 * vec3<f32>(before_0) + sum_4) / vec3<f32>((before_0 + added_1)), depth_7);
    if((traceFrame_0.size_0.w) == u32(0))
    {
        return;
    }
    var pixels_0 : u32 = traceFrame_0.size_0.x * traceFrame_0.size_0.y;
    var _S427 : u32 = index_16 + pixels_0;
    var _S428 : u32 = index_16 + u32(2) * pixels_0;
    var guide_0 : DenoiseGuide_0 = denoise_averaged_0(DenoiseGuide_x24init_0(traceAccumulation_0[_S427], traceAccumulation_0[_S428]), before_0, seen_8, added_1);
    traceAccumulation_0[_S427] = guide_0.albedo_22;
    traceAccumulation_0[_S428] = guide_0.normal_18;
    return;
}

