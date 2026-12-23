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
};

@binding(0) @group(0) var<uniform> traceFrame_0 : TraceFrame_std140_0;
struct TraceSceneInfo_std140_0
{
    @align(16) tlas_root_0 : u32,
    @align(4) instance_base_0 : u32,
    @align(8) material_base_0 : u32,
    @align(4) instance_count_0 : u32,
    @align(16) material_count_0 : u32,
    @align(4) srgb_layer_size_0 : u32,
    @align(8) linear_layer_size_0 : u32,
    @align(4) flags_0 : u32,
};

@binding(4) @group(1) var<uniform> tracerInfo_0 : TraceSceneInfo_std140_0;
@binding(0) @group(1) var<storage, read> tracerRecords_0 : array<vec4<f32>>;

@binding(9) @group(1) var<storage, read> tracerNodeMax_0 : array<vec4<f32>>;

@binding(1) @group(1) var<storage, read> tracerTriangles_0 : array<vec4<u32>>;

@binding(2) @group(1) var<storage, read> tracerPositions_0 : array<vec4<f32>>;

@binding(3) @group(1) var<storage, read> tracerVertices_0 : array<vec4<u32>>;

@binding(10) @group(1) var<storage, read> tracerVertexExtras_0 : array<vec4<u32>>;

@binding(5) @group(1) var tracerSrgbLayers_0 : texture_2d_array<f32>;

@binding(8) @group(1) var tracerNearestSampler_0 : sampler;

@binding(7) @group(1) var tracerLinearSampler_0 : sampler;

@binding(6) @group(1) var tracerLinearLayers_0 : texture_2d_array<f32>;

@binding(0) @group(2) var<storage, read> tracerLights_0 : array<vec4<f32>>;

@binding(1) @group(0) var<storage, read_write> traceAccumulation_0 : array<vec4<f32>>;

@binding(1) @group(2) var tracerSkybox_0 : texture_cube<f32>;

@binding(2) @group(2) var tracerIrradiance_0 : texture_cube<f32>;

@binding(3) @group(2) var tracerPrefiltered_0 : texture_cube<f32>;

@binding(4) @group(2) var tracerBrdfLut_0 : texture_2d<f32>;

@binding(5) @group(2) var tracerIblSampler_0 : sampler;

@binding(6) @group(2) var tracerCloudShadow_0 : texture_2d<f32>;

@binding(7) @group(2) var tracerSkyView_0 : texture_2d<f32>;

@binding(8) @group(2) var tracerFogVolume_0 : texture_3d<f32>;

fn over_horizon_0( dir_0 : vec3<f32>) -> f32
{
    return atan2(dir_0.y, length(dir_0.xz)) + 0.01253883354365826f;
}

fn sky_view_place_0( dir_1 : vec3<f32>,  sun_1 : vec3<f32>) -> vec2<f32>
{
    var _S1 : vec2<f32> = dir_1.xz;
    var _S2 : vec2<f32> = sun_1.xz;
    var column_0 : f32 = min(0.5f * length(_S1 / vec2<f32>(max(length(_S1), 9.99999997475242708e-07f)) - _S2 / vec2<f32>(max(length(_S2), 9.99999997475242708e-07f))), 1.0f) * 63.0f;
    var over_0 : f32 = over_horizon_0(dir_1);
    if(over_0 < 0.0f)
    {
        return vec2<f32>(column_0, 47.0f - 47.0f * sqrt(min(- over_0 / 1.5582575798034668f, 1.0f)));
    }
    return vec2<f32>(column_0, 48.0f + 47.0f * sqrt(min(over_0 / 1.58333516120910645f, 1.0f)));
}

fn TracerSkyViewTexels_texel_0( at_0 : vec2<i32>) -> vec3<f32>
{
    var _S3 : vec3<i32> = vec3<i32>(at_0, i32(0));
    return (textureLoad((tracerSkyView_0), ((_S3)).xy, ((_S3)).z)).xyz;
}

fn sky_view_radiance_0( dir_2 : vec3<f32>,  sun_2 : vec3<f32>) -> vec3<f32>
{
    var place_0 : vec2<f32> = sky_view_place_0(dir_2, sun_2);
    var last_row_0 : i32;
    if((place_0.y) < 48.0f)
    {
        last_row_0 = i32(46);
    }
    else
    {
        last_row_0 = i32(94);
    }
    var first_0 : vec2<i32> = min(vec2<i32>(place_0), vec2<i32>(i32(62), last_row_0));
    var blend_0 : vec2<f32> = place_0 - vec2<f32>(first_0);
    var _S4 : vec3<f32> = vec3<f32>(blend_0.x);
    return mix(mix(TracerSkyViewTexels_texel_0(first_0), TracerSkyViewTexels_texel_0(first_0 + vec2<i32>(i32(1), i32(0))), _S4), mix(TracerSkyViewTexels_texel_0(first_0 + vec2<i32>(i32(0), i32(1))), TracerSkyViewTexels_texel_0(first_0 + vec2<i32>(i32(1), i32(1))), _S4), vec3<f32>(blend_0.y));
}

struct LightSample_0
{
     radiance_0 : vec3<f32>,
     l_0 : vec3<f32>,
     distance_0 : f32,
};

struct TracedSurface_0
{
     position_0 : vec3<f32>,
     face_normal_0 : vec3<f32>,
     normal_0 : vec3<f32>,
     albedo_0 : vec3<f32>,
     emissive_0 : vec3<f32>,
     metallic_0 : f32,
     roughness_0 : f32,
     occlusion_0 : f32,
     unlit_0 : bool,
};

struct PathRng_0
{
     seed_0 : u32,
     index_0 : u32,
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
    var _S5 : u32 = reverseBits(x_1);
    var _S6 : u32 = (((_S5 ^ ((_S5 * u32(1025551850))))) + seed_1) * ((((seed_1 >> (u32(16)))) | (u32(1))));
    var _S7 : u32 = (_S6 ^ ((_S6 * u32(89287766))));
    return reverseBits((_S7 ^ ((_S7 * u32(1403136100)))));
}

fn sobol_second_0( index_1 : u32) -> u32
{
    var x_2 : u32 = reverseBits(index_1);
    var x_3 : u32 = (x_2 ^ (((x_2 << (u32(16))))));
    var x_4 : u32 = (x_3 ^ (((((x_3 & (u32(16711935)))) << (u32(8))))));
    var x_5 : u32 = (x_4 ^ (((((x_4 & (u32(252645135)))) << (u32(4))))));
    var x_6 : u32 = (x_5 ^ (((((x_5 & (u32(858993459)))) << (u32(2))))));
    return (x_6 ^ (((((x_6 & (u32(1431655765)))) << (u32(1))))));
}

fn rng_next_0( rng_0 : ptr<function, PathRng_0>) -> f32
{
    var pair_0 : u32 = mix_bits_0((((*rng_0).seed_0) ^ ((mix_bits_0((((*rng_0).dimension_0) >> (u32(1))))))));
    var index_2 : u32 = owen_scramble_0((*rng_0).index_0, pair_0);
    var second_0 : bool = ((((*rng_0).dimension_0) & (u32(1)))) != u32(0);
    var bits_0 : u32;
    if(second_0)
    {
        bits_0 = sobol_second_0(index_2);
    }
    else
    {
        bits_0 = reverseBits(index_2);
    }
    (*rng_0).dimension_0 = (*rng_0).dimension_0 + u32(1);
    var _S8 : u32;
    if(second_0)
    {
        _S8 = u32(2);
    }
    else
    {
        _S8 = u32(1);
    }
    return f32(owen_scramble_0(bits_0, mix_bits_0((pair_0 ^ (_S8))))) / 4.294967296e+09f;
}

fn rng_next_pair_0( rng_1 : ptr<function, PathRng_0>) -> vec2<f32>
{
    (*rng_1).dimension_0 = (*rng_1).dimension_0 + ((((*rng_1).dimension_0) & (u32(1))));
    var x_7 : f32 = rng_next_0(&((*rng_1)));
    var _S9 : f32 = rng_next_0(&((*rng_1)));
    return vec2<f32>(x_7, _S9);
}

struct PunctualLight_0
{
     position_1 : vec3<f32>,
     kind_0 : f32,
     radiance_1 : vec3<f32>,
     range_0 : f32,
     direction_0 : vec3<f32>,
     cos_inner_0 : f32,
     cos_outer_0 : f32,
};

fn unpack_punctual_light_0( a_0 : vec4<f32>,  b_0 : vec4<f32>,  c_0 : vec4<f32>,  d_0 : vec4<f32>) -> PunctualLight_0
{
    var light_0 : PunctualLight_0;
    light_0.position_1 = a_0.xyz;
    light_0.kind_0 = a_0.w;
    light_0.radiance_1 = b_0.xyz;
    light_0.range_0 = b_0.w;
    light_0.direction_0 = c_0.xyz;
    light_0.cos_inner_0 = c_0.w;
    light_0.cos_outer_0 = d_0.x;
    return light_0;
}

struct PunctualIncidence_0
{
     l_1 : vec3<f32>,
     distance_1 : f32,
     attenuation_0 : f32,
};

fn punctual_incidence_0( light_1 : PunctualLight_0,  position_2 : vec3<f32>) -> PunctualIncidence_0
{
    var o_0 : PunctualIncidence_0;
    o_0.attenuation_0 = 1.0f;
    if((light_1.kind_0) > 2.5f)
    {
        o_0.l_1 = normalize((vec3<f32>(0) - light_1.direction_0));
        o_0.distance_1 = 3.00000000549775576e+38f;
        return o_0;
    }
    var toLight_0 : vec3<f32> = light_1.position_1 - position_2;
    var _S10 : f32 = max(length(toLight_0), 0.00009999999747379f);
    o_0.distance_1 = _S10;
    o_0.l_1 = toLight_0 / vec3<f32>(_S10);
    o_0.attenuation_0 = 1.0f / (_S10 * _S10);
    if((light_1.range_0) > 0.0f)
    {
        var k_0 : f32 = clamp(1.0f - pow(o_0.distance_1 / light_1.range_0, 4.0f), 0.0f, 1.0f);
        o_0.attenuation_0 = o_0.attenuation_0 * (k_0 * k_0);
    }
    if((light_1.kind_0) > 1.5f)
    {
        o_0.attenuation_0 = o_0.attenuation_0 * smoothstep(light_1.cos_outer_0, light_1.cos_inner_0, dot(normalize(light_1.direction_0), (vec3<f32>(0) - o_0.l_1)));
    }
    return o_0;
}

fn surface_f0_0( albedo_1 : vec3<f32>,  metallic_1 : f32) -> vec3<f32>
{
    return mix(vec3<f32>(0.03999999910593033f), albedo_1, vec3<f32>(metallic_1));
}

fn smith_k_analytic_0( roughness_1 : f32) -> f32
{
    var r_0 : f32 = max(roughness_1, 0.04500000178813934f) + 1.0f;
    return r_0 * r_0 / 8.0f;
}

fn distribution_ggx_0( n_dot_h_0 : f32,  roughness_2 : f32) -> f32
{
    var _S11 : f32 = max(roughness_2, 0.04500000178813934f);
    var a_1 : f32 = _S11 * _S11;
    var a2_0 : f32 = a_1 * a_1;
    var denom_0 : f32 = n_dot_h_0 * n_dot_h_0 * (a2_0 - 1.0f) + 1.0f;
    return a2_0 / (3.14159274101257324f * max(denom_0 * denom_0, 9.99999968265522539e-21f));
}

fn geometry_smith_k_0( n_dot_v_0 : f32,  n_dot_l_0 : f32,  k_1 : f32) -> f32
{
    var _S12 : f32 = 1.0f - k_1;
    return n_dot_v_0 / max(n_dot_v_0 * _S12 + k_1, 9.99999997475242708e-07f) * (n_dot_l_0 / max(n_dot_l_0 * _S12 + k_1, 9.99999997475242708e-07f));
}

fn fresnel_schlick_0( cos_theta_0 : f32,  f0_0 : vec3<f32>) -> vec3<f32>
{
    return f0_0 + (vec3<f32>(1.0f) - f0_0) * vec3<f32>(pow(clamp(1.0f - cos_theta_0, 0.0f, 1.0f), 5.0f));
}

fn ggx_single_scatter_0( n_dot_v_1 : f32,  n_dot_l_1 : f32,  n_dot_h_1 : f32,  h_dot_v_0 : f32,  roughness_3 : f32,  f0_1 : vec3<f32>,  k_2 : f32) -> vec3<f32>
{
    return vec3<f32>((distribution_ggx_0(n_dot_h_1, roughness_3) * geometry_smith_k_0(n_dot_v_1, n_dot_l_1, k_2))) * fresnel_schlick_0(h_dot_v_0, f0_1) / vec3<f32>(max(4.0f * n_dot_v_1 * n_dot_l_1, 9.99999997475242708e-07f));
}

fn multiscatter_gain_0( energy_0 : vec2<f32>,  f0_2 : vec3<f32>) -> vec3<f32>
{
    return vec3<f32>(1.0f) + f0_2 * vec3<f32>((1.0f / max(energy_0.x + energy_0.y, 0.00100000004749745f) - 1.0f));
}

fn specular_albedo_0( energy_1 : vec2<f32>,  f0_3 : vec3<f32>) -> vec3<f32>
{
    return multiscatter_gain_0(energy_1, f0_3) * (f0_3 * vec3<f32>(energy_1.x) + vec3<f32>(energy_1.y));
}

fn lambert_diffuse_0( albedo_2 : vec3<f32>) -> vec3<f32>
{
    return albedo_2 / vec3<f32>(3.14159274101257324f);
}

fn brdf_smith_k_0( n_0 : vec3<f32>,  v_0 : vec3<f32>,  l_2 : vec3<f32>,  albedo_3 : vec3<f32>,  metallic_2 : f32,  roughness_4 : f32,  f0_4 : vec3<f32>,  radiance_2 : vec3<f32>,  k_3 : f32,  energy_2 : vec2<f32>) -> vec3<f32>
{
    var h_0 : vec3<f32> = normalize(l_2 + v_0);
    var _S13 : f32 = max(dot(n_0, l_2), 0.0f);
    return (saturate(vec3<f32>(1.0f) - specular_albedo_0(energy_2, f0_4)) * vec3<f32>((1.0f - metallic_2)) * lambert_diffuse_0(albedo_3) + multiscatter_gain_0(energy_2, f0_4) * ggx_single_scatter_0(max(dot(n_0, v_0), 0.00009999999747379f), _S13, max(dot(n_0, h_0), 0.0f), max(dot(h_0, v_0), 0.0f), max(roughness_4, 0.04500000178813934f), f0_4, k_3)) * radiance_2 * vec3<f32>(_S13);
}

fn brdf_direct_0( n_1 : vec3<f32>,  v_1 : vec3<f32>,  l_3 : vec3<f32>,  albedo_4 : vec3<f32>,  metallic_3 : f32,  roughness_5 : f32,  f0_5 : vec3<f32>,  radiance_3 : vec3<f32>,  energy_3 : vec2<f32>) -> vec3<f32>
{
    return brdf_smith_k_0(n_1, v_1, l_3, albedo_4, metallic_3, roughness_5, f0_5, radiance_3, smith_k_analytic_0(roughness_5), energy_3);
}

fn punctual_sample_0( s_0 : TracedSurface_0,  v_2 : vec3<f32>,  energy_4 : vec2<f32>,  light_2 : PunctualLight_0) -> LightSample_0
{
    var o_1 : LightSample_0;
    o_1.radiance_0 = vec3<f32>(0.0f);
    o_1.l_0 = vec3<f32>(0.0f, 1.0f, 0.0f);
    o_1.distance_0 = 0.0f;
    var o_2 : LightSample_0 = o_1;
    var incidence_0 : PunctualIncidence_0 = punctual_incidence_0(light_2, s_0.position_0);
    o_2.l_0 = incidence_0.l_1;
    o_2.distance_0 = incidence_0.distance_1 * 0.99989998340606689f;
    var _S14 : bool;
    if((incidence_0.attenuation_0) <= 0.0f)
    {
        _S14 = true;
    }
    else
    {
        _S14 = (dot(s_0.normal_0, incidence_0.l_1)) <= 0.0f;
    }
    if(_S14)
    {
        return o_2;
    }
    o_2.radiance_0 = brdf_direct_0(s_0.normal_0, v_2, incidence_0.l_1, s_0.albedo_0, s_0.metallic_0, s_0.roughness_0, surface_f0_0(s_0.albedo_0, s_0.metallic_0), light_2.radiance_1 * vec3<f32>(incidence_0.attenuation_0), energy_4);
    return o_2;
}

fn picked_punctual_sample_0( s_1 : TracedSurface_0,  v_3 : vec3<f32>,  energy_5 : vec2<f32>,  rng_2 : ptr<function, PathRng_0>) -> LightSample_0
{
    const _S15 : vec3<f32> = vec3<f32>(0.2125999927520752f, 0.71520000696182251f, 0.07220000028610229f);
    var o_3 : LightSample_0;
    o_3.radiance_0 = vec3<f32>(0.0f);
    o_3.l_0 = vec3<f32>(0.0f, 1.0f, 0.0f);
    o_3.distance_0 = 0.0f;
    var picked_0 : LightSample_0 = o_3;
    var _S16 : u32 = traceFrame_0.lights_0.x;
    if(_S16 == u32(0))
    {
        return picked_0;
    }
    var _S17 : u32 = min(_S16, u32(16));
    var _S18 : vec2<f32> = rng_next_pair_0(&((*rng_2)));
    var u_0 : vec2<f32> = _S18;
    var chosen_0 : f32 = 1.0f;
    var i_0 : u32 = u32(0);
    var total_0 : f32 = 0.0f;
    for(;;)
    {
        if(i_0 < _S17)
        {
        }
        else
        {
            break;
        }
        var first_1 : u32 = i_0 * _S16 / _S17;
        var _S19 : u32 = i_0 + u32(1);
        var _S20 : u32 = _S19 * _S16 / _S17;
        var stretch_0 : u32 = _S20 - first_1;
        var _S21 : f32 = f32(stretch_0);
        var _S22 : u32 = (first_1 + min(u32(u_0.y * _S21), stretch_0 - u32(1))) * u32(4);
        var light_3 : LightSample_0 = punctual_sample_0(s_1, v_3, energy_5, unpack_punctual_light_0(tracerLights_0[_S22], tracerLights_0[_S22 + u32(1)], tracerLights_0[_S22 + u32(2)], tracerLights_0[_S22 + u32(3)]));
        var _S23 : vec3<f32> = light_3.radiance_0 * vec3<f32>(_S21);
        light_3.radiance_0 = _S23;
        var weight_0 : f32 = dot(_S23, _S15);
        if(weight_0 <= 0.0f)
        {
            i_0 = _S19;
            continue;
        }
        var total_1 : f32 = total_0 + weight_0;
        var share_0 : f32 = weight_0 / total_1;
        var chosen_1 : f32;
        if((u_0.x) <= share_0)
        {
            picked_0 = light_3;
            u_0[i32(0)] = u_0[i32(0)] / share_0;
            chosen_1 = weight_0;
        }
        else
        {
            u_0[i32(0)] = (u_0.x - share_0) / (1.0f - share_0);
            chosen_1 = chosen_0;
        }
        chosen_0 = chosen_1;
        total_0 = total_1;
        i_0 = _S19;
    }
    picked_0.radiance_0 = picked_0.radiance_0 * vec3<f32>((total_0 / chosen_0));
    return picked_0;
}

