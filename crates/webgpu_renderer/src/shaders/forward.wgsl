struct SkinVertex_std430_0
{
    @align(16) joints_0 : vec4<f32>,
    @align(16) weights_0 : vec4<f32>,
};

@binding(20) @group(0) var<storage, read> skinVertices_0 : array<SkinVertex_std430_0>;

struct _MatrixStorage_float4x4_ColMajorstd140_0
{
    @align(16) data_0 : array<vec4<f32>, i32(4)>,
};

struct PrimUniforms_std140_0
{
    @align(16) model_0 : _MatrixStorage_float4x4_ColMajorstd140_0,
    @align(16) normal_matrix_0 : _MatrixStorage_float4x4_ColMajorstd140_0,
    @align(16) base_color_0 : vec4<f32>,
    @align(16) material_factors_0 : vec4<f32>,
    @align(16) emissive_factor_0 : vec4<f32>,
    @align(16) base_uv_row0_0 : vec4<f32>,
    @align(16) base_uv_row1_0 : vec4<f32>,
    @align(16) mr_uv_row0_0 : vec4<f32>,
    @align(16) mr_uv_row1_0 : vec4<f32>,
    @align(16) normal_uv_row0_0 : vec4<f32>,
    @align(16) normal_uv_row1_0 : vec4<f32>,
    @align(16) emissive_uv_row0_0 : vec4<f32>,
    @align(16) emissive_uv_row1_0 : vec4<f32>,
    @align(16) occlusion_uv_row0_0 : vec4<f32>,
    @align(16) occlusion_uv_row1_0 : vec4<f32>,
    @align(16) material_flags_0 : vec4<f32>,
    @align(16) dielectric_0 : vec4<f32>,
    @align(16) lobes_0 : vec4<f32>,
    @align(16) sheen_0 : vec4<f32>,
};

@binding(0) @group(0) var<uniform> prim_0 : PrimUniforms_std140_0;
struct _MatrixStorage_float4x4_ColMajorstd430_0
{
    @align(16) data_1 : array<vec4<f32>, i32(4)>,
};

@binding(13) @group(0) var<storage, read> jointMatrices_0 : array<_MatrixStorage_float4x4_ColMajorstd430_0>;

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

struct FrameUniforms_std140_0
{
    @align(16) view_proj_0 : _MatrixStorage_float4x4_ColMajorstd140_0,
    @align(16) light_space_0 : _MatrixStorage_float4x4_ColMajorstd140_0,
    @align(16) light_space_1_0 : _MatrixStorage_float4x4_ColMajorstd140_0,
    @align(16) light_space_2_0 : _MatrixStorage_float4x4_ColMajorstd140_0,
    @align(16) light_dir_ambient_0 : vec4<f32>,
    @align(16) light_color_intensity_0 : vec4<f32>,
    @align(16) camera_position_0 : vec4<f32>,
    @align(16) cascade_splits_0 : vec4<f32>,
    @align(16) shadow_params_0 : vec4<f32>,
    @align(16) shadow_view_dir_0 : vec4<f32>,
    @align(16) shadow_bias_scale_0 : vec4<f32>,
    @align(16) ambient_occlusion_0 : vec4<f32>,
    @align(16) cloud_shadow_gate_0 : vec4<f32>,
    @align(16) cloud_params_0 : CloudParams_std140_0,
    @align(16) fog_0 : FogParams_std140_0,
    @align(16) debug_view_0 : vec4<f32>,
    @align(16) traced_shares_0 : vec4<f32>,
    @align(16) view_right_0 : vec4<f32>,
    @align(16) view_up_0 : vec4<f32>,
    @align(16) view_back_0 : vec4<f32>,
};

@binding(0) @group(2) var<uniform> frame_0 : FrameUniforms_std140_0;
struct ShadowView_std140_0
{
    @align(16) index_0 : vec4<u32>,
    @align(16) face_0 : _MatrixStorage_float4x4_ColMajorstd140_0,
};

@binding(0) @group(1) var<uniform> shadowView_0 : ShadowView_std140_0;
@binding(3) @group(0) var baseColorTex_0 : texture_2d<f32>;

@binding(4) @group(0) var baseColorSampler_0 : sampler;

@binding(5) @group(0) var metalRoughTex_0 : texture_2d<f32>;

@binding(6) @group(0) var metalRoughSampler_0 : sampler;

@binding(7) @group(0) var normalTex_0 : texture_2d<f32>;

@binding(8) @group(0) var normalSampler_0 : sampler;

@binding(9) @group(0) var emissiveTex_0 : texture_2d<f32>;

@binding(10) @group(0) var emissiveSampler_0 : sampler;

@binding(11) @group(0) var occlusionTex_0 : texture_2d<f32>;

@binding(12) @group(0) var occlusionSampler_0 : sampler;

@binding(4) @group(2) var<storage, read> tracedShares_0 : array<vec2<u32>>;

@binding(1) @group(2) var ambientOcclusionTex_0 : texture_2d<f32>;

@binding(0) @group(3) var<storage, read> punctualLights_0 : array<vec4<f32>>;

@binding(3) @group(3) var punctualShadowMap_0 : texture_depth_2d_array;

struct SkyVisibilityGrid_std140_0
{
    @align(16) across_1 : vec4<f32>,
    @align(16) up_0 : vec4<f32>,
    @align(16) along_0 : vec4<f32>,
    @align(16) extent_cell_0 : vec4<f32>,
};

struct IblParams_std140_0
{
    @align(16) enabled_maxmip_intensity_0 : vec4<f32>,
    @align(16) ground_0 : vec4<f32>,
    @align(16) seen_0 : SkyVisibilityGrid_std140_0,
};

@binding(0) @group(1) var<uniform> iblParams_0 : IblParams_std140_0;
@binding(5) @group(2) var hiddenWayTex_0 : texture_2d<f32>;

@binding(17) @group(0) var gbufferDepth_0 : texture_depth_2d;

@binding(14) @group(0) var gbufferNormal_0 : texture_2d<f32>;

@binding(15) @group(0) var gbufferAlbedo_0 : texture_2d<f32>;

struct DeferredUniforms_std140_0
{
    @align(16) inv_view_proj_0 : _MatrixStorage_float4x4_ColMajorstd140_0,
    @align(16) reflections_0 : vec4<f32>,
};

@binding(18) @group(0) var<uniform> deferredParams_0 : DeferredUniforms_std140_0;
@binding(16) @group(0) var gbufferMaterial_0 : texture_2d<f32>;

@binding(19) @group(0) var gbufferDielectric_0 : texture_2d<f32>;

@binding(21) @group(0) var nearestDepths_0 : texture_2d<f32>;

@binding(22) @group(0) var litLevels_0 : texture_2d<f32>;

@binding(4) @group(1) var iblSampler_0 : sampler;

@binding(1) @group(1) var irradianceMap_0 : texture_cube<f32>;

@binding(2) @group(1) var prefilteredMap_0 : texture_cube<f32>;

@binding(3) @group(1) var brdfLut_0 : texture_2d<f32>;

@binding(5) @group(1) var skyVisibility_0 : texture_3d<f32>;

@binding(3) @group(2) var fogVolume_0 : texture_3d<f32>;

@binding(1) @group(3) var<storage, read> tileLightGrid_0 : array<vec2<u32>>;

@binding(2) @group(3) var<storage, read> tileLightIndices_0 : array<u32>;

@binding(1) @group(0) var shadowMap_0 : texture_depth_2d_array;

@binding(2) @group(0) var shadowSampler_0 : sampler_comparison;

@binding(2) @group(2) var cloudShadowMap_0 : texture_2d<f32>;

struct Fog_0
{
     density_0 : f32,
     eye_height_0 : f32,
     inverse_height_0 : f32,
     reach_0 : f32,
     sky_1 : vec3<f32>,
     anisotropy_0 : f32,
     eye_1 : vec3<f32>,
     shade_0 : f32,
     axis_1 : vec3<f32>,
     corner_1 : vec3<f32>,
     across_2 : vec4<f32>,
     down_1 : vec4<f32>,
     to_sun_1 : vec3<f32>,
     sun_1 : vec3<f32>,
     far_takes_1 : vec3<f32>,
     far_molecules_1 : vec3<f32>,
     far_haze_1 : vec3<f32>,
     far_glow_1 : vec3<f32>,
};

fn fog_air_0( height_0 : f32) -> f32
{
    return exp(- max(height_0, 0.0f));
}

fn fog_air_below_0( height_1 : f32) -> f32
{
    return min(height_1, 0.0f) - fog_air_0(height_1);
}

fn fog_optical_depth_0( fog_1 : Fog_0,  rise_0 : f32,  distance_0 : f32) -> f32
{
    var climb_0 : f32 = rise_0 * distance_0 * fog_1.inverse_height_0;
    var mean_0 : f32;
    if(((abs(climb_0)) < 0.0099999997764825821f))
    {
        mean_0 = fog_air_0(fog_1.eye_height_0 + 0.5f * climb_0);
    }
    else
    {
        mean_0 = (fog_air_below_0(fog_1.eye_height_0 + climb_0) - fog_air_below_0(fog_1.eye_height_0)) / climb_0;
    }
    return fog_1.density_0 * distance_0 * mean_0;
}

fn fog_place_0( fog_2 : Fog_0,  position_0 : vec3<f32>) -> vec3<f32>
{
    var way_0 : vec3<f32> = position_0 - fog_2.eye_1;
    var depth_0 : f32 = dot(way_0, fog_2.axis_1);
    var aside_0 : vec3<f32> = way_0 / vec3<f32>(depth_0) - fog_2.corner_1;
    return vec3<f32>(dot(aside_0, fog_2.across_2.xyz) * fog_2.across_2.w, dot(aside_0, fog_2.down_1.xyz) * fog_2.down_1.w, log(1.0f + (exp(3.0f) - 1.0f) * saturate(depth_0 / max(fog_2.reach_0, 9.99999997475242708e-07f))) / 3.0f * 0.9921875f);
}

fn FrameFogVolume_sunlit_0( place_0 : vec3<f32>) -> f32
{
    return (textureSampleLevel((fogVolume_0), (iblSampler_0), (place_0), (0.0f))).x;
}

fn phase_HG_0( cosTheta_0 : f32,  g_0 : f32) -> f32
{
    var _S1 : f32 = g_0 * g_0;
    var denom_0 : f32 = 1.0f + _S1 - 2.0f * g_0 * cosTheta_0;
    return 0.07957746833562851f * ((1.0f - _S1) / (denom_0 * sqrt(denom_0)));
}

fn fog_glow_0( fog_3 : Fog_0,  dir_0 : vec3<f32>) -> vec3<f32>
{
    return fog_3.sun_1 * vec3<f32>(phase_HG_0(dot(dir_0, fog_3.to_sun_1), fog_3.anisotropy_0));
}

fn hdr_safe_0( radiance_0 : vec3<f32>) -> vec3<f32>
{
    var _S2 : vec3<f32> = vec3<f32>(0.0f);
    return clamp(select(radiance_0, _S2, ((((bitcast<vec3<u32>>((radiance_0))) & (vec3<u32>(u32(2147483647))))) > vec3<u32>(u32(2139095040)))), _S2, vec3<f32>(65000.0f));
}

fn fogged_0( fog_4 : Fog_0,  color_0 : vec3<f32>,  position_1 : vec3<f32>) -> vec3<f32>
{
    if(((fog_4.density_0) <= 0.0f))
    {
        return color_0;
    }
    var way_1 : vec3<f32> = position_1 - fog_4.eye_1;
    var distance_1 : f32 = length(way_1);
    var dir_1 : vec3<f32> = way_1 / vec3<f32>(distance_1);
    var _S3 : f32 = dir_1.y;
    var left_0 : f32 = exp(- fog_optical_depth_0(fog_4, _S3, distance_1));
    var sunlit_0 : f32;
    var left_within_0 : f32;
    if(((fog_4.reach_0) > 0.0f))
    {
        var _S4 : f32 = exp(- fog_optical_depth_0(fog_4, _S3, distance_1 * min(fog_4.reach_0 / dot(way_1, fog_4.axis_1), 1.0f)));
        sunlit_0 = FrameFogVolume_sunlit_0(fog_place_0(fog_4, position_1));
        left_within_0 = _S4;
    }
    else
    {
        sunlit_0 = 1.0f;
        left_within_0 = 1.0f;
    }
    return hdr_safe_0(color_0 * vec3<f32>(left_0) + fog_4.sky_1 * vec3<f32>((1.0f - left_0)) + fog_glow_0(fog_4, dir_1) * vec3<f32>((sunlit_0 * (1.0f - left_within_0) + left_within_0 - left_0)));
}

fn ForwardOcclusionTexels_occlusion_0( texel_0 : vec2<i32>) -> vec2<f32>
{
    var _S5 : vec3<i32> = vec3<i32>(texel_0, i32(0));
    return (textureLoad((ambientOcclusionTex_0), ((_S5)).xy, ((_S5)).z)).xy;
}

fn GtaoOcclusionValues_value_0( texel_1 : vec2<i32>,  nearness_0 : ptr<function, f32>) -> vec3<f32>
{
    var _S6 : vec2<f32> = ForwardOcclusionTexels_occlusion_0(texel_1);
    (*nearness_0) = _S6.y;
    return vec3<f32>(_S6.x, 0.0f, 0.0f);
}

fn gtao_same_surface_0( nearness_1 : f32,  expected_0 : f32) -> f32
{
    var strayed_0 : f32 = (nearness_1 / max(expected_0, 1.00000001168609742e-07f) - 1.0f) / 0.0099999997764825821f;
    return 1.0f / (1.0f + strayed_0 * strayed_0);
}

fn gtao_upsample_values_0( pixel_0 : vec2<i32>,  halfSize_0 : vec2<i32>,  nearness_2 : f32,  open_0 : vec3<f32>) -> vec3<f32>
{
    var _S7 : vec2<i32> = vec2<i32>(i32(1));
    var _S8 : vec2<i32> = pixel_0 - _S7;
    var _S9 : vec2<i32> = (_S8 >> (vec2<u32>(u32(1))));
    var _S10 : vec2<f32> = vec2<f32>(0.5f) * vec2<f32>((_S8 & (_S7)));
    var _S11 : vec3<f32> = vec3<f32>(0.0f);
    var range_0 : vec2<f32> = vec2<f32>(1.0e+06f, 0.0f);
    var i_0 : i32 = i32(0);
    var total_0 : vec3<f32> = _S11;
    var weights_1 : f32 = 0.0f;
    loop
    {
        if((i_0 < i32(4)))
        {
        }
        else
        {
            break;
        }
        var corner_2 : vec2<i32> = vec2<i32>((i_0 & (i32(1))), (i_0 >> (u32(1))));
        var _S12 : vec2<i32> = _S9 + corner_2;
        var at_0 : vec2<i32> = clamp(_S12, vec2<i32>(i32(0)), halfSize_0 - _S7);
        var surface_0 : f32;
        var _S13 : vec3<f32> = GtaoOcclusionValues_value_0(at_0, &(surface_0));
        var axis_2 : vec2<f32> = mix(vec2<f32>(1.0f) - _S10, _S10, vec2<f32>(corner_2));
        var weight_0 : f32 = axis_2.x * axis_2.y * gtao_same_surface_0(surface_0, nearness_2);
        var total_1 : vec3<f32> = total_0 + vec3<f32>(weight_0) * _S13;
        var weights_2 : f32 = weights_1 + weight_0;
        var reach_1 : vec2<f32>;
        if((any((at_0 != _S12))))
        {
            reach_1 = vec2<f32>(0.0f, 1.0e+06f);
        }
        else
        {
            reach_1 = vec2<f32>(surface_0);
        }
        var _S14 : vec2<f32> = vec2<f32>(min(range_0.x, reach_1.x), max(range_0.y, reach_1.y));
        var _S15 : i32 = i_0 + i32(1);
        range_0 = _S14;
        i_0 = _S15;
        total_0 = total_1;
        weights_1 = weights_2;
    }
    var _S16 : f32 = range_0.y;
    var _S17 : f32 = range_0.x;
    var slack_0 : f32 = 0.5f * (_S16 - _S17);
    return mix(open_0, total_0 / vec3<f32>(weights_1), vec3<f32>(gtao_same_surface_0(clamp(nearness_2, _S17 - slack_0, _S16 + slack_0), nearness_2)));
}

struct SkyLight_0
{
     irradiance_0 : vec3<f32>,
     reflection_0 : vec3<f32>,
     energy_0 : vec2<f32>,
};

struct SkySeen_0
{
     diffuse_0 : vec3<f32>,
     mirror_0 : vec3<f32>,
};

fn share_below_horizon_0( height_2 : f32,  roughness_0 : f32) -> f32
{
    var sharpness_0 : f32 = 0.5f * (1.0f / max(roughness_0 * roughness_0, 9.9999997473787516e-05f) + sqrt(roughness_0));
    return 0.5f - 0.5f * sharpness_0 * height_2 / sqrt(1.0f + (sharpness_0 * sharpness_0 - 1.0f) * height_2 * height_2);
}

fn ForwardAmbientMaps_energy_0( nDotV_0 : f32,  roughness_1 : f32) -> vec2<f32>
{
    return (textureSampleLevel((brdfLut_0), (iblSampler_0), (vec2<f32>(nDotV_0, roughness_1)), (0.0f))).xy;
}

fn turn_about_up_0( dir_2 : vec3<f32>,  yaw_0 : f32) -> vec3<f32>
{
    var c_0 : f32 = cos(yaw_0);
    var s_0 : f32 = sin(yaw_0);
    var _S18 : f32 = dir_2.x;
    var _S19 : f32 = dir_2.z;
    return vec3<f32>(c_0 * _S18 + s_0 * _S19, dir_2.y, c_0 * _S19 - s_0 * _S18);
}

fn ForwardAmbientMaps_irradiance_0( n_0 : vec3<f32>) -> vec3<f32>
{
    return (textureSampleLevel((irradianceMap_0), (iblSampler_0), (n_0), (0.0f))).xyz * vec3<f32>(iblParams_0.enabled_maxmip_intensity_0.z);
}

fn ForwardAmbientMaps_reflection_0( r_0 : vec3<f32>,  roughness_2 : f32) -> vec3<f32>
{
    return (textureSampleLevel((prefilteredMap_0), (iblSampler_0), (r_0), (roughness_2 * iblParams_0.enabled_maxmip_intensity_0.y))).xyz * vec3<f32>(iblParams_0.enabled_maxmip_intensity_0.z);
}

fn hemisphere_irradiance_0( n_1 : vec3<f32>) -> vec3<f32>
{
    var _S20 : f32 = n_1.y;
    return mix(vec3<f32>(0.18000000715255737f, 0.15999999642372131f, 0.15000000596046448f) * vec3<f32>(0.69999998807907104f), mix(vec3<f32>(0.55000001192092896f, 0.62000000476837158f, 0.72000002861022949f), vec3<f32>(0.090000003576278687f, 0.15999999642372131f, 0.34999999403953552f), vec3<f32>(pow(clamp(_S20, 0.0f, 1.0f), 0.69999998807907104f))), vec3<f32>(clamp(_S20 * 0.5f + 0.5f, 0.0f, 1.0f)));
}

fn sky_gradient_0( dir_3 : vec3<f32>) -> vec3<f32>
{
    var _S21 : f32 = dir_3.y;
    if((_S21 >= 0.0f))
    {
        return mix(vec3<f32>(0.55000001192092896f, 0.62000000476837158f, 0.72000002861022949f), vec3<f32>(0.090000003576278687f, 0.15999999642372131f, 0.34999999403953552f), vec3<f32>(pow(clamp(_S21, 0.0f, 1.0f), 0.69999998807907104f)));
    }
    else
    {
        return mix(vec3<f32>(0.55000001192092896f, 0.62000000476837158f, 0.72000002861022949f), vec3<f32>(0.18000000715255737f, 0.15999999642372131f, 0.15000000596046448f), vec3<f32>(clamp(- _S21 * 3.0f, 0.0f, 1.0f)));
    }
}

fn sky_light_0( baked_0 : bool,  sky_yaw_0 : f32,  ground_1 : vec3<f32>,  n_2 : vec3<f32>,  r_1 : vec3<f32>,  n_dot_v_0 : f32,  roughness_3 : f32,  surfaceEnergy_0 : vec2<f32>,  seen_1 : SkySeen_0) -> SkyLight_0
{
    var down_2 : f32 = share_below_horizon_0(n_2.y, 1.0f);
    var aside_1 : f32 = share_below_horizon_0(r_1.y, roughness_3);
    var lit_0 : vec3<f32>;
    var irradiance_1 : vec3<f32>;
    var reflection_1 : vec3<f32>;
    var energy_1 : vec2<f32>;
    if(baked_0)
    {
        var _S22 : vec2<f32> = ForwardAmbientMaps_energy_0(max(n_dot_v_0, 0.0f), roughness_3);
        var _S23 : vec3<f32> = ForwardAmbientMaps_irradiance_0(turn_about_up_0(n_2, sky_yaw_0));
        var _S24 : vec3<f32> = ForwardAmbientMaps_reflection_0(turn_about_up_0(r_1, sky_yaw_0), roughness_3);
        if((all(((ground_1 <= vec3<f32>(0.0f))))))
        {
            var irradiance_2 : vec3<f32> = _S23 * vec3<f32>(mix(seen_1.diffuse_0.x, seen_1.diffuse_0.y, down_2));
            var reflection_2 : vec3<f32> = _S24 * vec3<f32>(mix(seen_1.mirror_0.x, seen_1.mirror_0.y, aside_1));
            if(((max(seen_1.diffuse_0.z, seen_1.mirror_0.z)) > 0.0f))
            {
                lit_0 = ForwardAmbientMaps_irradiance_0(vec3<f32>(0.0f, -1.0f, 0.0f));
            }
            else
            {
                lit_0 = ground_1;
            }
            irradiance_1 = irradiance_2;
            reflection_1 = reflection_2;
        }
        else
        {
            var _S25 : vec3<f32> = _S23 * vec3<f32>(seen_1.diffuse_0.x) + ground_1 * vec3<f32>((down_2 * seen_1.diffuse_0.y));
            var _S26 : vec3<f32> = _S24 * vec3<f32>(seen_1.mirror_0.x) + ground_1 * vec3<f32>((aside_1 * seen_1.mirror_0.y));
            lit_0 = ground_1;
            irradiance_1 = _S25;
            reflection_1 = _S26;
        }
        energy_1 = _S22;
    }
    else
    {
        var irradiance_3 : vec3<f32> = hemisphere_irradiance_0(n_2) * vec3<f32>(mix(seen_1.diffuse_0.x, seen_1.diffuse_0.y, down_2));
        var _S27 : vec3<f32> = mix(sky_gradient_0(r_1) * vec3<f32>(mix(seen_1.mirror_0.x, seen_1.mirror_0.y, aside_1)), irradiance_3, vec3<f32>((roughness_3 * roughness_3)));
        lit_0 = hemisphere_irradiance_0(vec3<f32>(0.0f, -1.0f, 0.0f));
        energy_1 = surfaceEnergy_0;
        irradiance_1 = irradiance_3;
        reflection_1 = _S27;
    }
    var light_0 : SkyLight_0;
    light_0.irradiance_0 = irradiance_1 + lit_0 * vec3<f32>(seen_1.diffuse_0.z);
    light_0.reflection_0 = reflection_1 + lit_0 * vec3<f32>(seen_1.mirror_0.z);
    light_0.energy_0 = energy_1;
    return light_0;
}

fn multiscatter_gain_0( energy_2 : vec2<f32>,  reflectance_0 : vec4<f32>) -> vec3<f32>
{
    return vec3<f32>(1.0f) + reflectance_0.xyz * vec3<f32>((1.0f / max(energy_2.x + energy_2.y, 0.0010000000474974513f) - 1.0f));
}

fn specular_albedo_0( energy_3 : vec2<f32>,  reflectance_1 : vec4<f32>) -> vec3<f32>
{
    return multiscatter_gain_0(energy_3, reflectance_1) * (reflectance_1.xyz * vec3<f32>(energy_3.x) + vec3<f32>((reflectance_1.w * energy_3.y)));
}

fn ambient_split_sum_0( irradiance_4 : vec3<f32>,  reflection_3 : vec3<f32>,  albedo_0 : vec3<f32>,  metallic_0 : f32,  reflectance_2 : vec4<f32>,  energy_4 : vec2<f32>) -> vec3<f32>
{
    var specularAlbedo_0 : vec3<f32> = specular_albedo_0(energy_4, reflectance_2);
    return saturate(vec3<f32>(1.0f) - specularAlbedo_0) * vec3<f32>((1.0f - metallic_0)) * albedo_0 * irradiance_4 + reflection_3 * specularAlbedo_0;
}

fn sky_ambient_0( baked_1 : bool,  sky_yaw_1 : f32,  ground_2 : vec3<f32>,  n_3 : vec3<f32>,  v_0 : vec3<f32>,  albedo_1 : vec3<f32>,  metallic_1 : f32,  roughness_4 : f32,  reflectance_3 : vec4<f32>,  surfaceEnergy_1 : vec2<f32>,  seen_2 : SkySeen_0) -> vec3<f32>
{
    var _S28 : SkyLight_0 = sky_light_0(baked_1, sky_yaw_1, ground_2, n_3, reflect(- v_0, n_3), dot(n_3, v_0), roughness_4, surfaceEnergy_1, seen_2);
    return ambient_split_sum_0(_S28.irradiance_0, _S28.reflection_0, albedo_1, metallic_1, reflectance_3, _S28.energy_0);
}

fn sky_all_seen_0() -> SkySeen_0
{
    var seen_3 : SkySeen_0;
    const _S29 : vec3<f32> = vec3<f32>(1.0f, 1.0f, 0.0f);
    seen_3.diffuse_0 = _S29;
    seen_3.mirror_0 = _S29;
    return seen_3;
}

fn ForwardSkyVisibility_texel_0( place_1 : vec3<f32>) -> vec4<f32>
{
    return (textureSampleLevel((skyVisibility_0), (iblSampler_0), (place_1), (0.0f)));
}

fn sky_mean_height_0( height_3 : f32) -> f32
{
    return mix(0.42441320419311523f, 0.66666668653488159f, height_3 * height_3);
}

fn sky_shares_0( sky_2 : vec4<f32>,  ground_3 : vec4<f32>,  lit_1 : vec4<f32>,  toward_0 : vec3<f32>,  high_0 : f32,  reach_2 : f32) -> vec3<f32>
{
    var half_moments_0 : vec4<f32> = vec4<f32>(1.0f, reach_2 * toward_0.x, 2.0f * (high_0 - 0.5f), reach_2 * toward_0.z);
    return saturate(vec3<f32>(dot(sky_2, half_moments_0), dot(ground_3, half_moments_0), dot(lit_1, vec4<f32>(1.0f, vec3<f32>(reach_2) * toward_0)))) * vec3<f32>(1.0f, 1.0f, 3.3333332538604736f);
}

fn sky_seen_0( grid_0 : ptr<function, SkyVisibilityGrid_std140_0>,  position_2 : vec3<f32>,  n_4 : vec3<f32>,  v_1 : vec3<f32>,  roughness_5 : f32) -> SkySeen_0
{
    var _S30 : vec4<f32> = (*grid_0).extent_cell_0;
    var cell_0 : f32 = (*grid_0).extent_cell_0.w;
    if((cell_0 <= 0.0f))
    {
        return sky_all_seen_0();
    }
    var extent_0 : vec3<f32> = _S30.xyz;
    var _S31 : f32 = extent_0.z;
    var turn_0 : mat3x3<f32> = mat3x3<f32>((*grid_0).across_1.xyz * vec3<f32>(extent_0.x), (*grid_0).up_0.xyz * vec3<f32>(extent_0.y), (*grid_0).along_0.xyz * vec3<f32>(_S31));
    var normal_0 : vec3<f32> = normalize((((n_4) * (turn_0))));
    var mirror_1 : vec3<f32> = normalize((((reflect(- v_1, n_4)) * (turn_0))));
    var at_1 : vec4<f32> = vec4<f32>(position_2, 1.0f);
    var _S32 : f32 = 0.5f * cell_0;
    var _S33 : vec3<f32> = vec3<f32>(dot((*grid_0).across_1, at_1), dot((*grid_0).up_0, at_1), dot((*grid_0).along_0, at_1)) + normal_0 * (vec3<f32>(_S32) / extent_0);
    var place_2 : vec3<f32> = _S33;
    var rim_0 : f32 = _S32 / _S31;
    place_2[i32(2)] = clamp(_S33.z, rim_0, 1.0f - rim_0);
    var _S34 : vec4<f32> = ForwardSkyVisibility_texel_0(vec3<f32>(place_2.xy, place_2.z / 3.0f));
    var _S35 : vec4<f32> = ForwardSkyVisibility_texel_0(vec3<f32>(place_2.xy, (place_2.z + 1.0f) / 3.0f));
    var _S36 : vec4<f32> = ForwardSkyVisibility_texel_0(vec3<f32>(place_2.xy, (place_2.z + 2.0f) / 3.0f));
    var seen_4 : SkySeen_0;
    seen_4.diffuse_0 = sky_shares_0(_S34, _S35, _S36, normal_0, sky_mean_height_0(normal_0.y), 0.66666668653488159f);
    var _S37 : f32 = mirror_1.y;
    seen_4.mirror_0 = sky_shares_0(_S34, _S35, _S36, mirror_1, mix(abs(_S37), sky_mean_height_0(_S37), roughness_5), mix(1.0f, 0.66666668653488159f, roughness_5));
    return seen_4;
}

