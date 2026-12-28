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
@binding(0) @group(1) var fogSlices_0 : texture_storage_3d<rgba16float, write>;

@binding(1) @group(0) var shadowMap_0 : texture_depth_2d_array;

@binding(2) @group(0) var shadowSampler_0 : sampler_comparison;

@binding(2) @group(2) var cloudShadowMap_0 : texture_2d<f32>;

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
    var _S1 : f32 = uv_1.x;
    var _S2 : bool;
    if((_S1 < 0.0f))
    {
        _S2 = true;
    }
    else
    {
        _S2 = (_S1 >= 1.0f);
    }
    if(_S2)
    {
        _S2 = true;
    }
    else
    {
        _S2 = ((uv_1.y) < 0.0f);
    }
    if(_S2)
    {
        _S2 = true;
    }
    else
    {
        _S2 = ((uv_1.y) >= 1.0f);
    }
    if(_S2)
    {
        return 1.0f;
    }
    var width_0 : u32;
    var height_0 : u32;
    var layers_0 : u32;
    {var dim = textureDimensions((shadowMap_0));((width_0)) = dim.x;((height_0)) = dim.y;((layers_0)) = textureNumLayers((shadowMap_0));};
    var _S3 : vec4<i32> = vec4<i32>(vec2<i32>(uv_1 * vec2<f32>(f32(width_0), f32(height_0))), cascade_1, i32(0));
    return (textureLoad((shadowMap_0), ((_S3)).xy, i32(((_S3)).z), ((_S3)).w));
}

fn CascadeLayer_depth_0( this_0 : CascadeLayer_0,  uv_2 : vec2<f32>) -> f32
{
    return FrameCascadeMap_depth_0(this_0.cascade_0, uv_2);
}

fn LightRowTaps_depth_0( this_1 : LightRowTaps_0,  at_0 : vec2<f32>) -> f32
{
    return CascadeLayer_depth_0(this_1.taps_0, light_rows_0(at_0));
}

fn FrameCascadeMap_lit_0( cascade_2 : i32,  uv_3 : vec2<f32>,  reference_0 : f32) -> f32
{
    var _S4 : f32 = uv_3.x;
    var _S5 : bool;
    if((_S4 >= 0.0f))
    {
        _S5 = (_S4 <= 1.0f);
    }
    else
    {
        _S5 = false;
    }
    if(_S5)
    {
        _S5 = ((uv_3.y) >= 0.0f);
    }
    else
    {
        _S5 = false;
    }
    if(_S5)
    {
        _S5 = ((uv_3.y) <= 1.0f);
    }
    else
    {
        _S5 = false;
    }
    var _S6 : f32;
    if(_S5)
    {
        var _S7 : vec3<f32> = vec3<f32>(uv_3, f32(cascade_2));
        _S6 = (textureSampleCompareLevel((shadowMap_0), (shadowSampler_0), ((_S7)).xy, i32(((_S7)).z), (reference_0)));
    }
    else
    {
        _S6 = 1.0f;
    }
    return _S6;
}

fn CascadeLayer_lit_0( this_2 : CascadeLayer_0,  uv_4 : vec2<f32>,  reference_1 : f32) -> f32
{
    return FrameCascadeMap_lit_0(this_2.cascade_0, uv_4, reference_1);
}

fn LightRowTaps_lit_0( this_3 : LightRowTaps_0,  at_1 : vec2<f32>,  reference_2 : f32) -> f32
{
    return CascadeLayer_lit_0(this_3.taps_0, light_rows_0(at_1), reference_2);
}

fn golden_turn_0( direction_0 : vec2<f32>) -> vec2<f32>
{
    var _S8 : f32 = direction_0.x;
    var _S9 : f32 = direction_0.y;
    return vec2<f32>(_S8 * -0.7373688817024231f - _S9 * 0.67549031972885132f, _S8 * 0.67549031972885132f + _S9 * -0.7373688817024231f);
}