fn unit_disk_point_0( u_1 : vec2<f32>) -> vec2<f32>
{
    var angle_0 : f32 = 6.28318548202514648f * u_1.y;
    return vec2<f32>(sqrt(u_1.x)) * vec2<f32>(cos(angle_0), sin(angle_0));
}

fn orthonormal_basis_0( n_2 : vec3<f32>,  t_0 : ptr<function, vec3<f32>>,  b_1 : ptr<function, vec3<f32>>)
{
    var _S24 : f32 = n_2.z;
    var s_2 : f32;
    if(_S24 >= 0.0f)
    {
        s_2 = 1.0f;
    }
    else
    {
        s_2 = -1.0f;
    }
    var a_2 : f32 = -1.0f / (s_2 + _S24);
    var _S25 : f32 = n_2.x;
    var _S26 : f32 = n_2.y;
    var c_1 : f32 = _S25 * _S26 * a_2;
    (*t_0) = vec3<f32>(1.0f + s_2 * _S25 * _S25 * a_2, s_2 * c_1, - s_2 * _S25);
    (*b_1) = vec3<f32>(c_1, s_2 + _S26 * _S26 * a_2, - _S26);
    return;
}

fn sun_disk_direction_0( l_4 : vec3<f32>,  tan_radius_0 : f32,  at_1 : vec2<f32>) -> vec3<f32>
{
    var t_1 : vec3<f32>;
    var b_2 : vec3<f32>;
    orthonormal_basis_0(l_4, &(t_1), &(b_2));
    return normalize(l_4 + (t_1 * vec3<f32>(at_1.x) + b_2 * vec3<f32>(at_1.y)) * vec3<f32>(tan_radius_0));
}

fn drawn_sun_direction_0( rng_3 : ptr<function, PathRng_0>) -> vec3<f32>
{
    var _S27 : vec3<f32> = traceFrame_0.light_dir_0.xyz;
    var _S28 : f32 = traceFrame_0.sky_turn_0.y;
    var l_5 : vec3<f32>;
    if(_S28 > 0.0f)
    {
        var _S29 : vec2<f32> = rng_next_pair_0(&((*rng_3)));
        l_5 = sun_disk_direction_0(_S27, _S28, unit_disk_point_0(_S29));
    }
    else
    {
        l_5 = _S27;
    }
    return l_5;
}

struct PathFog_0
{
     left_0 : f32,
     sky_1 : vec3<f32>,
     point_0 : TracedSurface_0,
     sun_3 : LightSample_0,
};

fn TracerScene_sun_radiance_0() -> vec3<f32>
{
    return traceFrame_0.light_radiance_0.xyz;
}

struct Clouds_0
{
     num_march_steps_0 : i32,
     num_march_steps_to_light_0 : i32,
     radius_0 : vec3<f32>,
     offset_0 : vec3<f32>,
     threshold_0 : f32,
     scale_0 : f32,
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
    cloud_0.scale_0 = (*scene_0).cloudMeshScale_0.w;
    cloud_0.threshold_0 = (*scene_0).cloudMeshOffset_0.w;
    cloud_0.pillowness_0 = (*scene_0).cloudParameters_0.x;
    cloud_0.cirrus_effect_0 = (*scene_0).cloudParameters_0.y;
    cloud_0.powder_effect_0 = ((*scene_0).cloudParameters_0.z) > 0.5f;
    cloud_0.radius_0 = (*scene_0).cloudMeshScale_0.xyz * vec3<f32>(10.0f);
    cloud_0.offset_0 = (*scene_0).cloudMeshOffset_0.xyz;
    cloud_0.wind_offset_0 = (*scene_0).cloudLightMarch_0.yzw;
    return cloud_0;
}

fn box_intersect_0( ro_0 : vec3<f32>,  rd_0 : vec3<f32>,  cloud_1 : Clouds_0,  oT_0 : ptr<function, vec2<f32>>) -> bool
{
    (*oT_0) = vec2<f32>(0.0f, 0.0f);
    var m_0 : vec3<f32> = vec3<f32>(1.0f) / select(rd_0, vec3<f32>(1.00000000317107685e-30f), rd_0 == vec3<f32>(0.0f));
    var k_4 : vec3<f32> = abs(m_0) * cloud_1.radius_0;
    var _S30 : vec3<f32> = (vec3<f32>(0) - m_0 * (ro_0 - cloud_1.offset_0));
    var t1_0 : vec3<f32> = _S30 - k_4;
    var t2_0 : vec3<f32> = _S30 + k_4;
    var _S31 : f32 = max(max(t1_0.x, t1_0.y), t1_0.z);
    var _S32 : f32 = min(min(t2_0.x, t2_0.y), t2_0.z);
    var _S33 : bool;
    if(_S31 > _S32)
    {
        _S33 = true;
    }
    else
    {
        _S33 = _S32 < 0.0f;
    }
    if(_S33)
    {
        return false;
    }
    (*oT_0) = vec2<f32>(_S31, _S32);
    return true;
}

struct CloudShadowSpace_0
{
     u_2 : vec3<f32>,
     v_4 : vec3<f32>,
     centre_0 : vec2<f32>,
     half_extent_0 : vec2<f32>,
};

fn cloud_shadow_space_0( cloud_2 : Clouds_0,  toLight_1 : vec3<f32>) -> CloudShadowSpace_0
{
    var reference_0 : vec3<f32>;
    if((abs(toLight_1.y)) > 0.99900001287460327f)
    {
        reference_0 = vec3<f32>(1.0f, 0.0f, 0.0f);
    }
    else
    {
        reference_0 = vec3<f32>(0.0f, 1.0f, 0.0f);
    }
    var space_0 : CloudShadowSpace_0;
    var _S34 : vec3<f32> = normalize(cross(reference_0, toLight_1));
    space_0.u_2 = _S34;
    var _S35 : vec3<f32> = cross(toLight_1, _S34);
    space_0.v_4 = _S35;
    space_0.centre_0 = vec2<f32>(dot(_S34, cloud_2.offset_0), dot(_S35, cloud_2.offset_0));
    space_0.half_extent_0 = vec2<f32>(dot(abs(_S34), cloud_2.radius_0), dot(abs(_S35), cloud_2.radius_0));
    return space_0;
}

fn cloud_shadow_texel_position_0( space_1 : CloudShadowSpace_0,  position_3 : vec3<f32>) -> vec2<f32>
{
    var _S36 : vec2<f32> = vec2<f32>(0.5f);
    return ((vec2<f32>(dot(space_1.u_2, position_3), dot(space_1.v_4, position_3)) - space_1.centre_0) / space_1.half_extent_0 * _S36 + _S36) * vec2<f32>(512.0f) - _S36;
}

fn TracerCloudShadowTexels_optical_depth_0( texel_0 : vec2<i32>) -> f32
{
    var _S37 : vec3<i32> = vec3<i32>(texel_0, i32(0));
    return (textureLoad((tracerCloudShadow_0), ((_S37)).xy, ((_S37)).z).x);
}

fn cloud_shadow_bilinear_0( position_4 : vec2<f32>) -> f32
{
    var base_0 : vec2<f32> = floor(position_4);
    var f_0 : vec2<f32> = position_4 - base_0;
    var _S38 : vec2<i32> = vec2<i32>(base_0);
    var _S39 : vec2<i32> = vec2<i32>(i32(0));
    var _S40 : vec2<i32> = vec2<i32>(i32(511));
    var lo_0 : vec2<i32> = clamp(_S38, _S39, _S40);
    var hi_0 : vec2<i32> = clamp(_S38 + vec2<i32>(i32(1)), _S39, _S40);
    var _S41 : f32 = f_0.x;
    return mix(mix(TracerCloudShadowTexels_optical_depth_0(lo_0), TracerCloudShadowTexels_optical_depth_0(vec2<i32>(hi_0.x, lo_0.y)), _S41), mix(TracerCloudShadowTexels_optical_depth_0(vec2<i32>(lo_0.x, hi_0.y)), TracerCloudShadowTexels_optical_depth_0(hi_0), _S41), f_0.y);
}

fn is_finite_0( x_8 : f32) -> bool
{
    return (((bitcast<u32>((x_8))) & (u32(2139095040)))) != u32(2139095040);
}

fn cloud_sunward_depth_0( cloud_3 : Clouds_0,  toLight_2 : vec3<f32>,  position_5 : vec3<f32>) -> f32
{
    var _S42 : f32 = cloud_shadow_bilinear_0(cloud_shadow_texel_position_0(cloud_shadow_space_0(cloud_3, toLight_2), position_5));
    var _S43 : bool;
    if(is_finite_0(_S42))
    {
        _S43 = _S42 > 0.0f;
    }
    else
    {
        _S43 = false;
    }
    var _S44 : f32;
    if(_S43)
    {
        _S44 = _S42;
    }
    else
    {
        _S44 = 0.0f;
    }
    return _S44;
}

fn cloud_sun_transmittance_0( cloud_4 : Clouds_0,  toLight_3 : vec3<f32>,  position_6 : vec3<f32>) -> f32
{
    var oT_1 : vec2<f32>;
    var _S45 : bool = box_intersect_0(position_6, toLight_3, cloud_4, &(oT_1));
    if(!_S45)
    {
        return 1.0f;
    }
    var chord_0 : f32 = oT_1.y - oT_1.x;
    var ahead_0 : f32;
    if(chord_0 > 0.0f)
    {
        ahead_0 = saturate((oT_1.y - max(oT_1.x, 0.0f)) / chord_0);
    }
    else
    {
        ahead_0 = 0.0f;
    }
    return exp(- cloud_sunward_depth_0(cloud_4, toLight_3, position_6) * ahead_0);
}

fn sun_sample_0( s_3 : TracedSurface_0,  v_5 : vec3<f32>,  energy_6 : vec2<f32>,  l_6 : vec3<f32>,  radiance_4 : vec3<f32>) -> LightSample_0
{
    var o_4 : LightSample_0;
    o_4.radiance_0 = vec3<f32>(0.0f);
    o_4.l_0 = vec3<f32>(0.0f, 1.0f, 0.0f);
    o_4.distance_0 = 0.0f;
    var o_5 : LightSample_0 = o_4;
    o_5.l_0 = l_6;
    o_5.distance_0 = 10000.0f;
    if((dot(s_3.normal_0, l_6)) <= 0.0f)
    {
        return o_5;
    }
    o_5.radiance_0 = brdf_direct_0(s_3.normal_0, v_5, l_6, s_3.albedo_0, s_3.metallic_0, s_3.roughness_0, surface_f0_0(s_3.albedo_0, s_3.metallic_0), radiance_4, energy_6);
    return o_5;
}

fn sun_light_sample_0( s_4 : TracedSurface_0,  v_6 : vec3<f32>,  energy_7 : vec2<f32>,  l_7 : vec3<f32>) -> LightSample_0
{
    var _S46 : f32;
    var _S47 : vec3<f32> = TracerScene_sun_radiance_0();
    for(;;)
    {
        if((traceFrame_0.cloud_shadow_gate_0.x) < 0.5f)
        {
            _S46 = 1.0f;
            break;
        }
        var _S48 : CloudParams_std140_0 = traceFrame_0.cloud_params_0;
        var _S49 : Clouds_0 = cloud_unpack_0(&(_S48));
        _S46 = cloud_sun_transmittance_0(_S49, traceFrame_0.light_dir_0.xyz, s_4.position_0);
        break;
    }
    return sun_sample_0(s_4, v_6, energy_7, l_7, _S47 * vec3<f32>(_S46));
}

struct TraceRay_0
{
     origin_0 : vec3<f32>,
     tmin_0 : f32,
     direction_1 : vec3<f32>,
     tmax_0 : f32,
};

struct TraceHit_0
{
     t_2 : f32,
     instance_0 : u32,
     triangle_0 : u32,
     barycentrics_0 : vec2<f32>,
};

fn trace_miss_0( tmax_1 : f32) -> TraceHit_0
{
    var hit_0 : TraceHit_0;
    hit_0.t_2 = tmax_1;
    hit_0.instance_0 = u32(4294967295);
    hit_0.triangle_0 = u32(0);
    hit_0.barycentrics_0 = vec2<f32>(0.0f, 0.0f);
    return hit_0;
}

fn nudge_0( c_2 : f32) -> f32
{
    var _S50 : f32;
    if((abs(c_2)) > 1.00000000317107685e-30f)
    {
        _S50 = c_2;
    }
    else
    {
        if(c_2 < 0.0f)
        {
            _S50 = -1.00000000317107685e-30f;
        }
        else
        {
            _S50 = 1.00000000317107685e-30f;
        }
    }
    return _S50;
}

fn safe_inverse_0( d_1 : vec3<f32>) -> vec3<f32>
{
    return vec3<f32>(1.0f / nudge_0(d_1.x), 1.0f / nudge_0(d_1.y), 1.0f / nudge_0(d_1.z));
}

struct BvhNode_0
{
     lo_1 : vec3<f32>,
     first_2 : u32,
     hi_1 : vec3<f32>,
     count_0 : u32,
};

fn load_node_0( index_3 : u32) -> BvhNode_0
{
    var a_3 : vec4<f32> = tracerRecords_0[index_3];
    var b_3 : vec4<f32> = tracerNodeMax_0[index_3];
    var node_0 : BvhNode_0;
    node_0.lo_1 = a_3.xyz;
    node_0.first_2 = (bitcast<u32>((a_3.w)));
    node_0.hi_1 = b_3.xyz;
    node_0.count_0 = (bitcast<u32>((b_3.w)));
    return node_0;
}

fn box_entry_0( node_1 : BvhNode_0,  origin_1 : vec3<f32>,  inv_0 : vec3<f32>,  tmin_1 : f32,  tmax_2 : f32) -> f32
{
    var t0_0 : vec3<f32> = (node_1.lo_1 - origin_1) * inv_0;
    var t1_1 : vec3<f32> = (node_1.hi_1 - origin_1) * inv_0;
    var lo_2 : vec3<f32> = min(t0_0, t1_1);
    var hi_2 : vec3<f32> = max(t0_0, t1_1);
    var _S51 : f32 = max(max(lo_2.x, lo_2.y), max(lo_2.z, tmin_1));
    var _S52 : f32;
    if(_S51 <= (min(min(hi_2.x, hi_2.y), min(hi_2.z, tmax_2)) * 1.00000035762786865f))
    {
        _S52 = _S51;
    }
    else
    {
        _S52 = 3.00000000549775576e+38f;
    }
    return _S52;
}

struct TraceInstance_0
{
     world_to_object_0 : array<vec4<f32>, i32(3)>,
     object_to_world_0 : array<vec4<f32>, i32(3)>,
     blas_root_0 : u32,
     flags_1 : u32,
     primitive_0 : u32,
     mesh_0 : u32,
};

fn load_instance_0( index_4 : u32) -> TraceInstance_0
{
    var base_1 : u32 = tracerInfo_0.instance_base_0 + index_4 * u32(7);
    var inst_0 : TraceInstance_0;
    inst_0.world_to_object_0[i32(0)] = tracerRecords_0[base_1];
    inst_0.world_to_object_0[i32(1)] = tracerRecords_0[base_1 + u32(1)];
    inst_0.world_to_object_0[i32(2)] = tracerRecords_0[base_1 + u32(2)];
    inst_0.object_to_world_0[i32(0)] = tracerRecords_0[base_1 + u32(3)];
    inst_0.object_to_world_0[i32(1)] = tracerRecords_0[base_1 + u32(4)];
    inst_0.object_to_world_0[i32(2)] = tracerRecords_0[base_1 + u32(5)];
    var tail_0 : vec4<u32> = (bitcast<vec4<u32>>((tracerRecords_0[base_1 + u32(6)])));
    inst_0.blas_root_0 = tail_0.x;
    inst_0.flags_1 = tail_0.y;
    inst_0.primitive_0 = tail_0.z;
    inst_0.mesh_0 = tail_0.w;
    return inst_0;
}

fn transform_point_0( rows_0 : array<vec4<f32>, i32(3)>,  p_0 : vec3<f32>) -> vec3<f32>
{
    var h_1 : vec4<f32> = vec4<f32>(p_0, 1.0f);
    return vec3<f32>(dot(rows_0[i32(0)], h_1), dot(rows_0[i32(1)], h_1), dot(rows_0[i32(2)], h_1));
}

fn transform_vector_0( rows_1 : array<vec4<f32>, i32(3)>,  v_7 : vec3<f32>) -> vec3<f32>
{
    return vec3<f32>(dot(rows_1[i32(0)].xyz, v_7), dot(rows_1[i32(1)].xyz, v_7), dot(rows_1[i32(2)].xyz, v_7));
}

fn trace_position_0( vertex_0 : u32) -> vec3<f32>
{
    return tracerPositions_0[vertex_0].xyz;
}

fn intersect_triangle_0( o_6 : vec3<f32>,  d_2 : vec3<f32>,  p0_0 : vec3<f32>,  p1_0 : vec3<f32>,  p2_0 : vec3<f32>) -> vec3<f32>
{
    var e1_0 : vec3<f32> = p1_0 - p0_0;
    var e2_0 : vec3<f32> = p2_0 - p0_0;
    var p_1 : vec3<f32> = cross(d_2, e2_0);
    var det_0 : f32 = dot(e1_0, p_1);
    const miss_0 : vec3<f32> = vec3<f32>(-1.0f, 0.0f, 0.0f);
    if(det_0 == 0.0f)
    {
        return miss_0;
    }
    var inv_1 : f32 = 1.0f / det_0;
    var s_5 : vec3<f32> = o_6 - p0_0;
    var u_3 : f32 = dot(s_5, p_1) * inv_1;
    var _S53 : bool;
    if(u_3 < 0.0f)
    {
        _S53 = true;
    }
    else
    {
        _S53 = u_3 > 1.0f;
    }
    if(_S53)
    {
        return miss_0;
    }
    var q_0 : vec3<f32> = cross(s_5, e1_0);
    var v_8 : f32 = dot(d_2, q_0) * inv_1;
    if(v_8 < 0.0f)
    {
        _S53 = true;
    }
    else
    {
        _S53 = (u_3 + v_8) > 1.0f;
    }
    if(_S53)
    {
        return miss_0;
    }
    return vec3<f32>(dot(e2_0, q_0) * inv_1, u_3, v_8);
}

fn trace_closer_0( t_3 : f32,  instance_1 : u32,  triangle_1 : u32,  best_0 : TraceHit_0) -> bool
{
    var _S54 : bool;
    if(t_3 < (best_0.t_2))
    {
        _S54 = true;
    }
    else
    {
        if(t_3 == (best_0.t_2))
        {
            if(instance_1 < (best_0.instance_0))
            {
                _S54 = true;
            }
            else
            {
                if(instance_1 == (best_0.instance_0))
                {
                    _S54 = triangle_1 < (best_0.triangle_0);
                }
                else
                {
                    _S54 = false;
                }
            }
        }
        else
        {
            _S54 = false;
        }
    }
    return _S54;
}

