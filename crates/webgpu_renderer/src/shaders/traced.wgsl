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
    @align(4) flags_0 : u32,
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

@binding(1) @group(2) var tracerSkybox_0 : texture_cube<f32>;

@binding(2) @group(2) var tracerIrradiance_0 : texture_cube<f32>;

@binding(3) @group(2) var tracerPrefiltered_0 : texture_cube<f32>;

@binding(4) @group(2) var tracerBrdfLut_0 : texture_2d<f32>;

@binding(5) @group(2) var tracerIblSampler_0 : sampler;

@binding(6) @group(2) var tracerCloudShadow_0 : texture_2d<f32>;

@binding(7) @group(2) var tracerSkyView_0 : texture_2d<f32>;

@binding(8) @group(2) var tracerFogVolume_0 : texture_3d<f32>;

@binding(9) @group(2) var tracerSkyVisibility_0 : texture_3d<f32>;

fn over_horizon_0( dir_0 : vec3<f32>) -> f32
{
    return atan2(dir_0.y, length(dir_0.xz)) + 0.012538833543658257f;
}

fn sky_view_place_0( dir_1 : vec3<f32>,  sun_1 : vec3<f32>) -> vec2<f32>
{
    var _S1 : vec2<f32> = dir_1.xz;
    var _S2 : vec2<f32> = sun_1.xz;
    var column_0 : f32 = min(0.5f * length(_S1 / vec2<f32>(max(length(_S1), 9.99999997475242708e-07f)) - _S2 / vec2<f32>(max(length(_S2), 9.99999997475242708e-07f))), 1.0f) * 63.0f;
    var over_0 : f32 = over_horizon_0(dir_1);
    if((over_0 < 0.0f))
    {
        return vec2<f32>(column_0, 47.0f - 47.0f * sqrt(min(- over_0 / 1.5582575798034668f, 1.0f)));
    }
    return vec2<f32>(column_0, 48.0f + 47.0f * sqrt(min(over_0 / 1.5833351612091064f, 1.0f)));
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
    if(((place_0.y) < 48.0f))
    {
        last_row_0 = i32(46);
    }
    else
    {
        last_row_0 = i32(94);
    }
    var _S4 : vec2<i32> = min(vec2<i32>(place_0), vec2<i32>(i32(62), last_row_0));
    var blend_0 : vec2<f32> = place_0 - vec2<f32>(_S4);
    var _S5 : vec3<f32> = vec3<f32>(blend_0.x);
    return mix(mix(TracerSkyViewTexels_texel_0(_S4), TracerSkyViewTexels_texel_0(_S4 + vec2<i32>(i32(1), i32(0))), _S5), mix(TracerSkyViewTexels_texel_0(_S4 + vec2<i32>(i32(0), i32(1))), TracerSkyViewTexels_texel_0(_S4 + vec2<i32>(i32(1), i32(1))), _S5), vec3<f32>(blend_0.y));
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
     dielectric_0 : vec4<f32>,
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
    var _S6 : u32 = reverseBits(x_1);
    var _S7 : u32 = (((_S6 ^ ((_S6 * u32(1025551850))))) + seed_1) * ((((seed_1 >> (u32(16)))) | (u32(1))));
    var _S8 : u32 = (_S7 ^ ((_S7 * u32(89287766))));
    return reverseBits((_S8 ^ ((_S8 * u32(1403136100)))));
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
    var _S9 : u32;
    if(second_0)
    {
        _S9 = u32(2);
    }
    else
    {
        _S9 = u32(1);
    }
    return f32(owen_scramble_0(bits_0, mix_bits_0((pair_0 ^ (_S9))))) / 4.294967296e+09f;
}

fn rng_next_pair_0( rng_1 : ptr<function, PathRng_0>) -> vec2<f32>
{
    (*rng_1).dimension_0 = (*rng_1).dimension_0 + ((((*rng_1).dimension_0) & (u32(1))));
    var x_7 : f32 = rng_next_0(&((*rng_1)));
    var _S10 : f32 = rng_next_0(&((*rng_1)));
    return vec2<f32>(x_7, _S10);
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
    if(((light_1.kind_0) > 2.5f))
    {
        o_0.l_1 = normalize(- light_1.direction_0);
        o_0.distance_1 = 3.00000000549775576e+38f;
        return o_0;
    }
    var toLight_0 : vec3<f32> = light_1.position_1 - position_2;
    var _S11 : f32 = max(length(toLight_0), 9.9999997473787516e-05f);
    o_0.distance_1 = _S11;
    o_0.l_1 = toLight_0 / vec3<f32>(_S11);
    o_0.attenuation_0 = 1.0f / (_S11 * _S11);
    if(((light_1.range_0) > 0.0f))
    {
        var k_0 : f32 = clamp(1.0f - pow(o_0.distance_1 / light_1.range_0, 4.0f), 0.0f, 1.0f);
        o_0.attenuation_0 = o_0.attenuation_0 * (k_0 * k_0);
    }
    if(((light_1.kind_0) > 1.5f))
    {
        o_0.attenuation_0 = o_0.attenuation_0 * smoothstep(light_1.cos_outer_0, light_1.cos_inner_0, dot(normalize(light_1.direction_0), - o_0.l_1));
    }
    return o_0;
}

fn surface_reflectance_0( albedo_1 : vec3<f32>,  metallic_1 : f32,  dielectric_1 : vec4<f32>) -> vec4<f32>
{
    return mix(dielectric_1, vec4<f32>(albedo_1, 1.0f), vec4<f32>(metallic_1));
}

fn hit_reflectance_0( s_0 : TracedSurface_0) -> vec4<f32>
{
    return surface_reflectance_0(s_0.albedo_0, s_0.metallic_0, s_0.dielectric_0);
}

fn smith_k_analytic_0( roughness_1 : f32) -> f32
{
    var r_0 : f32 = max(roughness_1, 0.045000001788139343f) + 1.0f;
    return r_0 * r_0 / 8.0f;
}

fn distribution_ggx_0( n_dot_h_0 : f32,  roughness_2 : f32) -> f32
{
    var _S12 : f32 = max(roughness_2, 0.045000001788139343f);
    var a_1 : f32 = _S12 * _S12;
    var a2_0 : f32 = a_1 * a_1;
    var denom_0 : f32 = n_dot_h_0 * n_dot_h_0 * (a2_0 - 1.0f) + 1.0f;
    return a2_0 / (3.1415927410125732f * max(denom_0 * denom_0, 9.99999968265522539e-21f));
}

fn geometry_smith_k_0( n_dot_v_0 : f32,  n_dot_l_0 : f32,  k_1 : f32) -> f32
{
    var _S13 : f32 = 1.0f - k_1;
    return n_dot_v_0 / max(n_dot_v_0 * _S13 + k_1, 9.99999997475242708e-07f) * (n_dot_l_0 / max(n_dot_l_0 * _S13 + k_1, 9.99999997475242708e-07f));
}

fn fresnel_schlick_0( cos_theta_0 : f32,  reflectance_0 : vec4<f32>) -> vec3<f32>
{
    var _S14 : vec3<f32> = reflectance_0.xyz;
    return _S14 + (vec3<f32>(reflectance_0.w) - _S14) * vec3<f32>(pow(clamp(1.0f - cos_theta_0, 0.0f, 1.0f), 5.0f));
}

fn ggx_single_scatter_0( n_dot_v_1 : f32,  n_dot_l_1 : f32,  n_dot_h_1 : f32,  h_dot_v_0 : f32,  roughness_3 : f32,  reflectance_1 : vec4<f32>,  k_2 : f32) -> vec3<f32>
{
    return vec3<f32>((distribution_ggx_0(n_dot_h_1, roughness_3) * geometry_smith_k_0(n_dot_v_1, n_dot_l_1, k_2))) * fresnel_schlick_0(h_dot_v_0, reflectance_1) / vec3<f32>(max(4.0f * n_dot_v_1 * n_dot_l_1, 9.99999997475242708e-07f));
}

fn multiscatter_gain_0( energy_0 : vec2<f32>,  reflectance_2 : vec4<f32>) -> vec3<f32>
{
    return vec3<f32>(1.0f) + reflectance_2.xyz * vec3<f32>((1.0f / max(energy_0.x + energy_0.y, 0.0010000000474974513f) - 1.0f));
}

fn specular_albedo_0( energy_1 : vec2<f32>,  reflectance_3 : vec4<f32>) -> vec3<f32>
{
    return multiscatter_gain_0(energy_1, reflectance_3) * (reflectance_3.xyz * vec3<f32>(energy_1.x) + vec3<f32>((reflectance_3.w * energy_1.y)));
}

fn lambert_diffuse_0( albedo_2 : vec3<f32>) -> vec3<f32>
{
    return albedo_2 / vec3<f32>(3.1415927410125732f);
}

fn brdf_smith_k_0( n_0 : vec3<f32>,  v_0 : vec3<f32>,  l_2 : vec3<f32>,  albedo_3 : vec3<f32>,  metallic_2 : f32,  roughness_4 : f32,  reflectance_4 : vec4<f32>,  radiance_2 : vec3<f32>,  k_3 : f32,  energy_2 : vec2<f32>) -> vec3<f32>
{
    var h_0 : vec3<f32> = normalize(l_2 + v_0);
    var _S15 : f32 = max(dot(n_0, l_2), 0.0f);
    return (saturate(vec3<f32>(1.0f) - specular_albedo_0(energy_2, reflectance_4)) * vec3<f32>((1.0f - metallic_2)) * lambert_diffuse_0(albedo_3) + multiscatter_gain_0(energy_2, reflectance_4) * ggx_single_scatter_0(max(dot(n_0, v_0), 9.9999997473787516e-05f), _S15, max(dot(n_0, h_0), 0.0f), max(dot(h_0, v_0), 0.0f), max(roughness_4, 0.045000001788139343f), reflectance_4, k_3)) * radiance_2 * vec3<f32>(_S15);
}

fn brdf_direct_0( n_1 : vec3<f32>,  v_1 : vec3<f32>,  l_3 : vec3<f32>,  albedo_4 : vec3<f32>,  metallic_3 : f32,  roughness_5 : f32,  reflectance_5 : vec4<f32>,  radiance_3 : vec3<f32>,  energy_3 : vec2<f32>) -> vec3<f32>
{
    return brdf_smith_k_0(n_1, v_1, l_3, albedo_4, metallic_3, roughness_5, reflectance_5, radiance_3, smith_k_analytic_0(roughness_5), energy_3);
}

fn punctual_sample_0( s_1 : TracedSurface_0,  v_2 : vec3<f32>,  energy_4 : vec2<f32>,  light_2 : PunctualLight_0) -> LightSample_0
{
    var o_1 : LightSample_0;
    o_1.radiance_0 = vec3<f32>(0.0f);
    o_1.l_0 = vec3<f32>(0.0f, 1.0f, 0.0f);
    o_1.distance_0 = 0.0f;
    var o_2 : LightSample_0 = o_1;
    var incidence_0 : PunctualIncidence_0 = punctual_incidence_0(light_2, s_1.position_0);
    o_2.l_0 = incidence_0.l_1;
    o_2.distance_0 = incidence_0.distance_1 * 0.99989998340606689f;
    var _S16 : bool;
    if(((incidence_0.attenuation_0) <= 0.0f))
    {
        _S16 = true;
    }
    else
    {
        _S16 = ((dot(s_1.normal_0, incidence_0.l_1)) <= 0.0f);
    }
    if(_S16)
    {
        return o_2;
    }
    o_2.radiance_0 = brdf_direct_0(s_1.normal_0, v_2, incidence_0.l_1, s_1.albedo_0, s_1.metallic_0, s_1.roughness_0, hit_reflectance_0(s_1), light_2.radiance_1 * vec3<f32>(incidence_0.attenuation_0), energy_4);
    return o_2;
}

fn picked_punctual_sample_0( s_2 : TracedSurface_0,  v_3 : vec3<f32>,  energy_5 : vec2<f32>,  rng_2 : ptr<function, PathRng_0>) -> LightSample_0
{
    const _S17 : vec3<f32> = vec3<f32>(0.2125999927520752f, 0.71520000696182251f, 0.072200000286102295f);
    var o_3 : LightSample_0;
    o_3.radiance_0 = vec3<f32>(0.0f);
    o_3.l_0 = vec3<f32>(0.0f, 1.0f, 0.0f);
    o_3.distance_0 = 0.0f;
    var picked_0 : LightSample_0 = o_3;
    var _S18 : u32 = traceFrame_0.lights_0.x;
    if(_S18 == u32(0))
    {
        return picked_0;
    }
    var _S19 : u32 = min(_S18, u32(16));
    var _S20 : vec2<f32> = rng_next_pair_0(&((*rng_2)));
    var u_0 : vec2<f32> = _S20;
    var chosen_0 : f32 = 1.0f;
    var i_0 : u32 = u32(0);
    var total_0 : f32 = 0.0f;
    loop
    {
        if((i_0 < _S19))
        {
        }
        else
        {
            break;
        }
        var first_0 : u32 = i_0 * _S18 / _S19;
        var _S21 : u32 = i_0 + u32(1);
        var _S22 : u32 = _S21 * _S18 / _S19;
        var stretch_0 : u32 = _S22 - first_0;
        var _S23 : f32 = f32(stretch_0);
        var _S24 : u32 = (first_0 + min(u32(u_0.y * _S23), stretch_0 - u32(1))) * u32(4);
        var light_3 : LightSample_0 = punctual_sample_0(s_2, v_3, energy_5, unpack_punctual_light_0(tracerLights_0[_S24], tracerLights_0[_S24 + u32(1)], tracerLights_0[_S24 + u32(2)], tracerLights_0[_S24 + u32(3)]));
        var _S25 : vec3<f32> = light_3.radiance_0 * vec3<f32>(_S23);
        light_3.radiance_0 = _S25;
        var weight_0 : f32 = dot(_S25, _S17);
        if((weight_0 <= 0.0f))
        {
            i_0 = _S21;
            continue;
        }
        var total_1 : f32 = total_0 + weight_0;
        var share_0 : f32 = weight_0 / total_1;
        var chosen_1 : f32;
        if(((u_0.x) <= share_0))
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
        i_0 = _S21;
    }
    picked_0.radiance_0 = picked_0.radiance_0 * vec3<f32>((total_0 / chosen_0));
    return picked_0;
}

fn unit_disk_point_0( u_1 : vec2<f32>) -> vec2<f32>
{
    var angle_0 : f32 = 6.2831854820251465f * u_1.y;
    return vec2<f32>(sqrt(u_1.x)) * vec2<f32>(cos(angle_0), sin(angle_0));
}

fn orthonormal_basis_0( n_2 : vec3<f32>,  t_0 : ptr<function, vec3<f32>>,  b_1 : ptr<function, vec3<f32>>)
{
    var _S26 : f32 = n_2.z;
    var s_3 : f32;
    if((_S26 >= 0.0f))
    {
        s_3 = 1.0f;
    }
    else
    {
        s_3 = -1.0f;
    }
    var a_2 : f32 = -1.0f / (s_3 + _S26);
    var _S27 : f32 = n_2.x;
    var _S28 : f32 = n_2.y;
    var c_1 : f32 = _S27 * _S28 * a_2;
    (*t_0) = vec3<f32>(1.0f + s_3 * _S27 * _S27 * a_2, s_3 * c_1, - s_3 * _S27);
    (*b_1) = vec3<f32>(c_1, s_3 + _S28 * _S28 * a_2, - _S28);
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
    var _S29 : vec3<f32> = traceFrame_0.light_dir_0.xyz;
    var _S30 : f32 = traceFrame_0.sky_turn_0.y;
    var l_5 : vec3<f32>;
    if((_S30 > 0.0f))
    {
        var _S31 : vec2<f32> = rng_next_pair_0(&((*rng_3)));
        l_5 = sun_disk_direction_0(_S29, _S30, unit_disk_point_0(_S31));
    }
    else
    {
        l_5 = _S29;
    }
    return l_5;
}

struct PathFog_0
{
     left_0 : vec3<f32>,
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
    cloud_0.powder_effect_0 = (((*scene_0).cloudParameters_0.z) > 0.5f);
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
    var _S32 : vec3<f32> = - (m_0 * (ro_0 - cloud_1.offset_0));
    var t1_0 : vec3<f32> = _S32 - k_4;
    var t2_0 : vec3<f32> = _S32 + k_4;
    var _S33 : f32 = max(max(t1_0.x, t1_0.y), t1_0.z);
    var _S34 : f32 = min(min(t2_0.x, t2_0.y), t2_0.z);
    var _S35 : bool;
    if((_S33 > _S34))
    {
        _S35 = true;
    }
    else
    {
        _S35 = (_S34 < 0.0f);
    }
    if(_S35)
    {
        return false;
    }
    (*oT_0) = vec2<f32>(_S33, _S34);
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
    if(((abs(toLight_1.y)) > 0.99900001287460327f))
    {
        reference_0 = vec3<f32>(1.0f, 0.0f, 0.0f);
    }
    else
    {
        reference_0 = vec3<f32>(0.0f, 1.0f, 0.0f);
    }
    var space_0 : CloudShadowSpace_0;
    var _S36 : vec3<f32> = normalize(cross(reference_0, toLight_1));
    space_0.u_2 = _S36;
    var _S37 : vec3<f32> = cross(toLight_1, _S36);
    space_0.v_4 = _S37;
    space_0.centre_0 = vec2<f32>(dot(_S36, cloud_2.offset_0), dot(_S37, cloud_2.offset_0));
    space_0.half_extent_0 = vec2<f32>(dot(abs(_S36), cloud_2.radius_0), dot(abs(_S37), cloud_2.radius_0));
    return space_0;
}

fn cloud_shadow_texel_position_0( space_1 : CloudShadowSpace_0,  position_3 : vec3<f32>) -> vec2<f32>
{
    var _S38 : vec2<f32> = vec2<f32>(0.5f);
    return ((vec2<f32>(dot(space_1.u_2, position_3), dot(space_1.v_4, position_3)) - space_1.centre_0) / space_1.half_extent_0 * _S38 + _S38) * vec2<f32>(512.0f) - _S38;
}

fn TracerCloudShadowTexels_optical_depth_0( texel_0 : vec2<i32>) -> f32
{
    var _S39 : vec3<i32> = vec3<i32>(texel_0, i32(0));
    return (textureLoad((tracerCloudShadow_0), ((_S39)).xy, ((_S39)).z).x);
}