fn ForwardContactTexels_occlusion_0( texel_2 : vec2<i32>) -> vec2<f32>
{
    var _S38 : vec3<i32> = vec3<i32>(texel_2, i32(0));
    return (textureLoad((ambientOcclusionTex_0), ((_S38)).xy, ((_S38)).z)).zy;
}

fn GtaoOcclusionValues_value_1( texel_3 : vec2<i32>,  nearness_3 : ptr<function, f32>) -> vec3<f32>
{
    var _S39 : vec2<f32> = ForwardContactTexels_occlusion_0(texel_3);
    (*nearness_3) = _S39.y;
    return vec3<f32>(_S39.x, 0.0f, 0.0f);
}

fn gtao_upsample_values_1( pixel_1 : vec2<i32>,  halfSize_1 : vec2<i32>,  nearness_4 : f32,  open_1 : vec3<f32>) -> vec3<f32>
{
    var _S40 : vec2<i32> = vec2<i32>(i32(1));
    var _S41 : vec2<i32> = pixel_1 - _S40;
    var _S42 : vec2<i32> = (_S41 >> (vec2<u32>(u32(1))));
    var _S43 : vec2<f32> = vec2<f32>(0.5f) * vec2<f32>((_S41 & (_S40)));
    var _S44 : vec3<f32> = vec3<f32>(0.0f);
    var range_1 : vec2<f32> = vec2<f32>(1.0e+06f, 0.0f);
    var i_1 : i32 = i32(0);
    var total_2 : vec3<f32> = _S44;
    var weights_3 : f32 = 0.0f;
    loop
    {
        if((i_1 < i32(4)))
        {
        }
        else
        {
            break;
        }
        var corner_3 : vec2<i32> = vec2<i32>((i_1 & (i32(1))), (i_1 >> (u32(1))));
        var _S45 : vec2<i32> = _S42 + corner_3;
        var at_2 : vec2<i32> = clamp(_S45, vec2<i32>(i32(0)), halfSize_1 - _S40);
        var surface_1 : f32;
        var _S46 : vec3<f32> = GtaoOcclusionValues_value_1(at_2, &(surface_1));
        var axis_3 : vec2<f32> = mix(vec2<f32>(1.0f) - _S43, _S43, vec2<f32>(corner_3));
        var weight_1 : f32 = axis_3.x * axis_3.y * gtao_same_surface_0(surface_1, nearness_4);
        var total_3 : vec3<f32> = total_2 + vec3<f32>(weight_1) * _S46;
        var weights_4 : f32 = weights_3 + weight_1;
        var reach_3 : vec2<f32>;
        if((any((at_2 != _S45))))
        {
            reach_3 = vec2<f32>(0.0f, 1.0e+06f);
        }
        else
        {
            reach_3 = vec2<f32>(surface_1);
        }
        var _S47 : vec2<f32> = vec2<f32>(min(range_1.x, reach_3.x), max(range_1.y, reach_3.y));
        var _S48 : i32 = i_1 + i32(1);
        range_1 = _S47;
        i_1 = _S48;
        total_2 = total_3;
        weights_3 = weights_4;
    }
    var _S49 : f32 = range_1.y;
    var _S50 : f32 = range_1.x;
    var slack_1 : f32 = 0.5f * (_S49 - _S50);
    return mix(open_1, total_2 / vec3<f32>(weights_3), vec3<f32>(gtao_same_surface_0(clamp(nearness_4, _S50 - slack_1, _S49 + slack_1), nearness_4)));
}

struct CascadeLayer_0
{
     cascade_0 : i32,
};

struct LightRowTaps_0
{
     taps_0 : CascadeLayer_0,
};

fn fullscreen_ndc_uv_y_sign_0() -> f32
{
    return -1.0f;
}

fn light_rows_0( uv_0 : vec2<f32>) -> vec2<f32>
{
    return vec2<f32>(uv_0.x, uv_0.y * fullscreen_ndc_uv_y_sign_0());
}

fn FrameCascadeMap_depth_0( cascade_1 : i32,  uv_1 : vec2<f32>) -> f32
{
    var _S51 : f32 = uv_1.x;
    var _S52 : bool;
    if((_S51 < 0.0f))
    {
        _S52 = true;
    }
    else
    {
        _S52 = (_S51 >= 1.0f);
    }
    if(_S52)
    {
        _S52 = true;
    }
    else
    {
        _S52 = ((uv_1.y) < 0.0f);
    }
    if(_S52)
    {
        _S52 = true;
    }
    else
    {
        _S52 = ((uv_1.y) >= 1.0f);
    }
    if(_S52)
    {
        return 1.0f;
    }
    var width_0 : u32;
    var height_4 : u32;
    var layers_0 : u32;
    {var dim = textureDimensions((shadowMap_0));((width_0)) = dim.x;((height_4)) = dim.y;((layers_0)) = textureNumLayers((shadowMap_0));};
    var _S53 : vec4<i32> = vec4<i32>(vec2<i32>(uv_1 * vec2<f32>(f32(width_0), f32(height_4))), cascade_1, i32(0));
    return (textureLoad((shadowMap_0), ((_S53)).xy, i32(((_S53)).z), ((_S53)).w));
}

fn CascadeLayer_depth_0( this_0 : CascadeLayer_0,  uv_2 : vec2<f32>) -> f32
{
    return FrameCascadeMap_depth_0(this_0.cascade_0, uv_2);
}

fn LightRowTaps_depth_0( this_1 : LightRowTaps_0,  at_3 : vec2<f32>) -> f32
{
    return CascadeLayer_depth_0(this_1.taps_0, light_rows_0(at_3));
}

fn FrameCascadeMap_lit_0( cascade_2 : i32,  uv_3 : vec2<f32>,  reference_0 : f32) -> f32
{
    var _S54 : f32 = uv_3.x;
    var _S55 : bool;
    if((_S54 >= 0.0f))
    {
        _S55 = (_S54 <= 1.0f);
    }
    else
    {
        _S55 = false;
    }
    if(_S55)
    {
        _S55 = ((uv_3.y) >= 0.0f);
    }
    else
    {
        _S55 = false;
    }
    if(_S55)
    {
        _S55 = ((uv_3.y) <= 1.0f);
    }
    else
    {
        _S55 = false;
    }
    var _S56 : f32;
    if(_S55)
    {
        var _S57 : vec3<f32> = vec3<f32>(uv_3, f32(cascade_2));
        _S56 = (textureSampleCompareLevel((shadowMap_0), (shadowSampler_0), ((_S57)).xy, i32(((_S57)).z), (reference_0)));
    }
    else
    {
        _S56 = 1.0f;
    }
    return _S56;
}

fn CascadeLayer_lit_0( this_2 : CascadeLayer_0,  uv_4 : vec2<f32>,  reference_1 : f32) -> f32
{
    return FrameCascadeMap_lit_0(this_2.cascade_0, uv_4, reference_1);
}

fn LightRowTaps_lit_0( this_3 : LightRowTaps_0,  at_4 : vec2<f32>,  reference_2 : f32) -> f32
{
    return CascadeLayer_lit_0(this_3.taps_0, light_rows_0(at_4), reference_2);
}

fn golden_turn_0( direction_0 : vec2<f32>) -> vec2<f32>
{
    var _S58 : f32 = direction_0.x;
    var _S59 : f32 = direction_0.y;
    return vec2<f32>(_S58 * -0.7373688817024231f - _S59 * 0.67549031972885132f, _S58 * 0.67549031972885132f + _S59 * -0.7373688817024231f);
}

fn soft_visibility_0( taps_1 : LightRowTaps_0,  uv_5 : vec2<f32>,  texel_4 : f32,  reference_3 : f32,  uv_depth_slope_0 : vec2<f32>,  reach_4 : f32,  least_0 : f32) -> f32
{
    var r_2 : f32;
    var _S60 : f32 = least_0 + texel_4;
    var _S61 : f32 = max(reach_4 * reference_3, least_0) + texel_4;
    const _S62 : vec2<f32> = vec2<f32>(1.0f, 0.0f);
    var turn_1 : vec2<f32> = _S62;
    var i_2 : i32 = i32(0);
    var gaps_0 : f32 = 0.0f;
    var weights_5 : f32 = 0.0f;
    var open_2 : f32 = 0.0f;
    loop
    {
        if((i_2 < i32(24)))
        {
        }
        else
        {
            break;
        }
        var _S63 : bool = (i_2 < i32(8));
        if(_S63)
        {
            r_2 = _S60 * sqrt((f32(i_2) + 0.5f) / 8.0f);
        }
        else
        {
            r_2 = _S60 * pow(_S61 / _S60, (f32(i_2 - i32(8)) + 0.5f) / 16.0f);
        }
        var offset_0 : vec2<f32> = turn_1 * vec2<f32>(r_2);
        var _S64 : vec2<f32> = golden_turn_0(turn_1);
        var gap_0 : f32 = min(reference_3 + dot(uv_depth_slope_0, offset_0), 1.0f) - LightRowTaps_depth_0(taps_1, uv_5 + offset_0);
        if((gap_0 > 0.0f))
        {
            var _S65 : f32 = min((reach_4 * gap_0 + _S60) / r_2, 1.0f);
            var share_0 : f32 = _S65 * _S65;
            var share_1 : f32 = share_0 * share_0;
            var weights_6 : f32 = weights_5 + share_1;
            gaps_0 = gaps_0 + share_1 * gap_0;
            weights_5 = weights_6;
        }
        else
        {
            var open_3 : f32;
            if(_S63)
            {
                open_3 = open_2 + 0.125f;
            }
            else
            {
                open_3 = open_2;
            }
            open_2 = open_3;
        }
        var _S66 : i32 = i_2 + i32(1);
        turn_1 = _S64;
        i_2 = _S66;
    }
    if((weights_5 <= 0.0f))
    {
        return 1.0f;
    }
    var _S67 : f32 = max(reach_4 * gaps_0 / weights_5, least_0);
    turn_1 = _S62;
    i_2 = i32(0);
    r_2 = 0.0f;
    loop
    {
        if((i_2 < i32(32)))
        {
        }
        else
        {
            break;
        }
        var r_3 : f32 = _S67 * sqrt((f32(i_2) + 0.5f) / 32.0f);
        var offset_1 : vec2<f32> = turn_1 * vec2<f32>(r_3);
        var _S68 : vec2<f32> = golden_turn_0(turn_1);
        var lit_2 : f32 = r_2 + LightRowTaps_lit_0(taps_1, uv_5 + offset_1, min(reference_3 + dot(uv_depth_slope_0, offset_1), 1.0f) - 0.80000001192092896f * open_2 * max(r_3 - _S60, 0.0f) / reach_4);
        var _S69 : i32 = i_2 + i32(1);
        turn_1 = _S68;
        i_2 = _S69;
        r_2 = lit_2;
    }
    return r_2 / 32.0f;
}

fn LightRowTaps_x24init_0( taps_2 : CascadeLayer_0) -> LightRowTaps_0
{
    var _S70 : LightRowTaps_0;
    _S70.taps_0 = taps_2;
    return _S70;
}

fn pcf_visibility_0( taps_3 : CascadeLayer_0,  uv_6 : vec2<f32>,  texel_5 : vec2<f32>,  reference_4 : f32,  uv_depth_slope_1 : vec2<f32>,  radius_0 : i32) -> f32
{
    var _S71 : i32 = - radius_0;
    var y_0 : i32 = _S71;
    var sum_0 : f32 = 0.0f;
    loop
    {
        if((y_0 <= radius_0))
        {
        }
        else
        {
            break;
        }
        var x_0 : i32 = _S71;
        loop
        {
            if((x_0 <= radius_0))
            {
            }
            else
            {
                break;
            }
            var offset_2 : vec2<f32> = vec2<f32>(f32(x_0), f32(y_0)) * texel_5;
            var sum_1 : f32 = sum_0 + CascadeLayer_lit_0(taps_3, uv_6 + offset_2, reference_4 + dot(uv_depth_slope_1, offset_2));
            x_0 = x_0 + i32(1);
            sum_0 = sum_1;
        }
        y_0 = y_0 + i32(1);
    }
    var _S72 : i32 = i32(2) * radius_0 + i32(1);
    return sum_0 / f32(_S72 * _S72);
}

struct CascadeHit_0
{
     uv_7 : vec2<f32>,
     depth_1 : f32,
     inside_0 : bool,
};

fn cascade_bias_0( nDotL_0 : f32,  biasScale_0 : f32) -> f32
{
    return max(0.0020000000949949026f * (1.0f - nDotL_0), 0.00050000002374872565f) * biasScale_0;
}

fn receiver_plane_depth_slope_0( light_space_1 : mat4x4<f32>,  n_5 : vec3<f32>,  uv_y_sign_0 : f32) -> vec2<f32>
{
    var ax_0 : vec3<f32> = light_space_1[i32(0)].xyz;
    var ay_0 : vec3<f32> = light_space_1[i32(1)].xyz;
    var az_0 : vec3<f32> = light_space_1[i32(2)].xyz;
    var light_axis_0 : vec3<f32> = cross(ax_0, ay_0);
    var mx_0 : f32 = dot(n_5, cross(ay_0, az_0));
    var my_0 : f32 = dot(n_5, cross(az_0, ax_0));
    var mz_0 : f32 = dot(n_5, light_axis_0);
    var floor_z_0 : f32 = 0.10000000149011612f * length(light_axis_0);
    var denom_1 : f32;
    if((mz_0 >= 0.0f))
    {
        denom_1 = max(mz_0, floor_z_0);
    }
    else
    {
        denom_1 = min(mz_0, - floor_z_0);
    }
    return vec2<f32>(-2.0f) * vec2<f32>(mx_0, my_0 * uv_y_sign_0) / vec2<f32>(denom_1);
}

fn cascade_depth_slope_0( lightSpace_0 : mat4x4<f32>,  n_6 : vec3<f32>) -> vec2<f32>
{
    return receiver_plane_depth_slope_0(lightSpace_0, n_6, fullscreen_ndc_uv_y_sign_0());
}

fn cascade_cone_reach_0( lightSpace_1 : mat4x4<f32>) -> f32
{
    return 0.5f * length(lightSpace_1[i32(0)].xyz) / length(lightSpace_1[i32(2)].xyz);
}

fn pcf_disk_radius_0( radius_1 : i32) -> f32
{
    return 2.0f * sqrt(f32(radius_1 * (radius_1 + i32(1))) / 3.0f);
}

fn cascade_visibility_0( taps_4 : CascadeLayer_0,  lightSpace_2 : mat4x4<f32>,  hit_0 : CascadeHit_0,  n_7 : vec3<f32>,  nDotL_1 : f32,  biasScale_1 : f32,  texel_6 : vec2<f32>,  radius_2 : i32,  sunTan_0 : f32) -> f32
{
    var reference_5 : f32 = hit_0.depth_1 - cascade_bias_0(nDotL_1, biasScale_1);
    var slope_0 : vec2<f32> = cascade_depth_slope_0(lightSpace_2, n_7);
    if((sunTan_0 <= 0.0f))
    {
        return pcf_visibility_0(taps_4, hit_0.uv_7, texel_6, reference_5, slope_0, radius_2);
    }
    var _S73 : f32 = texel_6.x;
    return soft_visibility_0(LightRowTaps_x24init_0(taps_4), light_rows_0(hit_0.uv_7), _S73, reference_5, light_rows_0(slope_0), sunTan_0 * cascade_cone_reach_0(lightSpace_2), pcf_disk_radius_0(radius_2) * _S73);
}

fn CascadeLayer_x24init_0( cascade_3 : i32) -> CascadeLayer_0
{
    var _S74 : CascadeLayer_0;
    _S74.cascade_0 = cascade_3;
    return _S74;
}

struct SurfaceLayers_0
{
     coat_0 : f32,
     coat_roughness_0 : f32,
     coat_normal_0 : vec3<f32>,
     coat_energy_0 : vec2<f32>,
     sheen_1 : vec3<f32>,
     sheen_roughness_0 : f32,
     sheen_seen_0 : f32,
     anisotropy_1 : f32,
     stretch_0 : vec3<f32>,
     stretch_alpha_0 : vec2<f32>,
};

fn stretched_mirror_normal_0( n_8 : vec3<f32>,  v_2 : vec3<f32>,  stretch_1 : vec3<f32>,  roughness_6 : f32,  strength_0 : f32) -> vec3<f32>
{
    var across_3 : vec3<f32> = cross(n_8, stretch_1);
    var band_0 : vec3<f32> = v_2 - across_3 * vec3<f32>(dot(across_3, v_2));
    if(((dot(band_0, band_0)) < 9.9999997473787516e-05f))
    {
        return n_8;
    }
    var even_0 : f32 = 1.0f - strength_0 * (1.0f - roughness_6);
    var even_1 : f32 = even_0 * even_0;
    return normalize(mix(normalize(band_0), n_8, vec3<f32>((even_1 * even_1))));
}

fn surface_sky_0( baked_2 : bool,  sky_yaw_2 : f32,  ground_4 : vec3<f32>,  grid_1 : ptr<function, SkyVisibilityGrid_std140_0>,  position_3 : vec3<f32>,  n_9 : vec3<f32>,  v_3 : vec3<f32>,  roughness_7 : f32,  energy_5 : vec2<f32>,  layers_1 : SurfaceLayers_0,  bent_0 : vec3<f32>) -> SkyLight_0
{
    var _S75 : SkySeen_0 = sky_seen_0(&((*grid_1)), position_3, n_9, v_3, roughness_7);
    var seen_5 : SkySeen_0 = _S75;
    var _S76 : bool = ((layers_1.anisotropy_1) > 0.0f);
    var mirror_2 : vec3<f32>;
    if(_S76)
    {
        var mirror_3 : vec3<f32> = stretched_mirror_normal_0(n_9, v_3, layers_1.stretch_0, roughness_7, layers_1.anisotropy_1);
        var _S77 : SkySeen_0 = sky_seen_0(&((*grid_1)), position_3, mirror_3, v_3, roughness_7);
        seen_5.mirror_0 = _S77.mirror_0;
        mirror_2 = mirror_3;
    }
    else
    {
        mirror_2 = n_9;
    }
    var sky_3 : SkyLight_0 = sky_light_0(baked_2, sky_yaw_2, ground_4, bent_0, reflect(- v_3, mirror_2), dot(n_9, v_3), roughness_7, energy_5, seen_5);
    if(_S76)
    {
        sky_3.energy_0 = energy_5;
    }
    return sky_3;
}

struct SsrHit_0
{
     place_3 : vec3<f32>,
     share_2 : f32,
};

struct SsrRay_0
{
     start_0 : vec3<f32>,
     step_0 : vec3<f32>,
     reach_5 : f32,
};

fn ssr_level_size_0( size_0 : vec2<i32>,  level_0 : i32) -> vec2<i32>
{
    return max((size_0 >> (vec2<u32>(u32(level_0)))), vec2<i32>(i32(1), i32(1)));
}

fn ssr_texel_0( ray_0 : SsrRay_0,  t_0 : f32,  size_1 : vec2<i32>,  level_1 : i32) -> vec2<i32>
{
    var _S78 : vec2<f32> = ray_0.step_0.xy;
    var _S79 : vec2<i32> = vec2<i32>(i32(1));
    return min(((clamp(vec2<i32>(floor(ray_0.start_0.xy + _S78 * vec2<f32>(t_0) + vec2<f32>(0.0099999997764825821f) * vec2<f32>((vec2<i32>(sign((_S78))))))), vec2<i32>(i32(0), i32(0)), size_1 - _S79)) >> (vec2<u32>(u32(level_1)))), ssr_level_size_0(size_1, level_1) - _S79);
}

fn ssr_way_0( border_0 : f32,  start_1 : f32,  step_1 : f32) -> f32
{
    var _S80 : f32;
    if(step_1 == 0.0f)
    {
        _S80 = 1.0e+09f;
    }
    else
    {
        _S80 = (border_0 - start_1) / step_1;
    }
    return _S80;
}

fn ssr_leaves_0( ray_1 : SsrRay_0,  texel_7 : vec2<i32>,  size_2 : vec2<i32>,  level_2 : i32) -> f32
{
    var count_0 : vec2<i32> = ssr_level_size_0(size_2, level_2);
    var _S81 : u32 = u32(level_2);
    var low_0 : vec2<i32> = (texel_7 << (vec2<u32>(_S81)));
    var _S82 : i32;
    if(((texel_7.x + i32(1)) >= (count_0.x)))
    {
        _S82 = size_2.x;
    }
    else
    {
        _S82 = low_0.x + ((i32(1) << (_S81)));
    }
    var _S83 : i32;
    if(((texel_7.y + i32(1)) >= (count_0.y)))
    {
        _S83 = size_2.y;
    }
    else
    {
        _S83 = low_0.y + ((i32(1) << (_S81)));
    }
    var _S84 : f32 = ray_1.step_0.x;
    if((_S84 > 0.0f))
    {
    }
    else
    {
        _S82 = low_0.x;
    }
    var _S85 : f32 = ssr_way_0(f32(_S82), ray_1.start_0.x, _S84);
    var _S86 : f32 = ray_1.step_0.y;
    if((_S86 > 0.0f))
    {
        _S82 = _S83;
    }
    else
    {
        _S82 = low_0.y;
    }
    return min(_S85, ssr_way_0(f32(_S82), ray_1.start_0.y, _S86));
}

fn PictureDepths_nearest_0( texel_8 : vec2<i32>,  level_3 : i32) -> f32
{
    if(level_3 == i32(0))
    {
        var _S87 : vec3<i32> = vec3<i32>(texel_8, i32(0));
        return (textureLoad((gbufferDepth_0), ((_S87)).xy, ((_S87)).z));
    }
    var _S88 : vec3<i32> = vec3<i32>(texel_8, level_3 - i32(1));
    return (textureLoad((nearestDepths_0), ((_S88)).xy, ((_S88)).z).x);
}

fn ssr_back_0( depth_2 : f32,  infinity_0 : f32) -> f32
{
    return infinity_0 + (depth_2 - infinity_0) / 1.0299999713897705f;
}

fn fullscreen_uv_to_ndc_0( uv_8 : vec2<f32>) -> vec2<f32>
{
    return vec2<f32>(uv_8.x * 2.0f - 1.0f, 1.0f - uv_8.y * 2.0f);
}

fn ssr_rise_0( plane_0 : vec4<f32>,  uv_9 : vec2<f32>,  depth_3 : f32) -> f32
{
    return dot(plane_0, vec4<f32>(fullscreen_uv_to_ndc_0(uv_9), depth_3, 1.0f));
}

fn ssr_march_0( size_3 : vec2<i32>,  levels_0 : i32,  ray_2 : SsrRay_0,  plane_1 : vec4<f32>,  infinity_1 : f32,  steps_0 : i32) -> SsrHit_0
{
    var hit_1 : SsrHit_0;
    hit_1.place_3 = ray_2.start_0;
    hit_1.share_2 = 0.0f;
    var t_1 : f32 = ssr_leaves_0(ray_2, ssr_texel_0(ray_2, 0.0f, size_3, i32(0)), size_3, i32(0));
    var i_3 : i32 = i32(0);
    var level_4 : i32 = i32(0);
    loop
    {
        var _S89 : bool;
        if((i_3 < steps_0))
        {
            _S89 = (t_1 < (ray_2.reach_5));
        }
        else
        {
            _S89 = false;
        }
        if(_S89)
        {
        }
        else
        {
            break;
        }
        var texel_9 : vec2<i32> = ssr_texel_0(ray_2, t_1, size_3, level_4);
        var _S90 : f32 = max(min(ssr_leaves_0(ray_2, texel_9, size_3, level_4), ray_2.reach_5), t_1);
        var _S91 : f32 = ray_2.start_0.z;
        var _S92 : f32 = ray_2.step_0.z;
        var enters_0 : f32 = _S91 + _S92 * t_1;
        var leaves_0 : f32 = _S91 + _S92 * _S90;
        var _S93 : f32 = PictureDepths_nearest_0(texel_9, level_4);
        if(((min(enters_0, leaves_0)) > _S93))
        {
            var _S94 : i32 = min(level_4 + i32(1), levels_0 - i32(1));
            t_1 = _S90;
            level_4 = _S94;
            i_3 = i_3 + i32(1);
            continue;
        }
        var falls_0 : f32;
        if((enters_0 > _S93))
        {
            falls_0 = clamp((_S93 - _S91) / _S92, t_1, _S90);
        }
        else
        {
            falls_0 = t_1;
        }
        if((level_4 > i32(0)))
        {
            var _S95 : i32 = level_4 - i32(1);
            t_1 = falls_0;
            level_4 = _S95;
            i_3 = i_3 + i32(1);
            continue;
        }
        var back_0 : f32 = ssr_back_0(_S93, infinity_1);
        var _S96 : f32 = min(max(enters_0, leaves_0), _S93);
        var uv_10 : vec2<f32> = (vec2<f32>(texel_9) + vec2<f32>(0.5f)) / vec2<f32>(size_3);
        var _S97 : bool;
        if((_S93 > 0.0f))
        {
            _S97 = (_S96 > back_0);
        }
        else
        {
            _S97 = false;
        }
        var _S98 : bool;
        if(_S97)
        {
            _S98 = ((ssr_rise_0(plane_1, uv_10, _S93)) > 0.0020000000949949026f);
        }
        else
        {
            _S98 = false;
        }
        if(_S98)
        {
            hit_1.place_3 = ray_2.start_0 + ray_2.step_0 * vec3<f32>(falls_0);
            hit_1.share_2 = saturate(2.0f * (_S96 - back_0) / (_S93 - back_0));
            return hit_1;
        }
        t_1 = _S90;
        i_3 = i_3 + i32(1);
    }
    return hit_1;
}

fn far_air_left_0( fog_5 : Fog_0,  distance_2 : f32) -> vec3<f32>
{
    return exp(- fog_5.far_takes_1 * vec3<f32>(distance_2));
}

fn far_air_light_0( fog_6 : Fog_0,  dir_4 : vec3<f32>) -> vec3<f32>
{
    var cosine_0 : f32 = dot(dir_4, fog_6.to_sun_1);
    var spread_0 : f32 = 1.6400001049041748f - 1.6000000238418579f * cosine_0;
    return (fog_6.far_molecules_1 + fog_6.far_haze_1 * vec3<f32>((0.71999990940093994f / (2.6400001049041748f * spread_0 * sqrt(spread_0))))) * vec3<f32>((0.059683103114366531f * (1.0f + cosine_0 * cosine_0))) + fog_6.far_glow_1;
}

fn through_far_air_0( fog_7 : Fog_0,  color_1 : vec3<f32>,  position_4 : vec3<f32>) -> vec3<f32>
{
    if(((fog_7.far_takes_1.x) <= 0.0f))
    {
        return color_1;
    }
    var way_2 : vec3<f32> = position_4 - fog_7.eye_1;
    var distance_3 : f32 = length(way_2);
    var left_1 : vec3<f32> = far_air_left_0(fog_7, distance_3);
    return hdr_safe_0(color_1 * left_1 + far_air_light_0(fog_7, way_2 / vec3<f32>(distance_3)) * (vec3<f32>(1.0f) - left_1));
}

