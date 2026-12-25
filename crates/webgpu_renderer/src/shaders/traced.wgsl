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
     layers_0 : SurfaceLayers_0,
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

fn layers_face_0( layers_1 : SurfaceLayers_0,  n_0 : vec3<f32>,  l_2 : vec3<f32>) -> bool
{
    var _S12 : bool;
    if(((dot(n_0, l_2)) > 0.0f))
    {
        _S12 = true;
    }
    else
    {
        if(((layers_1.coat_0) > 0.0f))
        {
            _S12 = ((dot(layers_1.coat_normal_0, l_2)) > 0.0f);
        }
        else
        {
            _S12 = false;
        }
    }
    return _S12;
}

fn surface_reflectance_0( albedo_1 : vec3<f32>,  metallic_1 : f32,  dielectric_1 : vec4<f32>) -> vec4<f32>
{
    return mix(dielectric_1, vec4<f32>(albedo_1, 1.0f), vec4<f32>(metallic_1));
}

fn hit_reflectance_0( s_0 : TracedSurface_0) -> vec4<f32>
{
    return surface_reflectance_0(s_0.albedo_0, s_0.metallic_0, s_0.dielectric_0);
}

fn stretched_frame_0( n_1 : vec3<f32>,  stretch_1 : vec3<f32>,  direction_1 : vec3<f32>) -> vec3<f32>
{
    return vec3<f32>(dot(direction_1, stretch_1), dot(direction_1, cross(n_1, stretch_1)), dot(direction_1, n_1));
}

fn stretched_roughness_0( direction_2 : vec3<f32>,  alpha_0 : vec2<f32>) -> f32
{
    var _S13 : vec2<f32> = direction_2.xy;
    var squares_0 : vec2<f32> = _S13 * _S13;
    var aside_0 : f32 = squares_0.x + squares_0.y;
    var wide_0 : f32;
    if((aside_0 > 9.999999960041972e-13f))
    {
        wide_0 = dot(alpha_0 * alpha_0, squares_0) / aside_0;
    }
    else
    {
        wide_0 = alpha_0.x * alpha_0.y;
    }
    return sqrt(sqrt(wide_0));
}

fn smith_k_sampled_0( roughness_1 : f32) -> f32
{
    var _S14 : f32 = max(roughness_1, 0.045000001788139343f);
    return _S14 * _S14 / 2.0f;
}

fn smith_k_analytic_0( roughness_2 : f32) -> f32
{
    var r_0 : f32 = max(roughness_2, 0.045000001788139343f) + 1.0f;
    return r_0 * r_0 / 8.0f;
}

fn stretched_masking_0( direction_3 : vec3<f32>,  alpha_1 : vec2<f32>,  sampled_0 : bool) -> f32
{
    var roughness_3 : f32 = stretched_roughness_0(direction_3, alpha_1);
    var k_1 : f32;
    if(sampled_0)
    {
        k_1 = smith_k_sampled_0(roughness_3);
    }
    else
    {
        k_1 = smith_k_analytic_0(roughness_3);
    }
    var _S15 : f32 = max(direction_3.z, 9.9999997473787516e-05f);
    return _S15 / (_S15 * (1.0f - k_1) + k_1);
}

fn stretched_distribution_0( h_0 : vec3<f32>,  alpha_2 : vec2<f32>) -> f32
{
    var slope_0 : vec2<f32> = h_0.xy / alpha_2;
    var _S16 : f32 = h_0.z;
    var d_1 : f32 = dot(slope_0, slope_0) + _S16 * _S16;
    return 1.0f / (3.1415927410125732f * alpha_2.x * alpha_2.y * d_1 * d_1);
}

fn multiscatter_gain_0( energy_0 : vec2<f32>,  reflectance_0 : vec4<f32>) -> vec3<f32>
{
    return vec3<f32>(1.0f) + reflectance_0.xyz * vec3<f32>((1.0f / max(energy_0.x + energy_0.y, 0.0010000000474974513f) - 1.0f));
}

fn fresnel_schlick_0( cos_theta_0 : f32,  reflectance_1 : vec4<f32>) -> vec3<f32>
{
    var _S17 : vec3<f32> = reflectance_1.xyz;
    return _S17 + (vec3<f32>(reflectance_1.w) - _S17) * vec3<f32>(pow(clamp(1.0f - cos_theta_0, 0.0f, 1.0f), 5.0f));
}

fn specular_albedo_0( energy_1 : vec2<f32>,  reflectance_2 : vec4<f32>) -> vec3<f32>
{
    return multiscatter_gain_0(energy_1, reflectance_2) * (reflectance_2.xyz * vec3<f32>(energy_1.x) + vec3<f32>((reflectance_2.w * energy_1.y)));
}

fn lambert_diffuse_0( albedo_2 : vec3<f32>) -> vec3<f32>
{
    return albedo_2 / vec3<f32>(3.1415927410125732f);
}

fn stretched_brdf_0( v_0 : vec3<f32>,  l_3 : vec3<f32>,  albedo_3 : vec3<f32>,  metallic_2 : f32,  alpha_3 : vec2<f32>,  reflectance_3 : vec4<f32>,  radiance_2 : vec3<f32>,  energy_2 : vec2<f32>,  sampled_1 : bool) -> vec3<f32>
{
    var _S18 : f32 = l_3.z;
    if((_S18 <= 0.0f))
    {
        return vec3<f32>(0.0f);
    }
    var h_1 : vec3<f32> = normalize(v_0 + l_3);
    return (saturate(vec3<f32>(1.0f) - specular_albedo_0(energy_2, reflectance_3)) * vec3<f32>((1.0f - metallic_2)) * lambert_diffuse_0(albedo_3) + multiscatter_gain_0(energy_2, reflectance_3) * fresnel_schlick_0(max(dot(h_1, v_0), 0.0f), reflectance_3) * vec3<f32>((stretched_distribution_0(h_1, alpha_3) * (stretched_masking_0(v_0, alpha_3, sampled_1) * stretched_masking_0(l_3, alpha_3, sampled_1)) / max(4.0f * max(v_0.z, 9.9999997473787516e-05f) * _S18, 9.99999997475242708e-07f)))) * radiance_2 * vec3<f32>(_S18);
}

fn distribution_ggx_0( n_dot_h_0 : f32,  roughness_4 : f32) -> f32
{
    var _S19 : f32 = max(roughness_4, 0.045000001788139343f);
    var a_1 : f32 = _S19 * _S19;
    var a2_0 : f32 = a_1 * a_1;
    var denom_0 : f32 = n_dot_h_0 * n_dot_h_0 * (a2_0 - 1.0f) + 1.0f;
    return a2_0 / (3.1415927410125732f * max(denom_0 * denom_0, 9.99999968265522539e-21f));
}

fn geometry_smith_k_0( n_dot_v_0 : f32,  n_dot_l_0 : f32,  k_2 : f32) -> f32
{
    var _S20 : f32 = 1.0f - k_2;
    return n_dot_v_0 / max(n_dot_v_0 * _S20 + k_2, 9.99999997475242708e-07f) * (n_dot_l_0 / max(n_dot_l_0 * _S20 + k_2, 9.99999997475242708e-07f));
}

fn ggx_single_scatter_0( n_dot_v_1 : f32,  n_dot_l_1 : f32,  n_dot_h_1 : f32,  h_dot_v_0 : f32,  roughness_5 : f32,  reflectance_4 : vec4<f32>,  k_3 : f32) -> vec3<f32>
{
    return vec3<f32>((distribution_ggx_0(n_dot_h_1, roughness_5) * geometry_smith_k_0(n_dot_v_1, n_dot_l_1, k_3))) * fresnel_schlick_0(h_dot_v_0, reflectance_4) / vec3<f32>(max(4.0f * n_dot_v_1 * n_dot_l_1, 9.99999997475242708e-07f));
}

fn brdf_smith_k_0( n_2 : vec3<f32>,  v_1 : vec3<f32>,  l_4 : vec3<f32>,  albedo_4 : vec3<f32>,  metallic_3 : f32,  roughness_6 : f32,  reflectance_5 : vec4<f32>,  radiance_3 : vec3<f32>,  k_4 : f32,  energy_3 : vec2<f32>) -> vec3<f32>
{
    var h_2 : vec3<f32> = normalize(l_4 + v_1);
    var _S21 : f32 = max(dot(n_2, l_4), 0.0f);
    return (saturate(vec3<f32>(1.0f) - specular_albedo_0(energy_3, reflectance_5)) * vec3<f32>((1.0f - metallic_3)) * lambert_diffuse_0(albedo_4) + multiscatter_gain_0(energy_3, reflectance_5) * ggx_single_scatter_0(max(dot(n_2, v_1), 9.9999997473787516e-05f), _S21, max(dot(n_2, h_2), 0.0f), max(dot(h_2, v_1), 0.0f), max(roughness_6, 0.045000001788139343f), reflectance_5, k_4)) * radiance_3 * vec3<f32>(_S21);
}

fn base_brdf_0( n_3 : vec3<f32>,  v_2 : vec3<f32>,  l_5 : vec3<f32>,  albedo_5 : vec3<f32>,  metallic_4 : f32,  roughness_7 : f32,  reflectance_6 : vec4<f32>,  radiance_4 : vec3<f32>,  energy_4 : vec2<f32>,  layers_2 : SurfaceLayers_0,  sampled_2 : bool) -> vec3<f32>
{
    if(((layers_2.anisotropy_0) > 0.0f))
    {
        return stretched_brdf_0(stretched_frame_0(n_3, layers_2.stretch_0, v_2), stretched_frame_0(n_3, layers_2.stretch_0, l_5), albedo_5, metallic_4, layers_2.stretch_alpha_0, reflectance_6, radiance_4, energy_4, sampled_2);
    }
    var k_5 : f32;
    if(sampled_2)
    {
        k_5 = smith_k_sampled_0(roughness_7);
    }
    else
    {
        k_5 = smith_k_analytic_0(roughness_7);
    }
    return brdf_smith_k_0(n_3, v_2, l_5, albedo_5, metallic_4, roughness_7, reflectance_6, radiance_4, k_5, energy_4);
}

fn has_sheen_0( layers_3 : SurfaceLayers_0) -> bool
{
    return ((max(layers_3.sheen_0.x, max(layers_3.sheen_0.y, layers_3.sheen_0.z))) > 0.0f);
}

fn sheen_hiding_0( cosine_0 : f32,  roughness_8 : f32) -> f32
{
    var smoothness_0 : f32 = 1.0f - roughness_8 * roughness_8;
    var t_0 : f32 = smoothness_0 * smoothness_0;
    var a_2 : f32 = mix(21.547300338745117f, 25.324499130249023f, t_0);
    var b_1 : f32 = mix(3.8298699855804443f, 3.324350118637085f, t_0);
    var c_1 : f32 = mix(0.19822999835014343f, 0.16800999641418457f, t_0);
    var d_2 : f32 = mix(-1.9775999784469604f, -1.2739299535751343f, t_0);
    var e_0 : f32 = mix(-4.3205399513244629f, -4.8596701622009277f, t_0);
    var x_8 : f32 = clamp(cosine_0, 9.9999997473787516e-05f, 1.0f);
    var _S22 : bool = (x_8 < 0.5f);
    var near_0 : f32;
    if(_S22)
    {
        near_0 = x_8;
    }
    else
    {
        near_0 = 1.0f - x_8;
    }
    var curve_0 : f32 = a_2 / (1.0f + b_1 * pow(max(near_0, 1.00000001168609742e-07f), c_1)) + d_2 * near_0 + e_0;
    if(_S22)
    {
        return exp(curve_0);
    }
    return exp(2.0f * (a_2 / (1.0f + b_1 * pow(0.5f, c_1)) + d_2 * 0.5f + e_0) - curve_0);
}

fn sheen_distribution_0( n_dot_h_2 : f32,  roughness_9 : f32) -> f32
{
    var power_0 : f32 = 1.0f / (roughness_9 * roughness_9);
    return (2.0f + power_0) * pow(max(1.0f - n_dot_h_2 * n_dot_h_2, 1.00000001168609742e-07f), 0.5f * power_0) / 6.2831854820251465f;
}

fn sheen_lobe_0( n_4 : vec3<f32>,  v_3 : vec3<f32>,  l_6 : vec3<f32>,  roughness_10 : f32) -> f32
{
    var n_dot_l_2 : f32 = dot(n_4, l_6);
    if((n_dot_l_2 <= 0.0f))
    {
        return 0.0f;
    }
    var _S23 : f32 = max(dot(n_4, v_3), 9.9999997473787516e-05f);
    return sheen_distribution_0(saturate(dot(n_4, normalize(v_3 + l_6))), roughness_10) / ((1.0f + sheen_hiding_0(_S23, roughness_10) + sheen_hiding_0(n_dot_l_2, roughness_10)) * 4.0f * _S23);
}

fn sheen_albedo_0( layers_4 : SurfaceLayers_0) -> vec3<f32>
{
    return layers_4.sheen_0 * vec3<f32>(min(layers_4.sheen_seen_0, 1.0f));
}

fn sheen_transmission_0( layers_5 : SurfaceLayers_0) -> f32
{
    var kept_0 : vec3<f32> = sheen_albedo_0(layers_5);
    return 1.0f - max(kept_0.x, max(kept_0.y, kept_0.z));
}

fn coat_albedo_0( layers_6 : SurfaceLayers_0) -> f32
{
    return layers_6.coat_0 * specular_albedo_0(layers_6.coat_energy_0, vec4<f32>(0.039999999105930328f, 0.039999999105930328f, 0.039999999105930328f, 1.0f)).x;
}

fn coat_transmission_0( layers_7 : SurfaceLayers_0) -> f32
{
    return 1.0f - coat_albedo_0(layers_7);
}

fn layered_brdf_0( n_5 : vec3<f32>,  v_4 : vec3<f32>,  l_7 : vec3<f32>,  albedo_6 : vec3<f32>,  metallic_5 : f32,  roughness_11 : f32,  reflectance_7 : vec4<f32>,  radiance_5 : vec3<f32>,  energy_5 : vec2<f32>,  layers_8 : SurfaceLayers_0,  sampled_3 : bool) -> vec3<f32>
{
    var below_0 : vec3<f32> = base_brdf_0(n_5, v_4, l_7, albedo_6, metallic_5, roughness_11, reflectance_7, radiance_5, energy_5, layers_8, sampled_3);
    var below_1 : vec3<f32>;
    if(has_sheen_0(layers_8))
    {
        below_1 = below_0 * vec3<f32>(sheen_transmission_0(layers_8)) + layers_8.sheen_0 * radiance_5 * vec3<f32>((sheen_lobe_0(n_5, v_4, l_7, layers_8.sheen_roughness_0) / max(layers_8.sheen_seen_0, 1.0f)));
    }
    else
    {
        below_1 = below_0;
    }
    if(((layers_8.coat_0) <= 0.0f))
    {
        return below_1;
    }
    var coat_k_0 : f32;
    if(sampled_3)
    {
        coat_k_0 = smith_k_sampled_0(layers_8.coat_roughness_0);
    }
    else
    {
        coat_k_0 = smith_k_analytic_0(layers_8.coat_roughness_0);
    }
    return below_1 * vec3<f32>(coat_transmission_0(layers_8)) + brdf_smith_k_0(layers_8.coat_normal_0, v_4, l_7, vec3<f32>(0.0f), 0.0f, layers_8.coat_roughness_0, vec4<f32>(0.039999999105930328f, 0.039999999105930328f, 0.039999999105930328f, 1.0f), radiance_5, coat_k_0, layers_8.coat_energy_0) * vec3<f32>(layers_8.coat_0);
}

fn layered_direct_0( n_6 : vec3<f32>,  v_5 : vec3<f32>,  l_8 : vec3<f32>,  albedo_7 : vec3<f32>,  metallic_6 : f32,  roughness_12 : f32,  reflectance_8 : vec4<f32>,  radiance_6 : vec3<f32>,  energy_6 : vec2<f32>,  layers_9 : SurfaceLayers_0) -> vec3<f32>
{
    return layered_brdf_0(n_6, v_5, l_8, albedo_7, metallic_6, roughness_12, reflectance_8, radiance_6, energy_6, layers_9, false);
}

fn punctual_sample_0( s_1 : TracedSurface_0,  v_6 : vec3<f32>,  energy_7 : vec2<f32>,  light_2 : PunctualLight_0) -> LightSample_0
{
    var o_1 : LightSample_0;
    o_1.radiance_0 = vec3<f32>(0.0f);
    o_1.l_0 = vec3<f32>(0.0f, 1.0f, 0.0f);
    o_1.distance_0 = 0.0f;
    var o_2 : LightSample_0 = o_1;
    var incidence_0 : PunctualIncidence_0 = punctual_incidence_0(light_2, s_1.position_0);
    o_2.l_0 = incidence_0.l_1;
    o_2.distance_0 = incidence_0.distance_1 * 0.99989998340606689f;
    var _S24 : bool;
    if(((incidence_0.attenuation_0) <= 0.0f))
    {
        _S24 = true;
    }
    else
    {
        _S24 = !layers_face_0(s_1.layers_0, s_1.normal_0, incidence_0.l_1);
    }
    if(_S24)
    {
        return o_2;
    }
    o_2.radiance_0 = layered_direct_0(s_1.normal_0, v_6, incidence_0.l_1, s_1.albedo_0, s_1.metallic_0, s_1.roughness_0, hit_reflectance_0(s_1), light_2.radiance_1 * vec3<f32>(incidence_0.attenuation_0), energy_7, s_1.layers_0);
    return o_2;
}