fn cloud_shadow_bilinear_0( position_4 : vec2<f32>) -> f32
{
    var base_0 : vec2<f32> = floor(position_4);
    var f_0 : vec2<f32> = position_4 - base_0;
    var _S40 : vec2<i32> = vec2<i32>(base_0);
    var _S41 : vec2<i32> = vec2<i32>(i32(0));
    var _S42 : vec2<i32> = vec2<i32>(i32(511));
    var lo_0 : vec2<i32> = clamp(_S40, _S41, _S42);
    var hi_0 : vec2<i32> = clamp(_S40 + vec2<i32>(i32(1)), _S41, _S42);
    var _S43 : f32 = f_0.x;
    return mix(mix(TracerCloudShadowTexels_optical_depth_0(lo_0), TracerCloudShadowTexels_optical_depth_0(vec2<i32>(hi_0.x, lo_0.y)), _S43), mix(TracerCloudShadowTexels_optical_depth_0(vec2<i32>(lo_0.x, hi_0.y)), TracerCloudShadowTexels_optical_depth_0(hi_0), _S43), f_0.y);
}

fn is_finite_0( x_8 : f32) -> bool
{
    return (((bitcast<u32>((x_8))) & (u32(2139095040)))) != u32(2139095040);
}

fn cloud_sunward_depth_0( cloud_3 : Clouds_0,  toLight_2 : vec3<f32>,  position_5 : vec3<f32>) -> f32
{
    var _S44 : f32 = cloud_shadow_bilinear_0(cloud_shadow_texel_position_0(cloud_shadow_space_0(cloud_3, toLight_2), position_5));
    var _S45 : bool;
    if(is_finite_0(_S44))
    {
        _S45 = (_S44 > 0.0f);
    }
    else
    {
        _S45 = false;
    }
    var _S46 : f32;
    if(_S45)
    {
        _S46 = _S44;
    }
    else
    {
        _S46 = 0.0f;
    }
    return _S46;
}

fn cloud_sun_transmittance_0( cloud_4 : Clouds_0,  toLight_3 : vec3<f32>,  position_6 : vec3<f32>) -> f32
{
    var oT_1 : vec2<f32>;
    var _S47 : bool = box_intersect_0(position_6, toLight_3, cloud_4, &(oT_1));
    if(!_S47)
    {
        return 1.0f;
    }
    var chord_0 : f32 = oT_1.y - oT_1.x;
    var ahead_0 : f32;
    if((chord_0 > 0.0f))
    {
        ahead_0 = saturate((oT_1.y - max(oT_1.x, 0.0f)) / chord_0);
    }
    else
    {
        ahead_0 = 0.0f;
    }
    return exp(- cloud_sunward_depth_0(cloud_4, toLight_3, position_6) * ahead_0);
}

fn sun_sample_0( s_4 : TracedSurface_0,  v_5 : vec3<f32>,  energy_6 : vec2<f32>,  l_6 : vec3<f32>,  radiance_4 : vec3<f32>) -> LightSample_0
{
    var o_4 : LightSample_0;
    o_4.radiance_0 = vec3<f32>(0.0f);
    o_4.l_0 = vec3<f32>(0.0f, 1.0f, 0.0f);
    o_4.distance_0 = 0.0f;
    var o_5 : LightSample_0 = o_4;
    o_5.l_0 = l_6;
    o_5.distance_0 = 10000.0f;
    if(((dot(s_4.normal_0, l_6)) <= 0.0f))
    {
        return o_5;
    }
    o_5.radiance_0 = brdf_direct_0(s_4.normal_0, v_5, l_6, s_4.albedo_0, s_4.metallic_0, s_4.roughness_0, hit_reflectance_0(s_4), radiance_4, energy_6);
    return o_5;
}

fn sun_light_sample_0( s_5 : TracedSurface_0,  v_6 : vec3<f32>,  energy_7 : vec2<f32>,  l_7 : vec3<f32>) -> LightSample_0
{
    var _S48 : f32;
    var _S49 : vec3<f32> = TracerScene_sun_radiance_0();
    loop
    {
        if(((traceFrame_0.cloud_shadow_gate_0.x) < 0.5f))
        {
            _S48 = 1.0f;
            break;
        }
        var _S50 : CloudParams_std140_0 = traceFrame_0.cloud_params_0;
        var _S51 : Clouds_0 = cloud_unpack_0(&(_S50));
        _S48 = cloud_sun_transmittance_0(_S51, traceFrame_0.light_dir_0.xyz, s_5.position_0);
        break;
    }
    return sun_sample_0(s_5, v_6, energy_7, l_7, _S49 * vec3<f32>(_S48));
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

fn TracerBvh_top_root_0() -> u32
{
    var _S52 : u32;
    if((tracerInfo_0.instance_count_0) == u32(0))
    {
        _S52 = u32(4294967295);
    }
    else
    {
        _S52 = tracerInfo_0.tlas_root_0;
    }
    return _S52;
}

fn nudge_0( c_2 : f32) -> f32
{
    var _S53 : f32;
    if(((abs(c_2)) > 1.00000000317107685e-30f))
    {
        _S53 = c_2;
    }
    else
    {
        if((c_2 < 0.0f))
        {
            _S53 = -1.00000000317107685e-30f;
        }
        else
        {
            _S53 = 1.00000000317107685e-30f;
        }
    }
    return _S53;
}

fn safe_inverse_0( d_1 : vec3<f32>) -> vec3<f32>
{
    return vec3<f32>(1.0f / nudge_0(d_1.x), 1.0f / nudge_0(d_1.y), 1.0f / nudge_0(d_1.z));
}

struct BvhNode_0
{
     lo_1 : vec3<f32>,
     first_1 : u32,
     hi_1 : vec3<f32>,
     count_0 : u32,
};

fn load_node_0( index_3 : u32) -> BvhNode_0
{
    var a_3 : vec4<f32> = tracerRecords_0[index_3];
    var b_3 : vec4<f32> = tracerNodeMax_0[index_3];
    var node_0 : BvhNode_0;
    node_0.lo_1 = a_3.xyz;
    node_0.first_1 = (bitcast<u32>((a_3.w)));
    node_0.hi_1 = b_3.xyz;
    node_0.count_0 = (bitcast<u32>((b_3.w)));
    return node_0;
}

fn TracerBvh_node_0( index_4 : u32,  in_mesh_0 : bool) -> BvhNode_0
{
    return load_node_0(index_4);
}

fn box_entry_0( node_1 : BvhNode_0,  origin_1 : vec3<f32>,  inv_0 : vec3<f32>,  tmin_1 : f32,  tmax_2 : f32) -> f32
{
    var t0_0 : vec3<f32> = (node_1.lo_1 - origin_1) * inv_0;
    var t1_1 : vec3<f32> = (node_1.hi_1 - origin_1) * inv_0;
    var _S54 : vec3<f32> = min(t0_0, t1_1);
    var _S55 : vec3<f32> = max(t0_0, t1_1);
    var _S56 : f32 = max(max(_S54.x, _S54.y), max(_S54.z, tmin_1));
    var _S57 : f32;
    if((_S56 <= (min(min(_S55.x, _S55.y), min(_S55.z, tmax_2)) * 1.0000003576278687f)))
    {
        _S57 = _S56;
    }
    else
    {
        _S57 = 3.00000000549775576e+38f;
    }
    return _S57;
}

struct BvhEntry_0
{
     origin_2 : vec3<f32>,
     direction_2 : vec3<f32>,
     root_0 : u32,
};

struct TraceInstance_0
{
     world_to_object_0 : array<vec4<f32>, i32(3)>,
     object_to_world_0 : array<vec4<f32>, i32(3)>,
     blas_root_0 : u32,
     flags_1 : u32,
     primitive_0 : u32,
     mesh_0 : u32,
};

fn load_instance_0( index_5 : u32) -> TraceInstance_0
{
    var base_1 : u32 = tracerInfo_0.instance_base_0 + index_5 * u32(7);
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

fn TracerBvh_enter_0( instance_1 : u32,  ray_0 : TraceRay_0) -> BvhEntry_0
{
    var inst_1 : TraceInstance_0 = load_instance_0(instance_1);
    var entry_0 : BvhEntry_0;
    entry_0.origin_2 = transform_point_0(inst_1.world_to_object_0, ray_0.origin_0);
    entry_0.direction_2 = transform_vector_0(inst_1.world_to_object_0, ray_0.direction_1);
    entry_0.root_0 = inst_1.blas_root_0;
    return entry_0;
}

struct BvhCorners_0
{
     p0_0 : vec3<f32>,
     p1_0 : vec3<f32>,
     p2_0 : vec3<f32>,
     masked_0 : bool,
};

fn trace_position_0( vertex_0 : u32) -> vec3<f32>
{
    return tracerPositions_0[vertex_0].xyz;
}

fn TracerBvh_corners_0( triangle_1 : u32) -> BvhCorners_0
{
    var tri_0 : vec4<u32> = tracerTriangles_0[triangle_1];
    var c_3 : BvhCorners_0;
    c_3.p0_0 = trace_position_0(tri_0.x);
    c_3.p1_0 = trace_position_0(tri_0.y);
    c_3.p2_0 = trace_position_0(tri_0.z);
    c_3.masked_0 = (((tri_0.w) & (u32(2147483648)))) != u32(0);
    return c_3;
}

fn intersect_triangle_0( o_6 : vec3<f32>,  d_2 : vec3<f32>,  p0_1 : vec3<f32>,  p1_1 : vec3<f32>,  p2_1 : vec3<f32>) -> vec3<f32>
{
    var e1_0 : vec3<f32> = p1_1 - p0_1;
    var e2_0 : vec3<f32> = p2_1 - p0_1;
    var p_1 : vec3<f32> = cross(d_2, e2_0);
    var det_0 : f32 = dot(e1_0, p_1);
    const miss_0 : vec3<f32> = vec3<f32>(-1.0f, 0.0f, 0.0f);
    if(det_0 == 0.0f)
    {
        return miss_0;
    }
    var inv_1 : f32 = 1.0f / det_0;
    var s_6 : vec3<f32> = o_6 - p0_1;
    var u_3 : f32 = dot(s_6, p_1) * inv_1;
    var _S58 : bool;
    if((u_3 < 0.0f))
    {
        _S58 = true;
    }
    else
    {
        _S58 = (u_3 > 1.0f);
    }
    if(_S58)
    {
        return miss_0;
    }
    var q_0 : vec3<f32> = cross(s_6, e1_0);
    var v_8 : f32 = dot(d_2, q_0) * inv_1;
    if((v_8 < 0.0f))
    {
        _S58 = true;
    }
    else
    {
        _S58 = ((u_3 + v_8) > 1.0f);
    }
    if(_S58)
    {
        return miss_0;
    }
    return vec3<f32>(dot(e2_0, q_0) * inv_1, u_3, v_8);
}

fn trace_closer_0( t_3 : f32,  instance_2 : u32,  triangle_2 : u32,  best_0 : TraceHit_0) -> bool
{
    var earlier_0 : bool;
    if((instance_2 < (best_0.instance_0)))
    {
        earlier_0 = true;
    }
    else
    {
        if(instance_2 == (best_0.instance_0))
        {
            earlier_0 = (triangle_2 < (best_0.triangle_0));
        }
        else
        {
            earlier_0 = false;
        }
    }
    if((t_3 < (best_0.t_2)))
    {
        earlier_0 = true;
    }
    else
    {
        if(t_3 == (best_0.t_2))
        {
        }
        else
        {
            earlier_0 = false;
        }
    }
    return earlier_0;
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
     dielectric_2 : vec4<f32>,
};

fn load_material_0( index_6 : u32) -> TraceMaterial_0
{
    var base_2 : u32 = tracerInfo_0.material_base_0 + index_6 * u32(15);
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
    m_1.dielectric_2 = tracerRecords_0[base_2 + u32(15) - u32(1)];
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
    var _S59 : f32 = e_0.x;
    var _S60 : f32 = e_0.y;
    var _S61 : f32 = 1.0f - abs(_S59) - abs(_S60);
    var v_9 : vec3<f32> = vec3<f32>(_S59, _S60, _S61);
    var _S62 : f32 = max(- _S61, 0.0f);
    var _S63 : f32;
    if((_S59 >= 0.0f))
    {
        _S63 = - _S62;
    }
    else
    {
        _S63 = _S62;
    }
    v_9[i32(0)] = v_9[i32(0)] + _S63;
    if(((v_9.y) >= 0.0f))
    {
        _S63 = - _S62;
    }
    else
    {
        _S63 = _S62;
    }
    v_9[i32(1)] = v_9[i32(1)] + _S63;
    return normalize(v_9);
}

fn unpack_unorm2_0( bits_2 : u32) -> vec2<f32>
{
    return vec2<f32>(f32((bits_2 & (u32(65535)))), f32((bits_2 >> (u32(16))))) / vec2<f32>(65535.0f);
}

fn load_vertex_0( index_7 : u32) -> TraceVertex_0
{
    var a_4 : vec4<u32> = tracerVertices_0[index_7];
    var b_4 : vec4<u32> = tracerVertexExtras_0[index_7];
    var v_10 : TraceVertex_0;
    v_10.normal_1 = oct_decode_0(unpack_snorm2_0(a_4.x));
    var _S64 : u32 = a_4.y;
    var handedness_0 : f32;
    if(((_S64 & (u32(65536)))) != u32(0))
    {
        handedness_0 = -1.0f;
    }
    else
    {
        handedness_0 = 1.0f;
    }
    v_10.tangent_0 = vec4<f32>(oct_decode_0(unpack_snorm2_0((_S64 & (u32(4294901759))))), handedness_0);
    v_10.uv0_0 = (bitcast<vec2<f32>>((a_4.zw)));
    v_10.uv1_0 = (bitcast<vec2<f32>>((b_4.xy)));
    v_10.color_0 = vec4<f32>(unpack_unorm2_0(b_4.z), unpack_unorm2_0(b_4.w));
    return v_10;
}

fn material_layer_0( m_2 : TraceMaterial_0,  slot_0 : u32) -> u32
{
    var word_1 : u32;
    if((slot_0 < u32(2)))
    {
        word_1 = m_2.layers_0.x;
    }
    else
    {
        if((slot_0 < u32(4)))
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
    var _S65 : vec3<f32> = vec3<f32>(uv_0, 1.0f);
    return vec2<f32>(dot(_S65, row0_0), dot(_S65, row1_0));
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
    var base_3 : u32 = tracerInfo_0.material_base_0 + material_0 * u32(15) + u32(4) + u32(2) * slot_1;
    return transform_uv_0(uv_1, tracerRecords_0[base_3].xyz, tracerRecords_0[base_3 + u32(1)].xyz);
}

fn wrap_coordinate_0( c_4 : f32,  mode_0 : u32,  half_texel_0 : f32) -> f32
{
    var _S66 : bool = mode_0 == u32(1);
    var _S67 : f32;
    if(_S66)
    {
        _S67 = 1.0f - abs(fract(c_4 * 0.5f) * 2.0f - 1.0f);
    }
    else
    {
        _S67 = c_4;
    }
    var _S68 : bool;
    if(_S66)
    {
        _S68 = true;
    }
    else
    {
        _S68 = mode_0 == u32(2);
    }
    if(_S68)
    {
        _S67 = clamp(_S67, half_texel_0, 1.0f - half_texel_0);
    }
    return _S67;
}

fn sample_material_slot_0( material_1 : u32,  m_4 : TraceMaterial_0,  slot_2 : u32,  uv0_2 : vec2<f32>,  uv1_2 : vec2<f32>,  lod_0 : f32) -> vec4<f32>
{
    var layer_0 : u32 = material_layer_0(m_4, slot_2);
    var _S69 : vec4<f32>;
    if(layer_0 == u32(65535))
    {
        if(slot_2 == u32(2))
        {
            _S69 = vec4<f32>(0.5f, 0.5f, 1.0f, 1.0f);
        }
        else
        {
            _S69 = vec4<f32>(1.0f, 1.0f, 1.0f, 1.0f);
        }
        return _S69;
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
    var _S70 : u32;
    if(srgb_0)
    {
        _S70 = tracerInfo_0.srgb_layer_size_0;
    }
    else
    {
        _S70 = tracerInfo_0.linear_layer_size_0;
    }
    var half_texel_1 : f32 = 0.5f * exp2(max(lod_0, 0.0f)) / f32(_S70);
    var wrap_0 : u32 = ((m_4.flags_2) >> ((u32(9) + u32(4) * slot_2)));
    var uv_2 : vec2<f32> = material_slot_uv_0(material_1, m_4, slot_2, uv0_2, uv1_2);
    var coord_0 : vec3<f32> = vec3<f32>(wrap_coordinate_0(uv_2.x, (wrap_0 & (u32(3))), half_texel_1), wrap_coordinate_0(uv_2.y, (((wrap_0 >> (u32(2)))) & (u32(3))), half_texel_1), f32(layer_0));
    var nearest_0 : bool = (((((m_4.layers_0.z) >> ((u32(16) + slot_2)))) & (u32(1)))) != u32(0);
    if(srgb_0)
    {
        if(nearest_0)
        {
            _S69 = (textureSampleLevel((tracerSrgbLayers_0), (tracerNearestSampler_0), ((coord_0)).xy, i32(((coord_0)).z), (lod_0)));
        }
        else
        {
            _S69 = (textureSampleLevel((tracerSrgbLayers_0), (tracerLinearSampler_0), ((coord_0)).xy, i32(((coord_0)).z), (lod_0)));
        }
        return _S69;
    }
    if(nearest_0)
    {
        _S69 = (textureSampleLevel((tracerLinearLayers_0), (tracerNearestSampler_0), ((coord_0)).xy, i32(((coord_0)).z), (lod_0)));
    }
    else
    {
        _S69 = (textureSampleLevel((tracerLinearLayers_0), (tracerLinearSampler_0), ((coord_0)).xy, i32(((coord_0)).z), (lod_0)));
    }
    return _S69;
}

fn alpha_masked_out_0( alpha_mode_0 : i32,  alpha_0 : f32,  cutoff_0 : f32) -> bool
{
    var _S71 : bool;
    if(alpha_mode_0 == i32(1))
    {
        _S71 = (alpha_0 < cutoff_0);
    }
    else
    {
        _S71 = false;
    }
    return _S71;
}

fn hit_masked_out_0( tri_1 : vec4<u32>,  barycentrics_1 : vec2<f32>) -> bool
{
    var material_2 : u32 = ((tri_1.w) & (u32(16777215)));
    var m_5 : TraceMaterial_0 = load_material_0(material_2);
    var mode_1 : i32 = i32(((m_5.flags_2) & (u32(3))));
    if(mode_1 != i32(1))
    {
        return false;
    }
    var _S72 : f32 = barycentrics_1.x;
    var _S73 : f32 = barycentrics_1.y;
    var _S74 : f32 = 1.0f - _S72 - _S73;
    var a_5 : TraceVertex_0 = load_vertex_0(tri_1.x);
    var b_5 : TraceVertex_0 = load_vertex_0(tri_1.y);
    var c_5 : TraceVertex_0 = load_vertex_0(tri_1.z);
    var _S75 : vec2<f32> = vec2<f32>(_S74);
    var _S76 : vec2<f32> = vec2<f32>(_S72);
    var _S77 : vec2<f32> = vec2<f32>(_S73);
    return alpha_masked_out_0(mode_1, m_5.base_color_0.w * (a_5.color_0.w * _S74 + b_5.color_0.w * _S72 + c_5.color_0.w * _S73) * sample_material_slot_0(material_2, m_5, u32(0), a_5.uv0_0 * _S75 + b_5.uv0_0 * _S76 + c_5.uv0_0 * _S77, a_5.uv1_0 * _S75 + b_5.uv1_0 * _S76 + c_5.uv1_0 * _S77, 0.0f).w, m_5.alpha_cutoff_0);
}

fn TracerBvh_cut_out_0( triangle_3 : u32,  barycentrics_2 : vec2<f32>) -> bool
{
    return hit_masked_out_0(tracerTriangles_0[triangle_3], barycentrics_2);
}

fn walk_bvh_0( ray_1 : TraceRay_0,  any_hit_0 : bool) -> TraceHit_0
{
    var blas_floor_0 : u32;
    var origin_3 : vec3<f32>;
    var inv_2 : vec3<f32>;
    var direction_3 : vec3<f32>;
    var best_1 : TraceHit_0 = trace_miss_0(ray_1.tmax_0);
    var _S78 : u32 = TracerBvh_top_root_0();
    if(_S78 == u32(4294967295))
    {
        return best_1;
    }
    var inv_3 : vec3<f32> = safe_inverse_0(ray_1.direction_1);
    var stack_0 : array<u32, i32(96)>;
    var _S79 : BvhNode_0 = TracerBvh_node_0(_S78, false);
    var live_0 : bool = ((box_entry_0(_S79, ray_1.origin_0, inv_3, ray_1.tmin_0, best_1.t_2)) < 3.00000000549775576e+38f);
    var node_2 : BvhNode_0 = _S79;
    var blas_floor_1 : u32 = u32(4294967295);
    var origin_4 : vec3<f32> = ray_1.origin_0;
    var inv_4 : vec3<f32> = inv_3;
    var direction_4 : vec3<f32> = ray_1.direction_1;
    var instance_3 : u32 = u32(0);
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
        var _S80 : BvhNode_0 = node_2;
        var _S81 : bool;
        var node_3 : BvhNode_0;
        var blas_floor_2 : u32;
        var blas_floor_3 : u32;
        var origin_5 : vec3<f32>;
        var inv_5 : vec3<f32>;
        var direction_5 : vec3<f32>;
        if((node_2.count_0) == u32(0))
        {
            var _S82 : BvhNode_0 = node_2;
            var _S83 : bool = blas_floor_1 != u32(4294967295);
            var _S84 : BvhNode_0 = TracerBvh_node_0(node_2.first_1, _S83);
            var _S85 : u32 = node_2.first_1 + u32(1);
            var _S86 : BvhNode_0 = TracerBvh_node_0(_S85, _S83);
            var ta_0 : f32 = box_entry_0(_S84, origin_4, inv_4, ray_1.tmin_0, best_1.t_2);
            var tb_0 : f32 = box_entry_0(_S86, origin_4, inv_4, ray_1.tmin_0, best_1.t_2);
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
                    _S81 = (sp_0 < u32(96));
                }
                else
                {
                    _S81 = false;
                }
                if(_S81)
                {
                    var _S87 : u32 = sp_0;
                    if(flip_0)
                    {
                        blas_floor_2 = _S82.first_1;
                    }
                    else
                    {
                        blas_floor_2 = _S85;
                    }
                    stack_0[_S87] = blas_floor_2;
                    sp_0 = sp_0 + u32(1);
                }
                if(flip_0)
                {
                    node_2 = _S86;
                }
                else
                {
                    node_2 = _S84;
                }
                continue;
            }
            blas_floor_2 = blas_floor_1;
            origin_5 = origin_4;
            inv_5 = inv_4;
            node_3 = node_2;
            direction_5 = direction_4;
        }
        else
        {
            if(blas_floor_1 == u32(4294967295))
            {
                var _S88 : BvhNode_0 = node_2;
                var _S89 : BvhEntry_0 = TracerBvh_enter_0(node_2.first_1, ray_1);
                var inv_6 : vec3<f32> = safe_inverse_0(_S89.direction_2);
                var _S90 : BvhNode_0 = TracerBvh_node_0(_S89.root_0, true);
                if(((box_entry_0(_S90, _S89.origin_2, inv_6, ray_1.tmin_0, best_1.t_2)) < 3.00000000549775576e+38f))
                {
                    node_2 = _S90;
                    blas_floor_1 = sp_0;
                    origin_4 = _S89.origin_2;
                    inv_4 = inv_6;
                    direction_4 = _S89.direction_2;
                    instance_3 = _S88.first_1;
                    continue;
                }
                blas_floor_2 = sp_0;
                origin_5 = _S89.origin_2;
                inv_5 = inv_6;
                node_3 = _S90;
                direction_5 = _S89.direction_2;
                blas_floor_3 = _S88.first_1;
            }
            else
            {
                blas_floor_2 = u32(0);
                loop
                {
                    if((blas_floor_2 < (_S80.count_0)))
                    {
                    }
                    else
                    {
                        break;
                    }
                    var triangle_4 : u32 = node_2.first_1 + blas_floor_2;
                    var _S91 : BvhCorners_0 = TracerBvh_corners_0(triangle_4);
                    var hit_1 : vec3<f32> = intersect_triangle_0(origin_4, direction_4, _S91.p0_0, _S91.p1_0, _S91.p2_0);
                    var _S92 : f32 = hit_1.x;
                    if((_S92 < (ray_1.tmin_0)))
                    {
                        _S81 = true;
                    }
                    else
                    {
                        _S81 = !trace_closer_0(_S92, instance_3, triangle_4, best_1);
                    }
                    if(_S81)
                    {
                        blas_floor_2 = blas_floor_2 + u32(1);
                        continue;
                    }
                    var _S93 : bool;
                    if(_S91.masked_0)
                    {
                        _S93 = TracerBvh_cut_out_0(triangle_4, hit_1.yz);
                    }
                    else
                    {
                        _S93 = false;
                    }
                    if(_S93)
                    {
                        blas_floor_2 = blas_floor_2 + u32(1);
                        continue;
                    }
                    best_1.t_2 = _S92;
                    best_1.instance_0 = instance_3;
                    best_1.triangle_0 = triangle_4;
                    best_1.barycentrics_0 = hit_1.yz;
                    if(any_hit_0)
                    {
                        return best_1;
                    }
                    blas_floor_2 = blas_floor_2 + u32(1);
                }
                blas_floor_2 = blas_floor_1;
                origin_5 = origin_4;
                inv_5 = inv_4;
                node_3 = node_2;
                direction_5 = direction_4;
                blas_floor_3 = instance_3;
            }
            instance_3 = blas_floor_3;
        }
        blas_floor_3 = blas_floor_2;
        var origin_6 : vec3<f32> = origin_5;
        var inv_7 : vec3<f32> = inv_5;
        var node_4 : BvhNode_0 = node_3;
        var direction_6 : vec3<f32> = direction_5;
        var sp_1 : u32 = sp_0;
        loop
        {
            if(sp_1 == blas_floor_3)
            {
                blas_floor_0 = u32(4294967295);
                origin_3 = ray_1.origin_0;
                inv_2 = inv_3;
                direction_3 = ray_1.direction_1;
            }
            else
            {
                blas_floor_0 = blas_floor_3;
                origin_3 = origin_6;
                inv_2 = inv_7;
                direction_3 = direction_6;
            }
            if(sp_1 == u32(0))
            {
                live_0 = false;
                node_2 = node_4;
                sp_0 = sp_1;
                break;
            }
            var sp_2 : u32 = sp_1 - u32(1);
            var _S94 : BvhNode_0 = TracerBvh_node_0(stack_0[sp_2], blas_floor_0 != u32(4294967295));
            if(((box_entry_0(_S94, origin_3, inv_2, ray_1.tmin_0, best_1.t_2)) < 3.00000000549775576e+38f))
            {
                live_0 = true;
                node_2 = _S94;
                sp_0 = sp_2;
                break;
            }
            blas_floor_3 = blas_floor_0;
            origin_6 = origin_3;
            inv_7 = inv_2;
            node_4 = _S94;
            direction_6 = direction_3;
            sp_1 = sp_2;
        }
        blas_floor_1 = blas_floor_0;
        origin_4 = origin_3;
        inv_4 = inv_2;
        direction_4 = direction_3;
    }
    return best_1;
}

fn trace_any_0( ray_2 : TraceRay_0) -> bool
{
    return (walk_bvh_0(ray_2, true).instance_0) != u32(4294967295);
}

fn shadowed_0( s_7 : TracedSurface_0,  light_4 : LightSample_0) -> vec3<f32>
{
    var _S95 : bool;
    if((any((((light_4.radiance_0) > vec3<f32>(0.0f))))))
    {
        var ray_3 : TraceRay_0;
        ray_3.origin_0 = s_7.position_0 + s_7.face_normal_0 * vec3<f32>(9.9999997473787516e-05f);
        ray_3.tmin_0 = 0.0010000000474974513f;
        ray_3.direction_1 = light_4.l_0;
        ray_3.tmax_0 = min(light_4.distance_0, 10000.0f);
        _S95 = !trace_any_0(ray_3);
    }
    else
    {
        _S95 = false;
    }
    var _S96 : vec3<f32>;
    if(_S95)
    {
        _S96 = light_4.radiance_0;
    }
    else
    {
        _S96 = vec3<f32>(0.0f);
    }
    return _S96;
}

fn next_event_0( s_8 : TracedSurface_0,  takes_light_0 : bool,  v_11 : vec3<f32>,  energy_8 : vec2<f32>,  throughput_0 : vec3<f32>,  fog_1 : PathFog_0,  rng_4 : ptr<function, PathRng_0>) -> vec3<f32>
{
    if(((traceFrame_0.furnace_0.w) > 0.5f))
    {
        return vec3<f32>(0.0f);
    }
    var o_7 : LightSample_0;
    var _S97 : vec3<f32> = vec3<f32>(0.0f);
    o_7.radiance_0 = _S97;
    o_7.l_0 = vec3<f32>(0.0f, 1.0f, 0.0f);
    o_7.distance_0 = 0.0f;
    var lights_1 : array<LightSample_0, i32(3)>;
    lights_1[i32(0)] = o_7;
    lights_1[i32(1)] = o_7;
    lights_1[i32(2)] = fog_1.sun_3;
    if(takes_light_0)
    {
        var _S98 : vec3<f32> = drawn_sun_direction_0(&((*rng_4)));
        lights_1[i32(0)] = sun_light_sample_0(s_8, v_11, energy_8, _S98);
        var _S99 : LightSample_0 = picked_punctual_sample_0(s_8, v_11, energy_8, &((*rng_4)));
        lights_1[i32(1)] = _S99;
        lights_1[i32(0)].radiance_0 = lights_1[i32(0)].radiance_0 * throughput_0;
        lights_1[i32(1)].radiance_0 = lights_1[i32(1)].radiance_0 * throughput_0;
    }
    var i_1 : u32 = u32(0);
    var lit_0 : vec3<f32> = _S97;
    loop
    {
        if((i_1 < u32(3)))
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
            from_0 = s_8;
        }
        var lit_1 : vec3<f32> = lit_0 + shadowed_0(from_0, lights_1[i_1]);
        i_1 = i_1 + u32(1);
        lit_0 = lit_1;
    }
    return lit_0;
}