fn seen_at_0( fog_8 : Fog_0,  color_2 : vec3<f32>,  position_5 : vec3<f32>) -> vec3<f32>
{
    return fogged_0(fog_8, through_far_air_0(fog_8, color_2, position_5), position_5);
}

fn gtao_upsample_0( pixel_2 : vec2<i32>,  halfSize_2 : vec2<i32>,  nearness_5 : f32) -> f32
{
    return gtao_upsample_values_0(pixel_2, halfSize_2, nearness_5, vec3<f32>(1.0f, 0.0f, 0.0f)).x;
}

fn has_sheen_0( layers_2 : SurfaceLayers_0) -> bool
{
    return ((max(layers_2.sheen_1.x, max(layers_2.sheen_1.y, layers_2.sheen_1.z))) > 0.0f);
}

fn sheen_albedo_0( layers_3 : SurfaceLayers_0) -> vec3<f32>
{
    return layers_3.sheen_1 * vec3<f32>(min(layers_3.sheen_seen_0, 1.0f));
}

fn sheen_transmission_0( layers_4 : SurfaceLayers_0) -> f32
{
    var kept_0 : vec3<f32> = sheen_albedo_0(layers_4);
    return 1.0f - max(kept_0.x, max(kept_0.y, kept_0.z));
}

fn coat_albedo_0( layers_5 : SurfaceLayers_0) -> f32
{
    return layers_5.coat_0 * specular_albedo_0(layers_5.coat_energy_0, vec4<f32>(0.039999999105930328f, 0.039999999105930328f, 0.039999999105930328f, 1.0f)).x;
}

fn coat_transmission_0( layers_6 : SurfaceLayers_0) -> f32
{
    return 1.0f - coat_albedo_0(layers_6);
}

fn layered_ambient_0( baked_3 : bool,  sky_yaw_3 : f32,  ground_5 : vec3<f32>,  grid_2 : ptr<function, SkyVisibilityGrid_std140_0>,  position_6 : vec3<f32>,  n_10 : vec3<f32>,  v_4 : vec3<f32>,  albedo_2 : vec3<f32>,  metallic_2 : f32,  roughness_8 : f32,  reflectance_4 : vec4<f32>,  energy_6 : vec2<f32>,  layers_7 : SurfaceLayers_0,  bent_1 : vec3<f32>) -> vec3<f32>
{
    var _S99 : SkyLight_0 = surface_sky_0(baked_3, sky_yaw_3, ground_5, &((*grid_2)), position_6, n_10, v_4, roughness_8, energy_6, layers_7, bent_1);
    var below_0 : vec3<f32> = ambient_split_sum_0(_S99.irradiance_0, _S99.reflection_0, albedo_2, metallic_2, reflectance_4, _S99.energy_0);
    var below_1 : vec3<f32>;
    if(has_sheen_0(layers_7))
    {
        below_1 = below_0 * vec3<f32>(sheen_transmission_0(layers_7)) + sheen_albedo_0(layers_7) * _S99.irradiance_0;
    }
    else
    {
        below_1 = below_0;
    }
    if(((layers_7.coat_0) <= 0.0f))
    {
        return below_1;
    }
    var _S100 : SkySeen_0 = sky_seen_0(&((*grid_2)), position_6, layers_7.coat_normal_0, v_4, layers_7.coat_roughness_0);
    return below_1 * vec3<f32>(coat_transmission_0(layers_7)) + sky_ambient_0(baked_3, sky_yaw_3, ground_5, layers_7.coat_normal_0, v_4, vec3<f32>(0.0f), 0.0f, layers_7.coat_roughness_0, vec4<f32>(0.039999999105930328f, 0.039999999105930328f, 0.039999999105930328f, 1.0f), layers_7.coat_energy_0, _S100) * vec3<f32>(layers_7.coat_0);
}

fn ForwardWayTexels_value_0( texel_10 : vec2<i32>,  nearness_6 : ptr<function, f32>) -> vec3<f32>
{
    var _S101 : vec3<i32> = vec3<i32>(texel_10, i32(0));
    var held_0 : vec4<f32> = (textureLoad((hiddenWayTex_0), ((_S101)).xy, ((_S101)).z));
    (*nearness_6) = held_0.w;
    return held_0.xyz;
}

fn gtao_upsample_values_2( pixel_3 : vec2<i32>,  halfSize_3 : vec2<i32>,  nearness_7 : f32,  open_4 : vec3<f32>) -> vec3<f32>
{
    var _S102 : vec2<i32> = vec2<i32>(i32(1));
    var _S103 : vec2<i32> = pixel_3 - _S102;
    var _S104 : vec2<i32> = (_S103 >> (vec2<u32>(u32(1))));
    var _S105 : vec2<f32> = vec2<f32>(0.5f) * vec2<f32>((_S103 & (_S102)));
    var _S106 : vec3<f32> = vec3<f32>(0.0f);
    var range_2 : vec2<f32> = vec2<f32>(1.0e+06f, 0.0f);
    var i_4 : i32 = i32(0);
    var total_4 : vec3<f32> = _S106;
    var weights_7 : f32 = 0.0f;
    loop
    {
        if((i_4 < i32(4)))
        {
        }
        else
        {
            break;
        }
        var corner_4 : vec2<i32> = vec2<i32>((i_4 & (i32(1))), (i_4 >> (u32(1))));
        var _S107 : vec2<i32> = _S104 + corner_4;
        var at_5 : vec2<i32> = clamp(_S107, vec2<i32>(i32(0)), halfSize_3 - _S102);
        var surface_2 : f32;
        var _S108 : vec3<f32> = ForwardWayTexels_value_0(at_5, &(surface_2));
        var axis_4 : vec2<f32> = mix(vec2<f32>(1.0f) - _S105, _S105, vec2<f32>(corner_4));
        var weight_2 : f32 = axis_4.x * axis_4.y * gtao_same_surface_0(surface_2, nearness_7);
        var total_5 : vec3<f32> = total_4 + vec3<f32>(weight_2) * _S108;
        var weights_8 : f32 = weights_7 + weight_2;
        var reach_6 : vec2<f32>;
        if((any((at_5 != _S107))))
        {
            reach_6 = vec2<f32>(0.0f, 1.0e+06f);
        }
        else
        {
            reach_6 = vec2<f32>(surface_2);
        }
        var _S109 : vec2<f32> = vec2<f32>(min(range_2.x, reach_6.x), max(range_2.y, reach_6.y));
        var _S110 : i32 = i_4 + i32(1);
        range_2 = _S109;
        i_4 = _S110;
        total_4 = total_5;
        weights_7 = weights_8;
    }
    var _S111 : f32 = range_2.y;
    var _S112 : f32 = range_2.x;
    var slack_2 : f32 = 0.5f * (_S111 - _S112);
    return mix(open_4, total_4 / vec3<f32>(weights_7), vec3<f32>(gtao_same_surface_0(clamp(nearness_7, _S112 - slack_2, _S111 + slack_2), nearness_7)));
}

struct FaceTaps_0
{
     slot_0 : i32,
};

struct PunctualShadow_0
{
     slot_1 : i32,
     nearPlane_0 : f32,
     farPlane_0 : f32,
};

fn punctual_shadow_depth_0( majorAxis_0 : f32,  nearPlane_1 : f32,  farPlane_1 : f32) -> f32
{
    return farPlane_1 * (majorAxis_0 - nearPlane_1) / ((farPlane_1 - nearPlane_1) * majorAxis_0);
}

struct PunctualShadowFace_0
{
     face_1 : u32,
     ndc_0 : vec2<f32>,
};

fn punctual_shadow_face_0( r_4 : vec3<f32>) -> PunctualShadowFace_0
{
    var a_0 : vec3<f32> = abs(r_4);
    var o_0 : PunctualShadowFace_0;
    var _S113 : f32 = a_0.x;
    var _S114 : f32 = a_0.y;
    var _S115 : bool;
    if((_S113 >= _S114))
    {
        _S115 = (_S113 >= (a_0.z));
    }
    else
    {
        _S115 = false;
    }
    var _S116 : u32;
    var ma_0 : f32;
    if(_S115)
    {
        var _S117 : bool = ((r_4.x) > 0.0f);
        if(_S117)
        {
            _S116 = u32(0);
        }
        else
        {
            _S116 = u32(1);
        }
        o_0.face_1 = _S116;
        if(_S117)
        {
            ma_0 = - r_4.z;
        }
        else
        {
            ma_0 = r_4.z;
        }
        o_0.ndc_0 = vec2<f32>(ma_0, - r_4.y);
        ma_0 = _S113;
    }
    else
    {
        var _S118 : f32 = a_0.z;
        if((_S114 >= _S118))
        {
            var _S119 : bool = ((r_4.y) > 0.0f);
            if(_S119)
            {
                _S116 = u32(2);
            }
            else
            {
                _S116 = u32(3);
            }
            o_0.face_1 = _S116;
            var _S120 : f32 = r_4.x;
            if(_S119)
            {
                ma_0 = r_4.z;
            }
            else
            {
                ma_0 = - r_4.z;
            }
            o_0.ndc_0 = vec2<f32>(_S120, ma_0);
            ma_0 = _S114;
        }
        else
        {
            var _S121 : bool = ((r_4.z) > 0.0f);
            if(_S121)
            {
                _S116 = u32(4);
            }
            else
            {
                _S116 = u32(5);
            }
            o_0.face_1 = _S116;
            if(_S121)
            {
                ma_0 = r_4.x;
            }
            else
            {
                ma_0 = - r_4.x;
            }
            o_0.ndc_0 = vec2<f32>(ma_0, - r_4.y);
            ma_0 = _S118;
        }
    }
    o_0.ndc_0 = o_0.ndc_0 / vec2<f32>(max(ma_0, 9.99999968265522539e-21f));
    return o_0;
}

fn fullscreen_ndc_to_uv_0( ndc_1 : vec2<f32>) -> vec2<f32>
{
    return vec2<f32>(ndc_1.x * 0.5f + 0.5f, 0.5f - ndc_1.y * 0.5f);
}

fn punctual_shadow_face_coord_0( d_0 : vec3<f32>,  slot_2 : i32) -> vec3<f32>
{
    var f_0 : PunctualShadowFace_0 = punctual_shadow_face_0(d_0);
    return vec3<f32>(fullscreen_ndc_to_uv_0(f_0.ndc_0), f32(u32(slot_2) * u32(6) + f_0.face_1));
}

fn FaceTaps_lit_0( this_4 : FaceTaps_0,  d_1 : vec3<f32>,  reference_6 : f32) -> f32
{
    var _S122 : vec3<f32> = punctual_shadow_face_coord_0(d_1, this_4.slot_0);
    return (textureSampleCompareLevel((punctualShadowMap_0), (shadowSampler_0), ((_S122)).xy, i32(((_S122)).z), (reference_6)));
}

fn punctual_shadow_visibility_0( taps_5 : FaceTaps_0,  shadow_0 : PunctualShadow_0,  lightPos_0 : vec3<f32>,  worldPos_0 : vec3<f32>,  n_11 : vec3<f32>,  l_0 : vec3<f32>,  width_1 : f32) -> f32
{
    var texel_11 : f32 = 2.0f * length(worldPos_0 - lightPos_0) / width_1;
    var d_2 : vec3<f32> = worldPos_0 + n_11 * vec3<f32>((1.5f * texel_11)) + l_0 * vec3<f32>(texel_11) - lightPos_0;
    var _S123 : f32 = max(abs(d_2.x), max(abs(d_2.y), abs(d_2.z)));
    if((_S123 >= (shadow_0.farPlane_0)))
    {
        return 1.0f;
    }
    var reference_7 : f32 = punctual_shadow_depth_0(max(_S123, shadow_0.nearPlane_0), shadow_0.nearPlane_0, shadow_0.farPlane_0);
    var axis_5 : vec3<f32> = normalize(d_2);
    var _S124 : vec3<f32>;
    if(((abs(axis_5.y)) < 0.99000000953674316f))
    {
        _S124 = vec3<f32>(0.0f, 1.0f, 0.0f);
    }
    else
    {
        _S124 = vec3<f32>(1.0f, 0.0f, 0.0f);
    }
    var tangent_0 : vec3<f32> = normalize(cross(_S124, axis_5));
    var _S125 : vec3<f32> = vec3<f32>((3.0f * _S123 / width_1));
    var _S126 : vec3<f32> = tangent_0 * _S125;
    var _S127 : vec3<f32> = cross(axis_5, tangent_0) * _S125;
    return (FaceTaps_lit_0(taps_5, d_2, reference_7) + FaceTaps_lit_0(taps_5, d_2 + _S126, reference_7) + FaceTaps_lit_0(taps_5, d_2 - _S126, reference_7) + FaceTaps_lit_0(taps_5, d_2 + _S127, reference_7) + FaceTaps_lit_0(taps_5, d_2 - _S127, reference_7)) * 0.20000000298023224f;
}

struct TileLights_0
{
     count_1 : u32,
     offset_3 : u32,
     listed_0 : bool,
};

fn ForwardTileGrid_light_0( at_6 : u32) -> u32
{
    return tileLightIndices_0[at_6];
}

fn tile_light_index_0( lights_0 : TileLights_0,  j_0 : u32) -> u32
{
    var _S128 : u32;
    if(lights_0.listed_0)
    {
        _S128 = ForwardTileGrid_light_0(lights_0.offset_3 + j_0);
    }
    else
    {
        _S128 = j_0;
    }
    return _S128;
}

fn TileLights_x24init_0( count_2 : u32,  offset_4 : u32,  listed_1 : bool) -> TileLights_0
{
    var _S129 : TileLights_0;
    _S129.count_1 = count_2;
    _S129.offset_3 = offset_4;
    _S129.listed_0 = listed_1;
    return _S129;
}

fn ForwardTileGrid_entry_0( tile_0 : u32) -> vec2<u32>
{
    return tileLightGrid_0[tile_0];
}

fn tile_lights_0( fragCoord_0 : vec2<f32>,  tileW_0 : u32,  tileH_0 : u32,  lightCount_0 : u32) -> TileLights_0
{
    var lights_1 : TileLights_0 = TileLights_x24init_0(lightCount_0, u32(0), false);
    var _S130 : bool;
    if(tileW_0 == u32(0))
    {
        _S130 = true;
    }
    else
    {
        _S130 = tileH_0 == u32(0);
    }
    if(_S130)
    {
        return lights_1;
    }
    var _S131 : vec2<u32> = ForwardTileGrid_entry_0(min(u32(fragCoord_0.y) / u32(16), tileH_0 - u32(1)) * tileW_0 + min(u32(fragCoord_0.x) / u32(16), tileW_0 - u32(1)));
    var _S132 : u32 = _S131.x;
    if((_S132 <= u32(32)))
    {
        lights_1.count_1 = _S132;
        lights_1.offset_3 = _S131.y;
        lights_1.listed_0 = true;
    }
    return lights_1;
}

fn gtao_upsample_1( pixel_4 : vec2<i32>,  halfSize_4 : vec2<i32>,  nearness_8 : f32) -> f32
{
    return gtao_upsample_values_1(pixel_4, halfSize_4, nearness_8, vec3<f32>(1.0f, 0.0f, 0.0f)).x;
}

struct CascadeSearch_0
{
     cascade_4 : i32,
     hit_2 : CascadeHit_0,
};

fn select_cascade_0( viewDepth_0 : f32,  splits_0 : vec2<f32>,  count_3 : i32) -> i32
{
    var selected_0 : i32;
    if((viewDepth_0 >= (splits_0.x)))
    {
        selected_0 = i32(1);
    }
    else
    {
        selected_0 = i32(0);
    }
    if((viewDepth_0 >= (splits_0.y)))
    {
        selected_0 = i32(2);
    }
    return min(selected_0, count_3 - i32(1));
}

fn light_space_for_0( cascade_5 : i32) -> mat4x4<f32>
{
    if(cascade_5 == i32(1))
    {
        return mat4x4<f32>(frame_0.light_space_1_0.data_0[i32(0)][i32(0)], frame_0.light_space_1_0.data_0[i32(1)][i32(0)], frame_0.light_space_1_0.data_0[i32(2)][i32(0)], frame_0.light_space_1_0.data_0[i32(3)][i32(0)], frame_0.light_space_1_0.data_0[i32(0)][i32(1)], frame_0.light_space_1_0.data_0[i32(1)][i32(1)], frame_0.light_space_1_0.data_0[i32(2)][i32(1)], frame_0.light_space_1_0.data_0[i32(3)][i32(1)], frame_0.light_space_1_0.data_0[i32(0)][i32(2)], frame_0.light_space_1_0.data_0[i32(1)][i32(2)], frame_0.light_space_1_0.data_0[i32(2)][i32(2)], frame_0.light_space_1_0.data_0[i32(3)][i32(2)], frame_0.light_space_1_0.data_0[i32(0)][i32(3)], frame_0.light_space_1_0.data_0[i32(1)][i32(3)], frame_0.light_space_1_0.data_0[i32(2)][i32(3)], frame_0.light_space_1_0.data_0[i32(3)][i32(3)]);
    }
    if(cascade_5 == i32(2))
    {
        return mat4x4<f32>(frame_0.light_space_2_0.data_0[i32(0)][i32(0)], frame_0.light_space_2_0.data_0[i32(1)][i32(0)], frame_0.light_space_2_0.data_0[i32(2)][i32(0)], frame_0.light_space_2_0.data_0[i32(3)][i32(0)], frame_0.light_space_2_0.data_0[i32(0)][i32(1)], frame_0.light_space_2_0.data_0[i32(1)][i32(1)], frame_0.light_space_2_0.data_0[i32(2)][i32(1)], frame_0.light_space_2_0.data_0[i32(3)][i32(1)], frame_0.light_space_2_0.data_0[i32(0)][i32(2)], frame_0.light_space_2_0.data_0[i32(1)][i32(2)], frame_0.light_space_2_0.data_0[i32(2)][i32(2)], frame_0.light_space_2_0.data_0[i32(3)][i32(2)], frame_0.light_space_2_0.data_0[i32(0)][i32(3)], frame_0.light_space_2_0.data_0[i32(1)][i32(3)], frame_0.light_space_2_0.data_0[i32(2)][i32(3)], frame_0.light_space_2_0.data_0[i32(3)][i32(3)]);
    }
    return mat4x4<f32>(frame_0.light_space_0.data_0[i32(0)][i32(0)], frame_0.light_space_0.data_0[i32(1)][i32(0)], frame_0.light_space_0.data_0[i32(2)][i32(0)], frame_0.light_space_0.data_0[i32(3)][i32(0)], frame_0.light_space_0.data_0[i32(0)][i32(1)], frame_0.light_space_0.data_0[i32(1)][i32(1)], frame_0.light_space_0.data_0[i32(2)][i32(1)], frame_0.light_space_0.data_0[i32(3)][i32(1)], frame_0.light_space_0.data_0[i32(0)][i32(2)], frame_0.light_space_0.data_0[i32(1)][i32(2)], frame_0.light_space_0.data_0[i32(2)][i32(2)], frame_0.light_space_0.data_0[i32(3)][i32(2)], frame_0.light_space_0.data_0[i32(0)][i32(3)], frame_0.light_space_0.data_0[i32(1)][i32(3)], frame_0.light_space_0.data_0[i32(2)][i32(3)], frame_0.light_space_0.data_0[i32(3)][i32(3)]);
}

fn FrameCascadeMap_light_space_0( cascade_6 : i32) -> mat4x4<f32>
{
    return light_space_for_0(cascade_6);
}

fn cascade_hit_0( lightSpace_3 : mat4x4<f32>,  worldPos_1 : vec3<f32>) -> CascadeHit_0
{
    var lightSpacePos_0 : vec4<f32> = (((vec4<f32>(worldPos_1, 1.0f)) * (lightSpace_3)));
    var proj_0 : vec3<f32> = lightSpacePos_0.xyz / vec3<f32>(lightSpacePos_0.w);
    var hit_3 : CascadeHit_0;
    var _S133 : vec2<f32> = fullscreen_ndc_to_uv_0(proj_0.xy);
    hit_3.uv_7 = _S133;
    var _S134 : f32 = proj_0.z;
    hit_3.depth_1 = _S134;
    var _S135 : bool;
    if(((_S133.x) >= 0.0f))
    {
        _S135 = ((hit_3.uv_7.x) <= 1.0f);
    }
    else
    {
        _S135 = false;
    }
    if(_S135)
    {
        _S135 = ((hit_3.uv_7.y) >= 0.0f);
    }
    else
    {
        _S135 = false;
    }
    if(_S135)
    {
        _S135 = ((hit_3.uv_7.y) <= 1.0f);
    }
    else
    {
        _S135 = false;
    }
    if(_S135)
    {
        _S135 = (_S134 >= 0.0f);
    }
    else
    {
        _S135 = false;
    }
    if(_S135)
    {
        _S135 = (_S134 <= 1.0f);
    }
    else
    {
        _S135 = false;
    }
    hit_3.inside_0 = _S135;
    return hit_3;
}

fn find_cascade_0( worldPos_2 : vec3<f32>,  viewDepth_1 : f32,  splits_1 : vec2<f32>,  count_4 : i32) -> CascadeSearch_0
{
    var found_0 : CascadeSearch_0;
    found_0.cascade_4 = i32(-1);
    found_0.hit_2.uv_7 = vec2<f32>(0.0f);
    found_0.hit_2.depth_1 = 0.0f;
    found_0.hit_2.inside_0 = false;
    if((count_4 <= i32(0)))
    {
        return found_0;
    }
    var cascade_7 : i32 = select_cascade_0(viewDepth_1, splits_1, count_4);
    loop
    {
        if((cascade_7 < count_4))
        {
        }
        else
        {
            break;
        }
        var hit_4 : CascadeHit_0 = cascade_hit_0(FrameCascadeMap_light_space_0(cascade_7), worldPos_2);
        if(hit_4.inside_0)
        {
            found_0.cascade_4 = cascade_7;
            found_0.hit_2 = hit_4;
            return found_0;
        }
        cascade_7 = cascade_7 + i32(1);
    }
    return found_0;
}

fn cascade_fade_0( viewDepth_2 : f32,  splits_2 : vec2<f32>,  cascade_8 : i32,  count_5 : i32) -> f32
{
    if(((cascade_8 + i32(1)) >= count_5))
    {
        return 0.0f;
    }
    var _S136 : bool = cascade_8 == i32(0);
    var start_2 : f32;
    if(_S136)
    {
        start_2 = 0.0f;
    }
    else
    {
        start_2 = splits_2.x;
    }
    var end_0 : f32;
    if(_S136)
    {
        end_0 = splits_2.x;
    }
    else
    {
        end_0 = splits_2.y;
    }
    var _S137 : f32 = max((end_0 - start_2) * 0.10000000149011612f, 9.99999997475242708e-07f);
    return saturate((viewDepth_2 - (end_0 - _S137)) / _S137);
}

fn bias_scale_for_0( cascade_9 : i32) -> f32
{
    if(cascade_9 == i32(1))
    {
        return frame_0.shadow_bias_scale_0.y;
    }
    if(cascade_9 == i32(2))
    {
        return frame_0.shadow_bias_scale_0.z;
    }
    return frame_0.shadow_bias_scale_0.x;
}

fn FrameCascadeMap_bias_scale_0( cascade_10 : i32) -> f32
{
    return bias_scale_for_0(cascade_10);
}

fn FrameCascadeMap_texel_0() -> vec2<f32>
{
    var width_2 : u32;
    var height_5 : u32;
    var layers_8 : u32;
    {var dim = textureDimensions((shadowMap_0));((width_2)) = dim.x;((height_5)) = dim.y;((layers_8)) = textureNumLayers((shadowMap_0));};
    return vec2<f32>(1.0f) / vec2<f32>(f32(width_2), f32(height_5));
}

fn cascaded_visibility_0( worldPos_3 : vec3<f32>,  viewDepth_3 : f32,  splits_3 : vec2<f32>,  count_6 : i32,  n_12 : vec3<f32>,  nDotL_2 : f32,  radius_3 : i32,  sunTan_1 : f32) -> f32
{
    var _S138 : CascadeSearch_0 = find_cascade_0(worldPos_3, viewDepth_3, splits_3, count_6);
    if(((_S138.cascade_4) < i32(0)))
    {
        return 1.0f;
    }
    var fade_0 : f32 = cascade_fade_0(viewDepth_3, splits_3, _S138.cascade_4, count_6);
    var weight_3 : f32 = 1.0f - fade_0;
    var hit_5 : CascadeHit_0 = _S138.hit_2;
    var i_5 : i32 = i32(0);
    var cascade_11 : i32 = _S138.cascade_4;
    var lit_3 : f32 = 0.0f;
    var total_6 : f32 = 0.0f;
    loop
    {
        var _S139 : bool;
        if((i_5 < i32(2)))
        {
            _S139 = (weight_3 > 0.0f);
        }
        else
        {
            _S139 = false;
        }
        if(_S139)
        {
        }
        else
        {
            break;
        }
        var lit_4 : f32;
        var total_7 : f32;
        if(hit_5.inside_0)
        {
            var total_8 : f32 = total_6 + weight_3;
            lit_4 = lit_3 + weight_3 * cascade_visibility_0(CascadeLayer_x24init_0(cascade_11), FrameCascadeMap_light_space_0(cascade_11), hit_5, n_12, nDotL_2, FrameCascadeMap_bias_scale_0(cascade_11), FrameCascadeMap_texel_0(), radius_3, sunTan_1);
            total_7 = total_8;
        }
        else
        {
            lit_4 = lit_3;
            total_7 = total_6;
        }
        var _S140 : bool;
        if((i_5 > i32(0)))
        {
            _S140 = true;
        }
        else
        {
            _S140 = (fade_0 <= 0.0f);
        }
        if(_S140)
        {
            total_6 = total_7;
            lit_3 = lit_4;
            break;
        }
        var cascade_12 : i32 = cascade_11 + i32(1);
        var _S141 : CascadeHit_0 = cascade_hit_0(FrameCascadeMap_light_space_0(cascade_12), worldPos_3);
        var _S142 : i32 = i_5 + i32(1);
        weight_3 = fade_0;
        hit_5 = _S141;
        i_5 = _S142;
        cascade_11 = cascade_12;
        lit_3 = lit_4;
        total_6 = total_7;
    }
    if((total_6 > 0.0f))
    {
        weight_3 = lit_3 / total_6;
    }
    else
    {
        weight_3 = 1.0f;
    }
    return weight_3;
}

