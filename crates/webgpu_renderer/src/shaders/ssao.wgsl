@binding(0) @group(0) var depthTex_0 : texture_depth_2d;

struct _MatrixStorage_float4x4_ColMajorstd140_0
{
    @align(16) data_0 : array<vec4<f32>, i32(4)>,
};

struct SsaoUniforms_std140_0
{
    @align(16) proj_0 : _MatrixStorage_float4x4_ColMajorstd140_0,
    @align(16) inv_proj_0 : _MatrixStorage_float4x4_ColMajorstd140_0,
    @align(16) params_0 : vec4<f32>,
    @align(16) sun_0 : vec4<f32>,
};

@binding(1) @group(0) var<uniform> u_0 : SsaoUniforms_std140_0;
@binding(2) @group(0) var aoTex_0 : texture_2d<f32>;

@binding(3) @group(0) var wayTex_0 : texture_2d<f32>;

struct ViewDepth_0
{
     size_0 : vec2<i32>,
};

fn outside_0( texel_0 : vec2<i32>,  size_1 : vec2<i32>) -> bool
{
    var _S1 : bool;
    if((any(((texel_0 < vec2<i32>(i32(0)))))))
    {
        _S1 = true;
    }
    else
    {
        _S1 = (any(((texel_0 >= size_1))));
    }
    return _S1;
}

fn load_depth_0( texel_1 : vec2<i32>) -> f32
{
    var _S2 : vec3<i32> = vec3<i32>(texel_1, i32(0));
    return (textureLoad((depthTex_0), ((_S2)).xy, ((_S2)).z));
}

fn depth_or_none_0( texel_2 : vec2<i32>,  size_2 : vec2<i32>) -> f32
{
    var _S3 : f32;
    if(outside_0(texel_2, size_2))
    {
        _S3 = 1.0e+06f;
    }
    else
    {
        _S3 = load_depth_0(texel_2);
    }
    return _S3;
}

fn ViewDepth_depth_0( this_0 : ViewDepth_0,  texel_3 : vec2<i32>) -> f32
{
    return depth_or_none_0(texel_3, this_0.size_0);
}

fn gtao_slope_0( before_0 : vec2<f32>,  center_0 : f32,  after_0 : vec2<f32>,  tolerance_0 : f32) -> f32
{
    var _S4 : f32 = before_0.x;
    var behind_0 : f32 = abs(2.0f * _S4 - before_0.y - center_0);
    var _S5 : f32 = after_0.x;
    var ahead_0 : f32 = abs(2.0f * _S5 - after_0.y - center_0);
    if(((min(behind_0, ahead_0)) > tolerance_0))
    {
        return 0.0f;
    }
    var _S6 : f32;
    if((ahead_0 < behind_0))
    {
        _S6 = _S5 - center_0;
    }
    else
    {
        _S6 = center_0 - _S4;
    }
    return _S6;
}

fn gtao_depth_slope_0( texels_0 : ViewDepth_0,  texel_4 : vec2<i32>,  step_0 : vec2<i32>,  depth_0 : f32,  tolerance_1 : f32) -> f32
{
    var _S7 : vec2<i32> = vec2<i32>(i32(2)) * step_0;
    return gtao_slope_0(vec2<f32>(ViewDepth_depth_0(texels_0, texel_4 - step_0), ViewDepth_depth_0(texels_0, texel_4 - _S7)), depth_0, vec2<f32>(ViewDepth_depth_0(texels_0, texel_4 + step_0), ViewDepth_depth_0(texels_0, texel_4 + _S7)), tolerance_1);
}

struct SsaoOut_0
{
    @location(0) occlusion_0 : vec4<f32>,
    @location(1) way_0 : vec4<f32>,
};

fn load_occlusion_0( texel_5 : vec2<i32>) -> vec4<f32>
{
    var _S8 : vec3<i32> = vec3<i32>(texel_5, i32(0));
    return (textureLoad((aoTex_0), ((_S8)).xy, ((_S8)).z));
}

fn nearness_or_none_0( texel_6 : vec2<i32>,  size_3 : vec2<i32>) -> f32
{
    var _S9 : f32;
    if(outside_0(texel_6, size_3))
    {
        _S9 = 1.0e+06f;
    }
    else
    {
        _S9 = load_occlusion_0(texel_6).y;
    }
    return _S9;
}

fn nearness_slope_0( texel_7 : vec2<i32>,  step_1 : vec2<i32>,  size_4 : vec2<i32>,  nearness_0 : f32) -> f32
{
    var _S10 : vec2<i32> = vec2<i32>(i32(2)) * step_1;
    return gtao_slope_0(vec2<f32>(nearness_or_none_0(texel_7 - step_1, size_4), nearness_or_none_0(texel_7 - _S10, size_4)), nearness_0, vec2<f32>(nearness_or_none_0(texel_7 + step_1, size_4), nearness_or_none_0(texel_7 + _S10, size_4)), 0.0099999997764825821f * nearness_0);
}

fn gtao_blur_weight_0( offset_0 : vec2<i32>) -> f32
{
    var share_0 : vec2<f32> = select(vec2<f32>(1.0f), vec2<f32>(0.5f), (abs(offset_0)) == vec2<i32>(i32(2)));
    return share_0.x * share_0.y;
}

fn gtao_same_surface_0( nearness_1 : f32,  expected_0 : f32) -> f32
{
    var strayed_0 : f32 = (nearness_1 / max(expected_0, 1.00000001168609742e-07f) - 1.0f) / 0.0099999997764825821f;
    return 1.0f / (1.0f + strayed_0 * strayed_0);
}