fn sky_is_computed_0( mode_2 : f32) -> bool
{
    return (mode_2 > 2.5f);
}

fn sky_view_sun_0( dir_3 : vec3<f32>,  sun_4 : vec3<f32>,  light_5 : vec3<f32>,  tan_radius_1 : f32) -> vec3<f32>
{
    var along_1 : f32 = dot(dir_3, sun_4);
    var _S100 : bool;
    if((tan_radius_1 <= 0.0f))
    {
        _S100 = true;
    }
    else
    {
        _S100 = (along_1 <= 0.0f);
    }
    if(_S100)
    {
        _S100 = true;
    }
    else
    {
        _S100 = ((over_horizon_0(dir_3)) < 0.0f);
    }
    if(_S100)
    {
        return vec3<f32>(0.0f);
    }
    return light_5 * vec3<f32>((10.0f * (1.0f - smoothstep(0.89999997615814209f, 1.1000000238418579f, length(cross(dir_3, sun_4)) / (along_1 * tan_radius_1)))));
}

fn computed_sky_0( dir_4 : vec3<f32>,  sun_5 : vec3<f32>,  light_6 : vec3<f32>,  tan_radius_2 : f32) -> vec3<f32>
{
    return sky_view_radiance_0(dir_4, sun_5) + sky_view_sun_0(dir_4, sun_5, light_6, tan_radius_2);
}

fn turn_about_up_0( dir_5 : vec3<f32>,  yaw_0 : f32) -> vec3<f32>
{
    var c_6 : f32 = cos(yaw_0);
    var s_9 : f32 = sin(yaw_0);
    var _S101 : f32 = dir_5.x;
    var _S102 : f32 = dir_5.z;
    return vec3<f32>(c_6 * _S101 + s_9 * _S102, dir_5.y, c_6 * _S102 - s_9 * _S101);
}

fn hdr_safe_0( radiance_5 : vec3<f32>) -> vec3<f32>
{
    var _S103 : vec3<f32> = vec3<f32>(0.0f);
    return clamp(select(radiance_5, _S103, ((((bitcast<vec3<u32>>((radiance_5))) & (vec3<u32>(u32(2147483647))))) > vec3<u32>(u32(2139095040)))), _S103, vec3<f32>(65000.0f));
}

fn aces_tonemap_inverse_0( display_0 : vec3<f32>) -> vec3<f32>
{
    var y_0 : vec3<f32> = clamp(display_0, vec3<f32>(0.0f), vec3<f32>(1.0f));
    var qa_0 : vec3<f32> = vec3<f32>(2.5099999904632568f) - vec3<f32>(2.4300000667572021f) * y_0;
    var qb_0 : vec3<f32> = vec3<f32>(0.029999999329447746f) - vec3<f32>(0.5899999737739563f) * y_0;
    return (- qb_0 + sqrt(qb_0 * qb_0 + vec3<f32>(4.0f) * qa_0 * vec3<f32>(0.14000000059604645f) * y_0)) / (vec3<f32>(2.0f) * qa_0);
}

fn sky_gradient_0( dir_6 : vec3<f32>) -> vec3<f32>
{
    var _S104 : f32 = dir_6.y;
    if((_S104 >= 0.0f))
    {
        return mix(vec3<f32>(0.55000001192092896f, 0.62000000476837158f, 0.72000002861022949f), vec3<f32>(0.090000003576278687f, 0.15999999642372131f, 0.34999999403953552f), vec3<f32>(pow(clamp(_S104, 0.0f, 1.0f), 0.69999998807907104f)));
    }
    else
    {
        return mix(vec3<f32>(0.55000001192092896f, 0.62000000476837158f, 0.72000002861022949f), vec3<f32>(0.18000000715255737f, 0.15999999642372131f, 0.15000000596046448f), vec3<f32>(clamp(- _S104 * 3.0f, 0.0f, 1.0f)));
    }
}

fn sun_disk_0( dir_7 : vec3<f32>,  lightDir_0 : vec3<f32>,  intensity_0 : f32) -> vec3<f32>
{
    var _S105 : f32 = max(dot(dir_7, normalize(lightDir_0)), 0.0f);
    return vec3<f32>(1.0f, 0.94999998807907104f, 0.85000002384185791f) * vec3<f32>((pow(_S105, 1200.0f) * 24.0f + pow(_S105, 48.0f) * 0.5f)) * vec3<f32>((intensity_0 * 0.40000000596046448f));
}

fn drawn_sky_0( mode_3 : f32,  image_0 : vec3<f32>,  dir_8 : vec3<f32>,  light_dir_1 : vec3<f32>,  sun_intensity_0 : f32) -> vec3<f32>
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
    return hdr_safe_0(sky_gradient_0(dir_8) + sun_disk_0(dir_8, light_dir_1, sun_intensity_0));
}

fn share_below_horizon_0( height_0 : f32,  roughness_7 : f32) -> f32
{
    var sharpness_0 : f32 = 0.5f * (1.0f / max(roughness_7 * roughness_7, 9.9999997473787516e-05f) + sqrt(roughness_7));
    return 0.5f - 0.5f * sharpness_0 * height_0 / sqrt(1.0f + (sharpness_0 * sharpness_0 - 1.0f) * height_0 * height_0);
}

fn cloud_sky_transmittance_0( cloud_5 : Clouds_0,  toLight_4 : vec3<f32>,  position_7 : vec3<f32>,  dir_9 : vec3<f32>) -> f32
{
    var oT_2 : vec2<f32>;
    var _S106 : bool = box_intersect_0(position_7, dir_9, cloud_5, &(oT_2));
    if(!_S106)
    {
        return 1.0f;
    }
    var _S107 : f32 = max(oT_2.x, 0.0f);
    var ahead_1 : f32 = oT_2.y - _S107;
    var middle_0 : vec3<f32> = position_7 + dir_9 * vec3<f32>((_S107 + 0.5f * ahead_1));
    var sunward_0 : vec2<f32>;
    var _S108 : bool = box_intersect_0(middle_0, toLight_4, cloud_5, &(sunward_0));
    if(!_S108)
    {
        return 1.0f;
    }
    return 1.0f / (1.0f + 0.375f * (cloud_sunward_depth_0(cloud_5, toLight_4, middle_0) * ahead_1 / max(sunward_0.y - sunward_0.x, 9.99999997475242708e-07f)));
}

fn path_miss_0( origin_7 : vec3<f32>,  dir_10 : vec3<f32>,  bounce_0 : u32) -> vec3<f32>
{
    var sky_2 : vec3<f32>;
    if(((traceFrame_0.furnace_0.w) > 0.5f))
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
            var _S109 : vec3<f32> = drawn_sky_0(mode_4, sky_2, dir_10, sun_6, traceFrame_0.light_dir_0.w);
            sky_2 = _S109;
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
            if(((traceFrame_0.cloud_shadow_gate_0.x) >= 0.5f))
            {
                var _S110 : CloudParams_std140_0 = traceFrame_0.cloud_params_0;
                var _S111 : Clouds_0 = cloud_unpack_0(&(_S110));
                sky_2 = sky_2 * vec3<f32>(cloud_sky_transmittance_0(_S111, traceFrame_0.light_dir_0.xyz, origin_7, dir_10));
            }
            var _S112 : vec3<f32> = sky_2 * vec3<f32>(traceFrame_0.light_radiance_0.w);
            sky_2 = _S112;
        }
    }
    return sky_2;
}