const GGX_ENERGY_COEFFICIENTS_0 : array<vec2<f32>, i32(196)> = array<vec2<f32>, i32(196)>( vec2<f32>(0.037553600966930389f, 3.0516560077667236f), vec2<f32>(0.039639599621295929f, 0.65487277507781982f), vec2<f32>(0.072967797517776489f, 0.51261270046234131f), vec2<f32>(0.17118540406227112f, 0.62788808345794678f), vec2<f32>(0.30981320142745972f, 0.50604218244552612f), vec2<f32>(0.44191190600395203f, 0.40881091356277466f), vec2<f32>(0.55946820974349976f, 0.28783369064331055f), vec2<f32>(0.65159928798675537f, 0.20042069256305695f), vec2<f32>(0.70950692892074585f, 0.12844389677047729f), vec2<f32>(0.73192507028579712f, 0.082023896276950836f), vec2<f32>(0.7161983847618103f, 0.050054199993610382f), vec2<f32>(0.66943138837814331f, 0.031127000227570534f), vec2<f32>(0.59648841619491577f, 0.01862730085849762f), vec2<f32>(0.50741302967071533f, 0.012810300104320049f), vec2<f32>(-0.0093083996325731277f, -0.050965100526809692f), vec2<f32>(0.032676901668310165f, 0.88316977024078369f), vec2<f32>(0.11045809835195541f, 0.81648111343383789f), vec2<f32>(0.20676289498806f, 0.65160852670669556f), vec2<f32>(0.32054820656776428f, 0.53221142292022705f), vec2<f32>(0.4455254077911377f, 0.40326109528541565f), vec2<f32>(0.56171208620071411f, 0.2928445041179657f), vec2<f32>(0.65319478511810303f, 0.19869279861450195f), vec2<f32>(0.71095079183578491f, 0.12985430657863617f), vec2<f32>(0.7316511869430542f, 0.081501200795173645f), vec2<f32>(0.71713531017303467f, 0.050520800054073334f), vec2<f32>(0.66998302936553955f, 0.030874399468302727f), vec2<f32>(0.59695768356323242f, 0.01905369944870472f), vec2<f32>(0.50688481330871582f, 0.011363600380718708f), vec2<f32>(0.010585299693048f, 0.99188041687011719f), vec2<f32>(0.0020731999538838863f, 0.40556570887565613f), vec2<f32>(0.058628499507904053f, 0.55259382724761963f), vec2<f32>(0.16572730243206024f, 0.58792608976364136f), vec2<f32>(0.29784908890724182f, 0.50322818756103516f), vec2<f32>(0.4318917989730835f, 0.39728268980979919f), vec2<f32>(0.55288940668106079f, 0.2878929078578949f), vec2<f32>(0.64753270149230957f, 0.19779230654239655f), vec2<f32>(0.70724570751190186f, 0.12865540385246277f), vec2<f32>(0.72979277372360229f, 0.081281803548336029f), vec2<f32>(0.71553927659988403f, 0.050132200121879578f), vec2<f32>(0.66890257596969604f, 0.030810099095106125f), vec2<f32>(0.59605568647384644f, 0.018810199573636055f), vec2<f32>(0.50637918710708618f, 0.011774799786508083f), vec2<f32>(0.045746300369501114f, 1.025954008102417f), vec2<f32>(0.037434399127960205f, 0.88119810819625854f), vec2<f32>(0.044262498617172241f, 0.52496278285980225f), vec2<f32>(0.11310549825429916f, 0.46600010991096497f), vec2<f32>(0.23485749959945679f, 0.4375700056552887f), vec2<f32>(0.37963598966598511f, 0.36149460077285767f), vec2<f32>(0.51556599140167236f, 0.27323558926582336f), vec2<f32>(0.622580885887146f, 0.18986819684505463f), vec2<f32>(0.69136160612106323f, 0.12518900632858276f), vec2<f32>(0.71929609775543213f, 0.079071700572967529f), vec2<f32>(0.70917361974716187f, 0.049000799655914307f), vec2<f32>(0.66434282064437866f, 0.029954699799418449f), vec2<f32>(0.59224581718444824f, 0.018370399251580238f), vec2<f32>(0.5022997260093689f, 0.0110470000654459f), vec2<f32>(0.1206125020980835f, 0.77379542589187622f), vec2<f32>(0.12222660332918167f, 0.83616697788238525f), vec2<f32>(0.11106769740581512f, 0.74211102724075317f), vec2<f32>(0.12635010480880737f, 0.50614690780639648f), vec2<f32>(0.20402370393276215f, 0.39524701237678528f), vec2<f32>(0.32609659433364868f, 0.32315808534622192f), vec2<f32>(0.46191799640655518f, 0.24740250408649445f), vec2<f32>(0.57957160472869873f, 0.17592360079288483f), vec2<f32>(0.66025441884994507f, 0.11711639910936356f), vec2<f32>(0.69881141185760498f, 0.074622303247451782f), vec2<f32>(0.69453942775726318f, 0.046205401420593262f), vec2<f32>(0.65352827310562134f, 0.028243200853466988f), vec2<f32>(0.582955002784729f, 0.017136299982666969f), vec2<f32>(0.49382159113883972f, 0.010423099622130394f), vec2<f32>(0.26457729935646057f, 0.79617220163345337f), vec2<f32>(0.25447279214859009f, 0.71848297119140625f), vec2<f32>(0.24372699856758118f, 0.67536389827728271f), vec2<f32>(0.22911170125007629f, 0.58072292804718018f), vec2<f32>(0.24631629884243011f, 0.4128555953502655f), vec2<f32>(0.32152768969535828f, 0.3022313117980957f), vec2<f32>(0.42885839939117432f, 0.22238540649414062f), vec2<f32>(0.53810352087020874f, 0.157231405377388f), vec2<f32>(0.6227080225944519f, 0.10510919988155365f), vec2<f32>(0.66763401031494141f, 0.067231200635433197f), vec2<f32>(0.67200499773025513f, 0.041613798588514328f), vec2<f32>(0.63588422536849976f, 0.025304500013589859f), vec2<f32>(0.56762188673019409f, 0.015184500254690647f), vec2<f32>(0.47794249653816223f, 0.0090939002111554146f), vec2<f32>(0.43767940998077393f, 0.52778768539428711f), vec2<f32>(0.43497830629348755f, 0.55565857887268066f), vec2<f32>(0.42141589522361755f, 0.53836488723754883f), vec2<f32>(0.4008432924747467f, 0.49193951487541199f), vec2<f32>(0.37870550155639648f, 0.40763860940933228f), vec2<f32>(0.38813981413841248f, 0.28910300135612488f), vec2<f32>(0.44539439678192139f, 0.20043960213661194f), vec2<f32>(0.52257758378982544f, 0.13623130321502686f), vec2<f32>(0.59163397550582886f, 0.08995489776134491f), vec2<f32>(0.63798898458480835f, 0.057067699730396271f), vec2<f32>(0.64467430114746094f, 0.035208698362112045f), vec2<f32>(0.61179417371749878f, 0.021161999553442001f), vec2<f32>(0.5443912148475647f, 0.01255400013178587f), vec2<f32>(0.45556539297103882f, 0.0071943001821637154f), vec2<f32>(0.63681560754776001f, 0.37943580746650696f), vec2<f32>(0.63195270299911499f, 0.36018449068069458f), vec2<f32>(0.62122827768325806f, 0.35363009572029114f), vec2<f32>(0.59902858734130859f, 0.34027791023254395f), vec2<f32>(0.56643378734588623f, 0.30496558547019958f), vec2<f32>(0.5314096212387085f, 0.24438419938087463f), vec2<f32>(0.52357661724090576f, 0.16980840265750885f), vec2<f32>(0.5474010705947876f, 0.11221110075712204f), vec2<f32>(0.58856910467147827f, 0.071839697659015656f), vec2<f32>(0.61636549234390259f, 0.044951301068067551f), vec2<f32>(0.61752068996429443f, 0.027303200215101242f), vec2<f32>(0.58241552114486694f, 0.016233699396252632f), vec2<f32>(0.51425069570541382f, 0.0093830004334449768f), vec2<f32>(0.42317068576812744f, 0.0054049999453127384f), vec2<f32>(0.81267541646957397f, 0.17737489938735962f), vec2<f32>(0.81089460849761963f, 0.18592619895935059f), vec2<f32>(0.80203372240066528f, 0.18450069427490234f), vec2<f32>(0.78451091051101685f, 0.17923450469970703f), vec2<f32>(0.75236481428146362f, 0.17097190022468567f), vec2<f32>(0.70702672004699707f, 0.15113990008831024f), vec2<f32>(0.65327489376068115f, 0.11831910163164139f), vec2<f32>(0.62291878461837769f, 0.080542996525764465f), vec2<f32>(0.61463671922683716f, 0.051355399191379547f), vec2<f32>(0.61291992664337158f, 0.031513098627328873f), vec2<f32>(0.59584552049636841f, 0.018898999318480492f), vec2<f32>(0.5510483980178833f, 0.011001300066709518f), vec2<f32>(0.4772191047668457f, 0.0062648002058267593f), vec2<f32>(0.38401719927787781f, 0.0033825000282377005f), vec2<f32>(0.93769299983978271f, 0.067987002432346344f), vec2<f32>(0.93442130088806152f, 0.062844499945640564f), vec2<f32>(0.92932981252670288f, 0.062490198761224747f), vec2<f32>(0.91649138927459717f, 0.062854699790477753f), vec2<f32>(0.89388298988342285f, 0.061788100749254227f), vec2<f32>(0.85349130630493164f, 0.060242399573326111f), vec2<f32>(0.79553717374801636f, 0.054342899471521378f), vec2<f32>(0.72840338945388794f, 0.042959801852703094f), vec2<f32>(0.67323261499404907f, 0.029264500364661217f), vec2<f32>(0.63030177354812622f, 0.01836870051920414f), vec2<f32>(0.58399122953414917f, 0.010949400253593922f), vec2<f32>(0.5202292799949646f, 0.0063193999230861664f), vec2<f32>(0.43539279699325562f, 0.0035077000502496958f), vec2<f32>(0.33793559670448303f, 0.0019296000245958567f), vec2<f32>(0.99163192510604858f, 0.0048468997702002525f), vec2<f32>(0.99116522073745728f, 0.0079667996615171432f), vec2<f32>(0.98792862892150879f, 0.0080693000927567482f), vec2<f32>(0.98114508390426636f, 0.0078320000320672989f), vec2<f32>(0.96755552291870117f, 0.0086650997400283813f), vec2<f32>(0.94221091270446777f, 0.0096126003190875053f), vec2<f32>(0.89904522895812988f, 0.011190500110387802f), vec2<f32>(0.83300900459289551f, 0.011757499538362026f), vec2<f32>(0.75132989883422852f, 0.010313199833035469f), vec2<f32>(0.66817468404769897f, 0.0073938998393714428f), vec2<f32>(0.58449500799179077f, 0.0046966997906565666f), vec2<f32>(0.49239379167556763f, 0.0027479999698698521f), vec2<f32>(0.39069679379463196f, 0.0015397999668493867f), vec2<f32>(0.28739228844642639f, 0.00080069998512044549f), vec2<f32>(1.0003083944320679f, 0.001324899960309267f), vec2<f32>(1.0005995035171509f, -0.0010415000142529607f), vec2<f32>(0.99918842315673828f, -0.001095099956728518f), vec2<f32>(0.99662727117538452f, -0.00078689999645575881f), vec2<f32>(0.99067902565002441f, -0.00099460000637918711f), vec2<f32>(0.9789891242980957f, -0.00078649999340996146f), vec2<f32>(0.95506691932678223f, -0.00063089997274801135f), vec2<f32>(0.90853261947631836f, -4.8499998229090124e-05f), vec2<f32>(0.83005660772323608f, 0.00064739998197183013f), vec2<f32>(0.72199207544326782f, 0.0010636999504640698f), vec2<f32>(0.59814202785491943f, 0.00094429997261613607f), vec2<f32>(0.46943360567092896f, 0.00065719999838620424f), vec2<f32>(0.34491020441055298f, 0.00038939999649301171f), vec2<f32>(0.23603999614715576f, 0.00023839999630581588f), vec2<f32>(0.99982082843780518f, -0.0022625999990850687f), vec2<f32>(0.99921691417694092f, 0.00083259999519214034f), vec2<f32>(0.99951702356338501f, 0.00091000000247731805f), vec2<f32>(0.99938511848449707f, 0.00050560000818222761f), vec2<f32>(0.9986388087272644f, 0.00080109998816624284f), vec2<f32>(0.99591022729873657f, 0.00060789997223764658f), vec2<f32>(0.98590642213821411f, 0.00062870001420378685f), vec2<f32>(0.95896798372268677f, 0.00030819998937658966f), vec2<f32>(0.89731162786483765f, -5.1099999836878851e-05f), vec2<f32>(0.78470510244369507f, -0.00027940000290982425f), vec2<f32>(0.62571001052856445f, -0.00019700000120792538f), vec2<f32>(0.45251798629760742f, -0.00010209999891230837f), vec2<f32>(0.29973480105400085f, -3.3299998904112726e-05f), vec2<f32>(0.18639770150184631f, -3.4600001526996493e-05f), vec2<f32>(1.0049622058868408f, 0.0091308001428842545f), vec2<f32>(1.0013868808746338f, -0.0024170998949557543f), vec2<f32>(1.0036776065826416f, -0.0027135000564157963f), vec2<f32>(1.0048162937164307f, -0.0012006999459117651f), vec2<f32>(1.008644700050354f, -0.0023252000100910664f), vec2<f32>(1.0113898515701294f, -0.0016758999554440379f), vec2<f32>(1.0123437643051147f, -0.0019672000780701637f), vec2<f32>(0.99929207563400269f, -0.0011944000143557787f), vec2<f32>(0.95524948835372925f, -0.00035449999268166721f), vec2<f32>(0.85058838129043579f, 0.00027970000519417226f), vec2<f32>(0.6671786904335022f, 0.00011629999789875001f), vec2<f32>(0.44304949045181274f, 1.5300000086426735e-05f), vec2<f32>(0.25579911470413208f, -5.6400000175926834e-05f), vec2<f32>(0.14276920258998871f, 4.659999831346795e-05f) );
fn instance_matrix_0( column0_0 : vec4<f32>,  column1_0 : vec4<f32>,  column2_0 : vec4<f32>,  column3_0 : vec4<f32>) -> mat4x4<f32>
{
    return transpose(mat4x4<f32>(column0_0, column1_0, column2_0, column3_0));
}

fn is_weighted_0( weights_9 : vec4<f32>) -> bool
{
    return ((dot(weights_9, vec4<f32>(1.0f))) > 9.9999997473787516e-05f);
}

fn blend_joints_0( joint0_0 : mat4x4<f32>,  joint1_0 : mat4x4<f32>,  joint2_0 : mat4x4<f32>,  joint3_0 : mat4x4<f32>,  weights_10 : vec4<f32>) -> mat4x4<f32>
{
    var _S143 : mat4x4<f32> = mat4x4<f32>(weights_10.x, weights_10.x, weights_10.x, weights_10.x, weights_10.x, weights_10.x, weights_10.x, weights_10.x, weights_10.x, weights_10.x, weights_10.x, weights_10.x, weights_10.x, weights_10.x, weights_10.x, weights_10.x);
    var _S144 : mat4x4<f32> = mat4x4<f32>(weights_10.y, weights_10.y, weights_10.y, weights_10.y, weights_10.y, weights_10.y, weights_10.y, weights_10.y, weights_10.y, weights_10.y, weights_10.y, weights_10.y, weights_10.y, weights_10.y, weights_10.y, weights_10.y);
    var _S145 : mat4x4<f32> = mat4x4<f32>(weights_10.z, weights_10.z, weights_10.z, weights_10.z, weights_10.z, weights_10.z, weights_10.z, weights_10.z, weights_10.z, weights_10.z, weights_10.z, weights_10.z, weights_10.z, weights_10.z, weights_10.z, weights_10.z);
    var _S146 : mat4x4<f32> = mat4x4<f32>(weights_10.w, weights_10.w, weights_10.w, weights_10.w, weights_10.w, weights_10.w, weights_10.w, weights_10.w, weights_10.w, weights_10.w, weights_10.w, weights_10.w, weights_10.w, weights_10.w, weights_10.w, weights_10.w);
    var _S147 : mat4x4<f32> = mat4x4<f32>(joint0_0[0] * _S143[0], joint0_0[1] * _S143[1], joint0_0[2] * _S143[2], joint0_0[3] * _S143[3]) + mat4x4<f32>(joint1_0[0] * _S144[0], joint1_0[1] * _S144[1], joint1_0[2] * _S144[2], joint1_0[3] * _S144[3]) + mat4x4<f32>(joint2_0[0] * _S145[0], joint2_0[1] * _S145[1], joint2_0[2] * _S145[2], joint2_0[3] * _S145[3]) + mat4x4<f32>(joint3_0[0] * _S146[0], joint3_0[1] * _S146[1], joint3_0[2] * _S146[2], joint3_0[3] * _S146[3]);
    var _S148 : mat4x4<f32> = mat4x4<f32>(1.0f / dot(weights_10, vec4<f32>(1.0f)), 1.0f / dot(weights_10, vec4<f32>(1.0f)), 1.0f / dot(weights_10, vec4<f32>(1.0f)), 1.0f / dot(weights_10, vec4<f32>(1.0f)), 1.0f / dot(weights_10, vec4<f32>(1.0f)), 1.0f / dot(weights_10, vec4<f32>(1.0f)), 1.0f / dot(weights_10, vec4<f32>(1.0f)), 1.0f / dot(weights_10, vec4<f32>(1.0f)), 1.0f / dot(weights_10, vec4<f32>(1.0f)), 1.0f / dot(weights_10, vec4<f32>(1.0f)), 1.0f / dot(weights_10, vec4<f32>(1.0f)), 1.0f / dot(weights_10, vec4<f32>(1.0f)), 1.0f / dot(weights_10, vec4<f32>(1.0f)), 1.0f / dot(weights_10, vec4<f32>(1.0f)), 1.0f / dot(weights_10, vec4<f32>(1.0f)), 1.0f / dot(weights_10, vec4<f32>(1.0f)));
    return mat4x4<f32>(_S147[0] * _S148[0], _S147[1] * _S148[1], _S147[2] * _S148[2], _S147[3] * _S148[3]);
}

struct SkinVertex_0
{
     joints_0 : vec4<f32>,
     weights_0 : vec4<f32>,
};

fn skin_matrix_0( skin_0 : SkinVertex_0) -> mat4x4<f32>
{
    if(!is_weighted_0(skin_0.weights_0))
    {
        return mat4x4<f32>(prim_0.model_0.data_0[i32(0)][i32(0)], prim_0.model_0.data_0[i32(1)][i32(0)], prim_0.model_0.data_0[i32(2)][i32(0)], prim_0.model_0.data_0[i32(3)][i32(0)], prim_0.model_0.data_0[i32(0)][i32(1)], prim_0.model_0.data_0[i32(1)][i32(1)], prim_0.model_0.data_0[i32(2)][i32(1)], prim_0.model_0.data_0[i32(3)][i32(1)], prim_0.model_0.data_0[i32(0)][i32(2)], prim_0.model_0.data_0[i32(1)][i32(2)], prim_0.model_0.data_0[i32(2)][i32(2)], prim_0.model_0.data_0[i32(3)][i32(2)], prim_0.model_0.data_0[i32(0)][i32(3)], prim_0.model_0.data_0[i32(1)][i32(3)], prim_0.model_0.data_0[i32(2)][i32(3)], prim_0.model_0.data_0[i32(3)][i32(3)]);
    }
    var _S149 : vec4<u32> = vec4<u32>(skin_0.joints_0);
    return blend_joints_0(mat4x4<f32>(jointMatrices_0[_S149.x].data_1[i32(0)][i32(0)], jointMatrices_0[_S149.x].data_1[i32(1)][i32(0)], jointMatrices_0[_S149.x].data_1[i32(2)][i32(0)], jointMatrices_0[_S149.x].data_1[i32(3)][i32(0)], jointMatrices_0[_S149.x].data_1[i32(0)][i32(1)], jointMatrices_0[_S149.x].data_1[i32(1)][i32(1)], jointMatrices_0[_S149.x].data_1[i32(2)][i32(1)], jointMatrices_0[_S149.x].data_1[i32(3)][i32(1)], jointMatrices_0[_S149.x].data_1[i32(0)][i32(2)], jointMatrices_0[_S149.x].data_1[i32(1)][i32(2)], jointMatrices_0[_S149.x].data_1[i32(2)][i32(2)], jointMatrices_0[_S149.x].data_1[i32(3)][i32(2)], jointMatrices_0[_S149.x].data_1[i32(0)][i32(3)], jointMatrices_0[_S149.x].data_1[i32(1)][i32(3)], jointMatrices_0[_S149.x].data_1[i32(2)][i32(3)], jointMatrices_0[_S149.x].data_1[i32(3)][i32(3)]), mat4x4<f32>(jointMatrices_0[_S149.y].data_1[i32(0)][i32(0)], jointMatrices_0[_S149.y].data_1[i32(1)][i32(0)], jointMatrices_0[_S149.y].data_1[i32(2)][i32(0)], jointMatrices_0[_S149.y].data_1[i32(3)][i32(0)], jointMatrices_0[_S149.y].data_1[i32(0)][i32(1)], jointMatrices_0[_S149.y].data_1[i32(1)][i32(1)], jointMatrices_0[_S149.y].data_1[i32(2)][i32(1)], jointMatrices_0[_S149.y].data_1[i32(3)][i32(1)], jointMatrices_0[_S149.y].data_1[i32(0)][i32(2)], jointMatrices_0[_S149.y].data_1[i32(1)][i32(2)], jointMatrices_0[_S149.y].data_1[i32(2)][i32(2)], jointMatrices_0[_S149.y].data_1[i32(3)][i32(2)], jointMatrices_0[_S149.y].data_1[i32(0)][i32(3)], jointMatrices_0[_S149.y].data_1[i32(1)][i32(3)], jointMatrices_0[_S149.y].data_1[i32(2)][i32(3)], jointMatrices_0[_S149.y].data_1[i32(3)][i32(3)]), mat4x4<f32>(jointMatrices_0[_S149.z].data_1[i32(0)][i32(0)], jointMatrices_0[_S149.z].data_1[i32(1)][i32(0)], jointMatrices_0[_S149.z].data_1[i32(2)][i32(0)], jointMatrices_0[_S149.z].data_1[i32(3)][i32(0)], jointMatrices_0[_S149.z].data_1[i32(0)][i32(1)], jointMatrices_0[_S149.z].data_1[i32(1)][i32(1)], jointMatrices_0[_S149.z].data_1[i32(2)][i32(1)], jointMatrices_0[_S149.z].data_1[i32(3)][i32(1)], jointMatrices_0[_S149.z].data_1[i32(0)][i32(2)], jointMatrices_0[_S149.z].data_1[i32(1)][i32(2)], jointMatrices_0[_S149.z].data_1[i32(2)][i32(2)], jointMatrices_0[_S149.z].data_1[i32(3)][i32(2)], jointMatrices_0[_S149.z].data_1[i32(0)][i32(3)], jointMatrices_0[_S149.z].data_1[i32(1)][i32(3)], jointMatrices_0[_S149.z].data_1[i32(2)][i32(3)], jointMatrices_0[_S149.z].data_1[i32(3)][i32(3)]), mat4x4<f32>(jointMatrices_0[_S149.w].data_1[i32(0)][i32(0)], jointMatrices_0[_S149.w].data_1[i32(1)][i32(0)], jointMatrices_0[_S149.w].data_1[i32(2)][i32(0)], jointMatrices_0[_S149.w].data_1[i32(3)][i32(0)], jointMatrices_0[_S149.w].data_1[i32(0)][i32(1)], jointMatrices_0[_S149.w].data_1[i32(1)][i32(1)], jointMatrices_0[_S149.w].data_1[i32(2)][i32(1)], jointMatrices_0[_S149.w].data_1[i32(3)][i32(1)], jointMatrices_0[_S149.w].data_1[i32(0)][i32(2)], jointMatrices_0[_S149.w].data_1[i32(1)][i32(2)], jointMatrices_0[_S149.w].data_1[i32(2)][i32(2)], jointMatrices_0[_S149.w].data_1[i32(3)][i32(2)], jointMatrices_0[_S149.w].data_1[i32(0)][i32(3)], jointMatrices_0[_S149.w].data_1[i32(1)][i32(3)], jointMatrices_0[_S149.w].data_1[i32(2)][i32(3)], jointMatrices_0[_S149.w].data_1[i32(3)][i32(3)]), skin_0.weights_0);
}

fn mirror_sign_0( m_0 : mat3x3<f32>) -> f32
{
    var _S150 : f32;
    if(((dot(m_0[i32(0)], cross(m_0[i32(1)], m_0[i32(2)]))) < 0.0f))
    {
        _S150 = -1.0f;
    }
    else
    {
        _S150 = 1.0f;
    }
    return _S150;
}

fn normal_transform_0( m_1 : mat3x3<f32>) -> mat3x3<f32>
{
    var _S151 : mat3x3<f32> = mat3x3<f32>(cross(m_1[i32(1)], m_1[i32(2)]), cross(m_1[i32(2)], m_1[i32(0)]), cross(m_1[i32(0)], m_1[i32(1)]));
    var _S152 : mat3x3<f32> = mat3x3<f32>(mirror_sign_0(m_1), mirror_sign_0(m_1), mirror_sign_0(m_1), mirror_sign_0(m_1), mirror_sign_0(m_1), mirror_sign_0(m_1), mirror_sign_0(m_1), mirror_sign_0(m_1), mirror_sign_0(m_1));
    return mat3x3<f32>(_S151[0] * _S152[0], _S151[1] * _S152[1], _S151[2] * _S152[2]);
}

fn normalize_or_0( v_5 : vec3<f32>,  fallback_0 : vec3<f32>) -> vec3<f32>
{
    var _S153 : vec3<f32>;
    if(((dot(v_5, v_5)) > 1.00000000317107685e-30f))
    {
        _S153 = normalize(v_5);
    }
    else
    {
        _S153 = fallback_0;
    }
    return _S153;
}

fn posed_normal_0( model_1 : mat3x3<f32>,  normal_1 : vec3<f32>) -> vec3<f32>
{
    return normalize_or_0((((normal_1) * (normal_transform_0(model_1)))), vec3<f32>(0.0f));
}

fn posed_tangent_0( model_2 : mat3x3<f32>,  tangent_1 : vec4<f32>) -> vec4<f32>
{
    return vec4<f32>(normalize_or_0((((tangent_1.xyz) * (model_2))), vec3<f32>(0.0f)), tangent_1.w * mirror_sign_0(model_2));
}

struct VsOut_0
{
    @builtin(position) svPosition_0 : vec4<f32>,
    @location(0) worldNormal_0 : vec3<f32>,
    @location(1) uv_11 : vec2<f32>,
    @location(2) lightSpacePos_1 : vec4<f32>,
    @location(3) worldTangent_0 : vec4<f32>,
    @location(4) worldPosition_0 : vec3<f32>,
    @location(6) vertexColor_0 : vec4<f32>,
    @location(7) uv1_0 : vec2<f32>,
};

struct vertexInput_0
{
    @location(0) position_7 : vec3<f32>,
    @location(1) normal_2 : vec3<f32>,
    @location(2) color_3 : vec4<f32>,
    @location(3) uv_12 : vec2<f32>,
    @location(4) tangent_2 : vec4<f32>,
    @location(5) uv1_1 : vec2<f32>,
    @location(6) instance0_0 : vec4<f32>,
    @location(7) instance1_0 : vec4<f32>,
    @location(8) instance2_0 : vec4<f32>,
    @location(9) instance3_0 : vec4<f32>,
};

fn skin_of_0( _S154 : u32) -> SkinVertex_0
{
    var _S155 : vec2<u32> = vec2<u32>(arrayLength(&skinVertices_0), 32);
    var count_7 : u32 = _S155.x;
    var found_1 : SkinVertex_0;
    var _S156 : vec4<f32> = vec4<f32>(0.0f);
    found_1.joints_0 = _S156;
    found_1.weights_0 = _S156;
    if((_S154 < count_7))
    {
        var _S157 : SkinVertex_std430_0 = skinVertices_0[_S154];
        found_1.joints_0 = _S157.joints_0;
        found_1.weights_0 = _S157.weights_0;
    }
    return found_1;
}