fn HiddenWayTexels_way_0( texel_8 : vec2<i32>) -> vec3<f32>
{
    var _S11 : vec3<i32> = vec3<i32>(texel_8, i32(0));
    return (textureLoad((wayTex_0), ((_S11)).xy, ((_S11)).z)).xyz;
}

fn blur_at_0( texel_9 : vec2<i32>) -> SsaoOut_0
{
    var w_0 : u32;
    var h_0 : u32;
    {var dim = textureDimensions((aoTex_0));((w_0)) = dim.x;((h_0)) = dim.y;};
    var size_5 : vec2<i32> = vec2<i32>(i32(w_0), i32(h_0));
    var nearness_2 : f32 = load_occlusion_0(texel_9).y;
    var _S12 : vec2<f32> = vec2<f32>(nearness_slope_0(texel_9, vec2<i32>(i32(1), i32(0)), size_5, nearness_2), nearness_slope_0(texel_9, vec2<i32>(i32(0), i32(1)), size_5, nearness_2));
    var _S13 : vec2<f32> = vec2<f32>(0.0f);
    var _S14 : vec3<f32> = vec3<f32>(0.0f);
    var y_0 : i32 = i32(-2);
    var total_0 : vec2<f32> = _S13;
    var weights_0 : vec2<f32> = _S13;
    var way_1 : vec3<f32> = _S14;
    loop
    {
        if((y_0 <= i32(2)))
        {
        }
        else
        {
            break;
        }
        var x_0 : i32 = i32(-2);
        var total_1 : vec2<f32> = total_0;
        var weights_1 : vec2<f32> = weights_0;
        var way_2 : vec3<f32> = way_1;
        loop
        {
            if((x_0 <= i32(2)))
            {
            }
            else
            {
                break;
            }
            var offset_1 : vec2<i32> = vec2<i32>(x_0, y_0);
            var _S15 : vec2<i32> = texel_9 + offset_1;
            if(outside_0(_S15, size_5))
            {
                x_0 = x_0 + i32(1);
                continue;
            }
            var other_0 : vec4<f32> = load_occlusion_0(_S15);
            var weight_0 : vec2<f32> = vec2<f32>((gtao_blur_weight_0(offset_1) * gtao_same_surface_0(other_0.y, nearness_2 + dot(_S12, vec2<f32>(offset_1))))) * vec2<f32>(1.0f, other_0.w);
            var weights_2 : vec2<f32> = weights_1 + weight_0;
            var way_3 : vec3<f32> = way_2 + vec3<f32>(weight_0.x) * HiddenWayTexels_way_0(_S15);
            total_1 = total_1 + weight_0 * other_0.xz;
            weights_1 = weights_2;
            way_2 = way_3;
            x_0 = x_0 + i32(1);
        }
        y_0 = y_0 + i32(1);
        total_0 = total_1;
        weights_0 = weights_1;
        way_1 = way_2;
    }
    var _S16 : f32 = weights_0.y;
    var lit_0 : f32;
    if((_S16 > 0.0f))
    {
        lit_0 = total_0.y / _S16;
    }
    else
    {
        lit_0 = 1.0f;
    }
    var blurred_0 : SsaoOut_0;
    var _S17 : f32 = weights_0.x;
    blurred_0.occlusion_0 = vec4<f32>(total_0.x / _S17, nearness_2, lit_0, 1.0f);
    blurred_0.way_0 = vec4<f32>(way_1 / vec3<f32>(_S17), nearness_2);
    return blurred_0;
}

fn NoHiddenWay_way_0( texel_10 : vec2<i32>) -> vec3<f32>
{
    return vec3<f32>(0.0f);
}

fn blur_at_1( texel_11 : vec2<i32>) -> SsaoOut_0
{
    var w_1 : u32;
    var h_1 : u32;
    {var dim = textureDimensions((aoTex_0));((w_1)) = dim.x;((h_1)) = dim.y;};
    var size_6 : vec2<i32> = vec2<i32>(i32(w_1), i32(h_1));
    var nearness_3 : f32 = load_occlusion_0(texel_11).y;
    var _S18 : vec2<f32> = vec2<f32>(nearness_slope_0(texel_11, vec2<i32>(i32(1), i32(0)), size_6, nearness_3), nearness_slope_0(texel_11, vec2<i32>(i32(0), i32(1)), size_6, nearness_3));
    var _S19 : vec2<f32> = vec2<f32>(0.0f);
    var _S20 : vec3<f32> = vec3<f32>(0.0f);
    var y_1 : i32 = i32(-2);
    var total_2 : vec2<f32> = _S19;
    var weights_3 : vec2<f32> = _S19;
    var way_4 : vec3<f32> = _S20;
    loop
    {
        if((y_1 <= i32(2)))
        {
        }
        else
        {
            break;
        }
        var x_1 : i32 = i32(-2);
        var total_3 : vec2<f32> = total_2;
        var weights_4 : vec2<f32> = weights_3;
        var way_5 : vec3<f32> = way_4;
        loop
        {
            if((x_1 <= i32(2)))
            {
            }
            else
            {
                break;
            }
            var offset_2 : vec2<i32> = vec2<i32>(x_1, y_1);
            var _S21 : vec2<i32> = texel_11 + offset_2;
            if(outside_0(_S21, size_6))
            {
                x_1 = x_1 + i32(1);
                continue;
            }
            var other_1 : vec4<f32> = load_occlusion_0(_S21);
            var weight_1 : vec2<f32> = vec2<f32>((gtao_blur_weight_0(offset_2) * gtao_same_surface_0(other_1.y, nearness_3 + dot(_S18, vec2<f32>(offset_2))))) * vec2<f32>(1.0f, other_1.w);
            var weights_5 : vec2<f32> = weights_4 + weight_1;
            var way_6 : vec3<f32> = way_5 + vec3<f32>(weight_1.x) * NoHiddenWay_way_0(_S21);
            total_3 = total_3 + weight_1 * other_1.xz;
            weights_4 = weights_5;
            way_5 = way_6;
            x_1 = x_1 + i32(1);
        }
        y_1 = y_1 + i32(1);
        total_2 = total_3;
        weights_3 = weights_4;
        way_4 = way_5;
    }
    var _S22 : f32 = weights_3.y;
    var lit_1 : f32;
    if((_S22 > 0.0f))
    {
        lit_1 = total_2.y / _S22;
    }
    else
    {
        lit_1 = 1.0f;
    }
    var blurred_1 : SsaoOut_0;
    var _S23 : f32 = weights_3.x;
    blurred_1.occlusion_0 = vec4<f32>(total_2.x / _S23, nearness_3, lit_1, 1.0f);
    blurred_1.way_0 = vec4<f32>(way_4 / vec3<f32>(_S23), nearness_3);
    return blurred_1;
}