fn TracedSurface_x24init_0( position_8 : vec3<f32>,  face_normal_1 : vec3<f32>,  normal_2 : vec3<f32>,  albedo_5 : vec3<f32>,  emissive_3 : vec3<f32>,  metallic_5 : f32,  dielectric_3 : vec4<f32>,  roughness_8 : f32,  occlusion_1 : f32,  unlit_1 : bool) -> TracedSurface_0
{
    var _S113 : TracedSurface_0;
    _S113.position_0 = position_8;
    _S113.face_normal_0 = face_normal_1;
    _S113.normal_0 = normal_2;
    _S113.albedo_0 = albedo_5;
    _S113.emissive_0 = emissive_3;
    _S113.metallic_0 = metallic_5;
    _S113.dielectric_0 = dielectric_3;
    _S113.roughness_0 = roughness_8;
    _S113.occlusion_0 = occlusion_1;
    _S113.unlit_0 = unlit_1;
    return _S113;
}

fn no_path_fog_0() -> PathFog_0
{
    var o_8 : PathFog_0;
    o_8.left_0 = vec3<f32>(1.0f);
    var _S114 : vec3<f32> = vec3<f32>(0.0f);
    o_8.sky_1 = _S114;
    o_8.point_0 = TracedSurface_x24init_0(_S114, _S114, _S114, _S114, _S114, 0.0f, vec4<f32>(0.0f), 0.0f, 0.0f, false);
    var o_9 : LightSample_0;
    o_9.radiance_0 = _S114;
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
     across_2 : vec4<f32>,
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
    fog_2.across_2 = traceFrame_0.fog_0.across_0;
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

fn far_air_left_0( fog_4 : Fog_0,  distance_2 : f32) -> vec3<f32>
{
    return exp(- fog_4.far_takes_1 * vec3<f32>(distance_2));
}

fn far_air_light_0( fog_5 : Fog_0,  dir_11 : vec3<f32>) -> vec3<f32>
{
    var cosine_0 : f32 = dot(dir_11, fog_5.to_sun_1);
    var spread_0 : f32 = 1.6400001049041748f - 1.6000000238418579f * cosine_0;
    return (fog_5.far_molecules_1 + fog_5.far_haze_1 * vec3<f32>((0.71999990940093994f / (2.6400001049041748f * spread_0 * sqrt(spread_0))))) * vec3<f32>((0.059683103114366531f * (1.0f + cosine_0 * cosine_0))) + fog_5.far_glow_1;
}

fn fog_air_0( height_1 : f32) -> f32
{
    return exp(- max(height_1, 0.0f));
}

fn fog_air_below_0( height_2 : f32) -> f32
{
    return min(height_2, 0.0f) - fog_air_0(height_2);
}

fn fog_optical_depth_0( fog_6 : Fog_0,  rise_0 : f32,  distance_3 : f32) -> f32
{
    var climb_0 : f32 = rise_0 * distance_3 * fog_6.inverse_height_0;
    var mean_0 : f32;
    if(((abs(climb_0)) < 0.0099999997764825821f))
    {
        mean_0 = fog_air_0(fog_6.eye_height_0 + 0.5f * climb_0);
    }
    else
    {
        mean_0 = (fog_air_below_0(fog_6.eye_height_0 + climb_0) - fog_air_below_0(fog_6.eye_height_0)) / climb_0;
    }
    return fog_6.density_0 * distance_3 * mean_0;
}

fn fog_distance_0( fog_7 : Fog_0,  rise_1 : f32,  depth_0 : f32) -> f32
{
    var rise_in_heights_0 : f32 = rise_1 * fog_7.inverse_height_0;
    var climb_1 : f32 = depth_0 / max(fog_7.density_0 * fog_air_0(fog_7.eye_height_0), 1.00000000317107685e-30f) * rise_in_heights_0;
    if(((abs(climb_1)) < 0.0099999997764825821f))
    {
        return depth_0 / max(fog_7.density_0 * fog_air_0(fog_7.eye_height_0 + 0.5f * climb_1), 1.00000000317107685e-30f);
    }
    var below_0 : f32 = fog_air_below_0(fog_7.eye_height_0) + depth_0 * rise_in_heights_0 / fog_7.density_0;
    var height_3 : f32;
    if((below_0 < -1.0f))
    {
        height_3 = below_0 + 1.0f;
    }
    else
    {
        height_3 = - log(max(- below_0, 1.00000000317107685e-30f));
    }
    return (height_3 - fog_7.eye_height_0) / rise_in_heights_0;
}

fn fog_drawn_distance_0( fog_8 : Fog_0,  rise_2 : f32,  distance_4 : f32,  u_4 : f32) -> f32
{
    return clamp(fog_distance_0(fog_8, rise_2, - log(max(1.0f - u_4 * (1.0f - exp(- fog_optical_depth_0(fog_8, rise_2, distance_4))), 1.00000001168609742e-07f))), 0.0f, distance_4);
}

fn phase_HG_0( cosTheta_0 : f32,  g_0 : f32) -> f32
{
    var _S115 : f32 = g_0 * g_0;
    var denom_1 : f32 = 1.0f + _S115 - 2.0f * g_0 * cosTheta_0;
    return 0.07957746833562851f * ((1.0f - _S115) / (denom_1 * sqrt(denom_1)));
}

fn fog_glow_0( fog_9 : Fog_0,  dir_12 : vec3<f32>) -> vec3<f32>
{
    return fog_9.sun_7 * vec3<f32>(phase_HG_0(dot(dir_12, fog_9.to_sun_1), fog_9.anisotropy_0));
}

fn path_fog_0( dir_13 : vec3<f32>,  hit_2 : bool,  position_9 : vec3<f32>,  rng_5 : ptr<function, PathRng_0>) -> PathFog_0
{
    var o_10 : PathFog_0 = no_path_fog_0();
    var _S116 : Fog_0 = TracerScene_fog_0();
    if(((traceFrame_0.furnace_0.w) > 0.5f))
    {
        return o_10;
    }
    var distance_5 : f32;
    if(hit_2)
    {
        distance_5 = dot(position_9 - _S116.eye_1, dir_13);
    }
    else
    {
        distance_5 = fog_sky_distance_0(_S116);
    }
    var _S117 : bool;
    if(hit_2)
    {
        _S117 = ((_S116.far_takes_1.x) > 0.0f);
    }
    else
    {
        _S117 = false;
    }
    if(_S117)
    {
        var _S118 : vec3<f32> = far_air_left_0(_S116, distance_5);
        o_10.left_0 = _S118;
        o_10.sky_1 = far_air_light_0(_S116, dir_13) * (vec3<f32>(1.0f) - _S118);
    }
    if(((_S116.density_0) <= 0.0f))
    {
        return o_10;
    }
    var _S119 : f32 = dir_13.y;
    var left_1 : f32 = exp(- fog_optical_depth_0(_S116, _S119, distance_5));
    var _S120 : vec3<f32> = vec3<f32>(left_1);
    o_10.left_0 = o_10.left_0 * _S120;
    var _S121 : f32 = 1.0f - left_1;
    o_10.sky_1 = o_10.sky_1 * _S120 + _S116.sky_3 * vec3<f32>(_S121);
    var _S122 : f32 = rng_next_0(&((*rng_5)));
    var _S123 : vec3<f32> = _S116.eye_1 + dir_13 * vec3<f32>(fog_drawn_distance_0(_S116, _S119, distance_5, _S122));
    o_10.point_0.position_0 = _S123;
    var _S124 : vec3<f32> = drawn_sun_direction_0(&((*rng_5)));
    o_10.sun_3.l_0 = _S124;
    o_10.sun_3.distance_0 = 10000.0f;
    var _S125 : vec3<f32> = fog_glow_0(_S116, dir_13);
    loop
    {
        if(((traceFrame_0.cloud_shadow_gate_0.x) < 0.5f))
        {
            distance_5 = 1.0f;
            break;
        }
        var _S126 : CloudParams_std140_0 = traceFrame_0.cloud_params_0;
        var _S127 : Clouds_0 = cloud_unpack_0(&(_S126));
        distance_5 = cloud_sun_transmittance_0(_S127, traceFrame_0.light_dir_0.xyz, _S123);
        break;
    }
    o_10.sun_3.radiance_0 = _S125 * vec3<f32>((_S121 * distance_5));
    return o_10;
}

fn furnace_surface_0( s_10 : TracedSurface_0) -> TracedSurface_0
{
    var _S128 : TracedSurface_0 = s_10;
    var _S129 : vec2<f32> = traceFrame_0.furnace_0.yz;
    _S128.albedo_0 = vec3<f32>(1.0f);
    _S128.emissive_0 = vec3<f32>(0.0f);
    _S128.unlit_0 = false;
    _S128.metallic_0 = _S129.x;
    _S128.roughness_0 = clamp(_S129.y, 0.045000001788139343f, 1.0f);
    return _S128;
}

fn fog_place_0( fog_10 : Fog_0,  position_10 : vec3<f32>) -> vec3<f32>
{
    var way_0 : vec3<f32> = position_10 - fog_10.eye_1;
    var depth_1 : f32 = dot(way_0, fog_10.axis_1);
    var aside_0 : vec3<f32> = way_0 / vec3<f32>(depth_1) - fog_10.corner_1;
    return vec3<f32>(dot(aside_0, fog_10.across_2.xyz) * fog_10.across_2.w, dot(aside_0, fog_10.down_1.xyz) * fog_10.down_1.w, log(1.0f + (exp(3.0f) - 1.0f) * saturate(depth_1 / max(fog_10.reach_0, 9.99999997475242708e-07f))) / 3.0f * 0.9921875f);
}

fn TracerFogVolume_sunlit_0( place_1 : vec3<f32>) -> f32
{
    return (textureSampleLevel((tracerFogVolume_0), (tracerIblSampler_0), (place_1), (0.0f))).x;
}

fn fogged_0( fog_11 : Fog_0,  color_1 : vec3<f32>,  position_11 : vec3<f32>) -> vec3<f32>
{
    if(((fog_11.density_0) <= 0.0f))
    {
        return color_1;
    }
    var way_1 : vec3<f32> = position_11 - fog_11.eye_1;
    var distance_6 : f32 = length(way_1);
    var dir_14 : vec3<f32> = way_1 / vec3<f32>(distance_6);
    var _S130 : f32 = dir_14.y;
    var left_2 : f32 = exp(- fog_optical_depth_0(fog_11, _S130, distance_6));
    var sunlit_0 : f32;
    var left_within_0 : f32;
    if(((fog_11.reach_0) > 0.0f))
    {
        var _S131 : f32 = exp(- fog_optical_depth_0(fog_11, _S130, distance_6 * min(fog_11.reach_0 / dot(way_1, fog_11.axis_1), 1.0f)));
        sunlit_0 = TracerFogVolume_sunlit_0(fog_place_0(fog_11, position_11));
        left_within_0 = _S131;
    }
    else
    {
        sunlit_0 = 1.0f;
        left_within_0 = 1.0f;
    }
    return hdr_safe_0(color_1 * vec3<f32>(left_2) + fog_11.sky_3 * vec3<f32>((1.0f - left_2)) + fog_glow_0(fog_11, dir_14) * vec3<f32>((sunlit_0 * (1.0f - left_within_0) + left_within_0 - left_2)));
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
     ray_4 : TracedSegment_0,
     hit_3 : bool,
     position_12 : vec3<f32>,
     albedo_6 : vec3<f32>,
     normal_3 : vec3<f32>,
};

fn russian_roulette_survives_0( bounce_1 : u32,  throughput_1 : ptr<function, vec3<f32>>,  rng_6 : ptr<function, PathRng_0>) -> bool
{
    if((bounce_1 < u32(3)))
    {
        return true;
    }
    var survival_0 : f32 = clamp(max((*throughput_1).x, max((*throughput_1).y, (*throughput_1).z)), 0.05000000074505806f, 0.94999998807907104f);
    var _S132 : f32 = rng_next_0(&((*rng_6)));
    if((_S132 > survival_0))
    {
        return false;
    }
    (*throughput_1) = (*throughput_1) / vec3<f32>(survival_0);
    return true;
}

fn trace_closest_0( ray_5 : TraceRay_0) -> TraceHit_0
{
    return walk_bvh_0(ray_5, false);
}

struct TraceSurface_0
{
     position_13 : vec3<f32>,
     geometric_normal_0 : vec3<f32>,
     normal_4 : vec3<f32>,
     tangent_1 : vec4<f32>,
     uv0_3 : vec2<f32>,
     uv1_3 : vec2<f32>,
     color_2 : vec4<f32>,
     material_3 : u32,
     front_face_0 : bool,
};

fn transform_normal_0( world_to_object_1 : array<vec4<f32>, i32(3)>,  n_3 : vec3<f32>) -> vec3<f32>
{
    return world_to_object_1[i32(0)].xyz * vec3<f32>(n_3.x) + world_to_object_1[i32(1)].xyz * vec3<f32>(n_3.y) + world_to_object_1[i32(2)].xyz * vec3<f32>(n_3.z);
}

fn shows_front_0( wound_front_0 : bool,  unsure_0 : bool,  normal_5 : vec3<f32>,  to_viewer_0 : vec3<f32>) -> bool
{
    var _S133 : bool;
    if(unsure_0)
    {
        _S133 = ((dot(normal_5, to_viewer_0)) >= 0.0f);
    }
    else
    {
        _S133 = wound_front_0;
    }
    return _S133;
}

fn trace_surface_0( ray_6 : TraceRay_0,  hit_4 : TraceHit_0) -> TraceSurface_0
{
    var tri_2 : vec4<u32> = tracerTriangles_0[hit_4.triangle_0];
    var inst_2 : TraceInstance_0 = load_instance_0(hit_4.instance_0);
    var _S134 : f32 = hit_4.barycentrics_0.x;
    var _S135 : f32 = hit_4.barycentrics_0.y;
    var _S136 : f32 = 1.0f - _S134 - _S135;
    var _S137 : u32 = tri_2.x;
    var p0_2 : vec3<f32> = trace_position_0(_S137);
    var _S138 : u32 = tri_2.y;
    var p1_2 : vec3<f32> = trace_position_0(_S138);
    var _S139 : u32 = tri_2.z;
    var p2_2 : vec3<f32> = trace_position_0(_S139);
    var a_6 : TraceVertex_0 = load_vertex_0(_S137);
    var b_6 : TraceVertex_0 = load_vertex_0(_S138);
    var c_7 : TraceVertex_0 = load_vertex_0(_S139);
    var s_11 : TraceSurface_0;
    s_11.position_13 = ray_6.origin_0 + ray_6.direction_1 * vec3<f32>(hit_4.t_2);
    s_11.geometric_normal_0 = normalize(transform_normal_0(inst_2.world_to_object_0, cross(p1_2 - p0_2, p2_2 - p0_2)));
    var n_4 : vec3<f32> = transform_normal_0(inst_2.world_to_object_0, a_6.normal_1 * vec3<f32>(_S136) + b_6.normal_1 * vec3<f32>(_S134) + c_7.normal_1 * vec3<f32>(_S135));
    var _S140 : vec3<f32>;
    if(((dot(n_4, n_4)) > 1.00000000317107685e-30f))
    {
        _S140 = normalize(n_4);
    }
    else
    {
        _S140 = s_11.geometric_normal_0;
    }
    s_11.normal_4 = _S140;
    var _S141 : vec4<f32> = vec4<f32>(_S136);
    var _S142 : vec4<f32> = vec4<f32>(_S134);
    var _S143 : vec4<f32> = vec4<f32>(_S135);
    var t_4 : vec4<f32> = a_6.tangent_0 * _S141 + b_6.tangent_0 * _S142 + c_7.tangent_0 * _S143;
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
    if(((dot(tw_0, tw_0)) > 1.00000000317107685e-30f))
    {
        _S140 = normalize(tw_0);
    }
    else
    {
        _S140 = vec3<f32>(0.0f, 0.0f, 0.0f);
    }
    var _S144 : f32;
    if(((t_4.w) < 0.0f))
    {
        _S144 = -1.0f;
    }
    else
    {
        _S144 = 1.0f;
    }
    s_11.tangent_1 = vec4<f32>(_S140, _S144 * mirror_0);
    var _S145 : vec2<f32> = vec2<f32>(_S136);
    var _S146 : vec2<f32> = vec2<f32>(_S134);
    var _S147 : vec2<f32> = vec2<f32>(_S135);
    s_11.uv0_3 = a_6.uv0_0 * _S145 + b_6.uv0_0 * _S146 + c_7.uv0_0 * _S147;
    s_11.uv1_3 = a_6.uv1_0 * _S145 + b_6.uv1_0 * _S146 + c_7.uv1_0 * _S147;
    s_11.color_2 = a_6.color_0 * _S141 + b_6.color_0 * _S142 + c_7.color_0 * _S143;
    s_11.material_3 = ((tri_2.w) & (u32(16777215)));
    var wound_front_1 : bool = ((dot(s_11.geometric_normal_0, ray_6.direction_1)) < 0.0f);
    var _S148 : bool = shows_front_0(wound_front_1, (((inst_2.flags_1) & (u32(2)))) != u32(0), s_11.normal_4, - ray_6.direction_1);
    s_11.front_face_0 = _S148;
    if(_S148 != wound_front_1)
    {
        s_11.geometric_normal_0 = - s_11.geometric_normal_0;
    }
    return s_11;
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
    var _S149 : vec3<f32>;
    if(((dot(v_12, v_12)) > 1.00000000317107685e-30f))
    {
        _S149 = normalize(v_12);
    }
    else
    {
        _S149 = fallback_0;
    }
    return _S149;
}

fn apply_normal_map_0( normal_6 : vec3<f32>,  tangent_2 : vec4<f32>,  tangent_normal_0 : vec3<f32>,  front_face_1 : bool) -> vec3<f32>
{
    var _S150 : vec3<f32> = tangent_2.xyz;
    var t_5 : vec3<f32> = normalize_or_0(_S150 - normal_6 * vec3<f32>(dot(normal_6, _S150)), vec3<f32>(0.0f));
    var mapped_0 : vec3<f32> = normalize_or_0((((mat3x3<f32>(t_5, cross(normal_6, t_5) * vec3<f32>(tangent_2.w), normal_6)) * (tangent_normal_0))), normal_6);
    var _S151 : vec3<f32>;
    if(front_face_1)
    {
        _S151 = mapped_0;
    }
    else
    {
        _S151 = - mapped_0;
    }
    return _S151;
}

fn material_metallic_0( factor_0 : f32,  sampled_0 : f32) -> f32
{
    return clamp(factor_0 * sampled_0, 0.0f, 1.0f);
}

fn material_roughness_0( factor_1 : f32,  sampled_1 : f32) -> f32
{
    return clamp(factor_1 * sampled_1, 0.045000001788139343f, 1.0f);
}

fn material_occlusion_0( strength_0 : f32,  sampled_2 : f32) -> f32
{
    return mix(1.0f, sampled_2, strength_0);
}

fn shade_hit_0( ray_7 : TraceRay_0,  hit_5 : TraceHit_0) -> TracedSurface_0
{
    var s_12 : TraceSurface_0 = trace_surface_0(ray_7, hit_5);
    var m_6 : TraceMaterial_0 = load_material_0(s_12.material_3);
    var base_4 : vec4<f32> = sample_material_slot_0(s_12.material_3, m_6, u32(0), s_12.uv0_3, s_12.uv1_3, 0.0f);
    var mr_0 : vec4<f32> = sample_material_slot_0(s_12.material_3, m_6, u32(1), s_12.uv0_3, s_12.uv1_3, 0.0f);
    var normal_7 : vec4<f32> = sample_material_slot_0(s_12.material_3, m_6, u32(2), s_12.uv0_3, s_12.uv1_3, 0.0f);
    var emission_0 : vec4<f32> = sample_material_slot_0(s_12.material_3, m_6, u32(3), s_12.uv0_3, s_12.uv1_3, 0.0f);
    var occlusion_2 : vec4<f32> = sample_material_slot_0(s_12.material_3, m_6, u32(4), s_12.uv0_3, s_12.uv1_3, 0.0f);
    var o_11 : TracedSurface_0;
    o_11.position_0 = s_12.position_13;
    var _S152 : vec3<f32>;
    if(s_12.front_face_0)
    {
        _S152 = s_12.geometric_normal_0;
    }
    else
    {
        _S152 = - s_12.geometric_normal_0;
    }
    o_11.face_normal_0 = _S152;
    o_11.normal_0 = apply_normal_map_0(s_12.normal_4, s_12.tangent_1, tangent_space_normal_0(normal_7.xyz, m_6.normal_scale_0), s_12.front_face_0);
    o_11.albedo_0 = m_6.base_color_0.xyz * base_4.xyz * s_12.color_2.xyz;
    o_11.emissive_0 = m_6.emissive_1 * emission_0.xyz;
    o_11.metallic_0 = material_metallic_0(m_6.metallic_4, mr_0.z);
    o_11.dielectric_0 = m_6.dielectric_2;
    o_11.roughness_0 = material_roughness_0(m_6.roughness_6, mr_0.y);
    o_11.occlusion_0 = material_occlusion_0(m_6.occlusion_strength_0, occlusion_2.x);
    o_11.unlit_0 = (((m_6.flags_2) & (u32(8)))) != u32(0);
    return o_11;
}

fn ggx_energy_coordinates_0( n_dot_v_2 : f32,  roughness_9 : f32) -> vec2<f32>
{
    var low_0 : vec2<f32> = vec2<f32>(pow(9.9999997473787516e-05f, 0.3333333432674408f), sqrt(0.045000001788139343f));
    return (vec2<f32>(pow(clamp(n_dot_v_2, 9.9999997473787516e-05f, 1.0f), 0.3333333432674408f), sqrt(clamp(roughness_9, 0.045000001788139343f, 1.0f))) - low_0) / (vec2<f32>(1.0f) - low_0);
}

fn ggx_energy_weights_0( f_1 : f32) -> vec4<f32>
{
    var g_1 : f32 = 1.0f - f_1;
    return vec4<f32>(g_1 * g_1 * g_1, 4.0f - 6.0f * f_1 * f_1 + 3.0f * f_1 * f_1 * f_1, 4.0f - 6.0f * g_1 * g_1 + 3.0f * g_1 * g_1 * g_1, f_1 * f_1 * f_1) / vec4<f32>(6.0f);
}

const GGX_ENERGY_COEFFICIENTS_0 : array<vec2<f32>, i32(196)> = array<vec2<f32>, i32(196)>( vec2<f32>(0.037553600966930389f, 3.0516560077667236f), vec2<f32>(0.039639599621295929f, 0.65487277507781982f), vec2<f32>(0.072967797517776489f, 0.51261270046234131f), vec2<f32>(0.17118540406227112f, 0.62788808345794678f), vec2<f32>(0.30981320142745972f, 0.50604218244552612f), vec2<f32>(0.44191190600395203f, 0.40881091356277466f), vec2<f32>(0.55946820974349976f, 0.28783369064331055f), vec2<f32>(0.65159928798675537f, 0.20042069256305695f), vec2<f32>(0.70950692892074585f, 0.12844389677047729f), vec2<f32>(0.73192507028579712f, 0.082023896276950836f), vec2<f32>(0.7161983847618103f, 0.050054199993610382f), vec2<f32>(0.66943138837814331f, 0.031127000227570534f), vec2<f32>(0.59648841619491577f, 0.01862730085849762f), vec2<f32>(0.50741302967071533f, 0.012810300104320049f), vec2<f32>(-0.0093083996325731277f, -0.050965100526809692f), vec2<f32>(0.032676901668310165f, 0.88316977024078369f), vec2<f32>(0.11045809835195541f, 0.81648111343383789f), vec2<f32>(0.20676289498806f, 0.65160852670669556f), vec2<f32>(0.32054820656776428f, 0.53221142292022705f), vec2<f32>(0.4455254077911377f, 0.40326109528541565f), vec2<f32>(0.56171208620071411f, 0.2928445041179657f), vec2<f32>(0.65319478511810303f, 0.19869279861450195f), vec2<f32>(0.71095079183578491f, 0.12985430657863617f), vec2<f32>(0.7316511869430542f, 0.081501200795173645f), vec2<f32>(0.71713531017303467f, 0.050520800054073334f), vec2<f32>(0.66998302936553955f, 0.030874399468302727f), vec2<f32>(0.59695768356323242f, 0.01905369944870472f), vec2<f32>(0.50688481330871582f, 0.011363600380718708f), vec2<f32>(0.010585299693048f, 0.99188041687011719f), vec2<f32>(0.0020731999538838863f, 0.40556570887565613f), vec2<f32>(0.058628499507904053f, 0.55259382724761963f), vec2<f32>(0.16572730243206024f, 0.58792608976364136f), vec2<f32>(0.29784908890724182f, 0.50322818756103516f), vec2<f32>(0.4318917989730835f, 0.39728268980979919f), vec2<f32>(0.55288940668106079f, 0.2878929078578949f), vec2<f32>(0.64753270149230957f, 0.19779230654239655f), vec2<f32>(0.70724570751190186f, 0.12865540385246277f), vec2<f32>(0.72979277372360229f, 0.081281803548336029f), vec2<f32>(0.71553927659988403f, 0.050132200121879578f), vec2<f32>(0.66890257596969604f, 0.030810099095106125f), vec2<f32>(0.59605568647384644f, 0.018810199573636055f), vec2<f32>(0.50637918710708618f, 0.011774799786508083f), vec2<f32>(0.045746300369501114f, 1.025954008102417f), vec2<f32>(0.037434399127960205f, 0.88119810819625854f), vec2<f32>(0.044262498617172241f, 0.52496278285980225f), vec2<f32>(0.11310549825429916f, 0.46600010991096497f), vec2<f32>(0.23485749959945679f, 0.4375700056552887f), vec2<f32>(0.37963598966598511f, 0.36149460077285767f), vec2<f32>(0.51556599140167236f, 0.27323558926582336f), vec2<f32>(0.622580885887146f, 0.18986819684505463f), vec2<f32>(0.69136160612106323f, 0.12518900632858276f), vec2<f32>(0.71929609775543213f, 0.079071700572967529f), vec2<f32>(0.70917361974716187f, 0.049000799655914307f), vec2<f32>(0.66434282064437866f, 0.029954699799418449f), vec2<f32>(0.59224581718444824f, 0.018370399251580238f), vec2<f32>(0.5022997260093689f, 0.0110470000654459f), vec2<f32>(0.1206125020980835f, 0.77379542589187622f), vec2<f32>(0.12222660332918167f, 0.83616697788238525f), vec2<f32>(0.11106769740581512f, 0.74211102724075317f), vec2<f32>(0.12635010480880737f, 0.50614690780639648f), vec2<f32>(0.20402370393276215f, 0.39524701237678528f), vec2<f32>(0.32609659433364868f, 0.32315808534622192f), vec2<f32>(0.46191799640655518f, 0.24740250408649445f), vec2<f32>(0.57957160472869873f, 0.17592360079288483f), vec2<f32>(0.66025441884994507f, 0.11711639910936356f), vec2<f32>(0.69881141185760498f, 0.074622303247451782f), vec2<f32>(0.69453942775726318f, 0.046205401420593262f), vec2<f32>(0.65352827310562134f, 0.028243200853466988f), vec2<f32>(0.582955002784729f, 0.017136299982666969f), vec2<f32>(0.49382159113883972f, 0.010423099622130394f), vec2<f32>(0.26457729935646057f, 0.79617220163345337f), vec2<f32>(0.25447279214859009f, 0.71848297119140625f), vec2<f32>(0.24372699856758118f, 0.67536389827728271f), vec2<f32>(0.22911170125007629f, 0.58072292804718018f), vec2<f32>(0.24631629884243011f, 0.4128555953502655f), vec2<f32>(0.32152768969535828f, 0.3022313117980957f), vec2<f32>(0.42885839939117432f, 0.22238540649414062f), vec2<f32>(0.53810352087020874f, 0.157231405377388f), vec2<f32>(0.6227080225944519f, 0.10510919988155365f), vec2<f32>(0.66763401031494141f, 0.067231200635433197f), vec2<f32>(0.67200499773025513f, 0.041613798588514328f), vec2<f32>(0.63588422536849976f, 0.025304500013589859f), vec2<f32>(0.56762188673019409f, 0.015184500254690647f), vec2<f32>(0.47794249653816223f, 0.0090939002111554146f), vec2<f32>(0.43767940998077393f, 0.52778768539428711f), vec2<f32>(0.43497830629348755f, 0.55565857887268066f), vec2<f32>(0.42141589522361755f, 0.53836488723754883f), vec2<f32>(0.4008432924747467f, 0.49193951487541199f), vec2<f32>(0.37870550155639648f, 0.40763860940933228f), vec2<f32>(0.38813981413841248f, 0.28910300135612488f), vec2<f32>(0.44539439678192139f, 0.20043960213661194f), vec2<f32>(0.52257758378982544f, 0.13623130321502686f), vec2<f32>(0.59163397550582886f, 0.08995489776134491f), vec2<f32>(0.63798898458480835f, 0.057067699730396271f), vec2<f32>(0.64467430114746094f, 0.035208698362112045f), vec2<f32>(0.61179417371749878f, 0.021161999553442001f), vec2<f32>(0.5443912148475647f, 0.01255400013178587f), vec2<f32>(0.45556539297103882f, 0.0071943001821637154f), vec2<f32>(0.63681560754776001f, 0.37943580746650696f), vec2<f32>(0.63195270299911499f, 0.36018449068069458f), vec2<f32>(0.62122827768325806f, 0.35363009572029114f), vec2<f32>(0.59902858734130859f, 0.34027791023254395f), vec2<f32>(0.56643378734588623f, 0.30496558547019958f), vec2<f32>(0.5314096212387085f, 0.24438419938087463f), vec2<f32>(0.52357661724090576f, 0.16980840265750885f), vec2<f32>(0.5474010705947876f, 0.11221110075712204f), vec2<f32>(0.58856910467147827f, 0.071839697659015656f), vec2<f32>(0.61636549234390259f, 0.044951301068067551f), vec2<f32>(0.61752068996429443f, 0.027303200215101242f), vec2<f32>(0.58241552114486694f, 0.016233699396252632f), vec2<f32>(0.51425069570541382f, 0.0093830004334449768f), vec2<f32>(0.42317068576812744f, 0.0054049999453127384f), vec2<f32>(0.81267541646957397f, 0.17737489938735962f), vec2<f32>(0.81089460849761963f, 0.18592619895935059f), vec2<f32>(0.80203372240066528f, 0.18450069427490234f), vec2<f32>(0.78451091051101685f, 0.17923450469970703f), vec2<f32>(0.75236481428146362f, 0.17097190022468567f), vec2<f32>(0.70702672004699707f, 0.15113990008831024f), vec2<f32>(0.65327489376068115f, 0.11831910163164139f), vec2<f32>(0.62291878461837769f, 0.080542996525764465f), vec2<f32>(0.61463671922683716f, 0.051355399191379547f), vec2<f32>(0.61291992664337158f, 0.031513098627328873f), vec2<f32>(0.59584552049636841f, 0.018898999318480492f), vec2<f32>(0.5510483980178833f, 0.011001300066709518f), vec2<f32>(0.4772191047668457f, 0.0062648002058267593f), vec2<f32>(0.38401719927787781f, 0.0033825000282377005f), vec2<f32>(0.93769299983978271f, 0.067987002432346344f), vec2<f32>(0.93442130088806152f, 0.062844499945640564f), vec2<f32>(0.92932981252670288f, 0.062490198761224747f), vec2<f32>(0.91649138927459717f, 0.062854699790477753f), vec2<f32>(0.89388298988342285f, 0.061788100749254227f), vec2<f32>(0.85349130630493164f, 0.060242399573326111f), vec2<f32>(0.79553717374801636f, 0.054342899471521378f), vec2<f32>(0.72840338945388794f, 0.042959801852703094f), vec2<f32>(0.67323261499404907f, 0.029264500364661217f), vec2<f32>(0.63030177354812622f, 0.01836870051920414f), vec2<f32>(0.58399122953414917f, 0.010949400253593922f), vec2<f32>(0.5202292799949646f, 0.0063193999230861664f), vec2<f32>(0.43539279699325562f, 0.0035077000502496958f), vec2<f32>(0.33793559670448303f, 0.0019296000245958567f), vec2<f32>(0.99163192510604858f, 0.0048468997702002525f), vec2<f32>(0.99116522073745728f, 0.0079667996615171432f), vec2<f32>(0.98792862892150879f, 0.0080693000927567482f), vec2<f32>(0.98114508390426636f, 0.0078320000320672989f), vec2<f32>(0.96755552291870117f, 0.0086650997400283813f), vec2<f32>(0.94221091270446777f, 0.0096126003190875053f), vec2<f32>(0.89904522895812988f, 0.011190500110387802f), vec2<f32>(0.83300900459289551f, 0.011757499538362026f), vec2<f32>(0.75132989883422852f, 0.010313199833035469f), vec2<f32>(0.66817468404769897f, 0.0073938998393714428f), vec2<f32>(0.58449500799179077f, 0.0046966997906565666f), vec2<f32>(0.49239379167556763f, 0.0027479999698698521f), vec2<f32>(0.39069679379463196f, 0.0015397999668493867f), vec2<f32>(0.28739228844642639f, 0.00080069998512044549f), vec2<f32>(1.0003083944320679f, 0.001324899960309267f), vec2<f32>(1.0005995035171509f, -0.0010415000142529607f), vec2<f32>(0.99918842315673828f, -0.001095099956728518f), vec2<f32>(0.99662727117538452f, -0.00078689999645575881f), vec2<f32>(0.99067902565002441f, -0.00099460000637918711f), vec2<f32>(0.9789891242980957f, -0.00078649999340996146f), vec2<f32>(0.95506691932678223f, -0.00063089997274801135f), vec2<f32>(0.90853261947631836f, -4.8499998229090124e-05f), vec2<f32>(0.83005660772323608f, 0.00064739998197183013f), vec2<f32>(0.72199207544326782f, 0.0010636999504640698f), vec2<f32>(0.59814202785491943f, 0.00094429997261613607f), vec2<f32>(0.46943360567092896f, 0.00065719999838620424f), vec2<f32>(0.34491020441055298f, 0.00038939999649301171f), vec2<f32>(0.23603999614715576f, 0.00023839999630581588f), vec2<f32>(0.99982082843780518f, -0.0022625999990850687f), vec2<f32>(0.99921691417694092f, 0.00083259999519214034f), vec2<f32>(0.99951702356338501f, 0.00091000000247731805f), vec2<f32>(0.99938511848449707f, 0.00050560000818222761f), vec2<f32>(0.9986388087272644f, 0.00080109998816624284f), vec2<f32>(0.99591022729873657f, 0.00060789997223764658f), vec2<f32>(0.98590642213821411f, 0.00062870001420378685f), vec2<f32>(0.95896798372268677f, 0.00030819998937658966f), vec2<f32>(0.89731162786483765f, -5.1099999836878851e-05f), vec2<f32>(0.78470510244369507f, -0.00027940000290982425f), vec2<f32>(0.62571001052856445f, -0.00019700000120792538f), vec2<f32>(0.45251798629760742f, -0.00010209999891230837f), vec2<f32>(0.29973480105400085f, -3.3299998904112726e-05f), vec2<f32>(0.18639770150184631f, -3.4600001526996493e-05f), vec2<f32>(1.0049622058868408f, 0.0091308001428842545f), vec2<f32>(1.0013868808746338f, -0.0024170998949557543f), vec2<f32>(1.0036776065826416f, -0.0027135000564157963f), vec2<f32>(1.0048162937164307f, -0.0012006999459117651f), vec2<f32>(1.008644700050354f, -0.0023252000100910664f), vec2<f32>(1.0113898515701294f, -0.0016758999554440379f), vec2<f32>(1.0123437643051147f, -0.0019672000780701637f), vec2<f32>(0.99929207563400269f, -0.0011944000143557787f), vec2<f32>(0.95524948835372925f, -0.00035449999268166721f), vec2<f32>(0.85058838129043579f, 0.00027970000519417226f), vec2<f32>(0.6671786904335022f, 0.00011629999789875001f), vec2<f32>(0.44304949045181274f, 1.5300000086426735e-05f), vec2<f32>(0.25579911470413208f, -5.6400000175926834e-05f), vec2<f32>(0.14276920258998871f, 4.659999831346795e-05f) );
fn ggx_energy_fit_0( t_6 : vec2<f32>) -> vec2<f32>
{
    var x_9 : vec2<f32> = t_6 * vec2<f32>(11.0f) + vec2<f32>(1.0f);
    var cell_0 : vec2<f32> = clamp(floor(x_9), vec2<f32>(1.0f), vec2<f32>(11.0f));
    var _S153 : f32 = cell_0.x;
    var _S154 : vec4<f32> = ggx_energy_weights_0(x_9.x - _S153);
    var _S155 : f32 = cell_0.y;
    var _S156 : vec4<f32> = ggx_energy_weights_0(x_9.y - _S155);
    var _S157 : i32 = i32(_S153 - 1.0f) * i32(14) + i32(_S155 - 1.0f);
    var _S158 : vec2<f32> = vec2<f32>(0.0f);
    var i_2 : i32 = i32(0);
    var e_1 : vec2<f32> = _S158;
    loop
    {
        if((i_2 < i32(4)))
        {
        }
        else
        {
            break;
        }
        var j_0 : i32 = i32(0);
        var row_0 : vec2<f32> = _S158;
        loop
        {
            if((j_0 < i32(4)))
            {
            }
            else
            {
                break;
            }
            var row_1 : vec2<f32> = row_0 + GGX_ENERGY_COEFFICIENTS_0[_S157 + i_2 * i32(14) + j_0] * vec2<f32>(_S156[j_0]);
            j_0 = j_0 + i32(1);
            row_0 = row_1;
        }
        var e_2 : vec2<f32> = e_1 + row_0 * vec2<f32>(_S154[i_2]);
        i_2 = i_2 + i32(1);
        e_1 = e_2;
    }
    return e_1;
}

fn ggx_energy_0( n_dot_v_3 : f32,  roughness_10 : f32) -> vec2<f32>
{
    return ggx_energy_fit_0(ggx_energy_coordinates_0(n_dot_v_3, roughness_10));
}

fn denoise_on_plane_0( centre_1 : vec3<f32>,  position_14 : vec3<f32>,  normal_8 : vec3<f32>,  distance_7 : f32) -> bool
{
    return ((abs(dot(normal_8, centre_1 - position_14))) <= (0.0099999997764825821f * distance_7));
}

fn denoise_albedo_0( albedo_7 : vec3<f32>,  metallic_6 : f32,  reflectance_6 : vec3<f32>,  fog_left_0 : vec3<f32>) -> vec3<f32>
{
    var _S159 : vec3<f32> = vec3<f32>(1.0f);
    return mix(_S159, clamp(albedo_7 * vec3<f32>((1.0f - metallic_6)) + reflectance_6, vec3<f32>(0.019999999552965164f), _S159), fog_left_0);
}

struct Bounce_0
{
     direction_8 : vec3<f32>,
     weight_1 : vec3<f32>,
};

fn specular_lobe_probability_0( albedo_8 : vec3<f32>,  metallic_7 : f32,  reflectance_7 : vec4<f32>,  n_dot_v_4 : f32) -> f32
{
    const LUMA_0 : vec3<f32> = vec3<f32>(0.2125999927520752f, 0.71520000696182251f, 0.072200000286102295f);
    var fresnel_0 : vec3<f32> = fresnel_schlick_0(n_dot_v_4, reflectance_7);
    var specular_0 : f32 = dot(fresnel_0, LUMA_0);
    return clamp(specular_0 / max(specular_0 + dot((vec3<f32>(1.0f) - fresnel_0) * vec3<f32>((1.0f - metallic_7)) * albedo_8, LUMA_0), 9.99999997475242708e-07f), 0.10000000149011612f, 1.0f);
}

fn sample_ggx_visible_normal_0( v_13 : vec3<f32>,  alpha_1 : f32,  u_5 : vec2<f32>) -> vec3<f32>
{
    var vh_0 : vec3<f32> = normalize(vec3<f32>(alpha_1 * v_13.x, alpha_1 * v_13.y, v_13.z));
    var _S160 : f32 = vh_0.x;
    var _S161 : f32 = vh_0.y;
    var length_squared_0 : f32 = _S160 * _S160 + _S161 * _S161;
    var t1_2 : vec3<f32>;
    if((length_squared_0 > 0.0f))
    {
        t1_2 = vec3<f32>(- _S161, _S160, 0.0f) / vec3<f32>(sqrt(length_squared_0));
    }
    else
    {
        t1_2 = vec3<f32>(1.0f, 0.0f, 0.0f);
    }
    var r_1 : f32 = sqrt(u_5.x);
    var phi_0 : f32 = 6.2831854820251465f * u_5.y;
    var p1_3 : f32 = r_1 * cos(phi_0);
    var s_13 : f32 = 0.5f * (1.0f + vh_0.z);
    var _S162 : f32 = 1.0f - p1_3 * p1_3;
    var p2_3 : f32 = (1.0f - s_13) * sqrt(max(_S162, 0.0f)) + s_13 * (r_1 * sin(phi_0));
    var nh_0 : vec3<f32> = vec3<f32>(p1_3) * t1_2 + vec3<f32>(p2_3) * cross(vh_0, t1_2) + vec3<f32>(sqrt(max(_S162 - p2_3 * p2_3, 0.0f))) * vh_0;
    return normalize(vec3<f32>(alpha_1 * nh_0.x, alpha_1 * nh_0.y, max(nh_0.z, 9.99999997475242708e-07f)));
}

fn ggx_visible_normal_pdf_0( n_dot_v_5 : f32,  n_dot_h_2 : f32,  alpha_2 : f32) -> f32
{
    var a2_1 : f32 = alpha_2 * alpha_2;
    var d_3 : f32 = n_dot_h_2 * n_dot_h_2 * (a2_1 - 1.0f) + 1.0f;
    return a2_1 / (3.1415927410125732f * d_3 * d_3) * (2.0f * n_dot_v_5 / (n_dot_v_5 + sqrt(a2_1 + (1.0f - a2_1) * n_dot_v_5 * n_dot_v_5))) / (4.0f * n_dot_v_5);
}

fn smith_k_sampled_0( roughness_11 : f32) -> f32
{
    var _S163 : f32 = max(roughness_11, 0.045000001788139343f);
    return _S163 * _S163 / 2.0f;
}

fn brdf_sampled_0( n_6 : vec3<f32>,  v_14 : vec3<f32>,  l_8 : vec3<f32>,  albedo_9 : vec3<f32>,  metallic_8 : f32,  roughness_12 : f32,  reflectance_8 : vec4<f32>,  energy_9 : vec2<f32>) -> vec3<f32>
{
    return brdf_smith_k_0(n_6, v_14, l_8, albedo_9, metallic_8, roughness_12, reflectance_8, vec3<f32>(1.0f), smith_k_sampled_0(roughness_12), energy_9);
}

fn sample_bounce_0( n_7 : vec3<f32>,  face_normal_2 : vec3<f32>,  v_15 : vec3<f32>,  albedo_10 : vec3<f32>,  metallic_9 : f32,  roughness_13 : f32,  reflectance_9 : vec4<f32>,  energy_10 : vec2<f32>,  rng_7 : ptr<function, PathRng_0>) -> Bounce_0
{
    var _S164 : f32 = max(dot(n_7, v_15), 9.9999997473787516e-05f);
    var specular_1 : f32 = specular_lobe_probability_0(albedo_10, metallic_9, reflectance_9, _S164);
    var alpha_3 : f32 = roughness_13 * roughness_13;
    var t_7 : vec3<f32>;
    var b_7 : vec3<f32>;
    orthonormal_basis_0(n_7, &(t_7), &(b_7));
    var _S165 : vec2<f32> = rng_next_pair_0(&((*rng_7)));
    var u_6 : vec2<f32> = _S165;
    var glossy_0 : bool = ((_S165.x) < specular_1);
    var _S166 : f32;
    if(glossy_0)
    {
        _S166 = u_6.x / specular_1;
    }
    else
    {
        _S166 = (u_6.x - specular_1) / (1.0f - specular_1);
    }
    u_6[i32(0)] = _S166;
    var direction_9 : vec3<f32>;
    if(glossy_0)
    {
        var h_2 : vec3<f32> = sample_ggx_visible_normal_0(vec3<f32>(dot(v_15, t_7), dot(v_15, b_7), dot(v_15, n_7)), alpha_3, u_6);
        direction_9 = reflect(- v_15, vec3<f32>(h_2.x) * t_7 + vec3<f32>(h_2.y) * b_7 + vec3<f32>(h_2.z) * n_7);
    }
    else
    {
        var theta_0 : f32 = 6.2831854820251465f * u_6.x;
        var z_0 : f32 = 2.0f * u_6.y - 1.0f;
        var r_2 : f32 = sqrt(max(1.0f - z_0 * z_0, 0.0f));
        var direction_10 : vec3<f32> = n_7 + vec3<f32>(r_2 * cos(theta_0), r_2 * sin(theta_0), z_0);
        if(((dot(direction_10, direction_10)) < 9.99999993922529029e-09f))
        {
            direction_9 = n_7;
        }
        else
        {
            direction_9 = direction_10;
        }
    }
    var o_12 : Bounce_0;
    var _S167 : vec3<f32> = normalize(direction_9);
    o_12.direction_8 = _S167;
    o_12.weight_1 = vec3<f32>(0.0f);
    var n_dot_l_2 : f32 = dot(n_7, _S167);
    var _S168 : bool;
    if((n_dot_l_2 <= 0.0f))
    {
        _S168 = true;
    }
    else
    {
        _S168 = ((dot(face_normal_2, o_12.direction_8)) <= 0.0f);
    }
    if(_S168)
    {
        return o_12;
    }
    o_12.weight_1 = brdf_sampled_0(n_7, v_15, o_12.direction_8, albedo_10, metallic_9, roughness_13, reflectance_9, energy_10) / vec3<f32>(max(specular_1 * ggx_visible_normal_pdf_0(_S164, max(dot(n_7, normalize(v_15 + o_12.direction_8)), 0.0f), alpha_3) + (1.0f - specular_1) * n_dot_l_2 / 3.1415927410125732f, 9.99999997475242708e-07f));
    return o_12;
}

fn trace_path_0( camera_0 : TracedSegment_0,  max_bounces_0 : u32,  rng_8 : ptr<function, PathRng_0>,  depth_2 : ptr<function, PathDepth_0>) -> vec3<f32>
{
    var probing_0 : bool = (*depth_2).wanted_0;
    var ray_8 : TracedSegment_0;
    var _S169 : TracedSegment_0;
    if((*depth_2).wanted_0)
    {
        _S169 = (*depth_2).ray_4;
    }
    else
    {
        _S169 = camera_0;
    }
    ray_8 = _S169;
    var _S170 : vec3<f32> = vec3<f32>(1.0f);
    var throughput_2 : vec3<f32> = _S170;
    var _S171 : vec3<f32> = vec3<f32>(0.0f);
    var probing_1 : bool = probing_0;
    var bounce_2 : u32 = u32(0);
    var radiance_6 : vec3<f32> = _S171;
    loop
    {
        var _S172 : bool;
        if(probing_1)
        {
            _S172 = true;
        }
        else
        {
            _S172 = (bounce_2 < max_bounces_0);
        }
        if(_S172)
        {
        }
        else
        {
            break;
        }
        var _S173 : bool;
        if(!probing_1)
        {
            var _S174 : bool = russian_roulette_survives_0(bounce_2, &(throughput_2), &((*rng_8)));
            _S173 = !_S174;
        }
        else
        {
            _S173 = false;
        }
        if(_S173)
        {
            break;
        }
        var s_14 : TracedSurface_0;
        var _S175 : TracedSegment_0 = ray_8;
        var ray_9 : TraceRay_0;
        ray_9.origin_0 = _S175.origin_8;
        ray_9.tmin_0 = _S175.tmin_2;
        ray_9.direction_1 = _S175.direction_7;
        ray_9.tmax_0 = _S175.tmax_3;
        var _S176 : TraceRay_0 = ray_9;
        var hit_6 : TraceHit_0 = trace_closest_0(ray_9);
        var found_0 : bool = (hit_6.instance_0) != u32(4294967295);
        var _S177 : TracedSurface_0;
        if(found_0)
        {
            _S177 = shade_hit_0(_S176, hit_6);
        }
        else
        {
            _S177 = TracedSurface_x24init_0(_S171, _S171, _S171, _S171, _S171, 0.0f, vec4<f32>(0.0f), 0.0f, 0.0f, false);
        }
        s_14 = _S177;
        if(probing_1)
        {
            (*depth_2).hit_3 = found_0;
            (*depth_2).position_12 = s_14.position_0;
            ray_8 = camera_0;
            probing_1 = false;
            continue;
        }
        if(((traceFrame_0.furnace_0.w) > 0.5f))
        {
            s_14 = furnace_surface_0(s_14);
        }
        var _S178 : PathFog_0 = no_path_fog_0();
        var _S179 : bool = bounce_2 == u32(0);
        var fog_12 : PathFog_0;
        if(_S179)
        {
            var _S180 : PathFog_0 = path_fog_0(ray_8.direction_7, found_0, s_14.position_0, &((*rng_8)));
            fog_12 = _S180;
        }
        else
        {
            fog_12 = _S178;
        }
        var radiance_7 : vec3<f32> = radiance_6 + fog_12.sky_1;
        var _S181 : PathFog_0 = fog_12;
        throughput_2 = throughput_2 * fog_12.left_0;
        var _S182 : bool = !found_0;
        var ends_0 : bool;
        if(_S182)
        {
            ends_0 = true;
        }
        else
        {
            ends_0 = s_14.unlit_0;
        }
        var _S183 : vec3<f32>;
        if(s_14.unlit_0)
        {
            _S183 = s_14.albedo_0;
        }
        else
        {
            _S183 = s_14.emissive_0;
        }
        var own_0 : vec3<f32>;
        if(_S182)
        {
            own_0 = path_miss_0(ray_8.origin_8, ray_8.direction_7, bounce_2);
        }
        else
        {
            own_0 = _S183;
        }
        var v_16 : vec3<f32> = - ray_8.direction_7;
        if(((dot(s_14.normal_0, v_16)) < 9.9999997473787516e-05f))
        {
            s_14.normal_0 = s_14.face_normal_0;
        }
        var energy_11 : vec2<f32> = ggx_energy_0(dot(s_14.normal_0, v_16), s_14.roughness_0);
        if(_S179)
        {
            var _S184 : bool;
            if(found_0)
            {
                _S184 = (*depth_2).hit_3;
            }
            else
            {
                _S184 = false;
            }
            var shared_0 : bool;
            if(_S184)
            {
                shared_0 = denoise_on_plane_0((*depth_2).position_12, s_14.position_0, s_14.face_normal_0, distance((*depth_2).position_12, ray_8.origin_8));
            }
            else
            {
                shared_0 = false;
            }
            var _S185 : vec3<f32>;
            if(shared_0)
            {
                _S185 = s_14.normal_0;
            }
            else
            {
                _S185 = _S171;
            }
            (*depth_2).normal_3 = _S185;
            var _S186 : vec3<f32>;
            if(ends_0)
            {
                _S186 = _S170;
            }
            else
            {
                _S186 = denoise_albedo_0(s_14.albedo_0, s_14.metallic_0, hit_reflectance_0(s_14).xyz, _S181.left_0);
            }
            (*depth_2).albedo_6 = _S186;
        }
        var _S187 : vec3<f32> = throughput_2 * own_0;
        var _S188 : vec3<f32> = next_event_0(s_14, !ends_0, v_16, energy_11, throughput_2, fog_12, &((*rng_8)));
        var radiance_8 : vec3<f32> = radiance_7 + (_S187 + _S188);
        if(ends_0)
        {
            radiance_6 = radiance_8;
            break;
        }
        var next_0 : Bounce_0 = sample_bounce_0(s_14.normal_0, s_14.face_normal_0, v_16, s_14.albedo_0, s_14.metallic_0, s_14.roughness_0, hit_reflectance_0(s_14), energy_11, &((*rng_8)));
        if((all(((next_0.weight_1) == _S171))))
        {
            radiance_6 = radiance_8;
            break;
        }
        throughput_2 = throughput_2 * next_0.weight_1;
        ray_8.origin_8 = s_14.position_0 + s_14.face_normal_0 * vec3<f32>(9.9999997473787516e-05f);
        ray_8.tmin_2 = 0.0010000000474974513f;
        ray_8.direction_7 = next_0.direction_8;
        ray_8.tmax_3 = 10000.0f;
        bounce_2 = bounce_2 + u32(1);
        radiance_6 = radiance_8;
    }
    return radiance_6;
}

fn through_far_air_0( fog_13 : Fog_0,  color_3 : vec3<f32>,  position_15 : vec3<f32>) -> vec3<f32>
{
    if(((fog_13.far_takes_1.x) <= 0.0f))
    {
        return color_3;
    }
    var way_2 : vec3<f32> = position_15 - fog_13.eye_1;
    var distance_8 : f32 = length(way_2);
    var left_3 : vec3<f32> = far_air_left_0(fog_13, distance_8);
    return hdr_safe_0(color_3 * left_3 + far_air_light_0(fog_13, way_2 / vec3<f32>(distance_8)) * (vec3<f32>(1.0f) - left_3));
}

fn seen_at_0( fog_14 : Fog_0,  color_4 : vec3<f32>,  position_16 : vec3<f32>) -> vec3<f32>
{
    return fogged_0(fog_14, through_far_air_0(fog_14, color_4, position_16), position_16);
}

struct SkySeen_0
{
     diffuse_0 : vec3<f32>,
     mirror_1 : vec3<f32>,
};

fn TracerAmbientMaps_energy_0( nDotV_0 : f32,  roughness_14 : f32) -> vec2<f32>
{
    return (textureSampleLevel((tracerBrdfLut_0), (tracerIblSampler_0), (vec2<f32>(nDotV_0, roughness_14)), (0.0f))).xy;
}

fn TracerAmbientMaps_irradiance_0( n_8 : vec3<f32>) -> vec3<f32>
{
    return (textureSampleLevel((tracerIrradiance_0), (tracerIblSampler_0), (n_8), (0.0f))).xyz;
}

fn TracerAmbientMaps_reflection_0( r_3 : vec3<f32>,  roughness_15 : f32) -> vec3<f32>
{
    return (textureSampleLevel((tracerPrefiltered_0), (tracerIblSampler_0), (r_3), (roughness_15 * f32(traceFrame_0.lights_0.z)))).xyz;
}

fn hemisphere_irradiance_0( n_9 : vec3<f32>) -> vec3<f32>
{
    var _S189 : f32 = n_9.y;
    return mix(vec3<f32>(0.18000000715255737f, 0.15999999642372131f, 0.15000000596046448f) * vec3<f32>(0.69999998807907104f), mix(vec3<f32>(0.55000001192092896f, 0.62000000476837158f, 0.72000002861022949f), vec3<f32>(0.090000003576278687f, 0.15999999642372131f, 0.34999999403953552f), vec3<f32>(pow(clamp(_S189, 0.0f, 1.0f), 0.69999998807907104f))), vec3<f32>(clamp(_S189 * 0.5f + 0.5f, 0.0f, 1.0f)));
}

fn ambient_split_sum_0( irradiance_0 : vec3<f32>,  reflection_0 : vec3<f32>,  albedo_11 : vec3<f32>,  metallic_10 : f32,  reflectance_10 : vec4<f32>,  energy_12 : vec2<f32>) -> vec3<f32>
{
    var specularAlbedo_0 : vec3<f32> = specular_albedo_0(energy_12, reflectance_10);
    return saturate(vec3<f32>(1.0f) - specularAlbedo_0) * vec3<f32>((1.0f - metallic_10)) * albedo_11 * irradiance_0 + reflection_0 * specularAlbedo_0;
}

fn sky_ambient_0( baked_1 : bool,  sky_yaw_0 : f32,  ground_0 : vec3<f32>,  n_10 : vec3<f32>,  v_17 : vec3<f32>,  albedo_12 : vec3<f32>,  metallic_11 : f32,  roughness_16 : f32,  reflectance_11 : vec4<f32>,  surfaceEnergy_0 : vec2<f32>,  seen_1 : SkySeen_0) -> vec3<f32>
{
    var r_4 : vec3<f32> = reflect(- v_17, n_10);
    var down_2 : f32 = share_below_horizon_0(n_10.y, 1.0f);
    var aside_1 : f32 = share_below_horizon_0(r_4.y, roughness_16);
    var lit_2 : vec3<f32>;
    var irradiance_1 : vec3<f32>;
    var reflection_1 : vec3<f32>;
    var energy_13 : vec2<f32>;
    if(baked_1)
    {
        var _S190 : vec2<f32> = TracerAmbientMaps_energy_0(max(dot(n_10, v_17), 0.0f), roughness_16);
        var _S191 : vec3<f32> = TracerAmbientMaps_irradiance_0(turn_about_up_0(n_10, sky_yaw_0));
        var _S192 : vec3<f32> = TracerAmbientMaps_reflection_0(turn_about_up_0(r_4, sky_yaw_0), roughness_16);
        if((all(((ground_0 <= vec3<f32>(0.0f))))))
        {
            var irradiance_2 : vec3<f32> = _S191 * vec3<f32>(mix(seen_1.diffuse_0.x, seen_1.diffuse_0.y, down_2));
            var reflection_2 : vec3<f32> = _S192 * vec3<f32>(mix(seen_1.mirror_1.x, seen_1.mirror_1.y, aside_1));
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
            var _S193 : vec3<f32> = _S191 * vec3<f32>(seen_1.diffuse_0.x) + ground_0 * vec3<f32>((down_2 * seen_1.diffuse_0.y));
            var _S194 : vec3<f32> = _S192 * vec3<f32>(seen_1.mirror_1.x) + ground_0 * vec3<f32>((aside_1 * seen_1.mirror_1.y));
            lit_2 = ground_0;
            irradiance_1 = _S193;
            reflection_1 = _S194;
        }
        energy_13 = _S190;
    }
    else
    {
        var irradiance_3 : vec3<f32> = hemisphere_irradiance_0(n_10) * vec3<f32>(mix(seen_1.diffuse_0.x, seen_1.diffuse_0.y, down_2));
        var _S195 : vec3<f32> = mix(sky_gradient_0(r_4) * vec3<f32>(mix(seen_1.mirror_1.x, seen_1.mirror_1.y, aside_1)), irradiance_3, vec3<f32>((roughness_16 * roughness_16)));
        lit_2 = hemisphere_irradiance_0(vec3<f32>(0.0f, -1.0f, 0.0f));
        energy_13 = surfaceEnergy_0;
        irradiance_1 = irradiance_3;
        reflection_1 = _S195;
    }
    return ambient_split_sum_0(irradiance_1 + lit_2 * vec3<f32>(seen_1.diffuse_0.z), reflection_1 + lit_2 * vec3<f32>(seen_1.mirror_1.z), albedo_12, metallic_11, reflectance_11, energy_13);
}

fn sky_all_seen_0() -> SkySeen_0
{
    var seen_2 : SkySeen_0;
    const _S196 : vec3<f32> = vec3<f32>(1.0f, 1.0f, 0.0f);
    seen_2.diffuse_0 = _S196;
    seen_2.mirror_1 = _S196;
    return seen_2;
}

fn TracerSkyVisibility_texel_0( place_2 : vec3<f32>) -> vec4<f32>
{
    return (textureSampleLevel((tracerSkyVisibility_0), (tracerIblSampler_0), (place_2), (0.0f)));
}

fn sky_mean_height_0( height_4 : f32) -> f32
{
    return mix(0.42441320419311523f, 0.66666668653488159f, height_4 * height_4);
}

fn sky_shares_0( sky_4 : vec4<f32>,  ground_1 : vec4<f32>,  lit_3 : vec4<f32>,  toward_0 : vec3<f32>,  high_0 : f32,  reach_1 : f32) -> vec3<f32>
{
    var half_moments_0 : vec4<f32> = vec4<f32>(1.0f, reach_1 * toward_0.x, 2.0f * (high_0 - 0.5f), reach_1 * toward_0.z);
    return saturate(vec3<f32>(dot(sky_4, half_moments_0), dot(ground_1, half_moments_0), dot(lit_3, vec4<f32>(1.0f, vec3<f32>(reach_1) * toward_0)))) * vec3<f32>(1.0f, 1.0f, 3.3333332538604736f);
}

fn sky_seen_0( grid_0 : ptr<function, SkyVisibilityGrid_std140_0>,  position_17 : vec3<f32>,  n_11 : vec3<f32>,  v_18 : vec3<f32>,  roughness_17 : f32) -> SkySeen_0
{
    var _S197 : vec4<f32> = (*grid_0).extent_cell_0;
    var cell_1 : f32 = (*grid_0).extent_cell_0.w;
    if((cell_1 <= 0.0f))
    {
        return sky_all_seen_0();
    }
    var extent_0 : vec3<f32> = _S197.xyz;
    var _S198 : f32 = extent_0.z;
    var turn_0 : mat3x3<f32> = mat3x3<f32>((*grid_0).across_1.xyz * vec3<f32>(extent_0.x), (*grid_0).up_0.xyz * vec3<f32>(extent_0.y), (*grid_0).along_0.xyz * vec3<f32>(_S198));
    var normal_9 : vec3<f32> = normalize((((n_11) * (turn_0))));
    var mirror_2 : vec3<f32> = normalize((((reflect(- v_18, n_11)) * (turn_0))));
    var at_2 : vec4<f32> = vec4<f32>(position_17, 1.0f);
    var _S199 : f32 = 0.5f * cell_1;
    var _S200 : vec3<f32> = vec3<f32>(dot((*grid_0).across_1, at_2), dot((*grid_0).up_0, at_2), dot((*grid_0).along_0, at_2)) + normal_9 * (vec3<f32>(_S199) / extent_0);
    var place_3 : vec3<f32> = _S200;
    var rim_0 : f32 = _S199 / _S198;
    place_3[i32(2)] = clamp(_S200.z, rim_0, 1.0f - rim_0);
    var _S201 : vec4<f32> = TracerSkyVisibility_texel_0(vec3<f32>(place_3.xy, place_3.z / 3.0f));
    var _S202 : vec4<f32> = TracerSkyVisibility_texel_0(vec3<f32>(place_3.xy, (place_3.z + 1.0f) / 3.0f));
    var _S203 : vec4<f32> = TracerSkyVisibility_texel_0(vec3<f32>(place_3.xy, (place_3.z + 2.0f) / 3.0f));
    var seen_3 : SkySeen_0;
    seen_3.diffuse_0 = sky_shares_0(_S201, _S202, _S203, normal_9, sky_mean_height_0(normal_9.y), 0.66666668653488159f);
    var _S204 : f32 = mirror_2.y;
    seen_3.mirror_1 = sky_shares_0(_S201, _S202, _S203, mirror_2, mix(abs(_S204), sky_mean_height_0(_S204), roughness_17), mix(1.0f, 0.66666668653488159f, roughness_17));
    return seen_3;
}

fn tile_pixel_0( thread_0 : vec2<u32>,  pixel_0 : ptr<function, vec2<u32>>) -> bool
{
    (*pixel_0) = traceTile_0.rect_0.xy + thread_0;
    var _S205 : bool;
    if(((thread_0.x) < (traceTile_0.rect_0.z)))
    {
        _S205 = ((thread_0.y) < (traceTile_0.rect_0.w));
    }
    else
    {
        _S205 = false;
    }
    return _S205;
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
    var ray_10 : CameraRay_0;
    var _S206 : vec3<f32> = near_0.xyz / vec3<f32>(near_0.w);
    ray_10.origin_9 = _S206;
    var span_0 : vec3<f32> = far_0.xyz / vec3<f32>(far_0.w) - _S206;
    ray_10.direction_11 = normalize(span_0);
    ray_10.length_0 = length(span_0);
    return ray_10;
}

fn camera_ray_through_pixel_0( clip_to_world_1 : mat4x4<f32>,  pixel_1 : vec2<f32>,  size_1 : vec2<f32>) -> CameraRay_0
{
    return camera_ray_0(clip_to_world_1, fullscreen_uv_to_ndc_0(pixel_1 / size_1));
}

fn pixel_ray_0( pixel_2 : vec2<f32>) -> TraceRay_0
{
    var camera_1 : CameraRay_0 = camera_ray_through_pixel_0(mat4x4<f32>(traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(3)]), pixel_2, vec2<f32>(traceFrame_0.size_0.xy));
    var ray_11 : TraceRay_0;
    ray_11.origin_0 = camera_1.origin_9;
    ray_11.tmin_0 = 0.0f;
    ray_11.direction_1 = camera_1.direction_11;
    ray_11.tmax_0 = camera_1.length_0;
    return ray_11;
}