@vertex
fn vs_main( _S158 : vertexInput_0, @builtin(vertex_index) vertex_0 : u32) -> VsOut_0
{
    var _S159 : SkinVertex_0 = skin_of_0(vertex_0);
    var instance_0 : mat4x4<f32> = instance_matrix_0(_S158.instance0_0, _S158.instance1_0, _S158.instance2_0, _S158.instance3_0);
    var model_3 : mat4x4<f32> = (((skin_matrix_0(_S159)) * (instance_0)));
    var worldPos_4 : vec4<f32> = (((vec4<f32>(_S158.position_7, 1.0f)) * (model_3)));
    var o_1 : VsOut_0;
    o_1.svPosition_0 = (((worldPos_4) * (mat4x4<f32>(frame_0.view_proj_0.data_0[i32(0)][i32(0)], frame_0.view_proj_0.data_0[i32(1)][i32(0)], frame_0.view_proj_0.data_0[i32(2)][i32(0)], frame_0.view_proj_0.data_0[i32(3)][i32(0)], frame_0.view_proj_0.data_0[i32(0)][i32(1)], frame_0.view_proj_0.data_0[i32(1)][i32(1)], frame_0.view_proj_0.data_0[i32(2)][i32(1)], frame_0.view_proj_0.data_0[i32(3)][i32(1)], frame_0.view_proj_0.data_0[i32(0)][i32(2)], frame_0.view_proj_0.data_0[i32(1)][i32(2)], frame_0.view_proj_0.data_0[i32(2)][i32(2)], frame_0.view_proj_0.data_0[i32(3)][i32(2)], frame_0.view_proj_0.data_0[i32(0)][i32(3)], frame_0.view_proj_0.data_0[i32(1)][i32(3)], frame_0.view_proj_0.data_0[i32(2)][i32(3)], frame_0.view_proj_0.data_0[i32(3)][i32(3)]))));
    if(is_weighted_0(_S159.weights_0))
    {
        o_1.worldNormal_0 = posed_normal_0(mat3x3<f32>(model_3[i32(0)].xyz, model_3[i32(1)].xyz, model_3[i32(2)].xyz), _S158.normal_2);
    }
    else
    {
        o_1.worldNormal_0 = posed_normal_0(mat3x3<f32>(instance_0[i32(0)].xyz, instance_0[i32(1)].xyz, instance_0[i32(2)].xyz), (((vec4<f32>(_S158.normal_2, 0.0f)) * (mat4x4<f32>(prim_0.normal_matrix_0.data_0[i32(0)][i32(0)], prim_0.normal_matrix_0.data_0[i32(1)][i32(0)], prim_0.normal_matrix_0.data_0[i32(2)][i32(0)], prim_0.normal_matrix_0.data_0[i32(3)][i32(0)], prim_0.normal_matrix_0.data_0[i32(0)][i32(1)], prim_0.normal_matrix_0.data_0[i32(1)][i32(1)], prim_0.normal_matrix_0.data_0[i32(2)][i32(1)], prim_0.normal_matrix_0.data_0[i32(3)][i32(1)], prim_0.normal_matrix_0.data_0[i32(0)][i32(2)], prim_0.normal_matrix_0.data_0[i32(1)][i32(2)], prim_0.normal_matrix_0.data_0[i32(2)][i32(2)], prim_0.normal_matrix_0.data_0[i32(3)][i32(2)], prim_0.normal_matrix_0.data_0[i32(0)][i32(3)], prim_0.normal_matrix_0.data_0[i32(1)][i32(3)], prim_0.normal_matrix_0.data_0[i32(2)][i32(3)], prim_0.normal_matrix_0.data_0[i32(3)][i32(3)])))).xyz);
    }
    o_1.worldTangent_0 = posed_tangent_0(mat3x3<f32>(model_3[i32(0)].xyz, model_3[i32(1)].xyz, model_3[i32(2)].xyz), _S158.tangent_2);
    o_1.uv_11 = _S158.uv_12;
    o_1.lightSpacePos_1 = (((worldPos_4) * (mat4x4<f32>(frame_0.light_space_0.data_0[i32(0)][i32(0)], frame_0.light_space_0.data_0[i32(1)][i32(0)], frame_0.light_space_0.data_0[i32(2)][i32(0)], frame_0.light_space_0.data_0[i32(3)][i32(0)], frame_0.light_space_0.data_0[i32(0)][i32(1)], frame_0.light_space_0.data_0[i32(1)][i32(1)], frame_0.light_space_0.data_0[i32(2)][i32(1)], frame_0.light_space_0.data_0[i32(3)][i32(1)], frame_0.light_space_0.data_0[i32(0)][i32(2)], frame_0.light_space_0.data_0[i32(1)][i32(2)], frame_0.light_space_0.data_0[i32(2)][i32(2)], frame_0.light_space_0.data_0[i32(3)][i32(2)], frame_0.light_space_0.data_0[i32(0)][i32(3)], frame_0.light_space_0.data_0[i32(1)][i32(3)], frame_0.light_space_0.data_0[i32(2)][i32(3)], frame_0.light_space_0.data_0[i32(3)][i32(3)]))));
    o_1.worldPosition_0 = worldPos_4.xyz;
    o_1.vertexColor_0 = _S158.color_3;
    o_1.uv1_0 = _S158.uv1_1;
    return o_1;
}

fn world_position_0( position_8 : vec3<f32>,  vertex_1 : u32,  instance_1 : mat4x4<f32>) -> vec4<f32>
{
    var _S160 : SkinVertex_0 = skin_of_0(vertex_1);
    return (((vec4<f32>(position_8, 1.0f)) * ((((skin_matrix_0(_S160)) * (instance_1))))));
}

struct vertexOutput_0
{
    @builtin(position) output_0 : vec4<f32>,
};

struct vertexInput_1
{
    @location(0) position_9 : vec3<f32>,
    @location(6) instance0_1 : vec4<f32>,
    @location(7) instance1_1 : vec4<f32>,
    @location(8) instance2_1 : vec4<f32>,
    @location(9) instance3_1 : vec4<f32>,
};

@vertex
fn vs_wire( _S161 : vertexInput_1, @builtin(vertex_index) vertex_2 : u32) -> vertexOutput_0
{
    var _S162 : vertexOutput_0 = vertexOutput_0( (((world_position_0(_S161.position_9, vertex_2, instance_matrix_0(_S161.instance0_1, _S161.instance1_1, _S161.instance2_1, _S161.instance3_1))) * (mat4x4<f32>(frame_0.view_proj_0.data_0[i32(0)][i32(0)], frame_0.view_proj_0.data_0[i32(1)][i32(0)], frame_0.view_proj_0.data_0[i32(2)][i32(0)], frame_0.view_proj_0.data_0[i32(3)][i32(0)], frame_0.view_proj_0.data_0[i32(0)][i32(1)], frame_0.view_proj_0.data_0[i32(1)][i32(1)], frame_0.view_proj_0.data_0[i32(2)][i32(1)], frame_0.view_proj_0.data_0[i32(3)][i32(1)], frame_0.view_proj_0.data_0[i32(0)][i32(2)], frame_0.view_proj_0.data_0[i32(1)][i32(2)], frame_0.view_proj_0.data_0[i32(2)][i32(2)], frame_0.view_proj_0.data_0[i32(3)][i32(2)], frame_0.view_proj_0.data_0[i32(0)][i32(3)], frame_0.view_proj_0.data_0[i32(1)][i32(3)], frame_0.view_proj_0.data_0[i32(2)][i32(3)], frame_0.view_proj_0.data_0[i32(3)][i32(3)])))) );
    return _S162;
}

fn srgb_to_linear_0( encoded_0 : vec3<f32>) -> vec3<f32>
{
    return select(pow((max(encoded_0, vec3<f32>(0.0f)) + vec3<f32>(0.054999999701976776f)) / vec3<f32>(1.0549999475479126f), vec3<f32>(2.4000000953674316f)), encoded_0 / vec3<f32>(12.920000076293945f), (encoded_0 < vec3<f32>(0.040449999272823334f)));
}

fn debug_code_0( value_0 : vec3<f32>) -> vec3<f32>
{
    return srgb_to_linear_0(saturate(value_0));
}

struct pixelOutput_0
{
    @location(0) output_1 : vec4<f32>,
};

@fragment
fn fs_wire() -> pixelOutput_0
{
    var _S163 : pixelOutput_0 = pixelOutput_0( vec4<f32>(debug_code_0(vec3<f32>(0.25f, 1.0f, 0.75f)), 1.0f) );
    return _S163;
}

fn shadow_view_proj_0() -> mat4x4<f32>
{
    var view_0 : u32 = shadowView_0.index_0.x;
    if(view_0 == u32(1))
    {
        return mat4x4<f32>(frame_0.light_space_1_0.data_0[i32(0)][i32(0)], frame_0.light_space_1_0.data_0[i32(1)][i32(0)], frame_0.light_space_1_0.data_0[i32(2)][i32(0)], frame_0.light_space_1_0.data_0[i32(3)][i32(0)], frame_0.light_space_1_0.data_0[i32(0)][i32(1)], frame_0.light_space_1_0.data_0[i32(1)][i32(1)], frame_0.light_space_1_0.data_0[i32(2)][i32(1)], frame_0.light_space_1_0.data_0[i32(3)][i32(1)], frame_0.light_space_1_0.data_0[i32(0)][i32(2)], frame_0.light_space_1_0.data_0[i32(1)][i32(2)], frame_0.light_space_1_0.data_0[i32(2)][i32(2)], frame_0.light_space_1_0.data_0[i32(3)][i32(2)], frame_0.light_space_1_0.data_0[i32(0)][i32(3)], frame_0.light_space_1_0.data_0[i32(1)][i32(3)], frame_0.light_space_1_0.data_0[i32(2)][i32(3)], frame_0.light_space_1_0.data_0[i32(3)][i32(3)]);
    }
    if(view_0 == u32(2))
    {
        return mat4x4<f32>(frame_0.light_space_2_0.data_0[i32(0)][i32(0)], frame_0.light_space_2_0.data_0[i32(1)][i32(0)], frame_0.light_space_2_0.data_0[i32(2)][i32(0)], frame_0.light_space_2_0.data_0[i32(3)][i32(0)], frame_0.light_space_2_0.data_0[i32(0)][i32(1)], frame_0.light_space_2_0.data_0[i32(1)][i32(1)], frame_0.light_space_2_0.data_0[i32(2)][i32(1)], frame_0.light_space_2_0.data_0[i32(3)][i32(1)], frame_0.light_space_2_0.data_0[i32(0)][i32(2)], frame_0.light_space_2_0.data_0[i32(1)][i32(2)], frame_0.light_space_2_0.data_0[i32(2)][i32(2)], frame_0.light_space_2_0.data_0[i32(3)][i32(2)], frame_0.light_space_2_0.data_0[i32(0)][i32(3)], frame_0.light_space_2_0.data_0[i32(1)][i32(3)], frame_0.light_space_2_0.data_0[i32(2)][i32(3)], frame_0.light_space_2_0.data_0[i32(3)][i32(3)]);
    }
    if(view_0 == u32(3))
    {
        return mat4x4<f32>(shadowView_0.face_0.data_0[i32(0)][i32(0)], shadowView_0.face_0.data_0[i32(1)][i32(0)], shadowView_0.face_0.data_0[i32(2)][i32(0)], shadowView_0.face_0.data_0[i32(3)][i32(0)], shadowView_0.face_0.data_0[i32(0)][i32(1)], shadowView_0.face_0.data_0[i32(1)][i32(1)], shadowView_0.face_0.data_0[i32(2)][i32(1)], shadowView_0.face_0.data_0[i32(3)][i32(1)], shadowView_0.face_0.data_0[i32(0)][i32(2)], shadowView_0.face_0.data_0[i32(1)][i32(2)], shadowView_0.face_0.data_0[i32(2)][i32(2)], shadowView_0.face_0.data_0[i32(3)][i32(2)], shadowView_0.face_0.data_0[i32(0)][i32(3)], shadowView_0.face_0.data_0[i32(1)][i32(3)], shadowView_0.face_0.data_0[i32(2)][i32(3)], shadowView_0.face_0.data_0[i32(3)][i32(3)]);
    }
    return mat4x4<f32>(frame_0.light_space_0.data_0[i32(0)][i32(0)], frame_0.light_space_0.data_0[i32(1)][i32(0)], frame_0.light_space_0.data_0[i32(2)][i32(0)], frame_0.light_space_0.data_0[i32(3)][i32(0)], frame_0.light_space_0.data_0[i32(0)][i32(1)], frame_0.light_space_0.data_0[i32(1)][i32(1)], frame_0.light_space_0.data_0[i32(2)][i32(1)], frame_0.light_space_0.data_0[i32(3)][i32(1)], frame_0.light_space_0.data_0[i32(0)][i32(2)], frame_0.light_space_0.data_0[i32(1)][i32(2)], frame_0.light_space_0.data_0[i32(2)][i32(2)], frame_0.light_space_0.data_0[i32(3)][i32(2)], frame_0.light_space_0.data_0[i32(0)][i32(3)], frame_0.light_space_0.data_0[i32(1)][i32(3)], frame_0.light_space_0.data_0[i32(2)][i32(3)], frame_0.light_space_0.data_0[i32(3)][i32(3)]);
}

struct vertexOutput_1
{
    @builtin(position) output_2 : vec4<f32>,
};

struct vertexInput_2
{
    @location(0) position_10 : vec3<f32>,
    @location(6) instance0_2 : vec4<f32>,
    @location(7) instance1_2 : vec4<f32>,
    @location(8) instance2_2 : vec4<f32>,
    @location(9) instance3_2 : vec4<f32>,
};

@vertex
fn vs_shadow( _S164 : vertexInput_2, @builtin(vertex_index) vertex_3 : u32) -> vertexOutput_1
{
    var _S165 : vertexOutput_1 = vertexOutput_1( (((world_position_0(_S164.position_10, vertex_3, instance_matrix_0(_S164.instance0_2, _S164.instance1_2, _S164.instance2_2, _S164.instance3_2))) * (shadow_view_proj_0()))) );
    return _S165;
}

fn base_color_uv_select_0( uv0_0 : vec2<f32>,  uv1_2 : vec2<f32>) -> vec2<f32>
{
    var _S166 : vec2<f32>;
    if(((u32(prim_0.material_flags_0.y) & (u32(1)))) != u32(0))
    {
        _S166 = uv1_2;
    }
    else
    {
        _S166 = uv0_0;
    }
    return _S166;
}

struct VsShadowMaskedOut_0
{
    @builtin(position) pos_0 : vec4<f32>,
    @location(0) uv_13 : vec2<f32>,
    @location(1) alpha_0 : f32,
};

struct vertexInput_3
{
    @location(0) position_11 : vec3<f32>,
    @location(1) normal_3 : vec3<f32>,
    @location(2) color_4 : vec4<f32>,
    @location(3) uv_14 : vec2<f32>,
    @location(4) tangent_3 : vec4<f32>,
    @location(5) uv1_3 : vec2<f32>,
    @location(6) instance0_3 : vec4<f32>,
    @location(7) instance1_3 : vec4<f32>,
    @location(8) instance2_3 : vec4<f32>,
    @location(9) instance3_3 : vec4<f32>,
};

@vertex
fn vs_shadow_masked( _S167 : vertexInput_3, @builtin(vertex_index) vertex_4 : u32) -> VsShadowMaskedOut_0
{
    var o_2 : VsShadowMaskedOut_0;
    o_2.pos_0 = (((world_position_0(_S167.position_11, vertex_4, instance_matrix_0(_S167.instance0_3, _S167.instance1_3, _S167.instance2_3, _S167.instance3_3))) * (shadow_view_proj_0())));
    o_2.uv_13 = base_color_uv_select_0(_S167.uv_14, _S167.uv1_3);
    o_2.alpha_0 = _S167.color_4.w;
    return o_2;
}

fn transform_uv_0( uv_15 : vec2<f32>,  row0_0 : vec3<f32>,  row1_0 : vec3<f32>) -> vec2<f32>
{
    var _S168 : vec3<f32> = vec3<f32>(uv_15, 1.0f);
    return vec2<f32>(dot(_S168, row0_0), dot(_S168, row1_0));
}

fn base_color_uv_rows_0( uv_16 : vec2<f32>) -> vec2<f32>
{
    return transform_uv_0(uv_16, prim_0.base_uv_row0_0.xyz, prim_0.base_uv_row1_0.xyz);
}

fn prim_alpha_mode_0() -> i32
{
    return i32(prim_0.material_flags_0.z);
}

fn alpha_masked_out_0( alpha_mode_0 : i32,  alpha_1 : f32,  cutoff_0 : f32) -> bool
{
    var _S169 : bool;
    if(alpha_mode_0 == i32(1))
    {
        _S169 = (alpha_1 < cutoff_0);
    }
    else
    {
        _S169 = false;
    }
    return _S169;
}

fn cut_out_0( In_0 : VsShadowMaskedOut_0) -> bool
{
    return alpha_masked_out_0(prim_alpha_mode_0(), prim_0.base_color_0.w * (textureSample((baseColorTex_0), (baseColorSampler_0), (base_color_uv_rows_0(In_0.uv_13)), (vec2<i32>(i32(0))))).w * In_0.alpha_0, prim_0.emissive_factor_0.w);
}

struct pixelInput_0
{
    @location(0) uv_17 : vec2<f32>,
    @location(1) alpha_2 : f32,
};

@fragment
fn fs_shadow_masked( _S170 : pixelInput_0, @builtin(position) pos_1 : vec4<f32>)
{
    var _S171 : VsShadowMaskedOut_0 = VsShadowMaskedOut_0( pos_1, _S170.uv_17, _S170.alpha_2 );
    if(cut_out_0(_S171))
    {
        discard;
    }
    return;
}

struct pixelOutput_1
{
    @location(0) output_3 : vec4<f32>,
};

@fragment
fn fs_silhouette() -> pixelOutput_1
{
    var _S172 : pixelOutput_1 = pixelOutput_1( vec4<f32>(1.0f) );
    return _S172;
}

struct pixelOutput_2
{
    @location(0) output_4 : vec4<f32>,
};

struct pixelInput_1
{
    @location(0) uv_18 : vec2<f32>,
    @location(1) alpha_3 : f32,
};

@fragment
fn fs_silhouette_masked( _S173 : pixelInput_1, @builtin(position) pos_2 : vec4<f32>) -> pixelOutput_2
{
    var _S174 : VsShadowMaskedOut_0 = VsShadowMaskedOut_0( pos_2, _S173.uv_18, _S173.alpha_3 );
    if(cut_out_0(_S174))
    {
        discard;
    }
    var _S175 : pixelOutput_2 = pixelOutput_2( vec4<f32>(1.0f) );
    return _S175;
}

fn base_color_uv_0( uv0_1 : vec2<f32>,  uv1_4 : vec2<f32>) -> vec2<f32>
{
    return base_color_uv_rows_0(base_color_uv_select_0(uv0_1, uv1_4));
}

fn metallic_roughness_uv_0( uv0_2 : vec2<f32>,  uv1_5 : vec2<f32>) -> vec2<f32>
{
    var uv_19 : vec2<f32>;
    if(((u32(prim_0.material_flags_0.y) & (u32(2)))) != u32(0))
    {
        uv_19 = uv1_5;
    }
    else
    {
        uv_19 = uv0_2;
    }
    return transform_uv_0(uv_19, prim_0.mr_uv_row0_0.xyz, prim_0.mr_uv_row1_0.xyz);
}

fn normal_uv_0( uv0_3 : vec2<f32>,  uv1_6 : vec2<f32>) -> vec2<f32>
{
    var uv_20 : vec2<f32>;
    if(((u32(prim_0.material_flags_0.y) & (u32(4)))) != u32(0))
    {
        uv_20 = uv1_6;
    }
    else
    {
        uv_20 = uv0_3;
    }
    return transform_uv_0(uv_20, prim_0.normal_uv_row0_0.xyz, prim_0.normal_uv_row1_0.xyz);
}

fn emissive_uv_0( uv0_4 : vec2<f32>,  uv1_7 : vec2<f32>) -> vec2<f32>
{
    var uv_21 : vec2<f32>;
    if(((u32(prim_0.material_flags_0.y) & (u32(8)))) != u32(0))
    {
        uv_21 = uv1_7;
    }
    else
    {
        uv_21 = uv0_4;
    }
    return transform_uv_0(uv_21, prim_0.emissive_uv_row0_0.xyz, prim_0.emissive_uv_row1_0.xyz);
}

fn occlusion_uv_0( uv0_5 : vec2<f32>,  uv1_8 : vec2<f32>) -> vec2<f32>
{
    var uv_22 : vec2<f32>;
    if(((u32(prim_0.material_flags_0.y) & (u32(16)))) != u32(0))
    {
        uv_22 = uv1_8;
    }
    else
    {
        uv_22 = uv0_5;
    }
    return transform_uv_0(uv_22, prim_0.occlusion_uv_row0_0.xyz, prim_0.occlusion_uv_row1_0.xyz);
}

fn material_metallic_0( factor_0 : f32,  sampled_0 : f32) -> f32
{
    return clamp(factor_0 * sampled_0, 0.0f, 1.0f);
}

fn material_roughness_0( factor_1 : f32,  sampled_1 : f32) -> f32
{
    return clamp(factor_1 * sampled_1, 0.045000001788139343f, 1.0f);
}

fn material_occlusion_0( strength_1 : f32,  sampled_2 : f32) -> f32
{
    return mix(1.0f, sampled_2, strength_1);
}

fn tangent_space_normal_0( texel_12 : vec3<f32>,  scale_0 : f32) -> vec3<f32>
{
    var n_13 : vec3<f32> = texel_12 * vec3<f32>(2.0f) - vec3<f32>(1.0f);
    if((texel_12.z) == 0.0f)
    {
        n_13[i32(2)] = sqrt(saturate(1.0f - dot(n_13.xy, n_13.xy)));
    }
    return vec3<f32>(n_13.xy * vec2<f32>(scale_0), n_13.z);
}

fn shows_front_0( wound_front_0 : bool,  unsure_0 : bool,  normal_4 : vec3<f32>,  to_viewer_0 : vec3<f32>) -> bool
{
    var _S176 : bool;
    if(unsure_0)
    {
        _S176 = ((dot(normal_4, to_viewer_0)) >= 0.0f);
    }
    else
    {
        _S176 = wound_front_0;
    }
    return _S176;
}

fn apply_normal_map_0( normal_5 : vec3<f32>,  tangent_4 : vec4<f32>,  tangent_normal_0 : vec3<f32>,  front_face_0 : bool) -> vec3<f32>
{
    var _S177 : vec3<f32> = tangent_4.xyz;
    var t_2 : vec3<f32> = normalize_or_0(_S177 - normal_5 * vec3<f32>(dot(normal_5, _S177)), vec3<f32>(0.0f));
    var mapped_0 : vec3<f32> = normalize_or_0((((mat3x3<f32>(t_2, cross(normal_5, t_2) * vec3<f32>(tangent_4.w), normal_5)) * (tangent_normal_0))), normal_5);
    var _S178 : vec3<f32>;
    if(front_face_0)
    {
        _S178 = mapped_0;
    }
    else
    {
        _S178 = - mapped_0;
    }
    return _S178;
}

fn roughness_over_pixel_0( roughness_9 : f32,  across_4 : vec3<f32>,  down_3 : vec3<f32>) -> f32
{
    var alpha_4 : f32 = roughness_9 * roughness_9;
    return sqrt(sqrt(saturate(alpha_4 * alpha_4 + min(2.0f * (0.25f * (dot(across_4, across_4) + dot(down_3, down_3))), 0.18000000715255737f))));
}

fn no_layers_0() -> SurfaceLayers_0
{
    var layers_9 : SurfaceLayers_0;
    layers_9.coat_0 = 0.0f;
    layers_9.coat_roughness_0 = 0.0f;
    var _S179 : vec3<f32> = vec3<f32>(0.0f);
    layers_9.coat_normal_0 = _S179;
    var _S180 : vec2<f32> = vec2<f32>(0.0f);
    layers_9.coat_energy_0 = _S180;
    layers_9.sheen_1 = _S179;
    layers_9.sheen_roughness_0 = 0.0f;
    layers_9.sheen_seen_0 = 0.0f;
    layers_9.anisotropy_1 = 0.0f;
    layers_9.stretch_0 = _S179;
    layers_9.stretch_alpha_0 = _S180;
    return layers_9;
}

fn material_layers_0( lobes_1 : vec4<f32>,  sheen_2 : vec4<f32>,  normal_6 : vec3<f32>,  tangent_5 : vec4<f32>,  front_face_1 : bool) -> SurfaceLayers_0
{
    var layers_10 : SurfaceLayers_0 = no_layers_0();
    layers_10.coat_0 = lobes_1.x;
    layers_10.coat_roughness_0 = max(lobes_1.y, 0.045000001788139343f);
    var _S181 : vec3<f32>;
    if(front_face_1)
    {
        _S181 = normal_6;
    }
    else
    {
        _S181 = - normal_6;
    }
    layers_10.coat_normal_0 = _S181;
    layers_10.sheen_1 = sheen_2.xyz;
    layers_10.sheen_roughness_0 = max(sheen_2.w, 0.070000000298023224f);
    layers_10.anisotropy_1 = lobes_1.z;
    var _S182 : vec3<f32> = tangent_5.xyz;
    var t_3 : vec3<f32> = normalize_or_0(_S182 - normal_6 * vec3<f32>(dot(normal_6, _S182)), vec3<f32>(0.0f));
    var _S183 : f32 = lobes_1.w;
    layers_10.stretch_0 = vec3<f32>(cos(_S183)) * t_3 + vec3<f32>((sin(_S183) * tangent_5.w)) * cross(normal_6, t_3);
    return layers_10;
}

struct SurfacePoint_0
{
     position_12 : vec3<f32>,
     n_14 : vec3<f32>,
     albedo_3 : vec3<f32>,
     metallic_3 : f32,
     dielectric_1 : vec4<f32>,
     roughness_10 : f32,
     occlusion_0 : f32,
     emissive_0 : vec3<f32>,
     layers_11 : SurfaceLayers_0,
};

struct MaterialSample_0
{
     surface_3 : SurfacePoint_0,
     alpha_5 : f32,
};

fn sample_material_0( In_1 : VsOut_0,  isFrontFace_0 : bool) -> MaterialSample_0
{
    var bias_0 : f32 = frame_0.ambient_occlusion_0.w;
    var mrSample_0 : vec4<f32> = (textureSampleBias((metalRoughTex_0), (metalRoughSampler_0), (metallic_roughness_uv_0(In_1.uv_11, In_1.uv1_0)), (bias_0)));
    var normalSample_0 : vec4<f32> = (textureSampleBias((normalTex_0), (normalSampler_0), (normal_uv_0(In_1.uv_11, In_1.uv1_0)), (bias_0)));
    var emissiveSample_0 : vec4<f32> = (textureSampleBias((emissiveTex_0), (emissiveSampler_0), (emissive_uv_0(In_1.uv_11, In_1.uv1_0)), (bias_0)));
    var occlusionSample_0 : vec4<f32> = (textureSampleBias((occlusionTex_0), (occlusionSampler_0), (occlusion_uv_0(In_1.uv_11, In_1.uv1_0)), (bias_0)));
    var albedo_4 : vec4<f32> = prim_0.base_color_0 * (textureSampleBias((baseColorTex_0), (baseColorSampler_0), (base_color_uv_0(In_1.uv_11, In_1.uv1_0)), (bias_0))) * In_1.vertexColor_0;
    var m_2 : MaterialSample_0;
    m_2.alpha_5 = albedo_4.w;
    m_2.surface_3.position_12 = In_1.worldPosition_0;
    m_2.surface_3.albedo_3 = albedo_4.xyz;
    m_2.surface_3.metallic_3 = material_metallic_0(prim_0.material_factors_0.x, mrSample_0.z);
    m_2.surface_3.dielectric_1 = prim_0.dielectric_0;
    var _S184 : f32 = material_roughness_0(prim_0.material_factors_0.y, mrSample_0.y);
    m_2.surface_3.occlusion_0 = material_occlusion_0(prim_0.material_factors_0.z, occlusionSample_0.x);
    m_2.surface_3.emissive_0 = prim_0.emissive_factor_0.xyz * emissiveSample_0.xyz;
    var v_6 : vec3<f32> = normalize(frame_0.camera_position_0.xyz - In_1.worldPosition_0);
    var nGeom_0 : vec3<f32> = normalize_or_0(In_1.worldNormal_0, v_6);
    var front_0 : bool = shows_front_0(isFrontFace_0, ((prim_0.material_flags_0.w) > 0.5f), nGeom_0, v_6);
    var n_15 : vec3<f32> = apply_normal_map_0(nGeom_0, In_1.worldTangent_0, tangent_space_normal_0(normalSample_0.xyz, prim_0.material_factors_0.w), front_0);
    m_2.surface_3.n_14 = n_15;
    m_2.surface_3.roughness_10 = roughness_over_pixel_0(_S184, dpdx(n_15), dpdy(n_15));
    m_2.surface_3.layers_11 = material_layers_0(prim_0.lobes_0, prim_0.sheen_0, nGeom_0, In_1.worldTangent_0, front_0);
    m_2.surface_3.layers_11.coat_roughness_0 = roughness_over_pixel_0(m_2.surface_3.layers_11.coat_roughness_0, dpdx(m_2.surface_3.layers_11.coat_normal_0), dpdy(m_2.surface_3.layers_11.coat_normal_0));
    return m_2;
}

fn frame_debug_view_0() -> u32
{
    return u32(frame_0.debug_view_0.x);
}

struct GBufferTexels_0
{
     normalMetallic_0 : vec4<f32>,
     albedoOcclusion_0 : vec4<f32>,
     roughnessEmissive_0 : vec4<f32>,
     dielectric_2 : vec4<f32>,
};