fn soft_visibility_0( taps_1 : LightRowTaps_0,  uv_5 : vec2<f32>,  texel_0 : f32,  reference_3 : f32,  uv_depth_slope_0 : vec2<f32>,  reach_0 : f32,  least_0 : f32) -> f32
{
    var r_0 : f32;
    var _S10 : f32 = least_0 + texel_0;
    var _S11 : f32 = max(reach_0 * reference_3, least_0) + texel_0;
    const _S12 : vec2<f32> = vec2<f32>(1.0f, 0.0f);
    var turn_0 : vec2<f32> = _S12;
    var i_0 : i32 = i32(0);
    var gaps_0 : f32 = 0.0f;
    var weights_0 : f32 = 0.0f;
    var open_0 : f32 = 0.0f;
    loop
    {
        if((i_0 < i32(24)))
        {
        }
        else
        {
            break;
        }
        var _S13 : bool = (i_0 < i32(8));
        if(_S13)
        {
            r_0 = _S10 * sqrt((f32(i_0) + 0.5f) / 8.0f);
        }
        else
        {
            r_0 = _S10 * pow(_S11 / _S10, (f32(i_0 - i32(8)) + 0.5f) / 16.0f);
        }
        var offset_0 : vec2<f32> = turn_0 * vec2<f32>(r_0);
        var _S14 : vec2<f32> = golden_turn_0(turn_0);
        var gap_0 : f32 = min(reference_3 + dot(uv_depth_slope_0, offset_0), 1.0f) - LightRowTaps_depth_0(taps_1, uv_5 + offset_0);
        if((gap_0 > 0.0f))
        {
            var _S15 : f32 = min((reach_0 * gap_0 + _S10) / r_0, 1.0f);
            var share_0 : f32 = _S15 * _S15;
            var share_1 : f32 = share_0 * share_0;
            var weights_1 : f32 = weights_0 + share_1;
            gaps_0 = gaps_0 + share_1 * gap_0;
            weights_0 = weights_1;
        }
        else
        {
            var open_1 : f32;
            if(_S13)
            {
                open_1 = open_0 + 0.125f;
            }
            else
            {
                open_1 = open_0;
            }
            open_0 = open_1;
        }
        var _S16 : i32 = i_0 + i32(1);
        turn_0 = _S14;
        i_0 = _S16;
    }
    if((weights_0 <= 0.0f))
    {
        return 1.0f;
    }
    var _S17 : f32 = max(reach_0 * gaps_0 / weights_0, least_0);
    turn_0 = _S12;
    i_0 = i32(0);
    r_0 = 0.0f;
    loop
    {
        if((i_0 < i32(32)))
        {
        }
        else
        {
            break;
        }
        var r_1 : f32 = _S17 * sqrt((f32(i_0) + 0.5f) / 32.0f);
        var offset_1 : vec2<f32> = turn_0 * vec2<f32>(r_1);
        var _S18 : vec2<f32> = golden_turn_0(turn_0);
        var lit_0 : f32 = r_0 + LightRowTaps_lit_0(taps_1, uv_5 + offset_1, min(reference_3 + dot(uv_depth_slope_0, offset_1), 1.0f) - 0.80000001192092896f * open_0 * max(r_1 - _S10, 0.0f) / reach_0);
        var _S19 : i32 = i_0 + i32(1);
        turn_0 = _S18;
        i_0 = _S19;
        r_0 = lit_0;
    }
    return r_0 / 32.0f;
}

fn LightRowTaps_x24init_0( taps_2 : CascadeLayer_0) -> LightRowTaps_0
{
    var _S20 : LightRowTaps_0;
    _S20.taps_0 = taps_2;
    return _S20;
}

fn pcf_visibility_0( taps_3 : CascadeLayer_0,  uv_6 : vec2<f32>,  texel_1 : vec2<f32>,  reference_4 : f32,  uv_depth_slope_1 : vec2<f32>,  radius_0 : i32) -> f32
{
    var _S21 : i32 = - radius_0;
    var y_0 : i32 = _S21;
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
        var x_0 : i32 = _S21;
        loop
        {
            if((x_0 <= radius_0))
            {
            }
            else
            {
                break;
            }
            var offset_2 : vec2<f32> = vec2<f32>(f32(x_0), f32(y_0)) * texel_1;
            var sum_1 : f32 = sum_0 + CascadeLayer_lit_0(taps_3, uv_6 + offset_2, reference_4 + dot(uv_depth_slope_1, offset_2));
            x_0 = x_0 + i32(1);
            sum_0 = sum_1;
        }
        y_0 = y_0 + i32(1);
    }
    var _S22 : i32 = i32(2) * radius_0 + i32(1);
    return sum_0 / f32(_S22 * _S22);
}

struct CascadeHit_0
{
     uv_7 : vec2<f32>,
     depth_0 : f32,
     inside_0 : bool,
};