fn bayer_rank_0( pixel_3 : vec2<u32>) -> u32
{
    var y_1 : u32 = ((pixel_3.y) & (u32(7)));
    var v_19 : u32 = ((((pixel_3.x) & (u32(7)))) ^ (y_1));
    return (((((((((((((v_19 & (u32(1)))) << (u32(5)))) | (((((y_1 & (u32(1)))) << (u32(4))))))) | (((((v_19 & (u32(2)))) << (u32(2))))))) | (((((y_1 & (u32(2)))) << (u32(1))))))) | (((((v_19 & (u32(4)))) >> (u32(1))))))) | (((((y_1 & (u32(4)))) >> (u32(2))))));
}

fn sun_ray_count_0( tan_radius_3 : f32) -> u32
{
    var _S207 : u32;
    if((tan_radius_3 > 0.0f))
    {
        _S207 = u32(16);
    }
    else
    {
        _S207 = u32(1);
    }
    return _S207;
}

fn sun_ray_point_0( index_8 : u32,  turn_1 : f32) -> vec2<f32>
{
    if((index_8 < u32(4)))
    {
        return unit_disk_point_0(vec2<f32>(0.875f, (f32(index_8) + turn_1) / 4.0f));
    }
    var inner_0 : f32 = f32(index_8 - u32(4));
    return unit_disk_point_0(vec2<f32>((inner_0 + 0.5f) / 16.0f, fract(inner_0 * 0.6180340051651001f + turn_1)));
}