fn gbuffer_pack_0( s_1 : SurfacePoint_0,  unlit_0 : bool) -> GBufferTexels_0
{
    var t_4 : GBufferTexels_0;
    var _S185 : f32;
    if(unlit_0)
    {
        _S185 = -1.0f;
    }
    else
    {
        _S185 = s_1.metallic_3;
    }
    t_4.normalMetallic_0 = vec4<f32>(s_1.n_14, _S185);
    t_4.albedoOcclusion_0 = vec4<f32>(s_1.albedo_3, s_1.occlusion_0);
    t_4.roughnessEmissive_0 = vec4<f32>(s_1.roughness_10, s_1.emissive_0);
    t_4.dielectric_2 = vec4<f32>(sqrt(saturate(s_1.dielectric_1.xyz)), s_1.dielectric_1.w);
    return t_4;
}

fn gbuffer_unpack_0( t_5 : GBufferTexels_0,  position_13 : vec3<f32>) -> SurfacePoint_0
{
    var s_2 : SurfacePoint_0;
    s_2.position_12 = position_13;
    s_2.n_14 = normalize_or_0(t_5.normalMetallic_0.xyz, vec3<f32>(0.0f, 1.0f, 0.0f));
    s_2.albedo_3 = t_5.albedoOcclusion_0.xyz;
    s_2.metallic_3 = t_5.normalMetallic_0.w;
    s_2.roughness_10 = t_5.roughnessEmissive_0.x;
    s_2.occlusion_0 = t_5.albedoOcclusion_0.w;
    s_2.emissive_0 = t_5.roughnessEmissive_0.yzw;
    var _S186 : vec3<f32> = t_5.dielectric_2.xyz;
    s_2.dielectric_1 = vec4<f32>(_S186 * _S186, t_5.dielectric_2.w);
    s_2.layers_11 = no_layers_0();
    return s_2;
}

fn debug_nearness_0( viewDepth_4 : f32,  reach_7 : f32) -> f32
{
    return saturate(1.0f - viewDepth_4 / max(reach_7, 9.99999997475242708e-07f));
}

fn debug_cascade_code_0( cascade_13 : i32) -> vec3<f32>
{
    if(cascade_13 == i32(0))
    {
        return vec3<f32>(1.0f, 0.25f, 0.25f);
    }
    if(cascade_13 == i32(1))
    {
        return vec3<f32>(0.25f, 1.0f, 0.25f);
    }
    if(cascade_13 == i32(2))
    {
        return vec3<f32>(0.25f, 0.25f, 1.0f);
    }
    return vec3<f32>(0.5f, 0.5f, 0.5f);
}

fn debug_view_color_0( view_1 : u32,  s_3 : SurfacePoint_0,  viewDepth_5 : f32,  reach_8 : f32,  cascade_14 : i32) -> vec3<f32>
{
    if(view_1 == u32(1))
    {
        return saturate(s_3.albedo_3);
    }
    if(view_1 == u32(5))
    {
        return saturate(s_3.emissive_0);
    }
    if(view_1 == u32(7))
    {
        return saturate(s_3.dielectric_1.xyz);
    }
    if(view_1 == u32(2))
    {
        var _S187 : vec3<f32> = vec3<f32>(0.5f);
        return debug_code_0(s_3.n_14 * _S187 + _S187);
    }
    if(view_1 == u32(3))
    {
        return debug_code_0(vec3<f32>(s_3.roughness_10));
    }
    if(view_1 == u32(4))
    {
        return debug_code_0(vec3<f32>(s_3.metallic_3));
    }
    if(view_1 == u32(6))
    {
        return debug_code_0(vec3<f32>(s_3.occlusion_0));
    }
    if(view_1 == u32(8))
    {
        return debug_code_0(vec3<f32>(debug_nearness_0(viewDepth_5, reach_8)));
    }
    if(view_1 == u32(9))
    {
        return debug_code_0(debug_cascade_code_0(cascade_14));
    }
    return debug_code_0(vec3<f32>(0.125f, 0.125f, 0.125f));
}

fn frame_debug_color_0( s_4 : SurfacePoint_0) -> vec3<f32>
{
    var viewDepth_6 : f32 = dot(s_4.position_12 - frame_0.camera_position_0.xyz, frame_0.shadow_view_dir_0.xyz);
    return debug_view_color_0(frame_debug_view_0(), s_4, viewDepth_6, frame_0.debug_view_0.y, find_cascade_0(s_4.position_12, viewDepth_6, frame_0.cascade_splits_0.xy, clamp(i32(frame_0.shadow_params_0.x), i32(0), i32(3))).cascade_4);
}

fn surface_reflectance_0( albedo_5 : vec3<f32>,  metallic_4 : f32,  dielectric_3 : vec4<f32>) -> vec4<f32>
{
    return mix(dielectric_3, vec4<f32>(albedo_5, 1.0f), vec4<f32>(metallic_4));
}

fn ggx_energy_coordinates_0( n_dot_v_1 : f32,  roughness_11 : f32) -> vec2<f32>
{
    var low_1 : vec2<f32> = vec2<f32>(pow(9.9999997473787516e-05f, 0.3333333432674408f), sqrt(0.045000001788139343f));
    return (vec2<f32>(pow(clamp(n_dot_v_1, 9.9999997473787516e-05f, 1.0f), 0.3333333432674408f), sqrt(clamp(roughness_11, 0.045000001788139343f, 1.0f))) - low_1) / (vec2<f32>(1.0f) - low_1);
}

fn ggx_energy_weights_0( f_1 : f32) -> vec4<f32>
{
    var g_1 : f32 = 1.0f - f_1;
    return vec4<f32>(g_1 * g_1 * g_1, 4.0f - 6.0f * f_1 * f_1 + 3.0f * f_1 * f_1 * f_1, 4.0f - 6.0f * g_1 * g_1 + 3.0f * g_1 * g_1 * g_1, f_1 * f_1 * f_1) / vec4<f32>(6.0f);
}

fn ggx_energy_fit_0( t_6 : vec2<f32>) -> vec2<f32>
{
    var x_1 : vec2<f32> = t_6 * vec2<f32>(11.0f) + vec2<f32>(1.0f);
    var cell_1 : vec2<f32> = clamp(floor(x_1), vec2<f32>(1.0f), vec2<f32>(11.0f));
    var _S188 : f32 = cell_1.x;
    var _S189 : vec4<f32> = ggx_energy_weights_0(x_1.x - _S188);
    var _S190 : f32 = cell_1.y;
    var _S191 : vec4<f32> = ggx_energy_weights_0(x_1.y - _S190);
    var _S192 : i32 = i32(_S188 - 1.0f) * i32(14) + i32(_S190 - 1.0f);
    var _S193 : vec2<f32> = vec2<f32>(0.0f);
    var i_6 : i32 = i32(0);
    var e_0 : vec2<f32> = _S193;
    loop
    {
        if((i_6 < i32(4)))
        {
        }
        else
        {
            break;
        }
        var j_1 : i32 = i32(0);
        var row_0 : vec2<f32> = _S193;
        loop
        {
            if((j_1 < i32(4)))
            {
            }
            else
            {
                break;
            }
            var row_1 : vec2<f32> = row_0 + GGX_ENERGY_COEFFICIENTS_0[_S192 + i_6 * i32(14) + j_1] * vec2<f32>(_S191[j_1]);
            j_1 = j_1 + i32(1);
            row_0 = row_1;
        }
        var e_1 : vec2<f32> = e_0 + row_0 * vec2<f32>(_S189[i_6]);
        i_6 = i_6 + i32(1);
        e_0 = e_1;
    }
    return e_0;
}

fn ggx_energy_0( n_dot_v_2 : f32,  roughness_12 : f32) -> vec2<f32>
{
    return ggx_energy_fit_0(ggx_energy_coordinates_0(n_dot_v_2, roughness_12));
}

fn coat_toward_0( layers_12 : ptr<function, SurfaceLayers_0>,  n_16 : vec3<f32>,  v_7 : vec3<f32>)
{
    if((((*layers_12).coat_0) <= 0.0f))
    {
        return;
    }
    if(((dot((*layers_12).coat_normal_0, v_7)) < 9.9999997473787516e-05f))
    {
        (*layers_12).coat_normal_0 = n_16;
    }
    (*layers_12).coat_energy_0 = ggx_energy_0(dot((*layers_12).coat_normal_0, v_7), (*layers_12).coat_roughness_0);
    return;
}

fn sheen_energy_0( n_dot_v_3 : f32,  roughness_13 : f32) -> f32
{
    var u_0 : f32 = 2.0f * sqrt(clamp(n_dot_v_3, 9.9999997473787516e-05f, 1.0f)) - 1.0f;
    var _S194 : vec4<f32> = vec4<f32>((2.7000000476837158f * sqrt(clamp(roughness_13, 0.070000000298023224f, 1.0f)) - 1.7000000476837158f));
    var _S195 : f32 = u_0 * u_0;
    return exp(dot(((((vec4<f32>(0.62050002813339233f, 1.2259500026702881f, 0.1979299932718277f, -0.2125999927520752f) * _S194 + vec4<f32>(-1.1440900564193726f, -2.0266199111938477f, -1.0843700170516968f, -0.11653999984264374f)) * _S194 + vec4<f32>(0.33842000365257263f, 1.5206600427627563f, 1.5649000406265259f, 0.45194000005722046f)) * _S194 + vec4<f32>(0.027739999815821648f, -1.8876199722290039f, -1.3797199726104736f, -0.24627000093460083f)) * _S194 + vec4<f32>(0.67765998840332031f, 2.0054600238800049f, 1.4270700216293335f, 0.49434998631477356f)) * _S194 + vec4<f32>(-1.1346999406814575f, -1.7041300535202026f, -0.94463998079299927f, -0.4380899965763092f), vec4<f32>(1.0f, u_0, _S195, _S195 * u_0)));
}

fn stretched_alpha_0( roughness_14 : f32,  strength_2 : f32) -> vec2<f32>
{
    var _S196 : f32 = max(roughness_14, 0.045000001788139343f);
    var across_5 : f32 = _S196 * _S196;
    return vec2<f32>(mix(across_5, 1.0f, strength_2 * strength_2), across_5);
}

fn stretched_frame_0( n_17 : vec3<f32>,  stretch_2 : vec3<f32>,  direction_1 : vec3<f32>) -> vec3<f32>
{
    return vec3<f32>(dot(direction_1, stretch_2), dot(direction_1, cross(n_17, stretch_2)), dot(direction_1, n_17));
}

fn sample_ggx_visible_normal_0( v_8 : vec3<f32>,  alpha_6 : f32,  u_1 : vec2<f32>) -> vec3<f32>
{
    var vh_0 : vec3<f32> = normalize(vec3<f32>(alpha_6 * v_8.x, alpha_6 * v_8.y, v_8.z));
    var _S197 : f32 = vh_0.x;
    var _S198 : f32 = vh_0.y;
    var length_squared_0 : f32 = _S197 * _S197 + _S198 * _S198;
    var t1_0 : vec3<f32>;
    if((length_squared_0 > 0.0f))
    {
        t1_0 = vec3<f32>(- _S198, _S197, 0.0f) / vec3<f32>(sqrt(length_squared_0));
    }
    else
    {
        t1_0 = vec3<f32>(1.0f, 0.0f, 0.0f);
    }
    var r_5 : f32 = sqrt(u_1.x);
    var phi_0 : f32 = 6.2831854820251465f * u_1.y;
    var p1_0 : f32 = r_5 * cos(phi_0);
    var s_5 : f32 = 0.5f * (1.0f + vh_0.z);
    var _S199 : f32 = 1.0f - p1_0 * p1_0;
    var p2_0 : f32 = (1.0f - s_5) * sqrt(max(_S199, 0.0f)) + s_5 * (r_5 * sin(phi_0));
    var nh_0 : vec3<f32> = vec3<f32>(p1_0) * t1_0 + vec3<f32>(p2_0) * cross(vh_0, t1_0) + vec3<f32>(sqrt(max(_S199 - p2_0 * p2_0, 0.0f))) * vh_0;
    return normalize(vec3<f32>(alpha_6 * nh_0.x, alpha_6 * nh_0.y, max(nh_0.z, 9.99999997475242708e-07f)));
}

fn stretched_normal_0( v_9 : vec3<f32>,  alpha_7 : vec2<f32>,  u_2 : vec2<f32>) -> vec3<f32>
{
    var h_0 : vec3<f32> = sample_ggx_visible_normal_0(normalize(vec3<f32>(alpha_7 * v_9.xy, v_9.z)), 1.0f, u_2);
    return normalize(vec3<f32>(alpha_7 * h_0.xy, h_0.z));
}

fn stretched_roughness_0( direction_2 : vec3<f32>,  alpha_8 : vec2<f32>) -> f32
{
    var _S200 : vec2<f32> = direction_2.xy;
    var squares_0 : vec2<f32> = _S200 * _S200;
    var aside_2 : f32 = squares_0.x + squares_0.y;
    var wide_0 : f32;
    if((aside_2 > 9.999999960041972e-13f))
    {
        wide_0 = dot(alpha_8 * alpha_8, squares_0) / aside_2;
    }
    else
    {
        wide_0 = alpha_8.x * alpha_8.y;
    }
    return sqrt(sqrt(wide_0));
}

fn smith_k_sampled_0( roughness_15 : f32) -> f32
{
    var _S201 : f32 = max(roughness_15, 0.045000001788139343f);
    return _S201 * _S201 / 2.0f;
}

fn smith_k_analytic_0( roughness_16 : f32) -> f32
{
    var r_6 : f32 = max(roughness_16, 0.045000001788139343f) + 1.0f;
    return r_6 * r_6 / 8.0f;
}

fn stretched_masking_0( direction_3 : vec3<f32>,  alpha_9 : vec2<f32>,  sampled_3 : bool) -> f32
{
    var roughness_17 : f32 = stretched_roughness_0(direction_3, alpha_9);
    var k_0 : f32;
    if(sampled_3)
    {
        k_0 = smith_k_sampled_0(roughness_17);
    }
    else
    {
        k_0 = smith_k_analytic_0(roughness_17);
    }
    var _S202 : f32 = max(direction_3.z, 9.9999997473787516e-05f);
    return _S202 / (_S202 * (1.0f - k_0) + k_0);
}

fn stretched_energy_0( v_10 : vec3<f32>,  alpha_10 : vec2<f32>) -> vec2<f32>
{
    var view_2 : vec3<f32> = vec3<f32>(v_10.xy, max(v_10.z, 9.9999997473787516e-05f));
    var _S203 : vec2<f32> = vec2<f32>(0.0f);
    var i_7 : u32 = u32(0);
    var kept_1 : vec2<f32> = _S203;
    loop
    {
        if((i_7 < u32(32)))
        {
        }
        else
        {
            break;
        }
        var _S204 : f32 = f32(i_7);
        var h_1 : vec3<f32> = stretched_normal_0(view_2, alpha_10, vec2<f32>((_S204 + 0.5f) / 32.0f, fract(_S204 * 0.6180340051651001f + 0.90625f)));
        var v_dot_h_0 : f32 = dot(view_2, h_1);
        var l_1 : vec3<f32> = vec3<f32>((2.0f * v_dot_h_0)) * h_1 - view_2;
        if(((l_1.z) <= 0.0f))
        {
            i_7 = i_7 + u32(1);
            continue;
        }
        var grazing_0 : f32 = pow(clamp(1.0f - v_dot_h_0, 0.0f, 1.0f), 5.0f);
        kept_1 = kept_1 + vec2<f32>(stretched_masking_0(l_1, alpha_10, true)) * vec2<f32>(1.0f - grazing_0, grazing_0);
        i_7 = i_7 + u32(1);
    }
    var aside_3 : vec2<f32> = alpha_10 * view_2.xy;
    var _S205 : f32 = view_2.z;
    return kept_1 * vec2<f32>((stretched_masking_0(view_2, alpha_10, true) / (2.0f * _S205 / (_S205 + sqrt(dot(aside_3, aside_3) + _S205 * _S205)) * 32.0f)));
}

fn layers_toward_0( layers_13 : ptr<function, SurfaceLayers_0>,  n_18 : vec3<f32>,  v_11 : vec3<f32>,  roughness_18 : f32) -> vec2<f32>
{
    coat_toward_0(&((*layers_13)), n_18, v_11);
    if(has_sheen_0((*layers_13)))
    {
        (*layers_13).sheen_seen_0 = sheen_energy_0(dot(n_18, v_11), (*layers_13).sheen_roughness_0);
    }
    if((((*layers_13).anisotropy_1) > 0.0f))
    {
        var stretch_3 : vec3<f32> = (*layers_13).stretch_0 - n_18 * vec3<f32>(dot(n_18, (*layers_13).stretch_0));
        if(((dot(stretch_3, stretch_3)) < 9.9999997473787516e-05f))
        {
            (*layers_13).anisotropy_1 = 0.0f;
        }
        else
        {
            var _S206 : vec3<f32> = normalize(stretch_3);
            (*layers_13).stretch_0 = _S206;
            var _S207 : vec2<f32> = stretched_alpha_0(roughness_18, (*layers_13).anisotropy_1);
            (*layers_13).stretch_alpha_0 = _S207;
            return stretched_energy_0(stretched_frame_0(n_18, _S206, v_11), _S207);
        }
    }
    return ggx_energy_0(dot(n_18, v_11), roughness_18);
}

fn stretched_distribution_0( h_2 : vec3<f32>,  alpha_11 : vec2<f32>) -> f32
{
    var slope_1 : vec2<f32> = h_2.xy / alpha_11;
    var _S208 : f32 = h_2.z;
    var d_3 : f32 = dot(slope_1, slope_1) + _S208 * _S208;
    return 1.0f / (3.1415927410125732f * alpha_11.x * alpha_11.y * d_3 * d_3);
}

fn fresnel_schlick_0( cos_theta_0 : f32,  reflectance_5 : vec4<f32>) -> vec3<f32>
{
    var _S209 : vec3<f32> = reflectance_5.xyz;
    return _S209 + (vec3<f32>(reflectance_5.w) - _S209) * vec3<f32>(pow(clamp(1.0f - cos_theta_0, 0.0f, 1.0f), 5.0f));
}

fn lambert_diffuse_0( albedo_6 : vec3<f32>) -> vec3<f32>
{
    return albedo_6 / vec3<f32>(3.1415927410125732f);
}

fn stretched_brdf_0( v_12 : vec3<f32>,  l_2 : vec3<f32>,  albedo_7 : vec3<f32>,  metallic_5 : f32,  alpha_12 : vec2<f32>,  reflectance_6 : vec4<f32>,  radiance_1 : vec3<f32>,  energy_7 : vec2<f32>,  sampled_4 : bool) -> vec3<f32>
{
    var _S210 : f32 = l_2.z;
    if((_S210 <= 0.0f))
    {
        return vec3<f32>(0.0f);
    }
    var h_3 : vec3<f32> = normalize(v_12 + l_2);
    return (saturate(vec3<f32>(1.0f) - specular_albedo_0(energy_7, reflectance_6)) * vec3<f32>((1.0f - metallic_5)) * lambert_diffuse_0(albedo_7) + multiscatter_gain_0(energy_7, reflectance_6) * fresnel_schlick_0(max(dot(h_3, v_12), 0.0f), reflectance_6) * vec3<f32>((stretched_distribution_0(h_3, alpha_12) * (stretched_masking_0(v_12, alpha_12, sampled_4) * stretched_masking_0(l_2, alpha_12, sampled_4)) / max(4.0f * max(v_12.z, 9.9999997473787516e-05f) * _S210, 9.99999997475242708e-07f)))) * radiance_1 * vec3<f32>(_S210);
}

fn distribution_ggx_0( n_dot_h_0 : f32,  roughness_19 : f32) -> f32
{
    var _S211 : f32 = max(roughness_19, 0.045000001788139343f);
    var a_1 : f32 = _S211 * _S211;
    var a2_0 : f32 = a_1 * a_1;
    var denom_2 : f32 = n_dot_h_0 * n_dot_h_0 * (a2_0 - 1.0f) + 1.0f;
    return a2_0 / (3.1415927410125732f * max(denom_2 * denom_2, 9.99999968265522539e-21f));
}

fn geometry_smith_k_0( n_dot_v_4 : f32,  n_dot_l_0 : f32,  k_1 : f32) -> f32
{
    var _S212 : f32 = 1.0f - k_1;
    return n_dot_v_4 / max(n_dot_v_4 * _S212 + k_1, 9.99999997475242708e-07f) * (n_dot_l_0 / max(n_dot_l_0 * _S212 + k_1, 9.99999997475242708e-07f));
}

fn ggx_single_scatter_0( n_dot_v_5 : f32,  n_dot_l_1 : f32,  n_dot_h_1 : f32,  h_dot_v_0 : f32,  roughness_20 : f32,  reflectance_7 : vec4<f32>,  k_2 : f32) -> vec3<f32>
{
    return vec3<f32>((distribution_ggx_0(n_dot_h_1, roughness_20) * geometry_smith_k_0(n_dot_v_5, n_dot_l_1, k_2))) * fresnel_schlick_0(h_dot_v_0, reflectance_7) / vec3<f32>(max(4.0f * n_dot_v_5 * n_dot_l_1, 9.99999997475242708e-07f));
}

fn brdf_smith_k_0( n_19 : vec3<f32>,  v_13 : vec3<f32>,  l_3 : vec3<f32>,  albedo_8 : vec3<f32>,  metallic_6 : f32,  roughness_21 : f32,  reflectance_8 : vec4<f32>,  radiance_2 : vec3<f32>,  k_3 : f32,  energy_8 : vec2<f32>) -> vec3<f32>
{
    var h_4 : vec3<f32> = normalize(l_3 + v_13);
    var _S213 : f32 = max(dot(n_19, l_3), 0.0f);
    return (saturate(vec3<f32>(1.0f) - specular_albedo_0(energy_8, reflectance_8)) * vec3<f32>((1.0f - metallic_6)) * lambert_diffuse_0(albedo_8) + multiscatter_gain_0(energy_8, reflectance_8) * ggx_single_scatter_0(max(dot(n_19, v_13), 9.9999997473787516e-05f), _S213, max(dot(n_19, h_4), 0.0f), max(dot(h_4, v_13), 0.0f), max(roughness_21, 0.045000001788139343f), reflectance_8, k_3)) * radiance_2 * vec3<f32>(_S213);
}

fn base_brdf_0( n_20 : vec3<f32>,  v_14 : vec3<f32>,  l_4 : vec3<f32>,  albedo_9 : vec3<f32>,  metallic_7 : f32,  roughness_22 : f32,  reflectance_9 : vec4<f32>,  radiance_3 : vec3<f32>,  energy_9 : vec2<f32>,  layers_14 : SurfaceLayers_0,  sampled_5 : bool) -> vec3<f32>
{
    if(((layers_14.anisotropy_1) > 0.0f))
    {
        return stretched_brdf_0(stretched_frame_0(n_20, layers_14.stretch_0, v_14), stretched_frame_0(n_20, layers_14.stretch_0, l_4), albedo_9, metallic_7, layers_14.stretch_alpha_0, reflectance_9, radiance_3, energy_9, sampled_5);
    }
    var k_4 : f32;
    if(sampled_5)
    {
        k_4 = smith_k_sampled_0(roughness_22);
    }
    else
    {
        k_4 = smith_k_analytic_0(roughness_22);
    }
    return brdf_smith_k_0(n_20, v_14, l_4, albedo_9, metallic_7, roughness_22, reflectance_9, radiance_3, k_4, energy_9);
}

fn sheen_hiding_0( cosine_1 : f32,  roughness_23 : f32) -> f32
{
    var smoothness_0 : f32 = 1.0f - roughness_23 * roughness_23;
    var t_7 : f32 = smoothness_0 * smoothness_0;
    var a_2 : f32 = mix(21.547300338745117f, 25.324499130249023f, t_7);
    var b_0 : f32 = mix(3.8298699855804443f, 3.324350118637085f, t_7);
    var c_1 : f32 = mix(0.19822999835014343f, 0.16800999641418457f, t_7);
    var d_4 : f32 = mix(-1.9775999784469604f, -1.2739299535751343f, t_7);
    var e_2 : f32 = mix(-4.3205399513244629f, -4.8596701622009277f, t_7);
    var x_2 : f32 = clamp(cosine_1, 9.9999997473787516e-05f, 1.0f);
    var _S214 : bool = (x_2 < 0.5f);
    var near_0 : f32;
    if(_S214)
    {
        near_0 = x_2;
    }
    else
    {
        near_0 = 1.0f - x_2;
    }
    var curve_0 : f32 = a_2 / (1.0f + b_0 * pow(max(near_0, 1.00000001168609742e-07f), c_1)) + d_4 * near_0 + e_2;
    if(_S214)
    {
        return exp(curve_0);
    }
    return exp(2.0f * (a_2 / (1.0f + b_0 * pow(0.5f, c_1)) + d_4 * 0.5f + e_2) - curve_0);
}

fn sheen_distribution_0( n_dot_h_2 : f32,  roughness_24 : f32) -> f32
{
    var power_0 : f32 = 1.0f / (roughness_24 * roughness_24);
    return (2.0f + power_0) * pow(max(1.0f - n_dot_h_2 * n_dot_h_2, 1.00000001168609742e-07f), 0.5f * power_0) / 6.2831854820251465f;
}

fn sheen_lobe_0( n_21 : vec3<f32>,  v_15 : vec3<f32>,  l_5 : vec3<f32>,  roughness_25 : f32) -> f32
{
    var n_dot_l_2 : f32 = dot(n_21, l_5);
    if((n_dot_l_2 <= 0.0f))
    {
        return 0.0f;
    }
    var _S215 : f32 = max(dot(n_21, v_15), 9.9999997473787516e-05f);
    return sheen_distribution_0(saturate(dot(n_21, normalize(v_15 + l_5))), roughness_25) / ((1.0f + sheen_hiding_0(_S215, roughness_25) + sheen_hiding_0(n_dot_l_2, roughness_25)) * 4.0f * _S215);
}

fn layered_brdf_0( n_22 : vec3<f32>,  v_16 : vec3<f32>,  l_6 : vec3<f32>,  albedo_10 : vec3<f32>,  metallic_8 : f32,  roughness_26 : f32,  reflectance_10 : vec4<f32>,  radiance_4 : vec3<f32>,  energy_10 : vec2<f32>,  layers_15 : SurfaceLayers_0,  sampled_6 : bool) -> vec3<f32>
{
    var below_2 : vec3<f32> = base_brdf_0(n_22, v_16, l_6, albedo_10, metallic_8, roughness_26, reflectance_10, radiance_4, energy_10, layers_15, sampled_6);
    var below_3 : vec3<f32>;
    if(has_sheen_0(layers_15))
    {
        below_3 = below_2 * vec3<f32>(sheen_transmission_0(layers_15)) + layers_15.sheen_1 * radiance_4 * vec3<f32>((sheen_lobe_0(n_22, v_16, l_6, layers_15.sheen_roughness_0) / max(layers_15.sheen_seen_0, 1.0f)));
    }
    else
    {
        below_3 = below_2;
    }
    if(((layers_15.coat_0) <= 0.0f))
    {
        return below_3;
    }
    var coat_k_0 : f32;
    if(sampled_6)
    {
        coat_k_0 = smith_k_sampled_0(layers_15.coat_roughness_0);
    }
    else
    {
        coat_k_0 = smith_k_analytic_0(layers_15.coat_roughness_0);
    }
    return below_3 * vec3<f32>(coat_transmission_0(layers_15)) + brdf_smith_k_0(layers_15.coat_normal_0, v_16, l_6, vec3<f32>(0.0f), 0.0f, layers_15.coat_roughness_0, vec4<f32>(0.039999999105930328f, 0.039999999105930328f, 0.039999999105930328f, 1.0f), radiance_4, coat_k_0, layers_15.coat_energy_0) * vec3<f32>(layers_15.coat_0);
}

fn layered_direct_0( n_23 : vec3<f32>,  v_17 : vec3<f32>,  l_7 : vec3<f32>,  albedo_11 : vec3<f32>,  metallic_9 : f32,  roughness_27 : f32,  reflectance_11 : vec4<f32>,  radiance_5 : vec3<f32>,  energy_11 : vec2<f32>,  layers_16 : SurfaceLayers_0) -> vec3<f32>
{
    return layered_brdf_0(n_23, v_17, l_7, albedo_11, metallic_9, roughness_27, reflectance_11, radiance_5, energy_11, layers_16, false);
}

fn share_is_traced_0( share_3 : u32,  blended_0 : bool) -> bool
{
    var _S216 : bool;
    if(!blended_0)
    {
        var _S217 : f32;
        if(share_3 == u32(0))
        {
            _S217 = frame_0.traced_shares_0.x;
        }
        else
        {
            _S217 = frame_0.traced_shares_0.y;
        }
        _S216 = (_S217 > 0.5f);
    }
    else
    {
        _S216 = false;
    }
    return _S216;
}