struct ContactWalk_0
{
     size_7 : vec2<i32>,
     start_0 : vec3<f32>,
     walk_0 : vec3<f32>,
};

fn fullscreen_ndc_to_uv_0( ndc_0 : vec2<f32>) -> vec2<f32>
{
    return vec2<f32>(ndc_0.x * 0.5f + 0.5f, 0.5f - ndc_0.y * 0.5f);
}

fn fullscreen_uv_to_ndc_0( uv_0 : vec2<f32>) -> vec2<f32>
{
    return vec2<f32>(uv_0.x * 2.0f - 1.0f, 1.0f - uv_0.y * 2.0f);
}

fn view_pos_at_0( texel_12 : vec2<i32>,  size_8 : vec2<i32>,  depth_1 : f32) -> vec3<f32>
{
    var v_0 : vec4<f32> = (((vec4<f32>(fullscreen_uv_to_ndc_0((vec2<f32>(texel_12) + vec2<f32>(0.5f)) / vec2<f32>(size_8)), depth_1, 1.0f)) * (mat4x4<f32>(u_0.inv_proj_0.data_0[i32(0)][i32(0)], u_0.inv_proj_0.data_0[i32(1)][i32(0)], u_0.inv_proj_0.data_0[i32(2)][i32(0)], u_0.inv_proj_0.data_0[i32(3)][i32(0)], u_0.inv_proj_0.data_0[i32(0)][i32(1)], u_0.inv_proj_0.data_0[i32(1)][i32(1)], u_0.inv_proj_0.data_0[i32(2)][i32(1)], u_0.inv_proj_0.data_0[i32(3)][i32(1)], u_0.inv_proj_0.data_0[i32(0)][i32(2)], u_0.inv_proj_0.data_0[i32(1)][i32(2)], u_0.inv_proj_0.data_0[i32(2)][i32(2)], u_0.inv_proj_0.data_0[i32(3)][i32(2)], u_0.inv_proj_0.data_0[i32(0)][i32(3)], u_0.inv_proj_0.data_0[i32(1)][i32(3)], u_0.inv_proj_0.data_0[i32(2)][i32(3)], u_0.inv_proj_0.data_0[i32(3)][i32(3)]))));
    return v_0.xyz / vec3<f32>(v_0.w);
}

fn ContactWalk_buried_0( this_1 : ContactWalk_0,  along_0 : f32) -> f32
{
    var at_0 : vec3<f32> = this_1.start_0 + this_1.walk_0 * vec3<f32>(along_0);
    var clip_0 : vec4<f32> = (((vec4<f32>(at_0, 1.0f)) * (mat4x4<f32>(u_0.proj_0.data_0[i32(0)][i32(0)], u_0.proj_0.data_0[i32(1)][i32(0)], u_0.proj_0.data_0[i32(2)][i32(0)], u_0.proj_0.data_0[i32(3)][i32(0)], u_0.proj_0.data_0[i32(0)][i32(1)], u_0.proj_0.data_0[i32(1)][i32(1)], u_0.proj_0.data_0[i32(2)][i32(1)], u_0.proj_0.data_0[i32(3)][i32(1)], u_0.proj_0.data_0[i32(0)][i32(2)], u_0.proj_0.data_0[i32(1)][i32(2)], u_0.proj_0.data_0[i32(2)][i32(2)], u_0.proj_0.data_0[i32(3)][i32(2)], u_0.proj_0.data_0[i32(0)][i32(3)], u_0.proj_0.data_0[i32(1)][i32(3)], u_0.proj_0.data_0[i32(2)][i32(3)], u_0.proj_0.data_0[i32(3)][i32(3)]))));
    var _S24 : f32 = clip_0.w;
    if((_S24 <= 0.0f))
    {
        return -1.0f;
    }
    var _S25 : vec2<i32> = vec2<i32>(floor(fullscreen_ndc_to_uv_0(clip_0.xy / vec2<f32>(_S24)) * vec2<f32>(this_1.size_7)));
    if(outside_0(_S25, this_1.size_7))
    {
        return -1.0f;
    }
    var depth_2 : f32 = load_depth_0(_S25);
    var _S26 : f32;
    if((depth_2 <= 0.0f))
    {
        _S26 = -1.0f;
    }
    else
    {
        _S26 = view_pos_at_0(_S25, this_1.size_7, depth_2).z - at_0.z;
    }
    return _S26;
}

