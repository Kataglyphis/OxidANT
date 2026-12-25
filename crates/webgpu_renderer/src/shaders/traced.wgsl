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

@binding(2) @group(2) var tracerIrradiance_0 : texture_cube<f32>;

@binding(3) @group(2) var tracerPrefiltered_0 : texture_cube<f32>;

@binding(4) @group(2) var tracerBrdfLut_0 : texture_2d<f32>;

@binding(6) @group(2) var tracerCloudShadow_0 : texture_2d<f32>;

@binding(7) @group(2) var tracerSkyView_0 : texture_2d<f32>;

@binding(8) @group(2) var tracerFogVolume_0 : texture_3d<f32>;

@binding(9) @group(2) var tracerSkyVisibility_0 : texture_3d<f32>;

@binding(10) @group(2) var tracerSkyTable_0 : texture_2d<f32>;

struct SkyDraw_0
{
     direction_0 : vec3<f32>,
     pdf_0 : f32,
};

fn cube_direction_0( face_0 : u32,  uv_0 : vec2<f32>) -> vec3<f32>
{
    var a_0 : f32 = 2.0f * uv_0.x - 1.0f;
    var b_0 : f32 = 1.0f - 2.0f * uv_0.y;
    var dir_0 : vec3<f32>;
    switch(face_0)
    {
    case u32(0):
        {
            dir_0 = vec3<f32>(1.0f, b_0, - a_0);
        }
    case u32(1):
        {
            dir_0 = vec3<f32>(-1.0f, b_0, a_0);
        }
    case u32(2):
        {
            dir_0 = vec3<f32>(a_0, 1.0f, - b_0);
        }
    case u32(3):
        {
            dir_0 = vec3<f32>(a_0, -1.0f, b_0);
        }
    case u32(4):
        {
            dir_0 = vec3<f32>(a_0, b_0, 1.0f);
        }
    default :
        {
            dir_0 = vec3<f32>(- a_0, b_0, -1.0f);
        }
    }
    return normalize(dir_0);
}

fn turn_about_up_0( dir_1 : vec3<f32>,  yaw_0 : f32) -> vec3<f32>
{
    var c_0 : f32 = cos(yaw_0);
    var s_0 : f32 = sin(yaw_0);
    var _S1 : f32 = dir_1.x;
    var _S2 : f32 = dir_1.z;
    return vec3<f32>(c_0 * _S1 + s_0 * _S2, dir_1.y, c_0 * _S2 - s_0 * _S1);
}

fn sky_cell_density_0( share_0 : f32,  uv_1 : vec2<f32>) -> f32
{
    var at_0 : vec2<f32> = vec2<f32>(2.0f) * uv_1 - vec2<f32>(1.0f);
    var squared_0 : f32 = 1.0f + dot(at_0, at_0);
    return share_0 * squared_0 * sqrt(squared_0) / 24.0f;
}

fn draw_sky_0( pick_0 : vec2<f32>,  within_0 : vec2<f32>) -> SkyDraw_0
{
    var _S3 : u32 = u32(traceFrame_0.sky_turn_0.z);
    var cells_0 : u32 = u32(6) * _S3 * _S3;
    var _S4 : u32 = min(u32(pick_0.x * f32(cells_0)), cells_0 - u32(1));
    var _S5 : u32 = u32(traceFrame_0.sky_turn_0.z);
    var _S6 : u32 = _S4 % _S5;
    var _S7 : i32 = i32(_S6);
    var _S8 : u32 = _S4 / _S5;
    var _S9 : vec3<i32> = vec3<i32>(_S7, i32(_S8), i32(0));
    var _S10 : vec4<f32> = (textureLoad((tracerSkyTable_0), ((_S9)).xy, ((_S9)).z));
    var kept_0 : bool = ((pick_0.y) < (_S10.x));
    var index_0 : u32;
    if(!kept_0)
    {
        index_0 = u32(_S10.y);
    }
    else
    {
        index_0 = _S4;
    }
    var row_0 : u32 = index_0 / _S3;
    var _S11 : u32 = index_0 % _S3;
    var _S12 : f32 = f32(_S11);
    var _S13 : u32 = row_0 % _S3;
    var uv_2 : vec2<f32> = (vec2<f32>(_S12, f32(_S13)) + within_0) / vec2<f32>(f32(_S3));
    var o_0 : SkyDraw_0;
    var _S14 : u32 = row_0 / _S3;
    o_0.direction_0 = turn_about_up_0(cube_direction_0(_S14, uv_2), - traceFrame_0.sky_turn_0.x);
    var _S15 : f32;
    if(kept_0)
    {
        _S15 = _S10.z;
    }
    else
    {
        _S15 = _S10.w;
    }
    o_0.pdf_0 = sky_cell_density_0(_S15, uv_2);
    return o_0;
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
     position_0 : vec3<f32>,
     face_normal_0 : vec3<f32>,
     normal_0 : vec3<f32>,
     albedo_0 : vec3<f32>,
     emissive_0 : vec3<f32>,
     metallic_0 : f32,
     dielectric_0 : vec4<f32>,
     roughness_0 : f32,
     occlusion_0 : f32,
     coverage_0 : f32,
     unlit_0 : bool,
     layers_0 : SurfaceLayers_0,
};

struct PathRng_0
{
     seed_0 : u32,
     index_1 : u32,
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
    var _S16 : u32 = reverseBits(x_1);
    var _S17 : u32 = (((_S16 ^ ((_S16 * u32(1025551850))))) + seed_1) * ((((seed_1 >> (u32(16)))) | (u32(1))));
    var _S18 : u32 = (_S17 ^ ((_S17 * u32(89287766))));
    return reverseBits((_S18 ^ ((_S18 * u32(1403136100)))));
}

fn sobol_second_0( index_2 : u32) -> u32
{
    var x_2 : u32 = reverseBits(index_2);
    var x_3 : u32 = (x_2 ^ (((x_2 << (u32(16))))));
    var x_4 : u32 = (x_3 ^ (((((x_3 & (u32(16711935)))) << (u32(8))))));
    var x_5 : u32 = (x_4 ^ (((((x_4 & (u32(252645135)))) << (u32(4))))));
    var x_6 : u32 = (x_5 ^ (((((x_5 & (u32(858993459)))) << (u32(2))))));
    return (x_6 ^ (((((x_6 & (u32(1431655765)))) << (u32(1))))));
}

fn rng_next_0( rng_0 : ptr<function, PathRng_0>) -> f32
{
    var pair_0 : u32 = mix_bits_0((((*rng_0).seed_0) ^ ((mix_bits_0((((*rng_0).dimension_0) >> (u32(1))))))));
    var index_3 : u32 = owen_scramble_0((*rng_0).index_1, pair_0);
    var second_0 : bool = ((((*rng_0).dimension_0) & (u32(1)))) != u32(0);
    var bits_0 : u32;
    if(second_0)
    {
        bits_0 = sobol_second_0(index_3);
    }
    else
    {
        bits_0 = reverseBits(index_3);
    }
    (*rng_0).dimension_0 = (*rng_0).dimension_0 + u32(1);
    var _S19 : u32;
    if(second_0)
    {
        _S19 = u32(2);
    }
    else
    {
        _S19 = u32(1);
    }
    return f32(owen_scramble_0(bits_0, mix_bits_0((pair_0 ^ (_S19))))) / 4.294967296e+09f;
}

fn rng_next_pair_0( rng_1 : ptr<function, PathRng_0>) -> vec2<f32>
{
    (*rng_1).dimension_0 = (*rng_1).dimension_0 + ((((*rng_1).dimension_0) & (u32(1))));
    var x_7 : f32 = rng_next_0(&((*rng_1)));
    var _S20 : f32 = rng_next_0(&((*rng_1)));
    return vec2<f32>(x_7, _S20);
}

fn surface_reflectance_0( albedo_1 : vec3<f32>,  metallic_1 : f32,  dielectric_1 : vec4<f32>) -> vec4<f32>
{
    return mix(dielectric_1, vec4<f32>(albedo_1, 1.0f), vec4<f32>(metallic_1));
}

fn filmed_0( reflectance_0 : vec4<f32>,  layers_1 : SurfaceLayers_0) -> vec4<f32>
{
    return mix(reflectance_0, layers_1.film_seen_0, vec4<f32>(layers_1.film_0));
}

fn hit_reflectance_0( s_1 : TracedSurface_0) -> vec4<f32>
{
    return filmed_0(surface_reflectance_0(s_1.albedo_0, s_1.metallic_0, s_1.dielectric_0), s_1.layers_0);
}

struct Bounce_0
{
     direction_1 : vec3<f32>,
     weight_0 : vec3<f32>,
     pdf_1 : f32,
};

fn has_sheen_0( layers_2 : SurfaceLayers_0) -> bool
{
    return ((max(layers_2.sheen_0.x, max(layers_2.sheen_0.y, layers_2.sheen_0.z))) > 0.0f);
}

fn has_layers_0( layers_3 : SurfaceLayers_0) -> bool
{
    var _S21 : bool;
    if(((layers_3.coat_0) > 0.0f))
    {
        _S21 = true;
    }
    else
    {
        _S21 = has_sheen_0(layers_3);
    }
    if(_S21)
    {
        _S21 = true;
    }
    else
    {
        _S21 = ((layers_3.anisotropy_0) > 0.0f);
    }
    if(_S21)
    {
        _S21 = true;
    }
    else
    {
        _S21 = ((layers_3.transmission_0) > 0.0f);
    }
    if(_S21)
    {
        _S21 = true;
    }
    else
    {
        _S21 = ((layers_3.film_0) > 0.0f);
    }
    return _S21;
}

fn fresnel_schlick_0( cos_theta_0 : f32,  reflectance_1 : vec4<f32>) -> vec3<f32>
{
    var _S22 : vec3<f32> = reflectance_1.xyz;
    return _S22 + (vec3<f32>(reflectance_1.w) - _S22) * vec3<f32>(pow(clamp(1.0f - cos_theta_0, 0.0f, 1.0f), 5.0f));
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
    var _S23 : f32 = max(roughness_1, 0.045000001788139343f);
    return _S23 * _S23 / 2.0f;
}

fn distribution_ggx_0( n_dot_h_1 : f32,  roughness_2 : f32) -> f32
{
    var _S24 : f32 = max(roughness_2, 0.045000001788139343f);
    var a_1 : f32 = _S24 * _S24;
    var a2_1 : f32 = a_1 * a_1;
    var denom_0 : f32 = n_dot_h_1 * n_dot_h_1 * (a2_1 - 1.0f) + 1.0f;
    return a2_1 / (3.1415927410125732f * max(denom_0 * denom_0, 9.99999968265522539e-21f));
}