fn cascade_bias_0( nDotL_0 : f32,  biasScale_0 : f32) -> f32
{
    return max(0.0020000000949949026f * (1.0f - nDotL_0), 0.00050000002374872565f) * biasScale_0;
}

fn receiver_plane_depth_slope_0( light_space_1 : mat4x4<f32>,  n_0 : vec3<f32>,  uv_y_sign_0 : f32) -> vec2<f32>
{
    var ax_0 : vec3<f32> = light_space_1[i32(0)].xyz;
    var ay_0 : vec3<f32> = light_space_1[i32(1)].xyz;
    var az_0 : vec3<f32> = light_space_1[i32(2)].xyz;
    var light_axis_0 : vec3<f32> = cross(ax_0, ay_0);
    var mx_0 : f32 = dot(n_0, cross(ay_0, az_0));
    var my_0 : f32 = dot(n_0, cross(az_0, ax_0));
    var mz_0 : f32 = dot(n_0, light_axis_0);
    var floor_z_0 : f32 = 0.10000000149011612f * length(light_axis_0);
    var denom_0 : f32;
    if((mz_0 >= 0.0f))
    {
        denom_0 = max(mz_0, floor_z_0);
    }
    else
    {
        denom_0 = min(mz_0, - floor_z_0);
    }
    return vec2<f32>(-2.0f) * vec2<f32>(mx_0, my_0 * uv_y_sign_0) / vec2<f32>(denom_0);
}

fn cascade_depth_slope_0( lightSpace_0 : mat4x4<f32>,  n_1 : vec3<f32>) -> vec2<f32>
{
    return receiver_plane_depth_slope_0(lightSpace_0, n_1, fullscreen_ndc_uv_y_sign_0());
}

fn cascade_cone_reach_0( lightSpace_1 : mat4x4<f32>) -> f32
{
    return 0.5f * length(lightSpace_1[i32(0)].xyz) / length(lightSpace_1[i32(2)].xyz);
}

fn pcf_disk_radius_0( radius_1 : i32) -> f32
{
    return 2.0f * sqrt(f32(radius_1 * (radius_1 + i32(1))) / 3.0f);
}

fn cascade_visibility_0( taps_4 : CascadeLayer_0,  lightSpace_2 : mat4x4<f32>,  hit_0 : CascadeHit_0,  n_2 : vec3<f32>,  nDotL_1 : f32,  biasScale_1 : f32,  texel_2 : vec2<f32>,  radius_2 : i32,  sunTan_0 : f32) -> f32
{
    var reference_5 : f32 = hit_0.depth_0 - cascade_bias_0(nDotL_1, biasScale_1);
    var slope_0 : vec2<f32> = cascade_depth_slope_0(lightSpace_2, n_2);
    if((sunTan_0 <= 0.0f))
    {
        return pcf_visibility_0(taps_4, hit_0.uv_7, texel_2, reference_5, slope_0, radius_2);
    }
    var _S23 : f32 = texel_2.x;
    return soft_visibility_0(LightRowTaps_x24init_0(taps_4), light_rows_0(hit_0.uv_7), _S23, reference_5, light_rows_0(slope_0), sunTan_0 * cascade_cone_reach_0(lightSpace_2), pcf_disk_radius_0(radius_2) * _S23);
}

fn CascadeLayer_x24init_0( cascade_3 : i32) -> CascadeLayer_0
{
    var _S24 : CascadeLayer_0;
    _S24.cascade_0 = cascade_3;
    return _S24;
}

struct CascadeSearch_0
{
     cascade_4 : i32,
     hit_1 : CascadeHit_0,
};

fn select_cascade_0( viewDepth_0 : f32,  splits_0 : vec2<f32>,  count_0 : i32) -> i32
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
    return min(selected_0, count_0 - i32(1));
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

fn fullscreen_ndc_to_uv_0( ndc_0 : vec2<f32>) -> vec2<f32>
{
    return vec2<f32>(ndc_0.x * 0.5f + 0.5f, 0.5f - ndc_0.y * 0.5f);
}