fn contact_hidden_0( buried_0 : f32,  reach_0 : f32,  along_1 : f32) -> f32
{
    var _S27 : bool;
    if((buried_0 <= 0.0f))
    {
        _S27 = true;
    }
    else
    {
        _S27 = (buried_0 >= (0.25f * reach_0));
    }
    if(_S27)
    {
        return 0.0f;
    }
    return saturate((1.0f - along_1) / 0.30000001192092896f);
}

fn contact_visibility_0( depth_3 : ContactWalk_0,  reach_1 : f32,  shift_0 : f32) -> f32
{
    var hidden_0 : f32 = 0.0f;
    var i_0 : i32 = i32(0);
    loop
    {
        if((i_0 < i32(12)))
        {
        }
        else
        {
            break;
        }
        var _S28 : i32 = i_0 + i32(1);
        var along_2 : f32 = (f32(_S28) - shift_0) / 12.0f;
        var _S29 : f32 = max(hidden_0, contact_hidden_0(ContactWalk_buried_0(depth_3, along_2), reach_1, along_2));
        hidden_0 = _S29;
        i_0 = _S28;
    }
    return 1.0f - hidden_0;
}

struct GtaoWalk_0
{
     raised_0 : f32,
     left_0 : f32,
     share_1 : f32,
     hidden_1 : f32,
     fronts_0 : vec2<f32>,
     unders_0 : vec2<f32>,
     open_0 : f32,
     way_7 : vec2<f32>,
};

struct DepthSide_0
{
     texel_13 : vec2<i32>,
     size_9 : vec2<i32>,
     along_3 : vec2<f32>,
     p_0 : vec3<f32>,
     n_0 : vec3<f32>,
     v_1 : vec3<f32>,
};

fn gtao_horizon_0( normal_0 : vec2<f32>,  rise_0 : f32) -> f32
{
    var _S30 : f32 = max(length(normal_0), 9.99999997475242708e-07f);
    var facing_0 : vec2<f32> = normal_0 / vec2<f32>(_S30);
    var sine_0 : f32 = saturate(rise_0 / _S30);
    return facing_0.x * sine_0 - facing_0.y * sqrt(1.0f - sine_0 * sine_0);
}

fn gtao_arc_0( x_2 : f32) -> f32
{
    var a_0 : f32 = abs(x_2);
    var rest_0 : f32 = 1.0f - a_0;
    var arc_0 : f32 = rest_0 * sqrt(rest_0) * (1.5707963705062866f + a_0 * (0.35595250129699707f + a_0 * (0.011464400216937065f * a_0 - 0.052162598818540573f)));
    var _S31 : f32;
    if((x_2 < 0.0f))
    {
        _S31 = 3.1415927410125732f - arc_0;
    }
    else
    {
        _S31 = arc_0;
    }
    return _S31;
}

fn gtao_visible_0( normal_1 : vec2<f32>,  horizon_0 : f32) -> f32
{
    var h_2 : f32 = clamp(horizon_0, -1.0f, 1.0f);
    return 0.5f * (normal_1.x * (1.0f - h_2 * h_2) + normal_1.y * gtao_arc_0(h_2));
}

fn gtao_walk_0( normal_2 : vec2<f32>) -> GtaoWalk_0
{
    var walk_1 : GtaoWalk_0;
    walk_1.raised_0 = 0.0f;
    var _S32 : f32 = gtao_horizon_0(normal_2, 0.0f);
    walk_1.open_0 = _S32;
    var _S33 : vec2<f32> = vec2<f32>(0.0f);
    walk_1.way_7 = _S33;
    walk_1.left_0 = gtao_visible_0(normal_2, _S32);
    walk_1.share_1 = 1.0f;
    walk_1.hidden_1 = 0.0f;
    walk_1.fronts_0 = vec2<f32>(-1.0f);
    walk_1.unders_0 = _S33;
    return walk_1;
}

fn gtao_jumps_0( walk_2 : GtaoWalk_0,  rise_1 : vec4<f32>) -> bool
{
    var _S34 : bool;
    if(((rise_1.x) > (walk_2.raised_0)))
    {
        _S34 = ((walk_2.share_1 - rise_1.y) > 0.30000001192092896f);
    }
    else
    {
        _S34 = false;
    }
    return _S34;
}

fn gtao_left_0( walk_3 : GtaoWalk_0,  normal_3 : vec2<f32>,  front_0 : f32) -> f32
{
    return min(walk_3.left_0, gtao_visible_0(normal_3, max(gtao_horizon_0(normal_3, walk_3.raised_0), front_0)));
}

fn gtao_visible_way_0( normal_4 : vec2<f32>,  horizon_1 : f32) -> vec2<f32>
{
    var h_3 : f32 = clamp(horizon_1, -1.0f, 1.0f);
    var _S35 : f32 = h_3 * h_3;
    var across_0 : f32 = sqrt(1.0f - _S35);
    var mixed_0 : f32 = across_0 * across_0 * across_0;
    var cubed_0 : f32 = _S35 * h_3;
    var _S36 : f32 = normal_4.x;
    var _S37 : f32 = normal_4.y;
    return vec2<f32>(_S36 * (1.0f - cubed_0) + _S37 * mixed_0, _S36 * mixed_0 + _S37 * (2.0f - 3.0f * h_3 + cubed_0)) / vec2<f32>(3.0f);
}