fn sun_rays_agree_0( traced_0 : u32,  lit_4 : u32) -> bool
{
    var _S208 : bool;
    if(traced_0 == u32(5))
    {
        if(lit_4 == u32(0))
        {
            _S208 = true;
        }
        else
        {
            _S208 = lit_4 == traced_0;
        }
    }
    else
    {
        _S208 = false;
    }
    return _S208;
}

fn direct_light_0( s_15 : TracedSurface_0,  v_20 : vec3<f32>,  energy_14 : vec2<f32>,  turn_2 : f32) -> vec3<f32>
{
    var _S209 : f32 = traceFrame_0.sky_turn_0.y;
    var _S210 : LightSample_0 = sun_light_sample_0(s_15, v_20, energy_14, traceFrame_0.light_dir_0.xyz);
    var _S211 : vec3<f32> = vec3<f32>(0.0f);
    var _S212 : u32;
    if((any((((_S210.radiance_0) > _S211)))))
    {
        _S212 = sun_ray_count_0(_S209);
    }
    else
    {
        _S212 = u32(0);
    }
    var _S213 : vec3<f32> = vec3<f32>(0.0f);
    var i_3 : u32 = u32(0);
    var lit_5 : vec3<f32> = _S213;
    var traced_1 : u32 = u32(0);
    var sunlit_1 : u32 = u32(0);
    loop
    {
        if((i_3 < (_S212 + traceFrame_0.lights_0.x)))
        {
        }
        else
        {
            break;
        }
        var light_7 : LightSample_0 = _S210;
        var _S214 : bool = (i_3 >= _S212);
        if(_S214)
        {
            var _S215 : u32 = (i_3 - _S212) * u32(4);
            light_7 = punctual_sample_0(s_15, v_20, energy_14, unpack_punctual_light_0(tracerLights_0[_S215], tracerLights_0[_S215 + u32(1)], tracerLights_0[_S215 + u32(2)], tracerLights_0[_S215 + u32(3)]));
        }
        else
        {
            if((_S209 > 0.0f))
            {
                light_7.l_0 = sun_disk_direction_0(_S210.l_0, _S209, sun_ray_point_0(i_3, turn_2));
            }
        }
        var _S216 : vec3<f32> = shadowed_0(s_15, light_7);
        var i_4 : u32;
        if(_S214)
        {
            var lit_6 : vec3<f32> = lit_5 + _S216;
            i_4 = i_3;
            lit_5 = lit_6;
            i_3 = i_4 + u32(1);
            continue;
        }
        var traced_2 : u32 = traced_1 + u32(1);
        var _S217 : u32;
        if((any(((_S216 > _S211)))))
        {
            _S217 = u32(1);
        }
        else
        {
            _S217 = u32(0);
        }
        var sunlit_2 : u32 = sunlit_1 + _S217;
        if(sun_rays_agree_0(traced_2, sunlit_2))
        {
            i_4 = _S212 - u32(1);
        }
        else
        {
            i_4 = i_3;
        }
        traced_1 = traced_2;
        sunlit_1 = sunlit_2;
        i_3 = i_4 + u32(1);
    }
    return lit_5 + _S210.radiance_0 * vec3<f32>((f32(sunlit_1) / f32(max(traced_1, u32(1)))));
}