fn cascade_hit_0( lightSpace_3 : mat4x4<f32>,  worldPos_0 : vec3<f32>) -> CascadeHit_0
{
    var lightSpacePos_0 : vec4<f32> = (((vec4<f32>(worldPos_0, 1.0f)) * (lightSpace_3)));
    var proj_0 : vec3<f32> = lightSpacePos_0.xyz / vec3<f32>(lightSpacePos_0.w);
    var hit_2 : CascadeHit_0;
    var _S25 : vec2<f32> = fullscreen_ndc_to_uv_0(proj_0.xy);
    hit_2.uv_7 = _S25;
    var _S26 : f32 = proj_0.z;
    hit_2.depth_0 = _S26;
    var _S27 : bool;
    if(((_S25.x) >= 0.0f))
    {
        _S27 = ((hit_2.uv_7.x) <= 1.0f);
    }
    else
    {
        _S27 = false;
    }
    if(_S27)
    {
        _S27 = ((hit_2.uv_7.y) >= 0.0f);
    }
    else
    {
        _S27 = false;
    }
    if(_S27)
    {
        _S27 = ((hit_2.uv_7.y) <= 1.0f);
    }
    else
    {
        _S27 = false;
    }
    if(_S27)
    {
        _S27 = (_S26 >= 0.0f);
    }
    else
    {
        _S27 = false;
    }
    if(_S27)
    {
        _S27 = (_S26 <= 1.0f);
    }
    else
    {
        _S27 = false;
    }
    hit_2.inside_0 = _S27;
    return hit_2;
}

fn find_cascade_0( worldPos_1 : vec3<f32>,  viewDepth_1 : f32,  splits_1 : vec2<f32>,  count_1 : i32) -> CascadeSearch_0
{
    var found_0 : CascadeSearch_0;
    found_0.cascade_4 = i32(-1);
    found_0.hit_1.uv_7 = vec2<f32>(0.0f);
    found_0.hit_1.depth_0 = 0.0f;
    found_0.hit_1.inside_0 = false;
    if((count_1 <= i32(0)))
    {
        return found_0;
    }
    var cascade_7 : i32 = select_cascade_0(viewDepth_1, splits_1, count_1);
    loop
    {
        if((cascade_7 < count_1))
        {
        }
        else
        {
            break;
        }
        var hit_3 : CascadeHit_0 = cascade_hit_0(FrameCascadeMap_light_space_0(cascade_7), worldPos_1);
        if(hit_3.inside_0)
        {
            found_0.cascade_4 = cascade_7;
            found_0.hit_1 = hit_3;
            return found_0;
        }
        cascade_7 = cascade_7 + i32(1);
    }
    return found_0;
}

fn cascade_fade_0( viewDepth_2 : f32,  splits_2 : vec2<f32>,  cascade_8 : i32,  count_2 : i32) -> f32
{
    if(((cascade_8 + i32(1)) >= count_2))
    {
        return 0.0f;
    }
    var _S28 : bool = cascade_8 == i32(0);
    var start_0 : f32;
    if(_S28)
    {
        start_0 = 0.0f;
    }
    else
    {
        start_0 = splits_2.x;
    }
    var end_0 : f32;
    if(_S28)
    {
        end_0 = splits_2.x;
    }
    else
    {
        end_0 = splits_2.y;
    }
    var _S29 : f32 = max((end_0 - start_0) * 0.10000000149011612f, 9.99999997475242708e-07f);
    return saturate((viewDepth_2 - (end_0 - _S29)) / _S29);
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
    var width_1 : u32;
    var height_1 : u32;
    var layers_1 : u32;
    {var dim = textureDimensions((shadowMap_0));((width_1)) = dim.x;((height_1)) = dim.y;((layers_1)) = textureNumLayers((shadowMap_0));};
    return vec2<f32>(1.0f) / vec2<f32>(f32(width_1), f32(height_1));
}