fn gtao_step_0( walk_4 : GtaoWalk_0,  normal_5 : vec2<f32>,  rise_2 : vec4<f32>) -> GtaoWalk_0
{
    var next_0 : GtaoWalk_0 = walk_4;
    var _S38 : f32 = max(walk_4.raised_0, rise_2.x);
    next_0.raised_0 = _S38;
    var _S39 : f32 = rise_2.y;
    next_0.share_1 = _S39;
    var _S40 : f32 = min(0.5f * (max(walk_4.share_1, _S39) + _S39), 2.0f * _S39);
    var over_0 : f32 = gtao_left_0(next_0, normal_5, -1.0f);
    var _S41 : f32 = rise_2.z;
    var _S42 : f32 = walk_4.fronts_0.x;
    var _S43 : f32 = min(_S41, min(_S42, walk_4.fronts_0.y));
    var _S44 : f32 = gtao_left_0(next_0, normal_5, _S43);
    next_0.left_0 = _S44;
    var _S45 : f32 = rise_2.w;
    var _S46 : f32 = walk_4.unders_0.x;
    var _S47 : f32 = max(_S45, max(_S46, walk_4.unders_0.y));
    next_0.hidden_1 = next_0.hidden_1 + ((walk_4.left_0 - over_0) * _S40 + (over_0 - _S44) * _S47);
    var _S48 : f32 = max(walk_4.open_0, gtao_horizon_0(normal_5, _S38));
    var _S49 : f32 = max(_S48, _S43);
    next_0.open_0 = _S49;
    var over_way_0 : vec2<f32> = gtao_visible_way_0(normal_5, _S48);
    next_0.way_7 = next_0.way_7 + ((gtao_visible_way_0(normal_5, walk_4.open_0) - over_way_0) * vec2<f32>(_S40) + (over_way_0 - gtao_visible_way_0(normal_5, _S49)) * vec2<f32>(_S47));
    next_0.fronts_0 = vec2<f32>(_S41, _S42);
    next_0.unders_0 = vec2<f32>(_S45, _S46);
    return next_0;
}

fn gtao_falloff_0( distance_0 : f32,  radius_0 : f32) -> f32
{
    return saturate((radius_0 - distance_0) / (radius_0 * 0.61500000953674316f));
}

fn gtao_rise_0( offset_3 : vec3<f32>,  normal_6 : vec3<f32>,  to_eye_0 : vec3<f32>,  radius_1 : f32) -> vec4<f32>
{
    var distance_1 : f32 = length(offset_3);
    var _S50 : f32 = dot(offset_3, normal_6);
    var cosines_0 : vec2<f32> = vec2<f32>(_S50, dot(offset_3, to_eye_0)) / vec2<f32>(max(distance_1, 9.99999997475242708e-07f));
    var _S51 : f32 = cosines_0.x;
    return vec4<f32>(_S51, gtao_falloff_0(distance_1, radius_1), mix(-1.0f, cosines_0.y, saturate(_S51 / 0.10000000149011612f)), gtao_falloff_0(_S50, radius_1) * gtao_falloff_0(distance_1, 3.0f * radius_1));
}

fn DepthSide_rise_0( this_2 : DepthSide_0,  distance_2 : f32) -> vec4<f32>
{
    var _S52 : vec2<i32> = vec2<i32>(floor(vec2<f32>(this_2.texel_13) + vec2<f32>(0.5f) + this_2.along_3 * vec2<f32>(distance_2)));
    if(outside_0(_S52, this_2.size_9))
    {
        return vec4<f32>(0.0f, 0.0f, -1.0f, 0.0f);
    }
    var depth_4 : f32 = load_depth_0(_S52);
    if((depth_4 <= 0.0f))
    {
        return vec4<f32>(0.0f, 0.0f, -1.0f, 0.0f);
    }
    return gtao_rise_0(view_pos_at_0(_S52, this_2.size_9, depth_4) - this_2.p_0, this_2.n_0, this_2.v_1, u_0.params_0.x);
}

fn gtao_walked_0( side_0 : DepthSide_0,  normal_7 : vec2<f32>,  reach_2 : f32,  shift_1 : f32) -> GtaoWalk_0
{
    var _S53 : GtaoWalk_0 = gtao_walk_0(normal_7);
    const _S54 : vec4<f32> = vec4<f32>(0.0f, 1.0f, -1.0f, 0.0f);
    var beyond_0 : f32 = 0.0f;
    var at_1 : f32 = 0.0f;
    var walk_5 : GtaoWalk_0 = _S53;
    var ahead_1 : vec4<f32> = _S54;
    var i_1 : i32 = i32(0);
    var steps_0 : i32 = i32(0);
    loop
    {
        if((i_1 < i32(8)))
        {
        }
        else
        {
            break;
        }
        var search_0 : bool;
        if(((beyond_0 - at_1) > 1.5f))
        {
            search_0 = gtao_jumps_0(walk_5, ahead_1);
        }
        else
        {
            search_0 = false;
        }
        var _S55 : f32 = 0.5f * (at_1 + beyond_0);
        var distance_3 : f32;
        var at_2 : f32;
        var walk_6 : GtaoWalk_0;
        if(!search_0)
        {
            var _S56 : GtaoWalk_0 = gtao_step_0(walk_5, normal_7, ahead_1);
            var _S57 : f32 = f32(steps_0);
            var t_0 : f32 = (_S57 + shift_1) / 8.0f;
            var _S58 : i32 = steps_0 + i32(1);
            distance_3 = max(reach_2 * t_0 * sqrt(t_0), _S57 + 1.0f);
            walk_6 = _S56;
            at_2 = beyond_0;
            steps_0 = _S58;
        }
        else
        {
            distance_3 = _S55;
            walk_6 = walk_5;
            at_2 = at_1;
        }
        var rise_3 : vec4<f32> = DepthSide_rise_0(side_0, distance_3);
        var _S59 : bool;
        if(search_0)
        {
            _S59 = !gtao_jumps_0(walk_6, rise_3);
        }
        else
        {
            _S59 = false;
        }
        if(_S59)
        {
            var _S60 : GtaoWalk_0 = gtao_step_0(walk_6, normal_7, rise_3);
            at_1 = distance_3;
            walk_5 = _S60;
        }
        else
        {
            beyond_0 = distance_3;
            at_1 = at_2;
            walk_5 = walk_6;
            ahead_1 = rise_3;
        }
        i_1 = i_1 + i32(1);
    }
    return gtao_step_0(walk_5, normal_7, ahead_1);
}