struct DenoiseLight_0
{
     light_1 : vec3<f32>,
     variance_0 : f32,
     samples_0 : f32,
};

fn occlusion_unpack_share_0( word_0 : u32,  samples_1 : f32) -> DenoiseLight_0
{
    var held_1 : vec2<f32> = unpack2x16float(word_0);
    var o_3 : DenoiseLight_0;
    o_3.light_1 = vec3<f32>(held_1.x);
    var _S218 : f32 = held_1.y;
    o_3.variance_0 = _S218 * _S218;
    o_3.samples_0 = samples_1;
    return o_3;
}

fn traced_share_0( fragCoord_1 : vec4<f32>,  share_4 : u32) -> f32
{
    var words_0 : vec2<u32> = tracedShares_0[u32(fragCoord_1.y) * u32(frame_0.traced_shares_0.z) + u32(fragCoord_1.x)];
    var _S219 : u32;
    if(share_4 == u32(0))
    {
        _S219 = words_0.x;
    }
    else
    {
        _S219 = words_0.y;
    }
    return occlusion_unpack_share_0(_S219, 0.0f).light_1.x;
}

fn shadow_visibility_0( worldPos_5 : vec3<f32>,  n_24 : vec3<f32>,  nDotL_3 : f32) -> f32
{
    return cascaded_visibility_0(worldPos_5, dot(worldPos_5 - frame_0.camera_position_0.xyz, frame_0.shadow_view_dir_0.xyz), frame_0.cascade_splits_0.xy, clamp(i32(frame_0.shadow_params_0.x), i32(0), i32(3)), n_24, nDotL_3, clamp(i32(frame_0.shadow_params_0.y), i32(0), i32(5)), frame_0.shadow_bias_scale_0.w);
}

fn gtao_nearness_0( depth_4 : f32,  infinity_2 : f32) -> f32
{
    return max(depth_4 - infinity_2, 1.00000001168609742e-07f);
}

fn frame_contact_0( fragCoord_2 : vec4<f32>,  blended_1 : bool) -> f32
{
    var _S220 : bool;
    if(blended_1)
    {
        _S220 = true;
    }
    else
    {
        _S220 = ((frame_0.ambient_occlusion_0.z) <= 0.0f);
    }
    if(_S220)
    {
        return 1.0f;
    }
    var w_0 : u32;
    var h_5 : u32;
    {var dim = textureDimensions((ambientOcclusionTex_0));((w_0)) = dim.x;((h_5)) = dim.y;};
    return gtao_upsample_1(vec2<i32>(fragCoord_2.xy), vec2<i32>(i32(w_0), i32(h_5)), gtao_nearness_0(fragCoord_2.z, frame_0.ambient_occlusion_0.y));
}

struct Clouds_0
{
     num_march_steps_0 : i32,
     num_march_steps_to_light_0 : i32,
     radius_4 : vec3<f32>,
     offset_5 : vec3<f32>,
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
    cloud_0.radius_4 = (*scene_0).cloudMeshScale_0.xyz * vec3<f32>(10.0f);
    cloud_0.offset_5 = (*scene_0).cloudMeshOffset_0.xyz;
    cloud_0.wind_offset_0 = (*scene_0).cloudLightMarch_0.yzw;
    return cloud_0;
}

fn box_intersect_0( ro_0 : vec3<f32>,  rd_0 : vec3<f32>,  cloud_1 : Clouds_0,  oT_0 : ptr<function, vec2<f32>>) -> bool
{
    (*oT_0) = vec2<f32>(0.0f, 0.0f);
    var m_3 : vec3<f32> = vec3<f32>(1.0f) / select(rd_0, vec3<f32>(1.00000000317107685e-30f), rd_0 == vec3<f32>(0.0f));
    var k_5 : vec3<f32> = abs(m_3) * cloud_1.radius_4;
    var _S221 : vec3<f32> = - (m_3 * (ro_0 - cloud_1.offset_5));
    var t1_1 : vec3<f32> = _S221 - k_5;
    var t2_0 : vec3<f32> = _S221 + k_5;
    var _S222 : f32 = max(max(t1_1.x, t1_1.y), t1_1.z);
    var _S223 : f32 = min(min(t2_0.x, t2_0.y), t2_0.z);
    var _S224 : bool;
    if((_S222 > _S223))
    {
        _S224 = true;
    }
    else
    {
        _S224 = (_S223 < 0.0f);
    }
    if(_S224)
    {
        return false;
    }
    (*oT_0) = vec2<f32>(_S222, _S223);
    return true;
}

struct CloudShadowSpace_0
{
     u_3 : vec3<f32>,
     v_18 : vec3<f32>,
     centre_0 : vec2<f32>,
     half_extent_0 : vec2<f32>,
};

fn cloud_shadow_space_0( cloud_2 : Clouds_0,  toLight_0 : vec3<f32>) -> CloudShadowSpace_0
{
    var reference_8 : vec3<f32>;
    if(((abs(toLight_0.y)) > 0.99900001287460327f))
    {
        reference_8 = vec3<f32>(1.0f, 0.0f, 0.0f);
    }
    else
    {
        reference_8 = vec3<f32>(0.0f, 1.0f, 0.0f);
    }
    var space_0 : CloudShadowSpace_0;
    var _S225 : vec3<f32> = normalize(cross(reference_8, toLight_0));
    space_0.u_3 = _S225;
    var _S226 : vec3<f32> = cross(toLight_0, _S225);
    space_0.v_18 = _S226;
    space_0.centre_0 = vec2<f32>(dot(_S225, cloud_2.offset_5), dot(_S226, cloud_2.offset_5));
    space_0.half_extent_0 = vec2<f32>(dot(abs(_S225), cloud_2.radius_4), dot(abs(_S226), cloud_2.radius_4));
    return space_0;
}

fn cloud_shadow_texel_position_0( space_1 : CloudShadowSpace_0,  position_14 : vec3<f32>) -> vec2<f32>
{
    var _S227 : vec2<f32> = vec2<f32>(0.5f);
    return ((vec2<f32>(dot(space_1.u_3, position_14), dot(space_1.v_18, position_14)) - space_1.centre_0) / space_1.half_extent_0 * _S227 + _S227) * vec2<f32>(512.0f) - _S227;
}

fn FrameCloudShadowTexels_optical_depth_0( texel_13 : vec2<i32>) -> f32
{
    var _S228 : vec3<i32> = vec3<i32>(texel_13, i32(0));
    return (textureLoad((cloudShadowMap_0), ((_S228)).xy, ((_S228)).z).x);
}

fn cloud_shadow_bilinear_0( position_15 : vec2<f32>) -> f32
{
    var base_0 : vec2<f32> = floor(position_15);
    var f_2 : vec2<f32> = position_15 - base_0;
    var _S229 : vec2<i32> = vec2<i32>(base_0);
    var _S230 : vec2<i32> = vec2<i32>(i32(0));
    var _S231 : vec2<i32> = vec2<i32>(i32(511));
    var lo_0 : vec2<i32> = clamp(_S229, _S230, _S231);
    var hi_0 : vec2<i32> = clamp(_S229 + vec2<i32>(i32(1)), _S230, _S231);
    var _S232 : f32 = f_2.x;
    return mix(mix(FrameCloudShadowTexels_optical_depth_0(lo_0), FrameCloudShadowTexels_optical_depth_0(vec2<i32>(hi_0.x, lo_0.y)), _S232), mix(FrameCloudShadowTexels_optical_depth_0(vec2<i32>(lo_0.x, hi_0.y)), FrameCloudShadowTexels_optical_depth_0(hi_0), _S232), f_2.y);
}

fn is_finite_0( x_3 : f32) -> bool
{
    return (((bitcast<u32>((x_3))) & (u32(2139095040)))) != u32(2139095040);
}

fn cloud_sunward_depth_0( cloud_3 : Clouds_0,  toLight_1 : vec3<f32>,  position_16 : vec3<f32>) -> f32
{
    var _S233 : f32 = cloud_shadow_bilinear_0(cloud_shadow_texel_position_0(cloud_shadow_space_0(cloud_3, toLight_1), position_16));
    var _S234 : bool;
    if(is_finite_0(_S233))
    {
        _S234 = (_S233 > 0.0f);
    }
    else
    {
        _S234 = false;
    }
    var _S235 : f32;
    if(_S234)
    {
        _S235 = _S233;
    }
    else
    {
        _S235 = 0.0f;
    }
    return _S235;
}

fn cloud_sun_transmittance_0( cloud_4 : Clouds_0,  toLight_2 : vec3<f32>,  position_17 : vec3<f32>) -> f32
{
    var oT_1 : vec2<f32>;
    var _S236 : bool = box_intersect_0(position_17, toLight_2, cloud_4, &(oT_1));
    if(!_S236)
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
    return exp(- cloud_sunward_depth_0(cloud_4, toLight_2, position_17) * ahead_0);
}

fn frame_cloud_transmittance_0( worldPos_6 : vec3<f32>,  toLight_3 : vec3<f32>) -> f32
{
    if(((frame_0.cloud_shadow_gate_0.x) < 0.5f))
    {
        return 1.0f;
    }
    var _S237 : CloudParams_std140_0 = frame_0.cloud_params_0;
    var _S238 : Clouds_0 = cloud_unpack_0(&(_S237));
    return cloud_sun_transmittance_0(_S238, toLight_3, worldPos_6);
}

struct PunctualLight_0
{
     position_18 : vec3<f32>,
     kind_0 : f32,
     radiance_6 : vec3<f32>,
     range_3 : f32,
     direction_4 : vec3<f32>,
     cos_inner_0 : f32,
     cos_outer_0 : f32,
};

fn unpack_punctual_light_0( a_3 : vec4<f32>,  b_1 : vec4<f32>,  c_2 : vec4<f32>,  d_5 : vec4<f32>) -> PunctualLight_0
{
    var light_2 : PunctualLight_0;
    light_2.position_18 = a_3.xyz;
    light_2.kind_0 = a_3.w;
    light_2.radiance_6 = b_1.xyz;
    light_2.range_3 = b_1.w;
    light_2.direction_4 = c_2.xyz;
    light_2.cos_inner_0 = c_2.w;
    light_2.cos_outer_0 = d_5.x;
    return light_2;
}

struct PunctualIncidence_0
{
     l_8 : vec3<f32>,
     distance_4 : f32,
     attenuation_0 : f32,
};

fn punctual_incidence_0( light_3 : PunctualLight_0,  position_19 : vec3<f32>) -> PunctualIncidence_0
{
    var o_4 : PunctualIncidence_0;
    o_4.attenuation_0 = 1.0f;
    if(((light_3.kind_0) > 2.5f))
    {
        o_4.l_8 = normalize(- light_3.direction_4);
        o_4.distance_4 = 3.00000000549775576e+38f;
        return o_4;
    }
    var toLight_4 : vec3<f32> = light_3.position_18 - position_19;
    var _S239 : f32 = max(length(toLight_4), 9.9999997473787516e-05f);
    o_4.distance_4 = _S239;
    o_4.l_8 = toLight_4 / vec3<f32>(_S239);
    o_4.attenuation_0 = 1.0f / (_S239 * _S239);
    if(((light_3.range_3) > 0.0f))
    {
        var k_6 : f32 = clamp(1.0f - pow(o_4.distance_4 / light_3.range_3, 4.0f), 0.0f, 1.0f);
        o_4.attenuation_0 = o_4.attenuation_0 * (k_6 * k_6);
    }
    if(((light_3.kind_0) > 1.5f))
    {
        o_4.attenuation_0 = o_4.attenuation_0 * smoothstep(light_3.cos_outer_0, light_3.cos_inner_0, dot(normalize(light_3.direction_4), - o_4.l_8));
    }
    return o_4;
}

fn unpack_punctual_shadow_0( d_6 : vec4<f32>) -> PunctualShadow_0
{
    var shadow_1 : PunctualShadow_0;
    shadow_1.slot_1 = i32(d_6.y + 0.5f) - i32(1);
    shadow_1.nearPlane_0 = d_6.z;
    shadow_1.farPlane_0 = d_6.w;
    return shadow_1;
}

fn layers_face_0( layers_17 : SurfaceLayers_0,  n_25 : vec3<f32>,  l_9 : vec3<f32>) -> bool
{
    var _S240 : bool;
    if(((dot(n_25, l_9)) > 0.0f))
    {
        _S240 = true;
    }
    else
    {
        if(((layers_17.coat_0) > 0.0f))
        {
            _S240 = ((dot(layers_17.coat_normal_0, l_9)) > 0.0f);
        }
        else
        {
            _S240 = false;
        }
    }
    return _S240;
}

fn FaceTaps_x24init_0( slot_3 : i32) -> FaceTaps_0
{
    var _S241 : FaceTaps_0;
    _S241.slot_0 = slot_3;
    return _S241;
}

fn punctual_lighting_0( worldPos_7 : vec3<f32>,  n_26 : vec3<f32>,  v_19 : vec3<f32>,  albedo_12 : vec3<f32>,  metallic_10 : f32,  roughness_28 : f32,  reflectance_12 : vec4<f32>,  energy_12 : vec2<f32>,  layers_18 : SurfaceLayers_0,  fragCoord_3 : vec4<f32>) -> vec3<f32>
{
    var _S242 : vec3<f32> = vec3<f32>(0.0f);
    var _S243 : u32 = u32(frame_0.shadow_params_0.w);
    var _S244 : TileLights_0 = tile_lights_0(fragCoord_3.xy, u32(frame_0.cascade_splits_0.z), u32(frame_0.cascade_splits_0.w), u32(frame_0.camera_position_0.w));
    var j_2 : u32 = u32(0);
    var total_9 : vec3<f32> = _S242;
    loop
    {
        if((j_2 < (_S244.count_1)))
        {
        }
        else
        {
            break;
        }
        var _S245 : u32 = tile_light_index_0(_S244, j_2) * u32(4);
        var _S246 : u32 = _S245 + u32(3);
        var light_4 : PunctualLight_0 = unpack_punctual_light_0(punctualLights_0[_S245], punctualLights_0[_S245 + u32(1)], punctualLights_0[_S245 + u32(2)], punctualLights_0[_S246]);
        var incidence_0 : PunctualIncidence_0 = punctual_incidence_0(light_4, worldPos_7);
        if(((incidence_0.attenuation_0) <= 0.0f))
        {
            j_2 = j_2 + u32(1);
            continue;
        }
        var shadow_2 : PunctualShadow_0 = unpack_punctual_shadow_0(punctualLights_0[_S246]);
        var _S247 : bool;
        if(((shadow_2.slot_1) >= i32(0)))
        {
            _S247 = (u32(shadow_2.slot_1) < _S243);
        }
        else
        {
            _S247 = false;
        }
        var _S248 : bool;
        if(_S247)
        {
            _S248 = layers_face_0(layers_18, n_26, incidence_0.l_8);
        }
        else
        {
            _S248 = false;
        }
        var visibility_0 : f32;
        if(_S248)
        {
            var width_3 : u32;
            var height_6 : u32;
            var faces_0 : u32;
            {var dim = textureDimensions((punctualShadowMap_0));((width_3)) = dim.x;((height_6)) = dim.y;((faces_0)) = textureNumLayers((punctualShadowMap_0));};
            visibility_0 = punctual_shadow_visibility_0(FaceTaps_x24init_0(shadow_2.slot_1), shadow_2, light_4.position_18, worldPos_7, n_26, incidence_0.l_8, f32(width_3));
        }
        else
        {
            visibility_0 = 1.0f;
        }
        total_9 = total_9 + layered_direct_0(n_26, v_19, incidence_0.l_8, albedo_12, metallic_10, roughness_28, reflectance_12, light_4.radiance_6 * vec3<f32>(incidence_0.attenuation_0) * vec3<f32>(visibility_0), energy_12, layers_18);
        j_2 = j_2 + u32(1);
    }
    return total_9;
}

fn bent_normal_0( n_27 : vec3<f32>,  way_3 : vec3<f32>) -> vec3<f32>
{
    var left_2 : vec3<f32> = n_27 * vec3<f32>(0.66666668653488159f) - way_3;
    return normalize(left_2 + n_27 * vec3<f32>(max(0.05000000074505806f - dot(left_2, n_27), 0.0f)));
}

fn frame_bent_normal_0( fragCoord_4 : vec4<f32>,  n_28 : vec3<f32>,  blended_2 : bool) -> vec3<f32>
{
    var _S249 : bool;
    if(((frame_0.view_right_0.w) <= 0.5f))
    {
        _S249 = true;
    }
    else
    {
        _S249 = blended_2;
    }
    if(_S249)
    {
        return n_28;
    }
    var w_1 : u32;
    var h_6 : u32;
    {var dim = textureDimensions((hiddenWayTex_0));((w_1)) = dim.x;((h_6)) = dim.y;};
    var _S250 : vec3<f32> = gtao_upsample_values_2(vec2<i32>(fragCoord_4.xy), vec2<i32>(i32(w_1), i32(h_6)), gtao_nearness_0(fragCoord_4.z, frame_0.ambient_occlusion_0.y), vec3<f32>(0.0f));
    return bent_normal_0(n_28, (frame_0.view_right_0.xyz * vec3<f32>(_S250.x) + frame_0.view_up_0.xyz * vec3<f32>(_S250.y) + frame_0.view_back_0.xyz * vec3<f32>(_S250.z)) * vec3<f32>(saturate(frame_0.ambient_occlusion_0.x)));
}

fn screen_space_occlusion_0( occlusion_1 : f32,  strength_3 : f32,  blended_3 : bool) -> f32
{
    var _S251 : f32;
    if(blended_3)
    {
        _S251 = 1.0f;
    }
    else
    {
        _S251 = mix(1.0f, saturate(occlusion_1), saturate(strength_3));
    }
    return _S251;
}

fn frame_occlusion_0( fragCoord_5 : vec4<f32>,  blended_4 : bool) -> f32
{
    var _S252 : bool;
    if(blended_4)
    {
        _S252 = true;
    }
    else
    {
        _S252 = ((frame_0.ambient_occlusion_0.x) <= 0.0f);
    }
    if(_S252)
    {
        return 1.0f;
    }
    if(share_is_traced_0(u32(1), blended_4))
    {
        return screen_space_occlusion_0(traced_share_0(fragCoord_5, u32(1)), frame_0.ambient_occlusion_0.x, blended_4);
    }
    var w_2 : u32;
    var h_7 : u32;
    {var dim = textureDimensions((ambientOcclusionTex_0));((w_2)) = dim.x;((h_7)) = dim.y;};
    return screen_space_occlusion_0(gtao_upsample_0(vec2<i32>(fragCoord_5.xy), vec2<i32>(i32(w_2), i32(h_7)), gtao_nearness_0(fragCoord_5.z, frame_0.ambient_occlusion_0.y)), frame_0.ambient_occlusion_0.x, blended_4);
}

fn cloud_corner_share_0( corner_5 : vec2<f32>,  height_7 : f32) -> f32
{
    var reach_9 : vec2<f32> = sqrt(corner_5 * corner_5 + vec2<f32>((height_7 * height_7)));
    var slope_2 : vec2<f32> = corner_5 / reach_9;
    return (slope_2.x * atan(corner_5.y / reach_9.x) + slope_2.y * atan(corner_5.x / reach_9.y)) / 6.2831854820251465f;
}

fn cloud_sky_transmittance_0( cloud_5 : Clouds_0,  toLight_5 : vec3<f32>,  position_20 : vec3<f32>,  dir_5 : vec3<f32>) -> f32
{
    var oT_2 : vec2<f32>;
    var _S253 : bool = box_intersect_0(position_20, dir_5, cloud_5, &(oT_2));
    if(!_S253)
    {
        return 1.0f;
    }
    var _S254 : f32 = max(oT_2.x, 0.0f);
    var ahead_1 : f32 = oT_2.y - _S254;
    var middle_0 : vec3<f32> = position_20 + dir_5 * vec3<f32>((_S254 + 0.5f * ahead_1));
    var sunward_0 : vec2<f32>;
    var _S255 : bool = box_intersect_0(middle_0, toLight_5, cloud_5, &(sunward_0));
    if(!_S255)
    {
        return 1.0f;
    }
    return 1.0f / (1.0f + 0.375f * (cloud_sunward_depth_0(cloud_5, toLight_5, middle_0) * ahead_1 / max(sunward_0.y - sunward_0.x, 9.99999997475242708e-07f)));
}

fn cloud_ambient_transmittance_0( cloud_6 : Clouds_0,  toLight_6 : vec3<f32>,  position_21 : vec3<f32>,  n_29 : vec3<f32>) -> f32
{
    var centre_1 : vec3<f32> = cloud_6.offset_5 - position_21;
    var _S256 : bool = (all((((abs(centre_1)) < (cloud_6.radius_4)))));
    var _S257 : f32 = 0.0099999997764825821f * min(min(cloud_6.radius_4.x, cloud_6.radius_4.y), cloud_6.radius_4.z);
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
        var axis_6 : i32 = face_2 / i32(2);
        var across_6 : i32 = (axis_6 + i32(1)) % i32(3);
        var along_1 : i32 = (axis_6 + i32(2)) % i32(3);
        var side_0 : f32;
        if((face_2 % i32(2)) == i32(0))
        {
            side_0 = 1.0f;
        }
        else
        {
            side_0 = -1.0f;
        }
        var _S258 : f32 = side_0 * centre_1[axis_6];
        var _S259 : f32;
        if(_S256)
        {
            _S259 = cloud_6.radius_4[axis_6];
        }
        else
        {
            _S259 = - cloud_6.radius_4[axis_6];
        }
        var distance_5 : f32 = _S258 + _S259;
        if((distance_5 <= 0.0f))
        {
            face_2 = face_2 + i32(1);
            continue;
        }
        var _S260 : f32 = max(distance_5, _S257);
        var middle_1 : vec2<f32> = vec2<f32>(centre_1[across_6], centre_1[along_1]);
        var half_0 : vec2<f32> = vec2<f32>(cloud_6.radius_4[across_6], cloud_6.radius_4[along_1]);
        var lo_1 : vec2<f32> = middle_1 - half_0;
        var hi_1 : vec2<f32> = middle_1 + half_0;
        var share_5 : f32 = cloud_corner_share_0(hi_1, _S260) - cloud_corner_share_0(vec2<f32>(lo_1.x, hi_1.y), _S260) - cloud_corner_share_0(vec2<f32>(hi_1.x, lo_1.y), _S260) + cloud_corner_share_0(lo_1, _S260);
        var _S261 : vec2<f32> = vec2<f32>(_S260);
        var _S262 : vec2<f32> = atan(lo_1 / _S261);
        var _S263 : vec2<f32> = atan(hi_1 / _S261);
        var i_8 : i32 = i32(0);
        var seen_6 : f32 = 0.0f;
        var faceLost_0 : f32 = 0.0f;
        loop
        {
            if((i_8 < i32(9)))
            {
            }
            else
            {
                break;
            }
            var slope_3 : vec2<f32> = tan(mix(_S262, _S263, (vec2<f32>(f32(i_8 % i32(3)), f32(i_8 / i32(3))) + vec2<f32>(0.5f)) / vec2<f32>(3.0f)));
            var towards_0 : vec3<f32>;
            if(axis_6 == i32(0))
            {
                towards_0 = vec3<f32>(side_0, slope_3.x, slope_3.y);
            }
            else
            {
                if(axis_6 == i32(1))
                {
                    towards_0 = vec3<f32>(slope_3.y, side_0, slope_3.x);
                }
                else
                {
                    towards_0 = vec3<f32>(slope_3.x, slope_3.y, side_0);
                }
            }
            var stretch_4 : vec2<f32> = vec2<f32>(1.0f) + slope_3 * slope_3;
            var reach_10 : f32 = dot(towards_0, towards_0);
            var weight_4 : f32 = stretch_4.x * stretch_4.y / (reach_10 * reach_10);
            var seen_7 : f32 = seen_6 + weight_4;
            var _S264 : f32 = max(dot(n_29, towards_0), 0.0f);
            if((_S264 > 0.0f))
            {
                faceLost_0 = faceLost_0 + weight_4 * _S264 * (1.0f - cloud_sky_transmittance_0(cloud_6, toLight_6, position_21, normalize(towards_0)));
            }
            i_8 = i_8 + i32(1);
            seen_6 = seen_7;
        }
        lost_0 = lost_0 + share_5 * faceLost_0 / seen_6;
        face_2 = face_2 + i32(1);
    }
    return 1.0f - saturate(lost_0);
}

fn frame_cloud_ambient_0( worldPos_8 : vec3<f32>,  n_30 : vec3<f32>) -> f32
{
    if(((frame_0.cloud_shadow_gate_0.x) < 0.5f))
    {
        return 1.0f;
    }
    var _S265 : CloudParams_std140_0 = frame_0.cloud_params_0;
    var _S266 : Clouds_0 = cloud_unpack_0(&(_S265));
    return cloud_ambient_transmittance_0(_S266, normalize(frame_0.light_dir_ambient_0.xyz), worldPos_8, n_30);
}

fn frame_sky_share_0( s_6 : SurfacePoint_0,  fragCoord_6 : vec4<f32>,  blended_5 : bool) -> f32
{
    return frame_0.light_dir_ambient_0.w * s_6.occlusion_0 * frame_occlusion_0(fragCoord_6, blended_5) * frame_cloud_ambient_0(s_6.position_12, s_6.n_14);
}

fn ibl_ambient_0( s_7 : SurfacePoint_0,  v_20 : vec3<f32>,  reflectance_13 : vec4<f32>,  surfaceEnergy_2 : vec2<f32>,  fragCoord_7 : vec4<f32>,  blended_6 : bool) -> vec3<f32>
{
    var _S267 : bool = ((iblParams_0.enabled_maxmip_intensity_0.x) > 0.5f);
    var _S268 : f32 = iblParams_0.enabled_maxmip_intensity_0.w;
    var _S269 : vec3<f32> = iblParams_0.ground_0.xyz;
    var _S270 : SkyVisibilityGrid_std140_0 = iblParams_0.seen_0;
    var _S271 : vec3<f32> = layered_ambient_0(_S267, _S268, _S269, &(_S270), s_7.position_12, s_7.n_14, v_20, s_7.albedo_3, s_7.metallic_3, s_7.roughness_10, reflectance_13, surfaceEnergy_2, s_7.layers_11, frame_bent_normal_0(fragCoord_7, s_7.n_14, blended_6));
    return vec3<f32>(frame_sky_share_0(s_7, fragCoord_7, blended_6)) * _S271;
}

fn surface_lighting_0( sunDirect_0 : vec3<f32>,  sunVisibility_0 : f32,  shadowStrength_0 : f32,  punctual_0 : vec3<f32>,  ambient_0 : vec3<f32>,  emissive_1 : vec3<f32>) -> vec3<f32>
{
    return hdr_safe_0(sunDirect_0 * vec3<f32>(mix(1.0f, sunVisibility_0, shadowStrength_0)) + punctual_0 + ambient_0 + emissive_1);
}

fn shade_surface_0( s_8 : SurfacePoint_0,  fragCoord_8 : vec4<f32>,  blended_7 : bool) -> vec3<f32>
{
    var _S272 : SurfacePoint_0 = s_8;
    var v_21 : vec3<f32> = normalize(frame_0.camera_position_0.xyz - _S272.position_12);
    var l_10 : vec3<f32> = normalize(frame_0.light_dir_ambient_0.xyz);
    var reflectance_14 : vec4<f32> = surface_reflectance_0(_S272.albedo_3, _S272.metallic_3, _S272.dielectric_1);
    var radiance_7 : vec3<f32> = frame_0.light_color_intensity_0.xyz * vec3<f32>(frame_0.light_color_intensity_0.w);
    var _S273 : f32 = max(dot(_S272.n_14, l_10), 0.0f);
    var layers_19 : SurfaceLayers_0 = _S272.layers_11;
    var energy_13 : vec2<f32> = layers_toward_0(&(layers_19), _S272.n_14, v_21, _S272.roughness_10);
    _S272.layers_11 = layers_19;
    var directLight_0 : vec3<f32> = layered_direct_0(_S272.n_14, v_21, l_10, _S272.albedo_3, _S272.metallic_3, _S272.roughness_10, reflectance_14, radiance_7, energy_13, layers_19);
    var shadowed_0 : f32;
    if(share_is_traced_0(u32(0), blended_7))
    {
        shadowed_0 = traced_share_0(fragCoord_8, u32(0));
    }
    else
    {
        shadowed_0 = min(shadow_visibility_0(_S272.position_12, _S272.n_14, _S273), frame_contact_0(fragCoord_8, blended_7));
    }
    return surface_lighting_0(directLight_0, shadowed_0 * frame_cloud_transmittance_0(_S272.position_12, l_10), frame_0.shadow_params_0.z, punctual_lighting_0(_S272.position_12, _S272.n_14, v_21, _S272.albedo_3, _S272.metallic_3, _S272.roughness_10, reflectance_14, energy_13, layers_19, fragCoord_8), ibl_ambient_0(_S272, v_21, reflectance_14, energy_13, fragCoord_8, blended_7), _S272.emissive_0 * vec3<f32>(coat_transmission_0(layers_19)));
}