fn cloud_corner_share_0( corner_2 : vec2<f32>,  height_5 : f32) -> f32
{
    var reach_2 : vec2<f32> = sqrt(corner_2 * corner_2 + vec2<f32>((height_5 * height_5)));
    var slope_0 : vec2<f32> = corner_2 / reach_2;
    return (slope_0.x * atan(corner_2.y / reach_2.x) + slope_0.y * atan(corner_2.x / reach_2.y)) / 6.2831854820251465f;
}

fn cloud_ambient_transmittance_0( cloud_6 : Clouds_0,  toLight_5 : vec3<f32>,  position_18 : vec3<f32>,  n_12 : vec3<f32>) -> f32
{
    var centre_2 : vec3<f32> = cloud_6.offset_0 - position_18;
    var _S218 : bool = (all((((abs(centre_2)) < (cloud_6.radius_0)))));
    var _S219 : f32 = 0.0099999997764825821f * min(min(cloud_6.radius_0.x, cloud_6.radius_0.y), cloud_6.radius_0.z);
    var face_0 : i32 = i32(0);
    var lost_0 : f32 = 0.0f;
    loop
    {
        if((face_0 < i32(6)))
        {
        }
        else
        {
            break;
        }
        var axis_2 : i32 = face_0 / i32(2);
        var across_3 : i32 = (axis_2 + i32(1)) % i32(3);
        var along_2 : i32 = (axis_2 + i32(2)) % i32(3);
        var side_0 : f32;
        if((face_0 % i32(2)) == i32(0))
        {
            side_0 = 1.0f;
        }
        else
        {
            side_0 = -1.0f;
        }
        var _S220 : f32 = side_0 * centre_2[axis_2];
        var _S221 : f32;
        if(_S218)
        {
            _S221 = cloud_6.radius_0[axis_2];
        }
        else
        {
            _S221 = - cloud_6.radius_0[axis_2];
        }
        var distance_9 : f32 = _S220 + _S221;
        if((distance_9 <= 0.0f))
        {
            face_0 = face_0 + i32(1);
            continue;
        }
        var _S222 : f32 = max(distance_9, _S219);
        var middle_1 : vec2<f32> = vec2<f32>(centre_2[across_3], centre_2[along_2]);
        var half_0 : vec2<f32> = vec2<f32>(cloud_6.radius_0[across_3], cloud_6.radius_0[along_2]);
        var lo_2 : vec2<f32> = middle_1 - half_0;
        var hi_2 : vec2<f32> = middle_1 + half_0;
        var share_1 : f32 = cloud_corner_share_0(hi_2, _S222) - cloud_corner_share_0(vec2<f32>(lo_2.x, hi_2.y), _S222) - cloud_corner_share_0(vec2<f32>(hi_2.x, lo_2.y), _S222) + cloud_corner_share_0(lo_2, _S222);
        var _S223 : vec2<f32> = vec2<f32>(_S222);
        var _S224 : vec2<f32> = atan(lo_2 / _S223);
        var _S225 : vec2<f32> = atan(hi_2 / _S223);
        var i_5 : i32 = i32(0);
        var seen_4 : f32 = 0.0f;
        var faceLost_0 : f32 = 0.0f;
        loop
        {
            if((i_5 < i32(9)))
            {
            }
            else
            {
                break;
            }
            var slope_1 : vec2<f32> = tan(mix(_S224, _S225, (vec2<f32>(f32(i_5 % i32(3)), f32(i_5 / i32(3))) + vec2<f32>(0.5f)) / vec2<f32>(3.0f)));
            var towards_0 : vec3<f32>;
            towards_0[axis_2] = side_0;
            towards_0[across_3] = slope_1.x;
            towards_0[along_2] = slope_1.y;
            var stretch_1 : vec2<f32> = vec2<f32>(1.0f) + slope_1 * slope_1;
            var reach_3 : f32 = dot(towards_0, towards_0);
            var weight_2 : f32 = stretch_1.x * stretch_1.y / (reach_3 * reach_3);
            var seen_5 : f32 = seen_4 + weight_2;
            var _S226 : f32 = max(dot(n_12, towards_0), 0.0f);
            if((_S226 > 0.0f))
            {
                faceLost_0 = faceLost_0 + weight_2 * _S226 * (1.0f - cloud_sky_transmittance_0(cloud_6, toLight_5, position_18, normalize(towards_0)));
            }
            i_5 = i_5 + i32(1);
            seen_4 = seen_5;
        }
        lost_0 = lost_0 + share_1 * faceLost_0 / seen_4;
        face_0 = face_0 + i32(1);
    }
    return 1.0f - saturate(lost_0);
}