fn ViewDepth_position_0( this_3 : ViewDepth_0,  texel_14 : vec2<i32>,  depth_5 : f32) -> vec3<f32>
{
    return view_pos_at_0(texel_14, this_3.size_0, depth_5);
}

fn gtao_normal_0( texels_1 : ViewDepth_0,  texel_15 : vec2<i32>,  depth_6 : f32,  nearness_4 : f32,  p_1 : vec3<f32>,  eye_0 : vec3<f32>) -> vec3<f32>
{
    const right_0 : vec2<i32> = vec2<i32>(i32(1), i32(0));
    const down_0 : vec2<i32> = vec2<i32>(i32(0), i32(1));
    var tolerance_2 : f32 = 0.0099999997764825821f * nearness_4;
    var n_1 : vec3<f32> = normalize(cross(ViewDepth_position_0(texels_1, texel_15 + right_0, depth_6 + gtao_depth_slope_0(texels_1, texel_15, right_0, depth_6, tolerance_2)) - p_1, ViewDepth_position_0(texels_1, texel_15 + down_0, depth_6 + gtao_depth_slope_0(texels_1, texel_15, down_0, depth_6, tolerance_2)) - p_1));
    var _S61 : vec3<f32>;
    if(((dot(n_1, p_1 - eye_0)) > 0.0f))
    {
        _S61 = - n_1;
    }
    else
    {
        _S61 = n_1;
    }
    return _S61;
}

struct FullscreenVsOut_0
{
    @builtin(position) svPosition_0 : vec4<f32>,
    @location(0) uv_1 : vec2<f32>,
};

fn fullscreen_vs_0( vid_0 : u32) -> FullscreenVsOut_0
{
    var x_3 : f32 = f32(vid_0 / u32(2)) * 4.0f - 1.0f;
    var y_2 : f32 = f32(vid_0 % u32(2)) * 4.0f - 1.0f;
    var o_0 : FullscreenVsOut_0;
    o_0.svPosition_0 = vec4<f32>(x_3, y_2, 0.0f, 1.0f);
    o_0.uv_1 = vec2<f32>((x_3 + 1.0f) * 0.5f, 1.0f - (y_2 + 1.0f) * 0.5f);
    return o_0;
}

@vertex
fn vs_main(@builtin(vertex_index) vid_1 : u32) -> FullscreenVsOut_0
{
    return fullscreen_vs_0(vid_1);
}

fn depth_size_0() -> vec2<i32>
{
    var w_2 : u32;
    var h_4 : u32;
    {var dim = textureDimensions((depthTex_0));((w_2)) = dim.x;((h_4)) = dim.y;};
    return vec2<i32>(i32(w_2), i32(h_4));
}

fn gtao_site_0( texel_16 : vec2<i32>,  last_0 : vec2<i32>) -> vec2<i32>
{
    return min(vec2<i32>(i32(2)) * texel_16 + vec2<i32>(i32(1)), last_0);
}

fn gtao_nearness_0( depth_7 : f32,  infinity_0 : f32) -> f32
{
    return max(depth_7 - infinity_0, 1.00000001168609742e-07f);
}

fn screen_radius_0( p_2 : vec3<f32>,  axis_0 : vec3<f32>,  size_10 : vec2<i32>) -> vec2<f32>
{
    var from_0 : vec4<f32> = (((vec4<f32>(p_2, 1.0f)) * (mat4x4<f32>(u_0.proj_0.data_0[i32(0)][i32(0)], u_0.proj_0.data_0[i32(1)][i32(0)], u_0.proj_0.data_0[i32(2)][i32(0)], u_0.proj_0.data_0[i32(3)][i32(0)], u_0.proj_0.data_0[i32(0)][i32(1)], u_0.proj_0.data_0[i32(1)][i32(1)], u_0.proj_0.data_0[i32(2)][i32(1)], u_0.proj_0.data_0[i32(3)][i32(1)], u_0.proj_0.data_0[i32(0)][i32(2)], u_0.proj_0.data_0[i32(1)][i32(2)], u_0.proj_0.data_0[i32(2)][i32(2)], u_0.proj_0.data_0[i32(3)][i32(2)], u_0.proj_0.data_0[i32(0)][i32(3)], u_0.proj_0.data_0[i32(1)][i32(3)], u_0.proj_0.data_0[i32(2)][i32(3)], u_0.proj_0.data_0[i32(3)][i32(3)]))));
    var to_0 : vec4<f32> = (((vec4<f32>(p_2 + axis_0 * vec3<f32>(u_0.params_0.x), 1.0f)) * (mat4x4<f32>(u_0.proj_0.data_0[i32(0)][i32(0)], u_0.proj_0.data_0[i32(1)][i32(0)], u_0.proj_0.data_0[i32(2)][i32(0)], u_0.proj_0.data_0[i32(3)][i32(0)], u_0.proj_0.data_0[i32(0)][i32(1)], u_0.proj_0.data_0[i32(1)][i32(1)], u_0.proj_0.data_0[i32(2)][i32(1)], u_0.proj_0.data_0[i32(3)][i32(1)], u_0.proj_0.data_0[i32(0)][i32(2)], u_0.proj_0.data_0[i32(1)][i32(2)], u_0.proj_0.data_0[i32(2)][i32(2)], u_0.proj_0.data_0[i32(3)][i32(2)], u_0.proj_0.data_0[i32(0)][i32(3)], u_0.proj_0.data_0[i32(1)][i32(3)], u_0.proj_0.data_0[i32(2)][i32(3)], u_0.proj_0.data_0[i32(3)][i32(3)]))));
    return (fullscreen_ndc_to_uv_0(to_0.xy / vec2<f32>(to_0.w)) - fullscreen_ndc_to_uv_0(from_0.xy / vec2<f32>(from_0.w))) * vec2<f32>(size_10);
}