struct TraceMaterial_0
{
     base_color_0 : vec4<f32>,
     emissive_1 : vec3<f32>,
     alpha_cutoff_0 : f32,
     metallic_4 : f32,
     roughness_6 : f32,
     occlusion_strength_0 : f32,
     normal_scale_0 : f32,
     flags_2 : u32,
     layers_0 : vec3<u32>,
};

fn load_material_0( index_5 : u32) -> TraceMaterial_0
{
    var base_2 : u32 = tracerInfo_0.material_base_0 + index_5 * u32(14);
    var emissive_2 : vec4<f32> = tracerRecords_0[base_2 + u32(1)];
    var factors_0 : vec4<f32> = tracerRecords_0[base_2 + u32(2)];
    var words_0 : vec4<u32> = (bitcast<vec4<u32>>((tracerRecords_0[base_2 + u32(3)])));
    var m_1 : TraceMaterial_0;
    m_1.base_color_0 = tracerRecords_0[base_2];
    m_1.emissive_1 = emissive_2.xyz;
    m_1.alpha_cutoff_0 = emissive_2.w;
    m_1.metallic_4 = factors_0.x;
    m_1.roughness_6 = factors_0.y;
    m_1.occlusion_strength_0 = factors_0.z;
    m_1.normal_scale_0 = factors_0.w;
    m_1.flags_2 = words_0.x;
    m_1.layers_0 = words_0.yzw;
    return m_1;
}

struct TraceVertex_0
{
     normal_1 : vec3<f32>,
     tangent_0 : vec4<f32>,
     uv0_0 : vec2<f32>,
     uv1_0 : vec2<f32>,
     color_0 : vec4<f32>,
};

fn unpack_snorm2_0( bits_1 : u32) -> vec2<f32>
{
    return max(vec2<f32>(f32((i32((bits_1 << (u32(16)))) >> (u32(16)))), f32((i32(bits_1) >> (u32(16))))) / vec2<f32>(32767.0f), vec2<f32>(-1.0f, -1.0f));
}

fn oct_decode_0( e_0 : vec2<f32>) -> vec3<f32>
{
    var _S55 : f32 = e_0.x;
    var _S56 : f32 = e_0.y;
    var _S57 : f32 = 1.0f - abs(_S55) - abs(_S56);
    var v_9 : vec3<f32> = vec3<f32>(_S55, _S56, _S57);
    var _S58 : f32 = max(- _S57, 0.0f);
    var _S59 : f32;
    if(_S55 >= 0.0f)
    {
        _S59 = - _S58;
    }
    else
    {
        _S59 = _S58;
    }
    v_9[i32(0)] = v_9[i32(0)] + _S59;
    if((v_9.y) >= 0.0f)
    {
        _S59 = - _S58;
    }
    else
    {
        _S59 = _S58;
    }
    v_9[i32(1)] = v_9[i32(1)] + _S59;
    return normalize(v_9);
}

fn unpack_unorm2_0( bits_2 : u32) -> vec2<f32>
{
    return vec2<f32>(f32((bits_2 & (u32(65535)))), f32((bits_2 >> (u32(16))))) / vec2<f32>(65535.0f);
}

fn load_vertex_0( index_6 : u32) -> TraceVertex_0
{
    var a_4 : vec4<u32> = tracerVertices_0[index_6];
    var b_4 : vec4<u32> = tracerVertexExtras_0[index_6];
    var v_10 : TraceVertex_0;
    v_10.normal_1 = oct_decode_0(unpack_snorm2_0(a_4.x));
    var _S60 : u32 = a_4.y;
    var handedness_0 : f32;
    if(((_S60 & (u32(65536)))) != u32(0))
    {
        handedness_0 = -1.0f;
    }
    else
    {
        handedness_0 = 1.0f;
    }
    v_10.tangent_0 = vec4<f32>(oct_decode_0(unpack_snorm2_0((_S60 & (u32(4294901759))))), handedness_0);
    v_10.uv0_0 = (bitcast<vec2<f32>>((a_4.zw)));
    v_10.uv1_0 = (bitcast<vec2<f32>>((b_4.xy)));
    v_10.color_0 = vec4<f32>(unpack_unorm2_0(b_4.z), unpack_unorm2_0(b_4.w));
    return v_10;
}