fn cascaded_visibility_0( worldPos_2 : vec3<f32>,  viewDepth_3 : f32,  splits_3 : vec2<f32>,  count_3 : i32,  n_3 : vec3<f32>,  nDotL_2 : f32,  radius_3 : i32,  sunTan_1 : f32) -> f32
{
    var _S30 : CascadeSearch_0 = find_cascade_0(worldPos_2, viewDepth_3, splits_3, count_3);
    if(((_S30.cascade_4) < i32(0)))
    {
        return 1.0f;
    }
    var fade_0 : f32 = cascade_fade_0(viewDepth_3, splits_3, _S30.cascade_4, count_3);
    var weight_0 : f32 = 1.0f - fade_0;
    var hit_4 : CascadeHit_0 = _S30.hit_1;
    var i_1 : i32 = i32(0);
    var cascade_11 : i32 = _S30.cascade_4;
    var lit_1 : f32 = 0.0f;
    var total_0 : f32 = 0.0f;
    loop
    {
        var _S31 : bool;
        if((i_1 < i32(2)))
        {
            _S31 = (weight_0 > 0.0f);
        }
        else
        {
            _S31 = false;
        }
        if(_S31)
        {
        }
        else
        {
            break;
        }
        var lit_2 : f32;
        var total_1 : f32;
        if(hit_4.inside_0)
        {
            var total_2 : f32 = total_0 + weight_0;
            lit_2 = lit_1 + weight_0 * cascade_visibility_0(CascadeLayer_x24init_0(cascade_11), FrameCascadeMap_light_space_0(cascade_11), hit_4, n_3, nDotL_2, FrameCascadeMap_bias_scale_0(cascade_11), FrameCascadeMap_texel_0(), radius_3, sunTan_1);
            total_1 = total_2;
        }
        else
        {
            lit_2 = lit_1;
            total_1 = total_0;
        }
        var _S32 : bool;
        if((i_1 > i32(0)))
        {
            _S32 = true;
        }
        else
        {
            _S32 = (fade_0 <= 0.0f);
        }
        if(_S32)
        {
            total_0 = total_1;
            lit_1 = lit_2;
            break;
        }
        var cascade_12 : i32 = cascade_11 + i32(1);
        var _S33 : CascadeHit_0 = cascade_hit_0(FrameCascadeMap_light_space_0(cascade_12), worldPos_2);
        var _S34 : i32 = i_1 + i32(1);
        weight_0 = fade_0;
        hit_4 = _S33;
        i_1 = _S34;
        cascade_11 = cascade_12;
        lit_1 = lit_2;
        total_0 = total_1;
    }
    if((total_0 > 0.0f))
    {
        weight_0 = lit_1 / total_0;
    }
    else
    {
        weight_0 = 1.0f;
    }
    return weight_0;
}

struct FogColumn_0
{
     column_0 : vec2<i32>,
};

struct Fog_0
{
     density_0 : f32,
     eye_height_0 : f32,
     inverse_height_0 : f32,
     reach_1 : f32,
     sky_1 : vec3<f32>,
     anisotropy_0 : f32,
     eye_1 : vec3<f32>,
     shade_0 : f32,
     axis_1 : vec3<f32>,
     corner_1 : vec3<f32>,
     across_1 : vec4<f32>,
     down_1 : vec4<f32>,
     to_sun_1 : vec3<f32>,
     sun_1 : vec3<f32>,
     far_takes_1 : vec3<f32>,
     far_molecules_1 : vec3<f32>,
     far_haze_1 : vec3<f32>,
     far_glow_1 : vec3<f32>,
};

fn fog_slice_depth_0( fog_1 : Fog_0,  slice_0 : f32) -> f32
{
    return fog_1.reach_1 * (exp(3.0f * ((slice_0 + 0.5f) / 63.5f)) - 1.0f) / (exp(3.0f) - 1.0f);
}

fn fog_point_0( fog_2 : Fog_0,  uv_8 : vec2<f32>,  depth_1 : f32) -> vec3<f32>
{
    return fog_2.eye_1 + (fog_2.corner_1 + fog_2.across_1.xyz * vec3<f32>(uv_8.x) + fog_2.down_1.xyz * vec3<f32>(uv_8.y)) * vec3<f32>(depth_1);
}

fn fog_air_0( height_2 : f32) -> f32
{
    return exp(- max(height_2, 0.0f));
}

fn fog_air_below_0( height_3 : f32) -> f32
{
    return min(height_3, 0.0f) - fog_air_0(height_3);
}

fn fog_optical_depth_0( fog_3 : Fog_0,  rise_0 : f32,  distance_0 : f32) -> f32
{
    var climb_0 : f32 = rise_0 * distance_0 * fog_3.inverse_height_0;
    var mean_0 : f32;
    if(((abs(climb_0)) < 0.0099999997764825821f))
    {
        mean_0 = fog_air_0(fog_3.eye_height_0 + 0.5f * climb_0);
    }
    else
    {
        mean_0 = (fog_air_below_0(fog_3.eye_height_0 + climb_0) - fog_air_below_0(fog_3.eye_height_0)) / climb_0;
    }
    return fog_3.density_0 * distance_0 * mean_0;
}

struct CloudParams_0
{
     cloudMeshScale_0 : vec4<f32>,
     cloudMeshOffset_0 : vec4<f32>,
     cloudParameters_0 : vec4<f32>,
     cloudLightMarch_0 : vec4<f32>,
};