fn bayer_rank_0( pixel_0 : vec2<u32>) -> u32
{
    var y_3 : u32 = ((pixel_0.y) & (u32(7)));
    var v_2 : u32 = ((((pixel_0.x) & (u32(7)))) ^ (y_3));
    return (((((((((((((v_2 & (u32(1)))) << (u32(5)))) | (((((y_3 & (u32(1)))) << (u32(4))))))) | (((((v_2 & (u32(2)))) << (u32(2))))))) | (((((y_3 & (u32(2)))) << (u32(1))))))) | (((((v_2 & (u32(4)))) >> (u32(1))))))) | (((((y_3 & (u32(4)))) >> (u32(2))))));
}

fn gtao_noise_0( pixel_1 : vec2<u32>) -> vec2<f32>
{
    var rank_0 : f32 = f32(((bayer_rank_0(pixel_1)) >> (u32(2))));
    return vec2<f32>((rank_0 + 0.5f) / 16.0f, fract(0.5f + rank_0 * 0.6180340051651001f));
}

struct GtaoSlice_0
{
     tangent_0 : vec3<f32>,
     normal_8 : vec2<f32>,
};

fn gtao_slice_0( to_eye_1 : vec3<f32>,  normal_9 : vec3<f32>,  direction_0 : vec3<f32>) -> GtaoSlice_0
{
    var slice_0 : GtaoSlice_0;
    var _S62 : vec3<f32> = normalize(direction_0 - vec3<f32>(dot(direction_0, to_eye_1)) * to_eye_1);
    slice_0.tangent_0 = _S62;
    slice_0.normal_8 = vec2<f32>(dot(normal_9, to_eye_1), dot(normal_9, _S62));
    return slice_0;
}

fn gtao_end_0( walk_7 : GtaoWalk_0,  normal_10 : vec2<f32>) -> f32
{
    var _S63 : f32 = walk_7.fronts_0.x;
    var two_0 : f32 = gtao_left_0(walk_7, normal_10, min(_S63, walk_7.fronts_0.y));
    var _S64 : f32 = walk_7.unders_0.x;
    return walk_7.hidden_1 + (walk_7.left_0 - two_0) * max(_S64, walk_7.unders_0.y) + 0.5f * (two_0 - gtao_left_0(walk_7, normal_10, _S63)) * _S64;
}

fn gtao_end_way_0( walk_8 : GtaoWalk_0,  normal_11 : vec2<f32>) -> vec2<f32>
{
    var _S65 : f32 = walk_8.fronts_0.x;
    var two_1 : vec2<f32> = gtao_visible_way_0(normal_11, max(walk_8.open_0, min(_S65, walk_8.fronts_0.y)));
    var _S66 : f32 = walk_8.unders_0.x;
    return walk_8.way_7 + (gtao_visible_way_0(normal_11, walk_8.open_0) - two_1) * vec2<f32>(max(_S66, walk_8.unders_0.y)) + vec2<f32>(0.5f) * (two_1 - gtao_visible_way_0(normal_11, max(walk_8.open_0, _S65))) * vec2<f32>(_S66);
}

fn contact_0( p_3 : vec3<f32>,  n_2 : vec3<f32>,  pixel_2 : f32,  size_11 : vec2<i32>,  shift_2 : f32) -> f32
{
    if(((u_0.sun_0.w) <= 0.0f))
    {
        return 1.0f;
    }
    var walk_9 : ContactWalk_0;
    walk_9.size_7 = size_11;
    walk_9.start_0 = p_3 + n_2 * vec3<f32>(pixel_2);
    walk_9.walk_0 = u_0.sun_0.xyz * vec3<f32>(u_0.sun_0.w);
    return contact_visibility_0(walk_9, u_0.sun_0.w, shift_2);
}