fn fog_unpack_0() -> Fog_0
{
    var fog_9 : Fog_0;
    fog_9.density_0 = frame_0.fog_0.air_0.x;
    fog_9.eye_height_0 = frame_0.fog_0.air_0.y;
    fog_9.inverse_height_0 = frame_0.fog_0.air_0.z;
    fog_9.reach_0 = frame_0.fog_0.air_0.w;
    fog_9.sky_1 = frame_0.fog_0.sky_0.xyz;
    fog_9.anisotropy_0 = frame_0.fog_0.sky_0.w;
    fog_9.eye_1 = frame_0.fog_0.eye_0.xyz;
    fog_9.shade_0 = frame_0.fog_0.eye_0.w;
    fog_9.axis_1 = frame_0.fog_0.axis_0.xyz;
    fog_9.corner_1 = frame_0.fog_0.corner_0.xyz;
    fog_9.across_2 = frame_0.fog_0.across_0;
    fog_9.down_1 = frame_0.fog_0.down_0;
    fog_9.to_sun_1 = frame_0.fog_0.to_sun_0.xyz;
    fog_9.sun_1 = frame_0.fog_0.sun_0.xyz;
    fog_9.far_takes_1 = frame_0.fog_0.far_takes_0.xyz;
    fog_9.far_molecules_1 = frame_0.fog_0.far_molecules_0.xyz;
    fog_9.far_haze_1 = frame_0.fog_0.far_haze_0.xyz;
    fog_9.far_glow_1 = frame_0.fog_0.far_glow_0.xyz;
    return fog_9;
}

fn through_fog_0( color_5 : vec3<f32>,  worldPos_9 : vec3<f32>) -> vec3<f32>
{
    return seen_at_0(fog_unpack_0(), color_5, worldPos_9);
}

struct pixelOutput_3
{
    @location(0) output_5 : vec4<f32>,
};

struct pixelInput_2
{
    @location(0) worldNormal_1 : vec3<f32>,
    @location(1) uv_23 : vec2<f32>,
    @location(2) lightSpacePos_2 : vec4<f32>,
    @location(3) worldTangent_1 : vec4<f32>,
    @location(4) worldPosition_1 : vec3<f32>,
    @location(6) vertexColor_1 : vec4<f32>,
    @location(7) uv1_9 : vec2<f32>,
};

@fragment
fn fs_main( _S274 : pixelInput_2, @builtin(front_facing) isFrontFace_1 : bool, @builtin(position) svPosition_1 : vec4<f32>) -> pixelOutput_3
{
    var _S275 : VsOut_0 = VsOut_0( svPosition_1, _S274.worldNormal_1, _S274.uv_23, _S274.lightSpacePos_2, _S274.worldTangent_1, _S274.worldPosition_1, _S274.vertexColor_1, _S274.uv1_9 );
    var m_4 : MaterialSample_0 = sample_material_0(_S275, isFrontFace_1);
    var _S276 : i32 = prim_alpha_mode_0();
    if(alpha_masked_out_0(_S276, m_4.alpha_5, prim_0.emissive_factor_0.w))
    {
        discard;
    }
    var unlit_1 : bool = ((prim_0.material_flags_0.x) > 0.5f);
    if((frame_debug_view_0()) != u32(0))
    {
        var _S277 : vec3<f32> = frame_debug_color_0(gbuffer_unpack_0(gbuffer_pack_0(m_4.surface_3, unlit_1), m_4.surface_3.position_12));
        var _S278 : f32;
        if(((m_4.alpha_5) > 0.0f))
        {
            _S278 = 1.0f;
        }
        else
        {
            _S278 = 0.0f;
        }
        var _S279 : pixelOutput_3 = pixelOutput_3( vec4<f32>(_S277, _S278) );
        return _S279;
    }
    var color_6 : vec3<f32>;
    if(!unlit_1)
    {
        color_6 = shade_surface_0(m_4.surface_3, svPosition_1, _S276 == i32(2));
    }
    else
    {
        color_6 = m_4.surface_3.albedo_3;
    }
    var _S280 : pixelOutput_3 = pixelOutput_3( vec4<f32>(through_fog_0(color_6, m_4.surface_3.position_12), m_4.alpha_5) );
    return _S280;
}

struct pixelInput_3
{
    @location(0) worldNormal_2 : vec3<f32>,
    @location(1) uv_24 : vec2<f32>,
    @location(2) lightSpacePos_3 : vec4<f32>,
    @location(3) worldTangent_2 : vec4<f32>,
    @location(4) worldPosition_2 : vec3<f32>,
    @location(6) vertexColor_2 : vec4<f32>,
    @location(7) uv1_10 : vec2<f32>,
};

@fragment
fn fs_depth_prepass( _S281 : pixelInput_3, @builtin(position) svPosition_2 : vec4<f32>)
{
    if(alpha_masked_out_0(prim_alpha_mode_0(), prim_0.base_color_0.w * (textureSampleBias((baseColorTex_0), (baseColorSampler_0), (base_color_uv_0(_S281.uv_24, _S281.uv1_10)), (frame_0.ambient_occlusion_0.w))).w * _S281.vertexColor_2.w, prim_0.emissive_factor_0.w))
    {
        discard;
    }
    return;
}

struct GBufferOut_0
{
    @location(0) normalMetallic_1 : vec4<f32>,
    @location(1) albedoOcclusion_1 : vec4<f32>,
    @location(2) roughnessEmissive_1 : vec4<f32>,
    @location(3) dielectric_4 : vec4<f32>,
};

struct pixelInput_4
{
    @location(0) worldNormal_3 : vec3<f32>,
    @location(1) uv_25 : vec2<f32>,
    @location(2) lightSpacePos_4 : vec4<f32>,
    @location(3) worldTangent_3 : vec4<f32>,
    @location(4) worldPosition_3 : vec3<f32>,
    @location(6) vertexColor_3 : vec4<f32>,
    @location(7) uv1_11 : vec2<f32>,
};

@fragment
fn fs_gbuffer( _S282 : pixelInput_4, @builtin(front_facing) isFrontFace_2 : bool, @builtin(position) svPosition_3 : vec4<f32>) -> GBufferOut_0
{
    var _S283 : VsOut_0 = VsOut_0( svPosition_3, _S282.worldNormal_3, _S282.uv_25, _S282.lightSpacePos_4, _S282.worldTangent_3, _S282.worldPosition_3, _S282.vertexColor_3, _S282.uv1_11 );
    var m_5 : MaterialSample_0 = sample_material_0(_S283, isFrontFace_2);
    if(alpha_masked_out_0(prim_alpha_mode_0(), m_5.alpha_5, prim_0.emissive_factor_0.w))
    {
        discard;
    }
    var t_8 : GBufferTexels_0 = gbuffer_pack_0(m_5.surface_3, ((prim_0.material_flags_0.x) > 0.5f));
    var g_2 : GBufferOut_0;
    g_2.normalMetallic_1 = t_8.normalMetallic_0;
    g_2.albedoOcclusion_1 = t_8.albedoOcclusion_0;
    g_2.roughnessEmissive_1 = t_8.roughnessEmissive_0;
    g_2.dielectric_4 = t_8.dielectric_2;
    return g_2;
}

struct FullscreenVsOut_0
{
    @builtin(position) svPosition_4 : vec4<f32>,
    @location(0) uv_26 : vec2<f32>,
};

fn fullscreen_vs_0( vid_0 : u32) -> FullscreenVsOut_0
{
    var x_4 : f32 = f32(vid_0 / u32(2)) * 4.0f - 1.0f;
    var y_1 : f32 = f32(vid_0 % u32(2)) * 4.0f - 1.0f;
    var o_5 : FullscreenVsOut_0;
    o_5.svPosition_4 = vec4<f32>(x_4, y_1, 0.0f, 1.0f);
    o_5.uv_26 = vec2<f32>((x_4 + 1.0f) * 0.5f, 1.0f - (y_1 + 1.0f) * 0.5f);
    return o_5;
}

@vertex
fn vs_deferred_lighting(@builtin(vertex_index) vid_1 : u32) -> FullscreenVsOut_0
{
    return fullscreen_vs_0(vid_1);
}

fn gbuffer_unlit_0( normalMetallic_2 : vec4<f32>) -> bool
{
    return ((normalMetallic_2.w) < -0.5f);
}

struct pixelOutput_4
{
    @location(0) output_6 : vec4<f32>,
};

struct pixelInput_5
{
    @location(0) uv_27 : vec2<f32>,
};

@fragment
fn fs_deferred_lighting( _S284 : pixelInput_5, @builtin(position) svPosition_5 : vec4<f32>) -> pixelOutput_4
{
    var _S285 : vec2<f32> = svPosition_5.xy;
    var texel_14 : vec3<i32> = vec3<i32>(vec2<i32>(_S285), i32(0));
    var depth_5 : f32 = (textureLoad((gbufferDepth_0), ((texel_14)).xy, ((texel_14)).z));
    if((depth_5 <= 0.0f))
    {
        discard;
    }
    var t_9 : GBufferTexels_0;
    t_9.normalMetallic_0 = (textureLoad((gbufferNormal_0), ((texel_14)).xy, ((texel_14)).z));
    t_9.albedoOcclusion_0 = (textureLoad((gbufferAlbedo_0), ((texel_14)).xy, ((texel_14)).z));
    var world_0 : vec4<f32> = (((vec4<f32>(fullscreen_uv_to_ndc_0(_S284.uv_27), depth_5, 1.0f)) * (mat4x4<f32>(deferredParams_0.inv_view_proj_0.data_0[i32(0)][i32(0)], deferredParams_0.inv_view_proj_0.data_0[i32(1)][i32(0)], deferredParams_0.inv_view_proj_0.data_0[i32(2)][i32(0)], deferredParams_0.inv_view_proj_0.data_0[i32(3)][i32(0)], deferredParams_0.inv_view_proj_0.data_0[i32(0)][i32(1)], deferredParams_0.inv_view_proj_0.data_0[i32(1)][i32(1)], deferredParams_0.inv_view_proj_0.data_0[i32(2)][i32(1)], deferredParams_0.inv_view_proj_0.data_0[i32(3)][i32(1)], deferredParams_0.inv_view_proj_0.data_0[i32(0)][i32(2)], deferredParams_0.inv_view_proj_0.data_0[i32(1)][i32(2)], deferredParams_0.inv_view_proj_0.data_0[i32(2)][i32(2)], deferredParams_0.inv_view_proj_0.data_0[i32(3)][i32(2)], deferredParams_0.inv_view_proj_0.data_0[i32(0)][i32(3)], deferredParams_0.inv_view_proj_0.data_0[i32(1)][i32(3)], deferredParams_0.inv_view_proj_0.data_0[i32(2)][i32(3)], deferredParams_0.inv_view_proj_0.data_0[i32(3)][i32(3)]))));
    var position_22 : vec3<f32> = world_0.xyz / vec3<f32>(world_0.w);
    if((frame_debug_view_0()) != u32(0))
    {
        t_9.roughnessEmissive_0 = (textureLoad((gbufferMaterial_0), ((texel_14)).xy, ((texel_14)).z));
        t_9.dielectric_2 = (textureLoad((gbufferDielectric_0), ((texel_14)).xy, ((texel_14)).z));
        var _S286 : pixelOutput_4 = pixelOutput_4( vec4<f32>(frame_debug_color_0(gbuffer_unpack_0(t_9, position_22)), 1.0f) );
        return _S286;
    }
    var _S287 : vec3<f32> = t_9.albedoOcclusion_0.xyz;
    var color_7 : vec3<f32>;
    if(!gbuffer_unlit_0(t_9.normalMetallic_0))
    {
        t_9.roughnessEmissive_0 = (textureLoad((gbufferMaterial_0), ((texel_14)).xy, ((texel_14)).z));
        t_9.dielectric_2 = (textureLoad((gbufferDielectric_0), ((texel_14)).xy, ((texel_14)).z));
        color_7 = shade_surface_0(gbuffer_unpack_0(t_9, position_22), vec4<f32>(_S285, depth_5, 1.0f), false);
    }
    else
    {
        color_7 = _S287;
    }
    var _S288 : pixelOutput_4 = pixelOutput_4( vec4<f32>(through_fog_0(color_7, position_22), 1.0f) );
    return _S288;
}

fn ssr_roughness_share_0( roughness_29 : f32,  limit_0 : f32) -> f32
{
    return saturate((limit_0 - roughness_29) / max(0.25f * limit_0, 9.9999997473787516e-05f));
}

fn world_at_0( pixel_5 : vec2<f32>,  depth_6 : f32,  size_4 : vec2<f32>) -> vec3<f32>
{
    var world_1 : vec4<f32> = (((vec4<f32>(fullscreen_uv_to_ndc_0(pixel_5 / size_4), depth_6, 1.0f)) * (mat4x4<f32>(deferredParams_0.inv_view_proj_0.data_0[i32(0)][i32(0)], deferredParams_0.inv_view_proj_0.data_0[i32(1)][i32(0)], deferredParams_0.inv_view_proj_0.data_0[i32(2)][i32(0)], deferredParams_0.inv_view_proj_0.data_0[i32(3)][i32(0)], deferredParams_0.inv_view_proj_0.data_0[i32(0)][i32(1)], deferredParams_0.inv_view_proj_0.data_0[i32(1)][i32(1)], deferredParams_0.inv_view_proj_0.data_0[i32(2)][i32(1)], deferredParams_0.inv_view_proj_0.data_0[i32(3)][i32(1)], deferredParams_0.inv_view_proj_0.data_0[i32(0)][i32(2)], deferredParams_0.inv_view_proj_0.data_0[i32(1)][i32(2)], deferredParams_0.inv_view_proj_0.data_0[i32(2)][i32(2)], deferredParams_0.inv_view_proj_0.data_0[i32(3)][i32(2)], deferredParams_0.inv_view_proj_0.data_0[i32(0)][i32(3)], deferredParams_0.inv_view_proj_0.data_0[i32(1)][i32(3)], deferredParams_0.inv_view_proj_0.data_0[i32(2)][i32(3)], deferredParams_0.inv_view_proj_0.data_0[i32(3)][i32(3)]))));
    return world_1.xyz / vec3<f32>(world_1.w);
}

fn ssr_ray_0( from_0 : vec4<f32>,  way_4 : vec4<f32>,  size_5 : vec2<i32>) -> SsrRay_0
{
    var _S289 : vec2<f32> = vec2<f32>(size_5);
    var ndc_2 : vec3<f32> = from_0.xyz / vec3<f32>(from_0.w);
    var _S290 : vec2<f32> = ndc_2.xy;
    var uv_28 : vec2<f32> = fullscreen_ndc_to_uv_0(_S290);
    var _S291 : f32 = way_4.w;
    var off_0 : vec3<f32> = way_4.xyz - ndc_2 * vec3<f32>(_S291);
    var across_7 : vec2<f32> = (fullscreen_ndc_to_uv_0(_S290 + off_0.xy) - uv_28) * _S289;
    var _S292 : f32 = max(abs(across_7.x), abs(across_7.y));
    var ray_3 : SsrRay_0;
    ray_3.start_0 = vec3<f32>(uv_28 * _S289, ndc_2.z);
    ray_3.step_0 = vec3<f32>(0.0f, 0.0f, 0.0f);
    ray_3.reach_5 = 0.0f;
    if((_S292 <= (9.9999997473787516e-05f * length(way_4))))
    {
        return ray_3;
    }
    var _S293 : vec3<f32> = vec3<f32>(select(across_7, vec2<f32>(0.0f, 0.0f), ((abs(across_7)) < vec2<f32>((9.9999997473787516e-06f * _S292)))), off_0.z) / vec3<f32>(_S292);
    ray_3.step_0 = _S293;
    var reach_11 : f32;
    if(((_S293.x) > 0.0f))
    {
        reach_11 = _S289.x;
    }
    else
    {
        reach_11 = 0.0f;
    }
    var _S294 : f32 = ssr_way_0(reach_11, ray_3.start_0.x, ray_3.step_0.x);
    if(((ray_3.step_0.y) > 0.0f))
    {
        reach_11 = _S289.y;
    }
    else
    {
        reach_11 = 0.0f;
    }
    var _S295 : f32 = min(_S294, ssr_way_0(reach_11, ray_3.start_0.y, ray_3.step_0.y));
    if(((ray_3.step_0.z) > 0.0f))
    {
        reach_11 = min(_S295, (1.0f - ray_3.start_0.z) / ray_3.step_0.z);
    }
    else
    {
        reach_11 = _S295;
    }
    if((_S291 > 0.0f))
    {
        reach_11 = min(reach_11, _S292 / _S291);
    }
    ray_3.reach_5 = max(reach_11, 0.0f);
    return ray_3;
}

fn ssr_plane_0( inv_view_proj_1 : mat4x4<f32>,  position_23 : vec3<f32>,  n_31 : vec3<f32>) -> vec4<f32>
{
    return (((inv_view_proj_1) * (vec4<f32>(n_31, - dot(n_31, position_23)))));
}

fn ssr_hit_share_0( uv_29 : vec2<f32>,  facing_0 : f32) -> f32
{
    var inside_1 : vec2<f32> = saturate(min(uv_29, vec2<f32>(1.0f) - uv_29) / vec2<f32>(0.10000000149011612f));
    return inside_1.x * inside_1.y * saturate(facing_0 / 0.20000000298023224f);
}

fn ssr_level_0( roughness_30 : f32,  run_0 : f32,  pixel_6 : f32) -> f32
{
    return log2(max(3.4000000953674316f * roughness_30 * roughness_30 * run_0 / max(pixel_6, 9.99999997475242708e-07f), 1.0f));
}

struct MirroredSky_0
{
     light_5 : vec3<f32>,
     albedo_13 : vec3<f32>,
};

fn mirrored_sky_0( s_9 : SurfacePoint_0,  v_22 : vec3<f32>,  fragCoord_9 : vec4<f32>) -> MirroredSky_0
{
    var layers_20 : SurfaceLayers_0 = no_layers_0();
    var energy_14 : vec2<f32> = layers_toward_0(&(layers_20), s_9.n_14, v_22, s_9.roughness_10);
    var _S296 : bool = ((iblParams_0.enabled_maxmip_intensity_0.x) > 0.5f);
    var _S297 : f32 = iblParams_0.enabled_maxmip_intensity_0.w;
    var _S298 : vec3<f32> = iblParams_0.ground_0.xyz;
    var _S299 : SkyVisibilityGrid_std140_0 = iblParams_0.seen_0;
    var _S300 : SkyLight_0 = surface_sky_0(_S296, _S297, _S298, &(_S299), s_9.position_12, s_9.n_14, v_22, s_9.roughness_10, energy_14, layers_20, s_9.n_14);
    var mirrored_0 : MirroredSky_0;
    var _S301 : vec3<f32> = specular_albedo_0(_S300.energy_0, surface_reflectance_0(s_9.albedo_3, s_9.metallic_3, s_9.dielectric_1));
    mirrored_0.albedo_13 = _S301;
    mirrored_0.light_5 = vec3<f32>(frame_sky_share_0(s_9, fragCoord_9, false)) * _S300.reflection_0 * _S301;
    return mirrored_0;
}

struct pixelOutput_5
{
    @location(0) output_7 : vec4<f32>,
};

struct pixelInput_6
{
    @location(0) uv_30 : vec2<f32>,
};

@fragment
fn fs_reflections( _S302 : pixelInput_6, @builtin(position) svPosition_6 : vec4<f32>) -> pixelOutput_5
{
    var _S303 : vec2<f32> = svPosition_6.xy;
    var texel_15 : vec3<i32> = vec3<i32>(vec2<i32>(_S303), i32(0));
    var depth_7 : f32 = (textureLoad((gbufferDepth_0), ((texel_15)).xy, ((texel_15)).z));
    var t_10 : GBufferTexels_0;
    t_10.normalMetallic_0 = (textureLoad((gbufferNormal_0), ((texel_15)).xy, ((texel_15)).z));
    var _S304 : vec4<f32> = (textureLoad((gbufferMaterial_0), ((texel_15)).xy, ((texel_15)).z));
    t_10.roughnessEmissive_0 = _S304;
    var share_6 : f32 = ssr_roughness_share_0(_S304.x, deferredParams_0.reflections_0.x);
    var _S305 : bool;
    if((depth_7 <= 0.0f))
    {
        _S305 = true;
    }
    else
    {
        _S305 = gbuffer_unlit_0(t_10.normalMetallic_0);
    }
    if(_S305)
    {
        _S305 = true;
    }
    else
    {
        _S305 = (share_6 <= 0.0f);
    }
    if(_S305)
    {
        discard;
    }
    t_10.albedoOcclusion_0 = (textureLoad((gbufferAlbedo_0), ((texel_15)).xy, ((texel_15)).z));
    t_10.dielectric_2 = (textureLoad((gbufferDielectric_0), ((texel_15)).xy, ((texel_15)).z));
    var width_4 : u32;
    var height_8 : u32;
    {var dim = textureDimensions((gbufferDepth_0));((width_4)) = dim.x;((height_8)) = dim.y;};
    var pixels_0 : vec2<i32> = vec2<i32>(i32(width_4), i32(height_8));
    var _S306 : vec2<f32> = vec2<f32>(pixels_0);
    var s_10 : SurfacePoint_0 = gbuffer_unpack_0(t_10, world_at_0(_S303, depth_7, _S306));
    var v_23 : vec3<f32> = normalize(frame_0.camera_position_0.xyz - s_10.position_12);
    var r_7 : vec3<f32> = reflect(- v_23, s_10.n_14);
    var levels_1 : u32;
    {var dim = textureDimensions((nearestDepths_0), (u32(0)));((width_4)) = dim.x;((height_8)) = dim.y;((levels_1)) = textureNumLevels((nearestDepths_0));};
    var _S307 : SsrHit_0 = ssr_march_0(pixels_0, i32(levels_1) + i32(1), ssr_ray_0((((vec4<f32>(s_10.position_12, 1.0f)) * (mat4x4<f32>(frame_0.view_proj_0.data_0[i32(0)][i32(0)], frame_0.view_proj_0.data_0[i32(1)][i32(0)], frame_0.view_proj_0.data_0[i32(2)][i32(0)], frame_0.view_proj_0.data_0[i32(3)][i32(0)], frame_0.view_proj_0.data_0[i32(0)][i32(1)], frame_0.view_proj_0.data_0[i32(1)][i32(1)], frame_0.view_proj_0.data_0[i32(2)][i32(1)], frame_0.view_proj_0.data_0[i32(3)][i32(1)], frame_0.view_proj_0.data_0[i32(0)][i32(2)], frame_0.view_proj_0.data_0[i32(1)][i32(2)], frame_0.view_proj_0.data_0[i32(2)][i32(2)], frame_0.view_proj_0.data_0[i32(3)][i32(2)], frame_0.view_proj_0.data_0[i32(0)][i32(3)], frame_0.view_proj_0.data_0[i32(1)][i32(3)], frame_0.view_proj_0.data_0[i32(2)][i32(3)], frame_0.view_proj_0.data_0[i32(3)][i32(3)])))), (((vec4<f32>(r_7, 0.0f)) * (mat4x4<f32>(frame_0.view_proj_0.data_0[i32(0)][i32(0)], frame_0.view_proj_0.data_0[i32(1)][i32(0)], frame_0.view_proj_0.data_0[i32(2)][i32(0)], frame_0.view_proj_0.data_0[i32(3)][i32(0)], frame_0.view_proj_0.data_0[i32(0)][i32(1)], frame_0.view_proj_0.data_0[i32(1)][i32(1)], frame_0.view_proj_0.data_0[i32(2)][i32(1)], frame_0.view_proj_0.data_0[i32(3)][i32(1)], frame_0.view_proj_0.data_0[i32(0)][i32(2)], frame_0.view_proj_0.data_0[i32(1)][i32(2)], frame_0.view_proj_0.data_0[i32(2)][i32(2)], frame_0.view_proj_0.data_0[i32(3)][i32(2)], frame_0.view_proj_0.data_0[i32(0)][i32(3)], frame_0.view_proj_0.data_0[i32(1)][i32(3)], frame_0.view_proj_0.data_0[i32(2)][i32(3)], frame_0.view_proj_0.data_0[i32(3)][i32(3)])))), pixels_0), ssr_plane_0(mat4x4<f32>(deferredParams_0.inv_view_proj_0.data_0[i32(0)][i32(0)], deferredParams_0.inv_view_proj_0.data_0[i32(1)][i32(0)], deferredParams_0.inv_view_proj_0.data_0[i32(2)][i32(0)], deferredParams_0.inv_view_proj_0.data_0[i32(3)][i32(0)], deferredParams_0.inv_view_proj_0.data_0[i32(0)][i32(1)], deferredParams_0.inv_view_proj_0.data_0[i32(1)][i32(1)], deferredParams_0.inv_view_proj_0.data_0[i32(2)][i32(1)], deferredParams_0.inv_view_proj_0.data_0[i32(3)][i32(1)], deferredParams_0.inv_view_proj_0.data_0[i32(0)][i32(2)], deferredParams_0.inv_view_proj_0.data_0[i32(1)][i32(2)], deferredParams_0.inv_view_proj_0.data_0[i32(2)][i32(2)], deferredParams_0.inv_view_proj_0.data_0[i32(3)][i32(2)], deferredParams_0.inv_view_proj_0.data_0[i32(0)][i32(3)], deferredParams_0.inv_view_proj_0.data_0[i32(1)][i32(3)], deferredParams_0.inv_view_proj_0.data_0[i32(2)][i32(3)], deferredParams_0.inv_view_proj_0.data_0[i32(3)][i32(3)]), s_10.position_12, s_10.n_14), frame_0.ambient_occlusion_0.y, i32(96));
    if(((_S307.share_2) <= 0.0f))
    {
        discard;
    }
    var _S308 : vec2<f32> = _S307.place_3.xy;
    var _S309 : vec3<i32> = vec3<i32>(clamp(vec2<i32>(floor(_S308)), vec2<i32>(i32(0), i32(0)), pixels_0 - vec2<i32>(i32(1))), i32(0));
    var share_7 : f32 = share_6 * (_S307.share_2 * ssr_hit_share_0(_S308 / _S306, dot((textureLoad((gbufferNormal_0), ((_S309)).xy, ((_S309)).z)).xyz, - r_7)));
    if((share_7 <= 0.0f))
    {
        discard;
    }
    var _S310 : f32 = _S307.place_3.z;
    var position_24 : vec3<f32> = world_at_0(_S308, _S310, _S306);
    var seen_8 : vec4<f32> = (textureSampleLevel((litLevels_0), (iblSampler_0), (_S308 / _S306), (ssr_level_0(s_10.roughness_10, distance(position_24, s_10.position_12), distance(world_at_0(_S308 + vec2<f32>(0.0f, 1.0f), _S310, _S306), position_24)))));
    var sky_4 : MirroredSky_0 = mirrored_sky_0(s_10, v_23, vec4<f32>(_S303, depth_7, 1.0f));
    var _S311 : pixelOutput_5 = pixelOutput_5( vec4<f32>(max((textureLoad((litLevels_0), ((texel_15)).xy, ((texel_15)).z)).xyz + through_fog_0(vec3<f32>((share_7 * s_10.occlusion_0)) * seen_8.xyz * sky_4.albedo_13, s_10.position_12) - through_fog_0(vec3<f32>((share_7 * seen_8.w)) * sky_4.light_5, s_10.position_12), vec3<f32>(0.0f)), 1.0f) );
    return _S311;
}