fn geometry_smith_k_0( n_dot_v_2 : f32,  n_dot_l_0 : f32,  k_0 : f32) -> f32
{
    var _S25 : f32 = 1.0f - k_0;
    return n_dot_v_2 / max(n_dot_v_2 * _S25 + k_0, 9.99999997475242708e-07f) * (n_dot_l_0 / max(n_dot_l_0 * _S25 + k_0, 9.99999997475242708e-07f));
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

fn brdf_smith_k_0( n_0 : vec3<f32>,  v_0 : vec3<f32>,  l_1 : vec3<f32>,  albedo_4 : vec3<f32>,  metallic_3 : f32,  roughness_4 : f32,  reflectance_6 : vec4<f32>,  radiance_1 : vec3<f32>,  k_2 : f32,  energy_2 : vec2<f32>) -> vec3<f32>
{
    var h_0 : vec3<f32> = normalize(l_1 + v_0);
    var _S26 : f32 = max(dot(n_0, l_1), 0.0f);
    return (saturate(vec3<f32>(1.0f) - specular_albedo_0(energy_2, reflectance_6)) * vec3<f32>((1.0f - metallic_3)) * lambert_diffuse_0(albedo_4) + multiscatter_gain_0(energy_2, reflectance_6) * ggx_single_scatter_0(max(dot(n_0, v_0), 9.9999997473787516e-05f), _S26, max(dot(n_0, h_0), 0.0f), max(dot(h_0, v_0), 0.0f), max(roughness_4, 0.045000001788139343f), reflectance_6, k_2)) * radiance_1 * vec3<f32>(_S26);
}

fn brdf_sampled_0( n_1 : vec3<f32>,  v_1 : vec3<f32>,  l_2 : vec3<f32>,  albedo_5 : vec3<f32>,  metallic_4 : f32,  roughness_5 : f32,  reflectance_7 : vec4<f32>,  energy_3 : vec2<f32>) -> vec3<f32>
{
    return brdf_smith_k_0(n_1, v_1, l_2, albedo_5, metallic_4, roughness_5, reflectance_7, vec3<f32>(1.0f), smith_k_sampled_0(roughness_5), energy_3);
}

fn bounce_towards_0( direction_2 : vec3<f32>,  n_2 : vec3<f32>,  face_normal_1 : vec3<f32>,  v_2 : vec3<f32>,  albedo_6 : vec3<f32>,  metallic_5 : f32,  roughness_6 : f32,  reflectance_8 : vec4<f32>,  energy_4 : vec2<f32>) -> Bounce_0
{
    var o_1 : Bounce_0;
    var _S27 : vec3<f32> = normalize(direction_2);
    o_1.direction_1 = _S27;
    o_1.weight_0 = vec3<f32>(0.0f);
    o_1.pdf_1 = 0.0f;
    var n_dot_l_2 : f32 = dot(n_2, _S27);
    var _S28 : bool;
    if((n_dot_l_2 <= 0.0f))
    {
        _S28 = true;
    }
    else
    {
        _S28 = ((dot(face_normal_1, o_1.direction_1)) <= 0.0f);
    }
    if(_S28)
    {
        return o_1;
    }
    var _S29 : f32 = max(dot(n_2, v_2), 9.9999997473787516e-05f);
    var specular_1 : f32 = specular_lobe_probability_0(albedo_6, metallic_5, reflectance_8, _S29);
    var _S30 : f32 = specular_1 * ggx_visible_normal_pdf_0(_S29, max(dot(n_2, normalize(v_2 + o_1.direction_1)), 0.0f), roughness_6 * roughness_6) + (1.0f - specular_1) * n_dot_l_2 / 3.1415927410125732f;
    o_1.pdf_1 = _S30;
    o_1.weight_0 = brdf_sampled_0(n_2, v_2, o_1.direction_1, albedo_6, metallic_5, roughness_6, reflectance_8, energy_4) / vec3<f32>(max(_S30, 9.99999997475242708e-07f));
    return o_1;
}

fn goes_through_0( layers_4 : SurfaceLayers_0,  n_3 : vec3<f32>,  l_3 : vec3<f32>) -> bool
{
    var _S31 : bool;
    if(((layers_4.transmission_0) > 0.0f))
    {
        _S31 = ((dot(n_3, l_3)) < 0.0f);
    }
    else
    {
        _S31 = false;
    }
    return _S31;
}

fn layers_face_0( layers_5 : SurfaceLayers_0,  n_4 : vec3<f32>,  l_4 : vec3<f32>) -> bool
{
    var _S32 : bool;
    if(((dot(n_4, l_4)) > 0.0f))
    {
        _S32 = true;
    }
    else
    {
        _S32 = goes_through_0(layers_5, n_4, l_4);
    }
    if(_S32)
    {
        _S32 = true;
    }
    else
    {
        if(((layers_5.coat_0) > 0.0f))
        {
            _S32 = ((dot(layers_5.coat_normal_0, l_4)) > 0.0f);
        }
        else
        {
            _S32 = false;
        }
    }
    return _S32;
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
    var _S33 : f32 = coat_albedo_0(layers_12);
    var _S34 : f32 = under_all_0 * dot(mirrored_0, LUMA_1);
    var _S35 : f32 = under_all_0 * dot(saturate(vec3<f32>(1.0f) - mirrored_0) * vec3<f32>((1.0f - metallic_7)) * albedo_8 * vec3<f32>((1.0f - layers_12.transmission_0)), LUMA_1);
    var _S36 : f32 = coat_transmission_0(layers_12) * dot(sheen_albedo_0(layers_12), LUMA_1);
    var _S37 : f32;
    if((_S33 > 0.0f))
    {
        _S37 = max(_S33, 0.10000000149011612f);
    }
    else
    {
        _S37 = 0.0f;
    }
    var _S38 : f32;
    if((_S34 > 0.0f))
    {
        _S38 = max(_S34, 0.10000000149011612f);
    }
    else
    {
        _S38 = 0.0f;
    }
    var _S39 : f32;
    if((_S35 > 0.0f))
    {
        _S39 = max(_S35, 0.10000000149011612f);
    }
    else
    {
        _S39 = 0.0f;
    }
    var _S40 : f32;
    if((_S36 > 0.0f))
    {
        _S40 = max(_S36, 0.10000000149011612f);
    }
    else
    {
        _S40 = 0.0f;
    }
    var chances_0 : vec4<f32> = vec4<f32>(_S37, _S38, _S39, _S40);
    var through_1 : f32 = under_all_0 * dot(through_share_0(albedo_8, metallic_7, reflectance_10, energy_6, layers_12), LUMA_1);
    var _S41 : f32 = _S37 + _S38 + _S39 + _S40;
    if((through_1 > 0.0f))
    {
        _S37 = max(through_1, 0.10000000149011612f);
    }
    else
    {
        _S37 = 0.0f;
    }
    return chances_0 / vec4<f32>((_S41 + _S37));
}

fn stretched_frame_0( n_5 : vec3<f32>,  stretch_1 : vec3<f32>,  direction_3 : vec3<f32>) -> vec3<f32>
{
    return vec3<f32>(dot(direction_3, stretch_1), dot(direction_3, cross(n_5, stretch_1)), dot(direction_3, n_5));
}

fn stretched_distribution_0( h_1 : vec3<f32>,  alpha_1 : vec2<f32>) -> f32
{
    var slope_0 : vec2<f32> = h_1.xy / alpha_1;
    var _S42 : f32 = h_1.z;
    var d_1 : f32 = dot(slope_0, slope_0) + _S42 * _S42;
    return 1.0f / (3.1415927410125732f * alpha_1.x * alpha_1.y * d_1 * d_1);
}

fn stretched_pdf_0( v_3 : vec3<f32>,  h_2 : vec3<f32>,  alpha_2 : vec2<f32>) -> f32
{
    var aside_0 : vec2<f32> = alpha_2 * v_3.xy;
    var _S43 : f32 = max(v_3.z, 9.9999997473787516e-05f);
    return stretched_distribution_0(h_2, alpha_2) / (2.0f * (_S43 + sqrt(dot(aside_0, aside_0) + _S43 * _S43)));
}

fn base_pdf_0( n_6 : vec3<f32>,  v_4 : vec3<f32>,  h_3 : vec3<f32>,  roughness_7 : f32,  layers_13 : SurfaceLayers_0) -> f32
{
    if(((layers_13.anisotropy_0) > 0.0f))
    {
        return stretched_pdf_0(stretched_frame_0(n_6, layers_13.stretch_0, v_4), stretched_frame_0(n_6, layers_13.stretch_0, h_3), layers_13.stretch_alpha_0);
    }
    return ggx_visible_normal_pdf_0(max(dot(n_6, v_4), 9.9999997473787516e-05f), max(dot(n_6, h_3), 0.0f), roughness_7 * roughness_7);
}

fn through_chance_0( chances_1 : vec4<f32>,  layers_14 : SurfaceLayers_0) -> f32
{
    var _S44 : bool;
    if(((layers_14.transmission_0) <= 0.0f))
    {
        _S44 = true;
    }
    else
    {
        var _S45 : vec3<f32> = layers_14.through_0;
        _S44 = ((dot(_S45, _S45)) <= 0.0f);
    }
    if(_S44)
    {
        return 0.0f;
    }
    return saturate(1.0f - (chances_1.x + chances_1.y + chances_1.z + chances_1.w));
}

fn narrow_mirror_density_0( n_7 : vec3<f32>,  u_0 : vec3<f32>,  l_5 : vec3<f32>,  alpha_3 : f32) -> f32
{
    var h_4 : vec3<f32> = u_0 + l_5;
    var size_1 : f32 = dot(h_4, h_4);
    var _S46 : bool;
    if((size_1 < 9.999999960041972e-13f))
    {
        _S46 = true;
    }
    else
    {
        _S46 = ((dot(n_7, h_4)) <= 0.0f);
    }
    if(_S46)
    {
        return 0.0f;
    }
    var h_5 : vec3<f32> = h_4 / vec3<f32>(sqrt(size_1));
    var aside_1 : vec3<f32> = cross(n_7, h_5);
    var n_dot_h_3 : f32 = dot(n_7, h_5);
    var _S47 : f32 = max(dot(n_7, u_0), 9.9999997473787516e-05f);
    var a2_2 : f32 = alpha_3 * alpha_3;
    var d_2 : f32 = n_dot_h_3 * n_dot_h_3 * a2_2 + dot(aside_1, aside_1);
    return a2_2 * (2.0f / (_S47 + sqrt(a2_2 + (1.0f - a2_2) * _S47 * _S47))) / (12.566370964050293f * d_2 * d_2);
}

fn through_density_0( layers_15 : SurfaceLayers_0,  n_8 : vec3<f32>,  l_6 : vec3<f32>) -> f32
{
    var down_1 : f32 = - dot(n_8, l_6);
    var _S48 : bool;
    if((down_1 <= 0.0f))
    {
        _S48 = true;
    }
    else
    {
        _S48 = ((layers_15.through_alpha_0) <= 0.0f);
    }
    if(_S48)
    {
        _S48 = true;
    }
    else
    {
        _S48 = ((dot(n_8, layers_15.through_0)) <= 0.0f);
    }
    if(_S48)
    {
        return 0.0f;
    }
    return narrow_mirror_density_0(n_8, layers_15.through_0, l_6 + vec3<f32>((2.0f * down_1)) * n_8, layers_15.through_alpha_0) + narrow_mirror_density_0(n_8, layers_15.through_0, l_6, layers_15.through_alpha_0);
}

fn layered_pdf_0( n_9 : vec3<f32>,  v_5 : vec3<f32>,  l_7 : vec3<f32>,  roughness_8 : f32,  layers_16 : SurfaceLayers_0,  chances_2 : vec4<f32>) -> f32
{
    var h_6 : vec3<f32> = normalize(v_5 + l_7);
    var mirrored_1 : f32;
    if(((dot(n_9, h_6)) > 0.0f))
    {
        mirrored_1 = chances_2.y * base_pdf_0(n_9, v_5, h_6, roughness_8, layers_16);
    }
    else
    {
        mirrored_1 = 0.0f;
    }
    var _S49 : f32 = dot(n_9, l_7);
    var pdf_2 : f32 = mirrored_1 + chances_2.z * max(_S49, 0.0f) / 3.1415927410125732f;
    var pdf_3 : f32;
    if((_S49 > 0.0f))
    {
        pdf_3 = pdf_2 + chances_2.w / 6.2831854820251465f;
    }
    else
    {
        pdf_3 = pdf_2;
    }
    var _S50 : f32 = chances_2.x;
    var _S51 : bool;
    if((_S50 > 0.0f))
    {
        _S51 = ((dot(layers_16.coat_normal_0, h_6)) > 0.0f);
    }
    else
    {
        _S51 = false;
    }
    if(_S51)
    {
        var _S52 : f32 = layers_16.coat_roughness_0;
        pdf_3 = pdf_3 + _S50 * ggx_visible_normal_pdf_0(max(dot(layers_16.coat_normal_0, v_5), 9.9999997473787516e-05f), max(dot(layers_16.coat_normal_0, h_6), 0.0f), _S52 * _S52);
    }
    return pdf_3 + through_chance_0(chances_2, layers_16) * through_density_0(layers_16, n_9, l_7);
}

fn stretched_roughness_0( direction_4 : vec3<f32>,  alpha_4 : vec2<f32>) -> f32
{
    var _S53 : vec2<f32> = direction_4.xy;
    var squares_0 : vec2<f32> = _S53 * _S53;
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

fn stretched_masking_0( direction_5 : vec3<f32>,  alpha_5 : vec2<f32>,  sampled_0 : bool) -> f32
{
    var roughness_10 : f32 = stretched_roughness_0(direction_5, alpha_5);
    var k_3 : f32;
    if(sampled_0)
    {
        k_3 = smith_k_sampled_0(roughness_10);
    }
    else
    {
        k_3 = smith_k_analytic_0(roughness_10);
    }
    var _S54 : f32 = max(direction_5.z, 9.9999997473787516e-05f);
    return _S54 / (_S54 * (1.0f - k_3) + k_3);
}

fn stretched_brdf_0( v_6 : vec3<f32>,  l_8 : vec3<f32>,  albedo_9 : vec3<f32>,  metallic_8 : f32,  alpha_6 : vec2<f32>,  reflectance_11 : vec4<f32>,  radiance_2 : vec3<f32>,  energy_7 : vec2<f32>,  sampled_1 : bool) -> vec3<f32>
{
    var _S55 : f32 = l_8.z;
    if((_S55 <= 0.0f))
    {
        return vec3<f32>(0.0f);
    }
    var h_7 : vec3<f32> = normalize(v_6 + l_8);
    return (saturate(vec3<f32>(1.0f) - specular_albedo_0(energy_7, reflectance_11)) * vec3<f32>((1.0f - metallic_8)) * lambert_diffuse_0(albedo_9) + multiscatter_gain_0(energy_7, reflectance_11) * fresnel_schlick_0(max(dot(h_7, v_6), 0.0f), reflectance_11) * vec3<f32>((stretched_distribution_0(h_7, alpha_6) * (stretched_masking_0(v_6, alpha_6, sampled_1) * stretched_masking_0(l_8, alpha_6, sampled_1)) / max(4.0f * max(v_6.z, 9.9999997473787516e-05f) * _S55, 9.99999997475242708e-07f)))) * radiance_2 * vec3<f32>(_S55);
}

fn base_brdf_0( n_10 : vec3<f32>,  v_7 : vec3<f32>,  l_9 : vec3<f32>,  albedo_10 : vec3<f32>,  metallic_9 : f32,  roughness_11 : f32,  reflectance_12 : vec4<f32>,  radiance_3 : vec3<f32>,  energy_8 : vec2<f32>,  layers_17 : SurfaceLayers_0,  sampled_2 : bool) -> vec3<f32>
{
    if(((layers_17.anisotropy_0) > 0.0f))
    {
        return stretched_brdf_0(stretched_frame_0(n_10, layers_17.stretch_0, v_7), stretched_frame_0(n_10, layers_17.stretch_0, l_9), albedo_10, metallic_9, layers_17.stretch_alpha_0, reflectance_12, radiance_3, energy_8, sampled_2);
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
    return brdf_smith_k_0(n_10, v_7, l_9, albedo_10, metallic_9, roughness_11, reflectance_12, radiance_3, k_4, energy_8);
}

fn sheen_hiding_0( cosine_0 : f32,  roughness_12 : f32) -> f32
{
    var smoothness_0 : f32 = 1.0f - roughness_12 * roughness_12;
    var t_0 : f32 = smoothness_0 * smoothness_0;
    var a_2 : f32 = mix(21.547300338745117f, 25.324499130249023f, t_0);
    var b_1 : f32 = mix(3.8298699855804443f, 3.324350118637085f, t_0);
    var c_1 : f32 = mix(0.19822999835014343f, 0.16800999641418457f, t_0);
    var d_3 : f32 = mix(-1.9775999784469604f, -1.2739299535751343f, t_0);
    var e_0 : f32 = mix(-4.3205399513244629f, -4.8596701622009277f, t_0);
    var x_8 : f32 = clamp(cosine_0, 9.9999997473787516e-05f, 1.0f);
    var _S56 : bool = (x_8 < 0.5f);
    var near_0 : f32;
    if(_S56)
    {
        near_0 = x_8;
    }
    else
    {
        near_0 = 1.0f - x_8;
    }
    var curve_0 : f32 = a_2 / (1.0f + b_1 * pow(max(near_0, 1.00000001168609742e-07f), c_1)) + d_3 * near_0 + e_0;
    if(_S56)
    {
        return exp(curve_0);
    }
    return exp(2.0f * (a_2 / (1.0f + b_1 * pow(0.5f, c_1)) + d_3 * 0.5f + e_0) - curve_0);
}

fn sheen_distribution_0( n_dot_h_4 : f32,  roughness_13 : f32) -> f32
{
    var power_0 : f32 = 1.0f / (roughness_13 * roughness_13);
    return (2.0f + power_0) * pow(max(1.0f - n_dot_h_4 * n_dot_h_4, 1.00000001168609742e-07f), 0.5f * power_0) / 6.2831854820251465f;
}

fn sheen_lobe_0( n_11 : vec3<f32>,  v_8 : vec3<f32>,  l_10 : vec3<f32>,  roughness_14 : f32) -> f32
{
    var n_dot_l_3 : f32 = dot(n_11, l_10);
    if((n_dot_l_3 <= 0.0f))
    {
        return 0.0f;
    }
    var _S57 : f32 = max(dot(n_11, v_8), 9.9999997473787516e-05f);
    return sheen_distribution_0(saturate(dot(n_11, normalize(v_8 + l_10))), roughness_14) / ((1.0f + sheen_hiding_0(_S57, roughness_14) + sheen_hiding_0(n_dot_l_3, roughness_14)) * 4.0f * _S57);
}

fn layered_brdf_0( n_12 : vec3<f32>,  v_9 : vec3<f32>,  l_11 : vec3<f32>,  albedo_11 : vec3<f32>,  metallic_10 : f32,  roughness_15 : f32,  reflectance_13 : vec4<f32>,  radiance_4 : vec3<f32>,  energy_9 : vec2<f32>,  layers_18 : SurfaceLayers_0,  sampled_3 : bool) -> vec3<f32>
{
    var below_0 : vec3<f32>;
    if(goes_through_0(layers_18, n_12, l_11))
    {
        below_0 = through_share_0(albedo_11, metallic_10, reflectance_13, energy_9, layers_18) * radiance_4 * vec3<f32>(through_density_0(layers_18, n_12, l_11));
    }
    else
    {
        below_0 = base_brdf_0(n_12, v_9, l_11, albedo_11 * vec3<f32>((1.0f - layers_18.transmission_0)), metallic_10, roughness_15, reflectance_13, radiance_4, energy_9, layers_18, sampled_3);
    }
    if(has_sheen_0(layers_18))
    {
        below_0 = below_0 * vec3<f32>(sheen_transmission_0(layers_18)) + layers_18.sheen_0 * radiance_4 * vec3<f32>((sheen_lobe_0(n_12, v_9, l_11, layers_18.sheen_roughness_0) / max(layers_18.sheen_seen_0, 1.0f)));
    }
    if(((layers_18.coat_0) <= 0.0f))
    {
        return below_0;
    }
    if(((dot(layers_18.coat_normal_0, l_11)) <= 0.0f))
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
    return below_0 * vec3<f32>(coat_transmission_0(layers_18)) + brdf_smith_k_0(layers_18.coat_normal_0, v_9, l_11, vec3<f32>(0.0f), 0.0f, layers_18.coat_roughness_0, vec4<f32>(0.039999999105930328f, 0.039999999105930328f, 0.039999999105930328f, 1.0f), radiance_4, coat_k_0, layers_18.coat_energy_0) * vec3<f32>(layers_18.coat_0);
}

fn layered_sampled_0( n_13 : vec3<f32>,  v_10 : vec3<f32>,  l_12 : vec3<f32>,  albedo_12 : vec3<f32>,  metallic_11 : f32,  roughness_16 : f32,  reflectance_14 : vec4<f32>,  energy_10 : vec2<f32>,  layers_19 : SurfaceLayers_0) -> vec3<f32>
{
    return layered_brdf_0(n_13, v_10, l_12, albedo_12, metallic_11, roughness_16, reflectance_14, vec3<f32>(1.0f), energy_10, layers_19, true);
}

fn layered_towards_0( direction_6 : vec3<f32>,  n_14 : vec3<f32>,  face_normal_2 : vec3<f32>,  v_11 : vec3<f32>,  albedo_13 : vec3<f32>,  metallic_12 : f32,  roughness_17 : f32,  reflectance_15 : vec4<f32>,  energy_11 : vec2<f32>,  layers_20 : SurfaceLayers_0) -> Bounce_0
{
    if(!has_layers_0(layers_20))
    {
        return bounce_towards_0(direction_6, n_14, face_normal_2, v_11, albedo_13, metallic_12, roughness_17, reflectance_15, energy_11);
    }
    var o_2 : Bounce_0;
    var _S58 : vec3<f32> = normalize(direction_6);
    o_2.direction_1 = _S58;
    o_2.weight_0 = vec3<f32>(0.0f);
    o_2.pdf_1 = 0.0f;
    var side_0 : f32;
    if(goes_through_0(layers_20, n_14, _S58))
    {
        side_0 = -1.0f;
    }
    else
    {
        side_0 = 1.0f;
    }
    var _S59 : bool;
    if(((dot(face_normal_2, o_2.direction_1) * side_0) <= 0.0f))
    {
        _S59 = true;
    }
    else
    {
        _S59 = !layers_face_0(layers_20, n_14, o_2.direction_1);
    }
    if(_S59)
    {
        return o_2;
    }
    var _S60 : f32 = layered_pdf_0(n_14, v_11, o_2.direction_1, roughness_17, layers_20, layered_chances_0(albedo_13, metallic_12, reflectance_15, energy_11, layers_20));
    o_2.pdf_1 = _S60;
    o_2.weight_0 = layered_sampled_0(n_14, v_11, o_2.direction_1, albedo_13, metallic_12, roughness_17, reflectance_15, energy_11, layers_20) / vec3<f32>(max(_S60, 9.99999997475242708e-07f));
    return o_2;
}

fn blend_choice_0( rng_2 : PathRng_0,  ray_0 : u32) -> u32
{
    return ((mix_bits_0(((rng_2.seed_0) ^ ((mix_bits_0(((rng_2.index_1) ^ ((mix_bits_0(rng_2.dimension_0 * u32(4) + ray_0)))))))))) | (u32(4)));
}

fn power_heuristic_0( pdf_4 : f32,  other_0 : f32) -> f32
{
    var _S61 : f32;
    if((other_0 > 0.0f))
    {
        var _S62 : f32 = pdf_4 * pdf_4;
        _S61 = _S62 / (_S62 + other_0 * other_0);
    }
    else
    {
        _S61 = 1.0f;
    }
    return _S61;
}

fn share_below_horizon_0( height_0 : f32,  roughness_18 : f32) -> f32
{
    var sharpness_0 : f32 = 0.5f * (1.0f / max(roughness_18 * roughness_18, 9.9999997473787516e-05f) + sqrt(roughness_18));
    return 0.5f - 0.5f * sharpness_0 * height_0 / sqrt(1.0f + (sharpness_0 * sharpness_0 - 1.0f) * height_0 * height_0);
}

fn sky_gradient_0( dir_2 : vec3<f32>) -> vec3<f32>
{
    var _S63 : f32 = dir_2.y;
    if((_S63 >= 0.0f))
    {
        return mix(vec3<f32>(0.55000001192092896f, 0.62000000476837158f, 0.72000002861022949f), vec3<f32>(0.090000003576278687f, 0.15999999642372131f, 0.34999999403953552f), vec3<f32>(pow(clamp(_S63, 0.0f, 1.0f), 0.69999998807907104f)));
    }
    else
    {
        return mix(vec3<f32>(0.55000001192092896f, 0.62000000476837158f, 0.72000002861022949f), vec3<f32>(0.18000000715255737f, 0.15999999642372131f, 0.15000000596046448f), vec3<f32>(clamp(- _S63 * 3.0f, 0.0f, 1.0f)));
    }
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
    var k_5 : vec3<f32> = abs(m_0) * cloud_1.radius_0;
    var _S64 : vec3<f32> = - (m_0 * (ro_0 - cloud_1.offset_0));
    var t1_0 : vec3<f32> = _S64 - k_5;
    var t2_0 : vec3<f32> = _S64 + k_5;
    var _S65 : f32 = max(max(t1_0.x, t1_0.y), t1_0.z);
    var _S66 : f32 = min(min(t2_0.x, t2_0.y), t2_0.z);
    var _S67 : bool;
    if((_S65 > _S66))
    {
        _S67 = true;
    }
    else
    {
        _S67 = (_S66 < 0.0f);
    }
    if(_S67)
    {
        return false;
    }
    (*oT_0) = vec2<f32>(_S65, _S66);
    return true;
}

struct CloudShadowSpace_0
{
     u_1 : vec3<f32>,
     v_12 : vec3<f32>,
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
    var _S68 : vec3<f32> = normalize(cross(reference_0, toLight_0));
    space_0.u_1 = _S68;
    var _S69 : vec3<f32> = cross(toLight_0, _S68);
    space_0.v_12 = _S69;
    space_0.centre_0 = vec2<f32>(dot(_S68, cloud_2.offset_0), dot(_S69, cloud_2.offset_0));
    space_0.half_extent_0 = vec2<f32>(dot(abs(_S68), cloud_2.radius_0), dot(abs(_S69), cloud_2.radius_0));
    return space_0;
}

fn cloud_shadow_texel_position_0( space_1 : CloudShadowSpace_0,  position_1 : vec3<f32>) -> vec2<f32>
{
    var _S70 : vec2<f32> = vec2<f32>(0.5f);
    return ((vec2<f32>(dot(space_1.u_1, position_1), dot(space_1.v_12, position_1)) - space_1.centre_0) / space_1.half_extent_0 * _S70 + _S70) * vec2<f32>(512.0f) - _S70;
}

fn TracerCloudShadowTexels_optical_depth_0( texel_0 : vec2<i32>) -> f32
{
    var _S71 : vec3<i32> = vec3<i32>(texel_0, i32(0));
    return (textureLoad((tracerCloudShadow_0), ((_S71)).xy, ((_S71)).z).x);
}

fn cloud_shadow_bilinear_0( position_2 : vec2<f32>) -> f32
{
    var base_0 : vec2<f32> = floor(position_2);
    var f_0 : vec2<f32> = position_2 - base_0;
    var _S72 : vec2<i32> = vec2<i32>(base_0);
    var _S73 : vec2<i32> = vec2<i32>(i32(0));
    var _S74 : vec2<i32> = vec2<i32>(i32(511));
    var lo_0 : vec2<i32> = clamp(_S72, _S73, _S74);
    var hi_0 : vec2<i32> = clamp(_S72 + vec2<i32>(i32(1)), _S73, _S74);
    var _S75 : f32 = f_0.x;
    return mix(mix(TracerCloudShadowTexels_optical_depth_0(lo_0), TracerCloudShadowTexels_optical_depth_0(vec2<i32>(hi_0.x, lo_0.y)), _S75), mix(TracerCloudShadowTexels_optical_depth_0(vec2<i32>(lo_0.x, hi_0.y)), TracerCloudShadowTexels_optical_depth_0(hi_0), _S75), f_0.y);
}

fn is_finite_0( x_9 : f32) -> bool
{
    return (((bitcast<u32>((x_9))) & (u32(2139095040)))) != u32(2139095040);
}

fn cloud_sunward_depth_0( cloud_3 : Clouds_0,  toLight_1 : vec3<f32>,  position_3 : vec3<f32>) -> f32
{
    var _S76 : f32 = cloud_shadow_bilinear_0(cloud_shadow_texel_position_0(cloud_shadow_space_0(cloud_3, toLight_1), position_3));
    var _S77 : bool;
    if(is_finite_0(_S76))
    {
        _S77 = (_S76 > 0.0f);
    }
    else
    {
        _S77 = false;
    }
    var _S78 : f32;
    if(_S77)
    {
        _S78 = _S76;
    }
    else
    {
        _S78 = 0.0f;
    }
    return _S78;
}

fn cloud_sky_transmittance_0( cloud_4 : Clouds_0,  toLight_2 : vec3<f32>,  position_4 : vec3<f32>,  dir_3 : vec3<f32>) -> f32
{
    var oT_1 : vec2<f32>;
    var _S79 : bool = box_intersect_0(position_4, dir_3, cloud_4, &(oT_1));
    if(!_S79)
    {
        return 1.0f;
    }
    var _S80 : f32 = max(oT_1.x, 0.0f);
    var ahead_0 : f32 = oT_1.y - _S80;
    var middle_0 : vec3<f32> = position_4 + dir_3 * vec3<f32>((_S80 + 0.5f * ahead_0));
    var sunward_0 : vec2<f32>;
    var _S81 : bool = box_intersect_0(middle_0, toLight_2, cloud_4, &(sunward_0));
    if(!_S81)
    {
        return 1.0f;
    }
    return 1.0f / (1.0f + 0.375f * (cloud_sunward_depth_0(cloud_4, toLight_2, middle_0) * ahead_0 / max(sunward_0.y - sunward_0.x, 9.99999997475242708e-07f)));
}

fn sky_light_sample_0( s_2 : TracedSurface_0,  v_13 : vec3<f32>,  energy_12 : vec2<f32>,  rng_3 : ptr<function, PathRng_0>) -> LightSample_0
{
    var o_3 : LightSample_0;
    o_3.radiance_0 = vec3<f32>(0.0f);
    o_3.l_0 = vec3<f32>(0.0f, 1.0f, 0.0f);
    o_3.distance_0 = 0.0f;
    o_3.blends_0 = u32(0);
    var o_4 : LightSample_0 = o_3;
    if(u32(traceFrame_0.sky_turn_0.z) == u32(0))
    {
        return o_4;
    }
    var pick_1 : vec2<f32> = rng_next_pair_0(&((*rng_3)));
    var _S82 : vec2<f32> = rng_next_pair_0(&((*rng_3)));
    var _S83 : SkyDraw_0 = draw_sky_0(pick_1, _S82);
    var bounce_0 : Bounce_0 = layered_towards_0(_S83.direction_0, s_2.normal_0, s_2.face_normal_0, v_13, s_2.albedo_0, s_2.metallic_0, s_2.roughness_0, hit_reflectance_0(s_2), energy_12, s_2.layers_0);
    o_4.l_0 = bounce_0.direction_1;
    o_4.distance_0 = 10000.0f;
    o_4.blends_0 = blend_choice_0((*rng_3), u32(1));
    var _S84 : bool;
    if(((bounce_0.pdf_1) <= 0.0f))
    {
        _S84 = true;
    }
    else
    {
        _S84 = ((_S83.pdf_0) <= 0.0f);
    }
    if(_S84)
    {
        return o_4;
    }
    var _S85 : vec3<f32> = bounce_0.weight_0 * vec3<f32>((bounce_0.pdf_1 / _S83.pdf_0 * power_heuristic_0(_S83.pdf_0, bounce_0.pdf_1)));
    var _S86 : vec3<f32> = o_4.l_0;
    var baked_0 : vec3<f32> = (textureSampleLevel((tracerPrefiltered_0), (tracerIblSampler_0), (turn_about_up_0(_S86, traceFrame_0.sky_turn_0.x)), (0.0f))).xyz + traceFrame_0.sky_ground_0.xyz * vec3<f32>(share_below_horizon_0(_S86.y, 0.0f));
    var sky_1 : vec3<f32>;
    if((traceFrame_0.lights_0.y) != u32(0))
    {
        sky_1 = baked_0;
    }
    else
    {
        sky_1 = sky_gradient_0(_S86);
    }
    if(((traceFrame_0.cloud_shadow_gate_0.x) >= 0.5f))
    {
        var _S87 : CloudParams_std140_0 = traceFrame_0.cloud_params_0;
        var _S88 : Clouds_0 = cloud_unpack_0(&(_S87));
        sky_1 = sky_1 * vec3<f32>(cloud_sky_transmittance_0(_S88, traceFrame_0.light_dir_0.xyz, s_2.position_0, _S86));
    }
    var _S89 : vec3<f32> = sky_1 * vec3<f32>(traceFrame_0.light_radiance_0.w);
    o_4.radiance_0 = _S85 * _S89;
    return o_4;
}

struct PunctualLight_0
{
     position_5 : vec3<f32>,
     kind_0 : f32,
     radiance_5 : vec3<f32>,
     range_0 : f32,
     direction_7 : vec3<f32>,
     cos_inner_0 : f32,
     cos_outer_0 : f32,
};

fn unpack_punctual_light_0( a_3 : vec4<f32>,  b_2 : vec4<f32>,  c_2 : vec4<f32>,  d_4 : vec4<f32>) -> PunctualLight_0
{
    var light_0 : PunctualLight_0;
    light_0.position_5 = a_3.xyz;
    light_0.kind_0 = a_3.w;
    light_0.radiance_5 = b_2.xyz;
    light_0.range_0 = b_2.w;
    light_0.direction_7 = c_2.xyz;
    light_0.cos_inner_0 = c_2.w;
    light_0.cos_outer_0 = d_4.x;
    return light_0;
}

struct PunctualIncidence_0
{
     l_13 : vec3<f32>,
     distance_1 : f32,
     attenuation_0 : f32,
};

fn punctual_incidence_0( light_1 : PunctualLight_0,  position_6 : vec3<f32>) -> PunctualIncidence_0
{
    var o_5 : PunctualIncidence_0;
    o_5.attenuation_0 = 1.0f;
    if(((light_1.kind_0) > 2.5f))
    {
        o_5.l_13 = normalize(- light_1.direction_7);
        o_5.distance_1 = 3.00000000549775576e+38f;
        return o_5;
    }
    var toLight_3 : vec3<f32> = light_1.position_5 - position_6;
    var _S90 : f32 = max(length(toLight_3), 9.9999997473787516e-05f);
    o_5.distance_1 = _S90;
    o_5.l_13 = toLight_3 / vec3<f32>(_S90);
    o_5.attenuation_0 = 1.0f / (_S90 * _S90);
    if(((light_1.range_0) > 0.0f))
    {
        var k_6 : f32 = clamp(1.0f - pow(o_5.distance_1 / light_1.range_0, 4.0f), 0.0f, 1.0f);
        o_5.attenuation_0 = o_5.attenuation_0 * (k_6 * k_6);
    }
    if(((light_1.kind_0) > 1.5f))
    {
        o_5.attenuation_0 = o_5.attenuation_0 * smoothstep(light_1.cos_outer_0, light_1.cos_inner_0, dot(normalize(light_1.direction_7), - o_5.l_13));
    }
    return o_5;
}

fn layered_direct_0( n_15 : vec3<f32>,  v_14 : vec3<f32>,  l_14 : vec3<f32>,  albedo_14 : vec3<f32>,  metallic_13 : f32,  roughness_19 : f32,  reflectance_16 : vec4<f32>,  radiance_6 : vec3<f32>,  energy_13 : vec2<f32>,  layers_21 : SurfaceLayers_0) -> vec3<f32>
{
    return layered_brdf_0(n_15, v_14, l_14, albedo_14, metallic_13, roughness_19, reflectance_16, radiance_6, energy_13, layers_21, false);
}

fn punctual_sample_0( s_3 : TracedSurface_0,  v_15 : vec3<f32>,  energy_14 : vec2<f32>,  light_2 : PunctualLight_0) -> LightSample_0
{
    var o_6 : LightSample_0;
    o_6.radiance_0 = vec3<f32>(0.0f);
    o_6.l_0 = vec3<f32>(0.0f, 1.0f, 0.0f);
    o_6.distance_0 = 0.0f;
    o_6.blends_0 = u32(0);
    var o_7 : LightSample_0 = o_6;
    var incidence_0 : PunctualIncidence_0 = punctual_incidence_0(light_2, s_3.position_0);
    o_7.l_0 = incidence_0.l_13;
    o_7.distance_0 = incidence_0.distance_1 * 0.99989998340606689f;
    var _S91 : bool;
    if(((incidence_0.attenuation_0) <= 0.0f))
    {
        _S91 = true;
    }
    else
    {
        _S91 = !layers_face_0(s_3.layers_0, s_3.normal_0, incidence_0.l_13);
    }
    if(_S91)
    {
        return o_7;
    }
    o_7.radiance_0 = layered_direct_0(s_3.normal_0, v_15, incidence_0.l_13, s_3.albedo_0, s_3.metallic_0, s_3.roughness_0, hit_reflectance_0(s_3), light_2.radiance_5 * vec3<f32>(incidence_0.attenuation_0), energy_14, s_3.layers_0);
    return o_7;
}

fn picked_punctual_sample_0( s_4 : TracedSurface_0,  v_16 : vec3<f32>,  energy_15 : vec2<f32>,  rng_4 : ptr<function, PathRng_0>) -> LightSample_0
{
    const _S92 : vec3<f32> = vec3<f32>(0.2125999927520752f, 0.71520000696182251f, 0.072200000286102295f);
    var o_8 : LightSample_0;
    o_8.radiance_0 = vec3<f32>(0.0f);
    o_8.l_0 = vec3<f32>(0.0f, 1.0f, 0.0f);
    o_8.distance_0 = 0.0f;
    o_8.blends_0 = u32(0);
    var picked_0 : LightSample_0 = o_8;
    var _S93 : u32 = traceFrame_0.lights_0.x;
    if(_S93 == u32(0))
    {
        return picked_0;
    }
    var _S94 : u32 = min(_S93, u32(16));
    var _S95 : vec2<f32> = rng_next_pair_0(&((*rng_4)));
    var u_2 : vec2<f32> = _S95;
    var chosen_0 : f32 = 1.0f;
    var i_0 : u32 = u32(0);
    var total_0 : f32 = 0.0f;
    loop
    {
        if((i_0 < _S94))
        {
        }
        else
        {
            break;
        }
        var first_0 : u32 = i_0 * _S93 / _S94;
        var _S96 : u32 = i_0 + u32(1);
        var _S97 : u32 = _S96 * _S93 / _S94;
        var stretch_2 : u32 = _S97 - first_0;
        var _S98 : f32 = f32(stretch_2);
        var _S99 : u32 = (first_0 + min(u32(u_2.y * _S98), stretch_2 - u32(1))) * u32(4);
        var light_3 : LightSample_0 = punctual_sample_0(s_4, v_16, energy_15, unpack_punctual_light_0(tracerLights_0[_S99], tracerLights_0[_S99 + u32(1)], tracerLights_0[_S99 + u32(2)], tracerLights_0[_S99 + u32(3)]));
        var _S100 : vec3<f32> = light_3.radiance_0 * vec3<f32>(_S98);
        light_3.radiance_0 = _S100;
        var weight_1 : f32 = dot(_S100, _S92);
        if((weight_1 <= 0.0f))
        {
            i_0 = _S96;
            continue;
        }
        var total_1 : f32 = total_0 + weight_1;
        var share_1 : f32 = weight_1 / total_1;
        var chosen_1 : f32;
        if(((u_2.x) <= share_1))
        {
            picked_0 = light_3;
            u_2[i32(0)] = u_2[i32(0)] / share_1;
            chosen_1 = weight_1;
        }
        else
        {
            u_2[i32(0)] = (u_2.x - share_1) / (1.0f - share_1);
            chosen_1 = chosen_0;
        }
        chosen_0 = chosen_1;
        total_0 = total_1;
        i_0 = _S96;
    }
    picked_0.radiance_0 = picked_0.radiance_0 * vec3<f32>((total_0 / chosen_0));
    return picked_0;
}

struct CubePlace_0
{
     face_1 : u32,
     uv_3 : vec2<f32>,
};

fn cube_place_0( dir_4 : vec3<f32>) -> CubePlace_0
{
    var along_1 : vec3<f32> = abs(dir_4);
    var o_9 : CubePlace_0;
    var _S101 : f32 = along_1.x;
    var _S102 : f32 = along_1.y;
    var _S103 : bool;
    if((_S101 >= _S102))
    {
        _S103 = (_S101 >= (along_1.z));
    }
    else
    {
        _S103 = false;
    }
    var _S104 : u32;
    var _S105 : f32;
    var at_1 : vec2<f32>;
    if(_S103)
    {
        var _S106 : bool = ((dir_4.x) > 0.0f);
        if(_S106)
        {
            _S104 = u32(0);
        }
        else
        {
            _S104 = u32(1);
        }
        o_9.face_1 = _S104;
        if(_S106)
        {
            _S105 = - dir_4.z;
        }
        else
        {
            _S105 = dir_4.z;
        }
        at_1 = vec2<f32>(_S105, - dir_4.y) / vec2<f32>(_S101);
    }
    else
    {
        var _S107 : f32 = along_1.z;
        if((_S102 >= _S107))
        {
            var _S108 : bool = ((dir_4.y) > 0.0f);
            if(_S108)
            {
                _S104 = u32(2);
            }
            else
            {
                _S104 = u32(3);
            }
            o_9.face_1 = _S104;
            var _S109 : f32 = dir_4.x;
            if(_S108)
            {
                _S105 = dir_4.z;
            }
            else
            {
                _S105 = - dir_4.z;
            }
            at_1 = vec2<f32>(_S109, _S105) / vec2<f32>(_S102);
        }
        else
        {
            var _S110 : bool = ((dir_4.z) > 0.0f);
            if(_S110)
            {
                _S104 = u32(4);
            }
            else
            {
                _S104 = u32(5);
            }
            o_9.face_1 = _S104;
            if(_S110)
            {
                _S105 = dir_4.x;
            }
            else
            {
                _S105 = - dir_4.x;
            }
            at_1 = vec2<f32>(_S105, - dir_4.y) / vec2<f32>(_S107);
        }
    }
    var _S111 : vec2<f32> = vec2<f32>(0.5f);
    o_9.uv_3 = _S111 * at_1 + _S111;
    return o_9;
}

fn sky_table_pdf_0( dir_5 : vec3<f32>) -> f32
{
    var _S112 : u32 = u32(traceFrame_0.sky_turn_0.z);
    if(_S112 == u32(0))
    {
        return 0.0f;
    }
    var place_0 : CubePlace_0 = cube_place_0(turn_about_up_0(dir_5, traceFrame_0.sky_turn_0.x));
    var _S113 : vec2<u32> = min(vec2<u32>(place_0.uv_3 * vec2<f32>(f32(_S112))), vec2<u32>((_S112 - u32(1))));
    var _S114 : u32 = (place_0.face_1 * _S112 + _S113.y) * _S112 + _S113.x;
    var _S115 : u32 = u32(traceFrame_0.sky_turn_0.z);
    var _S116 : u32 = _S114 % _S115;
    var _S117 : i32 = i32(_S116);
    var _S118 : u32 = _S114 / _S115;
    var _S119 : vec3<i32> = vec3<i32>(_S117, i32(_S118), i32(0));
    return sky_cell_density_0((textureLoad((tracerSkyTable_0), ((_S119)).xy, ((_S119)).z)).z, place_0.uv_3);
}

fn unit_disk_point_0( u_3 : vec2<f32>) -> vec2<f32>
{
    var angle_0 : f32 = 6.2831854820251465f * u_3.y;
    return vec2<f32>(sqrt(u_3.x)) * vec2<f32>(cos(angle_0), sin(angle_0));
}

fn orthonormal_basis_0( n_16 : vec3<f32>,  t_1 : ptr<function, vec3<f32>>,  b_3 : ptr<function, vec3<f32>>)
{
    var _S120 : f32 = n_16.z;
    var s_5 : f32;
    if((_S120 >= 0.0f))
    {
        s_5 = 1.0f;
    }
    else
    {
        s_5 = -1.0f;
    }
    var a_4 : f32 = -1.0f / (s_5 + _S120);
    var _S121 : f32 = n_16.x;
    var _S122 : f32 = n_16.y;
    var c_3 : f32 = _S121 * _S122 * a_4;
    (*t_1) = vec3<f32>(1.0f + s_5 * _S121 * _S121 * a_4, s_5 * c_3, - s_5 * _S121);
    (*b_3) = vec3<f32>(c_3, s_5 + _S122 * _S122 * a_4, - _S122);
    return;
}

fn sun_disk_direction_0( l_15 : vec3<f32>,  tan_radius_0 : f32,  at_2 : vec2<f32>) -> vec3<f32>
{
    var t_2 : vec3<f32>;
    var b_4 : vec3<f32>;
    orthonormal_basis_0(l_15, &(t_2), &(b_4));
    return normalize(l_15 + (t_2 * vec3<f32>(at_2.x) + b_4 * vec3<f32>(at_2.y)) * vec3<f32>(tan_radius_0));
}

fn drawn_sun_direction_0( rng_5 : ptr<function, PathRng_0>) -> vec3<f32>
{
    var _S123 : vec3<f32> = traceFrame_0.light_dir_0.xyz;
    var _S124 : f32 = traceFrame_0.sky_turn_0.y;
    var l_16 : vec3<f32>;
    if((_S124 > 0.0f))
    {
        var _S125 : vec2<f32> = rng_next_pair_0(&((*rng_5)));
        l_16 = sun_disk_direction_0(_S123, _S124, unit_disk_point_0(_S125));
    }
    else
    {
        l_16 = _S123;
    }
    return l_16;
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

fn cloud_sun_transmittance_0( cloud_5 : Clouds_0,  toLight_4 : vec3<f32>,  position_7 : vec3<f32>) -> f32
{
    var oT_2 : vec2<f32>;
    var _S126 : bool = box_intersect_0(position_7, toLight_4, cloud_5, &(oT_2));
    if(!_S126)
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
    return exp(- cloud_sunward_depth_0(cloud_5, toLight_4, position_7) * ahead_1);
}

fn sun_sample_0( s_6 : TracedSurface_0,  v_17 : vec3<f32>,  energy_16 : vec2<f32>,  l_17 : vec3<f32>,  radiance_7 : vec3<f32>) -> LightSample_0
{
    var o_10 : LightSample_0;
    o_10.radiance_0 = vec3<f32>(0.0f);
    o_10.l_0 = vec3<f32>(0.0f, 1.0f, 0.0f);
    o_10.distance_0 = 0.0f;
    o_10.blends_0 = u32(0);
    var o_11 : LightSample_0 = o_10;
    o_11.l_0 = l_17;
    o_11.distance_0 = 10000.0f;
    if(!layers_face_0(s_6.layers_0, s_6.normal_0, l_17))
    {
        return o_11;
    }
    o_11.radiance_0 = layered_direct_0(s_6.normal_0, v_17, l_17, s_6.albedo_0, s_6.metallic_0, s_6.roughness_0, hit_reflectance_0(s_6), radiance_7, energy_16, s_6.layers_0);
    return o_11;
}

fn sun_light_sample_0( s_7 : TracedSurface_0,  v_18 : vec3<f32>,  energy_17 : vec2<f32>,  l_18 : vec3<f32>) -> LightSample_0
{
    var _S127 : f32;
    var _S128 : vec3<f32> = TracerScene_sun_radiance_0();
    loop
    {
        if(((traceFrame_0.cloud_shadow_gate_0.x) < 0.5f))
        {
            _S127 = 1.0f;
            break;
        }
        var _S129 : CloudParams_std140_0 = traceFrame_0.cloud_params_0;
        var _S130 : Clouds_0 = cloud_unpack_0(&(_S129));
        _S127 = cloud_sun_transmittance_0(_S130, traceFrame_0.light_dir_0.xyz, s_7.position_0);
        break;
    }
    return sun_sample_0(s_7, v_18, energy_17, l_18, _S128 * vec3<f32>(_S127));
}

struct TraceRay_0
{
     origin_0 : vec3<f32>,
     tmin_0 : f32,
     direction_8 : vec3<f32>,
     tmax_0 : f32,
     blends_1 : u32,
};

fn ray_start_0( s_8 : TracedSurface_0,  l_19 : vec3<f32>) -> vec3<f32>
{
    var side_1 : f32;
    if(goes_through_0(s_8.layers_0, s_8.normal_0, l_19))
    {
        side_1 = -1.0f;
    }
    else
    {
        side_1 = 1.0f;
    }
    return s_8.position_0 + s_8.face_normal_0 * vec3<f32>((9.9999997473787516e-05f * side_1));
}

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
    var _S131 : u32;
    if((tracerInfo_0.instance_count_0) == u32(0))
    {
        _S131 = u32(4294967295);
    }
    else
    {
        _S131 = tracerInfo_0.tlas_root_0;
    }
    return _S131;
}

fn nudge_0( c_4 : f32) -> f32
{
    var _S132 : f32;
    if(((abs(c_4)) > 1.00000000317107685e-30f))
    {
        _S132 = c_4;
    }
    else
    {
        if((c_4 < 0.0f))
        {
            _S132 = -1.00000000317107685e-30f;
        }
        else
        {
            _S132 = 1.00000000317107685e-30f;
        }
    }
    return _S132;
}

fn safe_inverse_0( d_5 : vec3<f32>) -> vec3<f32>
{
    return vec3<f32>(1.0f / nudge_0(d_5.x), 1.0f / nudge_0(d_5.y), 1.0f / nudge_0(d_5.z));
}

struct BvhNode_0
{
     lo_1 : vec3<f32>,
     first_1 : u32,
     hi_1 : vec3<f32>,
     count_0 : u32,
};

fn load_node_0( index_4 : u32) -> BvhNode_0
{
    var a_5 : vec4<f32> = tracerRecords_0[index_4];
    var b_5 : vec4<f32> = tracerNodeMax_0[index_4];
    var node_0 : BvhNode_0;
    node_0.lo_1 = a_5.xyz;
    node_0.first_1 = (bitcast<u32>((a_5.w)));
    node_0.hi_1 = b_5.xyz;
    node_0.count_0 = (bitcast<u32>((b_5.w)));
    return node_0;
}

fn TracerBvh_node_0( index_5 : u32,  in_mesh_0 : bool) -> BvhNode_0
{
    return load_node_0(index_5);
}

fn box_entry_0( node_1 : BvhNode_0,  origin_1 : vec3<f32>,  inv_0 : vec3<f32>,  tmin_1 : f32,  tmax_2 : f32) -> f32
{
    var t0_0 : vec3<f32> = (node_1.lo_1 - origin_1) * inv_0;
    var t1_1 : vec3<f32> = (node_1.hi_1 - origin_1) * inv_0;
    var _S133 : vec3<f32> = min(t0_0, t1_1);
    var _S134 : vec3<f32> = max(t0_0, t1_1);
    var _S135 : f32 = max(max(_S133.x, _S133.y), max(_S133.z, tmin_1));
    var _S136 : f32;
    if((_S135 <= (min(min(_S134.x, _S134.y), min(_S134.z, tmax_2)) * 1.0000003576278687f)))
    {
        _S136 = _S135;
    }
    else
    {
        _S136 = 3.00000000549775576e+38f;
    }
    return _S136;
}

struct BvhEntry_0
{
     origin_2 : vec3<f32>,
     direction_9 : vec3<f32>,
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

fn load_instance_0( index_6 : u32) -> TraceInstance_0
{
    var base_1 : u32 = tracerInfo_0.instance_base_0 + index_6 * u32(7);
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
    var h_8 : vec4<f32> = vec4<f32>(p_0, 1.0f);
    return vec3<f32>(dot(rows_0[i32(0)], h_8), dot(rows_0[i32(1)], h_8), dot(rows_0[i32(2)], h_8));
}

fn transform_vector_0( rows_1 : array<vec4<f32>, i32(3)>,  v_19 : vec3<f32>) -> vec3<f32>
{
    return vec3<f32>(dot(rows_1[i32(0)].xyz, v_19), dot(rows_1[i32(1)].xyz, v_19), dot(rows_1[i32(2)].xyz, v_19));
}

fn TracerBvh_enter_0( instance_1 : u32,  ray_1 : TraceRay_0) -> BvhEntry_0
{
    var inst_1 : TraceInstance_0 = load_instance_0(instance_1);
    var entry_0 : BvhEntry_0;
    entry_0.origin_2 = transform_point_0(inst_1.world_to_object_0, ray_1.origin_0);
    entry_0.direction_9 = transform_vector_0(inst_1.world_to_object_0, ray_1.direction_8);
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
    var c_5 : BvhCorners_0;
    c_5.p0_0 = trace_position_0(tri_0.x);
    c_5.p1_0 = trace_position_0(tri_0.y);
    c_5.p2_0 = trace_position_0(tri_0.z);
    c_5.masked_0 = (((tri_0.w) & (u32(2147483648)))) != u32(0);
    return c_5;
}

fn intersect_triangle_0( o_12 : vec3<f32>,  d_6 : vec3<f32>,  p0_1 : vec3<f32>,  p1_1 : vec3<f32>,  p2_1 : vec3<f32>) -> vec3<f32>
{
    var e1_0 : vec3<f32> = p1_1 - p0_1;
    var e2_0 : vec3<f32> = p2_1 - p0_1;
    var p_1 : vec3<f32> = cross(d_6, e2_0);
    var det_0 : f32 = dot(e1_0, p_1);
    const miss_0 : vec3<f32> = vec3<f32>(-1.0f, 0.0f, 0.0f);
    if(det_0 == 0.0f)
    {
        return miss_0;
    }
    var inv_1 : f32 = 1.0f / det_0;
    var s_9 : vec3<f32> = o_12 - p0_1;
    var u_4 : f32 = dot(s_9, p_1) * inv_1;
    var _S137 : bool;
    if((u_4 < 0.0f))
    {
        _S137 = true;
    }
    else
    {
        _S137 = (u_4 > 1.0f);
    }
    if(_S137)
    {
        return miss_0;
    }
    var q_0 : vec3<f32> = cross(s_9, e1_0);
    var v_20 : f32 = dot(d_6, q_0) * inv_1;
    if((v_20 < 0.0f))
    {
        _S137 = true;
    }
    else
    {
        _S137 = ((u_4 + v_20) > 1.0f);
    }
    if(_S137)
    {
        return miss_0;
    }
    return vec3<f32>(dot(e2_0, q_0) * inv_1, u_4, v_20);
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

struct BvhCandidate_0
{
     instance_3 : u32,
     triangle_3 : u32,
     barycentrics_1 : vec2<f32>,
     front_0 : bool,
};

fn BvhCandidate_x24init_0( instance_4 : u32,  triangle_4 : u32,  barycentrics_2 : vec2<f32>,  front_1 : bool) -> BvhCandidate_0
{
    var _S138 : BvhCandidate_0;
    _S138.instance_3 = instance_4;
    _S138.triangle_3 = triangle_4;
    _S138.barycentrics_1 = barycentrics_2;
    _S138.front_0 = front_1;
    return _S138;
}

struct TraceMaterial_0
{
     base_color_0 : vec4<f32>,
     emissive_1 : vec3<f32>,
     alpha_cutoff_0 : f32,
     metallic_14 : f32,
     roughness_20 : f32,
     occlusion_strength_0 : f32,
     normal_scale_0 : f32,
     flags_2 : u32,
     layers_22 : vec3<u32>,
     dielectric_2 : vec4<f32>,
     lobes_0 : vec4<f32>,
     sheen_1 : vec4<f32>,
     glass_0 : vec4<f32>,
     absorption_1 : vec4<f32>,
     film_1 : vec4<f32>,
};

fn load_material_0( index_7 : u32) -> TraceMaterial_0
{
    var base_2 : u32 = tracerInfo_0.material_base_0 + index_7 * u32(20);
    var emissive_2 : vec4<f32> = tracerRecords_0[base_2 + u32(1)];
    var factors_0 : vec4<f32> = tracerRecords_0[base_2 + u32(2)];
    var words_0 : vec4<u32> = (bitcast<vec4<u32>>((tracerRecords_0[base_2 + u32(3)])));
    var m_1 : TraceMaterial_0;
    m_1.base_color_0 = tracerRecords_0[base_2];
    m_1.emissive_1 = emissive_2.xyz;
    m_1.alpha_cutoff_0 = emissive_2.w;
    m_1.metallic_14 = factors_0.x;
    m_1.roughness_20 = factors_0.y;
    m_1.occlusion_strength_0 = factors_0.z;
    m_1.normal_scale_0 = factors_0.w;
    m_1.flags_2 = words_0.x;
    m_1.layers_22 = words_0.yzw;
    var _S139 : u32 = base_2 + u32(20);
    m_1.dielectric_2 = tracerRecords_0[_S139 - u32(6)];
    m_1.lobes_0 = tracerRecords_0[_S139 - u32(5)];
    m_1.sheen_1 = tracerRecords_0[_S139 - u32(4)];
    m_1.glass_0 = tracerRecords_0[_S139 - u32(3)];
    m_1.absorption_1 = tracerRecords_0[_S139 - u32(2)];
    m_1.film_1 = tracerRecords_0[_S139 - u32(1)];
    return m_1;
}

fn blend_faces_away_0( at_3 : BvhCandidate_0,  material_flags_0 : u32) -> bool
{
    var _S140 : bool;
    if(((material_flags_0 & (u32(4)))) == u32(0))
    {
        _S140 = !at_3.front_0;
    }
    else
    {
        _S140 = false;
    }
    if(_S140)
    {
        _S140 = (((load_instance_0(at_3.instance_3).flags_1) & (u32(2)))) == u32(0);
    }
    else
    {
        _S140 = false;
    }
    return _S140;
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
    var _S141 : f32 = e_1.x;
    var _S142 : f32 = e_1.y;
    var _S143 : f32 = 1.0f - abs(_S141) - abs(_S142);
    var v_21 : vec3<f32> = vec3<f32>(_S141, _S142, _S143);
    var _S144 : f32 = max(- _S143, 0.0f);
    var _S145 : f32;
    if((_S141 >= 0.0f))
    {
        _S145 = - _S144;
    }
    else
    {
        _S145 = _S144;
    }
    v_21[i32(0)] = v_21[i32(0)] + _S145;
    if(((v_21.y) >= 0.0f))
    {
        _S145 = - _S144;
    }
    else
    {
        _S145 = _S144;
    }
    v_21[i32(1)] = v_21[i32(1)] + _S145;
    return normalize(v_21);
}

fn unpack_unorm2_0( bits_2 : u32) -> vec2<f32>
{
    return vec2<f32>(f32((bits_2 & (u32(65535)))), f32((bits_2 >> (u32(16))))) / vec2<f32>(65535.0f);
}

fn load_vertex_0( index_8 : u32) -> TraceVertex_0
{
    var a_6 : vec4<u32> = tracerVertices_0[index_8];
    var b_6 : vec4<u32> = tracerVertexExtras_0[index_8];
    var v_22 : TraceVertex_0;
    v_22.normal_1 = oct_decode_0(unpack_snorm2_0(a_6.x));
    var _S146 : u32 = a_6.y;
    var handedness_0 : f32;
    if(((_S146 & (u32(65536)))) != u32(0))
    {
        handedness_0 = -1.0f;
    }
    else
    {
        handedness_0 = 1.0f;
    }
    v_22.tangent_0 = vec4<f32>(oct_decode_0(unpack_snorm2_0((_S146 & (u32(4294901759))))), handedness_0);
    v_22.uv0_0 = (bitcast<vec2<f32>>((a_6.zw)));
    v_22.uv1_0 = (bitcast<vec2<f32>>((b_6.xy)));
    v_22.color_0 = vec4<f32>(unpack_unorm2_0(b_6.z), unpack_unorm2_0(b_6.w));
    return v_22;
}

fn material_layer_0( m_2 : TraceMaterial_0,  slot_0 : u32) -> u32
{
    var word_1 : u32;
    if((slot_0 < u32(2)))
    {
        word_1 = m_2.layers_22.x;
    }
    else
    {
        if((slot_0 < u32(4)))
        {
            word_1 = m_2.layers_22.y;
        }
        else
        {
            word_1 = m_2.layers_22.z;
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
    var _S147 : vec4<f32>;
    if(slot_1 == u32(2))
    {
        _S147 = vec4<f32>(0.5f, 0.5f, 1.0f, 1.0f);
    }
    else
    {
        _S147 = vec4<f32>(1.0f, 1.0f, 1.0f, 1.0f);
    }
    return _S147;
}

fn transform_uv_0( uv_4 : vec2<f32>,  row0_0 : vec3<f32>,  row1_0 : vec3<f32>) -> vec2<f32>
{
    var _S148 : vec3<f32> = vec3<f32>(uv_4, 1.0f);
    return vec2<f32>(dot(_S148, row0_0), dot(_S148, row1_0));
}

fn material_slot_uv_0( material_0 : u32,  m_3 : TraceMaterial_0,  slot_2 : u32,  uvs_0 : vec4<f32>) -> vec2<f32>
{
    var uv_5 : vec2<f32>;
    if((((((m_3.flags_2) >> ((u32(4) + slot_2)))) & (u32(1)))) != u32(0))
    {
        uv_5 = uvs_0.zw;
    }
    else
    {
        uv_5 = uvs_0.xy;
    }
    var base_3 : u32 = tracerInfo_0.material_base_0 + material_0 * u32(20) + u32(4) + u32(2) * slot_2;
    return transform_uv_0(uv_5, tracerRecords_0[base_3].xyz, tracerRecords_0[base_3 + u32(1)].xyz);
}

fn slot_is_srgb_0( slot_3 : u32) -> bool
{
    var _S149 : bool;
    if(slot_3 == u32(0))
    {
        _S149 = true;
    }
    else
    {
        _S149 = slot_3 == u32(3);
    }
    return _S149;
}

fn slot_layer_size_0( slot_4 : u32) -> f32
{
    var _S150 : u32;
    if(slot_is_srgb_0(slot_4))
    {
        _S150 = tracerInfo_0.srgb_layer_size_0;
    }
    else
    {
        _S150 = tracerInfo_0.linear_layer_size_0;
    }
    return f32(_S150);
}

fn wrap_coordinate_0( c_6 : f32,  mode_0 : u32,  half_texel_0 : f32) -> f32
{
    var _S151 : bool = mode_0 == u32(1);
    var _S152 : f32;
    if(_S151)
    {
        _S152 = 1.0f - abs(fract(c_6 * 0.5f) * 2.0f - 1.0f);
    }
    else
    {
        _S152 = c_6;
    }
    var _S153 : bool;
    if(_S151)
    {
        _S153 = true;
    }
    else
    {
        _S153 = mode_0 == u32(2);
    }
    if(_S153)
    {
        _S152 = clamp(_S152, half_texel_0, 1.0f - half_texel_0);
    }
    return _S152;
}

fn read_slot_layer_0( m_4 : TraceMaterial_0,  slot_5 : u32,  uv_6 : vec2<f32>,  level_0 : f32) -> vec4<f32>
{
    var half_texel_1 : f32 = 0.5f * min(exp2(ceil(level_0)) / slot_layer_size_0(slot_5), 1.0f);
    var wrap_0 : u32 = ((m_4.flags_2) >> ((u32(9) + u32(4) * slot_5)));
    var at_4 : vec3<f32> = vec3<f32>(wrap_coordinate_0(uv_6.x, (wrap_0 & (u32(3))), half_texel_1), wrap_coordinate_0(uv_6.y, (((wrap_0 >> (u32(2)))) & (u32(3))), half_texel_1), f32(material_layer_0(m_4, slot_5)));
    var nearest_0 : bool = (((((m_4.layers_22.z) >> ((u32(16) + slot_5)))) & (u32(1)))) != u32(0);
    var _S154 : vec4<f32>;
    if(slot_is_srgb_0(slot_5))
    {
        if(nearest_0)
        {
            _S154 = (textureSampleLevel((tracerSrgbLayers_0), (tracerNearestSampler_0), ((at_4)).xy, i32(((at_4)).z), (level_0)));
        }
        else
        {
            _S154 = (textureSampleLevel((tracerSrgbLayers_0), (tracerLinearSampler_0), ((at_4)).xy, i32(((at_4)).z), (level_0)));
        }
        return _S154;
    }
    if(nearest_0)
    {
        _S154 = (textureSampleLevel((tracerLinearLayers_0), (tracerNearestSampler_0), ((at_4)).xy, i32(((at_4)).z), (level_0)));
    }
    else
    {
        _S154 = (textureSampleLevel((tracerLinearLayers_0), (tracerLinearSampler_0), ((at_4)).xy, i32(((at_4)).z), (level_0)));
    }
    return _S154;
}

fn sample_material_finest_0( material_1 : u32,  m_5 : TraceMaterial_0,  slot_6 : u32,  uvs_1 : vec4<f32>) -> vec4<f32>
{
    if((material_layer_0(m_5, slot_6)) == u32(65535))
    {
        return slot_fallback_0(slot_6);
    }
    return read_slot_layer_0(m_5, slot_6, material_slot_uv_0(material_1, m_5, slot_6, uvs_1), 0.0f);
}

fn passes_blend_0( choice_0 : u32,  mesh_1 : u32,  primitive_1 : u32,  alpha_7 : f32) -> bool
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
    return (fixed_chance_0 >= alpha_7);
}

fn alpha_masked_out_0( alpha_mode_0 : i32,  alpha_8 : f32,  cutoff_0 : f32) -> bool
{
    var _S155 : bool;
    if(alpha_mode_0 == i32(1))
    {
        _S155 = (alpha_8 < cutoff_0);
    }
    else
    {
        _S155 = false;
    }
    return _S155;
}

fn alpha_lets_through_0( at_5 : BvhCandidate_0,  blends_2 : u32) -> bool
{
    var tri_1 : vec4<u32> = tracerTriangles_0[at_5.triangle_3];
    var material_2 : u32 = ((tri_1.w) & (u32(16777215)));
    var m_6 : TraceMaterial_0 = load_material_0(material_2);
    var mode_1 : i32 = i32(((m_6.flags_2) & (u32(3))));
    var blended_0 : bool;
    if(mode_1 == i32(2))
    {
        blended_0 = blends_2 != u32(0);
    }
    else
    {
        blended_0 = false;
    }
    var _S156 : bool;
    if(mode_1 != i32(1))
    {
        _S156 = !blended_0;
    }
    else
    {
        _S156 = false;
    }
    if(_S156)
    {
        return false;
    }
    if(blended_0)
    {
        _S156 = blend_faces_away_0(at_5, m_6.flags_2);
    }
    else
    {
        _S156 = false;
    }
    if(_S156)
    {
        return true;
    }
    var _S157 : f32 = at_5.barycentrics_1.x;
    var _S158 : f32 = at_5.barycentrics_1.y;
    var _S159 : f32 = 1.0f - _S157 - _S158;
    var a_7 : TraceVertex_0 = load_vertex_0(tri_1.x);
    var b_7 : TraceVertex_0 = load_vertex_0(tri_1.y);
    var c_7 : TraceVertex_0 = load_vertex_0(tri_1.z);
    var alpha_9 : f32 = m_6.base_color_0.w * (a_7.color_0.w * _S159 + b_7.color_0.w * _S157 + c_7.color_0.w * _S158) * sample_material_finest_0(material_2, m_6, u32(0), vec4<f32>(a_7.uv0_0, a_7.uv1_0) * vec4<f32>(_S159) + vec4<f32>(b_7.uv0_0, b_7.uv1_0) * vec4<f32>(_S157) + vec4<f32>(c_7.uv0_0, c_7.uv1_0) * vec4<f32>(_S158)).w;
    if(blended_0)
    {
        blended_0 = passes_blend_0(blends_2, at_5.instance_3, at_5.triangle_3, alpha_9);
    }
    else
    {
        blended_0 = alpha_masked_out_0(mode_1, alpha_9, m_6.alpha_cutoff_0);
    }
    return blended_0;
}

fn TracerBvh_lets_through_0( candidate_0 : BvhCandidate_0,  ray_2 : TraceRay_0) -> bool
{
    return alpha_lets_through_0(candidate_0, ray_2.blends_1);
}

fn walk_bvh_0( ray_3 : TraceRay_0,  any_hit_0 : bool) -> TraceHit_0
{
    var blas_floor_0 : u32;
    var origin_3 : vec3<f32>;
    var inv_2 : vec3<f32>;
    var direction_10 : vec3<f32>;
    var best_1 : TraceHit_0 = trace_miss_0(ray_3.tmax_0);
    var _S160 : u32 = TracerBvh_top_root_0();
    if(_S160 == u32(4294967295))
    {
        return best_1;
    }
    var inv_3 : vec3<f32> = safe_inverse_0(ray_3.direction_8);
    var stack_0 : array<u32, i32(96)>;
    var _S161 : BvhNode_0 = TracerBvh_node_0(_S160, false);
    var live_0 : bool = ((box_entry_0(_S161, ray_3.origin_0, inv_3, ray_3.tmin_0, best_1.t_3)) < 3.00000000549775576e+38f);
    var node_2 : BvhNode_0 = _S161;
    var blas_floor_1 : u32 = u32(4294967295);
    var origin_4 : vec3<f32> = ray_3.origin_0;
    var inv_4 : vec3<f32> = inv_3;
    var direction_11 : vec3<f32> = ray_3.direction_8;
    var instance_5 : u32 = u32(0);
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
        var _S162 : BvhNode_0 = node_2;
        var _S163 : bool;
        var node_3 : BvhNode_0;
        var blas_floor_2 : u32;
        var blas_floor_3 : u32;
        var origin_5 : vec3<f32>;
        var inv_5 : vec3<f32>;
        var direction_12 : vec3<f32>;
        if((node_2.count_0) == u32(0))
        {
            var _S164 : BvhNode_0 = node_2;
            var _S165 : bool = blas_floor_1 != u32(4294967295);
            var _S166 : BvhNode_0 = TracerBvh_node_0(node_2.first_1, _S165);
            var _S167 : u32 = node_2.first_1 + u32(1);
            var _S168 : BvhNode_0 = TracerBvh_node_0(_S167, _S165);
            var ta_0 : f32 = box_entry_0(_S166, origin_4, inv_4, ray_3.tmin_0, best_1.t_3);
            var tb_0 : f32 = box_entry_0(_S168, origin_4, inv_4, ray_3.tmin_0, best_1.t_3);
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
                    _S163 = (sp_0 < u32(96));
                }
                else
                {
                    _S163 = false;
                }
                if(_S163)
                {
                    var _S169 : u32 = sp_0;
                    if(flip_0)
                    {
                        blas_floor_2 = _S164.first_1;
                    }
                    else
                    {
                        blas_floor_2 = _S167;
                    }
                    stack_0[_S169] = blas_floor_2;
                    sp_0 = sp_0 + u32(1);
                }
                if(flip_0)
                {
                    node_2 = _S168;
                }
                else
                {
                    node_2 = _S166;
                }
                continue;
            }
            blas_floor_2 = blas_floor_1;
            origin_5 = origin_4;
            inv_5 = inv_4;
            node_3 = node_2;
            direction_12 = direction_11;
        }
        else
        {
            if(blas_floor_1 == u32(4294967295))
            {
                var _S170 : BvhNode_0 = node_2;
                var _S171 : BvhEntry_0 = TracerBvh_enter_0(node_2.first_1, ray_3);
                var inv_6 : vec3<f32> = safe_inverse_0(_S171.direction_9);
                var _S172 : BvhNode_0 = TracerBvh_node_0(_S171.root_0, true);
                if(((box_entry_0(_S172, _S171.origin_2, inv_6, ray_3.tmin_0, best_1.t_3)) < 3.00000000549775576e+38f))
                {
                    node_2 = _S172;
                    blas_floor_1 = sp_0;
                    origin_4 = _S171.origin_2;
                    inv_4 = inv_6;
                    direction_11 = _S171.direction_9;
                    instance_5 = _S170.first_1;
                    continue;
                }
                blas_floor_2 = sp_0;
                origin_5 = _S171.origin_2;
                inv_5 = inv_6;
                node_3 = _S172;
                direction_12 = _S171.direction_9;
                blas_floor_3 = _S170.first_1;
            }
            else
            {
                blas_floor_2 = u32(0);
                loop
                {
                    if((blas_floor_2 < (_S162.count_0)))
                    {
                    }
                    else
                    {
                        break;
                    }
                    var triangle_5 : u32 = node_2.first_1 + blas_floor_2;
                    var _S173 : BvhCorners_0 = TracerBvh_corners_0(triangle_5);
                    var hit_1 : vec3<f32> = intersect_triangle_0(origin_4, direction_11, _S173.p0_0, _S173.p1_0, _S173.p2_0);
                    var _S174 : f32 = hit_1.x;
                    if((_S174 < (ray_3.tmin_0)))
                    {
                        _S163 = true;
                    }
                    else
                    {
                        _S163 = !trace_closer_0(_S174, instance_5, triangle_5, best_1);
                    }
                    if(_S163)
                    {
                        blas_floor_2 = blas_floor_2 + u32(1);
                        continue;
                    }
                    if(_S173.masked_0)
                    {
                        if(TracerBvh_lets_through_0(BvhCandidate_x24init_0(instance_5, triangle_5, hit_1.yz, ((dot(cross(_S173.p1_0 - _S173.p0_0, _S173.p2_0 - _S173.p0_0), direction_11)) < 0.0f)), ray_3))
                        {
                            blas_floor_2 = blas_floor_2 + u32(1);
                            continue;
                        }
                    }
                    best_1.t_3 = _S174;
                    best_1.instance_0 = instance_5;
                    best_1.triangle_0 = triangle_5;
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
                direction_12 = direction_11;
                blas_floor_3 = instance_5;
            }
            instance_5 = blas_floor_3;
        }
        blas_floor_3 = blas_floor_2;
        var origin_6 : vec3<f32> = origin_5;
        var inv_7 : vec3<f32> = inv_5;
        var node_4 : BvhNode_0 = node_3;
        var direction_13 : vec3<f32> = direction_12;
        var sp_1 : u32 = sp_0;
        loop
        {
            if(sp_1 == blas_floor_3)
            {
                blas_floor_0 = u32(4294967295);
                origin_3 = ray_3.origin_0;
                inv_2 = inv_3;
                direction_10 = ray_3.direction_8;
            }
            else
            {
                blas_floor_0 = blas_floor_3;
                origin_3 = origin_6;
                inv_2 = inv_7;
                direction_10 = direction_13;
            }
            if(sp_1 == u32(0))
            {
                live_0 = false;
                node_2 = node_4;
                sp_0 = sp_1;
                break;
            }
            var sp_2 : u32 = sp_1 - u32(1);
            var _S175 : BvhNode_0 = TracerBvh_node_0(stack_0[sp_2], blas_floor_0 != u32(4294967295));
            if(((box_entry_0(_S175, origin_3, inv_2, ray_3.tmin_0, best_1.t_3)) < 3.00000000549775576e+38f))
            {
                live_0 = true;
                node_2 = _S175;
                sp_0 = sp_2;
                break;
            }
            blas_floor_3 = blas_floor_0;
            origin_6 = origin_3;
            inv_7 = inv_2;
            node_4 = _S175;
            direction_13 = direction_10;
            sp_1 = sp_2;
        }
        blas_floor_1 = blas_floor_0;
        origin_4 = origin_3;
        inv_4 = inv_2;
        direction_11 = direction_10;
    }
    return best_1;
}

fn trace_any_0( ray_4 : TraceRay_0) -> bool
{
    return (walk_bvh_0(ray_4, true).instance_0) != u32(4294967295);
}

fn shadowed_0( s_10 : TracedSurface_0,  light_4 : LightSample_0) -> vec3<f32>
{
    var _S176 : bool;
    if((any((((light_4.radiance_0) > vec3<f32>(0.0f))))))
    {
        var ray_5 : TraceRay_0;
        ray_5.origin_0 = ray_start_0(s_10, light_4.l_0);
        ray_5.tmin_0 = 0.0010000000474974513f;
        ray_5.direction_8 = light_4.l_0;
        ray_5.tmax_0 = min(light_4.distance_0, 10000.0f);
        ray_5.blends_1 = light_4.blends_0;
        _S176 = !trace_any_0(ray_5);
    }
    else
    {
        _S176 = false;
    }
    var _S177 : vec3<f32>;
    if(_S176)
    {
        _S177 = light_4.radiance_0;
    }
    else
    {
        _S177 = vec3<f32>(0.0f);
    }
    return _S177;
}

fn next_event_0( s_11 : TracedSurface_0,  takes_light_0 : bool,  bounces_0 : bool,  v_23 : vec3<f32>,  energy_18 : vec2<f32>,  throughput_0 : vec3<f32>,  fog_1 : PathFog_0,  rng_6 : ptr<function, PathRng_0>) -> vec3<f32>
{
    if(((traceFrame_0.furnace_0.w) > 0.5f))
    {
        return vec3<f32>(0.0f);
    }
    var o_13 : LightSample_0;
    var _S178 : vec3<f32> = vec3<f32>(0.0f);
    o_13.radiance_0 = _S178;
    o_13.l_0 = vec3<f32>(0.0f, 1.0f, 0.0f);
    o_13.distance_0 = 0.0f;
    o_13.blends_0 = u32(0);
    var lights_1 : array<LightSample_0, i32(4)>;
    lights_1[i32(0)] = o_13;
    lights_1[i32(1)] = o_13;
    lights_1[i32(2)] = o_13;
    lights_1[i32(3)] = fog_1.sun_1;
    if(takes_light_0)
    {
        var _S179 : vec3<f32> = drawn_sun_direction_0(&((*rng_6)));
        lights_1[i32(0)] = sun_light_sample_0(s_11, v_23, energy_18, _S179);
        var _S180 : LightSample_0 = picked_punctual_sample_0(s_11, v_23, energy_18, &((*rng_6)));
        lights_1[i32(1)] = _S180;
        if(bounces_0)
        {
            var _S181 : LightSample_0 = sky_light_sample_0(s_11, v_23, energy_18, &((*rng_6)));
            lights_1[i32(2)] = _S181;
        }
        lights_1[i32(0)].radiance_0 = lights_1[i32(0)].radiance_0 * throughput_0;
        lights_1[i32(1)].radiance_0 = lights_1[i32(1)].radiance_0 * throughput_0;
        lights_1[i32(2)].radiance_0 = lights_1[i32(2)].radiance_0 * throughput_0;
    }
    var i_1 : u32 = u32(0);
    var lit_0 : vec3<f32> = _S178;
    loop
    {
        if((i_1 < u32(4)))
        {
        }
        else
        {
            break;
        }
        var from_0 : TracedSurface_0;
        if(i_1 == u32(3))
        {
            from_0 = fog_1.point_0;
        }
        else
        {
            from_0 = s_11;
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

fn over_horizon_0( dir_6 : vec3<f32>) -> f32
{
    return atan2(dir_6.y, length(dir_6.xz)) + 0.012538833543658257f;
}

fn sky_view_place_0( dir_7 : vec3<f32>,  sun_2 : vec3<f32>) -> vec2<f32>
{
    var _S182 : vec2<f32> = dir_7.xz;
    var _S183 : vec2<f32> = sun_2.xz;
    var column_0 : f32 = min(0.5f * length(_S182 / vec2<f32>(max(length(_S182), 9.99999997475242708e-07f)) - _S183 / vec2<f32>(max(length(_S183), 9.99999997475242708e-07f))), 1.0f) * 63.0f;
    var over_0 : f32 = over_horizon_0(dir_7);
    if((over_0 < 0.0f))
    {
        return vec2<f32>(column_0, 47.0f - 47.0f * sqrt(min(- over_0 / 1.5582575798034668f, 1.0f)));
    }
    return vec2<f32>(column_0, 48.0f + 47.0f * sqrt(min(over_0 / 1.5833351612091064f, 1.0f)));
}

fn TracerSkyViewTexels_texel_0( at_6 : vec2<i32>) -> vec3<f32>
{
    var _S184 : vec3<i32> = vec3<i32>(at_6, i32(0));
    return (textureLoad((tracerSkyView_0), ((_S184)).xy, ((_S184)).z)).xyz;
}

fn sky_view_radiance_0( dir_8 : vec3<f32>,  sun_3 : vec3<f32>) -> vec3<f32>
{
    var place_1 : vec2<f32> = sky_view_place_0(dir_8, sun_3);
    var last_row_0 : i32;
    if(((place_1.y) < 48.0f))
    {
        last_row_0 = i32(46);
    }
    else
    {
        last_row_0 = i32(94);
    }
    var _S185 : vec2<i32> = min(vec2<i32>(place_1), vec2<i32>(i32(62), last_row_0));
    var blend_0 : vec2<f32> = place_1 - vec2<f32>(_S185);
    var _S186 : vec3<f32> = vec3<f32>(blend_0.x);
    return mix(mix(TracerSkyViewTexels_texel_0(_S185), TracerSkyViewTexels_texel_0(_S185 + vec2<i32>(i32(1), i32(0))), _S186), mix(TracerSkyViewTexels_texel_0(_S185 + vec2<i32>(i32(0), i32(1))), TracerSkyViewTexels_texel_0(_S185 + vec2<i32>(i32(1), i32(1))), _S186), vec3<f32>(blend_0.y));
}

fn sky_view_sun_0( dir_9 : vec3<f32>,  sun_4 : vec3<f32>,  light_5 : vec3<f32>,  tan_radius_1 : f32) -> vec3<f32>
{
    var along_2 : f32 = dot(dir_9, sun_4);
    var _S187 : bool;
    if((tan_radius_1 <= 0.0f))
    {
        _S187 = true;
    }
    else
    {
        _S187 = (along_2 <= 0.0f);
    }
    if(_S187)
    {
        _S187 = true;
    }
    else
    {
        _S187 = ((over_horizon_0(dir_9)) < 0.0f);
    }
    if(_S187)
    {
        return vec3<f32>(0.0f);
    }
    return light_5 * vec3<f32>((10.0f * (1.0f - smoothstep(0.89999997615814209f, 1.1000000238418579f, length(cross(dir_9, sun_4)) / (along_2 * tan_radius_1)))));
}

fn computed_sky_0( dir_10 : vec3<f32>,  sun_5 : vec3<f32>,  light_6 : vec3<f32>,  tan_radius_2 : f32) -> vec3<f32>
{
    return sky_view_radiance_0(dir_10, sun_5) + sky_view_sun_0(dir_10, sun_5, light_6, tan_radius_2);
}

fn hdr_safe_0( radiance_8 : vec3<f32>) -> vec3<f32>
{
    var _S188 : vec3<f32> = vec3<f32>(0.0f);
    return clamp(select(radiance_8, _S188, ((((bitcast<vec3<u32>>((radiance_8))) & (vec3<u32>(u32(2147483647))))) > vec3<u32>(u32(2139095040)))), _S188, vec3<f32>(65000.0f));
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
    var _S189 : f32 = max(dot(dir_11, normalize(lightDir_0)), 0.0f);
    return vec3<f32>(1.0f, 0.94999998807907104f, 0.85000002384185791f) * vec3<f32>((pow(_S189, 1200.0f) * 24.0f + pow(_S189, 48.0f) * 0.5f)) * vec3<f32>((intensity_0 * 0.40000000596046448f));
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

fn path_miss_0( origin_7 : vec3<f32>,  dir_13 : vec3<f32>,  bounce_1 : u32,  pdf_5 : f32) -> vec3<f32>
{
    var sky_3 : vec3<f32>;
    if(((traceFrame_0.furnace_0.w) > 0.5f))
    {
        sky_3 = vec3<f32>(traceFrame_0.furnace_0.x);
    }
    else
    {
        if(bounce_1 == u32(0))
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
            var _S190 : vec3<f32> = drawn_sky_0(mode_4, sky_3, dir_13, sun_6, traceFrame_0.light_dir_0.w);
            sky_3 = _S190;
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
                var _S191 : CloudParams_std140_0 = traceFrame_0.cloud_params_0;
                var _S192 : Clouds_0 = cloud_unpack_0(&(_S191));
                sky_3 = sky_3 * vec3<f32>(cloud_sky_transmittance_0(_S192, traceFrame_0.light_dir_0.xyz, origin_7, dir_13));
            }
            var _S193 : vec3<f32> = sky_3 * vec3<f32>(traceFrame_0.light_radiance_0.w);
            var _S194 : f32 = sky_table_pdf_0(dir_13);
            sky_3 = _S193 * vec3<f32>(power_heuristic_0(pdf_5, _S194));
        }
    }
    return sky_3;
}

fn SurfaceLayers_x24init_0( coat_1 : f32,  coat_roughness_1 : f32,  coat_normal_1 : vec3<f32>,  coat_energy_1 : vec2<f32>,  sheen_2 : vec3<f32>,  sheen_roughness_1 : f32,  sheen_seen_1 : f32,  anisotropy_1 : f32,  stretch_3 : vec3<f32>,  stretch_alpha_1 : vec2<f32>,  transmission_1 : f32,  through_alpha_1 : f32,  thickness_1 : f32,  bend_1 : f32,  absorption_2 : vec3<f32>,  through_2 : vec3<f32>,  film_2 : f32,  film_ior_1 : f32,  film_thickness_1 : f32,  film_seen_1 : vec4<f32>) -> SurfaceLayers_0
{
    var _S195 : SurfaceLayers_0;
    _S195.coat_0 = coat_1;
    _S195.coat_roughness_0 = coat_roughness_1;
    _S195.coat_normal_0 = coat_normal_1;
    _S195.coat_energy_0 = coat_energy_1;
    _S195.sheen_0 = sheen_2;
    _S195.sheen_roughness_0 = sheen_roughness_1;
    _S195.sheen_seen_0 = sheen_seen_1;
    _S195.anisotropy_0 = anisotropy_1;
    _S195.stretch_0 = stretch_3;
    _S195.stretch_alpha_0 = stretch_alpha_1;
    _S195.transmission_0 = transmission_1;
    _S195.through_alpha_0 = through_alpha_1;
    _S195.thickness_0 = thickness_1;
    _S195.bend_0 = bend_1;
    _S195.absorption_0 = absorption_2;
    _S195.through_0 = through_2;
    _S195.film_0 = film_2;
    _S195.film_ior_0 = film_ior_1;
    _S195.film_thickness_0 = film_thickness_1;
    _S195.film_seen_0 = film_seen_1;
    return _S195;
}

fn TracedSurface_x24init_0( position_8 : vec3<f32>,  face_normal_3 : vec3<f32>,  normal_2 : vec3<f32>,  albedo_15 : vec3<f32>,  emissive_3 : vec3<f32>,  metallic_15 : f32,  dielectric_3 : vec4<f32>,  roughness_21 : f32,  occlusion_1 : f32,  coverage_1 : f32,  unlit_1 : bool,  layers_23 : SurfaceLayers_0) -> TracedSurface_0
{
    var _S196 : TracedSurface_0;
    _S196.position_0 = position_8;
    _S196.face_normal_0 = face_normal_3;
    _S196.normal_0 = normal_2;
    _S196.albedo_0 = albedo_15;
    _S196.emissive_0 = emissive_3;
    _S196.metallic_0 = metallic_15;
    _S196.dielectric_0 = dielectric_3;
    _S196.roughness_0 = roughness_21;
    _S196.occlusion_0 = occlusion_1;
    _S196.coverage_0 = coverage_1;
    _S196.unlit_0 = unlit_1;
    _S196.layers_0 = layers_23;
    return _S196;
}

fn no_path_fog_0() -> PathFog_0
{
    var o_14 : PathFog_0;
    o_14.left_0 = vec3<f32>(1.0f);
    var _S197 : vec3<f32> = vec3<f32>(0.0f);
    o_14.sky_2 = _S197;
    var _S198 : vec4<f32> = vec4<f32>(0.0f);
    var _S199 : vec2<f32> = vec2<f32>(0.0f);
    o_14.point_0 = TracedSurface_x24init_0(_S197, _S197, _S197, _S197, _S197, 0.0f, _S198, 0.0f, 0.0f, 0.0f, false, SurfaceLayers_x24init_0(0.0f, 0.0f, _S197, _S199, _S197, 0.0f, 0.0f, 0.0f, _S197, _S199, 0.0f, 0.0f, 0.0f, 0.0f, _S197, _S197, 0.0f, 0.0f, 0.0f, _S198));
    var o_15 : LightSample_0;
    o_15.radiance_0 = _S197;
    o_15.l_0 = vec3<f32>(0.0f, 1.0f, 0.0f);
    o_15.distance_0 = 0.0f;
    o_15.blends_0 = u32(0);
    o_14.sun_1 = o_15;
    return o_14;
}

struct Fog_0
{
     density_0 : f32,
     eye_height_0 : f32,
     inverse_height_0 : f32,
     reach_0 : f32,
     sky_4 : vec3<f32>,
     anisotropy_2 : f32,
     eye_1 : vec3<f32>,
     shade_0 : f32,
     axis_1 : vec3<f32>,
     corner_1 : vec3<f32>,
     across_2 : vec4<f32>,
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
    fog_2.density_0 = traceFrame_0.fog_0.air_0.x;
    fog_2.eye_height_0 = traceFrame_0.fog_0.air_0.y;
    fog_2.inverse_height_0 = traceFrame_0.fog_0.air_0.z;
    fog_2.reach_0 = traceFrame_0.fog_0.air_0.w;
    fog_2.sky_4 = traceFrame_0.fog_0.sky_0.xyz;
    fog_2.anisotropy_2 = traceFrame_0.fog_0.sky_0.w;
    fog_2.eye_1 = traceFrame_0.fog_0.eye_0.xyz;
    fog_2.shade_0 = traceFrame_0.fog_0.eye_0.w;
    fog_2.axis_1 = traceFrame_0.fog_0.axis_0.xyz;
    fog_2.corner_1 = traceFrame_0.fog_0.corner_0.xyz;
    fog_2.across_2 = traceFrame_0.fog_0.across_0;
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

fn far_air_left_0( fog_4 : Fog_0,  distance_2 : f32) -> vec3<f32>
{
    return exp(- fog_4.far_takes_1 * vec3<f32>(distance_2));
}

fn far_air_light_0( fog_5 : Fog_0,  dir_14 : vec3<f32>) -> vec3<f32>
{
    var cosine_1 : f32 = dot(dir_14, fog_5.to_sun_1);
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
    var below_1 : f32 = fog_air_below_0(fog_7.eye_height_0) + depth_0 * rise_in_heights_0 / fog_7.density_0;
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

fn fog_drawn_distance_0( fog_8 : Fog_0,  rise_2 : f32,  distance_4 : f32,  u_5 : f32) -> f32
{
    return clamp(fog_distance_0(fog_8, rise_2, - log(max(1.0f - u_5 * (1.0f - exp(- fog_optical_depth_0(fog_8, rise_2, distance_4))), 1.00000001168609742e-07f))), 0.0f, distance_4);
}

fn phase_HG_0( cosTheta_0 : f32,  g_0 : f32) -> f32
{
    var _S200 : f32 = g_0 * g_0;
    var denom_1 : f32 = 1.0f + _S200 - 2.0f * g_0 * cosTheta_0;
    return 0.07957746833562851f * ((1.0f - _S200) / (denom_1 * sqrt(denom_1)));
}

fn fog_glow_0( fog_9 : Fog_0,  dir_15 : vec3<f32>) -> vec3<f32>
{
    return fog_9.sun_7 * vec3<f32>(phase_HG_0(dot(dir_15, fog_9.to_sun_1), fog_9.anisotropy_2));
}

fn path_fog_0( dir_16 : vec3<f32>,  hit_2 : bool,  position_9 : vec3<f32>,  rng_7 : ptr<function, PathRng_0>) -> PathFog_0
{
    var o_16 : PathFog_0 = no_path_fog_0();
    var _S201 : Fog_0 = TracerScene_fog_0();
    if(((traceFrame_0.furnace_0.w) > 0.5f))
    {
        return o_16;
    }
    var distance_5 : f32;
    if(hit_2)
    {
        distance_5 = dot(position_9 - _S201.eye_1, dir_16);
    }
    else
    {
        distance_5 = fog_sky_distance_0(_S201);
    }
    var _S202 : bool;
    if(hit_2)
    {
        _S202 = ((_S201.far_takes_1.x) > 0.0f);
    }
    else
    {
        _S202 = false;
    }
    if(_S202)
    {
        var _S203 : vec3<f32> = far_air_left_0(_S201, distance_5);
        o_16.left_0 = _S203;
        o_16.sky_2 = far_air_light_0(_S201, dir_16) * (vec3<f32>(1.0f) - _S203);
    }
    if(((_S201.density_0) <= 0.0f))
    {
        return o_16;
    }
    var _S204 : f32 = dir_16.y;
    var left_1 : f32 = exp(- fog_optical_depth_0(_S201, _S204, distance_5));
    var _S205 : vec3<f32> = vec3<f32>(left_1);
    o_16.left_0 = o_16.left_0 * _S205;
    var _S206 : f32 = 1.0f - left_1;
    o_16.sky_2 = o_16.sky_2 * _S205 + _S201.sky_4 * vec3<f32>(_S206);
    var _S207 : f32 = rng_next_0(&((*rng_7)));
    var _S208 : vec3<f32> = _S201.eye_1 + dir_16 * vec3<f32>(fog_drawn_distance_0(_S201, _S204, distance_5, _S207));
    o_16.point_0.position_0 = _S208;
    var _S209 : vec3<f32> = drawn_sun_direction_0(&((*rng_7)));
    o_16.sun_1.l_0 = _S209;
    o_16.sun_1.distance_0 = 10000.0f;
    var _S210 : vec3<f32> = fog_glow_0(_S201, dir_16);
    loop
    {
        if(((traceFrame_0.cloud_shadow_gate_0.x) < 0.5f))
        {
            distance_5 = 1.0f;
            break;
        }
        var _S211 : CloudParams_std140_0 = traceFrame_0.cloud_params_0;
        var _S212 : Clouds_0 = cloud_unpack_0(&(_S211));
        distance_5 = cloud_sun_transmittance_0(_S212, traceFrame_0.light_dir_0.xyz, _S208);
        break;
    }
    o_16.sun_1.radiance_0 = _S210 * vec3<f32>((_S206 * distance_5));
    return o_16;
}

fn no_layers_0() -> SurfaceLayers_0
{
    var layers_24 : SurfaceLayers_0;
    layers_24.coat_0 = 0.0f;
    layers_24.coat_roughness_0 = 0.0f;
    var _S213 : vec3<f32> = vec3<f32>(0.0f);
    layers_24.coat_normal_0 = _S213;
    var _S214 : vec2<f32> = vec2<f32>(0.0f);
    layers_24.coat_energy_0 = _S214;
    layers_24.sheen_0 = _S213;
    layers_24.sheen_roughness_0 = 0.0f;
    layers_24.sheen_seen_0 = 0.0f;
    layers_24.anisotropy_0 = 0.0f;
    layers_24.stretch_0 = _S213;
    layers_24.stretch_alpha_0 = _S214;
    layers_24.transmission_0 = 0.0f;
    layers_24.through_alpha_0 = 0.0f;
    layers_24.thickness_0 = 0.0f;
    layers_24.bend_0 = 1.0f;
    layers_24.absorption_0 = _S213;
    layers_24.through_0 = _S213;
    layers_24.film_0 = 0.0f;
    layers_24.film_ior_0 = 1.0f;
    layers_24.film_thickness_0 = 0.0f;
    layers_24.film_seen_0 = vec4<f32>(0.0f);
    return layers_24;
}

fn furnace_surface_0( s_12 : TracedSurface_0) -> TracedSurface_0
{
    var _S215 : TracedSurface_0 = s_12;
    var _S216 : vec2<f32> = traceFrame_0.furnace_0.yz;
    _S215.albedo_0 = vec3<f32>(1.0f);
    _S215.emissive_0 = vec3<f32>(0.0f);
    _S215.unlit_0 = false;
    _S215.layers_0 = no_layers_0();
    _S215.metallic_0 = _S216.x;
    _S215.roughness_0 = clamp(_S216.y, 0.045000001788139343f, 1.0f);
    return _S215;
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
     energy_19 : vec2<f32>,
};

fn TracerAmbientMaps_energy_0( nDotV_0 : f32,  roughness_22 : f32) -> vec2<f32>
{
    return (textureSampleLevel((tracerBrdfLut_0), (tracerIblSampler_0), (vec2<f32>(nDotV_0, roughness_22)), (0.0f))).xy;
}

fn TracerAmbientMaps_irradiance_0( n_17 : vec3<f32>) -> vec3<f32>
{
    return (textureSampleLevel((tracerIrradiance_0), (tracerIblSampler_0), (n_17), (0.0f))).xyz;
}

fn TracerAmbientMaps_reflection_0( r_1 : vec3<f32>,  roughness_23 : f32) -> vec3<f32>
{
    return (textureSampleLevel((tracerPrefiltered_0), (tracerIblSampler_0), (r_1), (roughness_23 * f32(traceFrame_0.lights_0.z)))).xyz;
}

fn hemisphere_irradiance_0( n_18 : vec3<f32>) -> vec3<f32>
{
    var _S217 : f32 = n_18.y;
    return mix(vec3<f32>(0.18000000715255737f, 0.15999999642372131f, 0.15000000596046448f) * vec3<f32>(0.69999998807907104f), mix(vec3<f32>(0.55000001192092896f, 0.62000000476837158f, 0.72000002861022949f), vec3<f32>(0.090000003576278687f, 0.15999999642372131f, 0.34999999403953552f), vec3<f32>(pow(clamp(_S217, 0.0f, 1.0f), 0.69999998807907104f))), vec3<f32>(clamp(_S217 * 0.5f + 0.5f, 0.0f, 1.0f)));
}

fn sky_light_0( baked_2 : bool,  sky_yaw_0 : f32,  ground_0 : vec3<f32>,  n_19 : vec3<f32>,  r_2 : vec3<f32>,  n_dot_v_4 : f32,  roughness_24 : f32,  surfaceEnergy_0 : vec2<f32>,  seen_1 : SkySeen_0) -> SkyLight_0
{
    var down_3 : f32 = share_below_horizon_0(n_19.y, 1.0f);
    var aside_3 : f32 = share_below_horizon_0(r_2.y, roughness_24);
    var lit_2 : vec3<f32>;
    var irradiance_1 : vec3<f32>;
    var reflection_1 : vec3<f32>;
    var energy_20 : vec2<f32>;
    if(baked_2)
    {
        var _S218 : vec2<f32> = TracerAmbientMaps_energy_0(max(n_dot_v_4, 0.0f), roughness_24);
        var _S219 : vec3<f32> = TracerAmbientMaps_irradiance_0(turn_about_up_0(n_19, sky_yaw_0));
        var _S220 : vec3<f32> = TracerAmbientMaps_reflection_0(turn_about_up_0(r_2, sky_yaw_0), roughness_24);
        if((all(((ground_0 <= vec3<f32>(0.0f))))))
        {
            var irradiance_2 : vec3<f32> = _S219 * vec3<f32>(mix(seen_1.diffuse_0.x, seen_1.diffuse_0.y, down_3));
            var reflection_2 : vec3<f32> = _S220 * vec3<f32>(mix(seen_1.mirror_0.x, seen_1.mirror_0.y, aside_3));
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
            var _S221 : vec3<f32> = _S219 * vec3<f32>(seen_1.diffuse_0.x) + ground_0 * vec3<f32>((down_3 * seen_1.diffuse_0.y));
            var _S222 : vec3<f32> = _S220 * vec3<f32>(seen_1.mirror_0.x) + ground_0 * vec3<f32>((aside_3 * seen_1.mirror_0.y));
            lit_2 = ground_0;
            irradiance_1 = _S221;
            reflection_1 = _S222;
        }
        energy_20 = _S218;
    }
    else
    {
        var irradiance_3 : vec3<f32> = hemisphere_irradiance_0(n_19) * vec3<f32>(mix(seen_1.diffuse_0.x, seen_1.diffuse_0.y, down_3));
        var _S223 : vec3<f32> = mix(sky_gradient_0(r_2) * vec3<f32>(mix(seen_1.mirror_0.x, seen_1.mirror_0.y, aside_3)), irradiance_3, vec3<f32>((roughness_24 * roughness_24)));
        lit_2 = hemisphere_irradiance_0(vec3<f32>(0.0f, -1.0f, 0.0f));
        energy_20 = surfaceEnergy_0;
        irradiance_1 = irradiance_3;
        reflection_1 = _S223;
    }
    var light_7 : SkyLight_0;
    light_7.irradiance_0 = irradiance_1 + lit_2 * vec3<f32>(seen_1.diffuse_0.z);
    light_7.reflection_0 = reflection_1 + lit_2 * vec3<f32>(seen_1.mirror_0.z);
    light_7.energy_19 = energy_20;
    return light_7;
}

fn ambient_split_sum_0( irradiance_4 : vec3<f32>,  reflection_3 : vec3<f32>,  albedo_16 : vec3<f32>,  metallic_16 : f32,  reflectance_17 : vec4<f32>,  energy_21 : vec2<f32>) -> vec3<f32>
{
    var specularAlbedo_0 : vec3<f32> = specular_albedo_0(energy_21, reflectance_17);
    return saturate(vec3<f32>(1.0f) - specularAlbedo_0) * vec3<f32>((1.0f - metallic_16)) * albedo_16 * irradiance_4 + reflection_3 * specularAlbedo_0;
}

fn sky_ambient_0( baked_3 : bool,  sky_yaw_1 : f32,  ground_1 : vec3<f32>,  n_20 : vec3<f32>,  v_24 : vec3<f32>,  albedo_17 : vec3<f32>,  metallic_17 : f32,  roughness_25 : f32,  reflectance_18 : vec4<f32>,  surfaceEnergy_1 : vec2<f32>,  seen_2 : SkySeen_0) -> vec3<f32>
{
    var _S224 : SkyLight_0 = sky_light_0(baked_3, sky_yaw_1, ground_1, n_20, reflect(- v_24, n_20), dot(n_20, v_24), roughness_25, surfaceEnergy_1, seen_2);
    return ambient_split_sum_0(_S224.irradiance_0, _S224.reflection_0, albedo_17, metallic_17, reflectance_18, _S224.energy_19);
}

fn sky_all_seen_0() -> SkySeen_0
{
    var seen_3 : SkySeen_0;
    const _S225 : vec3<f32> = vec3<f32>(1.0f, 1.0f, 0.0f);
    seen_3.diffuse_0 = _S225;
    seen_3.mirror_0 = _S225;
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

fn sky_shares_0( sky_5 : vec4<f32>,  ground_2 : vec4<f32>,  lit_3 : vec4<f32>,  toward_0 : vec3<f32>,  high_0 : f32,  reach_1 : f32) -> vec3<f32>
{
    var half_moments_0 : vec4<f32> = vec4<f32>(1.0f, reach_1 * toward_0.x, 2.0f * (high_0 - 0.5f), reach_1 * toward_0.z);
    return saturate(vec3<f32>(dot(sky_5, half_moments_0), dot(ground_2, half_moments_0), dot(lit_3, vec4<f32>(1.0f, vec3<f32>(reach_1) * toward_0)))) * vec3<f32>(1.0f, 1.0f, 3.3333332538604736f);
}

fn sky_seen_0( grid_0 : ptr<function, SkyVisibilityGrid_std140_0>,  position_10 : vec3<f32>,  n_21 : vec3<f32>,  v_25 : vec3<f32>,  roughness_26 : f32) -> SkySeen_0
{
    var _S226 : vec4<f32> = (*grid_0).extent_cell_0;
    var cell_0 : f32 = (*grid_0).extent_cell_0.w;
    if((cell_0 <= 0.0f))
    {
        return sky_all_seen_0();
    }
    var extent_0 : vec3<f32> = _S226.xyz;
    var _S227 : f32 = extent_0.z;
    var turn_0 : mat3x3<f32> = mat3x3<f32>((*grid_0).across_1.xyz * vec3<f32>(extent_0.x), (*grid_0).up_0.xyz * vec3<f32>(extent_0.y), (*grid_0).along_0.xyz * vec3<f32>(_S227));
    var normal_3 : vec3<f32> = normalize((((n_21) * (turn_0))));
    var mirror_1 : vec3<f32> = normalize((((reflect(- v_25, n_21)) * (turn_0))));
    var at_7 : vec4<f32> = vec4<f32>(position_10, 1.0f);
    var _S228 : f32 = 0.5f * cell_0;
    var _S229 : vec3<f32> = vec3<f32>(dot((*grid_0).across_1, at_7), dot((*grid_0).up_0, at_7), dot((*grid_0).along_0, at_7)) + normal_3 * (vec3<f32>(_S228) / extent_0);
    var place_3 : vec3<f32> = _S229;
    var rim_0 : f32 = _S228 / _S227;
    place_3[i32(2)] = clamp(_S229.z, rim_0, 1.0f - rim_0);
    var _S230 : vec4<f32> = TracerSkyVisibility_texel_0(vec3<f32>(place_3.xy, place_3.z / 3.0f));
    var _S231 : vec4<f32> = TracerSkyVisibility_texel_0(vec3<f32>(place_3.xy, (place_3.z + 1.0f) / 3.0f));
    var _S232 : vec4<f32> = TracerSkyVisibility_texel_0(vec3<f32>(place_3.xy, (place_3.z + 2.0f) / 3.0f));
    var seen_4 : SkySeen_0;
    seen_4.diffuse_0 = sky_shares_0(_S230, _S231, _S232, normal_3, sky_mean_height_0(normal_3.y), 0.66666668653488159f);
    var _S233 : f32 = mirror_1.y;
    seen_4.mirror_0 = sky_shares_0(_S230, _S231, _S232, mirror_1, mix(abs(_S233), sky_mean_height_0(_S233), roughness_26), mix(1.0f, 0.66666668653488159f, roughness_26));
    return seen_4;
}

struct RayCone_0
{
     width_0 : f32,
     spread_1 : f32,
};

struct TracedSegment_0
{
     origin_8 : vec3<f32>,
     tmin_2 : f32,
     direction_14 : vec3<f32>,
     tmax_3 : f32,
     cone_0 : RayCone_0,
     blends_3 : u32,
};

struct PathDepth_0
{
     wanted_0 : bool,
     ray_6 : TracedSegment_0,
     hit_3 : bool,
     position_11 : vec3<f32>,
     albedo_18 : vec3<f32>,
     normal_4 : vec3<f32>,
};

fn russian_roulette_survives_0( bounce_2 : u32,  throughput_1 : ptr<function, vec3<f32>>,  rng_8 : ptr<function, PathRng_0>) -> bool
{
    if((bounce_2 < u32(3)))
    {
        return true;
    }
    var survival_0 : f32 = clamp(max((*throughput_1).x, max((*throughput_1).y, (*throughput_1).z)), 0.05000000074505806f, 0.94999998807907104f);
    var _S234 : f32 = rng_next_0(&((*rng_8)));
    if((_S234 > survival_0))
    {
        return false;
    }
    (*throughput_1) = (*throughput_1) / vec3<f32>(survival_0);
    return true;
}

fn trace_closest_0( ray_7 : TraceRay_0) -> TraceHit_0
{
    return walk_bvh_0(ray_7, false);
}

struct UvFootprint_0
{
     across_3 : vec4<f32>,
     along_3 : vec4<f32>,
};

struct TraceSurface_0
{
     position_12 : vec3<f32>,
     geometric_normal_0 : vec3<f32>,
     normal_5 : vec3<f32>,
     tangent_1 : vec4<f32>,
     uvs_2 : vec4<f32>,
     footprint_0 : UvFootprint_0,
     color_1 : vec4<f32>,
     material_3 : u32,
     front_face_0 : bool,
};

fn transform_normal_0( world_to_object_1 : array<vec4<f32>, i32(3)>,  n_22 : vec3<f32>) -> vec3<f32>
{
    return world_to_object_1[i32(0)].xyz * vec3<f32>(n_22.x) + world_to_object_1[i32(1)].xyz * vec3<f32>(n_22.y) + world_to_object_1[i32(2)].xyz * vec3<f32>(n_22.z);
}

fn uv_step_0( step_0 : vec3<f32>,  edge1_0 : vec3<f32>,  edge2_0 : vec3<f32>,  uv_edge1_0 : vec4<f32>,  uv_edge2_0 : vec4<f32>) -> vec4<f32>
{
    var normal_6 : vec3<f32> = cross(edge1_0, edge2_0);
    var area_0 : f32 = dot(normal_6, normal_6);
    if((area_0 < 1.00000000317107685e-30f))
    {
        return vec4<f32>(0.0f);
    }
    return uv_edge1_0 * vec4<f32>((dot(normal_6, cross(step_0, edge2_0)) / area_0)) + uv_edge2_0 * vec4<f32>((dot(normal_6, cross(edge1_0, step_0)) / area_0));
}

fn cone_footprint_0( cone_1 : RayCone_0,  t_5 : f32,  direction_15 : vec3<f32>,  edge1_1 : vec3<f32>,  edge2_1 : vec3<f32>,  uv_edge1_1 : vec4<f32>,  uv_edge2_1 : vec4<f32>) -> UvFootprint_0
{
    var width_1 : f32 = cone_1.width_0 + cone_1.spread_1 * t_5;
    var normal_7 : vec3<f32> = cross(edge1_1, edge2_1);
    var normal_8 : vec3<f32> = normal_7 * vec3<f32>((1.0f / max(length(normal_7), 9.99999968265522539e-21f)));
    var across_4 : vec3<f32> = cross(normal_8, direction_15);
    var across_5 : vec3<f32>;
    if(((dot(across_4, across_4)) < 9.99999993922529029e-09f))
    {
        across_5 = edge1_1;
    }
    else
    {
        across_5 = across_4;
    }
    var across_6 : vec3<f32> = across_5 * vec3<f32>((width_1 / max(length(across_5), 9.99999968265522539e-21f)));
    var along_4 : vec3<f32> = cross(across_6, normal_8) / vec3<f32>(max(abs(dot(normal_8, direction_15)), 0.0099999997764825821f));
    var o_17 : UvFootprint_0;
    o_17.across_3 = uv_step_0(across_6, edge1_1, edge2_1, uv_edge1_1, uv_edge2_1);
    o_17.along_3 = uv_step_0(along_4, edge1_1, edge2_1, uv_edge1_1, uv_edge2_1);
    return o_17;
}

fn shows_front_0( wound_front_0 : bool,  unsure_0 : bool,  normal_9 : vec3<f32>,  to_viewer_0 : vec3<f32>) -> bool
{
    var _S235 : bool;
    if(unsure_0)
    {
        _S235 = ((dot(normal_9, to_viewer_0)) >= 0.0f);
    }
    else
    {
        _S235 = wound_front_0;
    }
    return _S235;
}

fn trace_surface_0( ray_8 : TraceRay_0,  hit_4 : TraceHit_0,  cone_2 : RayCone_0) -> TraceSurface_0
{
    var tri_2 : vec4<u32> = tracerTriangles_0[hit_4.triangle_0];
    var inst_2 : TraceInstance_0 = load_instance_0(hit_4.instance_0);
    var _S236 : f32 = hit_4.barycentrics_0.x;
    var _S237 : f32 = hit_4.barycentrics_0.y;
    var _S238 : f32 = 1.0f - _S236 - _S237;
    var _S239 : u32 = tri_2.x;
    var p0_2 : vec3<f32> = trace_position_0(_S239);
    var _S240 : u32 = tri_2.y;
    var p1_2 : vec3<f32> = trace_position_0(_S240);
    var _S241 : u32 = tri_2.z;
    var p2_2 : vec3<f32> = trace_position_0(_S241);
    var a_8 : TraceVertex_0 = load_vertex_0(_S239);
    var b_8 : TraceVertex_0 = load_vertex_0(_S240);
    var c_8 : TraceVertex_0 = load_vertex_0(_S241);
    var s_13 : TraceSurface_0;
    s_13.position_12 = ray_8.origin_0 + ray_8.direction_8 * vec3<f32>(hit_4.t_3);
    var _S242 : vec3<f32> = p1_2 - p0_2;
    var _S243 : vec3<f32> = p2_2 - p0_2;
    s_13.geometric_normal_0 = normalize(transform_normal_0(inst_2.world_to_object_0, cross(_S242, _S243)));
    var n_23 : vec3<f32> = transform_normal_0(inst_2.world_to_object_0, a_8.normal_1 * vec3<f32>(_S238) + b_8.normal_1 * vec3<f32>(_S236) + c_8.normal_1 * vec3<f32>(_S237));
    var _S244 : vec3<f32>;
    if(((dot(n_23, n_23)) > 1.00000000317107685e-30f))
    {
        _S244 = normalize(n_23);
    }
    else
    {
        _S244 = s_13.geometric_normal_0;
    }
    s_13.normal_5 = _S244;
    var _S245 : vec4<f32> = vec4<f32>(_S238);
    var _S246 : vec4<f32> = vec4<f32>(_S236);
    var _S247 : vec4<f32> = vec4<f32>(_S237);
    var t_6 : vec4<f32> = a_8.tangent_0 * _S245 + b_8.tangent_0 * _S246 + c_8.tangent_0 * _S247;
    var tw_0 : vec3<f32> = transform_vector_0(inst_2.object_to_world_0, t_6.xyz);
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
        _S244 = normalize(tw_0);
    }
    else
    {
        _S244 = vec3<f32>(0.0f, 0.0f, 0.0f);
    }
    var _S248 : f32;
    if(((t_6.w) < 0.0f))
    {
        _S248 = -1.0f;
    }
    else
    {
        _S248 = 1.0f;
    }
    s_13.tangent_1 = vec4<f32>(_S244, _S248 * mirror_2);
    var uvs_3 : vec4<f32> = vec4<f32>(a_8.uv0_0, a_8.uv1_0);
    var uv_edge1_2 : vec4<f32> = vec4<f32>(b_8.uv0_0, b_8.uv1_0) - uvs_3;
    var uv_edge2_2 : vec4<f32> = vec4<f32>(c_8.uv0_0, c_8.uv1_0) - uvs_3;
    s_13.uvs_2 = uvs_3 + uv_edge1_2 * _S246 + uv_edge2_2 * _S247;
    s_13.footprint_0 = cone_footprint_0(cone_2, hit_4.t_3, ray_8.direction_8, transform_vector_0(inst_2.object_to_world_0, _S242), transform_vector_0(inst_2.object_to_world_0, _S243), uv_edge1_2, uv_edge2_2);
    s_13.color_1 = a_8.color_0 * _S245 + b_8.color_0 * _S246 + c_8.color_0 * _S247;
    s_13.material_3 = ((tri_2.w) & (u32(16777215)));
    var wound_front_1 : bool = ((dot(s_13.geometric_normal_0, ray_8.direction_8)) < 0.0f);
    var _S249 : bool = shows_front_0(wound_front_1, (((inst_2.flags_1) & (u32(2)))) != u32(0), s_13.normal_5, - ray_8.direction_8);
    s_13.front_face_0 = _S249;
    if(_S249 != wound_front_1)
    {
        s_13.geometric_normal_0 = - s_13.geometric_normal_0;
    }
    return s_13;
}

struct ConeTaps_0
{
     first_2 : vec2<f32>,
     step_1 : vec2<f32>,
     level_1 : f32,
     count_1 : u32,
};

fn cone_taps_0( across_7 : vec2<f32>,  along_5 : vec2<f32>,  texels_0 : vec2<f32>) -> ConeTaps_0
{
    var _S250 : f32 = length(across_7 * texels_0);
    var _S251 : f32 = length(along_5 * texels_0);
    var _S252 : f32 = max(_S250, _S251);
    var _S253 : f32 = max(max(min(_S250, _S251), _S252 / 16.0f), 1.0f);
    var taps_0 : ConeTaps_0;
    taps_0.level_1 = log2(_S253);
    var _S254 : u32 = max(u32(_S252 / _S253 + 0.5f), u32(1));
    taps_0.count_1 = _S254;
    taps_0.step_1 = vec2<f32>(0.0f);
    if((_S254 > u32(1)))
    {
        var _S255 : vec2<f32>;
        if((_S250 > _S251))
        {
            _S255 = across_7;
        }
        else
        {
            _S255 = along_5;
        }
        taps_0.step_1 = _S255 / vec2<f32>(f32(taps_0.count_1));
    }
    taps_0.first_2 = taps_0.step_1 * vec2<f32>((0.5f - 0.5f * f32(taps_0.count_1)));
    return taps_0;
}

fn sample_material_slot_0( material_4 : u32,  m_7 : TraceMaterial_0,  slot_7 : u32,  uvs_4 : vec4<f32>,  footprint_1 : UvFootprint_0) -> vec4<f32>
{
    var _S256 : u32;
    if((material_layer_0(m_7, slot_7)) == u32(65535))
    {
        return slot_fallback_0(slot_7);
    }
    var _S257 : vec4<f32> = vec4<f32>(0.0f);
    var offset_1 : vec2<f32> = material_slot_uv_0(material_4, m_7, slot_7, _S257);
    var taps_1 : ConeTaps_0 = cone_taps_0(material_slot_uv_0(material_4, m_7, slot_7, footprint_1.across_3) - offset_1, material_slot_uv_0(material_4, m_7, slot_7, footprint_1.along_3) - offset_1, vec2<f32>(slot_layer_size_0(slot_7)));
    var _S258 : vec2<f32> = material_slot_uv_0(material_4, m_7, slot_7, uvs_4) + taps_1.first_2;
    var i_2 : u32 = u32(0);
    var sum_0 : vec4<f32> = _S257;
    loop
    {
        _S256 = taps_1.count_1;
        if((i_2 < (taps_1.count_1)))
        {
        }
        else
        {
            break;
        }
        var sum_1 : vec4<f32> = sum_0 + read_slot_layer_0(m_7, slot_7, _S258 + taps_1.step_1 * vec2<f32>(f32(i_2)), taps_1.level_1);
        i_2 = i_2 + u32(1);
        sum_0 = sum_1;
    }
    return sum_0 / vec4<f32>(f32(_S256));
}

fn tangent_space_normal_0( texel_1 : vec3<f32>,  scale_1 : f32) -> vec3<f32>
{
    var n_24 : vec3<f32> = texel_1 * vec3<f32>(2.0f) - vec3<f32>(1.0f);
    if((texel_1.z) == 0.0f)
    {
        n_24[i32(2)] = sqrt(saturate(1.0f - dot(n_24.xy, n_24.xy)));
    }
    return vec3<f32>(n_24.xy * vec2<f32>(scale_1), n_24.z);
}

fn normalize_or_0( v_26 : vec3<f32>,  fallback_0 : vec3<f32>) -> vec3<f32>
{
    var _S259 : vec3<f32>;
    if(((dot(v_26, v_26)) > 1.00000000317107685e-30f))
    {
        _S259 = normalize(v_26);
    }
    else
    {
        _S259 = fallback_0;
    }
    return _S259;
}

fn apply_normal_map_0( normal_10 : vec3<f32>,  tangent_2 : vec4<f32>,  tangent_normal_0 : vec3<f32>,  front_face_1 : bool) -> vec3<f32>
{
    var _S260 : vec3<f32> = tangent_2.xyz;
    var t_7 : vec3<f32> = normalize_or_0(_S260 - normal_10 * vec3<f32>(dot(normal_10, _S260)), vec3<f32>(0.0f));
    var mapped_0 : vec3<f32> = normalize_or_0((((mat3x3<f32>(t_7, cross(normal_10, t_7) * vec3<f32>(tangent_2.w), normal_10)) * (tangent_normal_0))), normal_10);
    var _S261 : vec3<f32>;
    if(front_face_1)
    {
        _S261 = mapped_0;
    }
    else
    {
        _S261 = - mapped_0;
    }
    return _S261;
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

fn material_layers_0( lobes_1 : vec4<f32>,  sheen_3 : vec4<f32>,  normal_11 : vec3<f32>,  tangent_3 : vec4<f32>,  front_face_2 : bool) -> SurfaceLayers_0
{
    var layers_25 : SurfaceLayers_0 = no_layers_0();
    layers_25.coat_0 = lobes_1.x;
    layers_25.coat_roughness_0 = max(lobes_1.y, 0.045000001788139343f);
    var _S262 : vec3<f32>;
    if(front_face_2)
    {
        _S262 = normal_11;
    }
    else
    {
        _S262 = - normal_11;
    }
    layers_25.coat_normal_0 = _S262;
    layers_25.sheen_0 = sheen_3.xyz;
    layers_25.sheen_roughness_0 = max(sheen_3.w, 0.070000000298023224f);
    layers_25.anisotropy_0 = lobes_1.z;
    var _S263 : vec3<f32> = tangent_3.xyz;
    var t_8 : vec3<f32> = normalize_or_0(_S263 - normal_11 * vec3<f32>(dot(normal_11, _S263)), vec3<f32>(0.0f));
    var _S264 : f32 = lobes_1.w;
    layers_25.stretch_0 = vec3<f32>(cos(_S264)) * t_8 + vec3<f32>((sin(_S264) * tangent_3.w)) * cross(normal_11, t_8);
    return layers_25;
}

fn lay_glass_0( layers_26 : ptr<function, SurfaceLayers_0>,  glass_1 : vec4<f32>,  absorption_3 : vec4<f32>,  roughness_27 : f32,  front_face_3 : bool)
{
    var _S265 : f32 = glass_1.x;
    var body_0 : bool;
    if((_S265 > 0.0f))
    {
        body_0 = ((glass_1.z) > 0.0f);
    }
    else
    {
        body_0 = false;
    }
    (*layers_26).transmission_0 = _S265;
    (*layers_26).thickness_0 = glass_1.z;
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
    (*layers_26).bend_0 = turned_0;
    var _S266 : vec3<f32>;
    if(front_face_3)
    {
        _S266 = absorption_3.xyz;
    }
    else
    {
        _S266 = vec3<f32>(0.0f);
    }
    (*layers_26).absorption_0 = _S266;
    if(body_0)
    {
        turned_0 = 0.5f * abs(1.0f - 1.0f / (*layers_26).bend_0);
    }
    else
    {
        turned_0 = 1.0f;
    }
    var alpha_10 : f32 = roughness_27 * roughness_27 * turned_0;
    if((roughness_27 > 0.045000001788139343f))
    {
        body_0 = (alpha_10 > 9.9999997473787516e-05f);
    }
    else
    {
        body_0 = false;
    }
    if(body_0)
    {
        turned_0 = alpha_10;
    }
    else
    {
        turned_0 = 0.0f;
    }
    (*layers_26).through_alpha_0 = turned_0;
    return;
}

fn lay_film_0( layers_27 : ptr<function, SurfaceLayers_0>,  film_3 : vec4<f32>)
{
    (*layers_27).film_0 = film_3.x;
    (*layers_27).film_ior_0 = film_3.y;
    (*layers_27).film_thickness_0 = film_3.z;
    return;
}

fn shade_hit_0( ray_9 : TraceRay_0,  hit_5 : TraceHit_0,  cone_3 : RayCone_0) -> TracedSurface_0
{
    var s_14 : TraceSurface_0 = trace_surface_0(ray_9, hit_5, cone_3);
    var m_8 : TraceMaterial_0 = load_material_0(s_14.material_3);
    var base_4 : vec4<f32> = sample_material_slot_0(s_14.material_3, m_8, u32(0), s_14.uvs_2, s_14.footprint_0);
    var mr_0 : vec4<f32> = sample_material_slot_0(s_14.material_3, m_8, u32(1), s_14.uvs_2, s_14.footprint_0);
    var normal_12 : vec4<f32> = sample_material_slot_0(s_14.material_3, m_8, u32(2), s_14.uvs_2, s_14.footprint_0);
    var emission_0 : vec4<f32> = sample_material_slot_0(s_14.material_3, m_8, u32(3), s_14.uvs_2, s_14.footprint_0);
    var occlusion_2 : vec4<f32> = sample_material_slot_0(s_14.material_3, m_8, u32(4), s_14.uvs_2, s_14.footprint_0);
    var o_18 : TracedSurface_0;
    o_18.position_0 = s_14.position_12;
    var _S267 : vec3<f32>;
    if(s_14.front_face_0)
    {
        _S267 = s_14.geometric_normal_0;
    }
    else
    {
        _S267 = - s_14.geometric_normal_0;
    }
    o_18.face_normal_0 = _S267;
    o_18.normal_0 = apply_normal_map_0(s_14.normal_5, s_14.tangent_1, tangent_space_normal_0(normal_12.xyz, m_8.normal_scale_0), s_14.front_face_0);
    o_18.albedo_0 = m_8.base_color_0.xyz * base_4.xyz * s_14.color_1.xyz;
    o_18.emissive_0 = m_8.emissive_1 * emission_0.xyz;
    o_18.metallic_0 = material_metallic_0(m_8.metallic_14, mr_0.z);
    o_18.dielectric_0 = m_8.dielectric_2;
    o_18.roughness_0 = material_roughness_0(m_8.roughness_20, mr_0.y);
    o_18.occlusion_0 = material_occlusion_0(m_8.occlusion_strength_0, occlusion_2.x);
    var _S268 : f32;
    if(i32(((m_8.flags_2) & (u32(3)))) == i32(2))
    {
        _S268 = saturate(m_8.base_color_0.w * base_4.w * s_14.color_1.w);
    }
    else
    {
        _S268 = 1.0f;
    }
    o_18.coverage_0 = _S268;
    o_18.unlit_0 = (((m_8.flags_2) & (u32(8)))) != u32(0);
    var _S269 : SurfaceLayers_0 = material_layers_0(m_8.lobes_0, m_8.sheen_1, s_14.normal_5, s_14.tangent_1, s_14.front_face_0);
    lay_glass_0(&(_S269), m_8.glass_0, m_8.absorption_1, o_18.roughness_0, s_14.front_face_0);
    var _S270 : SurfaceLayers_0 = _S269;
    lay_film_0(&(_S270), m_8.film_1);
    o_18.layers_0 = _S270;
    return o_18;
}

fn behind_blend_0( t_9 : f32) -> f32
{
    return t_9 * 1.0000100135803223f + 9.99999997475242708e-07f;
}

fn body_left_0( absorption_4 : vec3<f32>,  length_0 : f32) -> vec3<f32>
{
    return exp(- absorption_4 * vec3<f32>(length_0));
}

fn ggx_energy_coordinates_0( n_dot_v_5 : f32,  roughness_28 : f32) -> vec2<f32>
{
    var low_0 : vec2<f32> = vec2<f32>(pow(9.9999997473787516e-05f, 0.3333333432674408f), sqrt(0.045000001788139343f));
    return (vec2<f32>(pow(clamp(n_dot_v_5, 9.9999997473787516e-05f, 1.0f), 0.3333333432674408f), sqrt(clamp(roughness_28, 0.045000001788139343f, 1.0f))) - low_0) / (vec2<f32>(1.0f) - low_0);
}

fn ggx_energy_weights_0( f_1 : f32) -> vec4<f32>
{
    var g_1 : f32 = 1.0f - f_1;
    return vec4<f32>(g_1 * g_1 * g_1, 4.0f - 6.0f * f_1 * f_1 + 3.0f * f_1 * f_1 * f_1, 4.0f - 6.0f * g_1 * g_1 + 3.0f * g_1 * g_1 * g_1, f_1 * f_1 * f_1) / vec4<f32>(6.0f);
}

const GGX_ENERGY_COEFFICIENTS_0 : array<vec2<f32>, i32(196)> = array<vec2<f32>, i32(196)>( vec2<f32>(0.037553600966930389f, 3.0516560077667236f), vec2<f32>(0.039639599621295929f, 0.65487277507781982f), vec2<f32>(0.072967797517776489f, 0.51261270046234131f), vec2<f32>(0.17118540406227112f, 0.62788808345794678f), vec2<f32>(0.30981320142745972f, 0.50604218244552612f), vec2<f32>(0.44191190600395203f, 0.40881091356277466f), vec2<f32>(0.55946820974349976f, 0.28783369064331055f), vec2<f32>(0.65159928798675537f, 0.20042069256305695f), vec2<f32>(0.70950692892074585f, 0.12844389677047729f), vec2<f32>(0.73192507028579712f, 0.082023896276950836f), vec2<f32>(0.7161983847618103f, 0.050054199993610382f), vec2<f32>(0.66943138837814331f, 0.031127000227570534f), vec2<f32>(0.59648841619491577f, 0.01862730085849762f), vec2<f32>(0.50741302967071533f, 0.012810300104320049f), vec2<f32>(-0.0093083996325731277f, -0.050965100526809692f), vec2<f32>(0.032676901668310165f, 0.88316977024078369f), vec2<f32>(0.11045809835195541f, 0.81648111343383789f), vec2<f32>(0.20676289498806f, 0.65160852670669556f), vec2<f32>(0.32054820656776428f, 0.53221142292022705f), vec2<f32>(0.4455254077911377f, 0.40326109528541565f), vec2<f32>(0.56171208620071411f, 0.2928445041179657f), vec2<f32>(0.65319478511810303f, 0.19869279861450195f), vec2<f32>(0.71095079183578491f, 0.12985430657863617f), vec2<f32>(0.7316511869430542f, 0.081501200795173645f), vec2<f32>(0.71713531017303467f, 0.050520800054073334f), vec2<f32>(0.66998302936553955f, 0.030874399468302727f), vec2<f32>(0.59695768356323242f, 0.01905369944870472f), vec2<f32>(0.50688481330871582f, 0.011363600380718708f), vec2<f32>(0.010585299693048f, 0.99188041687011719f), vec2<f32>(0.0020731999538838863f, 0.40556570887565613f), vec2<f32>(0.058628499507904053f, 0.55259382724761963f), vec2<f32>(0.16572730243206024f, 0.58792608976364136f), vec2<f32>(0.29784908890724182f, 0.50322818756103516f), vec2<f32>(0.4318917989730835f, 0.39728268980979919f), vec2<f32>(0.55288940668106079f, 0.2878929078578949f), vec2<f32>(0.64753270149230957f, 0.19779230654239655f), vec2<f32>(0.70724570751190186f, 0.12865540385246277f), vec2<f32>(0.72979277372360229f, 0.081281803548336029f), vec2<f32>(0.71553927659988403f, 0.050132200121879578f), vec2<f32>(0.66890257596969604f, 0.030810099095106125f), vec2<f32>(0.59605568647384644f, 0.018810199573636055f), vec2<f32>(0.50637918710708618f, 0.011774799786508083f), vec2<f32>(0.045746300369501114f, 1.025954008102417f), vec2<f32>(0.037434399127960205f, 0.88119810819625854f), vec2<f32>(0.044262498617172241f, 0.52496278285980225f), vec2<f32>(0.11310549825429916f, 0.46600010991096497f), vec2<f32>(0.23485749959945679f, 0.4375700056552887f), vec2<f32>(0.37963598966598511f, 0.36149460077285767f), vec2<f32>(0.51556599140167236f, 0.27323558926582336f), vec2<f32>(0.622580885887146f, 0.18986819684505463f), vec2<f32>(0.69136160612106323f, 0.12518900632858276f), vec2<f32>(0.71929609775543213f, 0.079071700572967529f), vec2<f32>(0.70917361974716187f, 0.049000799655914307f), vec2<f32>(0.66434282064437866f, 0.029954699799418449f), vec2<f32>(0.59224581718444824f, 0.018370399251580238f), vec2<f32>(0.5022997260093689f, 0.0110470000654459f), vec2<f32>(0.1206125020980835f, 0.77379542589187622f), vec2<f32>(0.12222660332918167f, 0.83616697788238525f), vec2<f32>(0.11106769740581512f, 0.74211102724075317f), vec2<f32>(0.12635010480880737f, 0.50614690780639648f), vec2<f32>(0.20402370393276215f, 0.39524701237678528f), vec2<f32>(0.32609659433364868f, 0.32315808534622192f), vec2<f32>(0.46191799640655518f, 0.24740250408649445f), vec2<f32>(0.57957160472869873f, 0.17592360079288483f), vec2<f32>(0.66025441884994507f, 0.11711639910936356f), vec2<f32>(0.69881141185760498f, 0.074622303247451782f), vec2<f32>(0.69453942775726318f, 0.046205401420593262f), vec2<f32>(0.65352827310562134f, 0.028243200853466988f), vec2<f32>(0.582955002784729f, 0.017136299982666969f), vec2<f32>(0.49382159113883972f, 0.010423099622130394f), vec2<f32>(0.26457729935646057f, 0.79617220163345337f), vec2<f32>(0.25447279214859009f, 0.71848297119140625f), vec2<f32>(0.24372699856758118f, 0.67536389827728271f), vec2<f32>(0.22911170125007629f, 0.58072292804718018f), vec2<f32>(0.24631629884243011f, 0.4128555953502655f), vec2<f32>(0.32152768969535828f, 0.3022313117980957f), vec2<f32>(0.42885839939117432f, 0.22238540649414062f), vec2<f32>(0.53810352087020874f, 0.157231405377388f), vec2<f32>(0.6227080225944519f, 0.10510919988155365f), vec2<f32>(0.66763401031494141f, 0.067231200635433197f), vec2<f32>(0.67200499773025513f, 0.041613798588514328f), vec2<f32>(0.63588422536849976f, 0.025304500013589859f), vec2<f32>(0.56762188673019409f, 0.015184500254690647f), vec2<f32>(0.47794249653816223f, 0.0090939002111554146f), vec2<f32>(0.43767940998077393f, 0.52778768539428711f), vec2<f32>(0.43497830629348755f, 0.55565857887268066f), vec2<f32>(0.42141589522361755f, 0.53836488723754883f), vec2<f32>(0.4008432924747467f, 0.49193951487541199f), vec2<f32>(0.37870550155639648f, 0.40763860940933228f), vec2<f32>(0.38813981413841248f, 0.28910300135612488f), vec2<f32>(0.44539439678192139f, 0.20043960213661194f), vec2<f32>(0.52257758378982544f, 0.13623130321502686f), vec2<f32>(0.59163397550582886f, 0.08995489776134491f), vec2<f32>(0.63798898458480835f, 0.057067699730396271f), vec2<f32>(0.64467430114746094f, 0.035208698362112045f), vec2<f32>(0.61179417371749878f, 0.021161999553442001f), vec2<f32>(0.5443912148475647f, 0.01255400013178587f), vec2<f32>(0.45556539297103882f, 0.0071943001821637154f), vec2<f32>(0.63681560754776001f, 0.37943580746650696f), vec2<f32>(0.63195270299911499f, 0.36018449068069458f), vec2<f32>(0.62122827768325806f, 0.35363009572029114f), vec2<f32>(0.59902858734130859f, 0.34027791023254395f), vec2<f32>(0.56643378734588623f, 0.30496558547019958f), vec2<f32>(0.5314096212387085f, 0.24438419938087463f), vec2<f32>(0.52357661724090576f, 0.16980840265750885f), vec2<f32>(0.5474010705947876f, 0.11221110075712204f), vec2<f32>(0.58856910467147827f, 0.071839697659015656f), vec2<f32>(0.61636549234390259f, 0.044951301068067551f), vec2<f32>(0.61752068996429443f, 0.027303200215101242f), vec2<f32>(0.58241552114486694f, 0.016233699396252632f), vec2<f32>(0.51425069570541382f, 0.0093830004334449768f), vec2<f32>(0.42317068576812744f, 0.0054049999453127384f), vec2<f32>(0.81267541646957397f, 0.17737489938735962f), vec2<f32>(0.81089460849761963f, 0.18592619895935059f), vec2<f32>(0.80203372240066528f, 0.18450069427490234f), vec2<f32>(0.78451091051101685f, 0.17923450469970703f), vec2<f32>(0.75236481428146362f, 0.17097190022468567f), vec2<f32>(0.70702672004699707f, 0.15113990008831024f), vec2<f32>(0.65327489376068115f, 0.11831910163164139f), vec2<f32>(0.62291878461837769f, 0.080542996525764465f), vec2<f32>(0.61463671922683716f, 0.051355399191379547f), vec2<f32>(0.61291992664337158f, 0.031513098627328873f), vec2<f32>(0.59584552049636841f, 0.018898999318480492f), vec2<f32>(0.5510483980178833f, 0.011001300066709518f), vec2<f32>(0.4772191047668457f, 0.0062648002058267593f), vec2<f32>(0.38401719927787781f, 0.0033825000282377005f), vec2<f32>(0.93769299983978271f, 0.067987002432346344f), vec2<f32>(0.93442130088806152f, 0.062844499945640564f), vec2<f32>(0.92932981252670288f, 0.062490198761224747f), vec2<f32>(0.91649138927459717f, 0.062854699790477753f), vec2<f32>(0.89388298988342285f, 0.061788100749254227f), vec2<f32>(0.85349130630493164f, 0.060242399573326111f), vec2<f32>(0.79553717374801636f, 0.054342899471521378f), vec2<f32>(0.72840338945388794f, 0.042959801852703094f), vec2<f32>(0.67323261499404907f, 0.029264500364661217f), vec2<f32>(0.63030177354812622f, 0.01836870051920414f), vec2<f32>(0.58399122953414917f, 0.010949400253593922f), vec2<f32>(0.5202292799949646f, 0.0063193999230861664f), vec2<f32>(0.43539279699325562f, 0.0035077000502496958f), vec2<f32>(0.33793559670448303f, 0.0019296000245958567f), vec2<f32>(0.99163192510604858f, 0.0048468997702002525f), vec2<f32>(0.99116522073745728f, 0.0079667996615171432f), vec2<f32>(0.98792862892150879f, 0.0080693000927567482f), vec2<f32>(0.98114508390426636f, 0.0078320000320672989f), vec2<f32>(0.96755552291870117f, 0.0086650997400283813f), vec2<f32>(0.94221091270446777f, 0.0096126003190875053f), vec2<f32>(0.89904522895812988f, 0.011190500110387802f), vec2<f32>(0.83300900459289551f, 0.011757499538362026f), vec2<f32>(0.75132989883422852f, 0.010313199833035469f), vec2<f32>(0.66817468404769897f, 0.0073938998393714428f), vec2<f32>(0.58449500799179077f, 0.0046966997906565666f), vec2<f32>(0.49239379167556763f, 0.0027479999698698521f), vec2<f32>(0.39069679379463196f, 0.0015397999668493867f), vec2<f32>(0.28739228844642639f, 0.00080069998512044549f), vec2<f32>(1.0003083944320679f, 0.001324899960309267f), vec2<f32>(1.0005995035171509f, -0.0010415000142529607f), vec2<f32>(0.99918842315673828f, -0.001095099956728518f), vec2<f32>(0.99662727117538452f, -0.00078689999645575881f), vec2<f32>(0.99067902565002441f, -0.00099460000637918711f), vec2<f32>(0.9789891242980957f, -0.00078649999340996146f), vec2<f32>(0.95506691932678223f, -0.00063089997274801135f), vec2<f32>(0.90853261947631836f, -4.8499998229090124e-05f), vec2<f32>(0.83005660772323608f, 0.00064739998197183013f), vec2<f32>(0.72199207544326782f, 0.0010636999504640698f), vec2<f32>(0.59814202785491943f, 0.00094429997261613607f), vec2<f32>(0.46943360567092896f, 0.00065719999838620424f), vec2<f32>(0.34491020441055298f, 0.00038939999649301171f), vec2<f32>(0.23603999614715576f, 0.00023839999630581588f), vec2<f32>(0.99982082843780518f, -0.0022625999990850687f), vec2<f32>(0.99921691417694092f, 0.00083259999519214034f), vec2<f32>(0.99951702356338501f, 0.00091000000247731805f), vec2<f32>(0.99938511848449707f, 0.00050560000818222761f), vec2<f32>(0.9986388087272644f, 0.00080109998816624284f), vec2<f32>(0.99591022729873657f, 0.00060789997223764658f), vec2<f32>(0.98590642213821411f, 0.00062870001420378685f), vec2<f32>(0.95896798372268677f, 0.00030819998937658966f), vec2<f32>(0.89731162786483765f, -5.1099999836878851e-05f), vec2<f32>(0.78470510244369507f, -0.00027940000290982425f), vec2<f32>(0.62571001052856445f, -0.00019700000120792538f), vec2<f32>(0.45251798629760742f, -0.00010209999891230837f), vec2<f32>(0.29973480105400085f, -3.3299998904112726e-05f), vec2<f32>(0.18639770150184631f, -3.4600001526996493e-05f), vec2<f32>(1.0049622058868408f, 0.0091308001428842545f), vec2<f32>(1.0013868808746338f, -0.0024170998949557543f), vec2<f32>(1.0036776065826416f, -0.0027135000564157963f), vec2<f32>(1.0048162937164307f, -0.0012006999459117651f), vec2<f32>(1.008644700050354f, -0.0023252000100910664f), vec2<f32>(1.0113898515701294f, -0.0016758999554440379f), vec2<f32>(1.0123437643051147f, -0.0019672000780701637f), vec2<f32>(0.99929207563400269f, -0.0011944000143557787f), vec2<f32>(0.95524948835372925f, -0.00035449999268166721f), vec2<f32>(0.85058838129043579f, 0.00027970000519417226f), vec2<f32>(0.6671786904335022f, 0.00011629999789875001f), vec2<f32>(0.44304949045181274f, 1.5300000086426735e-05f), vec2<f32>(0.25579911470413208f, -5.6400000175926834e-05f), vec2<f32>(0.14276920258998871f, 4.659999831346795e-05f) );
fn ggx_energy_fit_0( t_10 : vec2<f32>) -> vec2<f32>
{
    var x_10 : vec2<f32> = t_10 * vec2<f32>(11.0f) + vec2<f32>(1.0f);
    var cell_1 : vec2<f32> = clamp(floor(x_10), vec2<f32>(1.0f), vec2<f32>(11.0f));
    var _S271 : f32 = cell_1.x;
    var _S272 : vec4<f32> = ggx_energy_weights_0(x_10.x - _S271);
    var _S273 : f32 = cell_1.y;
    var _S274 : vec4<f32> = ggx_energy_weights_0(x_10.y - _S273);
    var _S275 : i32 = i32(_S271 - 1.0f) * i32(14) + i32(_S273 - 1.0f);
    var _S276 : vec2<f32> = vec2<f32>(0.0f);
    var i_3 : i32 = i32(0);
    var e_2 : vec2<f32> = _S276;
    loop
    {
        if((i_3 < i32(4)))
        {
        }
        else
        {
            break;
        }
        var j_0 : i32 = i32(0);
        var row_1 : vec2<f32> = _S276;
        loop
        {
            if((j_0 < i32(4)))
            {
            }
            else
            {
                break;
            }
            var row_2 : vec2<f32> = row_1 + GGX_ENERGY_COEFFICIENTS_0[_S275 + i_3 * i32(14) + j_0] * vec2<f32>(_S274[j_0]);
            j_0 = j_0 + i32(1);
            row_1 = row_2;
        }
        var e_3 : vec2<f32> = e_2 + row_1 * vec2<f32>(_S272[i_3]);
        i_3 = i_3 + i32(1);
        e_2 = e_3;
    }
    return e_2;
}

fn ggx_energy_0( n_dot_v_6 : f32,  roughness_29 : f32) -> vec2<f32>
{
    return ggx_energy_fit_0(ggx_energy_coordinates_0(n_dot_v_6, roughness_29));
}

fn sheen_energy_0( n_dot_v_7 : f32,  roughness_30 : f32) -> f32
{
    var u_6 : f32 = 2.0f * sqrt(clamp(n_dot_v_7, 9.9999997473787516e-05f, 1.0f)) - 1.0f;
    var _S277 : vec4<f32> = vec4<f32>((2.7000000476837158f * sqrt(clamp(roughness_30, 0.070000000298023224f, 1.0f)) - 1.7000000476837158f));
    var _S278 : f32 = u_6 * u_6;
    return exp(dot(((((vec4<f32>(0.62050002813339233f, 1.2259500026702881f, 0.1979299932718277f, -0.2125999927520752f) * _S277 + vec4<f32>(-1.1440900564193726f, -2.0266199111938477f, -1.0843700170516968f, -0.11653999984264374f)) * _S277 + vec4<f32>(0.33842000365257263f, 1.5206600427627563f, 1.5649000406265259f, 0.45194000005722046f)) * _S277 + vec4<f32>(0.027739999815821648f, -1.8876199722290039f, -1.3797199726104736f, -0.24627000093460083f)) * _S277 + vec4<f32>(0.67765998840332031f, 2.0054600238800049f, 1.4270700216293335f, 0.49434998631477356f)) * _S277 + vec4<f32>(-1.1346999406814575f, -1.7041300535202026f, -0.94463998079299927f, -0.4380899965763092f), vec4<f32>(1.0f, u_6, _S278, _S278 * u_6)));
}

fn glass_toward_0( layers_28 : ptr<function, SurfaceLayers_0>,  n_25 : vec3<f32>,  v_27 : vec3<f32>)
{
    var _S279 : f32 = max(dot(n_25, v_27), 9.9999997473787516e-05f);
    var eta_0 : f32 = 1.0f / (*layers_28).bend_0;
    var _S280 : f32 = eta_0 * eta_0;
    var beyond_0 : f32 = 1.0f - _S280 + _S280 * _S279 * _S279;
    var _S281 : vec3<f32>;
    if((beyond_0 > 0.0f))
    {
        _S281 = normalize(v_27 * vec3<f32>(eta_0) + n_25 * vec3<f32>((sqrt(beyond_0) - eta_0 * _S279)));
    }
    else
    {
        _S281 = vec3<f32>(0.0f);
    }
    (*layers_28).through_0 = _S281;
    return;
}

fn stretched_alpha_0( roughness_31 : f32,  strength_1 : f32) -> vec2<f32>
{
    var _S282 : f32 = max(roughness_31, 0.045000001788139343f);
    var across_8 : f32 = _S282 * _S282;
    return vec2<f32>(mix(across_8, 1.0f, strength_1 * strength_1), across_8);
}

fn sample_ggx_visible_normal_0( v_28 : vec3<f32>,  alpha_11 : f32,  u_7 : vec2<f32>) -> vec3<f32>
{
    var vh_0 : vec3<f32> = normalize(vec3<f32>(alpha_11 * v_28.x, alpha_11 * v_28.y, v_28.z));
    var _S283 : f32 = vh_0.x;
    var _S284 : f32 = vh_0.y;
    var length_squared_0 : f32 = _S283 * _S283 + _S284 * _S284;
    var t1_2 : vec3<f32>;
    if((length_squared_0 > 0.0f))
    {
        t1_2 = vec3<f32>(- _S284, _S283, 0.0f) / vec3<f32>(sqrt(length_squared_0));
    }
    else
    {
        t1_2 = vec3<f32>(1.0f, 0.0f, 0.0f);
    }
    var r_3 : f32 = sqrt(u_7.x);
    var phi_0 : f32 = 6.2831854820251465f * u_7.y;
    var p1_3 : f32 = r_3 * cos(phi_0);
    var s_15 : f32 = 0.5f * (1.0f + vh_0.z);
    var _S285 : f32 = 1.0f - p1_3 * p1_3;
    var p2_3 : f32 = (1.0f - s_15) * sqrt(max(_S285, 0.0f)) + s_15 * (r_3 * sin(phi_0));
    var nh_0 : vec3<f32> = vec3<f32>(p1_3) * t1_2 + vec3<f32>(p2_3) * cross(vh_0, t1_2) + vec3<f32>(sqrt(max(_S285 - p2_3 * p2_3, 0.0f))) * vh_0;
    return normalize(vec3<f32>(alpha_11 * nh_0.x, alpha_11 * nh_0.y, max(nh_0.z, 9.99999997475242708e-07f)));
}

fn stretched_normal_0( v_29 : vec3<f32>,  alpha_12 : vec2<f32>,  u_8 : vec2<f32>) -> vec3<f32>
{
    var h_9 : vec3<f32> = sample_ggx_visible_normal_0(normalize(vec3<f32>(alpha_12 * v_29.xy, v_29.z)), 1.0f, u_8);
    return normalize(vec3<f32>(alpha_12 * h_9.xy, h_9.z));
}

fn stretched_energy_0( v_30 : vec3<f32>,  alpha_13 : vec2<f32>) -> vec2<f32>
{
    var view_0 : vec3<f32> = vec3<f32>(v_30.xy, max(v_30.z, 9.9999997473787516e-05f));
    var _S286 : vec2<f32> = vec2<f32>(0.0f);
    var i_4 : u32 = u32(0);
    var kept_2 : vec2<f32> = _S286;
    loop
    {
        if((i_4 < u32(32)))
        {
        }
        else
        {
            break;
        }
        var _S287 : f32 = f32(i_4);
        var h_10 : vec3<f32> = stretched_normal_0(view_0, alpha_13, vec2<f32>((_S287 + 0.5f) / 32.0f, fract(_S287 * 0.6180340051651001f + 0.90625f)));
        var v_dot_h_0 : f32 = dot(view_0, h_10);
        var l_20 : vec3<f32> = vec3<f32>((2.0f * v_dot_h_0)) * h_10 - view_0;
        if(((l_20.z) <= 0.0f))
        {
            i_4 = i_4 + u32(1);
            continue;
        }
        var grazing_0 : f32 = pow(clamp(1.0f - v_dot_h_0, 0.0f, 1.0f), 5.0f);
        kept_2 = kept_2 + vec2<f32>(stretched_masking_0(l_20, alpha_13, true)) * vec2<f32>(1.0f - grazing_0, grazing_0);
        i_4 = i_4 + u32(1);
    }
    var aside_4 : vec2<f32> = alpha_13 * view_0.xy;
    var _S288 : f32 = view_0.z;
    return kept_2 * vec2<f32>((stretched_masking_0(view_0, alpha_13, true) / (2.0f * _S288 / (_S288 + sqrt(dot(aside_4, aside_4) + _S288 * _S288)) * 32.0f)));
}

fn layers_toward_0( layers_29 : ptr<function, SurfaceLayers_0>,  n_26 : vec3<f32>,  v_31 : vec3<f32>,  roughness_32 : f32) -> vec2<f32>
{
    if((((*layers_29).coat_0) > 0.0f))
    {
        if(((dot((*layers_29).coat_normal_0, v_31)) < 9.9999997473787516e-05f))
        {
            (*layers_29).coat_normal_0 = n_26;
        }
        (*layers_29).coat_energy_0 = ggx_energy_0(dot((*layers_29).coat_normal_0, v_31), (*layers_29).coat_roughness_0);
    }
    if(has_sheen_0((*layers_29)))
    {
        (*layers_29).sheen_seen_0 = sheen_energy_0(dot(n_26, v_31), (*layers_29).sheen_roughness_0);
    }
    if((((*layers_29).transmission_0) > 0.0f))
    {
        glass_toward_0(&((*layers_29)), n_26, v_31);
    }
    if((((*layers_29).anisotropy_0) > 0.0f))
    {
        var stretch_4 : vec3<f32> = (*layers_29).stretch_0 - n_26 * vec3<f32>(dot(n_26, (*layers_29).stretch_0));
        if(((dot(stretch_4, stretch_4)) < 9.9999997473787516e-05f))
        {
            (*layers_29).anisotropy_0 = 0.0f;
        }
        else
        {
            var _S289 : vec3<f32> = normalize(stretch_4);
            (*layers_29).stretch_0 = _S289;
            var _S290 : vec2<f32> = stretched_alpha_0(roughness_32, (*layers_29).anisotropy_0);
            (*layers_29).stretch_alpha_0 = _S290;
            return stretched_energy_0(stretched_frame_0(n_26, _S289, v_31), _S290);
        }
    }
    return ggx_energy_0(dot(n_26, v_31), roughness_32);
}

fn film_colour_0( way_0 : f32,  shift_0 : vec3<f32>) -> vec3<f32>
{
    var turn_1 : f32 = 6.28318508333336467e-09f * way_0;
    var squared_1 : f32 = turn_1 * turn_1;
    var _S291 : vec3<f32> = cos(vec3<f32>(1.681e+06f, 1.7953e+06f, 2.2084e+06f) * vec3<f32>(turn_1) + shift_0) * exp(vec3<f32>(-4.327799808e+09f, -9.304599552e+09f, -6.612100096e+09f) * vec3<f32>(squared_1));
    var xyz_0 : vec3<f32> = _S291;
    xyz_0[i32(0)] = 0.84620201587677002f * _S291.x + 0.15379799902439117f * cos(2.2399e+06f * turn_1 + shift_0.x) * exp(-4.528200192e+09f * squared_1);
    return vec3<f32>(dot(vec3<f32>(2.689655065536499f, -1.2758619785308838f, -0.41379299759864807f), xyz_0), dot(vec3<f32>(-1.0221079587936401f, 1.9782869815826416f, 0.043820999562740326f), xyz_0), dot(vec3<f32>(0.061223998665809631f, -0.22449000179767609f, 1.1632659435272217f), xyz_0));
}

fn film_mirrors_0( base_5 : vec3<f32>,  ior_0 : f32,  thickness_2 : f32,  cosine_2 : f32) -> vec3<f32>
{
    var index_9 : f32 = mix(1.0f, ior_0, smoothstep(0.0f, 0.029999999329447746f, thickness_2));
    var inside_0 : f32 = sqrt(1.0f - (1.0f - cosine_2 * cosine_2) / (index_9 * index_9));
    var face_2 : f32 = (index_9 - 1.0f) / (index_9 + 1.0f);
    var front_2 : f32 = fresnel_schlick_0(cosine_2, vec4<f32>(vec3<f32>((face_2 * face_2)), 1.0f)).x;
    var _S292 : vec3<f32> = vec3<f32>(0.99989998340606689f);
    var root_1 : vec3<f32> = sqrt(clamp(base_5, vec3<f32>(0.0f), _S292));
    var _S293 : vec3<f32> = vec3<f32>(1.0f);
    var below_2 : vec3<f32> = (_S293 + root_1) / (_S293 - root_1);
    var _S294 : vec3<f32> = vec3<f32>(index_9);
    var step_2 : vec3<f32> = (below_2 - _S294) / (below_2 + _S294);
    var back_0 : vec3<f32> = fresnel_schlick_0(inside_0, vec4<f32>(step_2 * step_2, 1.0f));
    var shift_1 : vec3<f32> = vec3<f32>(3.1415927410125732f) * (_S293 + vec3<f32>((below_2 < _S294)));
    var _S295 : vec3<f32> = vec3<f32>(front_2);
    var _S296 : vec3<f32> = min(_S295 * back_0, _S292);
    var _S297 : f32 = 1.0f - front_2;
    var again_0 : vec3<f32> = vec3<f32>((_S297 * _S297)) * back_0 / (_S293 - _S296);
    var way_1 : f32 = 2.0f * index_9 * thickness_2 * inside_0;
    var _S298 : vec3<f32> = vec3<f32>(2.0f);
    var _S299 : vec3<f32> = sqrt(_S296);
    var swing_0 : vec3<f32> = _S298 * (again_0 - vec3<f32>(_S297)) * _S299;
    return saturate(_S295 + again_0 + swing_0 * film_colour_0(way_1, shift_1) + swing_0 * _S299 * film_colour_0(2.0f * way_1, _S298 * shift_1));
}

fn film_toward_0( layers_30 : ptr<function, SurfaceLayers_0>,  reflectance_19 : vec4<f32>,  n_27 : vec3<f32>,  v_32 : vec3<f32>)
{
    if((((*layers_30).film_0) <= 0.0f))
    {
        return;
    }
    var inside_1 : bool;
    if((((*layers_30).transmission_0) > 0.0f))
    {
        inside_1 = (((*layers_30).bend_0) < 1.0f);
    }
    else
    {
        inside_1 = false;
    }
    var cosine_3 : f32;
    if(inside_1)
    {
        cosine_3 = dot(n_27, (*layers_30).through_0);
    }
    else
    {
        cosine_3 = clamp(dot(n_27, v_32), 0.0099999997764825821f, 1.0f);
    }
    var mirrored_2 : vec3<f32>;
    if((cosine_3 > 0.0f))
    {
        mirrored_2 = film_mirrors_0(reflectance_19.xyz, (*layers_30).film_ior_0, (*layers_30).film_thickness_0, cosine_3);
    }
    else
    {
        mirrored_2 = vec3<f32>(1.0f);
    }
    var grazing_1 : f32;
    if(inside_1)
    {
        grazing_1 = 0.0f;
    }
    else
    {
        grazing_1 = pow(1.0f - cosine_3, 5.0f);
    }
    var facing_0 : vec3<f32> = saturate((mirrored_2 - vec3<f32>(grazing_1)) / vec3<f32>((1.0f - grazing_1)));
    if(inside_1)
    {
        cosine_3 = max(facing_0.x, max(facing_0.y, facing_0.z));
    }
    else
    {
        cosine_3 = 1.0f;
    }
    (*layers_30).film_seen_0 = vec4<f32>(facing_0, cosine_3);
    return;
}

fn dielectric_seen_0( dielectric_4 : vec4<f32>,  layers_31 : SurfaceLayers_0,  n_28 : vec3<f32>) -> vec4<f32>
{
    var _S300 : bool;
    if(((layers_31.transmission_0) <= 0.0f))
    {
        _S300 = true;
    }
    else
    {
        _S300 = ((layers_31.bend_0) >= 1.0f);
    }
    if(_S300)
    {
        return dielectric_4;
    }
    var outside_0 : f32 = dot(n_28, layers_31.through_0);
    if((outside_0 <= 0.0f))
    {
        return vec4<f32>(1.0f);
    }
    var mirrored_3 : vec3<f32> = fresnel_schlick_0(outside_0, dielectric_4);
    return vec4<f32>(mirrored_3, max(mirrored_3.x, max(mirrored_3.y, mirrored_3.z)));
}

fn denoise_on_plane_0( centre_1 : vec3<f32>,  position_13 : vec3<f32>,  normal_13 : vec3<f32>,  distance_6 : f32) -> bool
{
    return ((abs(dot(normal_13, centre_1 - position_13))) <= (0.0099999997764825821f * distance_6));
}

fn layered_albedo_0( below_3 : vec3<f32>,  layers_32 : SurfaceLayers_0) -> vec3<f32>
{
    return below_3 * vec3<f32>(layers_transmission_0(layers_32)) + sheen_albedo_0(layers_32) * vec3<f32>(coat_transmission_0(layers_32)) + vec3<f32>(coat_albedo_0(layers_32));
}

fn denoise_albedo_0( albedo_19 : vec3<f32>,  metallic_18 : f32,  reflectance_20 : vec3<f32>,  fog_left_0 : vec3<f32>) -> vec3<f32>
{
    var _S301 : vec3<f32> = vec3<f32>(1.0f);
    return mix(_S301, clamp(albedo_19 * vec3<f32>((1.0f - metallic_18)) + reflectance_20, vec3<f32>(0.019999999552965164f), _S301), fog_left_0);
}

fn cosine_direction_0( n_29 : vec3<f32>,  u_9 : vec2<f32>) -> vec3<f32>
{
    var theta_0 : f32 = 6.2831854820251465f * u_9.x;
    var z_0 : f32 = 2.0f * u_9.y - 1.0f;
    var r_4 : f32 = sqrt(max(1.0f - z_0 * z_0, 0.0f));
    var direction_16 : vec3<f32> = n_29 + vec3<f32>(r_4 * cos(theta_0), r_4 * sin(theta_0), z_0);
    var _S302 : vec3<f32>;
    if(((dot(direction_16, direction_16)) < 9.99999993922529029e-09f))
    {
        _S302 = n_29;
    }
    else
    {
        _S302 = direction_16;
    }
    return _S302;
}

fn sample_bounce_0( n_30 : vec3<f32>,  face_normal_4 : vec3<f32>,  v_33 : vec3<f32>,  albedo_20 : vec3<f32>,  metallic_19 : f32,  roughness_33 : f32,  reflectance_21 : vec4<f32>,  energy_22 : vec2<f32>,  rng_9 : ptr<function, PathRng_0>) -> Bounce_0
{
    var specular_2 : f32 = specular_lobe_probability_0(albedo_20, metallic_19, reflectance_21, max(dot(n_30, v_33), 9.9999997473787516e-05f));
    var alpha_14 : f32 = roughness_33 * roughness_33;
    var t_11 : vec3<f32>;
    var b_9 : vec3<f32>;
    orthonormal_basis_0(n_30, &(t_11), &(b_9));
    var _S303 : vec2<f32> = rng_next_pair_0(&((*rng_9)));
    var u_10 : vec2<f32> = _S303;
    var glossy_0 : bool = ((_S303.x) < specular_2);
    var _S304 : f32;
    if(glossy_0)
    {
        _S304 = u_10.x / specular_2;
    }
    else
    {
        _S304 = (u_10.x - specular_2) / (1.0f - specular_2);
    }
    u_10[i32(0)] = _S304;
    var direction_17 : vec3<f32>;
    if(glossy_0)
    {
        var h_11 : vec3<f32> = sample_ggx_visible_normal_0(vec3<f32>(dot(v_33, t_11), dot(v_33, b_9), dot(v_33, n_30)), alpha_14, u_10);
        direction_17 = reflect(- v_33, vec3<f32>(h_11.x) * t_11 + vec3<f32>(h_11.y) * b_9 + vec3<f32>(h_11.z) * n_30);
    }
    else
    {
        direction_17 = cosine_direction_0(n_30, u_10);
    }
    return bounce_towards_0(direction_17, n_30, face_normal_4, v_33, albedo_20, metallic_19, roughness_33, reflectance_21, energy_22);
}

fn mirrored_direction_0( n_31 : vec3<f32>,  v_34 : vec3<f32>,  alpha_15 : f32,  u_11 : vec2<f32>) -> vec3<f32>
{
    var t_12 : vec3<f32>;
    var b_10 : vec3<f32>;
    orthonormal_basis_0(n_31, &(t_12), &(b_10));
    var h_12 : vec3<f32> = sample_ggx_visible_normal_0(vec3<f32>(dot(v_34, t_12), dot(v_34, b_10), dot(v_34, n_31)), alpha_15, u_11);
    return normalize(reflect(- v_34, vec3<f32>(h_12.x) * t_12 + vec3<f32>(h_12.y) * b_10 + vec3<f32>(h_12.z) * n_31));
}

fn through_direction_0( n_32 : vec3<f32>,  layers_33 : SurfaceLayers_0,  u_12 : vec2<f32>) -> vec3<f32>
{
    var _S305 : bool;
    if(((layers_33.through_alpha_0) <= 0.0f))
    {
        _S305 = true;
    }
    else
    {
        var _S306 : vec3<f32> = layers_33.through_0;
        _S305 = ((dot(_S306, _S306)) <= 0.0f);
    }
    if(_S305)
    {
        return - layers_33.through_0;
    }
    var mirrored_4 : vec3<f32> = mirrored_direction_0(n_32, layers_33.through_0, layers_33.through_alpha_0, u_12);
    return mirrored_4 - n_32 * vec3<f32>((2.0f * max(dot(n_32, mirrored_4), 0.0f)));
}

fn base_direction_0( n_33 : vec3<f32>,  v_35 : vec3<f32>,  roughness_34 : f32,  layers_34 : SurfaceLayers_0,  u_13 : vec2<f32>) -> vec3<f32>
{
    if(((layers_34.anisotropy_0) <= 0.0f))
    {
        return mirrored_direction_0(n_33, v_35, roughness_34 * roughness_34, u_13);
    }
    var h_13 : vec3<f32> = stretched_normal_0(stretched_frame_0(n_33, layers_34.stretch_0, v_35), layers_34.stretch_alpha_0, u_13);
    return normalize(reflect(- v_35, vec3<f32>(h_13.x) * layers_34.stretch_0 + vec3<f32>(h_13.y) * cross(n_33, layers_34.stretch_0) + vec3<f32>(h_13.z) * n_33));
}

fn scattered_direction_0( n_34 : vec3<f32>,  u_14 : vec2<f32>) -> vec3<f32>
{
    var theta_1 : f32 = 6.2831854820251465f * u_14.x;
    var z_1 : f32 = 2.0f * u_14.y - 1.0f;
    var r_5 : f32 = sqrt(max(1.0f - z_1 * z_1, 0.0f));
    var direction_18 : vec3<f32> = n_34 + vec3<f32>(r_5 * cos(theta_1), r_5 * sin(theta_1), z_1);
    var _S307 : vec3<f32>;
    if(((dot(direction_18, direction_18)) < 9.99999993922529029e-09f))
    {
        _S307 = n_34;
    }
    else
    {
        _S307 = direction_18;
    }
    return normalize(_S307);
}

fn even_direction_0( n_35 : vec3<f32>,  u_15 : vec2<f32>) -> vec3<f32>
{
    var t_13 : vec3<f32>;
    var b_11 : vec3<f32>;
    orthonormal_basis_0(n_35, &(t_13), &(b_11));
    var phi_1 : f32 = 6.2831854820251465f * u_15.x;
    var _S308 : f32 = u_15.y;
    var across_9 : f32 = sqrt(max(1.0f - _S308 * _S308, 0.0f));
    return normalize(vec3<f32>((across_9 * cos(phi_1))) * t_13 + vec3<f32>((across_9 * sin(phi_1))) * b_11 + vec3<f32>(_S308) * n_35);
}

fn layered_bounce_0( n_36 : vec3<f32>,  face_normal_5 : vec3<f32>,  v_36 : vec3<f32>,  albedo_21 : vec3<f32>,  metallic_20 : f32,  roughness_35 : f32,  reflectance_22 : vec4<f32>,  energy_23 : vec2<f32>,  layers_35 : SurfaceLayers_0,  rng_10 : ptr<function, PathRng_0>) -> Bounce_0
{
    if(!has_layers_0(layers_35))
    {
        var _S309 : Bounce_0 = sample_bounce_0(n_36, face_normal_5, v_36, albedo_21, metallic_20, roughness_35, reflectance_22, energy_23, &((*rng_10)));
        return _S309;
    }
    var chances_3 : vec4<f32> = layered_chances_0(albedo_21, metallic_20, reflectance_22, energy_23, layers_35);
    var u_16 : vec2<f32> = rng_next_pair_0(&((*rng_10)));
    var _S310 : f32 = chances_3.x;
    var _S311 : f32 = chances_3.y;
    var glossy_1 : f32 = _S310 + _S311;
    var through_3 : f32 = through_chance_0(chances_3, layers_35);
    var _S312 : bool;
    if((through_3 > 0.0f))
    {
        _S312 = ((u_16.x) >= (1.0f - through_3));
    }
    else
    {
        _S312 = false;
    }
    var direction_19 : vec3<f32>;
    if(_S312)
    {
        var direction_20 : vec3<f32> = through_direction_0(n_36, layers_35, vec2<f32>(saturate((u_16.x - 1.0f + through_3) / through_3), u_16.y));
        if(((layers_35.through_alpha_0) <= 0.0f))
        {
            var clear_0 : Bounce_0;
            clear_0.direction_1 = direction_20;
            clear_0.pdf_1 = 9.99999995904e+11f;
            var _S313 : vec3<f32> = through_share_0(albedo_21, metallic_20, reflectance_22, energy_23, layers_35) * vec3<f32>((layers_transmission_0(layers_35) / through_3));
            var _S314 : f32;
            if(((dot(face_normal_5, direction_20)) < 0.0f))
            {
                _S314 = 1.0f;
            }
            else
            {
                _S314 = 0.0f;
            }
            clear_0.weight_0 = _S313 * vec3<f32>(_S314);
            return clear_0;
        }
        direction_19 = direction_20;
    }
    else
    {
        var _S315 : f32 = u_16.x;
        if((_S315 < _S310))
        {
            var _S316 : f32 = layers_35.coat_roughness_0;
            direction_19 = mirrored_direction_0(layers_35.coat_normal_0, v_36, _S316 * _S316, vec2<f32>(_S315 / _S310, u_16.y));
        }
        else
        {
            if((_S315 < glossy_1))
            {
                direction_19 = base_direction_0(n_36, v_36, roughness_35, layers_35, vec2<f32>((_S315 - _S310) / _S311, u_16.y));
            }
            else
            {
                var _S317 : f32 = chances_3.z;
                if((_S315 < (glossy_1 + _S317)))
                {
                    _S312 = true;
                }
                else
                {
                    _S312 = ((chances_3.w) <= 0.0f);
                }
                if(_S312)
                {
                    direction_19 = scattered_direction_0(n_36, vec2<f32>(saturate((_S315 - glossy_1) / max(_S317, 9.99999997475242708e-07f)), u_16.y));
                }
                else
                {
                    direction_19 = even_direction_0(n_36, vec2<f32>(saturate((_S315 - glossy_1 - _S317) / chances_3.w), u_16.y));
                }
            }
        }
    }
    return layered_towards_0(direction_19, n_36, face_normal_5, v_36, albedo_21, metallic_20, roughness_35, reflectance_22, energy_23, layers_35);
}

fn bounced_cone_0( cone_4 : RayCone_0,  t_14 : f32,  pdf_6 : f32) -> RayCone_0
{
    var next_0 : RayCone_0;
    next_0.width_0 = cone_4.width_0 + cone_4.spread_1 * t_14;
    next_0.spread_1 = cone_4.spread_1 + 0.25f / sqrt(3.1415927410125732f * max(pdf_6, 9.9999997473787516e-05f));
    return next_0;
}

fn trace_path_0( camera_0 : TracedSegment_0,  max_bounces_0 : u32,  rng_11 : ptr<function, PathRng_0>,  depth_1 : ptr<function, PathDepth_0>) -> vec3<f32>
{
    var probing_0 : bool = (*depth_1).wanted_0;
    var ray_10 : TracedSegment_0;
    var _S318 : TracedSegment_0;
    if((*depth_1).wanted_0)
    {
        _S318 = (*depth_1).ray_6;
    }
    else
    {
        _S318 = camera_0;
    }
    ray_10 = _S318;
    var _S319 : vec3<f32> = vec3<f32>(1.0f);
    var throughput_2 : vec3<f32> = _S319;
    var _S320 : vec3<f32> = vec3<f32>(0.0f);
    var probing_1 : bool = probing_0;
    var medium_0 : vec3<f32> = _S320;
    var looking_0 : bool = true;
    var bounce_pdf_0 : f32 = 0.0f;
    var bounce_3 : u32 = u32(0);
    var radiance_9 : vec3<f32> = _S320;
    loop
    {
        var _S321 : bool;
        if(probing_1)
        {
            _S321 = true;
        }
        else
        {
            _S321 = (bounce_3 < max_bounces_0);
        }
        if(_S321)
        {
        }
        else
        {
            break;
        }
        var _S322 : bool = !probing_1;
        var _S323 : bool;
        if(_S322)
        {
            var _S324 : bool = russian_roulette_survives_0(bounce_3, &(throughput_2), &((*rng_11)));
            _S323 = !_S324;
        }
        else
        {
            _S323 = false;
        }
        if(_S323)
        {
            break;
        }
        if(_S322)
        {
            ray_10.blends_3 = blend_choice_0((*rng_11), u32(0));
        }
        var s_16 : TracedSurface_0;
        var _S325 : TracedSegment_0 = ray_10;
        var ray_11 : TraceRay_0;
        ray_11.origin_0 = _S325.origin_8;
        ray_11.tmin_0 = _S325.tmin_2;
        ray_11.direction_8 = _S325.direction_14;
        ray_11.tmax_0 = _S325.tmax_3;
        ray_11.blends_1 = _S325.blends_3;
        var _S326 : TraceRay_0 = ray_11;
        var hit_6 : TraceHit_0 = trace_closest_0(ray_11);
        var found_0 : bool = (hit_6.instance_0) != u32(4294967295);
        var _S327 : TracedSurface_0;
        if(found_0)
        {
            _S327 = shade_hit_0(_S326, hit_6, _S325.cone_0);
        }
        else
        {
            var _S328 : vec4<f32> = vec4<f32>(0.0f);
            var _S329 : vec2<f32> = vec2<f32>(0.0f);
            _S327 = TracedSurface_x24init_0(_S320, _S320, _S320, _S320, _S320, 0.0f, _S328, 0.0f, 0.0f, 0.0f, false, SurfaceLayers_x24init_0(0.0f, 0.0f, _S320, _S329, _S320, 0.0f, 0.0f, 0.0f, _S320, _S329, 0.0f, 0.0f, 0.0f, 0.0f, _S320, _S320, 0.0f, 0.0f, 0.0f, _S328));
        }
        s_16 = _S327;
        var _S330 : bool;
        if(probing_1)
        {
            _S330 = found_0;
        }
        else
        {
            _S330 = false;
        }
        var _S331 : bool;
        if(_S330)
        {
            _S331 = ((s_16.layers_0.transmission_0) > 0.0f);
        }
        else
        {
            _S331 = false;
        }
        if(_S331)
        {
            ray_10.tmin_2 = behind_blend_0(distance(ray_10.origin_8, s_16.position_0));
            continue;
        }
        if(probing_1)
        {
            (*depth_1).hit_3 = found_0;
            (*depth_1).position_11 = s_16.position_0;
            ray_10 = camera_0;
            probing_1 = false;
            continue;
        }
        if(((traceFrame_0.furnace_0.w) > 0.5f))
        {
            s_16 = furnace_surface_0(s_16);
        }
        var _S332 : PathFog_0 = no_path_fog_0();
        var _S333 : bool = bounce_3 == u32(0);
        var fog_10 : PathFog_0;
        if(_S333)
        {
            var _S334 : PathFog_0 = path_fog_0(ray_10.direction_14, found_0, s_16.position_0, &((*rng_11)));
            fog_10 = _S334;
        }
        else
        {
            fog_10 = _S332;
        }
        var radiance_10 : vec3<f32> = radiance_9 + fog_10.sky_2;
        var _S335 : PathFog_0 = fog_10;
        throughput_2 = throughput_2 * fog_10.left_0;
        if(found_0)
        {
            throughput_2 = throughput_2 * body_left_0(medium_0, distance(ray_10.origin_8, s_16.position_0));
        }
        var _S336 : bool = !found_0;
        var ends_0 : bool;
        if(_S336)
        {
            ends_0 = true;
        }
        else
        {
            ends_0 = s_16.unlit_0;
        }
        var v_37 : vec3<f32> = - ray_10.direction_14;
        if(((dot(s_16.normal_0, v_37)) < 9.9999997473787516e-05f))
        {
            s_16.normal_0 = s_16.face_normal_0;
        }
        var layers_36 : SurfaceLayers_0 = s_16.layers_0;
        var energy_24 : vec2<f32> = layers_toward_0(&(layers_36), s_16.normal_0, v_37, s_16.roughness_0);
        film_toward_0(&(layers_36), surface_reflectance_0(s_16.albedo_0, s_16.metallic_0, s_16.dielectric_0), s_16.normal_0, v_37);
        s_16.layers_0 = layers_36;
        s_16.dielectric_0 = dielectric_seen_0(s_16.dielectric_0, layers_36, s_16.normal_0);
        var _S337 : vec3<f32>;
        if(s_16.unlit_0)
        {
            _S337 = s_16.albedo_0;
        }
        else
        {
            _S337 = s_16.emissive_0 * vec3<f32>(coat_transmission_0(layers_36));
        }
        var own_0 : vec3<f32>;
        if(_S336)
        {
            var _S338 : vec3<f32> = ray_10.origin_8;
            var _S339 : vec3<f32> = ray_10.direction_14;
            var _S340 : u32;
            if(looking_0)
            {
                _S340 = u32(0);
            }
            else
            {
                _S340 = bounce_3;
            }
            var _S341 : vec3<f32> = path_miss_0(_S338, _S339, _S340, bounce_pdf_0);
            own_0 = _S341;
        }
        else
        {
            own_0 = _S337;
        }
        var _S342 : bool;
        var shared_0 : bool;
        if(_S333)
        {
            if(found_0)
            {
                _S342 = (*depth_1).hit_3;
            }
            else
            {
                _S342 = false;
            }
            if(_S342)
            {
                shared_0 = denoise_on_plane_0((*depth_1).position_11, s_16.position_0, s_16.face_normal_0, distance((*depth_1).position_11, ray_10.origin_8));
            }
            else
            {
                shared_0 = false;
            }
            var _S343 : vec3<f32>;
            if(shared_0)
            {
                _S343 = s_16.normal_0;
            }
            else
            {
                _S343 = _S320;
            }
            (*depth_1).normal_4 = _S343;
            var mirrored_5 : vec3<f32> = layered_albedo_0(hit_reflectance_0(s_16).xyz, layers_36);
            var scattered_0 : vec3<f32> = s_16.albedo_0 * vec3<f32>(layers_transmission_0(layers_36));
            var _S344 : vec3<f32>;
            if(ends_0)
            {
                _S344 = _S319;
            }
            else
            {
                _S344 = denoise_albedo_0(scattered_0, s_16.metallic_0, mirrored_5, _S335.left_0);
            }
            (*depth_1).albedo_18 = _S344;
        }
        var _S345 : vec3<f32> = throughput_2 * own_0;
        var _S346 : u32 = bounce_3 + u32(1);
        var _S347 : vec3<f32> = next_event_0(s_16, !ends_0, (_S346 < max_bounces_0), v_37, energy_24, throughput_2, fog_10, &((*rng_11)));
        var radiance_11 : vec3<f32> = radiance_10 + (_S345 + _S347);
        if(ends_0)
        {
            radiance_9 = radiance_11;
            break;
        }
        var next_1 : Bounce_0 = layered_bounce_0(s_16.normal_0, s_16.face_normal_0, v_37, s_16.albedo_0, s_16.metallic_0, s_16.roughness_0, hit_reflectance_0(s_16), energy_24, layers_36, &((*rng_11)));
        if((all(((next_1.weight_0) == _S320))))
        {
            radiance_9 = radiance_11;
            break;
        }
        throughput_2 = throughput_2 * next_1.weight_0;
        var through_4 : bool = goes_through_0(layers_36, s_16.normal_0, next_1.direction_1);
        if(through_4)
        {
            _S342 = ((layers_36.thickness_0) > 0.0f);
        }
        else
        {
            _S342 = false;
        }
        if(_S342)
        {
            medium_0 = layers_36.absorption_0;
        }
        if(looking_0)
        {
            shared_0 = through_4;
        }
        else
        {
            shared_0 = false;
        }
        if(shared_0)
        {
            looking_0 = ((next_1.pdf_1) >= 9.99999995904e+11f);
        }
        else
        {
            looking_0 = false;
        }
        ray_10.cone_0 = bounced_cone_0(ray_10.cone_0, distance(ray_10.origin_8, s_16.position_0), next_1.pdf_1);
        ray_10.origin_8 = ray_start_0(s_16, next_1.direction_1);
        ray_10.tmin_2 = 0.0010000000474974513f;
        ray_10.direction_14 = next_1.direction_1;
        ray_10.tmax_3 = 10000.0f;
        bounce_pdf_0 = next_1.pdf_1;
        bounce_3 = _S346;
        radiance_9 = radiance_11;
    }
    return radiance_9;
}

fn through_far_air_0( fog_11 : Fog_0,  color_2 : vec3<f32>,  position_14 : vec3<f32>) -> vec3<f32>
{
    if(((fog_11.far_takes_1.x) <= 0.0f))
    {
        return color_2;
    }
    var way_2 : vec3<f32> = position_14 - fog_11.eye_1;
    var distance_7 : f32 = length(way_2);
    var left_2 : vec3<f32> = far_air_left_0(fog_11, distance_7);
    return hdr_safe_0(color_2 * left_2 + far_air_light_0(fog_11, way_2 / vec3<f32>(distance_7)) * (vec3<f32>(1.0f) - left_2));
}

fn fog_place_0( fog_12 : Fog_0,  position_15 : vec3<f32>) -> vec3<f32>
{
    var way_3 : vec3<f32> = position_15 - fog_12.eye_1;
    var depth_2 : f32 = dot(way_3, fog_12.axis_1);
    var aside_5 : vec3<f32> = way_3 / vec3<f32>(depth_2) - fog_12.corner_1;
    return vec3<f32>(dot(aside_5, fog_12.across_2.xyz) * fog_12.across_2.w, dot(aside_5, fog_12.down_2.xyz) * fog_12.down_2.w, log(1.0f + (exp(3.0f) - 1.0f) * saturate(depth_2 / max(fog_12.reach_0, 9.99999997475242708e-07f))) / 3.0f * 0.9921875f);
}

fn TracerFogVolume_sunlit_0( place_4 : vec3<f32>) -> f32
{
    return (textureSampleLevel((tracerFogVolume_0), (tracerIblSampler_0), (place_4), (0.0f))).x;
}

fn fogged_0( fog_13 : Fog_0,  color_3 : vec3<f32>,  position_16 : vec3<f32>) -> vec3<f32>
{
    if(((fog_13.density_0) <= 0.0f))
    {
        return color_3;
    }
    var way_4 : vec3<f32> = position_16 - fog_13.eye_1;
    var distance_8 : f32 = length(way_4);
    var dir_17 : vec3<f32> = way_4 / vec3<f32>(distance_8);
    var _S348 : f32 = dir_17.y;
    var left_3 : f32 = exp(- fog_optical_depth_0(fog_13, _S348, distance_8));
    var sunlit_0 : f32;
    var left_within_0 : f32;
    if(((fog_13.reach_0) > 0.0f))
    {
        var _S349 : f32 = exp(- fog_optical_depth_0(fog_13, _S348, distance_8 * min(fog_13.reach_0 / dot(way_4, fog_13.axis_1), 1.0f)));
        sunlit_0 = TracerFogVolume_sunlit_0(fog_place_0(fog_13, position_16));
        left_within_0 = _S349;
    }
    else
    {
        sunlit_0 = 1.0f;
        left_within_0 = 1.0f;
    }
    return hdr_safe_0(color_3 * vec3<f32>(left_3) + fog_13.sky_4 * vec3<f32>((1.0f - left_3)) + fog_glow_0(fog_13, dir_17) * vec3<f32>((sunlit_0 * (1.0f - left_within_0) + left_within_0 - left_3)));
}

fn seen_at_0( fog_14 : Fog_0,  color_4 : vec3<f32>,  position_17 : vec3<f32>) -> vec3<f32>
{
    return fogged_0(fog_14, through_far_air_0(fog_14, color_4, position_17), position_17);
}

fn stretched_mirror_normal_0( n_37 : vec3<f32>,  v_38 : vec3<f32>,  stretch_5 : vec3<f32>,  roughness_36 : f32,  strength_2 : f32) -> vec3<f32>
{
    var across_10 : vec3<f32> = cross(n_37, stretch_5);
    var band_0 : vec3<f32> = v_38 - across_10 * vec3<f32>(dot(across_10, v_38));
    if(((dot(band_0, band_0)) < 9.9999997473787516e-05f))
    {
        return n_37;
    }
    var even_0 : f32 = 1.0f - strength_2 * (1.0f - roughness_36);
    var even_1 : f32 = even_0 * even_0;
    return normalize(mix(normalize(band_0), n_37, vec3<f32>((even_1 * even_1))));
}

fn layered_ambient_0( baked_4 : bool,  sky_yaw_2 : f32,  ground_3 : vec3<f32>,  grid_1 : ptr<function, SkyVisibilityGrid_std140_0>,  position_18 : vec3<f32>,  n_38 : vec3<f32>,  v_39 : vec3<f32>,  albedo_22 : vec3<f32>,  metallic_21 : f32,  roughness_37 : f32,  reflectance_23 : vec4<f32>,  energy_25 : vec2<f32>,  layers_37 : SurfaceLayers_0) -> vec3<f32>
{
    var _S350 : SkySeen_0 = sky_seen_0(&((*grid_1)), position_18, n_38, v_39, roughness_37);
    var seen_5 : SkySeen_0 = _S350;
    var _S351 : bool = ((layers_37.anisotropy_0) > 0.0f);
    var mirror_3 : vec3<f32>;
    if(_S351)
    {
        var mirror_4 : vec3<f32> = stretched_mirror_normal_0(n_38, v_39, layers_37.stretch_0, roughness_37, layers_37.anisotropy_0);
        var _S352 : SkySeen_0 = sky_seen_0(&((*grid_1)), position_18, mirror_4, v_39, roughness_37);
        seen_5.mirror_0 = _S352.mirror_0;
        mirror_3 = mirror_4;
    }
    else
    {
        mirror_3 = n_38;
    }
    var sky_6 : SkyLight_0 = sky_light_0(baked_4, sky_yaw_2, ground_3, n_38, reflect(- v_39, mirror_3), dot(n_38, v_39), roughness_37, energy_25, seen_5);
    if(_S351)
    {
        sky_6.energy_19 = energy_25;
    }
    var below_4 : vec3<f32> = ambient_split_sum_0(sky_6.irradiance_0, sky_6.reflection_0, albedo_22 * vec3<f32>((1.0f - layers_37.transmission_0)), metallic_21, reflectance_23, sky_6.energy_19);
    var below_5 : vec3<f32>;
    if(has_sheen_0(layers_37))
    {
        below_5 = below_4 * vec3<f32>(sheen_transmission_0(layers_37)) + sheen_albedo_0(layers_37) * sky_6.irradiance_0;
    }
    else
    {
        below_5 = below_4;
    }
    if(((layers_37.coat_0) <= 0.0f))
    {
        return below_5;
    }
    var _S353 : SkySeen_0 = sky_seen_0(&((*grid_1)), position_18, layers_37.coat_normal_0, v_39, layers_37.coat_roughness_0);
    seen_5 = _S353;
    return below_5 * vec3<f32>(coat_transmission_0(layers_37)) + sky_ambient_0(baked_4, sky_yaw_2, ground_3, layers_37.coat_normal_0, v_39, vec3<f32>(0.0f), 0.0f, layers_37.coat_roughness_0, vec4<f32>(0.039999999105930328f, 0.039999999105930328f, 0.039999999105930328f, 1.0f), layers_37.coat_energy_0, _S353) * vec3<f32>(layers_37.coat_0);
}

fn tile_pixel_0( thread_0 : vec2<u32>,  pixel_0 : ptr<function, vec2<u32>>) -> bool
{
    (*pixel_0) = traceTile_0.rect_0.xy + thread_0;
    var _S354 : bool;
    if(((thread_0.x) < (traceTile_0.rect_0.z)))
    {
        _S354 = ((thread_0.y) < (traceTile_0.rect_0.w));
    }
    else
    {
        _S354 = false;
    }
    return _S354;
}

fn fullscreen_uv_to_ndc_0( uv_7 : vec2<f32>) -> vec2<f32>
{
    return vec2<f32>(uv_7.x * 2.0f - 1.0f, 1.0f - uv_7.y * 2.0f);
}

struct CameraRay_0
{
     origin_9 : vec3<f32>,
     direction_21 : vec3<f32>,
     length_1 : f32,
};

fn camera_ray_0( clip_to_world_0 : mat4x4<f32>,  ndc_0 : vec2<f32>) -> CameraRay_0
{
    var near_1 : vec4<f32> = (((vec4<f32>(ndc_0, 1.0f, 1.0f)) * (clip_to_world_0)));
    var far_0 : vec4<f32> = (((vec4<f32>(ndc_0, 0.0f, 1.0f)) * (clip_to_world_0)));
    var ray_12 : CameraRay_0;
    var _S355 : vec3<f32> = near_1.xyz / vec3<f32>(near_1.w);
    ray_12.origin_9 = _S355;
    var span_0 : vec3<f32> = far_0.xyz / vec3<f32>(far_0.w) - _S355;
    ray_12.direction_21 = normalize(span_0);
    ray_12.length_1 = length(span_0);
    return ray_12;
}

fn camera_ray_through_pixel_0( clip_to_world_1 : mat4x4<f32>,  pixel_1 : vec2<f32>,  size_2 : vec2<f32>) -> CameraRay_0
{
    return camera_ray_0(clip_to_world_1, fullscreen_uv_to_ndc_0(pixel_1 / size_2));
}

fn pixel_ray_0( pixel_2 : vec2<f32>) -> TraceRay_0
{
    var camera_1 : CameraRay_0 = camera_ray_through_pixel_0(mat4x4<f32>(traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(3)]), pixel_2, vec2<f32>(traceFrame_0.size_0.xy));
    var ray_13 : TraceRay_0;
    ray_13.origin_0 = camera_1.origin_9;
    ray_13.tmin_0 = 0.0f;
    ray_13.direction_8 = camera_1.direction_21;
    ray_13.tmax_0 = camera_1.length_1;
    ray_13.blends_1 = u32(0);
    return ray_13;
}

fn CameraRay_x24init_0( origin_10 : vec3<f32>,  direction_22 : vec3<f32>,  length_2 : f32) -> CameraRay_0
{
    var _S356 : CameraRay_0;
    _S356.origin_9 = origin_10;
    _S356.direction_21 = direction_22;
    _S356.length_1 = length_2;
    return _S356;
}

fn camera_cone_0( ray_14 : CameraRay_0,  beside_0 : CameraRay_0,  share_2 : f32) -> RayCone_0
{
    var near_2 : f32 = distance(ray_14.origin_9, beside_0.origin_9);
    var far_1 : f32 = distance(ray_14.origin_9 + ray_14.direction_21 * vec3<f32>(ray_14.length_1), beside_0.origin_9 + beside_0.direction_21 * vec3<f32>(beside_0.length_1));
    var cone_5 : RayCone_0;
    cone_5.width_0 = near_2 * share_2;
    cone_5.spread_1 = (far_1 - near_2) / max(ray_14.length_1, 9.99999997475242708e-07f) * share_2;
    return cone_5;
}

fn pixel_cone_0( ray_15 : CameraRay_0,  pixel_3 : vec2<f32>,  share_3 : f32) -> RayCone_0
{
    return camera_cone_0(ray_15, camera_ray_through_pixel_0(mat4x4<f32>(traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(3)]), pixel_3 + vec2<f32>(0.0f, 1.0f), vec2<f32>(traceFrame_0.size_0.xy)), share_3);
}

fn bayer_rank_0( pixel_4 : vec2<u32>) -> u32
{
    var y_1 : u32 = ((pixel_4.y) & (u32(7)));
    var v_40 : u32 = ((((pixel_4.x) & (u32(7)))) ^ (y_1));
    return (((((((((((((v_40 & (u32(1)))) << (u32(5)))) | (((((y_1 & (u32(1)))) << (u32(4))))))) | (((((v_40 & (u32(2)))) << (u32(2))))))) | (((((y_1 & (u32(2)))) << (u32(1))))))) | (((((v_40 & (u32(4)))) >> (u32(1))))))) | (((((y_1 & (u32(4)))) >> (u32(2))))));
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
    var _S357 : vec3<f32> = drawn_sky_0(mode_5, image_1, dir_18, sun_8, traceFrame_0.light_dir_0.w);
    return fogged_0(fog_15, _S357, fog_15.eye_1 + dir_18 * vec3<f32>(fog_sky_distance_0(fog_15)));
}

fn toward_eye_0( s_17 : ptr<function, TracedSurface_0>,  v_41 : vec3<f32>) -> vec2<f32>
{
    var _S358 : bool;
    if((((*s_17).layers_0.transmission_0) > 0.0f))
    {
        _S358 = ((dot((*s_17).normal_0, v_41)) < 9.9999997473787516e-05f);
    }
    else
    {
        _S358 = false;
    }
    if(_S358)
    {
        (*s_17).normal_0 = (*s_17).face_normal_0;
    }
    var layers_38 : SurfaceLayers_0 = (*s_17).layers_0;
    var energy_26 : vec2<f32> = layers_toward_0(&(layers_38), (*s_17).normal_0, v_41, (*s_17).roughness_0);
    film_toward_0(&(layers_38), surface_reflectance_0((*s_17).albedo_0, (*s_17).metallic_0, (*s_17).dielectric_0), (*s_17).normal_0, v_41);
    (*s_17).layers_0 = layers_38;
    return energy_26;
}

fn sun_ray_count_0( tan_radius_3 : f32) -> u32
{
    var _S359 : u32;
    if((tan_radius_3 > 0.0f))
    {
        _S359 = u32(16);
    }
    else
    {
        _S359 = u32(1);
    }
    return _S359;
}

fn sun_ray_point_0( index_10 : u32,  turn_2 : f32) -> vec2<f32>
{
    if((index_10 < u32(4)))
    {
        return unit_disk_point_0(vec2<f32>(0.875f, (f32(index_10) + turn_2) / 4.0f));
    }
    var inner_0 : f32 = f32(index_10 - u32(4));
    return unit_disk_point_0(vec2<f32>((inner_0 + 0.5f) / 16.0f, fract(inner_0 * 0.6180340051651001f + turn_2)));
}

fn sun_rays_agree_0( traced_0 : u32,  lit_4 : u32) -> bool
{
    var _S360 : bool;
    if(traced_0 == u32(5))
    {
        if(lit_4 == u32(0))
        {
            _S360 = true;
        }
        else
        {
            _S360 = lit_4 == traced_0;
        }
    }
    else
    {
        _S360 = false;
    }
    return _S360;
}

fn direct_light_0( s_18 : TracedSurface_0,  v_42 : vec3<f32>,  energy_27 : vec2<f32>,  turn_3 : f32) -> vec3<f32>
{
    var _S361 : f32 = traceFrame_0.sky_turn_0.y;
    var _S362 : LightSample_0 = sun_light_sample_0(s_18, v_42, energy_27, traceFrame_0.light_dir_0.xyz);
    var _S363 : vec3<f32> = vec3<f32>(0.0f);
    var _S364 : u32;
    if((any((((_S362.radiance_0) > _S363)))))
    {
        _S364 = sun_ray_count_0(_S361);
    }
    else
    {
        _S364 = u32(0);
    }
    var _S365 : vec3<f32> = vec3<f32>(0.0f);
    var i_5 : u32 = u32(0);
    var lit_5 : vec3<f32> = _S365;
    var traced_1 : u32 = u32(0);
    var sunlit_1 : u32 = u32(0);
    loop
    {
        if((i_5 < (_S364 + traceFrame_0.lights_0.x)))
        {
        }
        else
        {
            break;
        }
        var light_8 : LightSample_0 = _S362;
        var _S366 : bool = (i_5 >= _S364);
        if(_S366)
        {
            var _S367 : u32 = (i_5 - _S364) * u32(4);
            light_8 = punctual_sample_0(s_18, v_42, energy_27, unpack_punctual_light_0(tracerLights_0[_S367], tracerLights_0[_S367 + u32(1)], tracerLights_0[_S367 + u32(2)], tracerLights_0[_S367 + u32(3)]));
        }
        else
        {
            if((_S361 > 0.0f))
            {
                light_8.l_0 = sun_disk_direction_0(_S362.l_0, _S361, sun_ray_point_0(i_5, turn_3));
            }
        }
        var _S368 : vec3<f32> = shadowed_0(s_18, light_8);
        var i_6 : u32;
        if(_S366)
        {
            var lit_6 : vec3<f32> = lit_5 + _S368;
            i_6 = i_5;
            lit_5 = lit_6;
            i_5 = i_6 + u32(1);
            continue;
        }
        var traced_2 : u32 = traced_1 + u32(1);
        var _S369 : u32;
        if((any(((_S368 > _S363)))))
        {
            _S369 = u32(1);
        }
        else
        {
            _S369 = u32(0);
        }
        var sunlit_2 : u32 = sunlit_1 + _S369;
        if(sun_rays_agree_0(traced_2, sunlit_2))
        {
            i_6 = _S364 - u32(1);
        }
        else
        {
            i_6 = i_5;
        }
        traced_1 = traced_2;
        sunlit_1 = sunlit_2;
        i_5 = i_6 + u32(1);
    }
    return lit_5 + _S362.radiance_0 * vec3<f32>((f32(sunlit_1) / f32(max(traced_1, u32(1)))));
}

fn cloud_corner_share_0( corner_2 : vec2<f32>,  height_5 : f32) -> f32
{
    var reach_2 : vec2<f32> = sqrt(corner_2 * corner_2 + vec2<f32>((height_5 * height_5)));
    var slope_1 : vec2<f32> = corner_2 / reach_2;
    return (slope_1.x * atan(corner_2.y / reach_2.x) + slope_1.y * atan(corner_2.x / reach_2.y)) / 6.2831854820251465f;
}

fn cloud_ambient_transmittance_0( cloud_6 : Clouds_0,  toLight_5 : vec3<f32>,  position_19 : vec3<f32>,  n_39 : vec3<f32>) -> f32
{
    var centre_2 : vec3<f32> = cloud_6.offset_0 - position_19;
    var _S370 : bool = (all((((abs(centre_2)) < (cloud_6.radius_0)))));
    var _S371 : f32 = 0.0099999997764825821f * min(min(cloud_6.radius_0.x, cloud_6.radius_0.y), cloud_6.radius_0.z);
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
        var axis_2 : i32 = face_3 / i32(2);
        var across_11 : i32 = (axis_2 + i32(1)) % i32(3);
        var along_6 : i32 = (axis_2 + i32(2)) % i32(3);
        var side_2 : f32;
        if((face_3 % i32(2)) == i32(0))
        {
            side_2 = 1.0f;
        }
        else
        {
            side_2 = -1.0f;
        }
        var _S372 : f32 = side_2 * centre_2[axis_2];
        var _S373 : f32;
        if(_S370)
        {
            _S373 = cloud_6.radius_0[axis_2];
        }
        else
        {
            _S373 = - cloud_6.radius_0[axis_2];
        }
        var distance_9 : f32 = _S372 + _S373;
        if((distance_9 <= 0.0f))
        {
            face_3 = face_3 + i32(1);
            continue;
        }
        var _S374 : f32 = max(distance_9, _S371);
        var middle_1 : vec2<f32> = vec2<f32>(centre_2[across_11], centre_2[along_6]);
        var half_0 : vec2<f32> = vec2<f32>(cloud_6.radius_0[across_11], cloud_6.radius_0[along_6]);
        var lo_2 : vec2<f32> = middle_1 - half_0;
        var hi_2 : vec2<f32> = middle_1 + half_0;
        var share_4 : f32 = cloud_corner_share_0(hi_2, _S374) - cloud_corner_share_0(vec2<f32>(lo_2.x, hi_2.y), _S374) - cloud_corner_share_0(vec2<f32>(hi_2.x, lo_2.y), _S374) + cloud_corner_share_0(lo_2, _S374);
        var _S375 : vec2<f32> = vec2<f32>(_S374);
        var _S376 : vec2<f32> = atan(lo_2 / _S375);
        var _S377 : vec2<f32> = atan(hi_2 / _S375);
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
            var slope_2 : vec2<f32> = tan(mix(_S376, _S377, (vec2<f32>(f32(i_7 % i32(3)), f32(i_7 / i32(3))) + vec2<f32>(0.5f)) / vec2<f32>(3.0f)));
            var towards_0 : vec3<f32>;
            towards_0[axis_2] = side_2;
            towards_0[across_11] = slope_2.x;
            towards_0[along_6] = slope_2.y;
            var stretch_6 : vec2<f32> = vec2<f32>(1.0f) + slope_2 * slope_2;
            var reach_3 : f32 = dot(towards_0, towards_0);
            var weight_2 : f32 = stretch_6.x * stretch_6.y / (reach_3 * reach_3);
            var seen_7 : f32 = seen_6 + weight_2;
            var _S378 : f32 = max(dot(n_39, towards_0), 0.0f);
            if((_S378 > 0.0f))
            {
                faceLost_0 = faceLost_0 + weight_2 * _S378 * (1.0f - cloud_sky_transmittance_0(cloud_6, toLight_5, position_19, normalize(towards_0)));
            }
            i_7 = i_7 + i32(1);
            seen_6 = seen_7;
        }
        lost_0 = lost_0 + share_4 * faceLost_0 / seen_6;
        face_3 = face_3 + i32(1);
    }
    return 1.0f - saturate(lost_0);
}

fn traced_ambient_0( s_19 : TracedSurface_0,  v_43 : vec3<f32>,  energy_28 : vec2<f32>) -> vec3<f32>
{
    var _S379 : bool = (traceFrame_0.lights_0.y) != u32(0);
    var _S380 : f32 = traceFrame_0.sky_turn_0.x;
    var _S381 : vec3<f32> = traceFrame_0.sky_ground_0.xyz;
    var _S382 : SkyVisibilityGrid_std140_0 = traceFrame_0.seen_0;
    var _S383 : vec3<f32> = layered_ambient_0(_S379, _S380, _S381, &(_S382), s_19.position_0, s_19.normal_0, v_43, s_19.albedo_0, s_19.metallic_0, s_19.roughness_0, hit_reflectance_0(s_19), energy_28, s_19.layers_0);
    var clouds_0 : f32;
    if(((traceFrame_0.cloud_shadow_gate_0.x) >= 0.5f))
    {
        var _S384 : CloudParams_std140_0 = traceFrame_0.cloud_params_0;
        var _S385 : Clouds_0 = cloud_unpack_0(&(_S384));
        clouds_0 = cloud_ambient_transmittance_0(_S385, traceFrame_0.light_dir_0.xyz, s_19.position_0, s_19.normal_0);
    }
    else
    {
        clouds_0 = 1.0f;
    }
    return vec3<f32>((traceFrame_0.light_radiance_0.w * s_19.occlusion_0 * clouds_0)) * _S383;
}

fn ray_traced_light_0( s_20 : TracedSurface_0,  v_44 : vec3<f32>,  energy_29 : vec2<f32>,  pixel_5 : vec2<u32>) -> vec3<f32>
{
    if(s_20.unlit_0)
    {
        return s_20.albedo_0;
    }
    return direct_light_0(s_20, v_44, energy_29, (f32(bayer_rank_0(pixel_5)) + 0.5f) / 64.0f) + traced_ambient_0(s_20, v_44, energy_29) + s_20.emissive_0 * vec3<f32>(coat_transmission_0(s_20.layers_0));
}

fn ndc_depth_0( ray_16 : TraceRay_0,  hit_7 : TraceHit_0) -> f32
{
    if((hit_7.instance_0) == u32(4294967295))
    {
        return 0.0f;
    }
    var clip_0 : vec4<f32> = (((vec4<f32>(ray_16.origin_0 + ray_16.direction_8 * vec3<f32>(hit_7.t_3), 1.0f)) * (mat4x4<f32>(traceFrame_0.view_proj_0.data_0[i32(0)][i32(0)], traceFrame_0.view_proj_0.data_0[i32(1)][i32(0)], traceFrame_0.view_proj_0.data_0[i32(2)][i32(0)], traceFrame_0.view_proj_0.data_0[i32(3)][i32(0)], traceFrame_0.view_proj_0.data_0[i32(0)][i32(1)], traceFrame_0.view_proj_0.data_0[i32(1)][i32(1)], traceFrame_0.view_proj_0.data_0[i32(2)][i32(1)], traceFrame_0.view_proj_0.data_0[i32(3)][i32(1)], traceFrame_0.view_proj_0.data_0[i32(0)][i32(2)], traceFrame_0.view_proj_0.data_0[i32(1)][i32(2)], traceFrame_0.view_proj_0.data_0[i32(2)][i32(2)], traceFrame_0.view_proj_0.data_0[i32(3)][i32(2)], traceFrame_0.view_proj_0.data_0[i32(0)][i32(3)], traceFrame_0.view_proj_0.data_0[i32(1)][i32(3)], traceFrame_0.view_proj_0.data_0[i32(2)][i32(3)], traceFrame_0.view_proj_0.data_0[i32(3)][i32(3)]))));
    return saturate(clip_0.z / clip_0.w);
}

fn behind_glass_0( s_21 : TracedSurface_0,  v_45 : vec3<f32>,  energy_30 : vec2<f32>,  cone_6 : RayCone_0,  u_17 : vec2<f32>,  left_4 : ptr<function, vec3<f32>>,  medium_1 : ptr<function, vec3<f32>>) -> TracedSegment_0
{
    var _S386 : TracedSurface_0 = s_21;
    var layers_39 : SurfaceLayers_0 = _S386.layers_0;
    _S386.dielectric_0 = dielectric_seen_0(_S386.dielectric_0, _S386.layers_0, _S386.normal_0);
    var next_2 : TracedSegment_0;
    next_2.tmin_2 = 0.0010000000474974513f;
    next_2.tmax_3 = 10000.0f;
    next_2.cone_0 = cone_6;
    next_2.blends_3 = u32(2);
    var _S387 : vec3<f32> = _S386.layers_0.through_0;
    if(((dot(_S387, _S387)) > 0.0f))
    {
        (*left_4) = (*left_4) * (through_share_0(_S386.albedo_0, _S386.metallic_0, hit_reflectance_0(_S386), energy_30, layers_39) * vec3<f32>(layers_transmission_0(layers_39)));
        next_2.direction_14 = through_direction_0(_S386.normal_0, layers_39, u_17);
        if(((layers_39.thickness_0) > 0.0f))
        {
            (*medium_1) = layers_39.absorption_0;
        }
    }
    else
    {
        next_2.direction_14 = reflect(- v_45, _S386.normal_0);
    }
    next_2.origin_8 = ray_start_0(_S386, next_2.direction_14);
    return next_2;
}

fn ray_trace_pixel_0( pixel_6 : vec2<u32>) -> vec4<f32>
{
    var color_5 : vec3<f32>;
    var _S388 : vec2<f32> = vec2<f32>(pixel_6) + vec2<f32>(0.5f);
    var eye_2 : TraceRay_0 = pixel_ray_0(_S388);
    eye_2.blends_1 = u32(2);
    var _S389 : RayCone_0 = pixel_cone_0(CameraRay_x24init_0(eye_2.origin_0, eye_2.direction_8, eye_2.tmax_0), _S388, traceFrame_0.cloud_shadow_gate_0.w);
    var _S390 : Fog_0 = fog_unpack_0();
    var _S391 : f32 = (f32(bayer_rank_0(pixel_6)) + 0.5f) / 64.0f;
    var _S392 : vec3<f32> = vec3<f32>(0.0f);
    var rays_0 : u32 = u32(1);
    var depth_3 : f32 = 0.0f;
    var i_8 : u32 = u32(0);
    var color_6 : vec3<f32> = _S392;
    loop
    {
        if((i_8 < rays_0))
        {
        }
        else
        {
            break;
        }
        var ray_17 : TraceRay_0 = eye_2;
        var _S393 : f32 = f32(i_8);
        var _S394 : vec2<f32> = vec2<f32>((_S393 + fract(64.0f * _S391 * 0.6180340051651001f)) / 8.0f, fract(_S393 * 0.6180340051651001f + _S391));
        var left_5 : vec3<f32> = vec3<f32>(1.0f);
        var medium_2 : vec3<f32> = _S392;
        var air_1 : vec3<f32> = _S392;
        var cone_7 : RayCone_0 = _S389;
        var walked_0 : f32 = 0.0f;
        var shared_1 : bool = true;
        var depth_4 : f32 = depth_3;
        var rays_1 : u32 = rays_0;
        var layer_0 : u32 = u32(0);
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
            var hit_8 : TraceHit_0 = trace_closest_0(ray_17);
            if((hit_8.instance_0) == u32(4294967295))
            {
                if((layer_0 > u32(0)))
                {
                    color_5 = color_7 + left_5 * max(sky_behind_glass_0(_S390, ray_17.direction_8) - air_1, _S392);
                }
                else
                {
                    color_5 = color_7;
                }
                depth_3 = depth_4;
                break;
            }
            var s_22 : TracedSurface_0 = shade_hit_0(ray_17, hit_8, cone_7);
            left_5 = left_5 * body_left_0(medium_2, hit_8.t_3 - walked_0);
            var glass_2 : bool;
            if(((s_22.layers_0.transmission_0) > 0.0f))
            {
                glass_2 = (s_22.coverage_0) == 1.0f;
            }
            else
            {
                glass_2 = false;
            }
            var _S395 : bool;
            if(glass_2)
            {
                _S395 = true;
            }
            else
            {
                _S395 = (layer_0 + u32(1)) == u32(8);
            }
            var covered_0 : f32;
            if(_S395)
            {
                covered_0 = 1.0f;
            }
            else
            {
                covered_0 = s_22.coverage_0;
            }
            var energy_31 : vec2<f32> = toward_eye_0(&(s_22), - ray_17.direction_8);
            var _S396 : bool;
            if(((s_22.layers_0.bend_0) >= 1.0f))
            {
                if(i_8 == u32(0))
                {
                    _S396 = true;
                }
                else
                {
                    _S396 = !shared_1;
                }
            }
            else
            {
                _S396 = false;
            }
            if(_S396)
            {
                color_5 = color_7 + left_5 * vec3<f32>(covered_0) * max(seen_at_0(_S390, ray_traced_light_0(s_22, - ray_17.direction_8, energy_31, pixel_6), s_22.position_0) - air_1, _S392);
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
                var _S397 : bool;
                if(shared_2)
                {
                    _S397 = (depth_4 <= 9.99999971718068537e-10f);
                }
                else
                {
                    _S397 = false;
                }
                if(_S397)
                {
                    depth_5 = ndc_depth_0(ray_17, hit_8);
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
                left_5 = left_5 * vec3<f32>((1.0f - covered_0));
                if(covered_0 == 1.0f)
                {
                    depth_3 = depth_5;
                    break;
                }
                ray_17.tmin_0 = behind_blend_0(hit_8.t_3);
                walked_0 = hit_8.t_3;
                rays_2 = rays_1;
                var _S398 : u32 = layer_0 + u32(1);
                depth_4 = depth_5;
                rays_1 = rays_2;
                layer_0 = _S398;
                color_7 = color_5;
                continue;
            }
            if(shared_1)
            {
                if(((s_22.layers_0.through_alpha_0) > 0.0f))
                {
                    rays_2 = u32(8);
                }
                else
                {
                    rays_2 = u32(1);
                }
                left_5 = left_5 / vec3<f32>(f32(rays_2));
                shared_2 = false;
            }
            else
            {
                shared_2 = shared_1;
                rays_2 = rays_1;
            }
            var _S399 : vec3<f32> = seen_at_0(_S390, _S392, s_22.position_0);
            var next_3 : TracedSegment_0 = behind_glass_0(s_22, - ray_17.direction_8, energy_31, bounced_cone_0(cone_7, hit_8.t_3, 9.99999995904e+11f), _S394, &(left_5), &(medium_2));
            var ray_18 : TraceRay_0;
            ray_18.origin_0 = next_3.origin_8;
            ray_18.tmin_0 = next_3.tmin_2;
            ray_18.direction_8 = next_3.direction_14;
            ray_18.tmax_0 = next_3.tmax_3;
            ray_18.blends_1 = next_3.blends_3;
            ray_17 = ray_18;
            air_1 = _S399;
            cone_7 = next_3.cone_0;
            walked_0 = 0.0f;
            shared_1 = shared_2;
            var _S398 : u32 = layer_0 + u32(1);
            depth_4 = depth_5;
            rays_1 = rays_2;
            layer_0 = _S398;
            color_7 = color_5;
        }
        var _S400 : u32 = i_8 + u32(1);
        rays_0 = rays_1;
        i_8 = _S400;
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
    var _S401 : bool = tile_pixel_0(id_0.xy, &(pixel_8));
    if(!_S401)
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
    var _S402 : vec3<f32> = vec3<f32>(0.0f);
    d_7.ray_6.origin_8 = _S402;
    d_7.ray_6.tmin_2 = 0.0f;
    d_7.ray_6.direction_14 = vec3<f32>(0.0f, 0.0f, 1.0f);
    d_7.ray_6.tmax_3 = 0.0f;
    d_7.ray_6.cone_0.width_0 = 0.0f;
    d_7.ray_6.cone_0.spread_1 = 0.0f;
    d_7.ray_6.blends_3 = u32(1);
    d_7.hit_3 = false;
    d_7.position_11 = _S402;
    d_7.albedo_18 = vec3<f32>(1.0f);
    d_7.normal_4 = _S402;
    return d_7;
}

fn TracedSegment_x24init_0( origin_11 : vec3<f32>,  tmin_3 : f32,  direction_23 : vec3<f32>,  tmax_4 : f32,  cone_8 : RayCone_0,  blends_4 : u32) -> TracedSegment_0
{
    var _S403 : TracedSegment_0;
    _S403.origin_8 = origin_11;
    _S403.tmin_2 = tmin_3;
    _S403.direction_14 = direction_23;
    _S403.tmax_3 = tmax_4;
    _S403.cone_0 = cone_8;
    _S403.blends_3 = blends_4;
    return _S403;
}

fn camera_segment_0( pixel_9 : vec2<f32>) -> TracedSegment_0
{
    var ray_19 : CameraRay_0 = camera_ray_through_pixel_0(mat4x4<f32>(traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(3)]), pixel_9, vec2<f32>(traceFrame_0.size_0.xy));
    return TracedSegment_x24init_0(ray_19.origin_9, 0.0f, ray_19.direction_21, ray_19.length_1, pixel_cone_0(ray_19, pixel_9, 0.25f), u32(1));
}

struct DenoiseSurface_0
{
     position_20 : vec3<f32>,
     normal_14 : vec3<f32>,
     distance_10 : f32,
     hit_9 : bool,
     whole_0 : f32,
};

fn denoise_surface_0( clip_to_world_2 : mat4x4<f32>,  ndc_1 : vec2<f32>,  depth_6 : f32,  normal_15 : vec3<f32>) -> DenoiseSurface_0
{
    var at_8 : vec4<f32> = (((vec4<f32>(ndc_1, depth_6, 1.0f)) * (clip_to_world_2)));
    var o_19 : DenoiseSurface_0;
    var _S404 : f32 = at_8.w;
    o_19.position_20 = at_8.xyz / vec3<f32>(_S404);
    o_19.normal_14 = normal_15;
    o_19.distance_10 = 1.0f / _S404;
    o_19.hit_9 = depth_6 != 0.0f;
    o_19.whole_0 = 1.0f;
    return o_19;
}

struct DenoiseGuide_0
{
     albedo_23 : vec4<f32>,
     normal_16 : vec4<f32>,
};

fn denoise_no_guide_0() -> DenoiseGuide_0
{
    var o_20 : DenoiseGuide_0;
    var _S405 : vec4<f32> = vec4<f32>(0.0f);
    o_20.albedo_23 = _S405;
    o_20.normal_16 = _S405;
    return o_20;
}

fn PathRng_x24init_0( seed_2 : u32,  index_11 : u32,  dimension_1 : u32) -> PathRng_0
{
    var _S406 : PathRng_0;
    _S406.seed_0 = seed_2;
    _S406.index_1 = index_11;
    _S406.dimension_0 = dimension_1;
    return _S406;
}

fn path_rng_seed_0( pixel_index_1 : u32,  stream_0 : u32) -> PathRng_0
{
    return PathRng_x24init_0(mix_bits_0(pixel_index_1), stream_0, u32(0));
}

fn thin_lens_ray_0( clip_to_world_3 : mat4x4<f32>,  pinhole_0 : CameraRay_0,  radius_1 : f32,  focus_0 : f32,  u_18 : vec2<f32>) -> CameraRay_0
{
    var right_0 : vec3<f32> = normalize(camera_ray_0(clip_to_world_3, vec2<f32>(1.0f, 0.0f)).origin_9 - camera_ray_0(clip_to_world_3, vec2<f32>(-1.0f, 0.0f)).origin_9);
    var up_1 : vec3<f32> = normalize(camera_ray_0(clip_to_world_3, vec2<f32>(0.0f, 1.0f)).origin_9 - camera_ray_0(clip_to_world_3, vec2<f32>(0.0f, -1.0f)).origin_9);
    var axis_3 : vec3<f32> = cross(right_0, up_1);
    var at_9 : vec2<f32> = unit_disk_point_0(u_18) * vec2<f32>(radius_1);
    var along_7 : f32 = abs(dot(pinhole_0.direction_21, axis_3));
    var offset_2 : vec3<f32> = right_0 * vec3<f32>(at_9.x) + up_1 * vec3<f32>(at_9.y);
    var ray_20 : CameraRay_0;
    ray_20.origin_9 = pinhole_0.origin_9 + offset_2;
    var _S407 : vec3<f32> = normalize(pinhole_0.direction_21 * vec3<f32>((focus_0 / along_7)) - offset_2);
    ray_20.direction_21 = _S407;
    ray_20.length_1 = pinhole_0.length_1 * along_7 / abs(dot(_S407, axis_3));
    return ray_20;
}

fn trace_pixel_path_0( pixel_10 : vec2<u32>,  rng_12 : ptr<function, PathRng_0>,  depth_7 : ptr<function, PathDepth_0>) -> vec3<f32>
{
    var jitter_0 : vec2<f32> = rng_next_pair_0(&((*rng_12)));
    var camera_2 : TracedSegment_0 = camera_segment_0(vec2<f32>(pixel_10) + jitter_0);
    var lens_0 : vec2<f32> = traceFrame_0.cloud_shadow_gate_0.yz;
    var _S408 : f32 = lens_0.x;
    if((_S408 > 0.0f))
    {
        var ray_21 : CameraRay_0 = CameraRay_x24init_0(camera_2.origin_8, camera_2.direction_14, camera_2.tmax_3);
        var _S409 : mat4x4<f32> = mat4x4<f32>(traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(3)]);
        var _S410 : f32 = lens_0.y;
        var _S411 : vec2<f32> = rng_next_pair_0(&((*rng_12)));
        var ray_22 : CameraRay_0 = thin_lens_ray_0(_S409, ray_21, _S408, _S410, _S411);
        camera_2.origin_8 = ray_22.origin_9;
        camera_2.direction_14 = ray_22.direction_21;
        camera_2.tmax_3 = ray_22.length_1;
    }
    var _S412 : vec3<f32> = trace_path_0(camera_2, traceFrame_0.size_0.z, &((*rng_12)), &((*depth_7)));
    return _S412;
}

fn clamp_sample_0( radiance_12 : vec3<f32>,  limit_0 : f32) -> vec3<f32>
{
    var _S413 : f32 = max(radiance_12.x, max(radiance_12.y, radiance_12.z));
    var _S414 : bool;
    if((limit_0 > 0.0f))
    {
        _S414 = (_S413 > limit_0);
    }
    else
    {
        _S414 = false;
    }
    var _S415 : vec3<f32>;
    if(_S414)
    {
        _S415 = radiance_12 * vec3<f32>((limit_0 / _S413));
    }
    else
    {
        _S415 = radiance_12;
    }
    return _S415;
}

fn denoise_light_0( radiance_13 : vec3<f32>,  albedo_24 : vec3<f32>) -> vec3<f32>
{
    return radiance_13 / max(albedo_24, vec3<f32>(0.019999999552965164f));
}

fn denoise_luma_0( light_9 : vec3<f32>) -> f32
{
    return dot(light_9, vec3<f32>(0.2125999927520752f, 0.71520000696182251f, 0.072200000286102295f));
}

fn denoise_added_0( sum_2 : DenoiseGuide_0,  radiance_14 : vec3<f32>,  albedo_25 : vec3<f32>,  normal_17 : vec3<f32>) -> DenoiseGuide_0
{
    var _S416 : DenoiseGuide_0 = sum_2;
    var luma_0 : f32 = denoise_luma_0(denoise_light_0(radiance_14, albedo_25));
    _S416.albedo_23 = _S416.albedo_23 + vec4<f32>(albedo_25, luma_0 * luma_0);
    _S416.normal_16 = _S416.normal_16 + vec4<f32>(normal_17, luma_0);
    return _S416;
}

fn probe_depth_0( depth_8 : PathDepth_0) -> f32
{
    var clip_1 : vec4<f32> = (((vec4<f32>(depth_8.position_11, 1.0f)) * (mat4x4<f32>(traceFrame_0.view_proj_0.data_0[i32(0)][i32(0)], traceFrame_0.view_proj_0.data_0[i32(1)][i32(0)], traceFrame_0.view_proj_0.data_0[i32(2)][i32(0)], traceFrame_0.view_proj_0.data_0[i32(3)][i32(0)], traceFrame_0.view_proj_0.data_0[i32(0)][i32(1)], traceFrame_0.view_proj_0.data_0[i32(1)][i32(1)], traceFrame_0.view_proj_0.data_0[i32(2)][i32(1)], traceFrame_0.view_proj_0.data_0[i32(3)][i32(1)], traceFrame_0.view_proj_0.data_0[i32(0)][i32(2)], traceFrame_0.view_proj_0.data_0[i32(1)][i32(2)], traceFrame_0.view_proj_0.data_0[i32(2)][i32(2)], traceFrame_0.view_proj_0.data_0[i32(3)][i32(2)], traceFrame_0.view_proj_0.data_0[i32(0)][i32(3)], traceFrame_0.view_proj_0.data_0[i32(1)][i32(3)], traceFrame_0.view_proj_0.data_0[i32(2)][i32(3)], traceFrame_0.view_proj_0.data_0[i32(3)][i32(3)]))));
    var _S417 : f32;
    if(depth_8.hit_3)
    {
        _S417 = saturate(clip_1.z / clip_1.w);
    }
    else
    {
        _S417 = 0.0f;
    }
    return _S417;
}

fn DenoiseGuide_x24init_0( albedo_26 : vec4<f32>,  normal_18 : vec4<f32>) -> DenoiseGuide_0
{
    var _S418 : DenoiseGuide_0;
    _S418.albedo_23 = albedo_26;
    _S418.normal_16 = normal_18;
    return _S418;
}

fn denoise_averaged_0( mean_1 : DenoiseGuide_0,  held_0 : f32,  sum_3 : DenoiseGuide_0,  added_0 : f32) -> DenoiseGuide_0
{
    var _S419 : DenoiseGuide_0 = sum_3;
    if((held_0 > 0.0f))
    {
        var _S420 : vec4<f32> = vec4<f32>(held_0);
        _S419.albedo_23 = _S419.albedo_23 + mean_1.albedo_23 * _S420;
        _S419.normal_16 = _S419.normal_16 + mean_1.normal_16 * _S420;
    }
    var _S421 : vec4<f32> = vec4<f32>((held_0 + added_0));
    _S419.albedo_23 = _S419.albedo_23 / _S421;
    _S419.normal_16 = _S419.normal_16 / _S421;
    return _S419;
}

@compute
@workgroup_size(8, 8, 1)
fn cs_path_trace(@builtin(global_invocation_id) id_1 : vec3<u32>)
{
    var pixel_11 : vec2<u32>;
    var _S422 : bool = tile_pixel_0(id_1.xy, &(pixel_11));
    if(!_S422)
    {
        return;
    }
    var index_12 : u32 = pixel_index_0(pixel_11);
    var probe_0 : PathDepth_0 = no_depth_0();
    var _S423 : bool = (traceTile_0.samples_0.x) == u32(0);
    probe_0.wanted_0 = _S423;
    var _S424 : vec2<f32> = vec2<f32>(0.5f);
    probe_0.ray_6 = camera_segment_0(vec2<f32>(pixel_11) + _S424);
    if(!_S423)
    {
        var middle_2 : DenoiseSurface_0 = denoise_surface_0(mat4x4<f32>(traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(3)]), fullscreen_uv_to_ndc_0((vec2<f32>(pixel_11) + _S424) / vec2<f32>(traceFrame_0.size_0.xy)), traceAccumulation_0[index_12].w, vec3<f32>(0.0f));
        probe_0.hit_3 = middle_2.hit_9;
        probe_0.position_11 = middle_2.position_20;
    }
    var _S425 : vec3<f32> = vec3<f32>(0.0f);
    var _S426 : u32 = max(traceFrame_0.size_0.w, u32(1)) - u32(1) + traceTile_0.samples_0.z;
    var seen_8 : DenoiseGuide_0 = denoise_no_guide_0();
    var i_9 : u32 = u32(0);
    var sum_4 : vec3<f32> = _S425;
    loop
    {
        if((i_9 < (traceTile_0.samples_0.y)))
        {
        }
        else
        {
            break;
        }
        var rng_13 : PathRng_0 = path_rng_seed_0(index_12, _S426 + i_9);
        var _S427 : vec3<f32> = trace_pixel_path_0(pixel_11, &(rng_13), &(probe_0));
        var path_0 : vec3<f32> = clamp_sample_0(hdr_safe_0(_S427), (bitcast<f32>((traceTile_0.samples_0.w))));
        var sum_5 : vec3<f32> = sum_4 + path_0;
        var _S428 : DenoiseGuide_0 = denoise_added_0(seen_8, path_0, probe_0.albedo_18, probe_0.normal_4);
        probe_0.wanted_0 = false;
        var _S429 : u32 = i_9 + u32(1);
        seen_8 = _S428;
        i_9 = _S429;
        sum_4 = sum_5;
    }
    var before_0 : f32 = f32(traceTile_0.samples_0.z);
    var held_1 : vec4<f32> = traceAccumulation_0[index_12];
    var previous_0 : vec3<f32>;
    if(((traceTile_0.samples_0.z) > u32(0)))
    {
        previous_0 = held_1.xyz;
    }
    else
    {
        previous_0 = _S425;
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
    traceAccumulation_0[index_12] = vec4<f32>((previous_0 * vec3<f32>(before_0) + sum_4) / vec3<f32>((before_0 + added_1)), depth_9);
    if((traceFrame_0.size_0.w) == u32(0))
    {
        return;
    }
    var pixels_0 : u32 = traceFrame_0.size_0.x * traceFrame_0.size_0.y;
    var _S430 : u32 = index_12 + pixels_0;
    var _S431 : u32 = index_12 + u32(2) * pixels_0;
    var guide_0 : DenoiseGuide_0 = denoise_averaged_0(DenoiseGuide_x24init_0(traceAccumulation_0[_S430], traceAccumulation_0[_S431]), before_0, seen_8, added_1);
    traceAccumulation_0[_S430] = guide_0.albedo_23;
    traceAccumulation_0[_S431] = guide_0.normal_16;
    return;
}