fn picked_punctual_sample_0( s_2 : TracedSurface_0,  v_7 : vec3<f32>,  energy_8 : vec2<f32>,  rng_2 : ptr<function, PathRng_0>) -> LightSample_0
{
    const _S25 : vec3<f32> = vec3<f32>(0.2125999927520752f, 0.71520000696182251f, 0.072200000286102295f);
    var o_3 : LightSample_0;
    o_3.radiance_0 = vec3<f32>(0.0f);
    o_3.l_0 = vec3<f32>(0.0f, 1.0f, 0.0f);
    o_3.distance_0 = 0.0f;
    var picked_0 : LightSample_0 = o_3;
    var _S26 : u32 = traceFrame_0.lights_0.x;
    if(_S26 == u32(0))
    {
        return picked_0;
    }
    var _S27 : u32 = min(_S26, u32(16));
    var _S28 : vec2<f32> = rng_next_pair_0(&((*rng_2)));
    var u_0 : vec2<f32> = _S28;
    var chosen_0 : f32 = 1.0f;
    var i_0 : u32 = u32(0);
    var total_0 : f32 = 0.0f;
    loop
    {
        if((i_0 < _S27))
        {
        }
        else
        {
            break;
        }
        var first_0 : u32 = i_0 * _S26 / _S27;
        var _S29 : u32 = i_0 + u32(1);
        var _S30 : u32 = _S29 * _S26 / _S27;
        var stretch_2 : u32 = _S30 - first_0;
        var _S31 : f32 = f32(stretch_2);
        var _S32 : u32 = (first_0 + min(u32(u_0.y * _S31), stretch_2 - u32(1))) * u32(4);
        var light_3 : LightSample_0 = punctual_sample_0(s_2, v_7, energy_8, unpack_punctual_light_0(tracerLights_0[_S32], tracerLights_0[_S32 + u32(1)], tracerLights_0[_S32 + u32(2)], tracerLights_0[_S32 + u32(3)]));
        var _S33 : vec3<f32> = light_3.radiance_0 * vec3<f32>(_S31);
        light_3.radiance_0 = _S33;
        var weight_0 : f32 = dot(_S33, _S25);
        if((weight_0 <= 0.0f))
        {
            i_0 = _S29;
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
        i_0 = _S29;
    }
    picked_0.radiance_0 = picked_0.radiance_0 * vec3<f32>((total_0 / chosen_0));
    return picked_0;
}

fn unit_disk_point_0( u_1 : vec2<f32>) -> vec2<f32>
{
    var angle_0 : f32 = 6.2831854820251465f * u_1.y;
    return vec2<f32>(sqrt(u_1.x)) * vec2<f32>(cos(angle_0), sin(angle_0));
}

fn orthonormal_basis_0( n_7 : vec3<f32>,  t_1 : ptr<function, vec3<f32>>,  b_2 : ptr<function, vec3<f32>>)
{
    var _S34 : f32 = n_7.z;
    var s_3 : f32;
    if((_S34 >= 0.0f))
    {
        s_3 = 1.0f;
    }
    else
    {
        s_3 = -1.0f;
    }
    var a_3 : f32 = -1.0f / (s_3 + _S34);
    var _S35 : f32 = n_7.x;
    var _S36 : f32 = n_7.y;
    var c_2 : f32 = _S35 * _S36 * a_3;
    (*t_1) = vec3<f32>(1.0f + s_3 * _S35 * _S35 * a_3, s_3 * c_2, - s_3 * _S35);
    (*b_2) = vec3<f32>(c_2, s_3 + _S36 * _S36 * a_3, - _S36);
    return;
}

fn sun_disk_direction_0( l_9 : vec3<f32>,  tan_radius_0 : f32,  at_1 : vec2<f32>) -> vec3<f32>
{
    var t_2 : vec3<f32>;
    var b_3 : vec3<f32>;
    orthonormal_basis_0(l_9, &(t_2), &(b_3));
    return normalize(l_9 + (t_2 * vec3<f32>(at_1.x) + b_3 * vec3<f32>(at_1.y)) * vec3<f32>(tan_radius_0));
}

fn drawn_sun_direction_0( rng_3 : ptr<function, PathRng_0>) -> vec3<f32>
{
    var _S37 : vec3<f32> = traceFrame_0.light_dir_0.xyz;
    var _S38 : f32 = traceFrame_0.sky_turn_0.y;
    var l_10 : vec3<f32>;
    if((_S38 > 0.0f))
    {
        var _S39 : vec2<f32> = rng_next_pair_0(&((*rng_3)));
        l_10 = sun_disk_direction_0(_S37, _S38, unit_disk_point_0(_S39));
    }
    else
    {
        l_10 = _S37;
    }
    return l_10;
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
    var k_6 : vec3<f32> = abs(m_0) * cloud_1.radius_0;
    var _S40 : vec3<f32> = - (m_0 * (ro_0 - cloud_1.offset_0));
    var t1_0 : vec3<f32> = _S40 - k_6;
    var t2_0 : vec3<f32> = _S40 + k_6;
    var _S41 : f32 = max(max(t1_0.x, t1_0.y), t1_0.z);
    var _S42 : f32 = min(min(t2_0.x, t2_0.y), t2_0.z);
    var _S43 : bool;
    if((_S41 > _S42))
    {
        _S43 = true;
    }
    else
    {
        _S43 = (_S42 < 0.0f);
    }
    if(_S43)
    {
        return false;
    }
    (*oT_0) = vec2<f32>(_S41, _S42);
    return true;
}

struct CloudShadowSpace_0
{
     u_2 : vec3<f32>,
     v_8 : vec3<f32>,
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
    var _S44 : vec3<f32> = normalize(cross(reference_0, toLight_1));
    space_0.u_2 = _S44;
    var _S45 : vec3<f32> = cross(toLight_1, _S44);
    space_0.v_8 = _S45;
    space_0.centre_0 = vec2<f32>(dot(_S44, cloud_2.offset_0), dot(_S45, cloud_2.offset_0));
    space_0.half_extent_0 = vec2<f32>(dot(abs(_S44), cloud_2.radius_0), dot(abs(_S45), cloud_2.radius_0));
    return space_0;
}

fn cloud_shadow_texel_position_0( space_1 : CloudShadowSpace_0,  position_3 : vec3<f32>) -> vec2<f32>
{
    var _S46 : vec2<f32> = vec2<f32>(0.5f);
    return ((vec2<f32>(dot(space_1.u_2, position_3), dot(space_1.v_8, position_3)) - space_1.centre_0) / space_1.half_extent_0 * _S46 + _S46) * vec2<f32>(512.0f) - _S46;
}

fn TracerCloudShadowTexels_optical_depth_0( texel_0 : vec2<i32>) -> f32
{
    var _S47 : vec3<i32> = vec3<i32>(texel_0, i32(0));
    return (textureLoad((tracerCloudShadow_0), ((_S47)).xy, ((_S47)).z).x);
}

fn cloud_shadow_bilinear_0( position_4 : vec2<f32>) -> f32
{
    var base_0 : vec2<f32> = floor(position_4);
    var f_0 : vec2<f32> = position_4 - base_0;
    var _S48 : vec2<i32> = vec2<i32>(base_0);
    var _S49 : vec2<i32> = vec2<i32>(i32(0));
    var _S50 : vec2<i32> = vec2<i32>(i32(511));
    var lo_0 : vec2<i32> = clamp(_S48, _S49, _S50);
    var hi_0 : vec2<i32> = clamp(_S48 + vec2<i32>(i32(1)), _S49, _S50);
    var _S51 : f32 = f_0.x;
    return mix(mix(TracerCloudShadowTexels_optical_depth_0(lo_0), TracerCloudShadowTexels_optical_depth_0(vec2<i32>(hi_0.x, lo_0.y)), _S51), mix(TracerCloudShadowTexels_optical_depth_0(vec2<i32>(lo_0.x, hi_0.y)), TracerCloudShadowTexels_optical_depth_0(hi_0), _S51), f_0.y);
}

fn is_finite_0( x_9 : f32) -> bool
{
    return (((bitcast<u32>((x_9))) & (u32(2139095040)))) != u32(2139095040);
}

fn cloud_sunward_depth_0( cloud_3 : Clouds_0,  toLight_2 : vec3<f32>,  position_5 : vec3<f32>) -> f32
{
    var _S52 : f32 = cloud_shadow_bilinear_0(cloud_shadow_texel_position_0(cloud_shadow_space_0(cloud_3, toLight_2), position_5));
    var _S53 : bool;
    if(is_finite_0(_S52))
    {
        _S53 = (_S52 > 0.0f);
    }
    else
    {
        _S53 = false;
    }
    var _S54 : f32;
    if(_S53)
    {
        _S54 = _S52;
    }
    else
    {
        _S54 = 0.0f;
    }
    return _S54;
}

fn cloud_sun_transmittance_0( cloud_4 : Clouds_0,  toLight_3 : vec3<f32>,  position_6 : vec3<f32>) -> f32
{
    var oT_1 : vec2<f32>;
    var _S55 : bool = box_intersect_0(position_6, toLight_3, cloud_4, &(oT_1));
    if(!_S55)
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

fn sun_sample_0( s_4 : TracedSurface_0,  v_9 : vec3<f32>,  energy_9 : vec2<f32>,  l_11 : vec3<f32>,  radiance_7 : vec3<f32>) -> LightSample_0
{
    var o_4 : LightSample_0;
    o_4.radiance_0 = vec3<f32>(0.0f);
    o_4.l_0 = vec3<f32>(0.0f, 1.0f, 0.0f);
    o_4.distance_0 = 0.0f;
    var o_5 : LightSample_0 = o_4;
    o_5.l_0 = l_11;
    o_5.distance_0 = 10000.0f;
    if(!layers_face_0(s_4.layers_0, s_4.normal_0, l_11))
    {
        return o_5;
    }
    o_5.radiance_0 = layered_direct_0(s_4.normal_0, v_9, l_11, s_4.albedo_0, s_4.metallic_0, s_4.roughness_0, hit_reflectance_0(s_4), radiance_7, energy_9, s_4.layers_0);
    return o_5;
}

fn sun_light_sample_0( s_5 : TracedSurface_0,  v_10 : vec3<f32>,  energy_10 : vec2<f32>,  l_12 : vec3<f32>) -> LightSample_0
{
    var _S56 : f32;
    var _S57 : vec3<f32> = TracerScene_sun_radiance_0();
    loop
    {
        if(((traceFrame_0.cloud_shadow_gate_0.x) < 0.5f))
        {
            _S56 = 1.0f;
            break;
        }
        var _S58 : CloudParams_std140_0 = traceFrame_0.cloud_params_0;
        var _S59 : Clouds_0 = cloud_unpack_0(&(_S58));
        _S56 = cloud_sun_transmittance_0(_S59, traceFrame_0.light_dir_0.xyz, s_5.position_0);
        break;
    }
    return sun_sample_0(s_5, v_10, energy_10, l_12, _S57 * vec3<f32>(_S56));
}

struct TraceRay_0
{
     origin_0 : vec3<f32>,
     tmin_0 : f32,
     direction_4 : vec3<f32>,
     tmax_0 : f32,
};

struct TraceHit_0
{
     t_3 : f32,
     instance_0 : u32,
     triangle_0 : u32,
     barycentrics_0 : vec2<f32>,
};

fn trace_miss_0( tmax_1 : f32) -> TraceHit_0
{
    var hit_0 : TraceHit_0;
    hit_0.t_3 = tmax_1;
    hit_0.instance_0 = u32(4294967295);
    hit_0.triangle_0 = u32(0);
    hit_0.barycentrics_0 = vec2<f32>(0.0f, 0.0f);
    return hit_0;
}

fn TracerBvh_top_root_0() -> u32
{
    var _S60 : u32;
    if((tracerInfo_0.instance_count_0) == u32(0))
    {
        _S60 = u32(4294967295);
    }
    else
    {
        _S60 = tracerInfo_0.tlas_root_0;
    }
    return _S60;
}

fn nudge_0( c_3 : f32) -> f32
{
    var _S61 : f32;
    if(((abs(c_3)) > 1.00000000317107685e-30f))
    {
        _S61 = c_3;
    }
    else
    {
        if((c_3 < 0.0f))
        {
            _S61 = -1.00000000317107685e-30f;
        }
        else
        {
            _S61 = 1.00000000317107685e-30f;
        }
    }
    return _S61;
}

fn safe_inverse_0( d_3 : vec3<f32>) -> vec3<f32>
{
    return vec3<f32>(1.0f / nudge_0(d_3.x), 1.0f / nudge_0(d_3.y), 1.0f / nudge_0(d_3.z));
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
    var a_4 : vec4<f32> = tracerRecords_0[index_3];
    var b_4 : vec4<f32> = tracerNodeMax_0[index_3];
    var node_0 : BvhNode_0;
    node_0.lo_1 = a_4.xyz;
    node_0.first_1 = (bitcast<u32>((a_4.w)));
    node_0.hi_1 = b_4.xyz;
    node_0.count_0 = (bitcast<u32>((b_4.w)));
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
    var _S62 : vec3<f32> = min(t0_0, t1_1);
    var _S63 : vec3<f32> = max(t0_0, t1_1);
    var _S64 : f32 = max(max(_S62.x, _S62.y), max(_S62.z, tmin_1));
    var _S65 : f32;
    if((_S64 <= (min(min(_S63.x, _S63.y), min(_S63.z, tmax_2)) * 1.0000003576278687f)))
    {
        _S65 = _S64;
    }
    else
    {
        _S65 = 3.00000000549775576e+38f;
    }
    return _S65;
}

struct BvhEntry_0
{
     origin_2 : vec3<f32>,
     direction_5 : vec3<f32>,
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
    var h_3 : vec4<f32> = vec4<f32>(p_0, 1.0f);
    return vec3<f32>(dot(rows_0[i32(0)], h_3), dot(rows_0[i32(1)], h_3), dot(rows_0[i32(2)], h_3));
}

fn transform_vector_0( rows_1 : array<vec4<f32>, i32(3)>,  v_11 : vec3<f32>) -> vec3<f32>
{
    return vec3<f32>(dot(rows_1[i32(0)].xyz, v_11), dot(rows_1[i32(1)].xyz, v_11), dot(rows_1[i32(2)].xyz, v_11));
}

fn TracerBvh_enter_0( instance_1 : u32,  ray_0 : TraceRay_0) -> BvhEntry_0
{
    var inst_1 : TraceInstance_0 = load_instance_0(instance_1);
    var entry_0 : BvhEntry_0;
    entry_0.origin_2 = transform_point_0(inst_1.world_to_object_0, ray_0.origin_0);
    entry_0.direction_5 = transform_vector_0(inst_1.world_to_object_0, ray_0.direction_4);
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
    var c_4 : BvhCorners_0;
    c_4.p0_0 = trace_position_0(tri_0.x);
    c_4.p1_0 = trace_position_0(tri_0.y);
    c_4.p2_0 = trace_position_0(tri_0.z);
    c_4.masked_0 = (((tri_0.w) & (u32(2147483648)))) != u32(0);
    return c_4;
}

fn intersect_triangle_0( o_6 : vec3<f32>,  d_4 : vec3<f32>,  p0_1 : vec3<f32>,  p1_1 : vec3<f32>,  p2_1 : vec3<f32>) -> vec3<f32>
{
    var e1_0 : vec3<f32> = p1_1 - p0_1;
    var e2_0 : vec3<f32> = p2_1 - p0_1;
    var p_1 : vec3<f32> = cross(d_4, e2_0);
    var det_0 : f32 = dot(e1_0, p_1);
    const miss_0 : vec3<f32> = vec3<f32>(-1.0f, 0.0f, 0.0f);
    if(det_0 == 0.0f)
    {
        return miss_0;
    }
    var inv_1 : f32 = 1.0f / det_0;
    var s_6 : vec3<f32> = o_6 - p0_1;
    var u_3 : f32 = dot(s_6, p_1) * inv_1;
    var _S66 : bool;
    if((u_3 < 0.0f))
    {
        _S66 = true;
    }
    else
    {
        _S66 = (u_3 > 1.0f);
    }
    if(_S66)
    {
        return miss_0;
    }
    var q_0 : vec3<f32> = cross(s_6, e1_0);
    var v_12 : f32 = dot(d_4, q_0) * inv_1;
    if((v_12 < 0.0f))
    {
        _S66 = true;
    }
    else
    {
        _S66 = ((u_3 + v_12) > 1.0f);
    }
    if(_S66)
    {
        return miss_0;
    }
    return vec3<f32>(dot(e2_0, q_0) * inv_1, u_3, v_12);
}

fn trace_closer_0( t_4 : f32,  instance_2 : u32,  triangle_2 : u32,  best_0 : TraceHit_0) -> bool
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
    if((t_4 < (best_0.t_3)))
    {
        earlier_0 = true;
    }
    else
    {
        if(t_4 == (best_0.t_3))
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
     metallic_7 : f32,
     roughness_13 : f32,
     occlusion_strength_0 : f32,
     normal_scale_0 : f32,
     flags_2 : u32,
     layers_10 : vec3<u32>,
     dielectric_2 : vec4<f32>,
     lobes_0 : vec4<f32>,
     sheen_1 : vec4<f32>,
};

fn load_material_0( index_6 : u32) -> TraceMaterial_0
{
    var base_2 : u32 = tracerInfo_0.material_base_0 + index_6 * u32(17);
    var emissive_2 : vec4<f32> = tracerRecords_0[base_2 + u32(1)];
    var factors_0 : vec4<f32> = tracerRecords_0[base_2 + u32(2)];
    var words_0 : vec4<u32> = (bitcast<vec4<u32>>((tracerRecords_0[base_2 + u32(3)])));
    var m_1 : TraceMaterial_0;
    m_1.base_color_0 = tracerRecords_0[base_2];
    m_1.emissive_1 = emissive_2.xyz;
    m_1.alpha_cutoff_0 = emissive_2.w;
    m_1.metallic_7 = factors_0.x;
    m_1.roughness_13 = factors_0.y;
    m_1.occlusion_strength_0 = factors_0.z;
    m_1.normal_scale_0 = factors_0.w;
    m_1.flags_2 = words_0.x;
    m_1.layers_10 = words_0.yzw;
    var _S67 : u32 = base_2 + u32(17);
    m_1.dielectric_2 = tracerRecords_0[_S67 - u32(3)];
    m_1.lobes_0 = tracerRecords_0[_S67 - u32(2)];
    m_1.sheen_1 = tracerRecords_0[_S67 - u32(1)];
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

fn oct_decode_0( e_1 : vec2<f32>) -> vec3<f32>
{
    var _S68 : f32 = e_1.x;
    var _S69 : f32 = e_1.y;
    var _S70 : f32 = 1.0f - abs(_S68) - abs(_S69);
    var v_13 : vec3<f32> = vec3<f32>(_S68, _S69, _S70);
    var _S71 : f32 = max(- _S70, 0.0f);
    var _S72 : f32;
    if((_S68 >= 0.0f))
    {
        _S72 = - _S71;
    }
    else
    {
        _S72 = _S71;
    }
    v_13[i32(0)] = v_13[i32(0)] + _S72;
    if(((v_13.y) >= 0.0f))
    {
        _S72 = - _S71;
    }
    else
    {
        _S72 = _S71;
    }
    v_13[i32(1)] = v_13[i32(1)] + _S72;
    return normalize(v_13);
}

fn unpack_unorm2_0( bits_2 : u32) -> vec2<f32>
{
    return vec2<f32>(f32((bits_2 & (u32(65535)))), f32((bits_2 >> (u32(16))))) / vec2<f32>(65535.0f);
}

fn load_vertex_0( index_7 : u32) -> TraceVertex_0
{
    var a_5 : vec4<u32> = tracerVertices_0[index_7];
    var b_5 : vec4<u32> = tracerVertexExtras_0[index_7];
    var v_14 : TraceVertex_0;
    v_14.normal_1 = oct_decode_0(unpack_snorm2_0(a_5.x));
    var _S73 : u32 = a_5.y;
    var handedness_0 : f32;
    if(((_S73 & (u32(65536)))) != u32(0))
    {
        handedness_0 = -1.0f;
    }
    else
    {
        handedness_0 = 1.0f;
    }
    v_14.tangent_0 = vec4<f32>(oct_decode_0(unpack_snorm2_0((_S73 & (u32(4294901759))))), handedness_0);
    v_14.uv0_0 = (bitcast<vec2<f32>>((a_5.zw)));
    v_14.uv1_0 = (bitcast<vec2<f32>>((b_5.xy)));
    v_14.color_0 = vec4<f32>(unpack_unorm2_0(b_5.z), unpack_unorm2_0(b_5.w));
    return v_14;
}

fn material_layer_0( m_2 : TraceMaterial_0,  slot_0 : u32) -> u32
{
    var word_1 : u32;
    if((slot_0 < u32(2)))
    {
        word_1 = m_2.layers_10.x;
    }
    else
    {
        if((slot_0 < u32(4)))
        {
            word_1 = m_2.layers_10.y;
        }
        else
        {
            word_1 = m_2.layers_10.z;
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
    var _S74 : vec3<f32> = vec3<f32>(uv_0, 1.0f);
    return vec2<f32>(dot(_S74, row0_0), dot(_S74, row1_0));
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
    var base_3 : u32 = tracerInfo_0.material_base_0 + material_0 * u32(17) + u32(4) + u32(2) * slot_1;
    return transform_uv_0(uv_1, tracerRecords_0[base_3].xyz, tracerRecords_0[base_3 + u32(1)].xyz);
}

fn wrap_coordinate_0( c_5 : f32,  mode_0 : u32,  half_texel_0 : f32) -> f32
{
    var _S75 : bool = mode_0 == u32(1);
    var _S76 : f32;
    if(_S75)
    {
        _S76 = 1.0f - abs(fract(c_5 * 0.5f) * 2.0f - 1.0f);
    }
    else
    {
        _S76 = c_5;
    }
    var _S77 : bool;
    if(_S75)
    {
        _S77 = true;
    }
    else
    {
        _S77 = mode_0 == u32(2);
    }
    if(_S77)
    {
        _S76 = clamp(_S76, half_texel_0, 1.0f - half_texel_0);
    }
    return _S76;
}

fn sample_material_slot_0( material_1 : u32,  m_4 : TraceMaterial_0,  slot_2 : u32,  uv0_2 : vec2<f32>,  uv1_2 : vec2<f32>,  lod_0 : f32) -> vec4<f32>
{
    var layer_0 : u32 = material_layer_0(m_4, slot_2);
    var _S78 : vec4<f32>;
    if(layer_0 == u32(65535))
    {
        if(slot_2 == u32(2))
        {
            _S78 = vec4<f32>(0.5f, 0.5f, 1.0f, 1.0f);
        }
        else
        {
            _S78 = vec4<f32>(1.0f, 1.0f, 1.0f, 1.0f);
        }
        return _S78;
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
    var _S79 : u32;
    if(srgb_0)
    {
        _S79 = tracerInfo_0.srgb_layer_size_0;
    }
    else
    {
        _S79 = tracerInfo_0.linear_layer_size_0;
    }
    var half_texel_1 : f32 = 0.5f * exp2(max(lod_0, 0.0f)) / f32(_S79);
    var wrap_0 : u32 = ((m_4.flags_2) >> ((u32(9) + u32(4) * slot_2)));
    var uv_2 : vec2<f32> = material_slot_uv_0(material_1, m_4, slot_2, uv0_2, uv1_2);
    var coord_0 : vec3<f32> = vec3<f32>(wrap_coordinate_0(uv_2.x, (wrap_0 & (u32(3))), half_texel_1), wrap_coordinate_0(uv_2.y, (((wrap_0 >> (u32(2)))) & (u32(3))), half_texel_1), f32(layer_0));
    var nearest_0 : bool = (((((m_4.layers_10.z) >> ((u32(16) + slot_2)))) & (u32(1)))) != u32(0);
    if(srgb_0)
    {
        if(nearest_0)
        {
            _S78 = (textureSampleLevel((tracerSrgbLayers_0), (tracerNearestSampler_0), ((coord_0)).xy, i32(((coord_0)).z), (lod_0)));
        }
        else
        {
            _S78 = (textureSampleLevel((tracerSrgbLayers_0), (tracerLinearSampler_0), ((coord_0)).xy, i32(((coord_0)).z), (lod_0)));
        }
        return _S78;
    }
    if(nearest_0)
    {
        _S78 = (textureSampleLevel((tracerLinearLayers_0), (tracerNearestSampler_0), ((coord_0)).xy, i32(((coord_0)).z), (lod_0)));
    }
    else
    {
        _S78 = (textureSampleLevel((tracerLinearLayers_0), (tracerLinearSampler_0), ((coord_0)).xy, i32(((coord_0)).z), (lod_0)));
    }
    return _S78;
}

fn alpha_masked_out_0( alpha_mode_0 : i32,  alpha_4 : f32,  cutoff_0 : f32) -> bool
{
    var _S80 : bool;
    if(alpha_mode_0 == i32(1))
    {
        _S80 = (alpha_4 < cutoff_0);
    }
    else
    {
        _S80 = false;
    }
    return _S80;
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
    var _S81 : f32 = barycentrics_1.x;
    var _S82 : f32 = barycentrics_1.y;
    var _S83 : f32 = 1.0f - _S81 - _S82;
    var a_6 : TraceVertex_0 = load_vertex_0(tri_1.x);
    var b_6 : TraceVertex_0 = load_vertex_0(tri_1.y);
    var c_6 : TraceVertex_0 = load_vertex_0(tri_1.z);
    var _S84 : vec2<f32> = vec2<f32>(_S83);
    var _S85 : vec2<f32> = vec2<f32>(_S81);
    var _S86 : vec2<f32> = vec2<f32>(_S82);
    return alpha_masked_out_0(mode_1, m_5.base_color_0.w * (a_6.color_0.w * _S83 + b_6.color_0.w * _S81 + c_6.color_0.w * _S82) * sample_material_slot_0(material_2, m_5, u32(0), a_6.uv0_0 * _S84 + b_6.uv0_0 * _S85 + c_6.uv0_0 * _S86, a_6.uv1_0 * _S84 + b_6.uv1_0 * _S85 + c_6.uv1_0 * _S86, 0.0f).w, m_5.alpha_cutoff_0);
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
    var direction_6 : vec3<f32>;
    var best_1 : TraceHit_0 = trace_miss_0(ray_1.tmax_0);
    var _S87 : u32 = TracerBvh_top_root_0();
    if(_S87 == u32(4294967295))
    {
        return best_1;
    }
    var inv_3 : vec3<f32> = safe_inverse_0(ray_1.direction_4);
    var stack_0 : array<u32, i32(96)>;
    var _S88 : BvhNode_0 = TracerBvh_node_0(_S87, false);
    var live_0 : bool = ((box_entry_0(_S88, ray_1.origin_0, inv_3, ray_1.tmin_0, best_1.t_3)) < 3.00000000549775576e+38f);
    var node_2 : BvhNode_0 = _S88;
    var blas_floor_1 : u32 = u32(4294967295);
    var origin_4 : vec3<f32> = ray_1.origin_0;
    var inv_4 : vec3<f32> = inv_3;
    var direction_7 : vec3<f32> = ray_1.direction_4;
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
        var _S89 : BvhNode_0 = node_2;
        var _S90 : bool;
        var node_3 : BvhNode_0;
        var blas_floor_2 : u32;
        var blas_floor_3 : u32;
        var origin_5 : vec3<f32>;
        var inv_5 : vec3<f32>;
        var direction_8 : vec3<f32>;
        if((node_2.count_0) == u32(0))
        {
            var _S91 : BvhNode_0 = node_2;
            var _S92 : bool = blas_floor_1 != u32(4294967295);
            var _S93 : BvhNode_0 = TracerBvh_node_0(node_2.first_1, _S92);
            var _S94 : u32 = node_2.first_1 + u32(1);
            var _S95 : BvhNode_0 = TracerBvh_node_0(_S94, _S92);
            var ta_0 : f32 = box_entry_0(_S93, origin_4, inv_4, ray_1.tmin_0, best_1.t_3);
            var tb_0 : f32 = box_entry_0(_S95, origin_4, inv_4, ray_1.tmin_0, best_1.t_3);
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
                    _S90 = (sp_0 < u32(96));
                }
                else
                {
                    _S90 = false;
                }
                if(_S90)
                {
                    var _S96 : u32 = sp_0;
                    if(flip_0)
                    {
                        blas_floor_2 = _S91.first_1;
                    }
                    else
                    {
                        blas_floor_2 = _S94;
                    }
                    stack_0[_S96] = blas_floor_2;
                    sp_0 = sp_0 + u32(1);
                }
                if(flip_0)
                {
                    node_2 = _S95;
                }
                else
                {
                    node_2 = _S93;
                }
                continue;
            }
            blas_floor_2 = blas_floor_1;
            origin_5 = origin_4;
            inv_5 = inv_4;
            node_3 = node_2;
            direction_8 = direction_7;
        }
        else
        {
            if(blas_floor_1 == u32(4294967295))
            {
                var _S97 : BvhNode_0 = node_2;
                var _S98 : BvhEntry_0 = TracerBvh_enter_0(node_2.first_1, ray_1);
                var inv_6 : vec3<f32> = safe_inverse_0(_S98.direction_5);
                var _S99 : BvhNode_0 = TracerBvh_node_0(_S98.root_0, true);
                if(((box_entry_0(_S99, _S98.origin_2, inv_6, ray_1.tmin_0, best_1.t_3)) < 3.00000000549775576e+38f))
                {
                    node_2 = _S99;
                    blas_floor_1 = sp_0;
                    origin_4 = _S98.origin_2;
                    inv_4 = inv_6;
                    direction_7 = _S98.direction_5;
                    instance_3 = _S97.first_1;
                    continue;
                }
                blas_floor_2 = sp_0;
                origin_5 = _S98.origin_2;
                inv_5 = inv_6;
                node_3 = _S99;
                direction_8 = _S98.direction_5;
                blas_floor_3 = _S97.first_1;
            }
            else
            {
                blas_floor_2 = u32(0);
                loop
                {
                    if((blas_floor_2 < (_S89.count_0)))
                    {
                    }
                    else
                    {
                        break;
                    }
                    var triangle_4 : u32 = node_2.first_1 + blas_floor_2;
                    var _S100 : BvhCorners_0 = TracerBvh_corners_0(triangle_4);
                    var hit_1 : vec3<f32> = intersect_triangle_0(origin_4, direction_7, _S100.p0_0, _S100.p1_0, _S100.p2_0);
                    var _S101 : f32 = hit_1.x;
                    if((_S101 < (ray_1.tmin_0)))
                    {
                        _S90 = true;
                    }
                    else
                    {
                        _S90 = !trace_closer_0(_S101, instance_3, triangle_4, best_1);
                    }
                    if(_S90)
                    {
                        blas_floor_2 = blas_floor_2 + u32(1);
                        continue;
                    }
                    var _S102 : bool;
                    if(_S100.masked_0)
                    {
                        _S102 = TracerBvh_cut_out_0(triangle_4, hit_1.yz);
                    }
                    else
                    {
                        _S102 = false;
                    }
                    if(_S102)
                    {
                        blas_floor_2 = blas_floor_2 + u32(1);
                        continue;
                    }
                    best_1.t_3 = _S101;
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
                direction_8 = direction_7;
                blas_floor_3 = instance_3;
            }
            instance_3 = blas_floor_3;
        }
        blas_floor_3 = blas_floor_2;
        var origin_6 : vec3<f32> = origin_5;
        var inv_7 : vec3<f32> = inv_5;
        var node_4 : BvhNode_0 = node_3;
        var direction_9 : vec3<f32> = direction_8;
        var sp_1 : u32 = sp_0;
        loop
        {
            if(sp_1 == blas_floor_3)
            {
                blas_floor_0 = u32(4294967295);
                origin_3 = ray_1.origin_0;
                inv_2 = inv_3;
                direction_6 = ray_1.direction_4;
            }
            else
            {
                blas_floor_0 = blas_floor_3;
                origin_3 = origin_6;
                inv_2 = inv_7;
                direction_6 = direction_9;
            }
            if(sp_1 == u32(0))
            {
                live_0 = false;
                node_2 = node_4;
                sp_0 = sp_1;
                break;
            }
            var sp_2 : u32 = sp_1 - u32(1);
            var _S103 : BvhNode_0 = TracerBvh_node_0(stack_0[sp_2], blas_floor_0 != u32(4294967295));
            if(((box_entry_0(_S103, origin_3, inv_2, ray_1.tmin_0, best_1.t_3)) < 3.00000000549775576e+38f))
            {
                live_0 = true;
                node_2 = _S103;
                sp_0 = sp_2;
                break;
            }
            blas_floor_3 = blas_floor_0;
            origin_6 = origin_3;
            inv_7 = inv_2;
            node_4 = _S103;
            direction_9 = direction_6;
            sp_1 = sp_2;
        }
        blas_floor_1 = blas_floor_0;
        origin_4 = origin_3;
        inv_4 = inv_2;
        direction_7 = direction_6;
    }
    return best_1;
}

fn trace_any_0( ray_2 : TraceRay_0) -> bool
{
    return (walk_bvh_0(ray_2, true).instance_0) != u32(4294967295);
}

fn shadowed_0( s_7 : TracedSurface_0,  light_4 : LightSample_0) -> vec3<f32>
{
    var _S104 : bool;
    if((any((((light_4.radiance_0) > vec3<f32>(0.0f))))))
    {
        var ray_3 : TraceRay_0;
        ray_3.origin_0 = s_7.position_0 + s_7.face_normal_0 * vec3<f32>(9.9999997473787516e-05f);
        ray_3.tmin_0 = 0.0010000000474974513f;
        ray_3.direction_4 = light_4.l_0;
        ray_3.tmax_0 = min(light_4.distance_0, 10000.0f);
        _S104 = !trace_any_0(ray_3);
    }
    else
    {
        _S104 = false;
    }
    var _S105 : vec3<f32>;
    if(_S104)
    {
        _S105 = light_4.radiance_0;
    }
    else
    {
        _S105 = vec3<f32>(0.0f);
    }
    return _S105;
}

fn next_event_0( s_8 : TracedSurface_0,  takes_light_0 : bool,  v_15 : vec3<f32>,  energy_11 : vec2<f32>,  throughput_0 : vec3<f32>,  fog_1 : PathFog_0,  rng_4 : ptr<function, PathRng_0>) -> vec3<f32>
{
    if(((traceFrame_0.furnace_0.w) > 0.5f))
    {
        return vec3<f32>(0.0f);
    }
    var o_7 : LightSample_0;
    var _S106 : vec3<f32> = vec3<f32>(0.0f);
    o_7.radiance_0 = _S106;
    o_7.l_0 = vec3<f32>(0.0f, 1.0f, 0.0f);
    o_7.distance_0 = 0.0f;
    var lights_1 : array<LightSample_0, i32(3)>;
    lights_1[i32(0)] = o_7;
    lights_1[i32(1)] = o_7;
    lights_1[i32(2)] = fog_1.sun_3;
    if(takes_light_0)
    {
        var _S107 : vec3<f32> = drawn_sun_direction_0(&((*rng_4)));
        lights_1[i32(0)] = sun_light_sample_0(s_8, v_15, energy_11, _S107);
        var _S108 : LightSample_0 = picked_punctual_sample_0(s_8, v_15, energy_11, &((*rng_4)));
        lights_1[i32(1)] = _S108;
        lights_1[i32(0)].radiance_0 = lights_1[i32(0)].radiance_0 * throughput_0;
        lights_1[i32(1)].radiance_0 = lights_1[i32(1)].radiance_0 * throughput_0;
    }
    var i_1 : u32 = u32(0);
    var lit_0 : vec3<f32> = _S106;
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
    var _S109 : bool;
    if((tan_radius_1 <= 0.0f))
    {
        _S109 = true;
    }
    else
    {
        _S109 = (along_1 <= 0.0f);
    }
    if(_S109)
    {
        _S109 = true;
    }
    else
    {
        _S109 = ((over_horizon_0(dir_3)) < 0.0f);
    }
    if(_S109)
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
    var c_7 : f32 = cos(yaw_0);
    var s_9 : f32 = sin(yaw_0);
    var _S110 : f32 = dir_5.x;
    var _S111 : f32 = dir_5.z;
    return vec3<f32>(c_7 * _S110 + s_9 * _S111, dir_5.y, c_7 * _S111 - s_9 * _S110);
}

fn hdr_safe_0( radiance_8 : vec3<f32>) -> vec3<f32>
{
    var _S112 : vec3<f32> = vec3<f32>(0.0f);
    return clamp(select(radiance_8, _S112, ((((bitcast<vec3<u32>>((radiance_8))) & (vec3<u32>(u32(2147483647))))) > vec3<u32>(u32(2139095040)))), _S112, vec3<f32>(65000.0f));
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
    var _S113 : f32 = dir_6.y;
    if((_S113 >= 0.0f))
    {
        return mix(vec3<f32>(0.55000001192092896f, 0.62000000476837158f, 0.72000002861022949f), vec3<f32>(0.090000003576278687f, 0.15999999642372131f, 0.34999999403953552f), vec3<f32>(pow(clamp(_S113, 0.0f, 1.0f), 0.69999998807907104f)));
    }
    else
    {
        return mix(vec3<f32>(0.55000001192092896f, 0.62000000476837158f, 0.72000002861022949f), vec3<f32>(0.18000000715255737f, 0.15999999642372131f, 0.15000000596046448f), vec3<f32>(clamp(- _S113 * 3.0f, 0.0f, 1.0f)));
    }
}

fn sun_disk_0( dir_7 : vec3<f32>,  lightDir_0 : vec3<f32>,  intensity_0 : f32) -> vec3<f32>
{
    var _S114 : f32 = max(dot(dir_7, normalize(lightDir_0)), 0.0f);
    return vec3<f32>(1.0f, 0.94999998807907104f, 0.85000002384185791f) * vec3<f32>((pow(_S114, 1200.0f) * 24.0f + pow(_S114, 48.0f) * 0.5f)) * vec3<f32>((intensity_0 * 0.40000000596046448f));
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

fn share_below_horizon_0( height_0 : f32,  roughness_14 : f32) -> f32
{
    var sharpness_0 : f32 = 0.5f * (1.0f / max(roughness_14 * roughness_14, 9.9999997473787516e-05f) + sqrt(roughness_14));
    return 0.5f - 0.5f * sharpness_0 * height_0 / sqrt(1.0f + (sharpness_0 * sharpness_0 - 1.0f) * height_0 * height_0);
}

fn cloud_sky_transmittance_0( cloud_5 : Clouds_0,  toLight_4 : vec3<f32>,  position_7 : vec3<f32>,  dir_9 : vec3<f32>) -> f32
{
    var oT_2 : vec2<f32>;
    var _S115 : bool = box_intersect_0(position_7, dir_9, cloud_5, &(oT_2));
    if(!_S115)
    {
        return 1.0f;
    }
    var _S116 : f32 = max(oT_2.x, 0.0f);
    var ahead_1 : f32 = oT_2.y - _S116;
    var middle_0 : vec3<f32> = position_7 + dir_9 * vec3<f32>((_S116 + 0.5f * ahead_1));
    var sunward_0 : vec2<f32>;
    var _S117 : bool = box_intersect_0(middle_0, toLight_4, cloud_5, &(sunward_0));
    if(!_S117)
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
            var _S118 : vec3<f32> = drawn_sky_0(mode_4, sky_2, dir_10, sun_6, traceFrame_0.light_dir_0.w);
            sky_2 = _S118;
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
                var _S119 : CloudParams_std140_0 = traceFrame_0.cloud_params_0;
                var _S120 : Clouds_0 = cloud_unpack_0(&(_S119));
                sky_2 = sky_2 * vec3<f32>(cloud_sky_transmittance_0(_S120, traceFrame_0.light_dir_0.xyz, origin_7, dir_10));
            }
            var _S121 : vec3<f32> = sky_2 * vec3<f32>(traceFrame_0.light_radiance_0.w);
            sky_2 = _S121;
        }
    }
    return sky_2;
}

fn SurfaceLayers_x24init_0( coat_1 : f32,  coat_roughness_1 : f32,  coat_normal_1 : vec3<f32>,  coat_energy_1 : vec2<f32>,  sheen_2 : vec3<f32>,  sheen_roughness_1 : f32,  sheen_seen_1 : f32,  anisotropy_1 : f32,  stretch_3 : vec3<f32>,  stretch_alpha_1 : vec2<f32>) -> SurfaceLayers_0
{
    var _S122 : SurfaceLayers_0;
    _S122.coat_0 = coat_1;
    _S122.coat_roughness_0 = coat_roughness_1;
    _S122.coat_normal_0 = coat_normal_1;
    _S122.coat_energy_0 = coat_energy_1;
    _S122.sheen_0 = sheen_2;
    _S122.sheen_roughness_0 = sheen_roughness_1;
    _S122.sheen_seen_0 = sheen_seen_1;
    _S122.anisotropy_0 = anisotropy_1;
    _S122.stretch_0 = stretch_3;
    _S122.stretch_alpha_0 = stretch_alpha_1;
    return _S122;
}

fn TracedSurface_x24init_0( position_8 : vec3<f32>,  face_normal_1 : vec3<f32>,  normal_2 : vec3<f32>,  albedo_8 : vec3<f32>,  emissive_3 : vec3<f32>,  metallic_8 : f32,  dielectric_3 : vec4<f32>,  roughness_15 : f32,  occlusion_1 : f32,  unlit_1 : bool,  layers_11 : SurfaceLayers_0) -> TracedSurface_0
{
    var _S123 : TracedSurface_0;
    _S123.position_0 = position_8;
    _S123.face_normal_0 = face_normal_1;
    _S123.normal_0 = normal_2;
    _S123.albedo_0 = albedo_8;
    _S123.emissive_0 = emissive_3;
    _S123.metallic_0 = metallic_8;
    _S123.dielectric_0 = dielectric_3;
    _S123.roughness_0 = roughness_15;
    _S123.occlusion_0 = occlusion_1;
    _S123.unlit_0 = unlit_1;
    _S123.layers_0 = layers_11;
    return _S123;
}

fn no_path_fog_0() -> PathFog_0
{
    var o_8 : PathFog_0;
    o_8.left_0 = vec3<f32>(1.0f);
    var _S124 : vec3<f32> = vec3<f32>(0.0f);
    o_8.sky_1 = _S124;
    var _S125 : vec2<f32> = vec2<f32>(0.0f);
    o_8.point_0 = TracedSurface_x24init_0(_S124, _S124, _S124, _S124, _S124, 0.0f, vec4<f32>(0.0f), 0.0f, 0.0f, false, SurfaceLayers_x24init_0(0.0f, 0.0f, _S124, _S125, _S124, 0.0f, 0.0f, 0.0f, _S124, _S125));
    var o_9 : LightSample_0;
    o_9.radiance_0 = _S124;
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
     anisotropy_2 : f32,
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
    fog_2.anisotropy_2 = traceFrame_0.fog_0.sky_0.w;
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
    var cosine_1 : f32 = dot(dir_11, fog_5.to_sun_1);
    var spread_0 : f32 = 1.6400001049041748f - 1.6000000238418579f * cosine_1;
    return (fog_5.far_molecules_1 + fog_5.far_haze_1 * vec3<f32>((0.71999990940093994f / (2.6400001049041748f * spread_0 * sqrt(spread_0))))) * vec3<f32>((0.059683103114366531f * (1.0f + cosine_1 * cosine_1))) + fog_5.far_glow_1;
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
    var below_2 : f32 = fog_air_below_0(fog_7.eye_height_0) + depth_0 * rise_in_heights_0 / fog_7.density_0;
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

fn fog_drawn_distance_0( fog_8 : Fog_0,  rise_2 : f32,  distance_4 : f32,  u_4 : f32) -> f32
{
    return clamp(fog_distance_0(fog_8, rise_2, - log(max(1.0f - u_4 * (1.0f - exp(- fog_optical_depth_0(fog_8, rise_2, distance_4))), 1.00000001168609742e-07f))), 0.0f, distance_4);
}

fn phase_HG_0( cosTheta_0 : f32,  g_0 : f32) -> f32
{
    var _S126 : f32 = g_0 * g_0;
    var denom_1 : f32 = 1.0f + _S126 - 2.0f * g_0 * cosTheta_0;
    return 0.07957746833562851f * ((1.0f - _S126) / (denom_1 * sqrt(denom_1)));
}

fn fog_glow_0( fog_9 : Fog_0,  dir_12 : vec3<f32>) -> vec3<f32>
{
    return fog_9.sun_7 * vec3<f32>(phase_HG_0(dot(dir_12, fog_9.to_sun_1), fog_9.anisotropy_2));
}

fn path_fog_0( dir_13 : vec3<f32>,  hit_2 : bool,  position_9 : vec3<f32>,  rng_5 : ptr<function, PathRng_0>) -> PathFog_0
{
    var o_10 : PathFog_0 = no_path_fog_0();
    var _S127 : Fog_0 = TracerScene_fog_0();
    if(((traceFrame_0.furnace_0.w) > 0.5f))
    {
        return o_10;
    }
    var distance_5 : f32;
    if(hit_2)
    {
        distance_5 = dot(position_9 - _S127.eye_1, dir_13);
    }
    else
    {
        distance_5 = fog_sky_distance_0(_S127);
    }
    var _S128 : bool;
    if(hit_2)
    {
        _S128 = ((_S127.far_takes_1.x) > 0.0f);
    }
    else
    {
        _S128 = false;
    }
    if(_S128)
    {
        var _S129 : vec3<f32> = far_air_left_0(_S127, distance_5);
        o_10.left_0 = _S129;
        o_10.sky_1 = far_air_light_0(_S127, dir_13) * (vec3<f32>(1.0f) - _S129);
    }
    if(((_S127.density_0) <= 0.0f))
    {
        return o_10;
    }
    var _S130 : f32 = dir_13.y;
    var left_1 : f32 = exp(- fog_optical_depth_0(_S127, _S130, distance_5));
    var _S131 : vec3<f32> = vec3<f32>(left_1);
    o_10.left_0 = o_10.left_0 * _S131;
    var _S132 : f32 = 1.0f - left_1;
    o_10.sky_1 = o_10.sky_1 * _S131 + _S127.sky_3 * vec3<f32>(_S132);
    var _S133 : f32 = rng_next_0(&((*rng_5)));
    var _S134 : vec3<f32> = _S127.eye_1 + dir_13 * vec3<f32>(fog_drawn_distance_0(_S127, _S130, distance_5, _S133));
    o_10.point_0.position_0 = _S134;
    var _S135 : vec3<f32> = drawn_sun_direction_0(&((*rng_5)));
    o_10.sun_3.l_0 = _S135;
    o_10.sun_3.distance_0 = 10000.0f;
    var _S136 : vec3<f32> = fog_glow_0(_S127, dir_13);
    loop
    {
        if(((traceFrame_0.cloud_shadow_gate_0.x) < 0.5f))
        {
            distance_5 = 1.0f;
            break;
        }
        var _S137 : CloudParams_std140_0 = traceFrame_0.cloud_params_0;
        var _S138 : Clouds_0 = cloud_unpack_0(&(_S137));
        distance_5 = cloud_sun_transmittance_0(_S138, traceFrame_0.light_dir_0.xyz, _S134);
        break;
    }
    o_10.sun_3.radiance_0 = _S136 * vec3<f32>((_S132 * distance_5));
    return o_10;
}

fn no_layers_0() -> SurfaceLayers_0
{
    var layers_12 : SurfaceLayers_0;
    layers_12.coat_0 = 0.0f;
    layers_12.coat_roughness_0 = 0.0f;
    var _S139 : vec3<f32> = vec3<f32>(0.0f);
    layers_12.coat_normal_0 = _S139;
    var _S140 : vec2<f32> = vec2<f32>(0.0f);
    layers_12.coat_energy_0 = _S140;
    layers_12.sheen_0 = _S139;
    layers_12.sheen_roughness_0 = 0.0f;
    layers_12.sheen_seen_0 = 0.0f;
    layers_12.anisotropy_0 = 0.0f;
    layers_12.stretch_0 = _S139;
    layers_12.stretch_alpha_0 = _S140;
    return layers_12;
}

fn furnace_surface_0( s_10 : TracedSurface_0) -> TracedSurface_0
{
    var _S141 : TracedSurface_0 = s_10;
    var _S142 : vec2<f32> = traceFrame_0.furnace_0.yz;
    _S141.albedo_0 = vec3<f32>(1.0f);
    _S141.emissive_0 = vec3<f32>(0.0f);
    _S141.unlit_0 = false;
    _S141.layers_0 = no_layers_0();
    _S141.metallic_0 = _S142.x;
    _S141.roughness_0 = clamp(_S142.y, 0.045000001788139343f, 1.0f);
    return _S141;
}

fn fog_place_0( fog_10 : Fog_0,  position_10 : vec3<f32>) -> vec3<f32>
{
    var way_0 : vec3<f32> = position_10 - fog_10.eye_1;
    var depth_1 : f32 = dot(way_0, fog_10.axis_1);
    var aside_1 : vec3<f32> = way_0 / vec3<f32>(depth_1) - fog_10.corner_1;
    return vec3<f32>(dot(aside_1, fog_10.across_2.xyz) * fog_10.across_2.w, dot(aside_1, fog_10.down_1.xyz) * fog_10.down_1.w, log(1.0f + (exp(3.0f) - 1.0f) * saturate(depth_1 / max(fog_10.reach_0, 9.99999997475242708e-07f))) / 3.0f * 0.9921875f);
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
    var _S143 : f32 = dir_14.y;
    var left_2 : f32 = exp(- fog_optical_depth_0(fog_11, _S143, distance_6));
    var sunlit_0 : f32;
    var left_within_0 : f32;
    if(((fog_11.reach_0) > 0.0f))
    {
        var _S144 : f32 = exp(- fog_optical_depth_0(fog_11, _S143, distance_6 * min(fog_11.reach_0 / dot(way_1, fog_11.axis_1), 1.0f)));
        sunlit_0 = TracerFogVolume_sunlit_0(fog_place_0(fog_11, position_11));
        left_within_0 = _S144;
    }
    else
    {
        sunlit_0 = 1.0f;
        left_within_0 = 1.0f;
    }
    return hdr_safe_0(color_1 * vec3<f32>(left_2) + fog_11.sky_3 * vec3<f32>((1.0f - left_2)) + fog_glow_0(fog_11, dir_14) * vec3<f32>((sunlit_0 * (1.0f - left_within_0) + left_within_0 - left_2)));
}

struct SkySeen_0
{
     diffuse_0 : vec3<f32>,
     mirror_0 : vec3<f32>,
};

struct SkyLight_0
{
     irradiance_0 : vec3<f32>,
     reflection_0 : vec3<f32>,
     energy_12 : vec2<f32>,
};

fn TracerAmbientMaps_energy_0( nDotV_0 : f32,  roughness_16 : f32) -> vec2<f32>
{
    return (textureSampleLevel((tracerBrdfLut_0), (tracerIblSampler_0), (vec2<f32>(nDotV_0, roughness_16)), (0.0f))).xy;
}

fn TracerAmbientMaps_irradiance_0( n_8 : vec3<f32>) -> vec3<f32>
{
    return (textureSampleLevel((tracerIrradiance_0), (tracerIblSampler_0), (n_8), (0.0f))).xyz;
}

fn TracerAmbientMaps_reflection_0( r_1 : vec3<f32>,  roughness_17 : f32) -> vec3<f32>
{
    return (textureSampleLevel((tracerPrefiltered_0), (tracerIblSampler_0), (r_1), (roughness_17 * f32(traceFrame_0.lights_0.z)))).xyz;
}

fn hemisphere_irradiance_0( n_9 : vec3<f32>) -> vec3<f32>
{
    var _S145 : f32 = n_9.y;
    return mix(vec3<f32>(0.18000000715255737f, 0.15999999642372131f, 0.15000000596046448f) * vec3<f32>(0.69999998807907104f), mix(vec3<f32>(0.55000001192092896f, 0.62000000476837158f, 0.72000002861022949f), vec3<f32>(0.090000003576278687f, 0.15999999642372131f, 0.34999999403953552f), vec3<f32>(pow(clamp(_S145, 0.0f, 1.0f), 0.69999998807907104f))), vec3<f32>(clamp(_S145 * 0.5f + 0.5f, 0.0f, 1.0f)));
}

fn sky_light_0( baked_1 : bool,  sky_yaw_0 : f32,  ground_0 : vec3<f32>,  n_10 : vec3<f32>,  r_2 : vec3<f32>,  n_dot_v_2 : f32,  roughness_18 : f32,  surfaceEnergy_0 : vec2<f32>,  seen_1 : SkySeen_0) -> SkyLight_0
{
    var down_2 : f32 = share_below_horizon_0(n_10.y, 1.0f);
    var aside_2 : f32 = share_below_horizon_0(r_2.y, roughness_18);
    var lit_2 : vec3<f32>;
    var irradiance_1 : vec3<f32>;
    var reflection_1 : vec3<f32>;
    var energy_13 : vec2<f32>;
    if(baked_1)
    {
        var _S146 : vec2<f32> = TracerAmbientMaps_energy_0(max(n_dot_v_2, 0.0f), roughness_18);
        var _S147 : vec3<f32> = TracerAmbientMaps_irradiance_0(turn_about_up_0(n_10, sky_yaw_0));
        var _S148 : vec3<f32> = TracerAmbientMaps_reflection_0(turn_about_up_0(r_2, sky_yaw_0), roughness_18);
        if((all(((ground_0 <= vec3<f32>(0.0f))))))
        {
            var irradiance_2 : vec3<f32> = _S147 * vec3<f32>(mix(seen_1.diffuse_0.x, seen_1.diffuse_0.y, down_2));
            var reflection_2 : vec3<f32> = _S148 * vec3<f32>(mix(seen_1.mirror_0.x, seen_1.mirror_0.y, aside_2));
            if(((max(seen_1.diffuse_0.z, seen_1.mirror_0.z)) > 0.0f))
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
            var _S149 : vec3<f32> = _S147 * vec3<f32>(seen_1.diffuse_0.x) + ground_0 * vec3<f32>((down_2 * seen_1.diffuse_0.y));
            var _S150 : vec3<f32> = _S148 * vec3<f32>(seen_1.mirror_0.x) + ground_0 * vec3<f32>((aside_2 * seen_1.mirror_0.y));
            lit_2 = ground_0;
            irradiance_1 = _S149;
            reflection_1 = _S150;
        }
        energy_13 = _S146;
    }
    else
    {
        var irradiance_3 : vec3<f32> = hemisphere_irradiance_0(n_10) * vec3<f32>(mix(seen_1.diffuse_0.x, seen_1.diffuse_0.y, down_2));
        var _S151 : vec3<f32> = mix(sky_gradient_0(r_2) * vec3<f32>(mix(seen_1.mirror_0.x, seen_1.mirror_0.y, aside_2)), irradiance_3, vec3<f32>((roughness_18 * roughness_18)));
        lit_2 = hemisphere_irradiance_0(vec3<f32>(0.0f, -1.0f, 0.0f));
        energy_13 = surfaceEnergy_0;
        irradiance_1 = irradiance_3;
        reflection_1 = _S151;
    }
    var light_7 : SkyLight_0;
    light_7.irradiance_0 = irradiance_1 + lit_2 * vec3<f32>(seen_1.diffuse_0.z);
    light_7.reflection_0 = reflection_1 + lit_2 * vec3<f32>(seen_1.mirror_0.z);
    light_7.energy_12 = energy_13;
    return light_7;
}

fn ambient_split_sum_0( irradiance_4 : vec3<f32>,  reflection_3 : vec3<f32>,  albedo_9 : vec3<f32>,  metallic_9 : f32,  reflectance_9 : vec4<f32>,  energy_14 : vec2<f32>) -> vec3<f32>
{
    var specularAlbedo_0 : vec3<f32> = specular_albedo_0(energy_14, reflectance_9);
    return saturate(vec3<f32>(1.0f) - specularAlbedo_0) * vec3<f32>((1.0f - metallic_9)) * albedo_9 * irradiance_4 + reflection_3 * specularAlbedo_0;
}

fn sky_ambient_0( baked_2 : bool,  sky_yaw_1 : f32,  ground_1 : vec3<f32>,  n_11 : vec3<f32>,  v_16 : vec3<f32>,  albedo_10 : vec3<f32>,  metallic_10 : f32,  roughness_19 : f32,  reflectance_10 : vec4<f32>,  surfaceEnergy_1 : vec2<f32>,  seen_2 : SkySeen_0) -> vec3<f32>
{
    var _S152 : SkyLight_0 = sky_light_0(baked_2, sky_yaw_1, ground_1, n_11, reflect(- v_16, n_11), dot(n_11, v_16), roughness_19, surfaceEnergy_1, seen_2);
    return ambient_split_sum_0(_S152.irradiance_0, _S152.reflection_0, albedo_10, metallic_10, reflectance_10, _S152.energy_12);
}

fn sky_all_seen_0() -> SkySeen_0
{
    var seen_3 : SkySeen_0;
    const _S153 : vec3<f32> = vec3<f32>(1.0f, 1.0f, 0.0f);
    seen_3.diffuse_0 = _S153;
    seen_3.mirror_0 = _S153;
    return seen_3;
}

fn TracerSkyVisibility_texel_0( place_2 : vec3<f32>) -> vec4<f32>
{
    return (textureSampleLevel((tracerSkyVisibility_0), (tracerIblSampler_0), (place_2), (0.0f)));
}

fn sky_mean_height_0( height_4 : f32) -> f32
{
    return mix(0.42441320419311523f, 0.66666668653488159f, height_4 * height_4);
}

fn sky_shares_0( sky_4 : vec4<f32>,  ground_2 : vec4<f32>,  lit_3 : vec4<f32>,  toward_0 : vec3<f32>,  high_0 : f32,  reach_1 : f32) -> vec3<f32>
{
    var half_moments_0 : vec4<f32> = vec4<f32>(1.0f, reach_1 * toward_0.x, 2.0f * (high_0 - 0.5f), reach_1 * toward_0.z);
    return saturate(vec3<f32>(dot(sky_4, half_moments_0), dot(ground_2, half_moments_0), dot(lit_3, vec4<f32>(1.0f, vec3<f32>(reach_1) * toward_0)))) * vec3<f32>(1.0f, 1.0f, 3.3333332538604736f);
}

fn sky_seen_0( grid_0 : ptr<function, SkyVisibilityGrid_std140_0>,  position_12 : vec3<f32>,  n_12 : vec3<f32>,  v_17 : vec3<f32>,  roughness_20 : f32) -> SkySeen_0
{
    var _S154 : vec4<f32> = (*grid_0).extent_cell_0;
    var cell_0 : f32 = (*grid_0).extent_cell_0.w;
    if((cell_0 <= 0.0f))
    {
        return sky_all_seen_0();
    }
    var extent_0 : vec3<f32> = _S154.xyz;
    var _S155 : f32 = extent_0.z;
    var turn_0 : mat3x3<f32> = mat3x3<f32>((*grid_0).across_1.xyz * vec3<f32>(extent_0.x), (*grid_0).up_0.xyz * vec3<f32>(extent_0.y), (*grid_0).along_0.xyz * vec3<f32>(_S155));
    var normal_3 : vec3<f32> = normalize((((n_12) * (turn_0))));
    var mirror_1 : vec3<f32> = normalize((((reflect(- v_17, n_12)) * (turn_0))));
    var at_2 : vec4<f32> = vec4<f32>(position_12, 1.0f);
    var _S156 : f32 = 0.5f * cell_0;
    var _S157 : vec3<f32> = vec3<f32>(dot((*grid_0).across_1, at_2), dot((*grid_0).up_0, at_2), dot((*grid_0).along_0, at_2)) + normal_3 * (vec3<f32>(_S156) / extent_0);
    var place_3 : vec3<f32> = _S157;
    var rim_0 : f32 = _S156 / _S155;
    place_3[i32(2)] = clamp(_S157.z, rim_0, 1.0f - rim_0);
    var _S158 : vec4<f32> = TracerSkyVisibility_texel_0(vec3<f32>(place_3.xy, place_3.z / 3.0f));
    var _S159 : vec4<f32> = TracerSkyVisibility_texel_0(vec3<f32>(place_3.xy, (place_3.z + 1.0f) / 3.0f));
    var _S160 : vec4<f32> = TracerSkyVisibility_texel_0(vec3<f32>(place_3.xy, (place_3.z + 2.0f) / 3.0f));
    var seen_4 : SkySeen_0;
    seen_4.diffuse_0 = sky_shares_0(_S158, _S159, _S160, normal_3, sky_mean_height_0(normal_3.y), 0.66666668653488159f);
    var _S161 : f32 = mirror_1.y;
    seen_4.mirror_0 = sky_shares_0(_S158, _S159, _S160, mirror_1, mix(abs(_S161), sky_mean_height_0(_S161), roughness_20), mix(1.0f, 0.66666668653488159f, roughness_20));
    return seen_4;
}

struct TracedSegment_0
{
     origin_8 : vec3<f32>,
     tmin_2 : f32,
     direction_10 : vec3<f32>,
     tmax_3 : f32,
};

struct PathDepth_0
{
     wanted_0 : bool,
     ray_4 : TracedSegment_0,
     hit_3 : bool,
     position_13 : vec3<f32>,
     albedo_11 : vec3<f32>,
     normal_4 : vec3<f32>,
};

fn russian_roulette_survives_0( bounce_1 : u32,  throughput_1 : ptr<function, vec3<f32>>,  rng_6 : ptr<function, PathRng_0>) -> bool
{
    if((bounce_1 < u32(3)))
    {
        return true;
    }
    var survival_0 : f32 = clamp(max((*throughput_1).x, max((*throughput_1).y, (*throughput_1).z)), 0.05000000074505806f, 0.94999998807907104f);
    var _S162 : f32 = rng_next_0(&((*rng_6)));
    if((_S162 > survival_0))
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
     position_14 : vec3<f32>,
     geometric_normal_0 : vec3<f32>,
     normal_5 : vec3<f32>,
     tangent_1 : vec4<f32>,
     uv0_3 : vec2<f32>,
     uv1_3 : vec2<f32>,
     color_2 : vec4<f32>,
     material_3 : u32,
     front_face_0 : bool,
};

fn transform_normal_0( world_to_object_1 : array<vec4<f32>, i32(3)>,  n_13 : vec3<f32>) -> vec3<f32>
{
    return world_to_object_1[i32(0)].xyz * vec3<f32>(n_13.x) + world_to_object_1[i32(1)].xyz * vec3<f32>(n_13.y) + world_to_object_1[i32(2)].xyz * vec3<f32>(n_13.z);
}

fn shows_front_0( wound_front_0 : bool,  unsure_0 : bool,  normal_6 : vec3<f32>,  to_viewer_0 : vec3<f32>) -> bool
{
    var _S163 : bool;
    if(unsure_0)
    {
        _S163 = ((dot(normal_6, to_viewer_0)) >= 0.0f);
    }
    else
    {
        _S163 = wound_front_0;
    }
    return _S163;
}

fn trace_surface_0( ray_6 : TraceRay_0,  hit_4 : TraceHit_0) -> TraceSurface_0
{
    var tri_2 : vec4<u32> = tracerTriangles_0[hit_4.triangle_0];
    var inst_2 : TraceInstance_0 = load_instance_0(hit_4.instance_0);
    var _S164 : f32 = hit_4.barycentrics_0.x;
    var _S165 : f32 = hit_4.barycentrics_0.y;
    var _S166 : f32 = 1.0f - _S164 - _S165;
    var _S167 : u32 = tri_2.x;
    var p0_2 : vec3<f32> = trace_position_0(_S167);
    var _S168 : u32 = tri_2.y;
    var p1_2 : vec3<f32> = trace_position_0(_S168);
    var _S169 : u32 = tri_2.z;
    var p2_2 : vec3<f32> = trace_position_0(_S169);
    var a_7 : TraceVertex_0 = load_vertex_0(_S167);
    var b_7 : TraceVertex_0 = load_vertex_0(_S168);
    var c_8 : TraceVertex_0 = load_vertex_0(_S169);
    var s_11 : TraceSurface_0;
    s_11.position_14 = ray_6.origin_0 + ray_6.direction_4 * vec3<f32>(hit_4.t_3);
    s_11.geometric_normal_0 = normalize(transform_normal_0(inst_2.world_to_object_0, cross(p1_2 - p0_2, p2_2 - p0_2)));
    var n_14 : vec3<f32> = transform_normal_0(inst_2.world_to_object_0, a_7.normal_1 * vec3<f32>(_S166) + b_7.normal_1 * vec3<f32>(_S164) + c_8.normal_1 * vec3<f32>(_S165));
    var _S170 : vec3<f32>;
    if(((dot(n_14, n_14)) > 1.00000000317107685e-30f))
    {
        _S170 = normalize(n_14);
    }
    else
    {
        _S170 = s_11.geometric_normal_0;
    }
    s_11.normal_5 = _S170;
    var _S171 : vec4<f32> = vec4<f32>(_S166);
    var _S172 : vec4<f32> = vec4<f32>(_S164);
    var _S173 : vec4<f32> = vec4<f32>(_S165);
    var t_5 : vec4<f32> = a_7.tangent_0 * _S171 + b_7.tangent_0 * _S172 + c_8.tangent_0 * _S173;
    var tw_0 : vec3<f32> = transform_vector_0(inst_2.object_to_world_0, t_5.xyz);
    var mirror_2 : f32;
    if((((inst_2.flags_1) & (u32(1)))) != u32(0))
    {
        mirror_2 = -1.0f;
    }
    else
    {
        mirror_2 = 1.0f;
    }
    if(((dot(tw_0, tw_0)) > 1.00000000317107685e-30f))
    {
        _S170 = normalize(tw_0);
    }
    else
    {
        _S170 = vec3<f32>(0.0f, 0.0f, 0.0f);
    }
    var _S174 : f32;
    if(((t_5.w) < 0.0f))
    {
        _S174 = -1.0f;
    }
    else
    {
        _S174 = 1.0f;
    }
    s_11.tangent_1 = vec4<f32>(_S170, _S174 * mirror_2);
    var _S175 : vec2<f32> = vec2<f32>(_S166);
    var _S176 : vec2<f32> = vec2<f32>(_S164);
    var _S177 : vec2<f32> = vec2<f32>(_S165);
    s_11.uv0_3 = a_7.uv0_0 * _S175 + b_7.uv0_0 * _S176 + c_8.uv0_0 * _S177;
    s_11.uv1_3 = a_7.uv1_0 * _S175 + b_7.uv1_0 * _S176 + c_8.uv1_0 * _S177;
    s_11.color_2 = a_7.color_0 * _S171 + b_7.color_0 * _S172 + c_8.color_0 * _S173;
    s_11.material_3 = ((tri_2.w) & (u32(16777215)));
    var wound_front_1 : bool = ((dot(s_11.geometric_normal_0, ray_6.direction_4)) < 0.0f);
    var _S178 : bool = shows_front_0(wound_front_1, (((inst_2.flags_1) & (u32(2)))) != u32(0), s_11.normal_5, - ray_6.direction_4);
    s_11.front_face_0 = _S178;
    if(_S178 != wound_front_1)
    {
        s_11.geometric_normal_0 = - s_11.geometric_normal_0;
    }
    return s_11;
}

fn tangent_space_normal_0( texel_1 : vec3<f32>,  scale_1 : f32) -> vec3<f32>
{
    var n_15 : vec3<f32> = texel_1 * vec3<f32>(2.0f) - vec3<f32>(1.0f);
    if((texel_1.z) == 0.0f)
    {
        n_15[i32(2)] = sqrt(saturate(1.0f - dot(n_15.xy, n_15.xy)));
    }
    return vec3<f32>(n_15.xy * vec2<f32>(scale_1), n_15.z);
}

fn normalize_or_0( v_18 : vec3<f32>,  fallback_0 : vec3<f32>) -> vec3<f32>
{
    var _S179 : vec3<f32>;
    if(((dot(v_18, v_18)) > 1.00000000317107685e-30f))
    {
        _S179 = normalize(v_18);
    }
    else
    {
        _S179 = fallback_0;
    }
    return _S179;
}

fn apply_normal_map_0( normal_7 : vec3<f32>,  tangent_2 : vec4<f32>,  tangent_normal_0 : vec3<f32>,  front_face_1 : bool) -> vec3<f32>
{
    var _S180 : vec3<f32> = tangent_2.xyz;
    var t_6 : vec3<f32> = normalize_or_0(_S180 - normal_7 * vec3<f32>(dot(normal_7, _S180)), vec3<f32>(0.0f));
    var mapped_0 : vec3<f32> = normalize_or_0((((mat3x3<f32>(t_6, cross(normal_7, t_6) * vec3<f32>(tangent_2.w), normal_7)) * (tangent_normal_0))), normal_7);
    var _S181 : vec3<f32>;
    if(front_face_1)
    {
        _S181 = mapped_0;
    }
    else
    {
        _S181 = - mapped_0;
    }
    return _S181;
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

fn material_layers_0( lobes_1 : vec4<f32>,  sheen_3 : vec4<f32>,  normal_8 : vec3<f32>,  tangent_3 : vec4<f32>,  front_face_2 : bool) -> SurfaceLayers_0
{
    var layers_13 : SurfaceLayers_0 = no_layers_0();
    layers_13.coat_0 = lobes_1.x;
    layers_13.coat_roughness_0 = max(lobes_1.y, 0.045000001788139343f);
    var _S182 : vec3<f32>;
    if(front_face_2)
    {
        _S182 = normal_8;
    }
    else
    {
        _S182 = - normal_8;
    }
    layers_13.coat_normal_0 = _S182;
    layers_13.sheen_0 = sheen_3.xyz;
    layers_13.sheen_roughness_0 = max(sheen_3.w, 0.070000000298023224f);
    layers_13.anisotropy_0 = lobes_1.z;
    var _S183 : vec3<f32> = tangent_3.xyz;
    var t_7 : vec3<f32> = normalize_or_0(_S183 - normal_8 * vec3<f32>(dot(normal_8, _S183)), vec3<f32>(0.0f));
    var _S184 : f32 = lobes_1.w;
    layers_13.stretch_0 = vec3<f32>(cos(_S184)) * t_7 + vec3<f32>((sin(_S184) * tangent_3.w)) * cross(normal_8, t_7);
    return layers_13;
}

fn shade_hit_0( ray_7 : TraceRay_0,  hit_5 : TraceHit_0) -> TracedSurface_0
{
    var s_12 : TraceSurface_0 = trace_surface_0(ray_7, hit_5);
    var m_6 : TraceMaterial_0 = load_material_0(s_12.material_3);
    var base_4 : vec4<f32> = sample_material_slot_0(s_12.material_3, m_6, u32(0), s_12.uv0_3, s_12.uv1_3, 0.0f);
    var mr_0 : vec4<f32> = sample_material_slot_0(s_12.material_3, m_6, u32(1), s_12.uv0_3, s_12.uv1_3, 0.0f);
    var normal_9 : vec4<f32> = sample_material_slot_0(s_12.material_3, m_6, u32(2), s_12.uv0_3, s_12.uv1_3, 0.0f);
    var emission_0 : vec4<f32> = sample_material_slot_0(s_12.material_3, m_6, u32(3), s_12.uv0_3, s_12.uv1_3, 0.0f);
    var occlusion_2 : vec4<f32> = sample_material_slot_0(s_12.material_3, m_6, u32(4), s_12.uv0_3, s_12.uv1_3, 0.0f);
    var o_11 : TracedSurface_0;
    o_11.position_0 = s_12.position_14;
    var _S185 : vec3<f32>;
    if(s_12.front_face_0)
    {
        _S185 = s_12.geometric_normal_0;
    }
    else
    {
        _S185 = - s_12.geometric_normal_0;
    }
    o_11.face_normal_0 = _S185;
    o_11.normal_0 = apply_normal_map_0(s_12.normal_5, s_12.tangent_1, tangent_space_normal_0(normal_9.xyz, m_6.normal_scale_0), s_12.front_face_0);
    o_11.albedo_0 = m_6.base_color_0.xyz * base_4.xyz * s_12.color_2.xyz;
    o_11.emissive_0 = m_6.emissive_1 * emission_0.xyz;
    o_11.metallic_0 = material_metallic_0(m_6.metallic_7, mr_0.z);
    o_11.dielectric_0 = m_6.dielectric_2;
    o_11.roughness_0 = material_roughness_0(m_6.roughness_13, mr_0.y);
    o_11.occlusion_0 = material_occlusion_0(m_6.occlusion_strength_0, occlusion_2.x);
    o_11.unlit_0 = (((m_6.flags_2) & (u32(8)))) != u32(0);
    o_11.layers_0 = material_layers_0(m_6.lobes_0, m_6.sheen_1, s_12.normal_5, s_12.tangent_1, s_12.front_face_0);
    return o_11;
}

fn ggx_energy_coordinates_0( n_dot_v_3 : f32,  roughness_21 : f32) -> vec2<f32>
{
    var low_0 : vec2<f32> = vec2<f32>(pow(9.9999997473787516e-05f, 0.3333333432674408f), sqrt(0.045000001788139343f));
    return (vec2<f32>(pow(clamp(n_dot_v_3, 9.9999997473787516e-05f, 1.0f), 0.3333333432674408f), sqrt(clamp(roughness_21, 0.045000001788139343f, 1.0f))) - low_0) / (vec2<f32>(1.0f) - low_0);
}

fn ggx_energy_weights_0( f_1 : f32) -> vec4<f32>
{
    var g_1 : f32 = 1.0f - f_1;
    return vec4<f32>(g_1 * g_1 * g_1, 4.0f - 6.0f * f_1 * f_1 + 3.0f * f_1 * f_1 * f_1, 4.0f - 6.0f * g_1 * g_1 + 3.0f * g_1 * g_1 * g_1, f_1 * f_1 * f_1) / vec4<f32>(6.0f);
}

const GGX_ENERGY_COEFFICIENTS_0 : array<vec2<f32>, i32(196)> = array<vec2<f32>, i32(196)>( vec2<f32>(0.037553600966930389f, 3.0516560077667236f), vec2<f32>(0.039639599621295929f, 0.65487277507781982f), vec2<f32>(0.072967797517776489f, 0.51261270046234131f), vec2<f32>(0.17118540406227112f, 0.62788808345794678f), vec2<f32>(0.30981320142745972f, 0.50604218244552612f), vec2<f32>(0.44191190600395203f, 0.40881091356277466f), vec2<f32>(0.55946820974349976f, 0.28783369064331055f), vec2<f32>(0.65159928798675537f, 0.20042069256305695f), vec2<f32>(0.70950692892074585f, 0.12844389677047729f), vec2<f32>(0.73192507028579712f, 0.082023896276950836f), vec2<f32>(0.7161983847618103f, 0.050054199993610382f), vec2<f32>(0.66943138837814331f, 0.031127000227570534f), vec2<f32>(0.59648841619491577f, 0.01862730085849762f), vec2<f32>(0.50741302967071533f, 0.012810300104320049f), vec2<f32>(-0.0093083996325731277f, -0.050965100526809692f), vec2<f32>(0.032676901668310165f, 0.88316977024078369f), vec2<f32>(0.11045809835195541f, 0.81648111343383789f), vec2<f32>(0.20676289498806f, 0.65160852670669556f), vec2<f32>(0.32054820656776428f, 0.53221142292022705f), vec2<f32>(0.4455254077911377f, 0.40326109528541565f), vec2<f32>(0.56171208620071411f, 0.2928445041179657f), vec2<f32>(0.65319478511810303f, 0.19869279861450195f), vec2<f32>(0.71095079183578491f, 0.12985430657863617f), vec2<f32>(0.7316511869430542f, 0.081501200795173645f), vec2<f32>(0.71713531017303467f, 0.050520800054073334f), vec2<f32>(0.66998302936553955f, 0.030874399468302727f), vec2<f32>(0.59695768356323242f, 0.01905369944870472f), vec2<f32>(0.50688481330871582f, 0.011363600380718708f), vec2<f32>(0.010585299693048f, 0.99188041687011719f), vec2<f32>(0.0020731999538838863f, 0.40556570887565613f), vec2<f32>(0.058628499507904053f, 0.55259382724761963f), vec2<f32>(0.16572730243206024f, 0.58792608976364136f), vec2<f32>(0.29784908890724182f, 0.50322818756103516f), vec2<f32>(0.4318917989730835f, 0.39728268980979919f), vec2<f32>(0.55288940668106079f, 0.2878929078578949f), vec2<f32>(0.64753270149230957f, 0.19779230654239655f), vec2<f32>(0.70724570751190186f, 0.12865540385246277f), vec2<f32>(0.72979277372360229f, 0.081281803548336029f), vec2<f32>(0.71553927659988403f, 0.050132200121879578f), vec2<f32>(0.66890257596969604f, 0.030810099095106125f), vec2<f32>(0.59605568647384644f, 0.018810199573636055f), vec2<f32>(0.50637918710708618f, 0.011774799786508083f), vec2<f32>(0.045746300369501114f, 1.025954008102417f), vec2<f32>(0.037434399127960205f, 0.88119810819625854f), vec2<f32>(0.044262498617172241f, 0.52496278285980225f), vec2<f32>(0.11310549825429916f, 0.46600010991096497f), vec2<f32>(0.23485749959945679f, 0.4375700056552887f), vec2<f32>(0.37963598966598511f, 0.36149460077285767f), vec2<f32>(0.51556599140167236f, 0.27323558926582336f), vec2<f32>(0.622580885887146f, 0.18986819684505463f), vec2<f32>(0.69136160612106323f, 0.12518900632858276f), vec2<f32>(0.71929609775543213f, 0.079071700572967529f), vec2<f32>(0.70917361974716187f, 0.049000799655914307f), vec2<f32>(0.66434282064437866f, 0.029954699799418449f), vec2<f32>(0.59224581718444824f, 0.018370399251580238f), vec2<f32>(0.5022997260093689f, 0.0110470000654459f), vec2<f32>(0.1206125020980835f, 0.77379542589187622f), vec2<f32>(0.12222660332918167f, 0.83616697788238525f), vec2<f32>(0.11106769740581512f, 0.74211102724075317f), vec2<f32>(0.12635010480880737f, 0.50614690780639648f), vec2<f32>(0.20402370393276215f, 0.39524701237678528f), vec2<f32>(0.32609659433364868f, 0.32315808534622192f), vec2<f32>(0.46191799640655518f, 0.24740250408649445f), vec2<f32>(0.57957160472869873f, 0.17592360079288483f), vec2<f32>(0.66025441884994507f, 0.11711639910936356f), vec2<f32>(0.69881141185760498f, 0.074622303247451782f), vec2<f32>(0.69453942775726318f, 0.046205401420593262f), vec2<f32>(0.65352827310562134f, 0.028243200853466988f), vec2<f32>(0.582955002784729f, 0.017136299982666969f), vec2<f32>(0.49382159113883972f, 0.010423099622130394f), vec2<f32>(0.26457729935646057f, 0.79617220163345337f), vec2<f32>(0.25447279214859009f, 0.71848297119140625f), vec2<f32>(0.24372699856758118f, 0.67536389827728271f), vec2<f32>(0.22911170125007629f, 0.58072292804718018f), vec2<f32>(0.24631629884243011f, 0.4128555953502655f), vec2<f32>(0.32152768969535828f, 0.3022313117980957f), vec2<f32>(0.42885839939117432f, 0.22238540649414062f), vec2<f32>(0.53810352087020874f, 0.157231405377388f), vec2<f32>(0.6227080225944519f, 0.10510919988155365f), vec2<f32>(0.66763401031494141f, 0.067231200635433197f), vec2<f32>(0.67200499773025513f, 0.041613798588514328f), vec2<f32>(0.63588422536849976f, 0.025304500013589859f), vec2<f32>(0.56762188673019409f, 0.015184500254690647f), vec2<f32>(0.47794249653816223f, 0.0090939002111554146f), vec2<f32>(0.43767940998077393f, 0.52778768539428711f), vec2<f32>(0.43497830629348755f, 0.55565857887268066f), vec2<f32>(0.42141589522361755f, 0.53836488723754883f), vec2<f32>(0.4008432924747467f, 0.49193951487541199f), vec2<f32>(0.37870550155639648f, 0.40763860940933228f), vec2<f32>(0.38813981413841248f, 0.28910300135612488f), vec2<f32>(0.44539439678192139f, 0.20043960213661194f), vec2<f32>(0.52257758378982544f, 0.13623130321502686f), vec2<f32>(0.59163397550582886f, 0.08995489776134491f), vec2<f32>(0.63798898458480835f, 0.057067699730396271f), vec2<f32>(0.64467430114746094f, 0.035208698362112045f), vec2<f32>(0.61179417371749878f, 0.021161999553442001f), vec2<f32>(0.5443912148475647f, 0.01255400013178587f), vec2<f32>(0.45556539297103882f, 0.0071943001821637154f), vec2<f32>(0.63681560754776001f, 0.37943580746650696f), vec2<f32>(0.63195270299911499f, 0.36018449068069458f), vec2<f32>(0.62122827768325806f, 0.35363009572029114f), vec2<f32>(0.59902858734130859f, 0.34027791023254395f), vec2<f32>(0.56643378734588623f, 0.30496558547019958f), vec2<f32>(0.5314096212387085f, 0.24438419938087463f), vec2<f32>(0.52357661724090576f, 0.16980840265750885f), vec2<f32>(0.5474010705947876f, 0.11221110075712204f), vec2<f32>(0.58856910467147827f, 0.071839697659015656f), vec2<f32>(0.61636549234390259f, 0.044951301068067551f), vec2<f32>(0.61752068996429443f, 0.027303200215101242f), vec2<f32>(0.58241552114486694f, 0.016233699396252632f), vec2<f32>(0.51425069570541382f, 0.0093830004334449768f), vec2<f32>(0.42317068576812744f, 0.0054049999453127384f), vec2<f32>(0.81267541646957397f, 0.17737489938735962f), vec2<f32>(0.81089460849761963f, 0.18592619895935059f), vec2<f32>(0.80203372240066528f, 0.18450069427490234f), vec2<f32>(0.78451091051101685f, 0.17923450469970703f), vec2<f32>(0.75236481428146362f, 0.17097190022468567f), vec2<f32>(0.70702672004699707f, 0.15113990008831024f), vec2<f32>(0.65327489376068115f, 0.11831910163164139f), vec2<f32>(0.62291878461837769f, 0.080542996525764465f), vec2<f32>(0.61463671922683716f, 0.051355399191379547f), vec2<f32>(0.61291992664337158f, 0.031513098627328873f), vec2<f32>(0.59584552049636841f, 0.018898999318480492f), vec2<f32>(0.5510483980178833f, 0.011001300066709518f), vec2<f32>(0.4772191047668457f, 0.0062648002058267593f), vec2<f32>(0.38401719927787781f, 0.0033825000282377005f), vec2<f32>(0.93769299983978271f, 0.067987002432346344f), vec2<f32>(0.93442130088806152f, 0.062844499945640564f), vec2<f32>(0.92932981252670288f, 0.062490198761224747f), vec2<f32>(0.91649138927459717f, 0.062854699790477753f), vec2<f32>(0.89388298988342285f, 0.061788100749254227f), vec2<f32>(0.85349130630493164f, 0.060242399573326111f), vec2<f32>(0.79553717374801636f, 0.054342899471521378f), vec2<f32>(0.72840338945388794f, 0.042959801852703094f), vec2<f32>(0.67323261499404907f, 0.029264500364661217f), vec2<f32>(0.63030177354812622f, 0.01836870051920414f), vec2<f32>(0.58399122953414917f, 0.010949400253593922f), vec2<f32>(0.5202292799949646f, 0.0063193999230861664f), vec2<f32>(0.43539279699325562f, 0.0035077000502496958f), vec2<f32>(0.33793559670448303f, 0.0019296000245958567f), vec2<f32>(0.99163192510604858f, 0.0048468997702002525f), vec2<f32>(0.99116522073745728f, 0.0079667996615171432f), vec2<f32>(0.98792862892150879f, 0.0080693000927567482f), vec2<f32>(0.98114508390426636f, 0.0078320000320672989f), vec2<f32>(0.96755552291870117f, 0.0086650997400283813f), vec2<f32>(0.94221091270446777f, 0.0096126003190875053f), vec2<f32>(0.89904522895812988f, 0.011190500110387802f), vec2<f32>(0.83300900459289551f, 0.011757499538362026f), vec2<f32>(0.75132989883422852f, 0.010313199833035469f), vec2<f32>(0.66817468404769897f, 0.0073938998393714428f), vec2<f32>(0.58449500799179077f, 0.0046966997906565666f), vec2<f32>(0.49239379167556763f, 0.0027479999698698521f), vec2<f32>(0.39069679379463196f, 0.0015397999668493867f), vec2<f32>(0.28739228844642639f, 0.00080069998512044549f), vec2<f32>(1.0003083944320679f, 0.001324899960309267f), vec2<f32>(1.0005995035171509f, -0.0010415000142529607f), vec2<f32>(0.99918842315673828f, -0.001095099956728518f), vec2<f32>(0.99662727117538452f, -0.00078689999645575881f), vec2<f32>(0.99067902565002441f, -0.00099460000637918711f), vec2<f32>(0.9789891242980957f, -0.00078649999340996146f), vec2<f32>(0.95506691932678223f, -0.00063089997274801135f), vec2<f32>(0.90853261947631836f, -4.8499998229090124e-05f), vec2<f32>(0.83005660772323608f, 0.00064739998197183013f), vec2<f32>(0.72199207544326782f, 0.0010636999504640698f), vec2<f32>(0.59814202785491943f, 0.00094429997261613607f), vec2<f32>(0.46943360567092896f, 0.00065719999838620424f), vec2<f32>(0.34491020441055298f, 0.00038939999649301171f), vec2<f32>(0.23603999614715576f, 0.00023839999630581588f), vec2<f32>(0.99982082843780518f, -0.0022625999990850687f), vec2<f32>(0.99921691417694092f, 0.00083259999519214034f), vec2<f32>(0.99951702356338501f, 0.00091000000247731805f), vec2<f32>(0.99938511848449707f, 0.00050560000818222761f), vec2<f32>(0.9986388087272644f, 0.00080109998816624284f), vec2<f32>(0.99591022729873657f, 0.00060789997223764658f), vec2<f32>(0.98590642213821411f, 0.00062870001420378685f), vec2<f32>(0.95896798372268677f, 0.00030819998937658966f), vec2<f32>(0.89731162786483765f, -5.1099999836878851e-05f), vec2<f32>(0.78470510244369507f, -0.00027940000290982425f), vec2<f32>(0.62571001052856445f, -0.00019700000120792538f), vec2<f32>(0.45251798629760742f, -0.00010209999891230837f), vec2<f32>(0.29973480105400085f, -3.3299998904112726e-05f), vec2<f32>(0.18639770150184631f, -3.4600001526996493e-05f), vec2<f32>(1.0049622058868408f, 0.0091308001428842545f), vec2<f32>(1.0013868808746338f, -0.0024170998949557543f), vec2<f32>(1.0036776065826416f, -0.0027135000564157963f), vec2<f32>(1.0048162937164307f, -0.0012006999459117651f), vec2<f32>(1.008644700050354f, -0.0023252000100910664f), vec2<f32>(1.0113898515701294f, -0.0016758999554440379f), vec2<f32>(1.0123437643051147f, -0.0019672000780701637f), vec2<f32>(0.99929207563400269f, -0.0011944000143557787f), vec2<f32>(0.95524948835372925f, -0.00035449999268166721f), vec2<f32>(0.85058838129043579f, 0.00027970000519417226f), vec2<f32>(0.6671786904335022f, 0.00011629999789875001f), vec2<f32>(0.44304949045181274f, 1.5300000086426735e-05f), vec2<f32>(0.25579911470413208f, -5.6400000175926834e-05f), vec2<f32>(0.14276920258998871f, 4.659999831346795e-05f) );
fn ggx_energy_fit_0( t_8 : vec2<f32>) -> vec2<f32>
{
    var x_10 : vec2<f32> = t_8 * vec2<f32>(11.0f) + vec2<f32>(1.0f);
    var cell_1 : vec2<f32> = clamp(floor(x_10), vec2<f32>(1.0f), vec2<f32>(11.0f));
    var _S186 : f32 = cell_1.x;
    var _S187 : vec4<f32> = ggx_energy_weights_0(x_10.x - _S186);
    var _S188 : f32 = cell_1.y;
    var _S189 : vec4<f32> = ggx_energy_weights_0(x_10.y - _S188);
    var _S190 : i32 = i32(_S186 - 1.0f) * i32(14) + i32(_S188 - 1.0f);
    var _S191 : vec2<f32> = vec2<f32>(0.0f);
    var i_2 : i32 = i32(0);
    var e_2 : vec2<f32> = _S191;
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
        var row_0 : vec2<f32> = _S191;
        loop
        {
            if((j_0 < i32(4)))
            {
            }
            else
            {
                break;
            }
            var row_1 : vec2<f32> = row_0 + GGX_ENERGY_COEFFICIENTS_0[_S190 + i_2 * i32(14) + j_0] * vec2<f32>(_S189[j_0]);
            j_0 = j_0 + i32(1);
            row_0 = row_1;
        }
        var e_3 : vec2<f32> = e_2 + row_0 * vec2<f32>(_S187[i_2]);
        i_2 = i_2 + i32(1);
        e_2 = e_3;
    }
    return e_2;
}

fn ggx_energy_0( n_dot_v_4 : f32,  roughness_22 : f32) -> vec2<f32>
{
    return ggx_energy_fit_0(ggx_energy_coordinates_0(n_dot_v_4, roughness_22));
}

fn sheen_energy_0( n_dot_v_5 : f32,  roughness_23 : f32) -> f32
{
    var u_5 : f32 = 2.0f * sqrt(clamp(n_dot_v_5, 9.9999997473787516e-05f, 1.0f)) - 1.0f;
    var _S192 : vec4<f32> = vec4<f32>((2.7000000476837158f * sqrt(clamp(roughness_23, 0.070000000298023224f, 1.0f)) - 1.7000000476837158f));
    var _S193 : f32 = u_5 * u_5;
    return exp(dot(((((vec4<f32>(0.62050002813339233f, 1.2259500026702881f, 0.1979299932718277f, -0.2125999927520752f) * _S192 + vec4<f32>(-1.1440900564193726f, -2.0266199111938477f, -1.0843700170516968f, -0.11653999984264374f)) * _S192 + vec4<f32>(0.33842000365257263f, 1.5206600427627563f, 1.5649000406265259f, 0.45194000005722046f)) * _S192 + vec4<f32>(0.027739999815821648f, -1.8876199722290039f, -1.3797199726104736f, -0.24627000093460083f)) * _S192 + vec4<f32>(0.67765998840332031f, 2.0054600238800049f, 1.4270700216293335f, 0.49434998631477356f)) * _S192 + vec4<f32>(-1.1346999406814575f, -1.7041300535202026f, -0.94463998079299927f, -0.4380899965763092f), vec4<f32>(1.0f, u_5, _S193, _S193 * u_5)));
}

fn stretched_alpha_0( roughness_24 : f32,  strength_1 : f32) -> vec2<f32>
{
    var _S194 : f32 = max(roughness_24, 0.045000001788139343f);
    var across_3 : f32 = _S194 * _S194;
    return vec2<f32>(mix(across_3, 1.0f, strength_1 * strength_1), across_3);
}

fn sample_ggx_visible_normal_0( v_19 : vec3<f32>,  alpha_5 : f32,  u_6 : vec2<f32>) -> vec3<f32>
{
    var vh_0 : vec3<f32> = normalize(vec3<f32>(alpha_5 * v_19.x, alpha_5 * v_19.y, v_19.z));
    var _S195 : f32 = vh_0.x;
    var _S196 : f32 = vh_0.y;
    var length_squared_0 : f32 = _S195 * _S195 + _S196 * _S196;
    var t1_2 : vec3<f32>;
    if((length_squared_0 > 0.0f))
    {
        t1_2 = vec3<f32>(- _S196, _S195, 0.0f) / vec3<f32>(sqrt(length_squared_0));
    }
    else
    {
        t1_2 = vec3<f32>(1.0f, 0.0f, 0.0f);
    }
    var r_3 : f32 = sqrt(u_6.x);
    var phi_0 : f32 = 6.2831854820251465f * u_6.y;
    var p1_3 : f32 = r_3 * cos(phi_0);
    var s_13 : f32 = 0.5f * (1.0f + vh_0.z);
    var _S197 : f32 = 1.0f - p1_3 * p1_3;
    var p2_3 : f32 = (1.0f - s_13) * sqrt(max(_S197, 0.0f)) + s_13 * (r_3 * sin(phi_0));
    var nh_0 : vec3<f32> = vec3<f32>(p1_3) * t1_2 + vec3<f32>(p2_3) * cross(vh_0, t1_2) + vec3<f32>(sqrt(max(_S197 - p2_3 * p2_3, 0.0f))) * vh_0;
    return normalize(vec3<f32>(alpha_5 * nh_0.x, alpha_5 * nh_0.y, max(nh_0.z, 9.99999997475242708e-07f)));
}

fn stretched_normal_0( v_20 : vec3<f32>,  alpha_6 : vec2<f32>,  u_7 : vec2<f32>) -> vec3<f32>
{
    var h_4 : vec3<f32> = sample_ggx_visible_normal_0(normalize(vec3<f32>(alpha_6 * v_20.xy, v_20.z)), 1.0f, u_7);
    return normalize(vec3<f32>(alpha_6 * h_4.xy, h_4.z));
}

fn stretched_energy_0( v_21 : vec3<f32>,  alpha_7 : vec2<f32>) -> vec2<f32>
{
    var view_0 : vec3<f32> = vec3<f32>(v_21.xy, max(v_21.z, 9.9999997473787516e-05f));
    var _S198 : vec2<f32> = vec2<f32>(0.0f);
    var i_3 : u32 = u32(0);
    var kept_1 : vec2<f32> = _S198;
    loop
    {
        if((i_3 < u32(32)))
        {
        }
        else
        {
            break;
        }
        var _S199 : f32 = f32(i_3);
        var h_5 : vec3<f32> = stretched_normal_0(view_0, alpha_7, vec2<f32>((_S199 + 0.5f) / 32.0f, fract(_S199 * 0.6180340051651001f + 0.90625f)));
        var v_dot_h_0 : f32 = dot(view_0, h_5);
        var l_13 : vec3<f32> = vec3<f32>((2.0f * v_dot_h_0)) * h_5 - view_0;
        if(((l_13.z) <= 0.0f))
        {
            i_3 = i_3 + u32(1);
            continue;
        }
        var grazing_0 : f32 = pow(clamp(1.0f - v_dot_h_0, 0.0f, 1.0f), 5.0f);
        kept_1 = kept_1 + vec2<f32>(stretched_masking_0(l_13, alpha_7, true)) * vec2<f32>(1.0f - grazing_0, grazing_0);
        i_3 = i_3 + u32(1);
    }
    var aside_3 : vec2<f32> = alpha_7 * view_0.xy;
    var _S200 : f32 = view_0.z;
    return kept_1 * vec2<f32>((stretched_masking_0(view_0, alpha_7, true) / (2.0f * _S200 / (_S200 + sqrt(dot(aside_3, aside_3) + _S200 * _S200)) * 32.0f)));
}

fn layers_toward_0( layers_14 : ptr<function, SurfaceLayers_0>,  n_16 : vec3<f32>,  v_22 : vec3<f32>,  roughness_25 : f32) -> vec2<f32>
{
    if((((*layers_14).coat_0) > 0.0f))
    {
        if(((dot((*layers_14).coat_normal_0, v_22)) < 9.9999997473787516e-05f))
        {
            (*layers_14).coat_normal_0 = n_16;
        }
        (*layers_14).coat_energy_0 = ggx_energy_0(dot((*layers_14).coat_normal_0, v_22), (*layers_14).coat_roughness_0);
    }
    if(has_sheen_0((*layers_14)))
    {
        (*layers_14).sheen_seen_0 = sheen_energy_0(dot(n_16, v_22), (*layers_14).sheen_roughness_0);
    }
    if((((*layers_14).anisotropy_0) > 0.0f))
    {
        var stretch_4 : vec3<f32> = (*layers_14).stretch_0 - n_16 * vec3<f32>(dot(n_16, (*layers_14).stretch_0));
        if(((dot(stretch_4, stretch_4)) < 9.9999997473787516e-05f))
        {
            (*layers_14).anisotropy_0 = 0.0f;
        }
        else
        {
            var _S201 : vec3<f32> = normalize(stretch_4);
            (*layers_14).stretch_0 = _S201;
            var _S202 : vec2<f32> = stretched_alpha_0(roughness_25, (*layers_14).anisotropy_0);
            (*layers_14).stretch_alpha_0 = _S202;
            return stretched_energy_0(stretched_frame_0(n_16, _S201, v_22), _S202);
        }
    }
    return ggx_energy_0(dot(n_16, v_22), roughness_25);
}

fn denoise_on_plane_0( centre_1 : vec3<f32>,  position_15 : vec3<f32>,  normal_10 : vec3<f32>,  distance_7 : f32) -> bool
{
    return ((abs(dot(normal_10, centre_1 - position_15))) <= (0.0099999997764825821f * distance_7));
}

fn layers_transmission_0( layers_15 : SurfaceLayers_0) -> f32
{
    return coat_transmission_0(layers_15) * sheen_transmission_0(layers_15);
}

fn layered_albedo_0( below_3 : vec3<f32>,  layers_16 : SurfaceLayers_0) -> vec3<f32>
{
    return below_3 * vec3<f32>(layers_transmission_0(layers_16)) + sheen_albedo_0(layers_16) * vec3<f32>(coat_transmission_0(layers_16)) + vec3<f32>(coat_albedo_0(layers_16));
}

fn denoise_albedo_0( albedo_12 : vec3<f32>,  metallic_11 : f32,  reflectance_11 : vec3<f32>,  fog_left_0 : vec3<f32>) -> vec3<f32>
{
    var _S203 : vec3<f32> = vec3<f32>(1.0f);
    return mix(_S203, clamp(albedo_12 * vec3<f32>((1.0f - metallic_11)) + reflectance_11, vec3<f32>(0.019999999552965164f), _S203), fog_left_0);
}

struct Bounce_0
{
     direction_11 : vec3<f32>,
     weight_1 : vec3<f32>,
};

fn has_layers_0( layers_17 : SurfaceLayers_0) -> bool
{
    var _S204 : bool;
    if(((layers_17.coat_0) > 0.0f))
    {
        _S204 = true;
    }
    else
    {
        _S204 = has_sheen_0(layers_17);
    }
    if(_S204)
    {
        _S204 = true;
    }
    else
    {
        _S204 = ((layers_17.anisotropy_0) > 0.0f);
    }
    return _S204;
}

fn specular_lobe_probability_0( albedo_13 : vec3<f32>,  metallic_12 : f32,  reflectance_12 : vec4<f32>,  n_dot_v_6 : f32) -> f32
{
    const LUMA_0 : vec3<f32> = vec3<f32>(0.2125999927520752f, 0.71520000696182251f, 0.072200000286102295f);
    var fresnel_0 : vec3<f32> = fresnel_schlick_0(n_dot_v_6, reflectance_12);
    var specular_0 : f32 = dot(fresnel_0, LUMA_0);
    return clamp(specular_0 / max(specular_0 + dot((vec3<f32>(1.0f) - fresnel_0) * vec3<f32>((1.0f - metallic_12)) * albedo_13, LUMA_0), 9.99999997475242708e-07f), 0.10000000149011612f, 1.0f);
}

fn ggx_visible_normal_pdf_0( n_dot_v_7 : f32,  n_dot_h_3 : f32,  alpha_8 : f32) -> f32
{
    var a2_1 : f32 = alpha_8 * alpha_8;
    var d_5 : f32 = n_dot_h_3 * n_dot_h_3 * (a2_1 - 1.0f) + 1.0f;
    return a2_1 / (3.1415927410125732f * d_5 * d_5) * (2.0f * n_dot_v_7 / (n_dot_v_7 + sqrt(a2_1 + (1.0f - a2_1) * n_dot_v_7 * n_dot_v_7))) / (4.0f * n_dot_v_7);
}

fn brdf_sampled_0( n_17 : vec3<f32>,  v_23 : vec3<f32>,  l_14 : vec3<f32>,  albedo_14 : vec3<f32>,  metallic_13 : f32,  roughness_26 : f32,  reflectance_13 : vec4<f32>,  energy_15 : vec2<f32>) -> vec3<f32>
{
    return brdf_smith_k_0(n_17, v_23, l_14, albedo_14, metallic_13, roughness_26, reflectance_13, vec3<f32>(1.0f), smith_k_sampled_0(roughness_26), energy_15);
}

fn sample_bounce_0( n_18 : vec3<f32>,  face_normal_2 : vec3<f32>,  v_24 : vec3<f32>,  albedo_15 : vec3<f32>,  metallic_14 : f32,  roughness_27 : f32,  reflectance_14 : vec4<f32>,  energy_16 : vec2<f32>,  rng_7 : ptr<function, PathRng_0>) -> Bounce_0
{
    var _S205 : f32 = max(dot(n_18, v_24), 9.9999997473787516e-05f);
    var specular_1 : f32 = specular_lobe_probability_0(albedo_15, metallic_14, reflectance_14, _S205);
    var alpha_9 : f32 = roughness_27 * roughness_27;
    var t_9 : vec3<f32>;
    var b_8 : vec3<f32>;
    orthonormal_basis_0(n_18, &(t_9), &(b_8));
    var _S206 : vec2<f32> = rng_next_pair_0(&((*rng_7)));
    var u_8 : vec2<f32> = _S206;
    var glossy_0 : bool = ((_S206.x) < specular_1);
    var _S207 : f32;
    if(glossy_0)
    {
        _S207 = u_8.x / specular_1;
    }
    else
    {
        _S207 = (u_8.x - specular_1) / (1.0f - specular_1);
    }
    u_8[i32(0)] = _S207;
    var direction_12 : vec3<f32>;
    if(glossy_0)
    {
        var h_6 : vec3<f32> = sample_ggx_visible_normal_0(vec3<f32>(dot(v_24, t_9), dot(v_24, b_8), dot(v_24, n_18)), alpha_9, u_8);
        direction_12 = reflect(- v_24, vec3<f32>(h_6.x) * t_9 + vec3<f32>(h_6.y) * b_8 + vec3<f32>(h_6.z) * n_18);
    }
    else
    {
        var theta_0 : f32 = 6.2831854820251465f * u_8.x;
        var z_0 : f32 = 2.0f * u_8.y - 1.0f;
        var r_4 : f32 = sqrt(max(1.0f - z_0 * z_0, 0.0f));
        var direction_13 : vec3<f32> = n_18 + vec3<f32>(r_4 * cos(theta_0), r_4 * sin(theta_0), z_0);
        if(((dot(direction_13, direction_13)) < 9.99999993922529029e-09f))
        {
            direction_12 = n_18;
        }
        else
        {
            direction_12 = direction_13;
        }
    }
    var o_12 : Bounce_0;
    var _S208 : vec3<f32> = normalize(direction_12);
    o_12.direction_11 = _S208;
    o_12.weight_1 = vec3<f32>(0.0f);
    var n_dot_l_3 : f32 = dot(n_18, _S208);
    var _S209 : bool;
    if((n_dot_l_3 <= 0.0f))
    {
        _S209 = true;
    }
    else
    {
        _S209 = ((dot(face_normal_2, o_12.direction_11)) <= 0.0f);
    }
    if(_S209)
    {
        return o_12;
    }
    o_12.weight_1 = brdf_sampled_0(n_18, v_24, o_12.direction_11, albedo_15, metallic_14, roughness_27, reflectance_14, energy_16) / vec3<f32>(max(specular_1 * ggx_visible_normal_pdf_0(_S205, max(dot(n_18, normalize(v_24 + o_12.direction_11)), 0.0f), alpha_9) + (1.0f - specular_1) * n_dot_l_3 / 3.1415927410125732f, 9.99999997475242708e-07f));
    return o_12;
}

fn layered_chances_0( albedo_16 : vec3<f32>,  metallic_15 : f32,  reflectance_15 : vec4<f32>,  energy_17 : vec2<f32>,  layers_18 : SurfaceLayers_0) -> vec4<f32>
{
    const LUMA_1 : vec3<f32> = vec3<f32>(0.2125999927520752f, 0.71520000696182251f, 0.072200000286102295f);
    var mirrored_0 : vec3<f32> = specular_albedo_0(energy_17, reflectance_15);
    var under_all_0 : f32 = layers_transmission_0(layers_18);
    var _S210 : f32 = coat_albedo_0(layers_18);
    var _S211 : f32 = under_all_0 * dot(mirrored_0, LUMA_1);
    var _S212 : f32 = under_all_0 * dot(saturate(vec3<f32>(1.0f) - mirrored_0) * vec3<f32>((1.0f - metallic_15)) * albedo_16, LUMA_1);
    var _S213 : f32 = coat_transmission_0(layers_18) * dot(sheen_albedo_0(layers_18), LUMA_1);
    var _S214 : f32;
    if((_S210 > 0.0f))
    {
        _S214 = max(_S210, 0.10000000149011612f);
    }
    else
    {
        _S214 = 0.0f;
    }
    var _S215 : f32;
    if((_S211 > 0.0f))
    {
        _S215 = max(_S211, 0.10000000149011612f);
    }
    else
    {
        _S215 = 0.0f;
    }
    var _S216 : f32;
    if((_S212 > 0.0f))
    {
        _S216 = max(_S212, 0.10000000149011612f);
    }
    else
    {
        _S216 = 0.0f;
    }
    var _S217 : f32;
    if((_S213 > 0.0f))
    {
        _S217 = max(_S213, 0.10000000149011612f);
    }
    else
    {
        _S217 = 0.0f;
    }
    return vec4<f32>(_S214, _S215, _S216, _S217) / vec4<f32>((_S214 + _S215 + _S216 + _S217));
}

fn mirrored_direction_0( n_19 : vec3<f32>,  v_25 : vec3<f32>,  alpha_10 : f32,  u_9 : vec2<f32>) -> vec3<f32>
{
    var t_10 : vec3<f32>;
    var b_9 : vec3<f32>;
    orthonormal_basis_0(n_19, &(t_10), &(b_9));
    var h_7 : vec3<f32> = sample_ggx_visible_normal_0(vec3<f32>(dot(v_25, t_10), dot(v_25, b_9), dot(v_25, n_19)), alpha_10, u_9);
    return normalize(reflect(- v_25, vec3<f32>(h_7.x) * t_10 + vec3<f32>(h_7.y) * b_9 + vec3<f32>(h_7.z) * n_19));
}

fn base_direction_0( n_20 : vec3<f32>,  v_26 : vec3<f32>,  roughness_28 : f32,  layers_19 : SurfaceLayers_0,  u_10 : vec2<f32>) -> vec3<f32>
{
    if(((layers_19.anisotropy_0) <= 0.0f))
    {
        return mirrored_direction_0(n_20, v_26, roughness_28 * roughness_28, u_10);
    }
    var h_8 : vec3<f32> = stretched_normal_0(stretched_frame_0(n_20, layers_19.stretch_0, v_26), layers_19.stretch_alpha_0, u_10);
    return normalize(reflect(- v_26, vec3<f32>(h_8.x) * layers_19.stretch_0 + vec3<f32>(h_8.y) * cross(n_20, layers_19.stretch_0) + vec3<f32>(h_8.z) * n_20));
}

fn scattered_direction_0( n_21 : vec3<f32>,  u_11 : vec2<f32>) -> vec3<f32>
{
    var theta_1 : f32 = 6.2831854820251465f * u_11.x;
    var z_1 : f32 = 2.0f * u_11.y - 1.0f;
    var r_5 : f32 = sqrt(max(1.0f - z_1 * z_1, 0.0f));
    var direction_14 : vec3<f32> = n_21 + vec3<f32>(r_5 * cos(theta_1), r_5 * sin(theta_1), z_1);
    var _S218 : vec3<f32>;
    if(((dot(direction_14, direction_14)) < 9.99999993922529029e-09f))
    {
        _S218 = n_21;
    }
    else
    {
        _S218 = direction_14;
    }
    return normalize(_S218);
}

fn even_direction_0( n_22 : vec3<f32>,  u_12 : vec2<f32>) -> vec3<f32>
{
    var t_11 : vec3<f32>;
    var b_10 : vec3<f32>;
    orthonormal_basis_0(n_22, &(t_11), &(b_10));
    var phi_1 : f32 = 6.2831854820251465f * u_12.x;
    var _S219 : f32 = u_12.y;
    var across_4 : f32 = sqrt(max(1.0f - _S219 * _S219, 0.0f));
    return normalize(vec3<f32>((across_4 * cos(phi_1))) * t_11 + vec3<f32>((across_4 * sin(phi_1))) * b_10 + vec3<f32>(_S219) * n_22);
}

fn stretched_pdf_0( v_27 : vec3<f32>,  h_9 : vec3<f32>,  alpha_11 : vec2<f32>) -> f32
{
    var aside_4 : vec2<f32> = alpha_11 * v_27.xy;
    var _S220 : f32 = max(v_27.z, 9.9999997473787516e-05f);
    return stretched_distribution_0(h_9, alpha_11) / (2.0f * (_S220 + sqrt(dot(aside_4, aside_4) + _S220 * _S220)));
}

fn base_pdf_0( n_23 : vec3<f32>,  v_28 : vec3<f32>,  h_10 : vec3<f32>,  roughness_29 : f32,  layers_20 : SurfaceLayers_0) -> f32
{
    if(((layers_20.anisotropy_0) > 0.0f))
    {
        return stretched_pdf_0(stretched_frame_0(n_23, layers_20.stretch_0, v_28), stretched_frame_0(n_23, layers_20.stretch_0, h_10), layers_20.stretch_alpha_0);
    }
    return ggx_visible_normal_pdf_0(max(dot(n_23, v_28), 9.9999997473787516e-05f), max(dot(n_23, h_10), 0.0f), roughness_29 * roughness_29);
}

fn layered_pdf_0( n_24 : vec3<f32>,  v_29 : vec3<f32>,  l_15 : vec3<f32>,  roughness_30 : f32,  layers_21 : SurfaceLayers_0,  chances_0 : vec4<f32>) -> f32
{
    var h_11 : vec3<f32> = normalize(v_29 + l_15);
    var _S221 : f32 = dot(n_24, l_15);
    var pdf_0 : f32 = chances_0.y * base_pdf_0(n_24, v_29, h_11, roughness_30, layers_21) + chances_0.z * max(_S221, 0.0f) / 3.1415927410125732f;
    var pdf_1 : f32;
    if((_S221 > 0.0f))
    {
        pdf_1 = pdf_0 + chances_0.w / 6.2831854820251465f;
    }
    else
    {
        pdf_1 = pdf_0;
    }
    var _S222 : f32 = chances_0.x;
    if((_S222 > 0.0f))
    {
        var _S223 : f32 = layers_21.coat_roughness_0;
        pdf_1 = pdf_1 + _S222 * ggx_visible_normal_pdf_0(max(dot(layers_21.coat_normal_0, v_29), 9.9999997473787516e-05f), max(dot(layers_21.coat_normal_0, h_11), 0.0f), _S223 * _S223);
    }
    return pdf_1;
}

fn layered_sampled_0( n_25 : vec3<f32>,  v_30 : vec3<f32>,  l_16 : vec3<f32>,  albedo_17 : vec3<f32>,  metallic_16 : f32,  roughness_31 : f32,  reflectance_16 : vec4<f32>,  energy_18 : vec2<f32>,  layers_22 : SurfaceLayers_0) -> vec3<f32>
{
    return layered_brdf_0(n_25, v_30, l_16, albedo_17, metallic_16, roughness_31, reflectance_16, vec3<f32>(1.0f), energy_18, layers_22, true);
}

fn layered_bounce_0( n_26 : vec3<f32>,  face_normal_3 : vec3<f32>,  v_31 : vec3<f32>,  albedo_18 : vec3<f32>,  metallic_17 : f32,  roughness_32 : f32,  reflectance_17 : vec4<f32>,  energy_19 : vec2<f32>,  layers_23 : SurfaceLayers_0,  rng_8 : ptr<function, PathRng_0>) -> Bounce_0
{
    if(!has_layers_0(layers_23))
    {
        var _S224 : Bounce_0 = sample_bounce_0(n_26, face_normal_3, v_31, albedo_18, metallic_17, roughness_32, reflectance_17, energy_19, &((*rng_8)));
        return _S224;
    }
    var chances_1 : vec4<f32> = layered_chances_0(albedo_18, metallic_17, reflectance_17, energy_19, layers_23);
    var u_13 : vec2<f32> = rng_next_pair_0(&((*rng_8)));
    var _S225 : f32 = chances_1.x;
    var _S226 : f32 = chances_1.y;
    var glossy_1 : f32 = _S225 + _S226;
    var o_13 : Bounce_0;
    o_13.weight_1 = vec3<f32>(0.0f);
    var _S227 : f32 = u_13.x;
    var _S228 : bool;
    if((_S227 < _S225))
    {
        var _S229 : f32 = layers_23.coat_roughness_0;
        o_13.direction_11 = mirrored_direction_0(layers_23.coat_normal_0, v_31, _S229 * _S229, vec2<f32>(_S227 / _S225, u_13.y));
    }
    else
    {
        if((_S227 < glossy_1))
        {
            o_13.direction_11 = base_direction_0(n_26, v_31, roughness_32, layers_23, vec2<f32>((_S227 - _S225) / _S226, u_13.y));
        }
        else
        {
            var _S230 : f32 = chances_1.z;
            if((_S227 < (glossy_1 + _S230)))
            {
                _S228 = true;
            }
            else
            {
                _S228 = ((chances_1.w) <= 0.0f);
            }
            if(_S228)
            {
                o_13.direction_11 = scattered_direction_0(n_26, vec2<f32>(saturate((_S227 - glossy_1) / max(_S230, 9.99999997475242708e-07f)), u_13.y));
            }
            else
            {
                o_13.direction_11 = even_direction_0(n_26, vec2<f32>(saturate((_S227 - glossy_1 - _S230) / chances_1.w), u_13.y));
            }
        }
    }
    if(((dot(face_normal_3, o_13.direction_11)) <= 0.0f))
    {
        _S228 = true;
    }
    else
    {
        _S228 = !layers_face_0(layers_23, n_26, o_13.direction_11);
    }
    if(_S228)
    {
        return o_13;
    }
    o_13.weight_1 = layered_sampled_0(n_26, v_31, o_13.direction_11, albedo_18, metallic_17, roughness_32, reflectance_17, energy_19, layers_23) / vec3<f32>(max(layered_pdf_0(n_26, v_31, o_13.direction_11, roughness_32, layers_23, chances_1), 9.99999997475242708e-07f));
    return o_13;
}

fn trace_path_0( camera_0 : TracedSegment_0,  max_bounces_0 : u32,  rng_9 : ptr<function, PathRng_0>,  depth_2 : ptr<function, PathDepth_0>) -> vec3<f32>
{
    var probing_0 : bool = (*depth_2).wanted_0;
    var ray_8 : TracedSegment_0;
    var _S231 : TracedSegment_0;
    if((*depth_2).wanted_0)
    {
        _S231 = (*depth_2).ray_4;
    }
    else
    {
        _S231 = camera_0;
    }
    ray_8 = _S231;
    var _S232 : vec3<f32> = vec3<f32>(1.0f);
    var throughput_2 : vec3<f32> = _S232;
    var _S233 : vec3<f32> = vec3<f32>(0.0f);
    var probing_1 : bool = probing_0;
    var bounce_2 : u32 = u32(0);
    var radiance_9 : vec3<f32> = _S233;
    loop
    {
        var _S234 : bool;
        if(probing_1)
        {
            _S234 = true;
        }
        else
        {
            _S234 = (bounce_2 < max_bounces_0);
        }
        if(_S234)
        {
        }
        else
        {
            break;
        }
        var _S235 : bool;
        if(!probing_1)
        {
            var _S236 : bool = russian_roulette_survives_0(bounce_2, &(throughput_2), &((*rng_9)));
            _S235 = !_S236;
        }
        else
        {
            _S235 = false;
        }
        if(_S235)
        {
            break;
        }
        var s_14 : TracedSurface_0;
        var _S237 : TracedSegment_0 = ray_8;
        var ray_9 : TraceRay_0;
        ray_9.origin_0 = _S237.origin_8;
        ray_9.tmin_0 = _S237.tmin_2;
        ray_9.direction_4 = _S237.direction_10;
        ray_9.tmax_0 = _S237.tmax_3;
        var _S238 : TraceRay_0 = ray_9;
        var hit_6 : TraceHit_0 = trace_closest_0(ray_9);
        var found_0 : bool = (hit_6.instance_0) != u32(4294967295);
        var _S239 : TracedSurface_0;
        if(found_0)
        {
            _S239 = shade_hit_0(_S238, hit_6);
        }
        else
        {
            var _S240 : vec2<f32> = vec2<f32>(0.0f);
            _S239 = TracedSurface_x24init_0(_S233, _S233, _S233, _S233, _S233, 0.0f, vec4<f32>(0.0f), 0.0f, 0.0f, false, SurfaceLayers_x24init_0(0.0f, 0.0f, _S233, _S240, _S233, 0.0f, 0.0f, 0.0f, _S233, _S240));
        }
        s_14 = _S239;
        if(probing_1)
        {
            (*depth_2).hit_3 = found_0;
            (*depth_2).position_13 = s_14.position_0;
            ray_8 = camera_0;
            probing_1 = false;
            continue;
        }
        if(((traceFrame_0.furnace_0.w) > 0.5f))
        {
            s_14 = furnace_surface_0(s_14);
        }
        var _S241 : PathFog_0 = no_path_fog_0();
        var _S242 : bool = bounce_2 == u32(0);
        var fog_12 : PathFog_0;
        if(_S242)
        {
            var _S243 : PathFog_0 = path_fog_0(ray_8.direction_10, found_0, s_14.position_0, &((*rng_9)));
            fog_12 = _S243;
        }
        else
        {
            fog_12 = _S241;
        }
        var radiance_10 : vec3<f32> = radiance_9 + fog_12.sky_1;
        var _S244 : PathFog_0 = fog_12;
        throughput_2 = throughput_2 * fog_12.left_0;
        var _S245 : bool = !found_0;
        var ends_0 : bool;
        if(_S245)
        {
            ends_0 = true;
        }
        else
        {
            ends_0 = s_14.unlit_0;
        }
        var v_32 : vec3<f32> = - ray_8.direction_10;
        if(((dot(s_14.normal_0, v_32)) < 9.9999997473787516e-05f))
        {
            s_14.normal_0 = s_14.face_normal_0;
        }
        var layers_24 : SurfaceLayers_0 = s_14.layers_0;
        var energy_20 : vec2<f32> = layers_toward_0(&(layers_24), s_14.normal_0, v_32, s_14.roughness_0);
        s_14.layers_0 = layers_24;
        var _S246 : vec3<f32>;
        if(s_14.unlit_0)
        {
            _S246 = s_14.albedo_0;
        }
        else
        {
            _S246 = s_14.emissive_0 * vec3<f32>(coat_transmission_0(layers_24));
        }
        var own_0 : vec3<f32>;
        if(_S245)
        {
            own_0 = path_miss_0(ray_8.origin_8, ray_8.direction_10, bounce_2);
        }
        else
        {
            own_0 = _S246;
        }
        if(_S242)
        {
            var _S247 : bool;
            if(found_0)
            {
                _S247 = (*depth_2).hit_3;
            }
            else
            {
                _S247 = false;
            }
            var shared_0 : bool;
            if(_S247)
            {
                shared_0 = denoise_on_plane_0((*depth_2).position_13, s_14.position_0, s_14.face_normal_0, distance((*depth_2).position_13, ray_8.origin_8));
            }
            else
            {
                shared_0 = false;
            }
            var _S248 : vec3<f32>;
            if(shared_0)
            {
                _S248 = s_14.normal_0;
            }
            else
            {
                _S248 = _S233;
            }
            (*depth_2).normal_4 = _S248;
            var mirrored_1 : vec3<f32> = layered_albedo_0(hit_reflectance_0(s_14).xyz, layers_24);
            var scattered_0 : vec3<f32> = s_14.albedo_0 * vec3<f32>(layers_transmission_0(layers_24));
            var _S249 : vec3<f32>;
            if(ends_0)
            {
                _S249 = _S232;
            }
            else
            {
                _S249 = denoise_albedo_0(scattered_0, s_14.metallic_0, mirrored_1, _S244.left_0);
            }
            (*depth_2).albedo_11 = _S249;
        }
        var _S250 : vec3<f32> = throughput_2 * own_0;
        var _S251 : vec3<f32> = next_event_0(s_14, !ends_0, v_32, energy_20, throughput_2, fog_12, &((*rng_9)));
        var radiance_11 : vec3<f32> = radiance_10 + (_S250 + _S251);
        if(ends_0)
        {
            radiance_9 = radiance_11;
            break;
        }
        var next_0 : Bounce_0 = layered_bounce_0(s_14.normal_0, s_14.face_normal_0, v_32, s_14.albedo_0, s_14.metallic_0, s_14.roughness_0, hit_reflectance_0(s_14), energy_20, layers_24, &((*rng_9)));
        if((all(((next_0.weight_1) == _S233))))
        {
            radiance_9 = radiance_11;
            break;
        }
        throughput_2 = throughput_2 * next_0.weight_1;
        ray_8.origin_8 = s_14.position_0 + s_14.face_normal_0 * vec3<f32>(9.9999997473787516e-05f);
        ray_8.tmin_2 = 0.0010000000474974513f;
        ray_8.direction_10 = next_0.direction_11;
        ray_8.tmax_3 = 10000.0f;
        bounce_2 = bounce_2 + u32(1);
        radiance_9 = radiance_11;
    }
    return radiance_9;
}

fn through_far_air_0( fog_13 : Fog_0,  color_3 : vec3<f32>,  position_16 : vec3<f32>) -> vec3<f32>
{
    if(((fog_13.far_takes_1.x) <= 0.0f))
    {
        return color_3;
    }
    var way_2 : vec3<f32> = position_16 - fog_13.eye_1;
    var distance_8 : f32 = length(way_2);
    var left_3 : vec3<f32> = far_air_left_0(fog_13, distance_8);
    return hdr_safe_0(color_3 * left_3 + far_air_light_0(fog_13, way_2 / vec3<f32>(distance_8)) * (vec3<f32>(1.0f) - left_3));
}

fn seen_at_0( fog_14 : Fog_0,  color_4 : vec3<f32>,  position_17 : vec3<f32>) -> vec3<f32>
{
    return fogged_0(fog_14, through_far_air_0(fog_14, color_4, position_17), position_17);
}

fn stretched_mirror_normal_0( n_27 : vec3<f32>,  v_33 : vec3<f32>,  stretch_5 : vec3<f32>,  roughness_33 : f32,  strength_2 : f32) -> vec3<f32>
{
    var across_5 : vec3<f32> = cross(n_27, stretch_5);
    var band_0 : vec3<f32> = v_33 - across_5 * vec3<f32>(dot(across_5, v_33));
    if(((dot(band_0, band_0)) < 9.9999997473787516e-05f))
    {
        return n_27;
    }
    var even_0 : f32 = 1.0f - strength_2 * (1.0f - roughness_33);
    var even_1 : f32 = even_0 * even_0;
    return normalize(mix(normalize(band_0), n_27, vec3<f32>((even_1 * even_1))));
}

fn layered_ambient_0( baked_3 : bool,  sky_yaw_2 : f32,  ground_3 : vec3<f32>,  grid_1 : ptr<function, SkyVisibilityGrid_std140_0>,  position_18 : vec3<f32>,  n_28 : vec3<f32>,  v_34 : vec3<f32>,  albedo_19 : vec3<f32>,  metallic_18 : f32,  roughness_34 : f32,  reflectance_18 : vec4<f32>,  energy_21 : vec2<f32>,  layers_25 : SurfaceLayers_0) -> vec3<f32>
{
    var _S252 : SkySeen_0 = sky_seen_0(&((*grid_1)), position_18, n_28, v_34, roughness_34);
    var seen_5 : SkySeen_0 = _S252;
    var _S253 : bool = ((layers_25.anisotropy_0) > 0.0f);
    var mirror_3 : vec3<f32>;
    if(_S253)
    {
        var mirror_4 : vec3<f32> = stretched_mirror_normal_0(n_28, v_34, layers_25.stretch_0, roughness_34, layers_25.anisotropy_0);
        var _S254 : SkySeen_0 = sky_seen_0(&((*grid_1)), position_18, mirror_4, v_34, roughness_34);
        seen_5.mirror_0 = _S254.mirror_0;
        mirror_3 = mirror_4;
    }
    else
    {
        mirror_3 = n_28;
    }
    var sky_5 : SkyLight_0 = sky_light_0(baked_3, sky_yaw_2, ground_3, n_28, reflect(- v_34, mirror_3), dot(n_28, v_34), roughness_34, energy_21, seen_5);
    if(_S253)
    {
        sky_5.energy_12 = energy_21;
    }
    var below_4 : vec3<f32> = ambient_split_sum_0(sky_5.irradiance_0, sky_5.reflection_0, albedo_19, metallic_18, reflectance_18, sky_5.energy_12);
    var below_5 : vec3<f32>;
    if(has_sheen_0(layers_25))
    {
        below_5 = below_4 * vec3<f32>(sheen_transmission_0(layers_25)) + sheen_albedo_0(layers_25) * sky_5.irradiance_0;
    }
    else
    {
        below_5 = below_4;
    }
    if(((layers_25.coat_0) <= 0.0f))
    {
        return below_5;
    }
    var _S255 : SkySeen_0 = sky_seen_0(&((*grid_1)), position_18, layers_25.coat_normal_0, v_34, layers_25.coat_roughness_0);
    seen_5 = _S255;
    return below_5 * vec3<f32>(coat_transmission_0(layers_25)) + sky_ambient_0(baked_3, sky_yaw_2, ground_3, layers_25.coat_normal_0, v_34, vec3<f32>(0.0f), 0.0f, layers_25.coat_roughness_0, vec4<f32>(0.039999999105930328f, 0.039999999105930328f, 0.039999999105930328f, 1.0f), layers_25.coat_energy_0, _S255) * vec3<f32>(layers_25.coat_0);
}

fn tile_pixel_0( thread_0 : vec2<u32>,  pixel_0 : ptr<function, vec2<u32>>) -> bool
{
    (*pixel_0) = traceTile_0.rect_0.xy + thread_0;
    var _S256 : bool;
    if(((thread_0.x) < (traceTile_0.rect_0.z)))
    {
        _S256 = ((thread_0.y) < (traceTile_0.rect_0.w));
    }
    else
    {
        _S256 = false;
    }
    return _S256;
}

fn fullscreen_uv_to_ndc_0( uv_3 : vec2<f32>) -> vec2<f32>
{
    return vec2<f32>(uv_3.x * 2.0f - 1.0f, 1.0f - uv_3.y * 2.0f);
}

struct CameraRay_0
{
     origin_9 : vec3<f32>,
     direction_15 : vec3<f32>,
     length_0 : f32,
};

fn camera_ray_0( clip_to_world_0 : mat4x4<f32>,  ndc_0 : vec2<f32>) -> CameraRay_0
{
    var near_1 : vec4<f32> = (((vec4<f32>(ndc_0, 1.0f, 1.0f)) * (clip_to_world_0)));
    var far_0 : vec4<f32> = (((vec4<f32>(ndc_0, 0.0f, 1.0f)) * (clip_to_world_0)));
    var ray_10 : CameraRay_0;
    var _S257 : vec3<f32> = near_1.xyz / vec3<f32>(near_1.w);
    ray_10.origin_9 = _S257;
    var span_0 : vec3<f32> = far_0.xyz / vec3<f32>(far_0.w) - _S257;
    ray_10.direction_15 = normalize(span_0);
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
    ray_11.direction_4 = camera_1.direction_15;
    ray_11.tmax_0 = camera_1.length_0;
    return ray_11;
}

fn bayer_rank_0( pixel_3 : vec2<u32>) -> u32
{
    var y_1 : u32 = ((pixel_3.y) & (u32(7)));
    var v_35 : u32 = ((((pixel_3.x) & (u32(7)))) ^ (y_1));
    return (((((((((((((v_35 & (u32(1)))) << (u32(5)))) | (((((y_1 & (u32(1)))) << (u32(4))))))) | (((((v_35 & (u32(2)))) << (u32(2))))))) | (((((y_1 & (u32(2)))) << (u32(1))))))) | (((((v_35 & (u32(4)))) >> (u32(1))))))) | (((((y_1 & (u32(4)))) >> (u32(2))))));
}

fn sun_ray_count_0( tan_radius_3 : f32) -> u32
{
    var _S258 : u32;
    if((tan_radius_3 > 0.0f))
    {
        _S258 = u32(16);
    }
    else
    {
        _S258 = u32(1);
    }
    return _S258;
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
    var _S259 : bool;
    if(traced_0 == u32(5))
    {
        if(lit_4 == u32(0))
        {
            _S259 = true;
        }
        else
        {
            _S259 = lit_4 == traced_0;
        }
    }
    else
    {
        _S259 = false;
    }
    return _S259;
}

fn direct_light_0( s_15 : TracedSurface_0,  v_36 : vec3<f32>,  energy_22 : vec2<f32>,  turn_2 : f32) -> vec3<f32>
{
    var _S260 : f32 = traceFrame_0.sky_turn_0.y;
    var _S261 : LightSample_0 = sun_light_sample_0(s_15, v_36, energy_22, traceFrame_0.light_dir_0.xyz);
    var _S262 : vec3<f32> = vec3<f32>(0.0f);
    var _S263 : u32;
    if((any((((_S261.radiance_0) > _S262)))))
    {
        _S263 = sun_ray_count_0(_S260);
    }
    else
    {
        _S263 = u32(0);
    }
    var _S264 : vec3<f32> = vec3<f32>(0.0f);
    var i_4 : u32 = u32(0);
    var lit_5 : vec3<f32> = _S264;
    var traced_1 : u32 = u32(0);
    var sunlit_1 : u32 = u32(0);
    loop
    {
        if((i_4 < (_S263 + traceFrame_0.lights_0.x)))
        {
        }
        else
        {
            break;
        }
        var light_8 : LightSample_0 = _S261;
        var _S265 : bool = (i_4 >= _S263);
        if(_S265)
        {
            var _S266 : u32 = (i_4 - _S263) * u32(4);
            light_8 = punctual_sample_0(s_15, v_36, energy_22, unpack_punctual_light_0(tracerLights_0[_S266], tracerLights_0[_S266 + u32(1)], tracerLights_0[_S266 + u32(2)], tracerLights_0[_S266 + u32(3)]));
        }
        else
        {
            if((_S260 > 0.0f))
            {
                light_8.l_0 = sun_disk_direction_0(_S261.l_0, _S260, sun_ray_point_0(i_4, turn_2));
            }
        }
        var _S267 : vec3<f32> = shadowed_0(s_15, light_8);
        var i_5 : u32;
        if(_S265)
        {
            var lit_6 : vec3<f32> = lit_5 + _S267;
            i_5 = i_4;
            lit_5 = lit_6;
            i_4 = i_5 + u32(1);
            continue;
        }
        var traced_2 : u32 = traced_1 + u32(1);
        var _S268 : u32;
        if((any(((_S267 > _S262)))))
        {
            _S268 = u32(1);
        }
        else
        {
            _S268 = u32(0);
        }
        var sunlit_2 : u32 = sunlit_1 + _S268;
        if(sun_rays_agree_0(traced_2, sunlit_2))
        {
            i_5 = _S263 - u32(1);
        }
        else
        {
            i_5 = i_4;
        }
        traced_1 = traced_2;
        sunlit_1 = sunlit_2;
        i_4 = i_5 + u32(1);
    }
    return lit_5 + _S261.radiance_0 * vec3<f32>((f32(sunlit_1) / f32(max(traced_1, u32(1)))));
}

fn cloud_corner_share_0( corner_2 : vec2<f32>,  height_5 : f32) -> f32
{
    var reach_2 : vec2<f32> = sqrt(corner_2 * corner_2 + vec2<f32>((height_5 * height_5)));
    var slope_1 : vec2<f32> = corner_2 / reach_2;
    return (slope_1.x * atan(corner_2.y / reach_2.x) + slope_1.y * atan(corner_2.x / reach_2.y)) / 6.2831854820251465f;
}

fn cloud_ambient_transmittance_0( cloud_6 : Clouds_0,  toLight_5 : vec3<f32>,  position_19 : vec3<f32>,  n_29 : vec3<f32>) -> f32
{
    var centre_2 : vec3<f32> = cloud_6.offset_0 - position_19;
    var _S269 : bool = (all((((abs(centre_2)) < (cloud_6.radius_0)))));
    var _S270 : f32 = 0.0099999997764825821f * min(min(cloud_6.radius_0.x, cloud_6.radius_0.y), cloud_6.radius_0.z);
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
        var across_6 : i32 = (axis_2 + i32(1)) % i32(3);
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
        var _S271 : f32 = side_0 * centre_2[axis_2];
        var _S272 : f32;
        if(_S269)
        {
            _S272 = cloud_6.radius_0[axis_2];
        }
        else
        {
            _S272 = - cloud_6.radius_0[axis_2];
        }
        var distance_9 : f32 = _S271 + _S272;
        if((distance_9 <= 0.0f))
        {
            face_0 = face_0 + i32(1);
            continue;
        }
        var _S273 : f32 = max(distance_9, _S270);
        var middle_1 : vec2<f32> = vec2<f32>(centre_2[across_6], centre_2[along_2]);
        var half_0 : vec2<f32> = vec2<f32>(cloud_6.radius_0[across_6], cloud_6.radius_0[along_2]);
        var lo_2 : vec2<f32> = middle_1 - half_0;
        var hi_2 : vec2<f32> = middle_1 + half_0;
        var share_1 : f32 = cloud_corner_share_0(hi_2, _S273) - cloud_corner_share_0(vec2<f32>(lo_2.x, hi_2.y), _S273) - cloud_corner_share_0(vec2<f32>(hi_2.x, lo_2.y), _S273) + cloud_corner_share_0(lo_2, _S273);
        var _S274 : vec2<f32> = vec2<f32>(_S273);
        var _S275 : vec2<f32> = atan(lo_2 / _S274);
        var _S276 : vec2<f32> = atan(hi_2 / _S274);
        var i_6 : i32 = i32(0);
        var seen_6 : f32 = 0.0f;
        var faceLost_0 : f32 = 0.0f;
        loop
        {
            if((i_6 < i32(9)))
            {
            }
            else
            {
                break;
            }
            var slope_2 : vec2<f32> = tan(mix(_S275, _S276, (vec2<f32>(f32(i_6 % i32(3)), f32(i_6 / i32(3))) + vec2<f32>(0.5f)) / vec2<f32>(3.0f)));
            var towards_0 : vec3<f32>;
            towards_0[axis_2] = side_0;
            towards_0[across_6] = slope_2.x;
            towards_0[along_2] = slope_2.y;
            var stretch_6 : vec2<f32> = vec2<f32>(1.0f) + slope_2 * slope_2;
            var reach_3 : f32 = dot(towards_0, towards_0);
            var weight_2 : f32 = stretch_6.x * stretch_6.y / (reach_3 * reach_3);
            var seen_7 : f32 = seen_6 + weight_2;
            var _S277 : f32 = max(dot(n_29, towards_0), 0.0f);
            if((_S277 > 0.0f))
            {
                faceLost_0 = faceLost_0 + weight_2 * _S277 * (1.0f - cloud_sky_transmittance_0(cloud_6, toLight_5, position_19, normalize(towards_0)));
            }
            i_6 = i_6 + i32(1);
            seen_6 = seen_7;
        }
        lost_0 = lost_0 + share_1 * faceLost_0 / seen_6;
        face_0 = face_0 + i32(1);
    }
    return 1.0f - saturate(lost_0);
}

fn traced_ambient_0( s_16 : TracedSurface_0,  v_37 : vec3<f32>,  energy_23 : vec2<f32>) -> vec3<f32>
{
    var _S278 : bool = (traceFrame_0.lights_0.y) != u32(0);
    var _S279 : f32 = traceFrame_0.sky_turn_0.x;
    var _S280 : vec3<f32> = traceFrame_0.sky_ground_0.xyz;
    var _S281 : SkyVisibilityGrid_std140_0 = traceFrame_0.seen_0;
    var _S282 : vec3<f32> = layered_ambient_0(_S278, _S279, _S280, &(_S281), s_16.position_0, s_16.normal_0, v_37, s_16.albedo_0, s_16.metallic_0, s_16.roughness_0, hit_reflectance_0(s_16), energy_23, s_16.layers_0);
    var clouds_0 : f32;
    if(((traceFrame_0.cloud_shadow_gate_0.x) >= 0.5f))
    {
        var _S283 : CloudParams_std140_0 = traceFrame_0.cloud_params_0;
        var _S284 : Clouds_0 = cloud_unpack_0(&(_S283));
        clouds_0 = cloud_ambient_transmittance_0(_S284, traceFrame_0.light_dir_0.xyz, s_16.position_0, s_16.normal_0);
    }
    else
    {
        clouds_0 = 1.0f;
    }
    return vec3<f32>((traceFrame_0.light_radiance_0.w * s_16.occlusion_0 * clouds_0)) * _S282;
}

fn ndc_depth_0( ray_12 : TraceRay_0,  hit_7 : TraceHit_0) -> f32
{
    if((hit_7.instance_0) == u32(4294967295))
    {
        return 0.0f;
    }
    var clip_0 : vec4<f32> = (((vec4<f32>(ray_12.origin_0 + ray_12.direction_4 * vec3<f32>(hit_7.t_3), 1.0f)) * (mat4x4<f32>(traceFrame_0.view_proj_0.data_0[i32(0)][i32(0)], traceFrame_0.view_proj_0.data_0[i32(1)][i32(0)], traceFrame_0.view_proj_0.data_0[i32(2)][i32(0)], traceFrame_0.view_proj_0.data_0[i32(3)][i32(0)], traceFrame_0.view_proj_0.data_0[i32(0)][i32(1)], traceFrame_0.view_proj_0.data_0[i32(1)][i32(1)], traceFrame_0.view_proj_0.data_0[i32(2)][i32(1)], traceFrame_0.view_proj_0.data_0[i32(3)][i32(1)], traceFrame_0.view_proj_0.data_0[i32(0)][i32(2)], traceFrame_0.view_proj_0.data_0[i32(1)][i32(2)], traceFrame_0.view_proj_0.data_0[i32(2)][i32(2)], traceFrame_0.view_proj_0.data_0[i32(3)][i32(2)], traceFrame_0.view_proj_0.data_0[i32(0)][i32(3)], traceFrame_0.view_proj_0.data_0[i32(1)][i32(3)], traceFrame_0.view_proj_0.data_0[i32(2)][i32(3)], traceFrame_0.view_proj_0.data_0[i32(3)][i32(3)]))));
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
    var _S285 : vec3<f32> = s_17.albedo_0;
    var color_5 : vec3<f32>;
    if(!s_17.unlit_0)
    {
        var v_38 : vec3<f32> = - ray_13.direction_4;
        var layers_26 : SurfaceLayers_0 = s_17.layers_0;
        var energy_24 : vec2<f32> = layers_toward_0(&(layers_26), s_17.normal_0, v_38, s_17.roughness_0);
        s_17.layers_0 = layers_26;
        color_5 = direct_light_0(s_17, v_38, energy_24, (f32(bayer_rank_0(pixel_4)) + 0.5f) / 64.0f) + traced_ambient_0(s_17, v_38, energy_24) + s_17.emissive_0 * vec3<f32>(coat_transmission_0(layers_26));
    }
    else
    {
        color_5 = _S285;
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
    var _S286 : bool = tile_pixel_0(id_0.xy, &(pixel_6));
    if(!_S286)
    {
        return;
    }
    var traced_3 : vec4<f32> = ray_trace_pixel_0(pixel_6);
    traceAccumulation_0[pixel_index_0(pixel_6)] = vec4<f32>(hdr_safe_0(traced_3.xyz), traced_3.w);
    return;
}

fn no_depth_0() -> PathDepth_0
{
    var d_6 : PathDepth_0;
    d_6.wanted_0 = false;
    var _S287 : vec3<f32> = vec3<f32>(0.0f);
    d_6.ray_4.origin_8 = _S287;
    d_6.ray_4.tmin_2 = 0.0f;
    d_6.ray_4.direction_10 = vec3<f32>(0.0f, 0.0f, 1.0f);
    d_6.ray_4.tmax_3 = 0.0f;
    d_6.hit_3 = false;
    d_6.position_13 = _S287;
    d_6.albedo_11 = vec3<f32>(1.0f);
    d_6.normal_4 = _S287;
    return d_6;
}

fn TracedSegment_x24init_0( origin_10 : vec3<f32>,  tmin_3 : f32,  direction_16 : vec3<f32>,  tmax_4 : f32) -> TracedSegment_0
{
    var _S288 : TracedSegment_0;
    _S288.origin_8 = origin_10;
    _S288.tmin_2 = tmin_3;
    _S288.direction_10 = direction_16;
    _S288.tmax_3 = tmax_4;
    return _S288;
}

fn camera_segment_0( pixel_7 : vec2<f32>) -> TracedSegment_0
{
    var ray_14 : CameraRay_0 = camera_ray_through_pixel_0(mat4x4<f32>(traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(3)]), pixel_7, vec2<f32>(traceFrame_0.size_0.xy));
    return TracedSegment_x24init_0(ray_14.origin_9, 0.0f, ray_14.direction_15, ray_14.length_0);
}

struct DenoiseSurface_0
{
     position_20 : vec3<f32>,
     normal_11 : vec3<f32>,
     distance_10 : f32,
     hit_9 : bool,
     whole_0 : f32,
};

fn denoise_surface_0( clip_to_world_2 : mat4x4<f32>,  ndc_1 : vec2<f32>,  depth_3 : f32,  normal_12 : vec3<f32>) -> DenoiseSurface_0
{
    var at_3 : vec4<f32> = (((vec4<f32>(ndc_1, depth_3, 1.0f)) * (clip_to_world_2)));
    var o_14 : DenoiseSurface_0;
    var _S289 : f32 = at_3.w;
    o_14.position_20 = at_3.xyz / vec3<f32>(_S289);
    o_14.normal_11 = normal_12;
    o_14.distance_10 = 1.0f / _S289;
    o_14.hit_9 = depth_3 != 0.0f;
    o_14.whole_0 = 1.0f;
    return o_14;
}

struct DenoiseGuide_0
{
     albedo_20 : vec4<f32>,
     normal_13 : vec4<f32>,
};

fn denoise_no_guide_0() -> DenoiseGuide_0
{
    var o_15 : DenoiseGuide_0;
    var _S290 : vec4<f32> = vec4<f32>(0.0f);
    o_15.albedo_20 = _S290;
    o_15.normal_13 = _S290;
    return o_15;
}

fn PathRng_x24init_0( seed_2 : u32,  index_9 : u32,  dimension_1 : u32) -> PathRng_0
{
    var _S291 : PathRng_0;
    _S291.seed_0 = seed_2;
    _S291.index_0 = index_9;
    _S291.dimension_0 = dimension_1;
    return _S291;
}

fn path_rng_seed_0( pixel_index_1 : u32,  stream_0 : u32) -> PathRng_0
{
    return PathRng_x24init_0(mix_bits_0(pixel_index_1), stream_0, u32(0));
}

fn CameraRay_x24init_0( origin_11 : vec3<f32>,  direction_17 : vec3<f32>,  length_1 : f32) -> CameraRay_0
{
    var _S292 : CameraRay_0;
    _S292.origin_9 = origin_11;
    _S292.direction_15 = direction_17;
    _S292.length_0 = length_1;
    return _S292;
}

fn thin_lens_ray_0( clip_to_world_3 : mat4x4<f32>,  pinhole_0 : CameraRay_0,  radius_1 : f32,  focus_0 : f32,  u_14 : vec2<f32>) -> CameraRay_0
{
    var right_0 : vec3<f32> = normalize(camera_ray_0(clip_to_world_3, vec2<f32>(1.0f, 0.0f)).origin_9 - camera_ray_0(clip_to_world_3, vec2<f32>(-1.0f, 0.0f)).origin_9);
    var up_1 : vec3<f32> = normalize(camera_ray_0(clip_to_world_3, vec2<f32>(0.0f, 1.0f)).origin_9 - camera_ray_0(clip_to_world_3, vec2<f32>(0.0f, -1.0f)).origin_9);
    var axis_3 : vec3<f32> = cross(right_0, up_1);
    var at_4 : vec2<f32> = unit_disk_point_0(u_14) * vec2<f32>(radius_1);
    var along_3 : f32 = abs(dot(pinhole_0.direction_15, axis_3));
    var offset_1 : vec3<f32> = right_0 * vec3<f32>(at_4.x) + up_1 * vec3<f32>(at_4.y);
    var ray_15 : CameraRay_0;
    ray_15.origin_9 = pinhole_0.origin_9 + offset_1;
    var _S293 : vec3<f32> = normalize(pinhole_0.direction_15 * vec3<f32>((focus_0 / along_3)) - offset_1);
    ray_15.direction_15 = _S293;
    ray_15.length_0 = pinhole_0.length_0 * along_3 / abs(dot(_S293, axis_3));
    return ray_15;
}

fn trace_pixel_path_0( pixel_8 : vec2<u32>,  rng_10 : ptr<function, PathRng_0>,  depth_4 : ptr<function, PathDepth_0>) -> vec3<f32>
{
    var jitter_0 : vec2<f32> = rng_next_pair_0(&((*rng_10)));
    var camera_2 : TracedSegment_0 = camera_segment_0(vec2<f32>(pixel_8) + jitter_0);
    var lens_0 : vec2<f32> = traceFrame_0.cloud_shadow_gate_0.yz;
    var _S294 : f32 = lens_0.x;
    if((_S294 > 0.0f))
    {
        var ray_16 : CameraRay_0 = CameraRay_x24init_0(camera_2.origin_8, camera_2.direction_10, camera_2.tmax_3);
        var _S295 : mat4x4<f32> = mat4x4<f32>(traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(3)]);
        var _S296 : f32 = lens_0.y;
        var _S297 : vec2<f32> = rng_next_pair_0(&((*rng_10)));
        var ray_17 : CameraRay_0 = thin_lens_ray_0(_S295, ray_16, _S294, _S296, _S297);
        camera_2.origin_8 = ray_17.origin_9;
        camera_2.direction_10 = ray_17.direction_15;
        camera_2.tmax_3 = ray_17.length_0;
    }
    var _S298 : vec3<f32> = trace_path_0(camera_2, traceFrame_0.size_0.z, &((*rng_10)), &((*depth_4)));
    return _S298;
}

fn clamp_sample_0( radiance_12 : vec3<f32>,  limit_0 : f32) -> vec3<f32>
{
    var _S299 : f32 = max(radiance_12.x, max(radiance_12.y, radiance_12.z));
    var _S300 : bool;
    if((limit_0 > 0.0f))
    {
        _S300 = (_S299 > limit_0);
    }
    else
    {
        _S300 = false;
    }
    var _S301 : vec3<f32>;
    if(_S300)
    {
        _S301 = radiance_12 * vec3<f32>((limit_0 / _S299));
    }
    else
    {
        _S301 = radiance_12;
    }
    return _S301;
}

fn denoise_light_0( radiance_13 : vec3<f32>,  albedo_21 : vec3<f32>) -> vec3<f32>
{
    return radiance_13 / max(albedo_21, vec3<f32>(0.019999999552965164f));
}

fn denoise_luma_0( light_9 : vec3<f32>) -> f32
{
    return dot(light_9, vec3<f32>(0.2125999927520752f, 0.71520000696182251f, 0.072200000286102295f));
}

fn denoise_added_0( sum_0 : DenoiseGuide_0,  radiance_14 : vec3<f32>,  albedo_22 : vec3<f32>,  normal_14 : vec3<f32>) -> DenoiseGuide_0
{
    var _S302 : DenoiseGuide_0 = sum_0;
    var luma_0 : f32 = denoise_luma_0(denoise_light_0(radiance_14, albedo_22));
    _S302.albedo_20 = _S302.albedo_20 + vec4<f32>(albedo_22, luma_0 * luma_0);
    _S302.normal_13 = _S302.normal_13 + vec4<f32>(normal_14, luma_0);
    return _S302;
}

fn probe_depth_0( depth_5 : PathDepth_0) -> f32
{
    var clip_1 : vec4<f32> = (((vec4<f32>(depth_5.position_13, 1.0f)) * (mat4x4<f32>(traceFrame_0.view_proj_0.data_0[i32(0)][i32(0)], traceFrame_0.view_proj_0.data_0[i32(1)][i32(0)], traceFrame_0.view_proj_0.data_0[i32(2)][i32(0)], traceFrame_0.view_proj_0.data_0[i32(3)][i32(0)], traceFrame_0.view_proj_0.data_0[i32(0)][i32(1)], traceFrame_0.view_proj_0.data_0[i32(1)][i32(1)], traceFrame_0.view_proj_0.data_0[i32(2)][i32(1)], traceFrame_0.view_proj_0.data_0[i32(3)][i32(1)], traceFrame_0.view_proj_0.data_0[i32(0)][i32(2)], traceFrame_0.view_proj_0.data_0[i32(1)][i32(2)], traceFrame_0.view_proj_0.data_0[i32(2)][i32(2)], traceFrame_0.view_proj_0.data_0[i32(3)][i32(2)], traceFrame_0.view_proj_0.data_0[i32(0)][i32(3)], traceFrame_0.view_proj_0.data_0[i32(1)][i32(3)], traceFrame_0.view_proj_0.data_0[i32(2)][i32(3)], traceFrame_0.view_proj_0.data_0[i32(3)][i32(3)]))));
    var _S303 : f32;
    if(depth_5.hit_3)
    {
        _S303 = saturate(clip_1.z / clip_1.w);
    }
    else
    {
        _S303 = 0.0f;
    }
    return _S303;
}

fn DenoiseGuide_x24init_0( albedo_23 : vec4<f32>,  normal_15 : vec4<f32>) -> DenoiseGuide_0
{
    var _S304 : DenoiseGuide_0;
    _S304.albedo_20 = albedo_23;
    _S304.normal_13 = normal_15;
    return _S304;
}

fn denoise_averaged_0( mean_1 : DenoiseGuide_0,  held_0 : f32,  sum_1 : DenoiseGuide_0,  added_0 : f32) -> DenoiseGuide_0
{
    var _S305 : DenoiseGuide_0 = sum_1;
    if((held_0 > 0.0f))
    {
        var _S306 : vec4<f32> = vec4<f32>(held_0);
        _S305.albedo_20 = _S305.albedo_20 + mean_1.albedo_20 * _S306;
        _S305.normal_13 = _S305.normal_13 + mean_1.normal_13 * _S306;
    }
    var _S307 : vec4<f32> = vec4<f32>((held_0 + added_0));
    _S305.albedo_20 = _S305.albedo_20 / _S307;
    _S305.normal_13 = _S305.normal_13 / _S307;
    return _S305;
}

@compute
@workgroup_size(8, 8, 1)
fn cs_path_trace(@builtin(global_invocation_id) id_1 : vec3<u32>)
{
    var pixel_9 : vec2<u32>;
    var _S308 : bool = tile_pixel_0(id_1.xy, &(pixel_9));
    if(!_S308)
    {
        return;
    }
    var index_10 : u32 = pixel_index_0(pixel_9);
    var probe_0 : PathDepth_0 = no_depth_0();
    var _S309 : bool = (traceTile_0.samples_0.x) == u32(0);
    probe_0.wanted_0 = _S309;
    var _S310 : vec2<f32> = vec2<f32>(0.5f);
    probe_0.ray_4 = camera_segment_0(vec2<f32>(pixel_9) + _S310);
    if(!_S309)
    {
        var middle_2 : DenoiseSurface_0 = denoise_surface_0(mat4x4<f32>(traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(3)]), fullscreen_uv_to_ndc_0((vec2<f32>(pixel_9) + _S310) / vec2<f32>(traceFrame_0.size_0.xy)), traceAccumulation_0[index_10].w, vec3<f32>(0.0f));
        probe_0.hit_3 = middle_2.hit_9;
        probe_0.position_13 = middle_2.position_20;
    }
    var _S311 : vec3<f32> = vec3<f32>(0.0f);
    var _S312 : u32 = max(traceFrame_0.size_0.w, u32(1)) - u32(1) + traceTile_0.samples_0.z;
    var seen_8 : DenoiseGuide_0 = denoise_no_guide_0();
    var i_7 : u32 = u32(0);
    var sum_2 : vec3<f32> = _S311;
    loop
    {
        if((i_7 < (traceTile_0.samples_0.y)))
        {
        }
        else
        {
            break;
        }
        var rng_11 : PathRng_0 = path_rng_seed_0(index_10, _S312 + i_7);
        var _S313 : vec3<f32> = trace_pixel_path_0(pixel_9, &(rng_11), &(probe_0));
        var path_0 : vec3<f32> = clamp_sample_0(hdr_safe_0(_S313), (bitcast<f32>((traceTile_0.samples_0.w))));
        var sum_3 : vec3<f32> = sum_2 + path_0;
        var _S314 : DenoiseGuide_0 = denoise_added_0(seen_8, path_0, probe_0.albedo_11, probe_0.normal_4);
        probe_0.wanted_0 = false;
        var _S315 : u32 = i_7 + u32(1);
        seen_8 = _S314;
        i_7 = _S315;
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
        previous_0 = _S311;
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
    var _S316 : u32 = index_10 + pixels_0;
    var _S317 : u32 = index_10 + u32(2) * pixels_0;
    var guide_0 : DenoiseGuide_0 = denoise_averaged_0(DenoiseGuide_x24init_0(traceAccumulation_0[_S316], traceAccumulation_0[_S317]), before_0, seen_8, added_1);
    traceAccumulation_0[_S316] = guide_0.albedo_20;
    traceAccumulation_0[_S317] = guide_0.normal_13;
    return;
}