struct Clouds_0
{
     num_march_steps_0 : i32,
     num_march_steps_to_light_0 : i32,
     radius_4 : vec3<f32>,
     offset_3 : vec3<f32>,
     threshold_0 : f32,
     scale_0 : f32,
     pillowness_0 : f32,
     cirrus_effect_0 : f32,
     powder_effect_0 : bool,
     wind_offset_0 : vec3<f32>,
};

fn clouds_from_0( scene_0 : CloudParams_0) -> Clouds_0
{
    var cloud_0 : Clouds_0;
    cloud_0.num_march_steps_0 = i32(clamp(scene_0.cloudParameters_0.w, 4.0f, 128.0f));
    cloud_0.num_march_steps_to_light_0 = i32(clamp(scene_0.cloudLightMarch_0.x, 1.0f, 128.0f));
    cloud_0.scale_0 = scene_0.cloudMeshScale_0.w;
    cloud_0.threshold_0 = scene_0.cloudMeshOffset_0.w;
    cloud_0.pillowness_0 = scene_0.cloudParameters_0.x;
    cloud_0.cirrus_effect_0 = scene_0.cloudParameters_0.y;
    cloud_0.powder_effect_0 = ((scene_0.cloudParameters_0.z) > 0.5f);
    cloud_0.radius_4 = scene_0.cloudMeshScale_0.xyz * vec3<f32>(10.0f);
    cloud_0.offset_3 = scene_0.cloudMeshOffset_0.xyz;
    cloud_0.wind_offset_0 = scene_0.cloudLightMarch_0.yzw;
    return cloud_0;
}

fn box_intersect_0( ro_0 : vec3<f32>,  rd_0 : vec3<f32>,  cloud_1 : Clouds_0,  oT_0 : ptr<function, vec2<f32>>) -> bool
{
    (*oT_0) = vec2<f32>(0.0f, 0.0f);
    var m_0 : vec3<f32> = vec3<f32>(1.0f) / select(rd_0, vec3<f32>(1.00000000317107685e-30f), rd_0 == vec3<f32>(0.0f));
    var k_0 : vec3<f32> = abs(m_0) * cloud_1.radius_4;
    var _S35 : vec3<f32> = - (m_0 * (ro_0 - cloud_1.offset_3));
    var t1_0 : vec3<f32> = _S35 - k_0;
    var t2_0 : vec3<f32> = _S35 + k_0;
    var _S36 : f32 = max(max(t1_0.x, t1_0.y), t1_0.z);
    var _S37 : f32 = min(min(t2_0.x, t2_0.y), t2_0.z);
    var _S38 : bool;
    if((_S36 > _S37))
    {
        _S38 = true;
    }
    else
    {
        _S38 = (_S37 < 0.0f);
    }
    if(_S38)
    {
        return false;
    }
    (*oT_0) = vec2<f32>(_S36, _S37);
    return true;
}

struct CloudShadowSpace_0
{
     u_0 : vec3<f32>,
     v_0 : vec3<f32>,
     centre_0 : vec2<f32>,
     half_extent_0 : vec2<f32>,
};

fn cloud_shadow_space_0( cloud_2 : Clouds_0,  toLight_0 : vec3<f32>) -> CloudShadowSpace_0
{
    var reference_6 : vec3<f32>;
    if(((abs(toLight_0.y)) > 0.99900001287460327f))
    {
        reference_6 = vec3<f32>(1.0f, 0.0f, 0.0f);
    }
    else
    {
        reference_6 = vec3<f32>(0.0f, 1.0f, 0.0f);
    }
    var space_0 : CloudShadowSpace_0;
    var _S39 : vec3<f32> = normalize(cross(reference_6, toLight_0));
    space_0.u_0 = _S39;
    var _S40 : vec3<f32> = cross(toLight_0, _S39);
    space_0.v_0 = _S40;
    space_0.centre_0 = vec2<f32>(dot(_S39, cloud_2.offset_3), dot(_S40, cloud_2.offset_3));
    space_0.half_extent_0 = vec2<f32>(dot(abs(_S39), cloud_2.radius_4), dot(abs(_S40), cloud_2.radius_4));
    return space_0;
}

fn cloud_shadow_texel_position_0( space_1 : CloudShadowSpace_0,  position_0 : vec3<f32>) -> vec2<f32>
{
    var _S41 : vec2<f32> = vec2<f32>(0.5f);
    return ((vec2<f32>(dot(space_1.u_0, position_0), dot(space_1.v_0, position_0)) - space_1.centre_0) / space_1.half_extent_0 * _S41 + _S41) * vec2<f32>(512.0f) - _S41;
}