fn traced_ambient_0( s_16 : TracedSurface_0,  v_21 : vec3<f32>,  energy_15 : vec2<f32>) -> vec3<f32>
{
    var _S227 : SkyVisibilityGrid_std140_0 = traceFrame_0.seen_0;
    var _S228 : SkySeen_0 = sky_seen_0(&(_S227), s_16.position_0, s_16.normal_0, v_21, s_16.roughness_0);
    var _S229 : vec3<f32> = sky_ambient_0((traceFrame_0.lights_0.y) != u32(0), traceFrame_0.sky_turn_0.x, traceFrame_0.sky_ground_0.xyz, s_16.normal_0, v_21, s_16.albedo_0, s_16.metallic_0, s_16.roughness_0, hit_reflectance_0(s_16), energy_15, _S228);
    var clouds_0 : f32;
    if(((traceFrame_0.cloud_shadow_gate_0.x) >= 0.5f))
    {
        var _S230 : CloudParams_std140_0 = traceFrame_0.cloud_params_0;
        var _S231 : Clouds_0 = cloud_unpack_0(&(_S230));
        clouds_0 = cloud_ambient_transmittance_0(_S231, traceFrame_0.light_dir_0.xyz, s_16.position_0, s_16.normal_0);
    }
    else
    {
        clouds_0 = 1.0f;
    }
    return vec3<f32>((traceFrame_0.light_radiance_0.w * s_16.occlusion_0 * clouds_0)) * _S229;
}

fn ndc_depth_0( ray_12 : TraceRay_0,  hit_7 : TraceHit_0) -> f32
{
    if((hit_7.instance_0) == u32(4294967295))
    {
        return 0.0f;
    }
    var clip_0 : vec4<f32> = (((vec4<f32>(ray_12.origin_0 + ray_12.direction_1 * vec3<f32>(hit_7.t_2), 1.0f)) * (mat4x4<f32>(traceFrame_0.view_proj_0.data_0[i32(0)][i32(0)], traceFrame_0.view_proj_0.data_0[i32(1)][i32(0)], traceFrame_0.view_proj_0.data_0[i32(2)][i32(0)], traceFrame_0.view_proj_0.data_0[i32(3)][i32(0)], traceFrame_0.view_proj_0.data_0[i32(0)][i32(1)], traceFrame_0.view_proj_0.data_0[i32(1)][i32(1)], traceFrame_0.view_proj_0.data_0[i32(2)][i32(1)], traceFrame_0.view_proj_0.data_0[i32(3)][i32(1)], traceFrame_0.view_proj_0.data_0[i32(0)][i32(2)], traceFrame_0.view_proj_0.data_0[i32(1)][i32(2)], traceFrame_0.view_proj_0.data_0[i32(2)][i32(2)], traceFrame_0.view_proj_0.data_0[i32(3)][i32(2)], traceFrame_0.view_proj_0.data_0[i32(0)][i32(3)], traceFrame_0.view_proj_0.data_0[i32(1)][i32(3)], traceFrame_0.view_proj_0.data_0[i32(2)][i32(3)], traceFrame_0.view_proj_0.data_0[i32(3)][i32(3)]))));
    return saturate(clip_0.z / clip_0.w);
}

fn ray_trace_pixel_0( pixel_4 : vec2<u32>) -> vec4<f32>
{
    var ray_13 : TraceRay_0 = pixel_ray_0(vec2<f32>(pixel_4) + vec2<f32>(0.5f));
    var hit_8 : TraceHit_0 = trace_closest_0(ray_13);
    if((hit_8.instance_0) == u32(4294967295))
    {
        return vec4<f32>(0.0f, 0.0f, 0.0f, 0.0f);
    }
    var s_17 : TracedSurface_0 = shade_hit_0(ray_13, hit_8);
    var color_5 : vec3<f32>;
    if(!s_17.unlit_0)
    {
        var v_22 : vec3<f32> = - ray_13.direction_1;
        var energy_16 : vec2<f32> = ggx_energy_0(dot(s_17.normal_0, v_22), s_17.roughness_0);
        color_5 = direct_light_0(s_17, v_22, energy_16, (f32(bayer_rank_0(pixel_4)) + 0.5f) / 64.0f) + traced_ambient_0(s_17, v_22, energy_16) + s_17.emissive_0;
    }
    else
    {
        color_5 = s_17.albedo_0;
    }
    return vec4<f32>(seen_at_0(fog_unpack_0(), color_5, s_17.position_0), ndc_depth_0(ray_13, hit_8));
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
    var _S232 : bool = tile_pixel_0(id_0.xy, &(pixel_6));
    if(!_S232)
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
    var _S233 : vec3<f32> = vec3<f32>(0.0f);
    d_4.ray_4.origin_8 = _S233;
    d_4.ray_4.tmin_2 = 0.0f;
    d_4.ray_4.direction_7 = vec3<f32>(0.0f, 0.0f, 1.0f);
    d_4.ray_4.tmax_3 = 0.0f;
    d_4.hit_3 = false;
    d_4.position_12 = _S233;
    d_4.albedo_6 = vec3<f32>(1.0f);
    d_4.normal_3 = _S233;
    return d_4;
}

fn TracedSegment_x24init_0( origin_10 : vec3<f32>,  tmin_3 : f32,  direction_12 : vec3<f32>,  tmax_4 : f32) -> TracedSegment_0
{
    var _S234 : TracedSegment_0;
    _S234.origin_8 = origin_10;
    _S234.tmin_2 = tmin_3;
    _S234.direction_7 = direction_12;
    _S234.tmax_3 = tmax_4;
    return _S234;
}

fn camera_segment_0( pixel_7 : vec2<f32>) -> TracedSegment_0
{
    var ray_14 : CameraRay_0 = camera_ray_through_pixel_0(mat4x4<f32>(traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(3)]), pixel_7, vec2<f32>(traceFrame_0.size_0.xy));
    return TracedSegment_x24init_0(ray_14.origin_9, 0.0f, ray_14.direction_11, ray_14.length_0);
}

struct DenoiseSurface_0
{
     position_19 : vec3<f32>,
     normal_10 : vec3<f32>,
     distance_10 : f32,
     hit_9 : bool,
     whole_0 : f32,
};

fn denoise_surface_0( clip_to_world_2 : mat4x4<f32>,  ndc_1 : vec2<f32>,  depth_3 : f32,  normal_11 : vec3<f32>) -> DenoiseSurface_0
{
    var at_3 : vec4<f32> = (((vec4<f32>(ndc_1, depth_3, 1.0f)) * (clip_to_world_2)));
    var o_13 : DenoiseSurface_0;
    var _S235 : f32 = at_3.w;
    o_13.position_19 = at_3.xyz / vec3<f32>(_S235);
    o_13.normal_10 = normal_11;
    o_13.distance_10 = 1.0f / _S235;
    o_13.hit_9 = depth_3 != 0.0f;
    o_13.whole_0 = 1.0f;
    return o_13;
}

struct DenoiseGuide_0
{
     albedo_13 : vec4<f32>,
     normal_12 : vec4<f32>,
};

fn denoise_no_guide_0() -> DenoiseGuide_0
{
    var o_14 : DenoiseGuide_0;
    var _S236 : vec4<f32> = vec4<f32>(0.0f);
    o_14.albedo_13 = _S236;
    o_14.normal_12 = _S236;
    return o_14;
}

fn PathRng_x24init_0( seed_2 : u32,  index_9 : u32,  dimension_1 : u32) -> PathRng_0
{
    var _S237 : PathRng_0;
    _S237.seed_0 = seed_2;
    _S237.index_0 = index_9;
    _S237.dimension_0 = dimension_1;
    return _S237;
}

fn path_rng_seed_0( pixel_index_1 : u32,  stream_0 : u32) -> PathRng_0
{
    return PathRng_x24init_0(mix_bits_0(pixel_index_1), stream_0, u32(0));
}

fn CameraRay_x24init_0( origin_11 : vec3<f32>,  direction_13 : vec3<f32>,  length_1 : f32) -> CameraRay_0
{
    var _S238 : CameraRay_0;
    _S238.origin_9 = origin_11;
    _S238.direction_11 = direction_13;
    _S238.length_0 = length_1;
    return _S238;
}

fn thin_lens_ray_0( clip_to_world_3 : mat4x4<f32>,  pinhole_0 : CameraRay_0,  radius_1 : f32,  focus_0 : f32,  u_7 : vec2<f32>) -> CameraRay_0
{
    var right_0 : vec3<f32> = normalize(camera_ray_0(clip_to_world_3, vec2<f32>(1.0f, 0.0f)).origin_9 - camera_ray_0(clip_to_world_3, vec2<f32>(-1.0f, 0.0f)).origin_9);
    var up_1 : vec3<f32> = normalize(camera_ray_0(clip_to_world_3, vec2<f32>(0.0f, 1.0f)).origin_9 - camera_ray_0(clip_to_world_3, vec2<f32>(0.0f, -1.0f)).origin_9);
    var axis_3 : vec3<f32> = cross(right_0, up_1);
    var at_4 : vec2<f32> = unit_disk_point_0(u_7) * vec2<f32>(radius_1);
    var along_3 : f32 = abs(dot(pinhole_0.direction_11, axis_3));
    var offset_1 : vec3<f32> = right_0 * vec3<f32>(at_4.x) + up_1 * vec3<f32>(at_4.y);
    var ray_15 : CameraRay_0;
    ray_15.origin_9 = pinhole_0.origin_9 + offset_1;
    var _S239 : vec3<f32> = normalize(pinhole_0.direction_11 * vec3<f32>((focus_0 / along_3)) - offset_1);
    ray_15.direction_11 = _S239;
    ray_15.length_0 = pinhole_0.length_0 * along_3 / abs(dot(_S239, axis_3));
    return ray_15;
}

fn trace_pixel_path_0( pixel_8 : vec2<u32>,  rng_9 : ptr<function, PathRng_0>,  depth_4 : ptr<function, PathDepth_0>) -> vec3<f32>
{
    var jitter_0 : vec2<f32> = rng_next_pair_0(&((*rng_9)));
    var camera_2 : TracedSegment_0 = camera_segment_0(vec2<f32>(pixel_8) + jitter_0);
    var lens_0 : vec2<f32> = traceFrame_0.cloud_shadow_gate_0.yz;
    var _S240 : f32 = lens_0.x;
    if((_S240 > 0.0f))
    {
        var ray_16 : CameraRay_0 = CameraRay_x24init_0(camera_2.origin_8, camera_2.direction_7, camera_2.tmax_3);
        var _S241 : mat4x4<f32> = mat4x4<f32>(traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(3)]);
        var _S242 : f32 = lens_0.y;
        var _S243 : vec2<f32> = rng_next_pair_0(&((*rng_9)));
        var ray_17 : CameraRay_0 = thin_lens_ray_0(_S241, ray_16, _S240, _S242, _S243);
        camera_2.origin_8 = ray_17.origin_9;
        camera_2.direction_7 = ray_17.direction_11;
        camera_2.tmax_3 = ray_17.length_0;
    }
    var _S244 : vec3<f32> = trace_path_0(camera_2, traceFrame_0.size_0.z, &((*rng_9)), &((*depth_4)));
    return _S244;
}

fn clamp_sample_0( radiance_9 : vec3<f32>,  limit_0 : f32) -> vec3<f32>
{
    var _S245 : f32 = max(radiance_9.x, max(radiance_9.y, radiance_9.z));
    var _S246 : bool;
    if((limit_0 > 0.0f))
    {
        _S246 = (_S245 > limit_0);
    }
    else
    {
        _S246 = false;
    }
    var _S247 : vec3<f32>;
    if(_S246)
    {
        _S247 = radiance_9 * vec3<f32>((limit_0 / _S245));
    }
    else
    {
        _S247 = radiance_9;
    }
    return _S247;
}

fn denoise_light_0( radiance_10 : vec3<f32>,  albedo_14 : vec3<f32>) -> vec3<f32>
{
    return radiance_10 / max(albedo_14, vec3<f32>(0.019999999552965164f));
}

fn denoise_luma_0( light_8 : vec3<f32>) -> f32
{
    return dot(light_8, vec3<f32>(0.2125999927520752f, 0.71520000696182251f, 0.072200000286102295f));
}

fn denoise_added_0( sum_0 : DenoiseGuide_0,  radiance_11 : vec3<f32>,  albedo_15 : vec3<f32>,  normal_13 : vec3<f32>) -> DenoiseGuide_0
{
    var _S248 : DenoiseGuide_0 = sum_0;
    var luma_0 : f32 = denoise_luma_0(denoise_light_0(radiance_11, albedo_15));
    _S248.albedo_13 = _S248.albedo_13 + vec4<f32>(albedo_15, luma_0 * luma_0);
    _S248.normal_12 = _S248.normal_12 + vec4<f32>(normal_13, luma_0);
    return _S248;
}

fn probe_depth_0( depth_5 : PathDepth_0) -> f32
{
    var clip_1 : vec4<f32> = (((vec4<f32>(depth_5.position_12, 1.0f)) * (mat4x4<f32>(traceFrame_0.view_proj_0.data_0[i32(0)][i32(0)], traceFrame_0.view_proj_0.data_0[i32(1)][i32(0)], traceFrame_0.view_proj_0.data_0[i32(2)][i32(0)], traceFrame_0.view_proj_0.data_0[i32(3)][i32(0)], traceFrame_0.view_proj_0.data_0[i32(0)][i32(1)], traceFrame_0.view_proj_0.data_0[i32(1)][i32(1)], traceFrame_0.view_proj_0.data_0[i32(2)][i32(1)], traceFrame_0.view_proj_0.data_0[i32(3)][i32(1)], traceFrame_0.view_proj_0.data_0[i32(0)][i32(2)], traceFrame_0.view_proj_0.data_0[i32(1)][i32(2)], traceFrame_0.view_proj_0.data_0[i32(2)][i32(2)], traceFrame_0.view_proj_0.data_0[i32(3)][i32(2)], traceFrame_0.view_proj_0.data_0[i32(0)][i32(3)], traceFrame_0.view_proj_0.data_0[i32(1)][i32(3)], traceFrame_0.view_proj_0.data_0[i32(2)][i32(3)], traceFrame_0.view_proj_0.data_0[i32(3)][i32(3)]))));
    var _S249 : f32;
    if(depth_5.hit_3)
    {
        _S249 = saturate(clip_1.z / clip_1.w);
    }
    else
    {
        _S249 = 0.0f;
    }
    return _S249;
}

fn DenoiseGuide_x24init_0( albedo_16 : vec4<f32>,  normal_14 : vec4<f32>) -> DenoiseGuide_0
{
    var _S250 : DenoiseGuide_0;
    _S250.albedo_13 = albedo_16;
    _S250.normal_12 = normal_14;
    return _S250;
}

fn denoise_averaged_0( mean_1 : DenoiseGuide_0,  held_0 : f32,  sum_1 : DenoiseGuide_0,  added_0 : f32) -> DenoiseGuide_0
{
    var _S251 : DenoiseGuide_0 = sum_1;
    if((held_0 > 0.0f))
    {
        var _S252 : vec4<f32> = vec4<f32>(held_0);
        _S251.albedo_13 = _S251.albedo_13 + mean_1.albedo_13 * _S252;
        _S251.normal_12 = _S251.normal_12 + mean_1.normal_12 * _S252;
    }
    var _S253 : vec4<f32> = vec4<f32>((held_0 + added_0));
    _S251.albedo_13 = _S251.albedo_13 / _S253;
    _S251.normal_12 = _S251.normal_12 / _S253;
    return _S251;
}

@compute
@workgroup_size(8, 8, 1)
fn cs_path_trace(@builtin(global_invocation_id) id_1 : vec3<u32>)
{
    var pixel_9 : vec2<u32>;
    var _S254 : bool = tile_pixel_0(id_1.xy, &(pixel_9));
    if(!_S254)
    {
        return;
    }
    var index_10 : u32 = pixel_index_0(pixel_9);
    var probe_0 : PathDepth_0 = no_depth_0();
    var _S255 : bool = (traceTile_0.samples_0.x) == u32(0);
    probe_0.wanted_0 = _S255;
    var _S256 : vec2<f32> = vec2<f32>(0.5f);
    probe_0.ray_4 = camera_segment_0(vec2<f32>(pixel_9) + _S256);
    if(!_S255)
    {
        var middle_2 : DenoiseSurface_0 = denoise_surface_0(mat4x4<f32>(traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(3)]), fullscreen_uv_to_ndc_0((vec2<f32>(pixel_9) + _S256) / vec2<f32>(traceFrame_0.size_0.xy)), traceAccumulation_0[index_10].w, vec3<f32>(0.0f));
        probe_0.hit_3 = middle_2.hit_9;
        probe_0.position_12 = middle_2.position_19;
    }
    var _S257 : vec3<f32> = vec3<f32>(0.0f);
    var _S258 : u32 = max(traceFrame_0.size_0.w, u32(1)) - u32(1) + traceTile_0.samples_0.z;
    var seen_6 : DenoiseGuide_0 = denoise_no_guide_0();
    var i_6 : u32 = u32(0);
    var sum_2 : vec3<f32> = _S257;
    loop
    {
        if((i_6 < (traceTile_0.samples_0.y)))
        {
        }
        else
        {
            break;
        }
        var rng_10 : PathRng_0 = path_rng_seed_0(index_10, _S258 + i_6);
        var _S259 : vec3<f32> = trace_pixel_path_0(pixel_9, &(rng_10), &(probe_0));
        var path_0 : vec3<f32> = clamp_sample_0(hdr_safe_0(_S259), (bitcast<f32>((traceTile_0.samples_0.w))));
        var sum_3 : vec3<f32> = sum_2 + path_0;
        var _S260 : DenoiseGuide_0 = denoise_added_0(seen_6, path_0, probe_0.albedo_6, probe_0.normal_3);
        probe_0.wanted_0 = false;
        var _S261 : u32 = i_6 + u32(1);
        seen_6 = _S260;
        i_6 = _S261;
        sum_2 = sum_3;
    }
    var before_0 : f32 = f32(traceTile_0.samples_0.z);
    var held_1 : vec4<f32> = traceAccumulation_0[index_10];
    var previous_0 : vec3<f32>;
    if(((traceTile_0.samples_0.z) > u32(0)))
    {
        previous_0 = held_1.xyz;
    }
    else
    {
        previous_0 = _S257;
    }
    var depth_6 : f32;
    if((traceTile_0.samples_0.x) == u32(0))
    {
        depth_6 = probe_depth_0(probe_0);
    }
    else
    {
        depth_6 = held_1.w;
    }
    var added_1 : f32 = f32(traceTile_0.samples_0.y);
    traceAccumulation_0[index_10] = vec4<f32>((previous_0 * vec3<f32>(before_0) + sum_2) / vec3<f32>((before_0 + added_1)), depth_6);
    if((traceFrame_0.size_0.w) == u32(0))
    {
        return;
    }
    var pixels_0 : u32 = traceFrame_0.size_0.x * traceFrame_0.size_0.y;
    var _S262 : u32 = index_10 + pixels_0;
    var _S263 : u32 = index_10 + u32(2) * pixels_0;
    var guide_0 : DenoiseGuide_0 = denoise_averaged_0(DenoiseGuide_x24init_0(traceAccumulation_0[_S262], traceAccumulation_0[_S263]), before_0, seen_6, added_1);
    traceAccumulation_0[_S262] = guide_0.albedo_13;
    traceAccumulation_0[_S263] = guide_0.normal_12;
    return;
}