fn ssao_at_0( half_texel_0 : vec2<i32>) -> SsaoOut_0
{
    var size_12 : vec2<i32> = depth_size_0();
    var texel_17 : vec2<i32> = gtao_site_0(half_texel_0, size_12 - vec2<i32>(i32(1)));
    var depth_8 : f32 = load_depth_0(texel_17);
    var nearness_5 : f32 = gtao_nearness_0(depth_8, - u_0.proj_0.data_0[i32(2)][i32(2)]);
    var found_0 : SsaoOut_0;
    found_0.occlusion_0 = vec4<f32>(1.0f, nearness_5, 1.0f, 1.0f);
    found_0.way_0 = vec4<f32>(0.0f, 0.0f, 0.0f, nearness_5);
    if((depth_8 <= 0.0f))
    {
        return found_0;
    }
    var p_4 : vec3<f32> = view_pos_at_0(texel_17, size_12, depth_8);
    var across_1 : vec2<f32> = screen_radius_0(p_4, vec3<f32>(1.0f, 0.0f, 0.0f), size_12);
    var along_4 : vec2<f32> = screen_radius_0(p_4, vec3<f32>(0.0f, 1.0f, 0.0f), size_12);
    var reach_3 : f32 = length(across_1);
    if((reach_3 < 1.0f))
    {
        return found_0;
    }
    var _S67 : f32 = min(1.0f, 0.5f * f32(size_12.y) / reach_3);
    var around_0 : ViewDepth_0;
    around_0.size_0 = size_12;
    var n_3 : vec3<f32> = gtao_normal_0(around_0, texel_17, depth_8, nearness_5, p_4, vec3<f32>(0.0f));
    var noise_0 : vec2<f32> = gtao_noise_0(vec2<u32>(half_texel_0));
    var turn_0 : f32 = noise_0.x * 3.1415927410125732f;
    var _S68 : f32 = cos(turn_0);
    var _S69 : f32 = sin(turn_0);
    var pixels_0 : vec2<f32> = (vec2<f32>(_S68) * across_1 + vec2<f32>(_S69) * along_4) * vec2<f32>(_S67);
    var pixel_count_0 : f32 = length(pixels_0);
    var v_3 : vec3<f32> = normalize(- p_4);
    var slice_1 : GtaoSlice_0 = gtao_slice_0(v_3, n_3, vec3<f32>(_S68, _S69, 0.0f));
    var other_2 : vec2<f32> = vec2<f32>(slice_1.normal_8.x, - slice_1.normal_8.y);
    var side_1 : DepthSide_0;
    side_1.texel_13 = texel_17;
    side_1.size_9 = size_12;
    var _S70 : vec2<f32> = pixels_0 / vec2<f32>(pixel_count_0);
    side_1.along_3 = _S70;
    side_1.p_0 = p_4;
    side_1.n_0 = n_3;
    side_1.v_1 = v_3;
    var _S71 : f32 = noise_0.y;
    var walk_10 : GtaoWalk_0 = gtao_walked_0(side_1, slice_1.normal_8, pixel_count_0, _S71);
    side_1.along_3 = - _S70;
    var back_0 : GtaoWalk_0 = gtao_walked_0(side_1, other_2, pixel_count_0, _S71);
    var hidden_2 : f32 = gtao_end_0(walk_10, slice_1.normal_8) + gtao_end_0(back_0, other_2);
    var way_8 : vec2<f32> = gtao_end_way_0(walk_10, slice_1.normal_8);
    var back_way_0 : vec2<f32> = gtao_end_way_0(back_0, other_2);
    var _S72 : vec3<f32> = v_3 * vec3<f32>((way_8.x + back_way_0.x)) + slice_1.tangent_0 * vec3<f32>((way_8.y - back_way_0.y));
    found_0.way_0.x = _S72.x;
    found_0.way_0.y = _S72.y;
    found_0.way_0.z = _S72.z;
    found_0.occlusion_0[i32(0)] = saturate(1.0f - hidden_2);
    if(((dot(n_3, u_0.sun_0.xyz)) <= 0.0f))
    {
        found_0.occlusion_0[i32(3)] = 0.0f;
    }
    else
    {
        found_0.occlusion_0[i32(2)] = contact_0(p_4, n_3, u_0.params_0.x / reach_3, size_12, _S71);
    }
    return found_0;
}

struct pixelOutput_0
{
    @location(0) output_0 : vec4<f32>,
};

struct pixelInput_0
{
    @location(0) uv_2 : vec2<f32>,
};

@fragment
fn fs_ssao( _S73 : pixelInput_0, @builtin(position) svPosition_1 : vec4<f32>) -> pixelOutput_0
{
    var _S74 : pixelOutput_0 = pixelOutput_0( ssao_at_0(vec2<i32>(svPosition_1.xy)).occlusion_0 );
    return _S74;
}

struct pixelInput_1
{
    @location(0) uv_3 : vec2<f32>,
};

@fragment
fn fs_ssao_bent( _S75 : pixelInput_1, @builtin(position) svPosition_2 : vec4<f32>) -> SsaoOut_0
{
    return ssao_at_0(vec2<i32>(svPosition_2.xy));
}

struct pixelOutput_1
{
    @location(0) output_1 : vec4<f32>,
};

struct pixelInput_2
{
    @location(0) uv_4 : vec2<f32>,
};

@fragment
fn fs_blur( _S76 : pixelInput_2, @builtin(position) svPosition_3 : vec4<f32>) -> pixelOutput_1
{
    var _S77 : pixelOutput_1 = pixelOutput_1( blur_at_1(vec2<i32>(svPosition_3.xy)).occlusion_0 );
    return _S77;
}

struct pixelInput_3
{
    @location(0) uv_5 : vec2<f32>,
};

@fragment
fn fs_blur_bent( _S78 : pixelInput_3, @builtin(position) svPosition_4 : vec4<f32>) -> SsaoOut_0
{
    return blur_at_0(vec2<i32>(svPosition_4.xy));
}