fn FrameCloudShadowTexels_optical_depth_0( texel_3 : vec2<i32>) -> f32
{
    var _S42 : vec3<i32> = vec3<i32>(texel_3, i32(0));
    return (textureLoad((cloudShadowMap_0), ((_S42)).xy, ((_S42)).z).x);
}

fn cloud_shadow_bilinear_0( position_1 : vec2<f32>) -> f32
{
    var base_0 : vec2<f32> = floor(position_1);
    var f_0 : vec2<f32> = position_1 - base_0;
    var _S43 : vec2<i32> = vec2<i32>(base_0);
    var _S44 : vec2<i32> = vec2<i32>(i32(0));
    var _S45 : vec2<i32> = vec2<i32>(i32(511));
    var lo_0 : vec2<i32> = clamp(_S43, _S44, _S45);
    var hi_0 : vec2<i32> = clamp(_S43 + vec2<i32>(i32(1)), _S44, _S45);
    var _S46 : f32 = f_0.x;
    return mix(mix(FrameCloudShadowTexels_optical_depth_0(lo_0), FrameCloudShadowTexels_optical_depth_0(vec2<i32>(hi_0.x, lo_0.y)), _S46), mix(FrameCloudShadowTexels_optical_depth_0(vec2<i32>(lo_0.x, hi_0.y)), FrameCloudShadowTexels_optical_depth_0(hi_0), _S46), f_0.y);
}

fn is_finite_0( x_1 : f32) -> bool
{
    return (((bitcast<u32>((x_1))) & (u32(2139095040)))) != u32(2139095040);
}

fn cloud_sunward_depth_0( cloud_3 : Clouds_0,  toLight_1 : vec3<f32>,  position_2 : vec3<f32>) -> f32
{
    var _S47 : f32 = cloud_shadow_bilinear_0(cloud_shadow_texel_position_0(cloud_shadow_space_0(cloud_3, toLight_1), position_2));
    var _S48 : bool;
    if(is_finite_0(_S47))
    {
        _S48 = (_S47 > 0.0f);
    }
    else
    {
        _S48 = false;
    }
    var _S49 : f32;
    if(_S48)
    {
        _S49 = _S47;
    }
    else
    {
        _S49 = 0.0f;
    }
    return _S49;
}

fn cloud_sun_transmittance_0( cloud_4 : Clouds_0,  toLight_2 : vec3<f32>,  position_3 : vec3<f32>) -> f32
{
    var oT_1 : vec2<f32>;
    var _S50 : bool = box_intersect_0(position_3, toLight_2, cloud_4, &(oT_1));
    if(!_S50)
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
    return exp(- cloud_sunward_depth_0(cloud_4, toLight_2, position_3) * ahead_0);
}

fn frame_cloud_transmittance_0( worldPos_3 : vec3<f32>,  toLight_3 : vec3<f32>) -> f32
{
    if(((frame_0.cloud_shadow_gate_0.x) < 0.5f))
    {
        return 1.0f;
    }
    var scene_1 : CloudParams_0;
    scene_1.cloudMeshScale_0 = frame_0.cloud_params_0.cloudMeshScale_0;
    scene_1.cloudMeshOffset_0 = frame_0.cloud_params_0.cloudMeshOffset_0;
    scene_1.cloudParameters_0 = frame_0.cloud_params_0.cloudParameters_0;
    scene_1.cloudLightMarch_0 = frame_0.cloud_params_0.cloudLightMarch_0;
    return cloud_sun_transmittance_0(clouds_from_0(scene_1), toLight_3, worldPos_3);
}

fn FrameFogSun_sunlit_0( position_4 : vec3<f32>,  depth_2 : f32) -> f32
{
    var l_0 : vec3<f32> = normalize(frame_0.light_dir_ambient_0.xyz);
    return cascaded_visibility_0(position_4, depth_2, frame_0.cascade_splits_0.xy, clamp(i32(frame_0.shadow_params_0.x), i32(0), i32(3)), l_0, 1.0f, i32(0), 0.0f) * frame_cloud_transmittance_0(position_4, l_0);
}