fn material_layer_0( m_2 : TraceMaterial_0,  slot_0 : u32) -> u32
{
    var word_1 : u32;
    if(slot_0 < u32(2))
    {
        word_1 = m_2.layers_0.x;
    }
    else
    {
        if(slot_0 < u32(4))
        {
            word_1 = m_2.layers_0.y;
        }
        else
        {
            word_1 = m_2.layers_0.z;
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

fn transform_uv_0( uv_0 : vec2<f32>,  row0_0 : vec3<f32>,  row1_0 : vec3<f32>) -> vec2<f32>
{
    var _S61 : vec3<f32> = vec3<f32>(uv_0, 1.0f);
    return vec2<f32>(dot(_S61, row0_0), dot(_S61, row1_0));
}

fn material_slot_uv_0( material_0 : u32,  m_3 : TraceMaterial_0,  slot_1 : u32,  uv0_1 : vec2<f32>,  uv1_1 : vec2<f32>) -> vec2<f32>
{
    var uv_1 : vec2<f32>;
    if((((((m_3.flags_2) >> ((u32(4) + slot_1)))) & (u32(1)))) != u32(0))
    {
        uv_1 = uv1_1;
    }
    else
    {
        uv_1 = uv0_1;
    }
    var base_3 : u32 = tracerInfo_0.material_base_0 + material_0 * u32(14) + u32(4) + u32(2) * slot_1;
    return transform_uv_0(uv_1, tracerRecords_0[base_3].xyz, tracerRecords_0[base_3 + u32(1)].xyz);
}

fn wrap_coordinate_0( c_3 : f32,  mode_0 : u32,  half_texel_0 : f32) -> f32
{
    var _S62 : bool = mode_0 == u32(1);
    var _S63 : f32;
    if(_S62)
    {
        _S63 = 1.0f - abs(fract(c_3 * 0.5f) * 2.0f - 1.0f);
    }
    else
    {
        _S63 = c_3;
    }
    var _S64 : bool;
    if(_S62)
    {
        _S64 = true;
    }
    else
    {
        _S64 = mode_0 == u32(2);
    }
    if(_S64)
    {
        _S63 = clamp(_S63, half_texel_0, 1.0f - half_texel_0);
    }
    return _S63;
}

fn sample_material_slot_0( material_1 : u32,  m_4 : TraceMaterial_0,  slot_2 : u32,  uv0_2 : vec2<f32>,  uv1_2 : vec2<f32>,  lod_0 : f32) -> vec4<f32>
{
    var layer_0 : u32 = material_layer_0(m_4, slot_2);
    var _S65 : vec4<f32>;
    if(layer_0 == u32(65535))
    {
        if(slot_2 == u32(2))
        {
            _S65 = vec4<f32>(0.5f, 0.5f, 1.0f, 1.0f);
        }
        else
        {
            _S65 = vec4<f32>(1.0f, 1.0f, 1.0f, 1.0f);
        }
        return _S65;
    }
    var srgb_0 : bool;
    if(slot_2 == u32(0))
    {
        srgb_0 = true;
    }
    else
    {
        srgb_0 = slot_2 == u32(3);
    }
    var _S66 : u32;
    if(srgb_0)
    {
        _S66 = tracerInfo_0.srgb_layer_size_0;
    }
    else
    {
        _S66 = tracerInfo_0.linear_layer_size_0;
    }
    var half_texel_1 : f32 = 0.5f * exp2(max(lod_0, 0.0f)) / f32(_S66);
    var wrap_0 : u32 = ((m_4.flags_2) >> ((u32(9) + u32(4) * slot_2)));
    var uv_2 : vec2<f32> = material_slot_uv_0(material_1, m_4, slot_2, uv0_2, uv1_2);
    var coord_0 : vec3<f32> = vec3<f32>(wrap_coordinate_0(uv_2.x, (wrap_0 & (u32(3))), half_texel_1), wrap_coordinate_0(uv_2.y, (((wrap_0 >> (u32(2)))) & (u32(3))), half_texel_1), f32(layer_0));
    var nearest_0 : bool = (((((m_4.layers_0.z) >> ((u32(16) + slot_2)))) & (u32(1)))) != u32(0);
    if(srgb_0)
    {
        if(nearest_0)
        {
            _S65 = (textureSampleLevel((tracerSrgbLayers_0), (tracerNearestSampler_0), ((coord_0)).xy, i32(((coord_0)).z), (lod_0)));
        }
        else
        {
            _S65 = (textureSampleLevel((tracerSrgbLayers_0), (tracerLinearSampler_0), ((coord_0)).xy, i32(((coord_0)).z), (lod_0)));
        }
        return _S65;
    }
    if(nearest_0)
    {
        _S65 = (textureSampleLevel((tracerLinearLayers_0), (tracerNearestSampler_0), ((coord_0)).xy, i32(((coord_0)).z), (lod_0)));
    }
    else
    {
        _S65 = (textureSampleLevel((tracerLinearLayers_0), (tracerLinearSampler_0), ((coord_0)).xy, i32(((coord_0)).z), (lod_0)));
    }
    return _S65;
}

fn alpha_masked_out_0( alpha_mode_0 : i32,  alpha_0 : f32,  cutoff_0 : f32) -> bool
{
    var _S67 : bool;
    if(alpha_mode_0 == i32(1))
    {
        _S67 = alpha_0 < cutoff_0;
    }
    else
    {
        _S67 = false;
    }
    return _S67;
}

fn hit_masked_out_0( tri_0 : vec4<u32>,  barycentrics_1 : vec2<f32>) -> bool
{
    var material_2 : u32 = ((tri_0.w) & (u32(16777215)));
    var m_5 : TraceMaterial_0 = load_material_0(material_2);
    var mode_1 : i32 = i32(((m_5.flags_2) & (u32(3))));
    if(mode_1 != i32(1))
    {
        return false;
    }
    var _S68 : f32 = barycentrics_1.x;
    var _S69 : f32 = barycentrics_1.y;
    var _S70 : f32 = 1.0f - _S68 - _S69;
    var a_5 : TraceVertex_0 = load_vertex_0(tri_0.x);
    var b_5 : TraceVertex_0 = load_vertex_0(tri_0.y);
    var c_4 : TraceVertex_0 = load_vertex_0(tri_0.z);
    var _S71 : vec2<f32> = vec2<f32>(_S70);
    var _S72 : vec2<f32> = vec2<f32>(_S68);
    var _S73 : vec2<f32> = vec2<f32>(_S69);
    return alpha_masked_out_0(mode_1, m_5.base_color_0.w * (a_5.color_0.w * _S70 + b_5.color_0.w * _S68 + c_4.color_0.w * _S69) * sample_material_slot_0(material_2, m_5, u32(0), a_5.uv0_0 * _S71 + b_5.uv0_0 * _S72 + c_4.uv0_0 * _S73, a_5.uv1_0 * _S71 + b_5.uv1_0 * _S72 + c_4.uv1_0 * _S73, 0.0f).w, m_5.alpha_cutoff_0);
}

fn trace_scene_0( ray_0 : TraceRay_0,  any_hit_0 : bool) -> TraceHit_0
{
    var origin_2 : vec3<f32>;
    var inv_2 : vec3<f32>;
    var direction_2 : vec3<f32>;
    var blas_floor_0 : u32;
    var best_1 : TraceHit_0 = trace_miss_0(ray_0.tmax_0);
    if((tracerInfo_0.instance_count_0) == u32(0))
    {
        return best_1;
    }
    var inv_3 : vec3<f32> = safe_inverse_0(ray_0.direction_1);
    var stack_0 : array<u32, i32(96)>;
    var node_2 : BvhNode_0 = load_node_0(tracerInfo_0.tlas_root_0);
    var live_0 : bool = (box_entry_0(node_2, ray_0.origin_0, inv_3, ray_0.tmin_0, best_1.t_2)) < 3.00000000549775576e+38f;
    var node_3 : BvhNode_0 = node_2;
    var origin_3 : vec3<f32> = ray_0.origin_0;
    var inv_4 : vec3<f32> = inv_3;
    var blas_floor_1 : u32 = u32(4294967295);
    var direction_3 : vec3<f32> = ray_0.direction_1;
    var instance_2 : u32 = u32(0);
    var sp_0 : u32 = u32(0);
    for(;;)
    {
        if(live_0)
        {
        }
        else
        {
            break;
        }
        var _S74 : BvhNode_0 = node_3;
        var _S75 : bool;
        var node_4 : BvhNode_0;
        var origin_4 : vec3<f32>;
        var inv_5 : vec3<f32>;
        var direction_4 : vec3<f32>;
        var blas_floor_2 : u32;
        var blas_floor_3 : u32;
        if((node_3.count_0) == u32(0))
        {
            var _S76 : BvhNode_0 = node_3;
            var a_6 : BvhNode_0 = load_node_0(node_3.first_2);
            var _S77 : u32 = node_3.first_2 + u32(1);
            var b_6 : BvhNode_0 = load_node_0(_S77);
            var ta_0 : f32 = box_entry_0(a_6, origin_3, inv_4, ray_0.tmin_0, best_1.t_2);
            var tb_0 : f32 = box_entry_0(b_6, origin_3, inv_4, ray_0.tmin_0, best_1.t_2);
            var flip_0 : bool = tb_0 < ta_0;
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
            if(t_near_0 < 3.00000000549775576e+38f)
            {
                if(t_far_0 < 3.00000000549775576e+38f)
                {
                    _S75 = sp_0 < u32(96);
                }
                else
                {
                    _S75 = false;
                }
                if(_S75)
                {
                    if(flip_0)
                    {
                        blas_floor_2 = _S76.first_2;
                    }
                    else
                    {
                        blas_floor_2 = _S77;
                    }
                    stack_0[sp_0] = blas_floor_2;
                    sp_0 = sp_0 + u32(1);
                }
                if(flip_0)
                {
                    node_3 = b_6;
                }
                else
                {
                    node_3 = a_6;
                }
                continue;
            }
            blas_floor_2 = blas_floor_1;
            origin_4 = origin_3;
            inv_5 = inv_4;
            node_4 = node_3;
            direction_4 = direction_3;
        }
        else
        {
            if(blas_floor_1 == u32(4294967295))
            {
                var _S78 : BvhNode_0 = node_3;
                var inst_1 : TraceInstance_0 = load_instance_0(node_3.first_2);
                var origin_5 : vec3<f32> = transform_point_0(inst_1.world_to_object_0, ray_0.origin_0);
                var direction_5 : vec3<f32> = transform_vector_0(inst_1.world_to_object_0, ray_0.direction_1);
                var inv_6 : vec3<f32> = safe_inverse_0(direction_5);
                var node_5 : BvhNode_0 = load_node_0(inst_1.blas_root_0);
                if((box_entry_0(node_5, origin_5, inv_6, ray_0.tmin_0, best_1.t_2)) < 3.00000000549775576e+38f)
                {
                    node_3 = node_5;
                    origin_3 = origin_5;
                    inv_4 = inv_6;
                    blas_floor_1 = sp_0;
                    direction_3 = direction_5;
                    instance_2 = _S78.first_2;
                    continue;
                }
                blas_floor_2 = sp_0;
                origin_4 = origin_5;
                inv_5 = inv_6;
                node_4 = node_5;
                direction_4 = direction_5;
                blas_floor_3 = _S78.first_2;
            }
            else
            {
                blas_floor_2 = u32(0);
                for(;;)
                {
                    if(blas_floor_2 < (_S74.count_0))
                    {
                    }
                    else
                    {
                        break;
                    }
                    var triangle_2 : u32 = node_3.first_2 + blas_floor_2;
                    var tri_1 : vec4<u32> = tracerTriangles_0[triangle_2];
                    var hit_1 : vec3<f32> = intersect_triangle_0(origin_3, direction_3, trace_position_0(tri_1.x), trace_position_0(tri_1.y), trace_position_0(tri_1.z));
                    var _S79 : f32 = hit_1.x;
                    if(_S79 < (ray_0.tmin_0))
                    {
                        _S75 = true;
                    }
                    else
                    {
                        _S75 = !trace_closer_0(_S79, instance_2, triangle_2, best_1);
                    }
                    if(_S75)
                    {
                        blas_floor_2 = blas_floor_2 + u32(1);
                        continue;
                    }
                    var _S80 : bool;
                    if((((tri_1.w) & (u32(2147483648)))) != u32(0))
                    {
                        _S80 = hit_masked_out_0(tri_1, hit_1.yz);
                    }
                    else
                    {
                        _S80 = false;
                    }
                    if(_S80)
                    {
                        blas_floor_2 = blas_floor_2 + u32(1);
                        continue;
                    }
                    best_1.t_2 = _S79;
                    best_1.instance_0 = instance_2;
                    best_1.triangle_0 = triangle_2;
                    best_1.barycentrics_0 = hit_1.yz;
                    if(any_hit_0)
                    {
                        return best_1;
                    }
                    blas_floor_2 = blas_floor_2 + u32(1);
                }
                blas_floor_2 = blas_floor_1;
                origin_4 = origin_3;
                inv_5 = inv_4;
                node_4 = node_3;
                direction_4 = direction_3;
                blas_floor_3 = instance_2;
            }
            instance_2 = blas_floor_3;
        }
        blas_floor_3 = blas_floor_2;
        var origin_6 : vec3<f32> = origin_4;
        var inv_7 : vec3<f32> = inv_5;
        var node_6 : BvhNode_0 = node_4;
        var direction_6 : vec3<f32> = direction_4;
        var sp_1 : u32 = sp_0;
        for(;;)
        {
            if(sp_1 == blas_floor_3)
            {
                origin_2 = ray_0.origin_0;
                inv_2 = inv_3;
                blas_floor_0 = u32(4294967295);
                direction_2 = ray_0.direction_1;
            }
            else
            {
                origin_2 = origin_6;
                inv_2 = inv_7;
                blas_floor_0 = blas_floor_3;
                direction_2 = direction_6;
            }
            if(sp_1 == u32(0))
            {
                live_0 = false;
                node_3 = node_6;
                sp_0 = sp_1;
                break;
            }
            var sp_2 : u32 = sp_1 - u32(1);
            var node_7 : BvhNode_0 = load_node_0(stack_0[sp_2]);
            if((box_entry_0(node_7, origin_2, inv_2, ray_0.tmin_0, best_1.t_2)) < 3.00000000549775576e+38f)
            {
                live_0 = true;
                node_3 = node_7;
                sp_0 = sp_2;
                break;
            }
            blas_floor_3 = blas_floor_0;
            origin_6 = origin_2;
            inv_7 = inv_2;
            node_6 = node_7;
            direction_6 = direction_2;
            sp_1 = sp_2;
        }
        origin_3 = origin_2;
        inv_4 = inv_2;
        blas_floor_1 = blas_floor_0;
        direction_3 = direction_2;
    }
    return best_1;
}

fn trace_any_0( ray_1 : TraceRay_0) -> bool
{
    return (trace_scene_0(ray_1, true).instance_0) != u32(4294967295);
}

fn shadowed_0( s_6 : TracedSurface_0,  light_4 : LightSample_0) -> vec3<f32>
{
    var _S81 : bool;
    if((any(((light_4.radiance_0) > vec3<f32>(0.0f)))))
    {
        var ray_2 : TraceRay_0;
        ray_2.origin_0 = s_6.position_0 + s_6.face_normal_0 * vec3<f32>(0.00009999999747379f);
        ray_2.tmin_0 = 0.00100000004749745f;
        ray_2.direction_1 = light_4.l_0;
        ray_2.tmax_0 = min(light_4.distance_0, 10000.0f);
        _S81 = !trace_any_0(ray_2);
    }
    else
    {
        _S81 = false;
    }
    var _S82 : vec3<f32>;
    if(_S81)
    {
        _S82 = light_4.radiance_0;
    }
    else
    {
        _S82 = vec3<f32>(0.0f);
    }
    return _S82;
}

fn next_event_0( s_7 : TracedSurface_0,  takes_light_0 : bool,  v_11 : vec3<f32>,  energy_8 : vec2<f32>,  throughput_0 : vec3<f32>,  fog_1 : PathFog_0,  rng_4 : ptr<function, PathRng_0>) -> vec3<f32>
{
    if((traceFrame_0.furnace_0.w) > 0.5f)
    {
        return vec3<f32>(0.0f);
    }
    var o_7 : LightSample_0;
    var _S83 : vec3<f32> = vec3<f32>(0.0f);
    o_7.radiance_0 = _S83;
    o_7.l_0 = vec3<f32>(0.0f, 1.0f, 0.0f);
    o_7.distance_0 = 0.0f;
    var lights_1 : array<LightSample_0, i32(3)>;
    lights_1[i32(0)] = o_7;
    lights_1[i32(1)] = o_7;
    lights_1[i32(2)] = fog_1.sun_3;
    if(takes_light_0)
    {
        var _S84 : vec3<f32> = drawn_sun_direction_0(&((*rng_4)));
        lights_1[i32(0)] = sun_light_sample_0(s_7, v_11, energy_8, _S84);
        var _S85 : LightSample_0 = picked_punctual_sample_0(s_7, v_11, energy_8, &((*rng_4)));
        lights_1[i32(1)] = _S85;
        lights_1[i32(0)].radiance_0 = lights_1[i32(0)].radiance_0 * throughput_0;
        lights_1[i32(1)].radiance_0 = lights_1[i32(1)].radiance_0 * throughput_0;
    }
    var i_1 : u32 = u32(0);
    var lit_0 : vec3<f32> = _S83;
    for(;;)
    {
        if(i_1 < u32(3))
        {
        }
        else
        {
            break;
        }
        var from_0 : TracedSurface_0;
        if(i_1 == u32(2))
        {
            from_0 = fog_1.point_0;
        }
        else
        {
            from_0 = s_7;
        }
        var lit_1 : vec3<f32> = lit_0 + shadowed_0(from_0, lights_1[i_1]);
        i_1 = i_1 + u32(1);
        lit_0 = lit_1;
    }
    return lit_0;
}

fn sky_is_computed_0( mode_2 : f32) -> bool
{
    return mode_2 > 2.5f;
}

fn sky_view_sun_0( dir_3 : vec3<f32>,  sun_4 : vec3<f32>,  light_5 : vec3<f32>,  tan_radius_1 : f32) -> vec3<f32>
{
    var along_0 : f32 = dot(dir_3, sun_4);
    var _S86 : bool;
    if(tan_radius_1 <= 0.0f)
    {
        _S86 = true;
    }
    else
    {
        _S86 = along_0 <= 0.0f;
    }
    if(_S86)
    {
        _S86 = true;
    }
    else
    {
        _S86 = (over_horizon_0(dir_3)) < 0.0f;
    }
    if(_S86)
    {
        return vec3<f32>(0.0f);
    }
    return light_5 * vec3<f32>((10.0f * (1.0f - smoothstep(0.89999997615814209f, 1.10000002384185791f, length(cross(dir_3, sun_4)) / (along_0 * tan_radius_1)))));
}

fn computed_sky_0( dir_4 : vec3<f32>,  sun_5 : vec3<f32>,  light_6 : vec3<f32>,  tan_radius_2 : f32) -> vec3<f32>
{
    return sky_view_radiance_0(dir_4, sun_5) + sky_view_sun_0(dir_4, sun_5, light_6, tan_radius_2);
}

fn turn_about_up_0( dir_5 : vec3<f32>,  yaw_0 : f32) -> vec3<f32>
{
    var c_5 : f32 = cos(yaw_0);
    var s_8 : f32 = sin(yaw_0);
    var _S87 : f32 = dir_5.x;
    var _S88 : f32 = dir_5.z;
    return vec3<f32>(c_5 * _S87 + s_8 * _S88, dir_5.y, c_5 * _S88 - s_8 * _S87);
}

fn hdr_safe_0( radiance_5 : vec3<f32>) -> vec3<f32>
{
    var _S89 : vec3<f32> = vec3<f32>(0.0f);
    return clamp(select(radiance_5, _S89, (((bitcast<vec3<u32>>((radiance_5))) & (vec3<u32>(u32(2147483647))))) > vec3<u32>(u32(2139095040))), _S89, vec3<f32>(65000.0f));
}

fn aces_tonemap_inverse_0( display_0 : vec3<f32>) -> vec3<f32>
{
    var y_0 : vec3<f32> = clamp(display_0, vec3<f32>(0.0f), vec3<f32>(1.0f));
    var qa_0 : vec3<f32> = vec3<f32>(2.50999999046325684f) - vec3<f32>(2.43000006675720215f) * y_0;
    var qb_0 : vec3<f32> = vec3<f32>(0.02999999932944775f) - vec3<f32>(0.5899999737739563f) * y_0;
    return ((vec3<f32>(0) - qb_0) + sqrt(qb_0 * qb_0 + vec3<f32>(4.0f) * qa_0 * vec3<f32>(0.14000000059604645f) * y_0)) / (vec3<f32>(2.0f) * qa_0);
}

fn sky_gradient_0( dir_6 : vec3<f32>) -> vec3<f32>
{
    var _S90 : f32 = dir_6.y;
    if(_S90 >= 0.0f)
    {
        return mix(vec3<f32>(0.55000001192092896f, 0.62000000476837158f, 0.72000002861022949f), vec3<f32>(0.09000000357627869f, 0.15999999642372131f, 0.34999999403953552f), vec3<f32>(pow(clamp(_S90, 0.0f, 1.0f), 0.69999998807907104f)));
    }
    else
    {
        return mix(vec3<f32>(0.55000001192092896f, 0.62000000476837158f, 0.72000002861022949f), vec3<f32>(0.18000000715255737f, 0.15999999642372131f, 0.15000000596046448f), vec3<f32>(clamp(- _S90 * 3.0f, 0.0f, 1.0f)));
    }
}

fn sun_disk_0( dir_7 : vec3<f32>,  lightDir_0 : vec3<f32>,  intensity_0 : f32) -> vec3<f32>
{
    var _S91 : f32 = max(dot(dir_7, normalize(lightDir_0)), 0.0f);
    return vec3<f32>(1.0f, 0.94999998807907104f, 0.85000002384185791f) * vec3<f32>((pow(_S91, 1200.0f) * 24.0f + pow(_S91, 48.0f) * 0.5f)) * vec3<f32>((intensity_0 * 0.40000000596046448f));
}

fn drawn_sky_0( mode_3 : f32,  image_0 : vec3<f32>,  dir_8 : vec3<f32>,  light_dir_1 : vec3<f32>,  sun_intensity_0 : f32) -> vec3<f32>
{
    if(sky_is_computed_0(mode_3))
    {
        return hdr_safe_0(image_0);
    }
    if(mode_3 > 1.5f)
    {
        return aces_tonemap_inverse_0(vec3<f32>(0.0f, 0.0f, 0.5f));
    }
    if(mode_3 > 0.5f)
    {
        return aces_tonemap_inverse_0(image_0);
    }
    return hdr_safe_0(sky_gradient_0(dir_8) + sun_disk_0(dir_8, light_dir_1, sun_intensity_0));
}

fn share_below_horizon_0( height_0 : f32,  roughness_7 : f32) -> f32
{
    var sharpness_0 : f32 = 0.5f * (1.0f / max(roughness_7 * roughness_7, 0.00009999999747379f) + sqrt(roughness_7));
    return 0.5f - 0.5f * sharpness_0 * height_0 / sqrt(1.0f + (sharpness_0 * sharpness_0 - 1.0f) * height_0 * height_0);
}

fn cloud_unpack_1( scene_1 : ptr<function, CloudParams_std140_0>) -> Clouds_0
{
    var cloud_5 : Clouds_0;
    cloud_5.num_march_steps_0 = i32(clamp((*scene_1).cloudParameters_0.w, 4.0f, 128.0f));
    cloud_5.num_march_steps_to_light_0 = i32(clamp((*scene_1).cloudLightMarch_0.x, 1.0f, 128.0f));
    cloud_5.scale_0 = (*scene_1).cloudMeshScale_0.w;
    cloud_5.threshold_0 = (*scene_1).cloudMeshOffset_0.w;
    cloud_5.pillowness_0 = (*scene_1).cloudParameters_0.x;
    cloud_5.cirrus_effect_0 = (*scene_1).cloudParameters_0.y;
    cloud_5.powder_effect_0 = ((*scene_1).cloudParameters_0.z) > 0.5f;
    cloud_5.radius_0 = (*scene_1).cloudMeshScale_0.xyz * vec3<f32>(10.0f);
    cloud_5.offset_0 = (*scene_1).cloudMeshOffset_0.xyz;
    cloud_5.wind_offset_0 = (*scene_1).cloudLightMarch_0.yzw;
    return cloud_5;
}

fn box_intersect_1( ro_1 : vec3<f32>,  rd_1 : vec3<f32>,  cloud_6 : Clouds_0,  oT_2 : ptr<function, vec2<f32>>) -> bool
{
    (*oT_2) = vec2<f32>(0.0f, 0.0f);
    var m_6 : vec3<f32> = vec3<f32>(1.0f) / select(rd_1, vec3<f32>(1.00000000317107685e-30f), rd_1 == vec3<f32>(0.0f));
    var k_5 : vec3<f32> = abs(m_6) * cloud_6.radius_0;
    var _S92 : vec3<f32> = (vec3<f32>(0) - m_6 * (ro_1 - cloud_6.offset_0));
    var t1_2 : vec3<f32> = _S92 - k_5;
    var t2_1 : vec3<f32> = _S92 + k_5;
    var _S93 : f32 = max(max(t1_2.x, t1_2.y), t1_2.z);
    var _S94 : f32 = min(min(t2_1.x, t2_1.y), t2_1.z);
    var _S95 : bool;
    if(_S93 > _S94)
    {
        _S95 = true;
    }
    else
    {
        _S95 = _S94 < 0.0f;
    }
    if(_S95)
    {
        return false;
    }
    (*oT_2) = vec2<f32>(_S93, _S94);
    return true;
}

fn cloud_sky_transmittance_0( cloud_7 : Clouds_0,  toLight_4 : vec3<f32>,  position_7 : vec3<f32>,  dir_9 : vec3<f32>) -> f32
{
    var oT_3 : vec2<f32>;
    var _S96 : bool = box_intersect_1(position_7, dir_9, cloud_7, &(oT_3));
    if(!_S96)
    {
        return 1.0f;
    }
    var _S97 : f32 = max(oT_3.x, 0.0f);
    var ahead_1 : f32 = oT_3.y - _S97;
    var middle_0 : vec3<f32> = position_7 + dir_9 * vec3<f32>((_S97 + 0.5f * ahead_1));
    var sunward_0 : vec2<f32>;
    var _S98 : bool = box_intersect_1(middle_0, toLight_4, cloud_7, &(sunward_0));
    if(!_S98)
    {
        return 1.0f;
    }
    return 1.0f / (1.0f + 0.375f * (cloud_sunward_depth_0(cloud_7, toLight_4, middle_0) * ahead_1 / max(sunward_0.y - sunward_0.x, 9.99999997475242708e-07f)));
}

fn path_miss_0( origin_7 : vec3<f32>,  dir_10 : vec3<f32>,  bounce_0 : u32) -> vec3<f32>
{
    var sky_2 : vec3<f32>;
    if((traceFrame_0.furnace_0.w) > 0.5f)
    {
        sky_2 = vec3<f32>(traceFrame_0.furnace_0.x);
    }
    else
    {
        if(bounce_0 == u32(0))
        {
            var mode_4 : f32 = f32(traceFrame_0.lights_0.w);
            var sun_6 : vec3<f32> = traceFrame_0.light_dir_0.xyz;
            if(sky_is_computed_0(mode_4))
            {
                sky_2 = computed_sky_0(dir_10, sun_6, traceFrame_0.light_radiance_0.xyz, traceFrame_0.sky_turn_0.y);
            }
            else
            {
                sky_2 = (textureSampleLevel((tracerSkybox_0), (tracerIblSampler_0), (turn_about_up_0(dir_10, traceFrame_0.sky_turn_0.x)), (0.0f))).xyz;
            }
            var _S99 : vec3<f32> = drawn_sky_0(mode_4, sky_2, dir_10, sun_6, traceFrame_0.light_dir_0.w);
            sky_2 = _S99;
        }
        else
        {
            var baked_0 : vec3<f32> = (textureSampleLevel((tracerPrefiltered_0), (tracerIblSampler_0), (turn_about_up_0(dir_10, traceFrame_0.sky_turn_0.x)), (0.0f))).xyz + traceFrame_0.sky_ground_0.xyz * vec3<f32>(share_below_horizon_0(dir_10.y, 0.0f));
            if((traceFrame_0.lights_0.y) != u32(0))
            {
                sky_2 = baked_0;
            }
            else
            {
                sky_2 = sky_gradient_0(dir_10);
            }
            if((traceFrame_0.cloud_shadow_gate_0.x) >= 0.5f)
            {
                var _S100 : CloudParams_std140_0 = traceFrame_0.cloud_params_0;
                var _S101 : Clouds_0 = cloud_unpack_1(&(_S100));
                sky_2 = sky_2 * vec3<f32>(cloud_sky_transmittance_0(_S101, traceFrame_0.light_dir_0.xyz, origin_7, dir_10));
            }
            var _S102 : vec3<f32> = sky_2 * vec3<f32>(traceFrame_0.light_radiance_0.w);
            sky_2 = _S102;
        }
    }
    return sky_2;
}

fn TracedSurface_x24init_0( position_8 : vec3<f32>,  face_normal_1 : vec3<f32>,  normal_2 : vec3<f32>,  albedo_5 : vec3<f32>,  emissive_3 : vec3<f32>,  metallic_5 : f32,  roughness_8 : f32,  occlusion_1 : f32,  unlit_1 : bool) -> TracedSurface_0
{
    var _S103 : TracedSurface_0;
    _S103.position_0 = position_8;
    _S103.face_normal_0 = face_normal_1;
    _S103.normal_0 = normal_2;
    _S103.albedo_0 = albedo_5;
    _S103.emissive_0 = emissive_3;
    _S103.metallic_0 = metallic_5;
    _S103.roughness_0 = roughness_8;
    _S103.occlusion_0 = occlusion_1;
    _S103.unlit_0 = unlit_1;
    return _S103;
}

fn no_path_fog_0() -> PathFog_0
{
    var o_8 : PathFog_0;
    o_8.left_0 = 1.0f;
    var _S104 : vec3<f32> = vec3<f32>(0.0f);
    o_8.sky_1 = _S104;
    o_8.point_0 = TracedSurface_x24init_0(_S104, _S104, _S104, _S104, _S104, 0.0f, 0.0f, 0.0f, false);
    var o_9 : LightSample_0;
    o_9.radiance_0 = _S104;
    o_9.l_0 = vec3<f32>(0.0f, 1.0f, 0.0f);
    o_9.distance_0 = 0.0f;
    o_8.sun_3 = o_9;
    return o_8;
}

struct Fog_0
{
     density_0 : f32,
     eye_height_0 : f32,
     inverse_height_0 : f32,
     reach_0 : f32,
     sky_3 : vec3<f32>,
     anisotropy_0 : f32,
     eye_1 : vec3<f32>,
     shade_0 : f32,
     axis_1 : vec3<f32>,
     corner_1 : vec3<f32>,
     across_1 : vec4<f32>,
     down_1 : vec4<f32>,
     to_sun_1 : vec3<f32>,
     sun_7 : vec3<f32>,
};

fn fog_unpack_0() -> Fog_0
{
    var fog_2 : Fog_0;
    fog_2.density_0 = traceFrame_0.fog_0.air_0.x;
    fog_2.eye_height_0 = traceFrame_0.fog_0.air_0.y;
    fog_2.inverse_height_0 = traceFrame_0.fog_0.air_0.z;
    fog_2.reach_0 = traceFrame_0.fog_0.air_0.w;
    fog_2.sky_3 = traceFrame_0.fog_0.sky_0.xyz;
    fog_2.anisotropy_0 = traceFrame_0.fog_0.sky_0.w;
    fog_2.eye_1 = traceFrame_0.fog_0.eye_0.xyz;
    fog_2.shade_0 = traceFrame_0.fog_0.eye_0.w;
    fog_2.axis_1 = traceFrame_0.fog_0.axis_0.xyz;
    fog_2.corner_1 = traceFrame_0.fog_0.corner_0.xyz;
    fog_2.across_1 = traceFrame_0.fog_0.across_0;
    fog_2.down_1 = traceFrame_0.fog_0.down_0;
    fog_2.to_sun_1 = traceFrame_0.fog_0.to_sun_0.xyz;
    fog_2.sun_7 = traceFrame_0.fog_0.sun_0.xyz;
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

fn fog_air_0( height_1 : f32) -> f32
{
    return exp(- max(height_1, 0.0f));
}

fn fog_air_below_0( height_2 : f32) -> f32
{
    return min(height_2, 0.0f) - fog_air_0(height_2);
}

fn fog_optical_depth_0( fog_4 : Fog_0,  rise_0 : f32,  distance_2 : f32) -> f32
{
    var climb_0 : f32 = rise_0 * distance_2 * fog_4.inverse_height_0;
    var mean_0 : f32;
    if((abs(climb_0)) < 0.00999999977648258f)
    {
        mean_0 = fog_air_0(fog_4.eye_height_0 + 0.5f * climb_0);
    }
    else
    {
        mean_0 = (fog_air_below_0(fog_4.eye_height_0 + climb_0) - fog_air_below_0(fog_4.eye_height_0)) / climb_0;
    }
    return fog_4.density_0 * distance_2 * mean_0;
}

fn fog_distance_0( fog_5 : Fog_0,  rise_1 : f32,  depth_0 : f32) -> f32
{
    var rise_in_heights_0 : f32 = rise_1 * fog_5.inverse_height_0;
    var climb_1 : f32 = depth_0 / max(fog_5.density_0 * fog_air_0(fog_5.eye_height_0), 1.00000000317107685e-30f) * rise_in_heights_0;
    if((abs(climb_1)) < 0.00999999977648258f)
    {
        return depth_0 / max(fog_5.density_0 * fog_air_0(fog_5.eye_height_0 + 0.5f * climb_1), 1.00000000317107685e-30f);
    }
    var below_0 : f32 = fog_air_below_0(fog_5.eye_height_0) + depth_0 * rise_in_heights_0 / fog_5.density_0;
    var height_3 : f32;
    if(below_0 < -1.0f)
    {
        height_3 = below_0 + 1.0f;
    }
    else
    {
        height_3 = - log(max(- below_0, 1.00000000317107685e-30f));
    }
    return (height_3 - fog_5.eye_height_0) / rise_in_heights_0;
}

fn fog_drawn_distance_0( fog_6 : Fog_0,  rise_2 : f32,  distance_3 : f32,  u_4 : f32) -> f32
{
    return clamp(fog_distance_0(fog_6, rise_2, - log(max(1.0f - u_4 * (1.0f - exp(- fog_optical_depth_0(fog_6, rise_2, distance_3))), 1.00000001168609742e-07f))), 0.0f, distance_3);
}

fn phase_HG_0( cosTheta_0 : f32,  g_0 : f32) -> f32
{
    var _S105 : f32 = g_0 * g_0;
    var denom_1 : f32 = 1.0f + _S105 - 2.0f * g_0 * cosTheta_0;
    return 0.07957746833562851f * ((1.0f - _S105) / (denom_1 * sqrt(denom_1)));
}

fn fog_glow_0( fog_7 : Fog_0,  dir_11 : vec3<f32>) -> vec3<f32>
{
    return fog_7.sun_7 * vec3<f32>(phase_HG_0(dot(dir_11, fog_7.to_sun_1), fog_7.anisotropy_0));
}

fn cloud_unpack_2( scene_2 : ptr<function, CloudParams_std140_0>) -> Clouds_0
{
    var cloud_8 : Clouds_0;
    cloud_8.num_march_steps_0 = i32(clamp((*scene_2).cloudParameters_0.w, 4.0f, 128.0f));
    cloud_8.num_march_steps_to_light_0 = i32(clamp((*scene_2).cloudLightMarch_0.x, 1.0f, 128.0f));
    cloud_8.scale_0 = (*scene_2).cloudMeshScale_0.w;
    cloud_8.threshold_0 = (*scene_2).cloudMeshOffset_0.w;
    cloud_8.pillowness_0 = (*scene_2).cloudParameters_0.x;
    cloud_8.cirrus_effect_0 = (*scene_2).cloudParameters_0.y;
    cloud_8.powder_effect_0 = ((*scene_2).cloudParameters_0.z) > 0.5f;
    cloud_8.radius_0 = (*scene_2).cloudMeshScale_0.xyz * vec3<f32>(10.0f);
    cloud_8.offset_0 = (*scene_2).cloudMeshOffset_0.xyz;
    cloud_8.wind_offset_0 = (*scene_2).cloudLightMarch_0.yzw;
    return cloud_8;
}

fn path_fog_0( dir_12 : vec3<f32>,  hit_2 : bool,  position_9 : vec3<f32>,  rng_5 : ptr<function, PathRng_0>) -> PathFog_0
{
    var o_10 : PathFog_0 = no_path_fog_0();
    var _S106 : Fog_0 = TracerScene_fog_0();
    var _S107 : bool;
    if((_S106.density_0) <= 0.0f)
    {
        _S107 = true;
    }
    else
    {
        _S107 = (traceFrame_0.furnace_0.w) > 0.5f;
    }
    if(_S107)
    {
        return o_10;
    }
    var distance_4 : f32;
    if(hit_2)
    {
        distance_4 = dot(position_9 - _S106.eye_1, dir_12);
    }
    else
    {
        distance_4 = fog_sky_distance_0(_S106);
    }
    var _S108 : f32 = dir_12.y;
    var _S109 : f32 = exp(- fog_optical_depth_0(_S106, _S108, distance_4));
    o_10.left_0 = _S109;
    var _S110 : f32 = 1.0f - _S109;
    o_10.sky_1 = _S106.sky_3 * vec3<f32>(_S110);
    var _S111 : f32 = rng_next_0(&((*rng_5)));
    var _S112 : vec3<f32> = _S106.eye_1 + dir_12 * vec3<f32>(fog_drawn_distance_0(_S106, _S108, distance_4, _S111));
    o_10.point_0.position_0 = _S112;
    var _S113 : vec3<f32> = drawn_sun_direction_0(&((*rng_5)));
    o_10.sun_3.l_0 = _S113;
    o_10.sun_3.distance_0 = 10000.0f;
    var _S114 : vec3<f32> = fog_glow_0(_S106, dir_12);
    for(;;)
    {
        if((traceFrame_0.cloud_shadow_gate_0.x) < 0.5f)
        {
            distance_4 = 1.0f;
            break;
        }
        var _S115 : CloudParams_std140_0 = traceFrame_0.cloud_params_0;
        var _S116 : Clouds_0 = cloud_unpack_2(&(_S115));
        distance_4 = cloud_sun_transmittance_0(_S116, traceFrame_0.light_dir_0.xyz, _S112);
        break;
    }
    o_10.sun_3.radiance_0 = _S114 * vec3<f32>((_S110 * distance_4));
    return o_10;
}

fn furnace_surface_0( s_9 : TracedSurface_0) -> TracedSurface_0
{
    var _S117 : TracedSurface_0 = s_9;
    var _S118 : vec2<f32> = traceFrame_0.furnace_0.yz;
    _S117.albedo_0 = vec3<f32>(1.0f);
    _S117.emissive_0 = vec3<f32>(0.0f);
    _S117.unlit_0 = false;
    _S117.metallic_0 = _S118.x;
    _S117.roughness_0 = clamp(_S118.y, 0.04500000178813934f, 1.0f);
    return _S117;
}

struct TracedSegment_0
{
     origin_8 : vec3<f32>,
     tmin_2 : f32,
     direction_7 : vec3<f32>,
     tmax_3 : f32,
};

struct PathDepth_0
{
     wanted_0 : bool,
     ray_3 : TracedSegment_0,
     hit_3 : bool,
     position_10 : vec3<f32>,
};

fn rng_next_1( rng_6 : ptr<function, PathRng_0>) -> f32
{
    var pair_1 : u32 = mix_bits_0((((*rng_6).seed_0) ^ ((mix_bits_0((((*rng_6).dimension_0) >> (u32(1))))))));
    var index_7 : u32 = owen_scramble_0((*rng_6).index_0, pair_1);
    var second_1 : bool = ((((*rng_6).dimension_0) & (u32(1)))) != u32(0);
    var bits_3 : u32;
    if(second_1)
    {
        bits_3 = sobol_second_0(index_7);
    }
    else
    {
        bits_3 = reverseBits(index_7);
    }
    (*rng_6).dimension_0 = (*rng_6).dimension_0 + u32(1);
    var _S119 : u32;
    if(second_1)
    {
        _S119 = u32(2);
    }
    else
    {
        _S119 = u32(1);
    }
    return f32(owen_scramble_0(bits_3, mix_bits_0((pair_1 ^ (_S119))))) / 4.294967296e+09f;
}

fn russian_roulette_survives_0( bounce_1 : u32,  throughput_1 : ptr<function, vec3<f32>>,  rng_7 : ptr<function, PathRng_0>) -> bool
{
    if(bounce_1 < u32(3))
    {
        return true;
    }
    var survival_0 : f32 = clamp(max((*throughput_1).x, max((*throughput_1).y, (*throughput_1).z)), 0.05000000074505806f, 0.94999998807907104f);
    var _S120 : f32 = rng_next_1(&((*rng_7)));
    if(_S120 > survival_0)
    {
        return false;
    }
    (*throughput_1) = (*throughput_1) / vec3<f32>(survival_0);
    return true;
}

fn trace_closest_0( ray_4 : TraceRay_0) -> TraceHit_0
{
    return trace_scene_0(ray_4, false);
}

struct TraceSurface_0
{
     position_11 : vec3<f32>,
     geometric_normal_0 : vec3<f32>,
     normal_3 : vec3<f32>,
     tangent_1 : vec4<f32>,
     uv0_3 : vec2<f32>,
     uv1_3 : vec2<f32>,
     color_1 : vec4<f32>,
     material_3 : u32,
     front_face_0 : bool,
};

fn transform_normal_0( world_to_object_1 : array<vec4<f32>, i32(3)>,  n_3 : vec3<f32>) -> vec3<f32>
{
    return world_to_object_1[i32(0)].xyz * vec3<f32>(n_3.x) + world_to_object_1[i32(1)].xyz * vec3<f32>(n_3.y) + world_to_object_1[i32(2)].xyz * vec3<f32>(n_3.z);
}

fn trace_surface_0( ray_5 : TraceRay_0,  hit_4 : TraceHit_0) -> TraceSurface_0
{
    var tri_2 : vec4<u32> = tracerTriangles_0[hit_4.triangle_0];
    var inst_2 : TraceInstance_0 = load_instance_0(hit_4.instance_0);
    var _S121 : f32 = hit_4.barycentrics_0.x;
    var _S122 : f32 = hit_4.barycentrics_0.y;
    var _S123 : f32 = 1.0f - _S121 - _S122;
    var _S124 : u32 = tri_2.x;
    var p0_1 : vec3<f32> = trace_position_0(_S124);
    var _S125 : u32 = tri_2.y;
    var p1_1 : vec3<f32> = trace_position_0(_S125);
    var _S126 : u32 = tri_2.z;
    var p2_1 : vec3<f32> = trace_position_0(_S126);
    var a_7 : TraceVertex_0 = load_vertex_0(_S124);
    var b_7 : TraceVertex_0 = load_vertex_0(_S125);
    var c_6 : TraceVertex_0 = load_vertex_0(_S126);
    var s_10 : TraceSurface_0;
    s_10.position_11 = ray_5.origin_0 + ray_5.direction_1 * vec3<f32>(hit_4.t_2);
    s_10.geometric_normal_0 = normalize(transform_normal_0(inst_2.world_to_object_0, cross(p1_1 - p0_1, p2_1 - p0_1)));
    var n_4 : vec3<f32> = transform_normal_0(inst_2.world_to_object_0, a_7.normal_1 * vec3<f32>(_S123) + b_7.normal_1 * vec3<f32>(_S121) + c_6.normal_1 * vec3<f32>(_S122));
    var _S127 : vec3<f32>;
    if((dot(n_4, n_4)) > 1.00000000317107685e-30f)
    {
        _S127 = normalize(n_4);
    }
    else
    {
        _S127 = s_10.geometric_normal_0;
    }
    s_10.normal_3 = _S127;
    var _S128 : vec4<f32> = vec4<f32>(_S123);
    var _S129 : vec4<f32> = vec4<f32>(_S121);
    var _S130 : vec4<f32> = vec4<f32>(_S122);
    var t_4 : vec4<f32> = a_7.tangent_0 * _S128 + b_7.tangent_0 * _S129 + c_6.tangent_0 * _S130;
    var tw_0 : vec3<f32> = transform_vector_0(inst_2.object_to_world_0, t_4.xyz);
    var mirror_0 : f32;
    if((((inst_2.flags_1) & (u32(1)))) != u32(0))
    {
        mirror_0 = -1.0f;
    }
    else
    {
        mirror_0 = 1.0f;
    }
    if((dot(tw_0, tw_0)) > 1.00000000317107685e-30f)
    {
        _S127 = normalize(tw_0);
    }
    else
    {
        _S127 = vec3<f32>(0.0f, 0.0f, 0.0f);
    }
    var _S131 : f32;
    if((t_4.w) < 0.0f)
    {
        _S131 = -1.0f;
    }
    else
    {
        _S131 = 1.0f;
    }
    s_10.tangent_1 = vec4<f32>(_S127, _S131 * mirror_0);
    var _S132 : vec2<f32> = vec2<f32>(_S123);
    var _S133 : vec2<f32> = vec2<f32>(_S121);
    var _S134 : vec2<f32> = vec2<f32>(_S122);
    s_10.uv0_3 = a_7.uv0_0 * _S132 + b_7.uv0_0 * _S133 + c_6.uv0_0 * _S134;
    s_10.uv1_3 = a_7.uv1_0 * _S132 + b_7.uv1_0 * _S133 + c_6.uv1_0 * _S134;
    s_10.color_1 = a_7.color_0 * _S128 + b_7.color_0 * _S129 + c_6.color_0 * _S130;
    s_10.material_3 = ((tri_2.w) & (u32(16777215)));
    s_10.front_face_0 = (dot(s_10.geometric_normal_0, ray_5.direction_1)) < 0.0f;
    return s_10;
}

fn tangent_space_normal_0( texel_1 : vec3<f32>,  scale_1 : f32) -> vec3<f32>
{
    var n_5 : vec3<f32> = texel_1 * vec3<f32>(2.0f) - vec3<f32>(1.0f);
    if((texel_1.z) == 0.0f)
    {
        n_5[i32(2)] = sqrt(saturate(1.0f - dot(n_5.xy, n_5.xy)));
    }
    return vec3<f32>(n_5.xy * vec2<f32>(scale_1), n_5.z);
}

fn normalize_or_0( v_12 : vec3<f32>,  fallback_0 : vec3<f32>) -> vec3<f32>
{
    var _S135 : vec3<f32>;
    if((dot(v_12, v_12)) > 1.00000000317107685e-30f)
    {
        _S135 = normalize(v_12);
    }
    else
    {
        _S135 = fallback_0;
    }
    return _S135;
}

fn apply_normal_map_0( normal_4 : vec3<f32>,  tangent_2 : vec4<f32>,  tangent_normal_0 : vec3<f32>,  front_face_1 : bool) -> vec3<f32>
{
    var _S136 : vec3<f32> = tangent_2.xyz;
    var t_5 : vec3<f32> = normalize_or_0(_S136 - normal_4 * vec3<f32>(dot(normal_4, _S136)), vec3<f32>(0.0f));
    var mapped_0 : vec3<f32> = normalize_or_0((((mat3x3<f32>(t_5, cross(normal_4, t_5) * vec3<f32>(tangent_2.w), normal_4)) * (tangent_normal_0))), normal_4);
    var _S137 : vec3<f32>;
    if(front_face_1)
    {
        _S137 = mapped_0;
    }
    else
    {
        _S137 = (vec3<f32>(0) - mapped_0);
    }
    return _S137;
}

fn material_metallic_0( factor_0 : f32,  sampled_0 : f32) -> f32
{
    return clamp(factor_0 * sampled_0, 0.0f, 1.0f);
}

fn material_roughness_0( factor_1 : f32,  sampled_1 : f32) -> f32
{
    return clamp(factor_1 * sampled_1, 0.04500000178813934f, 1.0f);
}

fn material_occlusion_0( strength_0 : f32,  sampled_2 : f32) -> f32
{
    return mix(1.0f, sampled_2, strength_0);
}

fn shade_hit_0( ray_6 : TraceRay_0,  hit_5 : TraceHit_0) -> TracedSurface_0
{
    var s_11 : TraceSurface_0 = trace_surface_0(ray_6, hit_5);
    var m_7 : TraceMaterial_0 = load_material_0(s_11.material_3);
    var base_4 : vec4<f32> = sample_material_slot_0(s_11.material_3, m_7, u32(0), s_11.uv0_3, s_11.uv1_3, 0.0f);
    var mr_0 : vec4<f32> = sample_material_slot_0(s_11.material_3, m_7, u32(1), s_11.uv0_3, s_11.uv1_3, 0.0f);
    var normal_5 : vec4<f32> = sample_material_slot_0(s_11.material_3, m_7, u32(2), s_11.uv0_3, s_11.uv1_3, 0.0f);
    var emission_0 : vec4<f32> = sample_material_slot_0(s_11.material_3, m_7, u32(3), s_11.uv0_3, s_11.uv1_3, 0.0f);
    var occlusion_2 : vec4<f32> = sample_material_slot_0(s_11.material_3, m_7, u32(4), s_11.uv0_3, s_11.uv1_3, 0.0f);
    var o_11 : TracedSurface_0;
    o_11.position_0 = s_11.position_11;
    var _S138 : vec3<f32>;
    if(s_11.front_face_0)
    {
        _S138 = s_11.geometric_normal_0;
    }
    else
    {
        _S138 = (vec3<f32>(0) - s_11.geometric_normal_0);
    }
    o_11.face_normal_0 = _S138;
    o_11.normal_0 = apply_normal_map_0(s_11.normal_3, s_11.tangent_1, tangent_space_normal_0(normal_5.xyz, m_7.normal_scale_0), s_11.front_face_0);
    o_11.albedo_0 = m_7.base_color_0.xyz * base_4.xyz * s_11.color_1.xyz;
    o_11.emissive_0 = m_7.emissive_1 * emission_0.xyz;
    o_11.metallic_0 = material_metallic_0(m_7.metallic_4, mr_0.z);
    o_11.roughness_0 = material_roughness_0(m_7.roughness_6, mr_0.y);
    o_11.occlusion_0 = material_occlusion_0(m_7.occlusion_strength_0, occlusion_2.x);
    o_11.unlit_0 = (((m_7.flags_2) & (u32(8)))) != u32(0);
    return o_11;
}

fn ggx_energy_coordinates_0( n_dot_v_2 : f32,  roughness_9 : f32) -> vec2<f32>
{
    var low_0 : vec2<f32> = vec2<f32>(pow(0.00009999999747379f, 0.3333333432674408f), sqrt(0.04500000178813934f));
    return (vec2<f32>(pow(clamp(n_dot_v_2, 0.00009999999747379f, 1.0f), 0.3333333432674408f), sqrt(clamp(roughness_9, 0.04500000178813934f, 1.0f))) - low_0) / (vec2<f32>(1.0f) - low_0);
}

fn ggx_energy_weights_0( f_1 : f32) -> vec4<f32>
{
    var g_1 : f32 = 1.0f - f_1;
    return vec4<f32>(g_1 * g_1 * g_1, 4.0f - 6.0f * f_1 * f_1 + 3.0f * f_1 * f_1 * f_1, 4.0f - 6.0f * g_1 * g_1 + 3.0f * g_1 * g_1 * g_1, f_1 * f_1 * f_1) / vec4<f32>(6.0f);
}

var<private> GGX_ENERGY_COEFFICIENTS_0 : array<vec2<f32>, i32(196)> = array<vec2<f32>, i32(196)>( vec2<f32>(0.03755360096693039f, 3.05165600776672363f), vec2<f32>(0.03963959962129593f, 0.65487277507781982f), vec2<f32>(0.07296779751777649f, 0.51261270046234131f), vec2<f32>(0.17118540406227112f, 0.62788808345794678f), vec2<f32>(0.30981320142745972f, 0.50604218244552612f), vec2<f32>(0.44191190600395203f, 0.40881091356277466f), vec2<f32>(0.55946820974349976f, 0.28783369064331055f), vec2<f32>(0.65159928798675537f, 0.20042069256305695f), vec2<f32>(0.70950692892074585f, 0.12844389677047729f), vec2<f32>(0.73192507028579712f, 0.08202389627695084f), vec2<f32>(0.7161983847618103f, 0.05005419999361038f), vec2<f32>(0.66943138837814331f, 0.03112700022757053f), vec2<f32>(0.59648841619491577f, 0.01862730085849762f), vec2<f32>(0.50741302967071533f, 0.01281030010432005f), vec2<f32>(-0.00930839963257313f, -0.05096510052680969f), vec2<f32>(0.03267690166831017f, 0.88316977024078369f), vec2<f32>(0.11045809835195541f, 0.81648111343383789f), vec2<f32>(0.20676289498806f, 0.65160852670669556f), vec2<f32>(0.32054820656776428f, 0.53221142292022705f), vec2<f32>(0.4455254077911377f, 0.40326109528541565f), vec2<f32>(0.56171208620071411f, 0.2928445041179657f), vec2<f32>(0.65319478511810303f, 0.19869279861450195f), vec2<f32>(0.71095079183578491f, 0.12985430657863617f), vec2<f32>(0.7316511869430542f, 0.08150120079517365f), vec2<f32>(0.71713531017303467f, 0.05052080005407333f), vec2<f32>(0.66998302936553955f, 0.03087439946830273f), vec2<f32>(0.59695768356323242f, 0.01905369944870472f), vec2<f32>(0.50688481330871582f, 0.01136360038071871f), vec2<f32>(0.010585299693048f, 0.99188041687011719f), vec2<f32>(0.00207319995388389f, 0.40556570887565613f), vec2<f32>(0.05862849950790405f, 0.55259382724761963f), vec2<f32>(0.16572730243206024f, 0.58792608976364136f), vec2<f32>(0.29784908890724182f, 0.50322818756103516f), vec2<f32>(0.4318917989730835f, 0.39728268980979919f), vec2<f32>(0.55288940668106079f, 0.2878929078578949f), vec2<f32>(0.64753270149230957f, 0.19779230654239655f), vec2<f32>(0.70724570751190186f, 0.12865540385246277f), vec2<f32>(0.72979277372360229f, 0.08128180354833603f), vec2<f32>(0.71553927659988403f, 0.05013220012187958f), vec2<f32>(0.66890257596969604f, 0.03081009909510612f), vec2<f32>(0.59605568647384644f, 0.01881019957363605f), vec2<f32>(0.50637918710708618f, 0.01177479978650808f), vec2<f32>(0.04574630036950111f, 1.02595400810241699f), vec2<f32>(0.03743439912796021f, 0.88119810819625854f), vec2<f32>(0.04426249861717224f, 0.52496278285980225f), vec2<f32>(0.11310549825429916f, 0.46600010991096497f), vec2<f32>(0.23485749959945679f, 0.4375700056552887f), vec2<f32>(0.37963598966598511f, 0.36149460077285767f), vec2<f32>(0.51556599140167236f, 0.27323558926582336f), vec2<f32>(0.622580885887146f, 0.18986819684505463f), vec2<f32>(0.69136160612106323f, 0.12518900632858276f), vec2<f32>(0.71929609775543213f, 0.07907170057296753f), vec2<f32>(0.70917361974716187f, 0.04900079965591431f), vec2<f32>(0.66434282064437866f, 0.02995469979941845f), vec2<f32>(0.59224581718444824f, 0.01837039925158024f), vec2<f32>(0.5022997260093689f, 0.0110470000654459f), vec2<f32>(0.1206125020980835f, 0.77379542589187622f), vec2<f32>(0.12222660332918167f, 0.83616697788238525f), vec2<f32>(0.11106769740581512f, 0.74211102724075317f), vec2<f32>(0.12635010480880737f, 0.50614690780639648f), vec2<f32>(0.20402370393276215f, 0.39524701237678528f), vec2<f32>(0.32609659433364868f, 0.32315808534622192f), vec2<f32>(0.46191799640655518f, 0.24740250408649445f), vec2<f32>(0.57957160472869873f, 0.17592360079288483f), vec2<f32>(0.66025441884994507f, 0.11711639910936356f), vec2<f32>(0.69881141185760498f, 0.07462230324745178f), vec2<f32>(0.69453942775726318f, 0.04620540142059326f), vec2<f32>(0.65352827310562134f, 0.02824320085346699f), vec2<f32>(0.582955002784729f, 0.01713629998266697f), vec2<f32>(0.49382159113883972f, 0.01042309962213039f), vec2<f32>(0.26457729935646057f, 0.79617220163345337f), vec2<f32>(0.25447279214859009f, 0.71848297119140625f), vec2<f32>(0.24372699856758118f, 0.67536389827728271f), vec2<f32>(0.22911170125007629f, 0.58072292804718018f), vec2<f32>(0.24631629884243011f, 0.4128555953502655f), vec2<f32>(0.32152768969535828f, 0.3022313117980957f), vec2<f32>(0.42885839939117432f, 0.22238540649414062f), vec2<f32>(0.53810352087020874f, 0.157231405377388f), vec2<f32>(0.6227080225944519f, 0.10510919988155365f), vec2<f32>(0.66763401031494141f, 0.0672312006354332f), vec2<f32>(0.67200499773025513f, 0.04161379858851433f), vec2<f32>(0.63588422536849976f, 0.02530450001358986f), vec2<f32>(0.56762188673019409f, 0.01518450025469065f), vec2<f32>(0.47794249653816223f, 0.00909390021115541f), vec2<f32>(0.43767940998077393f, 0.52778768539428711f), vec2<f32>(0.43497830629348755f, 0.55565857887268066f), vec2<f32>(0.42141589522361755f, 0.53836488723754883f), vec2<f32>(0.4008432924747467f, 0.49193951487541199f), vec2<f32>(0.37870550155639648f, 0.40763860940933228f), vec2<f32>(0.38813981413841248f, 0.28910300135612488f), vec2<f32>(0.44539439678192139f, 0.20043960213661194f), vec2<f32>(0.52257758378982544f, 0.13623130321502686f), vec2<f32>(0.59163397550582886f, 0.08995489776134491f), vec2<f32>(0.63798898458480835f, 0.05706769973039627f), vec2<f32>(0.64467430114746094f, 0.03520869836211205f), vec2<f32>(0.61179417371749878f, 0.021161999553442f), vec2<f32>(0.5443912148475647f, 0.01255400013178587f), vec2<f32>(0.45556539297103882f, 0.00719430018216372f), vec2<f32>(0.63681560754776001f, 0.37943580746650696f), vec2<f32>(0.63195270299911499f, 0.36018449068069458f), vec2<f32>(0.62122827768325806f, 0.35363009572029114f), vec2<f32>(0.59902858734130859f, 0.34027791023254395f), vec2<f32>(0.56643378734588623f, 0.30496558547019958f), vec2<f32>(0.5314096212387085f, 0.24438419938087463f), vec2<f32>(0.52357661724090576f, 0.16980840265750885f), vec2<f32>(0.5474010705947876f, 0.11221110075712204f), vec2<f32>(0.58856910467147827f, 0.07183969765901566f), vec2<f32>(0.61636549234390259f, 0.04495130106806755f), vec2<f32>(0.61752068996429443f, 0.02730320021510124f), vec2<f32>(0.58241552114486694f, 0.01623369939625263f), vec2<f32>(0.51425069570541382f, 0.00938300043344498f), vec2<f32>(0.42317068576812744f, 0.00540499994531274f), vec2<f32>(0.81267541646957397f, 0.17737489938735962f), vec2<f32>(0.81089460849761963f, 0.18592619895935059f), vec2<f32>(0.80203372240066528f, 0.18450069427490234f), vec2<f32>(0.78451091051101685f, 0.17923450469970703f), vec2<f32>(0.75236481428146362f, 0.17097190022468567f), vec2<f32>(0.70702672004699707f, 0.15113990008831024f), vec2<f32>(0.65327489376068115f, 0.11831910163164139f), vec2<f32>(0.62291878461837769f, 0.08054299652576447f), vec2<f32>(0.61463671922683716f, 0.05135539919137955f), vec2<f32>(0.61291992664337158f, 0.03151309862732887f), vec2<f32>(0.59584552049636841f, 0.01889899931848049f), vec2<f32>(0.5510483980178833f, 0.01100130006670952f), vec2<f32>(0.4772191047668457f, 0.00626480020582676f), vec2<f32>(0.38401719927787781f, 0.0033825000282377f), vec2<f32>(0.93769299983978271f, 0.06798700243234634f), vec2<f32>(0.93442130088806152f, 0.06284449994564056f), vec2<f32>(0.92932981252670288f, 0.06249019876122475f), vec2<f32>(0.91649138927459717f, 0.06285469979047775f), vec2<f32>(0.89388298988342285f, 0.06178810074925423f), vec2<f32>(0.85349130630493164f, 0.06024239957332611f), vec2<f32>(0.79553717374801636f, 0.05434289947152138f), vec2<f32>(0.72840338945388794f, 0.04295980185270309f), vec2<f32>(0.67323261499404907f, 0.02926450036466122f), vec2<f32>(0.63030177354812622f, 0.01836870051920414f), vec2<f32>(0.58399122953414917f, 0.01094940025359392f), vec2<f32>(0.5202292799949646f, 0.00631939992308617f), vec2<f32>(0.43539279699325562f, 0.0035077000502497f), vec2<f32>(0.33793559670448303f, 0.00192960002459586f), vec2<f32>(0.99163192510604858f, 0.00484689977020025f), vec2<f32>(0.99116522073745728f, 0.00796679966151714f), vec2<f32>(0.98792862892150879f, 0.00806930009275675f), vec2<f32>(0.98114508390426636f, 0.0078320000320673f), vec2<f32>(0.96755552291870117f, 0.00866509974002838f), vec2<f32>(0.94221091270446777f, 0.00961260031908751f), vec2<f32>(0.89904522895812988f, 0.0111905001103878f), vec2<f32>(0.83300900459289551f, 0.01175749953836203f), vec2<f32>(0.75132989883422852f, 0.01031319983303547f), vec2<f32>(0.66817468404769897f, 0.00739389983937144f), vec2<f32>(0.58449500799179077f, 0.00469669979065657f), vec2<f32>(0.49239379167556763f, 0.00274799996986985f), vec2<f32>(0.39069679379463196f, 0.00153979996684939f), vec2<f32>(0.28739228844642639f, 0.00080069998512045f), vec2<f32>(1.00030839443206787f, 0.00132489996030927f), vec2<f32>(1.00059950351715088f, -0.00104150001425296f), vec2<f32>(0.99918842315673828f, -0.00109509995672852f), vec2<f32>(0.99662727117538452f, -0.00078689999645576f), vec2<f32>(0.99067902565002441f, -0.00099460000637919f), vec2<f32>(0.9789891242980957f, -0.00078649999340996f), vec2<f32>(0.95506691932678223f, -0.00063089997274801f), vec2<f32>(0.90853261947631836f, -0.00004849999822909f), vec2<f32>(0.83005660772323608f, 0.00064739998197183f), vec2<f32>(0.72199207544326782f, 0.00106369995046407f), vec2<f32>(0.59814202785491943f, 0.00094429997261614f), vec2<f32>(0.46943360567092896f, 0.0006571999983862f), vec2<f32>(0.34491020441055298f, 0.00038939999649301f), vec2<f32>(0.23603999614715576f, 0.00023839999630582f), vec2<f32>(0.99982082843780518f, -0.00226259999908507f), vec2<f32>(0.99921691417694092f, 0.00083259999519214f), vec2<f32>(0.99951702356338501f, 0.00091000000247732f), vec2<f32>(0.99938511848449707f, 0.00050560000818223f), vec2<f32>(0.9986388087272644f, 0.00080109998816624f), vec2<f32>(0.99591022729873657f, 0.00060789997223765f), vec2<f32>(0.98590642213821411f, 0.00062870001420379f), vec2<f32>(0.95896798372268677f, 0.00030819998937659f), vec2<f32>(0.89731162786483765f, -0.00005109999983688f), vec2<f32>(0.78470510244369507f, -0.00027940000290982f), vec2<f32>(0.62571001052856445f, -0.00019700000120793f), vec2<f32>(0.45251798629760742f, -0.00010209999891231f), vec2<f32>(0.29973480105400085f, -0.00003329999890411f), vec2<f32>(0.18639770150184631f, -0.000034600001527f), vec2<f32>(1.00496220588684082f, 0.00913080014288425f), vec2<f32>(1.00138688087463379f, -0.00241709989495575f), vec2<f32>(1.0036776065826416f, -0.0027135000564158f), vec2<f32>(1.00481629371643066f, -0.00120069994591177f), vec2<f32>(1.008644700050354f, -0.00232520001009107f), vec2<f32>(1.01138985157012939f, -0.00167589995544404f), vec2<f32>(1.01234376430511475f, -0.00196720007807016f), vec2<f32>(0.99929207563400269f, -0.00119440001435578f), vec2<f32>(0.95524948835372925f, -0.00035449999268167f), vec2<f32>(0.85058838129043579f, 0.00027970000519417f), vec2<f32>(0.6671786904335022f, 0.00011629999789875f), vec2<f32>(0.44304949045181274f, 0.00001530000008643f), vec2<f32>(0.25579911470413208f, -0.00005640000017593f), vec2<f32>(0.14276920258998871f, 0.00004659999831347f) );
fn ggx_energy_fit_0( t_6 : vec2<f32>) -> vec2<f32>
{
    var x_9 : vec2<f32> = t_6 * vec2<f32>(11.0f) + vec2<f32>(1.0f);
    var cell_0 : vec2<f32> = clamp(floor(x_9), vec2<f32>(1.0f), vec2<f32>(11.0f));
    var _S139 : f32 = cell_0.x;
    var _S140 : vec4<f32> = ggx_energy_weights_0(x_9.x - _S139);
    var _S141 : f32 = cell_0.y;
    var _S142 : vec4<f32> = ggx_energy_weights_0(x_9.y - _S141);
    var _S143 : i32 = i32(_S139 - 1.0f) * i32(14) + i32(_S141 - 1.0f);
    var _S144 : vec2<f32> = vec2<f32>(0.0f);
    var i_2 : i32 = i32(0);
    var e_1 : vec2<f32> = _S144;
    for(;;)
    {
        if(i_2 < i32(4))
        {
        }
        else
        {
            break;
        }
        var j_0 : i32 = i32(0);
        var row_0 : vec2<f32> = _S144;
        for(;;)
        {
            if(j_0 < i32(4))
            {
            }
            else
            {
                break;
            }
            var row_1 : vec2<f32> = row_0 + GGX_ENERGY_COEFFICIENTS_0[_S143 + i_2 * i32(14) + j_0] * vec2<f32>(_S142[j_0]);
            j_0 = j_0 + i32(1);
            row_0 = row_1;
        }
        var e_2 : vec2<f32> = e_1 + row_0 * vec2<f32>(_S140[i_2]);
        i_2 = i_2 + i32(1);
        e_1 = e_2;
    }
    return e_1;
}

fn ggx_energy_0( n_dot_v_3 : f32,  roughness_10 : f32) -> vec2<f32>
{
    return ggx_energy_fit_0(ggx_energy_coordinates_0(n_dot_v_3, roughness_10));
}

struct Bounce_0
{
     direction_8 : vec3<f32>,
     weight_1 : vec3<f32>,
};

fn specular_lobe_probability_0( albedo_6 : vec3<f32>,  metallic_6 : f32,  f0_6 : vec3<f32>,  n_dot_v_4 : f32) -> f32
{
    const LUMA_0 : vec3<f32> = vec3<f32>(0.2125999927520752f, 0.71520000696182251f, 0.07220000028610229f);
    var fresnel_0 : vec3<f32> = fresnel_schlick_0(n_dot_v_4, f0_6);
    var specular_0 : f32 = dot(fresnel_0, LUMA_0);
    return clamp(specular_0 / max(specular_0 + dot((vec3<f32>(1.0f) - fresnel_0) * vec3<f32>((1.0f - metallic_6)) * albedo_6, LUMA_0), 9.99999997475242708e-07f), 0.10000000149011612f, 1.0f);
}

fn orthonormal_basis_1( n_6 : vec3<f32>,  t_7 : ptr<function, vec3<f32>>,  b_8 : ptr<function, vec3<f32>>)
{
    var _S145 : f32 = n_6.z;
    var s_12 : f32;
    if(_S145 >= 0.0f)
    {
        s_12 = 1.0f;
    }
    else
    {
        s_12 = -1.0f;
    }
    var a_8 : f32 = -1.0f / (s_12 + _S145);
    var _S146 : f32 = n_6.x;
    var _S147 : f32 = n_6.y;
    var c_7 : f32 = _S146 * _S147 * a_8;
    (*t_7) = vec3<f32>(1.0f + s_12 * _S146 * _S146 * a_8, s_12 * c_7, - s_12 * _S146);
    (*b_8) = vec3<f32>(c_7, s_12 + _S147 * _S147 * a_8, - _S147);
    return;
}

fn sample_ggx_visible_normal_0( v_13 : vec3<f32>,  alpha_1 : f32,  u_5 : vec2<f32>) -> vec3<f32>
{
    var vh_0 : vec3<f32> = normalize(vec3<f32>(alpha_1 * v_13.x, alpha_1 * v_13.y, v_13.z));
    var _S148 : f32 = vh_0.x;
    var _S149 : f32 = vh_0.y;
    var length_squared_0 : f32 = _S148 * _S148 + _S149 * _S149;
    var t1_3 : vec3<f32>;
    if(length_squared_0 > 0.0f)
    {
        t1_3 = vec3<f32>(- _S149, _S148, 0.0f) / vec3<f32>(sqrt(length_squared_0));
    }
    else
    {
        t1_3 = vec3<f32>(1.0f, 0.0f, 0.0f);
    }
    var r_1 : f32 = sqrt(u_5.x);
    var phi_0 : f32 = 6.28318548202514648f * u_5.y;
    var p1_2 : f32 = r_1 * cos(phi_0);
    var s_13 : f32 = 0.5f * (1.0f + vh_0.z);
    var _S150 : f32 = 1.0f - p1_2 * p1_2;
    var p2_2 : f32 = (1.0f - s_13) * sqrt(max(_S150, 0.0f)) + s_13 * (r_1 * sin(phi_0));
    var nh_0 : vec3<f32> = vec3<f32>(p1_2) * t1_3 + vec3<f32>(p2_2) * cross(vh_0, t1_3) + vec3<f32>(sqrt(max(_S150 - p2_2 * p2_2, 0.0f))) * vh_0;
    return normalize(vec3<f32>(alpha_1 * nh_0.x, alpha_1 * nh_0.y, max(nh_0.z, 9.99999997475242708e-07f)));
}

fn ggx_visible_normal_pdf_0( n_dot_v_5 : f32,  n_dot_h_2 : f32,  alpha_2 : f32) -> f32
{
    var a2_1 : f32 = alpha_2 * alpha_2;
    var d_3 : f32 = n_dot_h_2 * n_dot_h_2 * (a2_1 - 1.0f) + 1.0f;
    return a2_1 / (3.14159274101257324f * d_3 * d_3) * (2.0f * n_dot_v_5 / (n_dot_v_5 + sqrt(a2_1 + (1.0f - a2_1) * n_dot_v_5 * n_dot_v_5))) / (4.0f * n_dot_v_5);
}

fn smith_k_sampled_0( roughness_11 : f32) -> f32
{
    var _S151 : f32 = max(roughness_11, 0.04500000178813934f);
    return _S151 * _S151 / 2.0f;
}

fn brdf_sampled_0( n_7 : vec3<f32>,  v_14 : vec3<f32>,  l_8 : vec3<f32>,  albedo_7 : vec3<f32>,  metallic_7 : f32,  roughness_12 : f32,  f0_7 : vec3<f32>,  energy_9 : vec2<f32>) -> vec3<f32>
{
    return brdf_smith_k_0(n_7, v_14, l_8, albedo_7, metallic_7, roughness_12, f0_7, vec3<f32>(1.0f), smith_k_sampled_0(roughness_12), energy_9);
}

fn sample_bounce_0( n_8 : vec3<f32>,  face_normal_2 : vec3<f32>,  v_15 : vec3<f32>,  albedo_8 : vec3<f32>,  metallic_8 : f32,  roughness_13 : f32,  energy_10 : vec2<f32>,  rng_8 : ptr<function, PathRng_0>) -> Bounce_0
{
    var f0_8 : vec3<f32> = surface_f0_0(albedo_8, metallic_8);
    var _S152 : f32 = max(dot(n_8, v_15), 0.00009999999747379f);
    var specular_1 : f32 = specular_lobe_probability_0(albedo_8, metallic_8, f0_8, _S152);
    var alpha_3 : f32 = roughness_13 * roughness_13;
    var t_8 : vec3<f32>;
    var b_9 : vec3<f32>;
    orthonormal_basis_1(n_8, &(t_8), &(b_9));
    var _S153 : vec2<f32> = rng_next_pair_0(&((*rng_8)));
    var u_6 : vec2<f32> = _S153;
    var glossy_0 : bool = (_S153.x) < specular_1;
    var _S154 : f32;
    if(glossy_0)
    {
        _S154 = u_6.x / specular_1;
    }
    else
    {
        _S154 = (u_6.x - specular_1) / (1.0f - specular_1);
    }
    u_6[i32(0)] = _S154;
    var direction_9 : vec3<f32>;
    if(glossy_0)
    {
        var h_2 : vec3<f32> = sample_ggx_visible_normal_0(vec3<f32>(dot(v_15, t_8), dot(v_15, b_9), dot(v_15, n_8)), alpha_3, u_6);
        direction_9 = reflect((vec3<f32>(0) - v_15), vec3<f32>(h_2.x) * t_8 + vec3<f32>(h_2.y) * b_9 + vec3<f32>(h_2.z) * n_8);
    }
    else
    {
        var theta_0 : f32 = 6.28318548202514648f * u_6.x;
        var z_0 : f32 = 2.0f * u_6.y - 1.0f;
        var r_2 : f32 = sqrt(max(1.0f - z_0 * z_0, 0.0f));
        var direction_10 : vec3<f32> = n_8 + vec3<f32>(r_2 * cos(theta_0), r_2 * sin(theta_0), z_0);
        if((dot(direction_10, direction_10)) < 9.99999993922529029e-09f)
        {
            direction_9 = n_8;
        }
        else
        {
            direction_9 = direction_10;
        }
    }
    var o_12 : Bounce_0;
    var _S155 : vec3<f32> = normalize(direction_9);
    o_12.direction_8 = _S155;
    o_12.weight_1 = vec3<f32>(0.0f);
    var n_dot_l_2 : f32 = dot(n_8, _S155);
    var _S156 : bool;
    if(n_dot_l_2 <= 0.0f)
    {
        _S156 = true;
    }
    else
    {
        _S156 = (dot(face_normal_2, o_12.direction_8)) <= 0.0f;
    }
    if(_S156)
    {
        return o_12;
    }
    o_12.weight_1 = brdf_sampled_0(n_8, v_15, o_12.direction_8, albedo_8, metallic_8, roughness_13, f0_8, energy_10) / vec3<f32>(max(specular_1 * ggx_visible_normal_pdf_0(_S152, max(dot(n_8, normalize(v_15 + o_12.direction_8)), 0.0f), alpha_3) + (1.0f - specular_1) * n_dot_l_2 / 3.14159274101257324f, 9.99999997475242708e-07f));
    return o_12;
}

fn trace_path_0( camera_0 : TracedSegment_0,  max_bounces_0 : u32,  rng_9 : ptr<function, PathRng_0>,  depth_1 : ptr<function, PathDepth_0>) -> vec3<f32>
{
    var probing_0 : bool = (*depth_1).wanted_0;
    var ray_7 : TracedSegment_0;
    var _S157 : TracedSegment_0;
    if((*depth_1).wanted_0)
    {
        _S157 = (*depth_1).ray_3;
    }
    else
    {
        _S157 = camera_0;
    }
    ray_7 = _S157;
    var throughput_2 : vec3<f32> = vec3<f32>(1.0f);
    var _S158 : vec3<f32> = vec3<f32>(0.0f);
    var probing_1 : bool = probing_0;
    var bounce_2 : u32 = u32(0);
    var radiance_6 : vec3<f32> = _S158;
    for(;;)
    {
        var _S159 : bool;
        if(probing_1)
        {
            _S159 = true;
        }
        else
        {
            _S159 = bounce_2 < max_bounces_0;
        }
        if(_S159)
        {
        }
        else
        {
            break;
        }
        var _S160 : bool;
        if(!probing_1)
        {
            var _S161 : bool = russian_roulette_survives_0(bounce_2, &(throughput_2), &((*rng_9)));
            _S160 = !_S161;
        }
        else
        {
            _S160 = false;
        }
        if(_S160)
        {
            break;
        }
        var s_14 : TracedSurface_0;
        var _S162 : TracedSegment_0 = ray_7;
        var ray_8 : TraceRay_0;
        ray_8.origin_0 = _S162.origin_8;
        ray_8.tmin_0 = _S162.tmin_2;
        ray_8.direction_1 = _S162.direction_7;
        ray_8.tmax_0 = _S162.tmax_3;
        var _S163 : TraceRay_0 = ray_8;
        var hit_6 : TraceHit_0 = trace_closest_0(ray_8);
        var found_0 : bool = (hit_6.instance_0) != u32(4294967295);
        var _S164 : TracedSurface_0;
        if(found_0)
        {
            _S164 = shade_hit_0(_S163, hit_6);
        }
        else
        {
            _S164 = TracedSurface_x24init_0(_S158, _S158, _S158, _S158, _S158, 0.0f, 0.0f, 0.0f, false);
        }
        s_14 = _S164;
        if(probing_1)
        {
            (*depth_1).hit_3 = found_0;
            (*depth_1).position_10 = s_14.position_0;
            ray_7 = camera_0;
            probing_1 = false;
            continue;
        }
        if((traceFrame_0.furnace_0.w) > 0.5f)
        {
            s_14 = furnace_surface_0(s_14);
        }
        var _S165 : PathFog_0 = no_path_fog_0();
        var fog_8 : PathFog_0;
        if(bounce_2 == u32(0))
        {
            var _S166 : PathFog_0 = path_fog_0(ray_7.direction_7, found_0, s_14.position_0, &((*rng_9)));
            fog_8 = _S166;
        }
        else
        {
            fog_8 = _S165;
        }
        var radiance_7 : vec3<f32> = radiance_6 + fog_8.sky_1;
        throughput_2 = throughput_2 * vec3<f32>(fog_8.left_0);
        var _S167 : bool = !found_0;
        var ends_0 : bool;
        if(_S167)
        {
            ends_0 = true;
        }
        else
        {
            ends_0 = s_14.unlit_0;
        }
        var _S168 : vec3<f32>;
        if(s_14.unlit_0)
        {
            _S168 = s_14.albedo_0;
        }
        else
        {
            _S168 = s_14.emissive_0;
        }
        var own_0 : vec3<f32>;
        if(_S167)
        {
            own_0 = path_miss_0(ray_7.origin_8, ray_7.direction_7, bounce_2);
        }
        else
        {
            own_0 = _S168;
        }
        var v_16 : vec3<f32> = (vec3<f32>(0) - ray_7.direction_7);
        if((dot(s_14.normal_0, v_16)) < 0.00009999999747379f)
        {
            s_14.normal_0 = s_14.face_normal_0;
        }
        var energy_11 : vec2<f32> = ggx_energy_0(dot(s_14.normal_0, v_16), s_14.roughness_0);
        var _S169 : vec3<f32> = throughput_2 * own_0;
        var _S170 : vec3<f32> = next_event_0(s_14, !ends_0, v_16, energy_11, throughput_2, fog_8, &((*rng_9)));
        var radiance_8 : vec3<f32> = radiance_7 + (_S169 + _S170);
        if(ends_0)
        {
            radiance_6 = radiance_8;
            break;
        }
        var next_0 : Bounce_0 = sample_bounce_0(s_14.normal_0, s_14.face_normal_0, v_16, s_14.albedo_0, s_14.metallic_0, s_14.roughness_0, energy_11, &((*rng_9)));
        if((all(((next_0.weight_1) == _S158))))
        {
            radiance_6 = radiance_8;
            break;
        }
        throughput_2 = throughput_2 * next_0.weight_1;
        ray_7.origin_8 = s_14.position_0 + s_14.face_normal_0 * vec3<f32>(0.00009999999747379f);
        ray_7.tmin_2 = 0.00100000004749745f;
        ray_7.direction_7 = next_0.direction_8;
        ray_7.tmax_3 = 10000.0f;
        bounce_2 = bounce_2 + u32(1);
        radiance_6 = radiance_8;
    }
    return radiance_6;
}

fn fog_place_0( fog_9 : Fog_0,  position_12 : vec3<f32>) -> vec3<f32>
{
    var way_0 : vec3<f32> = position_12 - fog_9.eye_1;
    var depth_2 : f32 = dot(way_0, fog_9.axis_1);
    var aside_0 : vec3<f32> = way_0 / vec3<f32>(depth_2) - fog_9.corner_1;
    return vec3<f32>(dot(aside_0, fog_9.across_1.xyz) * fog_9.across_1.w, dot(aside_0, fog_9.down_1.xyz) * fog_9.down_1.w, log(1.0f + (exp(3.0f) - 1.0f) * saturate(depth_2 / max(fog_9.reach_0, 9.99999997475242708e-07f))) / 3.0f * 0.9921875f);
}

fn TracerFogVolume_sunlit_0( place_1 : vec3<f32>) -> f32
{
    return (textureSampleLevel((tracerFogVolume_0), (tracerIblSampler_0), (place_1), (0.0f))).x;
}

fn fogged_0( fog_10 : Fog_0,  color_2 : vec3<f32>,  position_13 : vec3<f32>) -> vec3<f32>
{
    if((fog_10.density_0) <= 0.0f)
    {
        return color_2;
    }
    var way_1 : vec3<f32> = position_13 - fog_10.eye_1;
    var distance_5 : f32 = length(way_1);
    var dir_13 : vec3<f32> = way_1 / vec3<f32>(distance_5);
    var _S171 : f32 = dir_13.y;
    var left_1 : f32 = exp(- fog_optical_depth_0(fog_10, _S171, distance_5));
    var sunlit_0 : f32;
    var left_within_0 : f32;
    if((fog_10.reach_0) > 0.0f)
    {
        var _S172 : f32 = exp(- fog_optical_depth_0(fog_10, _S171, distance_5 * min(fog_10.reach_0 / dot(way_1, fog_10.axis_1), 1.0f)));
        sunlit_0 = TracerFogVolume_sunlit_0(fog_place_0(fog_10, position_13));
        left_within_0 = _S172;
    }
    else
    {
        sunlit_0 = 1.0f;
        left_within_0 = 1.0f;
    }
    return hdr_safe_0(color_2 * vec3<f32>(left_1) + fog_10.sky_3 * vec3<f32>((1.0f - left_1)) + fog_glow_0(fog_10, dir_13) * vec3<f32>((sunlit_0 * (1.0f - left_within_0) + left_within_0 - left_1)));
}

fn TracerAmbientMaps_energy_0( nDotV_0 : f32,  roughness_14 : f32) -> vec2<f32>
{
    return (textureSampleLevel((tracerBrdfLut_0), (tracerIblSampler_0), (vec2<f32>(nDotV_0, roughness_14)), (0.0f))).xy;
}

fn TracerAmbientMaps_irradiance_0( n_9 : vec3<f32>) -> vec3<f32>
{
    return (textureSampleLevel((tracerIrradiance_0), (tracerIblSampler_0), (n_9), (0.0f))).xyz;
}

fn TracerAmbientMaps_reflection_0( r_3 : vec3<f32>,  roughness_15 : f32) -> vec3<f32>
{
    return (textureSampleLevel((tracerPrefiltered_0), (tracerIblSampler_0), (r_3), (roughness_15 * f32(traceFrame_0.lights_0.z)))).xyz;
}

fn ambient_split_sum_0( irradiance_0 : vec3<f32>,  reflection_0 : vec3<f32>,  albedo_9 : vec3<f32>,  metallic_9 : f32,  f0_9 : vec3<f32>,  energy_12 : vec2<f32>) -> vec3<f32>
{
    var specularAlbedo_0 : vec3<f32> = specular_albedo_0(energy_12, f0_9);
    return saturate(vec3<f32>(1.0f) - specularAlbedo_0) * vec3<f32>((1.0f - metallic_9)) * albedo_9 * irradiance_0 + reflection_0 * specularAlbedo_0;
}

fn hemisphere_irradiance_0( n_10 : vec3<f32>) -> vec3<f32>
{
    var _S173 : f32 = n_10.y;
    return mix(vec3<f32>(0.18000000715255737f, 0.15999999642372131f, 0.15000000596046448f) * vec3<f32>(0.69999998807907104f), mix(vec3<f32>(0.55000001192092896f, 0.62000000476837158f, 0.72000002861022949f), vec3<f32>(0.09000000357627869f, 0.15999999642372131f, 0.34999999403953552f), vec3<f32>(pow(clamp(_S173, 0.0f, 1.0f), 0.69999998807907104f))), vec3<f32>(clamp(_S173 * 0.5f + 0.5f, 0.0f, 1.0f)));
}

fn analytic_ambient_0( n_11 : vec3<f32>,  v_17 : vec3<f32>,  albedo_10 : vec3<f32>,  metallic_10 : f32,  roughness_16 : f32,  f0_10 : vec3<f32>,  energy_13 : vec2<f32>) -> vec3<f32>
{
    var irradiance_1 : vec3<f32> = hemisphere_irradiance_0(n_11);
    return ambient_split_sum_0(irradiance_1, mix(sky_gradient_0(reflect((vec3<f32>(0) - v_17), n_11)), irradiance_1, vec3<f32>((roughness_16 * roughness_16))), albedo_10, metallic_10, f0_10, energy_13);
}

fn sky_ambient_0( baked_1 : bool,  sky_yaw_0 : f32,  ground_0 : vec3<f32>,  n_12 : vec3<f32>,  v_18 : vec3<f32>,  albedo_11 : vec3<f32>,  metallic_11 : f32,  roughness_17 : f32,  f0_11 : vec3<f32>,  surfaceEnergy_0 : vec2<f32>) -> vec3<f32>
{
    if(baked_1)
    {
        var r_4 : vec3<f32> = reflect((vec3<f32>(0) - v_18), n_12);
        return ambient_split_sum_0(TracerAmbientMaps_irradiance_0(turn_about_up_0(n_12, sky_yaw_0)) + ground_0 * vec3<f32>(share_below_horizon_0(n_12.y, 1.0f)), TracerAmbientMaps_reflection_0(turn_about_up_0(r_4, sky_yaw_0), roughness_17) + ground_0 * vec3<f32>(share_below_horizon_0(r_4.y, roughness_17)), albedo_11, metallic_11, f0_11, TracerAmbientMaps_energy_0(max(dot(n_12, v_18), 0.0f), roughness_17));
    }
    return analytic_ambient_0(n_12, v_18, albedo_11, metallic_11, roughness_17, f0_11, surfaceEnergy_0);
}

fn tile_pixel_0( thread_0 : vec2<u32>,  pixel_0 : ptr<function, vec2<u32>>) -> bool
{
    (*pixel_0) = traceTile_0.rect_0.xy + thread_0;
    var _S174 : bool;
    if((thread_0.x) < (traceTile_0.rect_0.z))
    {
        _S174 = (thread_0.y) < (traceTile_0.rect_0.w);
    }
    else
    {
        _S174 = false;
    }
    return _S174;
}

fn fullscreen_uv_to_ndc_0( uv_3 : vec2<f32>) -> vec2<f32>
{
    return vec2<f32>(uv_3.x * 2.0f - 1.0f, 1.0f - uv_3.y * 2.0f);
}

struct CameraRay_0
{
     origin_9 : vec3<f32>,
     direction_11 : vec3<f32>,
     length_0 : f32,
};

fn camera_ray_0( clip_to_world_0 : mat4x4<f32>,  ndc_0 : vec2<f32>) -> CameraRay_0
{
    var near_0 : vec4<f32> = (((vec4<f32>(ndc_0, 1.0f, 1.0f)) * (clip_to_world_0)));
    var far_0 : vec4<f32> = (((vec4<f32>(ndc_0, 0.0f, 1.0f)) * (clip_to_world_0)));
    var ray_9 : CameraRay_0;
    var _S175 : vec3<f32> = near_0.xyz / vec3<f32>(near_0.w);
    ray_9.origin_9 = _S175;
    var span_0 : vec3<f32> = far_0.xyz / vec3<f32>(far_0.w) - _S175;
    ray_9.direction_11 = normalize(span_0);
    ray_9.length_0 = length(span_0);
    return ray_9;
}

fn camera_ray_through_pixel_0( clip_to_world_1 : mat4x4<f32>,  pixel_1 : vec2<f32>,  size_1 : vec2<f32>) -> CameraRay_0
{
    return camera_ray_0(clip_to_world_1, fullscreen_uv_to_ndc_0(pixel_1 / size_1));
}

fn pixel_ray_0( pixel_2 : vec2<f32>) -> TraceRay_0
{
    var camera_1 : CameraRay_0 = camera_ray_through_pixel_0(mat4x4<f32>(traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(3)]), pixel_2, vec2<f32>(traceFrame_0.size_0.xy));
    var ray_10 : TraceRay_0;
    ray_10.origin_0 = camera_1.origin_9;
    ray_10.tmin_0 = 0.0f;
    ray_10.direction_1 = camera_1.direction_11;
    ray_10.tmax_0 = camera_1.length_0;
    return ray_10;
}

fn bayer_rank_0( pixel_3 : vec2<u32>) -> u32
{
    var y_1 : u32 = ((pixel_3.y) & (u32(7)));
    var v_19 : u32 = ((((pixel_3.x) & (u32(7)))) ^ (y_1));
    return (((((((((((((v_19 & (u32(1)))) << (u32(5)))) | (((((y_1 & (u32(1)))) << (u32(4))))))) | (((((v_19 & (u32(2)))) << (u32(2))))))) | (((((y_1 & (u32(2)))) << (u32(1))))))) | (((((v_19 & (u32(4)))) >> (u32(1))))))) | (((((y_1 & (u32(4)))) >> (u32(2))))));
}

fn sun_ray_count_0( tan_radius_3 : f32) -> u32
{
    var _S176 : u32;
    if(tan_radius_3 > 0.0f)
    {
        _S176 = u32(16);
    }
    else
    {
        _S176 = u32(1);
    }
    return _S176;
}

fn sun_ray_point_0( index_8 : u32,  turn_0 : f32) -> vec2<f32>
{
    if(index_8 < u32(4))
    {
        return unit_disk_point_0(vec2<f32>(0.875f, (f32(index_8) + turn_0) / 4.0f));
    }
    var inner_0 : f32 = f32(index_8 - u32(4));
    return unit_disk_point_0(vec2<f32>((inner_0 + 0.5f) / 16.0f, fract(inner_0 * 0.6180340051651001f + turn_0)));
}

fn sun_rays_agree_0( traced_0 : u32,  lit_2 : u32) -> bool
{
    var _S177 : bool;
    if(traced_0 == u32(5))
    {
        if(lit_2 == u32(0))
        {
            _S177 = true;
        }
        else
        {
            _S177 = lit_2 == traced_0;
        }
    }
    else
    {
        _S177 = false;
    }
    return _S177;
}

fn direct_light_0( s_15 : TracedSurface_0,  v_20 : vec3<f32>,  energy_14 : vec2<f32>,  turn_1 : f32) -> vec3<f32>
{
    var _S178 : f32 = traceFrame_0.sky_turn_0.y;
    var _S179 : LightSample_0 = sun_light_sample_0(s_15, v_20, energy_14, traceFrame_0.light_dir_0.xyz);
    var _S180 : vec3<f32> = vec3<f32>(0.0f);
    var _S181 : u32;
    if((any(((_S179.radiance_0) > _S180))))
    {
        _S181 = sun_ray_count_0(_S178);
    }
    else
    {
        _S181 = u32(0);
    }
    var _S182 : vec3<f32> = vec3<f32>(0.0f);
    var i_3 : u32 = u32(0);
    var lit_3 : vec3<f32> = _S182;
    var traced_1 : u32 = u32(0);
    var sunlit_1 : u32 = u32(0);
    for(;;)
    {
        if(i_3 < (_S181 + traceFrame_0.lights_0.x))
        {
        }
        else
        {
            break;
        }
        var light_7 : LightSample_0 = _S179;
        var _S183 : bool = i_3 >= _S181;
        if(_S183)
        {
            var _S184 : u32 = (i_3 - _S181) * u32(4);
            light_7 = punctual_sample_0(s_15, v_20, energy_14, unpack_punctual_light_0(tracerLights_0[_S184], tracerLights_0[_S184 + u32(1)], tracerLights_0[_S184 + u32(2)], tracerLights_0[_S184 + u32(3)]));
        }
        else
        {
            if(_S178 > 0.0f)
            {
                light_7.l_0 = sun_disk_direction_0(_S179.l_0, _S178, sun_ray_point_0(i_3, turn_1));
            }
        }
        var _S185 : vec3<f32> = shadowed_0(s_15, light_7);
        var i_4 : u32;
        if(_S183)
        {
            var lit_4 : vec3<f32> = lit_3 + _S185;
            i_4 = i_3;
            lit_3 = lit_4;
            i_3 = i_4 + u32(1);
            continue;
        }
        var traced_2 : u32 = traced_1 + u32(1);
        var _S186 : u32;
        if((any((_S185 > _S180))))
        {
            _S186 = u32(1);
        }
        else
        {
            _S186 = u32(0);
        }
        var sunlit_2 : u32 = sunlit_1 + _S186;
        if(sun_rays_agree_0(traced_2, sunlit_2))
        {
            i_4 = _S181 - u32(1);
        }
        else
        {
            i_4 = i_3;
        }
        traced_1 = traced_2;
        sunlit_1 = sunlit_2;
        i_3 = i_4 + u32(1);
    }
    return lit_3 + _S179.radiance_0 * vec3<f32>((f32(sunlit_1) / f32(max(traced_1, u32(1)))));
}

fn cloud_unpack_3( scene_3 : ptr<function, CloudParams_std140_0>) -> Clouds_0
{
    var cloud_9 : Clouds_0;
    cloud_9.num_march_steps_0 = i32(clamp((*scene_3).cloudParameters_0.w, 4.0f, 128.0f));
    cloud_9.num_march_steps_to_light_0 = i32(clamp((*scene_3).cloudLightMarch_0.x, 1.0f, 128.0f));
    cloud_9.scale_0 = (*scene_3).cloudMeshScale_0.w;
    cloud_9.threshold_0 = (*scene_3).cloudMeshOffset_0.w;
    cloud_9.pillowness_0 = (*scene_3).cloudParameters_0.x;
    cloud_9.cirrus_effect_0 = (*scene_3).cloudParameters_0.y;
    cloud_9.powder_effect_0 = ((*scene_3).cloudParameters_0.z) > 0.5f;
    cloud_9.radius_0 = (*scene_3).cloudMeshScale_0.xyz * vec3<f32>(10.0f);
    cloud_9.offset_0 = (*scene_3).cloudMeshOffset_0.xyz;
    cloud_9.wind_offset_0 = (*scene_3).cloudLightMarch_0.yzw;
    return cloud_9;
}

fn cloud_corner_share_0( corner_2 : vec2<f32>,  height_4 : f32) -> f32
{
    var reach_1 : vec2<f32> = sqrt(corner_2 * corner_2 + vec2<f32>((height_4 * height_4)));
    var slope_0 : vec2<f32> = corner_2 / reach_1;
    return (slope_0.x * atan(corner_2.y / reach_1.x) + slope_0.y * atan(corner_2.x / reach_1.y)) / 6.28318548202514648f;
}

fn cloud_ambient_transmittance_0( cloud_10 : Clouds_0,  toLight_5 : vec3<f32>,  position_14 : vec3<f32>,  n_13 : vec3<f32>) -> f32
{
    var _S187 : f32 = cloud_10.offset_0.y;
    var _S188 : f32 = cloud_10.radius_0.y;
    var top_0 : f32 = _S187 + _S188;
    var _S189 : f32 = position_14.y;
    if(_S189 >= top_0)
    {
        return 1.0f;
    }
    var _S190 : f32 = max(0.5f * (max(_S189, _S187 - _S188) + top_0) - _S189, 0.00999999977648258f * _S188);
    var _S191 : vec2<f32> = cloud_10.offset_0.xz;
    var _S192 : vec2<f32> = cloud_10.radius_0.xz;
    var _S193 : vec2<f32> = position_14.xz;
    var lo_3 : vec2<f32> = _S191 - _S192 - _S193;
    var hi_3 : vec2<f32> = _S191 + _S192 - _S193;
    var share_1 : f32 = cloud_corner_share_0(hi_3, _S190) - cloud_corner_share_0(vec2<f32>(lo_3.x, hi_3.y), _S190) - cloud_corner_share_0(vec2<f32>(hi_3.x, lo_3.y), _S190) + cloud_corner_share_0(lo_3, _S190);
    var _S194 : vec2<f32> = vec2<f32>(_S190);
    var _S195 : vec2<f32> = atan(lo_3 / _S194);
    var _S196 : vec2<f32> = atan(hi_3 / _S194);
    var i_5 : i32 = i32(0);
    var seen_0 : f32 = 0.0f;
    var lost_0 : f32 = 0.0f;
    for(;;)
    {
        if(i_5 < i32(9))
        {
        }
        else
        {
            break;
        }
        var across_2 : vec2<f32> = tan(mix(_S195, _S196, (vec2<f32>(f32(i_5 % i32(3)), f32(i_5 / i32(3))) + vec2<f32>(0.5f)) / vec2<f32>(3.0f)));
        var towards_0 : vec3<f32> = vec3<f32>(across_2.x, 1.0f, across_2.y);
        var stretch_1 : vec2<f32> = vec2<f32>(1.0f) + across_2 * across_2;
        var reach_2 : f32 = dot(towards_0, towards_0);
        var weight_2 : f32 = stretch_1.x * stretch_1.y / (reach_2 * reach_2);
        var seen_1 : f32 = seen_0 + weight_2;
        var lost_1 : f32 = lost_0 + weight_2 * max(dot(n_13, towards_0), 0.0f) * (1.0f - cloud_sky_transmittance_0(cloud_10, toLight_5, position_14, normalize(towards_0)));
        i_5 = i_5 + i32(1);
        seen_0 = seen_1;
        lost_0 = lost_1;
    }
    return 1.0f - saturate(share_1 * lost_0 / seen_0);
}

fn traced_ambient_0( s_16 : TracedSurface_0,  v_21 : vec3<f32>,  energy_15 : vec2<f32>) -> vec3<f32>
{
    var _S197 : vec3<f32> = sky_ambient_0((traceFrame_0.lights_0.y) != u32(0), traceFrame_0.sky_turn_0.x, traceFrame_0.sky_ground_0.xyz, s_16.normal_0, v_21, s_16.albedo_0, s_16.metallic_0, s_16.roughness_0, surface_f0_0(s_16.albedo_0, s_16.metallic_0), energy_15);
    var clouds_0 : f32;
    if((traceFrame_0.cloud_shadow_gate_0.x) >= 0.5f)
    {
        var _S198 : CloudParams_std140_0 = traceFrame_0.cloud_params_0;
        var _S199 : Clouds_0 = cloud_unpack_3(&(_S198));
        clouds_0 = cloud_ambient_transmittance_0(_S199, traceFrame_0.light_dir_0.xyz, s_16.position_0, s_16.normal_0);
    }
    else
    {
        clouds_0 = 1.0f;
    }
    return vec3<f32>((traceFrame_0.light_radiance_0.w * s_16.occlusion_0 * clouds_0)) * _S197;
}

fn ndc_depth_0( ray_11 : TraceRay_0,  hit_7 : TraceHit_0) -> f32
{
    if((hit_7.instance_0) == u32(4294967295))
    {
        return 0.0f;
    }
    var clip_0 : vec4<f32> = (((vec4<f32>(ray_11.origin_0 + ray_11.direction_1 * vec3<f32>(hit_7.t_2), 1.0f)) * (mat4x4<f32>(traceFrame_0.view_proj_0.data_0[i32(0)][i32(0)], traceFrame_0.view_proj_0.data_0[i32(1)][i32(0)], traceFrame_0.view_proj_0.data_0[i32(2)][i32(0)], traceFrame_0.view_proj_0.data_0[i32(3)][i32(0)], traceFrame_0.view_proj_0.data_0[i32(0)][i32(1)], traceFrame_0.view_proj_0.data_0[i32(1)][i32(1)], traceFrame_0.view_proj_0.data_0[i32(2)][i32(1)], traceFrame_0.view_proj_0.data_0[i32(3)][i32(1)], traceFrame_0.view_proj_0.data_0[i32(0)][i32(2)], traceFrame_0.view_proj_0.data_0[i32(1)][i32(2)], traceFrame_0.view_proj_0.data_0[i32(2)][i32(2)], traceFrame_0.view_proj_0.data_0[i32(3)][i32(2)], traceFrame_0.view_proj_0.data_0[i32(0)][i32(3)], traceFrame_0.view_proj_0.data_0[i32(1)][i32(3)], traceFrame_0.view_proj_0.data_0[i32(2)][i32(3)], traceFrame_0.view_proj_0.data_0[i32(3)][i32(3)]))));
    return saturate(clip_0.z / clip_0.w);
}

fn ray_trace_pixel_0( pixel_4 : vec2<u32>) -> vec4<f32>
{
    var ray_12 : TraceRay_0 = pixel_ray_0(vec2<f32>(pixel_4) + vec2<f32>(0.5f));
    var hit_8 : TraceHit_0 = trace_closest_0(ray_12);
    if((hit_8.instance_0) == u32(4294967295))
    {
        return vec4<f32>(0.0f, 0.0f, 0.0f, 0.0f);
    }
    var s_17 : TracedSurface_0 = shade_hit_0(ray_12, hit_8);
    var color_3 : vec3<f32>;
    if(!s_17.unlit_0)
    {
        var v_22 : vec3<f32> = (vec3<f32>(0) - ray_12.direction_1);
        var energy_16 : vec2<f32> = ggx_energy_0(dot(s_17.normal_0, v_22), s_17.roughness_0);
        color_3 = direct_light_0(s_17, v_22, energy_16, (f32(bayer_rank_0(pixel_4)) + 0.5f) / 64.0f) + traced_ambient_0(s_17, v_22, energy_16) + s_17.emissive_0;
    }
    else
    {
        color_3 = s_17.albedo_0;
    }
    return vec4<f32>(fogged_0(fog_unpack_0(), color_3, s_17.position_0), ndc_depth_0(ray_12, hit_8));
}

fn pixel_index_0( pixel_5 : vec2<u32>) -> u32
{
    return pixel_5.y * traceFrame_0.size_0.x + pixel_5.x;
}

@compute
@workgroup_size(8, 8, 1)
fn cs_ray_trace(@builtin(global_invocation_id) id_0 : vec3<u32>)
{
    var pixel_6 : vec2<u32>;
    var _S200 : bool = tile_pixel_0(id_0.xy, &(pixel_6));
    if(!_S200)
    {
        return;
    }
    var traced_3 : vec4<f32> = ray_trace_pixel_0(pixel_6);
    traceAccumulation_0[pixel_index_0(pixel_6)] = vec4<f32>(hdr_safe_0(traced_3.xyz), traced_3.w);
    return;
}

fn no_depth_0() -> PathDepth_0
{
    var d_4 : PathDepth_0;
    d_4.wanted_0 = false;
    var _S201 : vec3<f32> = vec3<f32>(0.0f);
    d_4.ray_3.origin_8 = _S201;
    d_4.ray_3.tmin_2 = 0.0f;
    d_4.ray_3.direction_7 = vec3<f32>(0.0f, 0.0f, 1.0f);
    d_4.ray_3.tmax_3 = 0.0f;
    d_4.hit_3 = false;
    d_4.position_10 = _S201;
    return d_4;
}

fn TracedSegment_x24init_0( origin_10 : vec3<f32>,  tmin_3 : f32,  direction_12 : vec3<f32>,  tmax_4 : f32) -> TracedSegment_0
{
    var _S202 : TracedSegment_0;
    _S202.origin_8 = origin_10;
    _S202.tmin_2 = tmin_3;
    _S202.direction_7 = direction_12;
    _S202.tmax_3 = tmax_4;
    return _S202;
}

fn camera_segment_0( pixel_7 : vec2<f32>) -> TracedSegment_0
{
    var ray_13 : CameraRay_0 = camera_ray_through_pixel_0(mat4x4<f32>(traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(3)]), pixel_7, vec2<f32>(traceFrame_0.size_0.xy));
    return TracedSegment_x24init_0(ray_13.origin_9, 0.0f, ray_13.direction_11, ray_13.length_0);
}

fn PathRng_x24init_0( seed_2 : u32,  index_9 : u32,  dimension_1 : u32) -> PathRng_0
{
    var _S203 : PathRng_0;
    _S203.seed_0 = seed_2;
    _S203.index_0 = index_9;
    _S203.dimension_0 = dimension_1;
    return _S203;
}

fn path_rng_seed_0( pixel_index_1 : u32,  stream_0 : u32) -> PathRng_0
{
    return PathRng_x24init_0(mix_bits_0(pixel_index_1), stream_0, u32(0));
}

fn trace_pixel_path_0( pixel_8 : vec2<u32>,  rng_10 : ptr<function, PathRng_0>,  depth_3 : ptr<function, PathDepth_0>) -> vec3<f32>
{
    var jitter_0 : vec2<f32> = rng_next_pair_0(&((*rng_10)));
    var _S204 : vec3<f32> = trace_path_0(camera_segment_0(vec2<f32>(pixel_8) + jitter_0), traceFrame_0.size_0.z, &((*rng_10)), &((*depth_3)));
    return _S204;
}

fn probe_depth_0( depth_4 : PathDepth_0) -> f32
{
    var clip_1 : vec4<f32> = (((vec4<f32>(depth_4.position_10, 1.0f)) * (mat4x4<f32>(traceFrame_0.view_proj_0.data_0[i32(0)][i32(0)], traceFrame_0.view_proj_0.data_0[i32(1)][i32(0)], traceFrame_0.view_proj_0.data_0[i32(2)][i32(0)], traceFrame_0.view_proj_0.data_0[i32(3)][i32(0)], traceFrame_0.view_proj_0.data_0[i32(0)][i32(1)], traceFrame_0.view_proj_0.data_0[i32(1)][i32(1)], traceFrame_0.view_proj_0.data_0[i32(2)][i32(1)], traceFrame_0.view_proj_0.data_0[i32(3)][i32(1)], traceFrame_0.view_proj_0.data_0[i32(0)][i32(2)], traceFrame_0.view_proj_0.data_0[i32(1)][i32(2)], traceFrame_0.view_proj_0.data_0[i32(2)][i32(2)], traceFrame_0.view_proj_0.data_0[i32(3)][i32(2)], traceFrame_0.view_proj_0.data_0[i32(0)][i32(3)], traceFrame_0.view_proj_0.data_0[i32(1)][i32(3)], traceFrame_0.view_proj_0.data_0[i32(2)][i32(3)], traceFrame_0.view_proj_0.data_0[i32(3)][i32(3)]))));
    var _S205 : f32;
    if(depth_4.hit_3)
    {
        _S205 = saturate(clip_1.z / clip_1.w);
    }
    else
    {
        _S205 = 0.0f;
    }
    return _S205;
}

@compute
@workgroup_size(8, 8, 1)
fn cs_path_trace(@builtin(global_invocation_id) id_1 : vec3<u32>)
{
    var pixel_9 : vec2<u32>;
    var _S206 : bool = tile_pixel_0(id_1.xy, &(pixel_9));
    if(!_S206)
    {
        return;
    }
    var index_10 : u32 = pixel_index_0(pixel_9);
    var probe_0 : PathDepth_0 = no_depth_0();
    probe_0.wanted_0 = (traceTile_0.samples_0.x) == u32(0);
    probe_0.ray_3 = camera_segment_0(vec2<f32>(pixel_9) + vec2<f32>(0.5f));
    var _S207 : vec3<f32> = vec3<f32>(0.0f);
    var i_6 : u32 = u32(0);
    var sum_0 : vec3<f32> = _S207;
    for(;;)
    {
        if(i_6 < (traceTile_0.samples_0.y))
        {
        }
        else
        {
            break;
        }
        var rng_11 : PathRng_0 = path_rng_seed_0(index_10, traceTile_0.samples_0.z + i_6);
        var _S208 : vec3<f32> = trace_pixel_path_0(pixel_9, &(rng_11), &(probe_0));
        var sum_1 : vec3<f32> = sum_0 + hdr_safe_0(_S208);
        probe_0.wanted_0 = false;
        i_6 = i_6 + u32(1);
        sum_0 = sum_1;
    }
    var before_0 : f32 = f32(traceTile_0.samples_0.z);
    var held_0 : vec4<f32> = traceAccumulation_0[index_10];
    var previous_0 : vec3<f32>;
    if((traceTile_0.samples_0.z) > u32(0))
    {
        previous_0 = held_0.xyz;
    }
    else
    {
        previous_0 = _S207;
    }
    var depth_5 : f32;
    if((traceTile_0.samples_0.x) == u32(0))
    {
        depth_5 = probe_depth_0(probe_0);
    }
    else
    {
        depth_5 = held_0.w;
    }
    traceAccumulation_0[index_10] = vec4<f32>((previous_0 * vec3<f32>(before_0) + sum_0) / vec3<f32>((before_0 + f32(traceTile_0.samples_0.y))), depth_5);
    return;
}

