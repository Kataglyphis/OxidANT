@binding(0) @group(0) var<storage, read> vectorInputs_0 : array<u32>;

@binding(1) @group(0) var<storage, read_write> vectorOutputs_0 : array<u32>;

struct ScaledMap_0
{
     lightSpace_0 : mat4x4<f32>,
     biasScale_0 : f32,
     step_0 : vec2<f32>,
};

struct CascadeLayer_0
{
     map_0 : ScaledMap_0,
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

fn ramp_depth_0( uv_1 : vec2<f32>) -> f32
{
    return saturate(0.30000001192092896f + 0.40000000596046448f * uv_1.x);
}

fn ScaledMap_depth_0( this_0 : ScaledMap_0,  cascade_1 : i32,  uv_2 : vec2<f32>) -> f32
{
    return ramp_depth_0(uv_2);
}

fn CascadeLayer_depth_0( this_1 : CascadeLayer_0,  uv_3 : vec2<f32>) -> f32
{
    return ScaledMap_depth_0(this_1.map_0, this_1.cascade_0, uv_3);
}

fn LightRowTaps_depth_0( this_2 : LightRowTaps_0,  at_0 : vec2<f32>) -> f32
{
    return CascadeLayer_depth_0(this_2.taps_0, light_rows_0(at_0));
}

fn ramp_0( uv_4 : vec2<f32>,  reference_0 : f32) -> f32
{
    return saturate(0.5f + 2.0f * (uv_4.x - 0.5f) - 4.0f * (reference_0 - 0.5f));
}

fn ScaledMap_lit_0( this_3 : ScaledMap_0,  cascade_2 : i32,  uv_5 : vec2<f32>,  reference_1 : f32) -> f32
{
    return ramp_0(uv_5, reference_1) / f32((i32(1) << (u32(cascade_2))));
}

fn CascadeLayer_lit_0( this_4 : CascadeLayer_0,  uv_6 : vec2<f32>,  reference_2 : f32) -> f32
{
    return ScaledMap_lit_0(this_4.map_0, this_4.cascade_0, uv_6, reference_2);
}

fn LightRowTaps_lit_0( this_5 : LightRowTaps_0,  at_1 : vec2<f32>,  reference_3 : f32) -> f32
{
    return CascadeLayer_lit_0(this_5.taps_0, light_rows_0(at_1), reference_3);
}

fn golden_turn_0( direction_0 : vec2<f32>) -> vec2<f32>
{
    var _S1 : f32 = direction_0.x;
    var _S2 : f32 = direction_0.y;
    return vec2<f32>(_S1 * -0.7373688817024231f - _S2 * 0.67549031972885132f, _S1 * 0.67549031972885132f + _S2 * -0.7373688817024231f);
}

fn soft_visibility_0( taps_1 : LightRowTaps_0,  uv_7 : vec2<f32>,  texel_0 : f32,  reference_4 : f32,  uv_depth_slope_0 : vec2<f32>,  reach_0 : f32,  least_0 : f32) -> f32
{
    var r_0 : f32;
    var _S3 : f32 = least_0 + texel_0;
    var _S4 : f32 = max(reach_0 * reference_4, least_0) + texel_0;
    const _S5 : vec2<f32> = vec2<f32>(1.0f, 0.0f);
    var turn_0 : vec2<f32> = _S5;
    var i_0 : i32 = i32(0);
    var gaps_0 : f32 = 0.0f;
    var weights_0 : f32 = 0.0f;
    var open_0 : f32 = 0.0f;
    for(;;)
    {
        if(i_0 < i32(24))
        {
        }
        else
        {
            break;
        }
        var _S6 : bool = i_0 < i32(8);
        if(_S6)
        {
            r_0 = _S3 * sqrt((f32(i_0) + 0.5f) / 8.0f);
        }
        else
        {
            r_0 = _S3 * pow(_S4 / _S3, (f32(i_0 - i32(8)) + 0.5f) / 16.0f);
        }
        var offset_0 : vec2<f32> = turn_0 * vec2<f32>(r_0);
        var _S7 : vec2<f32> = golden_turn_0(turn_0);
        var gap_0 : f32 = min(reference_4 + dot(uv_depth_slope_0, offset_0), 1.0f) - LightRowTaps_depth_0(taps_1, uv_7 + offset_0);
        if(gap_0 > 0.0f)
        {
            var _S8 : f32 = min((reach_0 * gap_0 + _S3) / r_0, 1.0f);
            var share_0 : f32 = _S8 * _S8;
            var share_1 : f32 = share_0 * share_0;
            var weights_1 : f32 = weights_0 + share_1;
            gaps_0 = gaps_0 + share_1 * gap_0;
            weights_0 = weights_1;
        }
        else
        {
            var open_1 : f32;
            if(_S6)
            {
                open_1 = open_0 + 0.125f;
            }
            else
            {
                open_1 = open_0;
            }
            open_0 = open_1;
        }
        var _S9 : i32 = i_0 + i32(1);
        turn_0 = _S7;
        i_0 = _S9;
    }
    if(weights_0 <= 0.0f)
    {
        return 1.0f;
    }
    var _S10 : f32 = max(reach_0 * gaps_0 / weights_0, least_0);
    turn_0 = _S5;
    i_0 = i32(0);
    r_0 = 0.0f;
    for(;;)
    {
        if(i_0 < i32(32))
        {
        }
        else
        {
            break;
        }
        var r_1 : f32 = _S10 * sqrt((f32(i_0) + 0.5f) / 32.0f);
        var offset_1 : vec2<f32> = turn_0 * vec2<f32>(r_1);
        var _S11 : vec2<f32> = golden_turn_0(turn_0);
        var lit_0 : f32 = r_0 + LightRowTaps_lit_0(taps_1, uv_7 + offset_1, min(reference_4 + dot(uv_depth_slope_0, offset_1), 1.0f) - 0.80000001192092896f * open_0 * max(r_1 - _S3, 0.0f) / reach_0);
        var _S12 : i32 = i_0 + i32(1);
        turn_0 = _S11;
        i_0 = _S12;
        r_0 = lit_0;
    }
    return r_0 / 32.0f;
}

fn LightRowTaps_x24init_0( taps_2 : CascadeLayer_0) -> LightRowTaps_0
{
    var _S13 : LightRowTaps_0;
    _S13.taps_0 = taps_2;
    return _S13;
}

fn pcf_visibility_0( taps_3 : CascadeLayer_0,  uv_8 : vec2<f32>,  texel_1 : vec2<f32>,  reference_5 : f32,  uv_depth_slope_1 : vec2<f32>,  radius_0 : i32) -> f32
{
    var _S14 : i32 = - radius_0;
    var y_0 : i32 = _S14;
    var sum_0 : f32 = 0.0f;
    for(;;)
    {
        if(y_0 <= radius_0)
        {
        }
        else
        {
            break;
        }
        var x_0 : i32 = _S14;
        for(;;)
        {
            if(x_0 <= radius_0)
            {
            }
            else
            {
                break;
            }
            var offset_2 : vec2<f32> = vec2<f32>(f32(x_0), f32(y_0)) * texel_1;
            var sum_1 : f32 = sum_0 + CascadeLayer_lit_0(taps_3, uv_8 + offset_2, reference_5 + dot(uv_depth_slope_1, offset_2));
            x_0 = x_0 + i32(1);
            sum_0 = sum_1;
        }
        y_0 = y_0 + i32(1);
    }
    var _S15 : i32 = i32(2) * radius_0 + i32(1);
    return sum_0 / f32(_S15 * _S15);
}

struct CascadeHit_0
{
     uv_9 : vec2<f32>,
     depth_0 : f32,
     inside_0 : bool,
};

fn cascade_bias_0( nDotL_0 : f32,  biasScale_1 : f32) -> f32
{
    return max(0.0020000000949949f * (1.0f - nDotL_0), 0.00050000002374873f) * biasScale_1;
}

fn receiver_plane_depth_slope_0( light_space_0 : mat4x4<f32>,  n_0 : vec3<f32>,  uv_y_sign_0 : f32) -> vec2<f32>
{
    var ax_0 : vec3<f32> = light_space_0[i32(0)].xyz;
    var ay_0 : vec3<f32> = light_space_0[i32(1)].xyz;
    var az_0 : vec3<f32> = light_space_0[i32(2)].xyz;
    var light_axis_0 : vec3<f32> = cross(ax_0, ay_0);
    var mx_0 : f32 = dot(n_0, cross(ay_0, az_0));
    var my_0 : f32 = dot(n_0, cross(az_0, ax_0));
    var mz_0 : f32 = dot(n_0, light_axis_0);
    var floor_z_0 : f32 = 0.10000000149011612f * length(light_axis_0);
    var denom_0 : f32;
    if(mz_0 >= 0.0f)
    {
        denom_0 = max(mz_0, floor_z_0);
    }
    else
    {
        denom_0 = min(mz_0, - floor_z_0);
    }
    return vec2<f32>(-2.0f) * vec2<f32>(mx_0, my_0 * uv_y_sign_0) / vec2<f32>(denom_0);
}

fn cascade_depth_slope_0( lightSpace_1 : mat4x4<f32>,  n_1 : vec3<f32>) -> vec2<f32>
{
    return receiver_plane_depth_slope_0(lightSpace_1, n_1, fullscreen_ndc_uv_y_sign_0());
}

fn cascade_cone_reach_0( lightSpace_2 : mat4x4<f32>) -> f32
{
    return 0.5f * length(lightSpace_2[i32(0)].xyz) / length(lightSpace_2[i32(2)].xyz);
}

fn pcf_disk_radius_0( radius_1 : i32) -> f32
{
    return 2.0f * sqrt(f32(radius_1 * (radius_1 + i32(1))) / 3.0f);
}

fn cascade_visibility_0( taps_4 : CascadeLayer_0,  lightSpace_3 : mat4x4<f32>,  hit_0 : CascadeHit_0,  n_2 : vec3<f32>,  nDotL_1 : f32,  biasScale_2 : f32,  texel_2 : vec2<f32>,  radius_2 : i32,  sunTan_0 : f32) -> f32
{
    var reference_6 : f32 = hit_0.depth_0 - cascade_bias_0(nDotL_1, biasScale_2);
    var slope_0 : vec2<f32> = cascade_depth_slope_0(lightSpace_3, n_2);
    if(sunTan_0 <= 0.0f)
    {
        return pcf_visibility_0(taps_4, hit_0.uv_9, texel_2, reference_6, slope_0, radius_2);
    }
    var _S16 : f32 = texel_2.x;
    return soft_visibility_0(LightRowTaps_x24init_0(taps_4), light_rows_0(hit_0.uv_9), _S16, reference_6, light_rows_0(slope_0), sunTan_0 * cascade_cone_reach_0(lightSpace_3), pcf_disk_radius_0(radius_2) * _S16);
}

fn CascadeLayer_x24init_0( map_1 : ScaledMap_0,  cascade_3 : i32) -> CascadeLayer_0
{
    var _S17 : CascadeLayer_0;
    _S17.map_0 = map_1;
    _S17.cascade_0 = cascade_3;
    return _S17;
}

fn RampTaps_depth_0( uv_10 : vec2<f32>) -> f32
{
    return ramp_depth_0(uv_10);
}

fn LightRowTaps_depth_1( at_2 : vec2<f32>) -> f32
{
    return RampTaps_depth_0(light_rows_0(at_2));
}

fn RampTaps_lit_0( uv_11 : vec2<f32>,  reference_7 : f32) -> f32
{
    return ramp_0(uv_11, reference_7);
}

fn LightRowTaps_lit_1( at_3 : vec2<f32>,  reference_8 : f32) -> f32
{
    return RampTaps_lit_0(light_rows_0(at_3), reference_8);
}

fn soft_visibility_1( uv_12 : vec2<f32>,  texel_3 : f32,  reference_9 : f32,  uv_depth_slope_2 : vec2<f32>,  reach_1 : f32,  least_1 : f32) -> f32
{
    var r_2 : f32;
    var _S18 : f32 = least_1 + texel_3;
    var _S19 : f32 = max(reach_1 * reference_9, least_1) + texel_3;
    const _S20 : vec2<f32> = vec2<f32>(1.0f, 0.0f);
    var turn_1 : vec2<f32> = _S20;
    var i_1 : i32 = i32(0);
    var gaps_1 : f32 = 0.0f;
    var weights_2 : f32 = 0.0f;
    var open_2 : f32 = 0.0f;
    for(;;)
    {
        if(i_1 < i32(24))
        {
        }
        else
        {
            break;
        }
        var _S21 : bool = i_1 < i32(8);
        if(_S21)
        {
            r_2 = _S18 * sqrt((f32(i_1) + 0.5f) / 8.0f);
        }
        else
        {
            r_2 = _S18 * pow(_S19 / _S18, (f32(i_1 - i32(8)) + 0.5f) / 16.0f);
        }
        var offset_3 : vec2<f32> = turn_1 * vec2<f32>(r_2);
        var _S22 : vec2<f32> = golden_turn_0(turn_1);
        var gap_1 : f32 = min(reference_9 + dot(uv_depth_slope_2, offset_3), 1.0f) - LightRowTaps_depth_1(uv_12 + offset_3);
        if(gap_1 > 0.0f)
        {
            var _S23 : f32 = min((reach_1 * gap_1 + _S18) / r_2, 1.0f);
            var share_2 : f32 = _S23 * _S23;
            var share_3 : f32 = share_2 * share_2;
            var weights_3 : f32 = weights_2 + share_3;
            gaps_1 = gaps_1 + share_3 * gap_1;
            weights_2 = weights_3;
        }
        else
        {
            var open_3 : f32;
            if(_S21)
            {
                open_3 = open_2 + 0.125f;
            }
            else
            {
                open_3 = open_2;
            }
            open_2 = open_3;
        }
        var _S24 : i32 = i_1 + i32(1);
        turn_1 = _S22;
        i_1 = _S24;
    }
    if(weights_2 <= 0.0f)
    {
        return 1.0f;
    }
    var _S25 : f32 = max(reach_1 * gaps_1 / weights_2, least_1);
    turn_1 = _S20;
    i_1 = i32(0);
    r_2 = 0.0f;
    for(;;)
    {
        if(i_1 < i32(32))
        {
        }
        else
        {
            break;
        }
        var r_3 : f32 = _S25 * sqrt((f32(i_1) + 0.5f) / 32.0f);
        var offset_4 : vec2<f32> = turn_1 * vec2<f32>(r_3);
        var _S26 : vec2<f32> = golden_turn_0(turn_1);
        var lit_1 : f32 = r_2 + LightRowTaps_lit_1(uv_12 + offset_4, min(reference_9 + dot(uv_depth_slope_2, offset_4), 1.0f) - 0.80000001192092896f * open_2 * max(r_3 - _S18, 0.0f) / reach_1);
        var _S27 : i32 = i_1 + i32(1);
        turn_1 = _S26;
        i_1 = _S27;
        r_2 = lit_1;
    }
    return r_2 / 32.0f;
}

fn pcf_visibility_1( uv_13 : vec2<f32>,  texel_4 : vec2<f32>,  reference_10 : f32,  uv_depth_slope_3 : vec2<f32>,  radius_3 : i32) -> f32
{
    var _S28 : i32 = - radius_3;
    var y_1 : i32 = _S28;
    var sum_2 : f32 = 0.0f;
    for(;;)
    {
        if(y_1 <= radius_3)
        {
        }
        else
        {
            break;
        }
        var x_1 : i32 = _S28;
        for(;;)
        {
            if(x_1 <= radius_3)
            {
            }
            else
            {
                break;
            }
            var offset_5 : vec2<f32> = vec2<f32>(f32(x_1), f32(y_1)) * texel_4;
            var sum_3 : f32 = sum_2 + RampTaps_lit_0(uv_13 + offset_5, reference_10 + dot(uv_depth_slope_3, offset_5));
            x_1 = x_1 + i32(1);
            sum_2 = sum_3;
        }
        y_1 = y_1 + i32(1);
    }
    var _S29 : i32 = i32(2) * radius_3 + i32(1);
    return sum_2 / f32(_S29 * _S29);
}

struct CascadeSearch_0
{
     cascade_4 : i32,
     hit_1 : CascadeHit_0,
};

fn select_cascade_0( viewDepth_0 : f32,  splits_0 : vec2<f32>,  count_0 : i32) -> i32
{
    var selected_0 : i32;
    if(viewDepth_0 >= (splits_0.x))
    {
        selected_0 = i32(1);
    }
    else
    {
        selected_0 = i32(0);
    }
    if(viewDepth_0 >= (splits_0.y))
    {
        selected_0 = i32(2);
    }
    return min(selected_0, count_0 - i32(1));
}

fn ScaledMap_light_space_0( this_6 : ScaledMap_0,  cascade_5 : i32) -> mat4x4<f32>
{
    var scale_0 : f32;
    if(cascade_5 == i32(0))
    {
        scale_0 = 1.0f;
    }
    else
    {
        if(cascade_5 == i32(1))
        {
            scale_0 = 0.375f;
        }
        else
        {
            scale_0 = 0.125f;
        }
    }
    var m_0 : mat4x4<f32> = this_6.lightSpace_0;
    m_0[i32(0)] = m_0[i32(0)] * vec4<f32>(scale_0);
    m_0[i32(1)] = m_0[i32(1)] * vec4<f32>(scale_0);
    return m_0;
}

fn fullscreen_ndc_to_uv_0( ndc_0 : vec2<f32>) -> vec2<f32>
{
    return vec2<f32>(ndc_0.x * 0.5f + 0.5f, 0.5f - ndc_0.y * 0.5f);
}

fn cascade_hit_0( lightSpace_4 : mat4x4<f32>,  worldPos_0 : vec3<f32>) -> CascadeHit_0
{
    var lightSpacePos_0 : vec4<f32> = (((vec4<f32>(worldPos_0, 1.0f)) * (lightSpace_4)));
    var proj_0 : vec3<f32> = lightSpacePos_0.xyz / vec3<f32>(lightSpacePos_0.w);
    var hit_2 : CascadeHit_0;
    var _S30 : vec2<f32> = fullscreen_ndc_to_uv_0(proj_0.xy);
    hit_2.uv_9 = _S30;
    var _S31 : f32 = proj_0.z;
    hit_2.depth_0 = _S31;
    var _S32 : bool;
    if((_S30.x) >= 0.0f)
    {
        _S32 = (hit_2.uv_9.x) <= 1.0f;
    }
    else
    {
        _S32 = false;
    }
    if(_S32)
    {
        _S32 = (hit_2.uv_9.y) >= 0.0f;
    }
    else
    {
        _S32 = false;
    }
    if(_S32)
    {
        _S32 = (hit_2.uv_9.y) <= 1.0f;
    }
    else
    {
        _S32 = false;
    }
    if(_S32)
    {
        _S32 = _S31 >= 0.0f;
    }
    else
    {
        _S32 = false;
    }
    if(_S32)
    {
        _S32 = _S31 <= 1.0f;
    }
    else
    {
        _S32 = false;
    }
    hit_2.inside_0 = _S32;
    return hit_2;
}

fn find_cascade_0( spaces_0 : ScaledMap_0,  worldPos_1 : vec3<f32>,  viewDepth_1 : f32,  splits_1 : vec2<f32>,  count_1 : i32) -> CascadeSearch_0
{
    var found_0 : CascadeSearch_0;
    found_0.cascade_4 = i32(-1);
    found_0.hit_1.uv_9 = vec2<f32>(0.0f);
    found_0.hit_1.depth_0 = 0.0f;
    found_0.hit_1.inside_0 = false;
    if(count_1 <= i32(0))
    {
        return found_0;
    }
    var cascade_6 : i32 = select_cascade_0(viewDepth_1, splits_1, count_1);
    for(;;)
    {
        if(cascade_6 < count_1)
        {
        }
        else
        {
            break;
        }
        var hit_3 : CascadeHit_0 = cascade_hit_0(ScaledMap_light_space_0(spaces_0, cascade_6), worldPos_1);
        if(hit_3.inside_0)
        {
            found_0.cascade_4 = cascade_6;
            found_0.hit_1 = hit_3;
            return found_0;
        }
        cascade_6 = cascade_6 + i32(1);
    }
    return found_0;
}

fn cascade_fade_0( viewDepth_2 : f32,  splits_2 : vec2<f32>,  cascade_7 : i32,  count_2 : i32) -> f32
{
    if((cascade_7 + i32(1)) >= count_2)
    {
        return 0.0f;
    }
    var _S33 : bool = cascade_7 == i32(0);
    var start_0 : f32;
    if(_S33)
    {
        start_0 = 0.0f;
    }
    else
    {
        start_0 = splits_2.x;
    }
    var end_0 : f32;
    if(_S33)
    {
        end_0 = splits_2.x;
    }
    else
    {
        end_0 = splits_2.y;
    }
    var _S34 : f32 = max((end_0 - start_0) * 0.10000000149011612f, 9.99999997475242708e-07f);
    return saturate((viewDepth_2 - (end_0 - _S34)) / _S34);
}

fn ScaledMap_bias_scale_0( this_7 : ScaledMap_0,  cascade_8 : i32) -> f32
{
    return this_7.biasScale_0 * f32(cascade_8 + i32(1));
}

fn ScaledMap_texel_0( this_8 : ScaledMap_0) -> vec2<f32>
{
    return this_8.step_0;
}

fn cascaded_visibility_0( map_2 : ScaledMap_0,  worldPos_2 : vec3<f32>,  viewDepth_3 : f32,  splits_3 : vec2<f32>,  count_3 : i32,  n_3 : vec3<f32>,  nDotL_2 : f32,  radius_4 : i32,  sunTan_1 : f32) -> f32
{
    var found_1 : CascadeSearch_0 = find_cascade_0(map_2, worldPos_2, viewDepth_3, splits_3, count_3);
    if((found_1.cascade_4) < i32(0))
    {
        return 1.0f;
    }
    var fade_0 : f32 = cascade_fade_0(viewDepth_3, splits_3, found_1.cascade_4, count_3);
    var weight_0 : f32 = 1.0f - fade_0;
    var hit_4 : CascadeHit_0 = found_1.hit_1;
    var i_2 : i32 = i32(0);
    var cascade_9 : i32 = found_1.cascade_4;
    var lit_2 : f32 = 0.0f;
    var total_0 : f32 = 0.0f;
    for(;;)
    {
        var _S35 : bool;
        if(i_2 < i32(2))
        {
            _S35 = weight_0 > 0.0f;
        }
        else
        {
            _S35 = false;
        }
        if(_S35)
        {
        }
        else
        {
            break;
        }
        var lit_3 : f32;
        var total_1 : f32;
        if(hit_4.inside_0)
        {
            var total_2 : f32 = total_0 + weight_0;
            lit_3 = lit_2 + weight_0 * cascade_visibility_0(CascadeLayer_x24init_0(map_2, cascade_9), ScaledMap_light_space_0(map_2, cascade_9), hit_4, n_3, nDotL_2, ScaledMap_bias_scale_0(map_2, cascade_9), ScaledMap_texel_0(map_2), radius_4, sunTan_1);
            total_1 = total_2;
        }
        else
        {
            lit_3 = lit_2;
            total_1 = total_0;
        }
        var _S36 : bool;
        if(i_2 > i32(0))
        {
            _S36 = true;
        }
        else
        {
            _S36 = fade_0 <= 0.0f;
        }
        if(_S36)
        {
            total_0 = total_1;
            lit_2 = lit_3;
            break;
        }
        var cascade_10 : i32 = cascade_9 + i32(1);
        var _S37 : CascadeHit_0 = cascade_hit_0(ScaledMap_light_space_0(map_2, cascade_10), worldPos_2);
        var _S38 : i32 = i_2 + i32(1);
        weight_0 = fade_0;
        hit_4 = _S37;
        i_2 = _S38;
        cascade_9 = cascade_10;
        lit_2 = lit_3;
        total_0 = total_1;
    }
    if(total_0 > 0.0f)
    {
        weight_0 = lit_2 / total_0;
    }
    else
    {
        weight_0 = 1.0f;
    }
    return weight_0;
}

fn cascade_visibility_1( lightSpace_5 : mat4x4<f32>,  hit_5 : CascadeHit_0,  n_4 : vec3<f32>,  nDotL_3 : f32,  biasScale_3 : f32,  texel_5 : vec2<f32>,  radius_5 : i32,  sunTan_2 : f32) -> f32
{
    var reference_11 : f32 = hit_5.depth_0 - cascade_bias_0(nDotL_3, biasScale_3);
    var slope_1 : vec2<f32> = cascade_depth_slope_0(lightSpace_5, n_4);
    if(sunTan_2 <= 0.0f)
    {
        return pcf_visibility_1(hit_5.uv_9, texel_5, reference_11, slope_1, radius_5);
    }
    var _S39 : f32 = texel_5.x;
    return soft_visibility_1(light_rows_0(hit_5.uv_9), _S39, reference_11, light_rows_0(slope_1), sunTan_2 * cascade_cone_reach_0(lightSpace_5), pcf_disk_radius_0(radius_5) * _S39);
}

struct VectorInputs_0
{
     at_4 : u32,
};

fn vector_inputs_0( case_index_0 : u32) -> VectorInputs_0
{
    var inputs_0 : VectorInputs_0;
    inputs_0.at_4 = u32(2) + case_index_0 * vectorInputs_0[i32(0)];
    return inputs_0;
}

fn VectorInputs_u32_0( this_9 : ptr<function, VectorInputs_0>) -> u32
{
    var word_0 : u32 = vectorInputs_0[(*this_9).at_4];
    (*this_9).at_4 = (*this_9).at_4 + u32(1);
    return word_0;
}

fn VectorInputs_f32_0( this_10 : ptr<function, VectorInputs_0>) -> f32
{
    var _S40 : u32 = VectorInputs_u32_0(&((*this_10)));
    return (bitcast<f32>((_S40)));
}

fn VectorInputs_f32_1( this_11 : ptr<function, VectorInputs_0>) -> f32
{
    var _S41 : u32 = VectorInputs_u32_0(&((*this_11)));
    return (bitcast<f32>((_S41)));
}

fn VectorInputs_f32x3_0( this_12 : ptr<function, VectorInputs_0>) -> vec3<f32>
{
    var x_2 : f32 = VectorInputs_f32_1(&((*this_12)));
    var y_2 : f32 = VectorInputs_f32_1(&((*this_12)));
    var z_0 : f32 = VectorInputs_f32_1(&((*this_12)));
    return vec3<f32>(x_2, y_2, z_0);
}

fn VectorInputs_f32x3_1( this_13 : ptr<function, VectorInputs_0>) -> vec3<f32>
{
    var x_3 : f32 = VectorInputs_f32_1(&((*this_13)));
    var y_3 : f32 = VectorInputs_f32_1(&((*this_13)));
    var z_1 : f32 = VectorInputs_f32_1(&((*this_13)));
    return vec3<f32>(x_3, y_3, z_1);
}

fn VectorInputs_f32x4_0( this_14 : ptr<function, VectorInputs_0>) -> vec4<f32>
{
    var xyz_0 : vec3<f32> = VectorInputs_f32x3_1(&((*this_14)));
    var w_0 : f32 = VectorInputs_f32_1(&((*this_14)));
    return vec4<f32>(xyz_0, w_0);
}

fn VectorInputs_f32x2_0( this_15 : ptr<function, VectorInputs_0>) -> vec2<f32>
{
    var x_4 : f32 = VectorInputs_f32_1(&((*this_15)));
    var y_4 : f32 = VectorInputs_f32_1(&((*this_15)));
    return vec2<f32>(x_4, y_4);
}

fn VectorInputs_i32_0( this_16 : ptr<function, VectorInputs_0>) -> i32
{
    var _S42 : u32 = VectorInputs_u32_0(&((*this_16)));
    return (bitcast<i32>((_S42)));
}

struct VectorOutputs_0
{
     at_5 : u32,
};

fn vector_outputs_0( case_index_1 : u32) -> VectorOutputs_0
{
    var outputs_0 : VectorOutputs_0;
    outputs_0.at_5 = case_index_1 * vectorInputs_0[i32(1)];
    return outputs_0;
}

fn VectorOutputs_put_0( this_17 : ptr<function, VectorOutputs_0>,  word_1 : u32)
{
    vectorOutputs_0[(*this_17).at_5] = word_1;
    (*this_17).at_5 = (*this_17).at_5 + u32(1);
    return;
}

fn VectorOutputs_put_1( this_18 : ptr<function, VectorOutputs_0>,  word_2 : u32)
{
    vectorOutputs_0[(*this_18).at_5] = word_2;
    (*this_18).at_5 = (*this_18).at_5 + u32(1);
    return;
}

fn fullscreen_uv_to_ndc_0( uv_14 : vec2<f32>) -> vec2<f32>
{
    return vec2<f32>(uv_14.x * 2.0f - 1.0f, 1.0f - uv_14.y * 2.0f);
}

fn VectorOutputs_put_2( this_19 : ptr<function, VectorOutputs_0>,  value_0 : f32)
{
    VectorOutputs_put_1(&((*this_19)), (bitcast<u32>((value_0))));
    return;
}

fn VectorOutputs_put_3( this_20 : ptr<function, VectorOutputs_0>,  value_1 : f32)
{
    VectorOutputs_put_1(&((*this_20)), (bitcast<u32>((value_1))));
    return;
}

fn VectorOutputs_put_4( this_21 : ptr<function, VectorOutputs_0>,  value_2 : vec2<f32>)
{
    VectorOutputs_put_3(&((*this_21)), value_2.x);
    VectorOutputs_put_3(&((*this_21)), value_2.y);
    return;
}

fn ScaledMap_x24init_0( lightSpace_6 : mat4x4<f32>,  biasScale_4 : f32,  step_1 : vec2<f32>) -> ScaledMap_0
{
    var _S43 : ScaledMap_0;
    _S43.lightSpace_0 = lightSpace_6;
    _S43.biasScale_0 = biasScale_4;
    _S43.step_0 = step_1;
    return _S43;
}

@compute
@workgroup_size(1, 1, 1)
fn cascade_visibility_test_main(@builtin(global_invocation_id) tid_0 : vec3<u32>)
{
    var _S44 : u32 = tid_0.x;
    var inputs_1 : VectorInputs_0 = vector_inputs_0(_S44);
    var row0_0 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_1));
    var row1_0 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_1));
    var row2_0 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_1));
    var row3_0 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_1));
    var world_0 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var viewDepth_4 : f32 = VectorInputs_f32_0(&(inputs_1));
    var splits_4 : vec2<f32> = VectorInputs_f32x2_0(&(inputs_1));
    var count_4 : i32 = VectorInputs_i32_0(&(inputs_1));
    var n_5 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var nDotL_4 : f32 = VectorInputs_f32_0(&(inputs_1));
    var biasScale_5 : f32 = VectorInputs_f32_0(&(inputs_1));
    var texel_6 : vec2<f32> = VectorInputs_f32x2_0(&(inputs_1));
    var radius_6 : i32 = VectorInputs_i32_0(&(inputs_1));
    var sunTan_3 : f32 = VectorInputs_f32_0(&(inputs_1));
    var lightSpace_7 : mat4x4<f32> = mat4x4<f32>(row0_0, row1_0, row2_0, row3_0);
    var hit_6 : CascadeHit_0 = cascade_hit_0(lightSpace_7, world_0);
    var outputs_1 : VectorOutputs_0 = vector_outputs_0(_S44);
    var _S45 : i32 = select_cascade_0(viewDepth_4, splits_4, count_4);
    VectorOutputs_put_0(&(outputs_1), u32(_S45));
    VectorOutputs_put_4(&(outputs_1), fullscreen_uv_to_ndc_0(hit_6.uv_9));
    VectorOutputs_put_2(&(outputs_1), hit_6.depth_0);
    var _S46 : u32;
    if(hit_6.inside_0)
    {
        _S46 = u32(1);
    }
    else
    {
        _S46 = u32(0);
    }
    VectorOutputs_put_0(&(outputs_1), _S46);
    VectorOutputs_put_2(&(outputs_1), cascade_bias_0(nDotL_4, biasScale_5));
    var _S47 : vec2<f32> = cascade_depth_slope_0(lightSpace_7, n_5);
    VectorOutputs_put_4(&(outputs_1), _S47 * vec2<f32>(1.0f, fullscreen_ndc_uv_y_sign_0()));
    VectorOutputs_put_2(&(outputs_1), cascade_cone_reach_0(lightSpace_7));
    VectorOutputs_put_4(&(outputs_1), light_rows_0(_S47));
    VectorOutputs_put_2(&(outputs_1), cascade_visibility_1(lightSpace_7, hit_6, n_5, nDotL_4, biasScale_5, texel_6, radius_6, sunTan_3));
    var map_3 : ScaledMap_0 = ScaledMap_x24init_0(lightSpace_7, biasScale_5, texel_6);
    VectorOutputs_put_0(&(outputs_1), u32(find_cascade_0(map_3, world_0, viewDepth_4, splits_4, count_4).cascade_4 + i32(1)));
    VectorOutputs_put_2(&(outputs_1), cascade_fade_0(viewDepth_4, splits_4, _S45, count_4));
    VectorOutputs_put_2(&(outputs_1), cascaded_visibility_0(map_3, world_0, viewDepth_4, splits_4, count_4, n_5, nDotL_4, radius_6, sunTan_3));
    return;
}