fn FogColumn_store_0( this_4 : ptr<function, FogColumn_0>,  slice_1 : i32,  sunlit_0 : f32)
{
    textureStore((fogSlices_0), (vec3<u32>(vec2<u32>((*this_4).column_0), u32(slice_1))), (vec4<f32>(sunlit_0)));
    return;
}

fn fog_column_0( slices_0 : ptr<function, FogColumn_0>,  fog_4 : Fog_0,  column_1 : vec2<i32>)
{
    var start_1 : f32 = 0.0f;
    var slice_2 : i32 = i32(0);
    var lit_3 : f32 = 0.0f;
    var total_3 : f32 = 0.0f;
    loop
    {
        if((slice_2 < i32(64)))
        {
        }
        else
        {
            break;
        }
        var end_1 : f32 = fog_slice_depth_0(fog_4, f32(slice_2));
        var _S51 : f32 = (end_1 - start_1) / 4.0f;
        var i_2 : i32 = i32(0);
        loop
        {
            if((i_2 < i32(4)))
            {
            }
            else
            {
                break;
            }
            var depth_3 : f32 = start_1 + (f32(i_2) + 0.5f) * _S51;
            var position_5 : vec3<f32> = fog_point_0(fog_4, (vec2<f32>(column_1) + fract(vec2<f32>(f32(slice_2 * i32(4) + i_2)) * vec2<f32>(0.75487768650054932f, 0.56984031200408936f) + vec2<f32>(0.5f))) / vec2<f32>(160.0f, 96.0f), depth_3);
            var way_0 : vec3<f32> = position_5 - fog_4.eye_1;
            var distance_1 : f32 = length(way_0);
            var _S52 : f32 = way_0.y;
            var weight_1 : f32 = _S51 * fog_air_0(fog_4.eye_height_0 + _S52 * fog_4.inverse_height_0) * exp(- fog_optical_depth_0(fog_4, _S52 / distance_1, distance_1));
            var lit_4 : f32 = lit_3 + weight_1 * mix(1.0f, FrameFogSun_sunlit_0(position_5, depth_3), fog_4.shade_0);
            var total_4 : f32 = total_3 + weight_1;
            i_2 = i_2 + i32(1);
            lit_3 = lit_4;
            total_3 = total_4;
        }
        FogColumn_store_0(&((*slices_0)), slice_2, (lit_3 + 1.00000000317107685e-30f) / (total_3 + 1.00000000317107685e-30f));
        var _S53 : i32 = slice_2 + i32(1);
        start_1 = end_1;
        slice_2 = _S53;
    }
    return;
}

fn fog_unpack_0() -> Fog_0
{
    var fog_5 : Fog_0;
    fog_5.density_0 = frame_0.fog_0.air_0.x;
    fog_5.eye_height_0 = frame_0.fog_0.air_0.y;
    fog_5.inverse_height_0 = frame_0.fog_0.air_0.z;
    fog_5.reach_1 = frame_0.fog_0.air_0.w;
    fog_5.sky_1 = frame_0.fog_0.sky_0.xyz;
    fog_5.anisotropy_0 = frame_0.fog_0.sky_0.w;
    fog_5.eye_1 = frame_0.fog_0.eye_0.xyz;
    fog_5.shade_0 = frame_0.fog_0.eye_0.w;
    fog_5.axis_1 = frame_0.fog_0.axis_0.xyz;
    fog_5.corner_1 = frame_0.fog_0.corner_0.xyz;
    fog_5.across_1 = frame_0.fog_0.across_0;
    fog_5.down_1 = frame_0.fog_0.down_0;
    fog_5.to_sun_1 = frame_0.fog_0.to_sun_0.xyz;
    fog_5.sun_1 = frame_0.fog_0.sun_0.xyz;
    fog_5.far_takes_1 = frame_0.fog_0.far_takes_0.xyz;
    fog_5.far_molecules_1 = frame_0.fog_0.far_molecules_0.xyz;
    fog_5.far_haze_1 = frame_0.fog_0.far_haze_0.xyz;
    fog_5.far_glow_1 = frame_0.fog_0.far_glow_0.xyz;
    return fog_5;
}

@compute
@workgroup_size(8, 8, 1)
fn cs_fog_volume(@builtin(global_invocation_id) id_0 : vec3<u32>)
{
    var slices_1 : FogColumn_0;
    var _S54 : vec2<i32> = vec2<i32>(id_0.xy);
    slices_1.column_0 = _S54;
    fog_column_0(&(slices_1), fog_unpack_0(), _S54);
    return;
}

