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

struct ContactWalk_0
{
     size_3 : vec2<i32>,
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

fn view_pos_at_0( texel_5 : vec2<i32>,  size_4 : vec2<i32>,  depth_1 : f32) -> vec3<f32>
{
    var v_0 : vec4<f32> = (((vec4<f32>(fullscreen_uv_to_ndc_0((vec2<f32>(texel_5) + vec2<f32>(0.5f)) / vec2<f32>(size_4)), depth_1, 1.0f)) * (mat4x4<f32>(u_0.inv_proj_0.data_0[i32(0)][i32(0)], u_0.inv_proj_0.data_0[i32(1)][i32(0)], u_0.inv_proj_0.data_0[i32(2)][i32(0)], u_0.inv_proj_0.data_0[i32(3)][i32(0)], u_0.inv_proj_0.data_0[i32(0)][i32(1)], u_0.inv_proj_0.data_0[i32(1)][i32(1)], u_0.inv_proj_0.data_0[i32(2)][i32(1)], u_0.inv_proj_0.data_0[i32(3)][i32(1)], u_0.inv_proj_0.data_0[i32(0)][i32(2)], u_0.inv_proj_0.data_0[i32(1)][i32(2)], u_0.inv_proj_0.data_0[i32(2)][i32(2)], u_0.inv_proj_0.data_0[i32(3)][i32(2)], u_0.inv_proj_0.data_0[i32(0)][i32(3)], u_0.inv_proj_0.data_0[i32(1)][i32(3)], u_0.inv_proj_0.data_0[i32(2)][i32(3)], u_0.inv_proj_0.data_0[i32(3)][i32(3)]))));
    return v_0.xyz / vec3<f32>(v_0.w);
}

fn ContactWalk_buried_0( this_1 : ContactWalk_0,  along_0 : f32) -> f32
{
    var at_0 : vec3<f32> = this_1.start_0 + this_1.walk_0 * vec3<f32>(along_0);
    var clip_0 : vec4<f32> = (((vec4<f32>(at_0, 1.0f)) * (mat4x4<f32>(u_0.proj_0.data_0[i32(0)][i32(0)], u_0.proj_0.data_0[i32(1)][i32(0)], u_0.proj_0.data_0[i32(2)][i32(0)], u_0.proj_0.data_0[i32(3)][i32(0)], u_0.proj_0.data_0[i32(0)][i32(1)], u_0.proj_0.data_0[i32(1)][i32(1)], u_0.proj_0.data_0[i32(2)][i32(1)], u_0.proj_0.data_0[i32(3)][i32(1)], u_0.proj_0.data_0[i32(0)][i32(2)], u_0.proj_0.data_0[i32(1)][i32(2)], u_0.proj_0.data_0[i32(2)][i32(2)], u_0.proj_0.data_0[i32(3)][i32(2)], u_0.proj_0.data_0[i32(0)][i32(3)], u_0.proj_0.data_0[i32(1)][i32(3)], u_0.proj_0.data_0[i32(2)][i32(3)], u_0.proj_0.data_0[i32(3)][i32(3)]))));
    var _S8 : f32 = clip_0.w;
    if((_S8 <= 0.0f))
    {
        return -1.0f;
    }
    var _S9 : vec2<i32> = vec2<i32>(floor(fullscreen_ndc_to_uv_0(clip_0.xy / vec2<f32>(_S8)) * vec2<f32>(this_1.size_3)));
    if(outside_0(_S9, this_1.size_3))
    {
        return -1.0f;
    }
    var depth_2 : f32 = load_depth_0(_S9);
    var _S10 : f32;
    if((depth_2 <= 0.0f))
    {
        _S10 = -1.0f;
    }
    else
    {
        _S10 = view_pos_at_0(_S9, this_1.size_3, depth_2).z - at_0.z;
    }
    return _S10;
}

fn contact_hidden_0( buried_0 : f32,  reach_0 : f32,  along_1 : f32) -> f32
{
    var _S11 : bool;
    if((buried_0 <= 0.0f))
    {
        _S11 = true;
    }
    else
    {
        _S11 = (buried_0 >= (0.25f * reach_0));
    }
    if(_S11)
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
        var _S12 : i32 = i_0 + i32(1);
        var along_2 : f32 = (f32(_S12) - shift_0) / 12.0f;
        var _S13 : f32 = max(hidden_0, contact_hidden_0(ContactWalk_buried_0(depth_3, along_2), reach_1, along_2));
        hidden_0 = _S13;
        i_0 = _S12;
    }
    return 1.0f - hidden_0;
}

struct DepthSide_0
{
     texel_6 : vec2<i32>,
     size_5 : vec2<i32>,
     along_3 : vec2<f32>,
     p_0 : vec3<f32>,
     n_0 : vec3<f32>,
     v_1 : vec3<f32>,
};

struct GtaoWalk_0
{
     raised_0 : f32,
     left_0 : f32,
     share_0 : f32,
     hidden_1 : f32,
     fronts_0 : vec2<f32>,
     unders_0 : vec2<f32>,
};

fn gtao_horizon_0( normal_0 : vec2<f32>,  rise_0 : f32) -> f32
{
    var _S14 : f32 = max(length(normal_0), 9.99999997475242708e-07f);
    var facing_0 : vec2<f32> = normal_0 / vec2<f32>(_S14);
    var sine_0 : f32 = saturate(rise_0 / _S14);
    return facing_0.x * sine_0 - facing_0.y * sqrt(1.0f - sine_0 * sine_0);
}

fn gtao_arc_0( x_0 : f32) -> f32
{
    var a_0 : f32 = abs(x_0);
    var rest_0 : f32 = 1.0f - a_0;
    var arc_0 : f32 = rest_0 * sqrt(rest_0) * (1.5707963705062866f + a_0 * (0.35595250129699707f + a_0 * (0.011464400216937065f * a_0 - 0.052162598818540573f)));
    var _S15 : f32;
    if((x_0 < 0.0f))
    {
        _S15 = 3.1415927410125732f - arc_0;
    }
    else
    {
        _S15 = arc_0;
    }
    return _S15;
}

fn gtao_visible_0( normal_1 : vec2<f32>,  horizon_0 : f32) -> f32
{
    var h_0 : f32 = clamp(horizon_0, -1.0f, 1.0f);
    return 0.5f * (normal_1.x * (1.0f - h_0 * h_0) + normal_1.y * gtao_arc_0(h_0));
}

fn gtao_walk_0( normal_2 : vec2<f32>) -> GtaoWalk_0
{
    var walk_1 : GtaoWalk_0;
    walk_1.raised_0 = 0.0f;
    walk_1.left_0 = gtao_visible_0(normal_2, gtao_horizon_0(normal_2, 0.0f));
    walk_1.share_0 = 1.0f;
    walk_1.hidden_1 = 0.0f;
    walk_1.fronts_0 = vec2<f32>(-1.0f);
    walk_1.unders_0 = vec2<f32>(0.0f);
    return walk_1;
}

fn gtao_jumps_0( walk_2 : GtaoWalk_0,  rise_1 : vec4<f32>) -> bool
{
    var _S16 : bool;
    if(((rise_1.x) > (walk_2.raised_0)))
    {
        _S16 = ((walk_2.share_0 - rise_1.y) > 0.30000001192092896f);
    }
    else
    {
        _S16 = false;
    }
    return _S16;
}

fn gtao_left_0( walk_3 : GtaoWalk_0,  normal_3 : vec2<f32>,  front_0 : f32) -> f32
{
    return min(walk_3.left_0, gtao_visible_0(normal_3, max(gtao_horizon_0(normal_3, walk_3.raised_0), front_0)));
}

fn gtao_step_0( walk_4 : GtaoWalk_0,  normal_4 : vec2<f32>,  rise_2 : vec4<f32>) -> GtaoWalk_0
{
    var next_0 : GtaoWalk_0 = walk_4;
    next_0.raised_0 = max(walk_4.raised_0, rise_2.x);
    var _S17 : f32 = rise_2.y;
    next_0.share_0 = _S17;
    var _S18 : f32 = min(0.5f * (max(walk_4.share_0, _S17) + _S17), 2.0f * _S17);
    var over_0 : f32 = gtao_left_0(next_0, normal_4, -1.0f);
    var _S19 : f32 = rise_2.z;
    var _S20 : f32 = walk_4.fronts_0.x;
    var _S21 : f32 = gtao_left_0(next_0, normal_4, min(_S19, min(_S20, walk_4.fronts_0.y)));
    next_0.left_0 = _S21;
    var _S22 : f32 = rise_2.w;
    var _S23 : f32 = walk_4.unders_0.x;
    next_0.hidden_1 = next_0.hidden_1 + ((walk_4.left_0 - over_0) * _S18 + (over_0 - _S21) * max(_S22, max(_S23, walk_4.unders_0.y)));
    next_0.fronts_0 = vec2<f32>(_S19, _S20);
    next_0.unders_0 = vec2<f32>(_S22, _S23);
    return next_0;
}

fn gtao_falloff_0( distance_0 : f32,  radius_0 : f32) -> f32
{
    return saturate((radius_0 - distance_0) / (radius_0 * 0.61500000953674316f));
}

fn gtao_rise_0( offset_0 : vec3<f32>,  normal_5 : vec3<f32>,  to_eye_0 : vec3<f32>,  radius_1 : f32) -> vec4<f32>
{
    var distance_1 : f32 = length(offset_0);
    var _S24 : f32 = dot(offset_0, normal_5);
    var cosines_0 : vec2<f32> = vec2<f32>(_S24, dot(offset_0, to_eye_0)) / vec2<f32>(max(distance_1, 9.99999997475242708e-07f));
    var _S25 : f32 = cosines_0.x;
    return vec4<f32>(_S25, gtao_falloff_0(distance_1, radius_1), mix(-1.0f, cosines_0.y, saturate(_S25 / 0.10000000149011612f)), gtao_falloff_0(_S24, radius_1) * gtao_falloff_0(distance_1, 3.0f * radius_1));
}

fn DepthSide_rise_0( this_2 : DepthSide_0,  distance_2 : f32) -> vec4<f32>
{
    var _S26 : vec2<i32> = vec2<i32>(floor(vec2<f32>(this_2.texel_6) + vec2<f32>(0.5f) + this_2.along_3 * vec2<f32>(distance_2)));
    if(outside_0(_S26, this_2.size_5))
    {
        return vec4<f32>(0.0f, 0.0f, -1.0f, 0.0f);
    }
    var depth_4 : f32 = load_depth_0(_S26);
    if((depth_4 <= 0.0f))
    {
        return vec4<f32>(0.0f, 0.0f, -1.0f, 0.0f);
    }
    return gtao_rise_0(view_pos_at_0(_S26, this_2.size_5, depth_4) - this_2.p_0, this_2.n_0, this_2.v_1, u_0.params_0.x);
}

fn gtao_end_0( walk_5 : GtaoWalk_0,  normal_6 : vec2<f32>) -> f32
{
    var _S27 : f32 = walk_5.fronts_0.x;
    var two_0 : f32 = gtao_left_0(walk_5, normal_6, min(_S27, walk_5.fronts_0.y));
    var _S28 : f32 = walk_5.unders_0.x;
    return walk_5.hidden_1 + (walk_5.left_0 - two_0) * max(_S28, walk_5.unders_0.y) + 0.5f * (two_0 - gtao_left_0(walk_5, normal_6, _S27)) * _S28;
}

fn gtao_side_0( side_0 : DepthSide_0,  normal_7 : vec2<f32>,  reach_2 : f32,  shift_1 : f32) -> f32
{
    var _S29 : GtaoWalk_0 = gtao_walk_0(normal_7);
    const _S30 : vec4<f32> = vec4<f32>(0.0f, 1.0f, -1.0f, 0.0f);
    var beyond_0 : f32 = 0.0f;
    var at_1 : f32 = 0.0f;
    var walk_6 : GtaoWalk_0 = _S29;
    var ahead_1 : vec4<f32> = _S30;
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
            search_0 = gtao_jumps_0(walk_6, ahead_1);
        }
        else
        {
            search_0 = false;
        }
        var _S31 : f32 = 0.5f * (at_1 + beyond_0);
        var distance_3 : f32;
        var at_2 : f32;
        var walk_7 : GtaoWalk_0;
        if(!search_0)
        {
            var _S32 : GtaoWalk_0 = gtao_step_0(walk_6, normal_7, ahead_1);
            var _S33 : f32 = f32(steps_0);
            var t_0 : f32 = (_S33 + shift_1) / 8.0f;
            var _S34 : i32 = steps_0 + i32(1);
            distance_3 = max(reach_2 * t_0 * sqrt(t_0), _S33 + 1.0f);
            walk_7 = _S32;
            at_2 = beyond_0;
            steps_0 = _S34;
        }
        else
        {
            distance_3 = _S31;
            walk_7 = walk_6;
            at_2 = at_1;
        }
        var rise_3 : vec4<f32> = DepthSide_rise_0(side_0, distance_3);
        var _S35 : bool;
        if(search_0)
        {
            _S35 = !gtao_jumps_0(walk_7, rise_3);
        }
        else
        {
            _S35 = false;
        }
        if(_S35)
        {
            var _S36 : GtaoWalk_0 = gtao_step_0(walk_7, normal_7, rise_3);
            at_1 = distance_3;
            walk_6 = _S36;
        }
        else
        {
            beyond_0 = distance_3;
            at_1 = at_2;
            walk_6 = walk_7;
            ahead_1 = rise_3;
        }
        i_1 = i_1 + i32(1);
    }
    return gtao_end_0(gtao_step_0(walk_6, normal_7, ahead_1), normal_7);
}

fn ViewDepth_position_0( this_3 : ViewDepth_0,  texel_7 : vec2<i32>,  depth_5 : f32) -> vec3<f32>
{
    return view_pos_at_0(texel_7, this_3.size_0, depth_5);
}

fn gtao_normal_0( texels_1 : ViewDepth_0,  texel_8 : vec2<i32>,  depth_6 : f32,  nearness_0 : f32,  p_1 : vec3<f32>,  eye_0 : vec3<f32>) -> vec3<f32>
{
    const right_0 : vec2<i32> = vec2<i32>(i32(1), i32(0));
    const down_0 : vec2<i32> = vec2<i32>(i32(0), i32(1));
    var tolerance_2 : f32 = 0.0099999997764825821f * nearness_0;
    var n_1 : vec3<f32> = normalize(cross(ViewDepth_position_0(texels_1, texel_8 + right_0, depth_6 + gtao_depth_slope_0(texels_1, texel_8, right_0, depth_6, tolerance_2)) - p_1, ViewDepth_position_0(texels_1, texel_8 + down_0, depth_6 + gtao_depth_slope_0(texels_1, texel_8, down_0, depth_6, tolerance_2)) - p_1));
    var _S37 : vec3<f32>;
    if(((dot(n_1, p_1 - eye_0)) > 0.0f))
    {
        _S37 = - n_1;
    }
    else
    {
        _S37 = n_1;
    }
    return _S37;
}

struct FullscreenVsOut_0
{
    @builtin(position) svPosition_0 : vec4<f32>,
    @location(0) uv_1 : vec2<f32>,
};

fn fullscreen_vs_0( vid_0 : u32) -> FullscreenVsOut_0
{
    var x_1 : f32 = f32(vid_0 / u32(2)) * 4.0f - 1.0f;
    var y_0 : f32 = f32(vid_0 % u32(2)) * 4.0f - 1.0f;
    var o_0 : FullscreenVsOut_0;
    o_0.svPosition_0 = vec4<f32>(x_1, y_0, 0.0f, 1.0f);
    o_0.uv_1 = vec2<f32>((x_1 + 1.0f) * 0.5f, 1.0f - (y_0 + 1.0f) * 0.5f);
    return o_0;
}

@vertex
fn vs_main(@builtin(vertex_index) vid_1 : u32) -> FullscreenVsOut_0
{
    return fullscreen_vs_0(vid_1);
}

fn depth_size_0() -> vec2<i32>
{
    var w_0 : u32;
    var h_1 : u32;
    {var dim = textureDimensions((depthTex_0));((w_0)) = dim.x;((h_1)) = dim.y;};
    return vec2<i32>(i32(w_0), i32(h_1));
}

fn gtao_site_0( texel_9 : vec2<i32>,  last_0 : vec2<i32>) -> vec2<i32>
{
    return min(vec2<i32>(i32(2)) * texel_9 + vec2<i32>(i32(1)), last_0);
}

fn gtao_nearness_0( depth_7 : f32,  infinity_0 : f32) -> f32
{
    return max(depth_7 - infinity_0, 1.00000001168609742e-07f);
}

fn screen_radius_0( p_2 : vec3<f32>,  axis_0 : vec3<f32>,  size_6 : vec2<i32>) -> vec2<f32>
{
    var from_0 : vec4<f32> = (((vec4<f32>(p_2, 1.0f)) * (mat4x4<f32>(u_0.proj_0.data_0[i32(0)][i32(0)], u_0.proj_0.data_0[i32(1)][i32(0)], u_0.proj_0.data_0[i32(2)][i32(0)], u_0.proj_0.data_0[i32(3)][i32(0)], u_0.proj_0.data_0[i32(0)][i32(1)], u_0.proj_0.data_0[i32(1)][i32(1)], u_0.proj_0.data_0[i32(2)][i32(1)], u_0.proj_0.data_0[i32(3)][i32(1)], u_0.proj_0.data_0[i32(0)][i32(2)], u_0.proj_0.data_0[i32(1)][i32(2)], u_0.proj_0.data_0[i32(2)][i32(2)], u_0.proj_0.data_0[i32(3)][i32(2)], u_0.proj_0.data_0[i32(0)][i32(3)], u_0.proj_0.data_0[i32(1)][i32(3)], u_0.proj_0.data_0[i32(2)][i32(3)], u_0.proj_0.data_0[i32(3)][i32(3)]))));
    var to_0 : vec4<f32> = (((vec4<f32>(p_2 + axis_0 * vec3<f32>(u_0.params_0.x), 1.0f)) * (mat4x4<f32>(u_0.proj_0.data_0[i32(0)][i32(0)], u_0.proj_0.data_0[i32(1)][i32(0)], u_0.proj_0.data_0[i32(2)][i32(0)], u_0.proj_0.data_0[i32(3)][i32(0)], u_0.proj_0.data_0[i32(0)][i32(1)], u_0.proj_0.data_0[i32(1)][i32(1)], u_0.proj_0.data_0[i32(2)][i32(1)], u_0.proj_0.data_0[i32(3)][i32(1)], u_0.proj_0.data_0[i32(0)][i32(2)], u_0.proj_0.data_0[i32(1)][i32(2)], u_0.proj_0.data_0[i32(2)][i32(2)], u_0.proj_0.data_0[i32(3)][i32(2)], u_0.proj_0.data_0[i32(0)][i32(3)], u_0.proj_0.data_0[i32(1)][i32(3)], u_0.proj_0.data_0[i32(2)][i32(3)], u_0.proj_0.data_0[i32(3)][i32(3)]))));
    return (fullscreen_ndc_to_uv_0(to_0.xy / vec2<f32>(to_0.w)) - fullscreen_ndc_to_uv_0(from_0.xy / vec2<f32>(from_0.w))) * vec2<f32>(size_6);
}

fn bayer_rank_0( pixel_0 : vec2<u32>) -> u32
{
    var y_1 : u32 = ((pixel_0.y) & (u32(7)));
    var v_2 : u32 = ((((pixel_0.x) & (u32(7)))) ^ (y_1));
    return (((((((((((((v_2 & (u32(1)))) << (u32(5)))) | (((((y_1 & (u32(1)))) << (u32(4))))))) | (((((v_2 & (u32(2)))) << (u32(2))))))) | (((((y_1 & (u32(2)))) << (u32(1))))))) | (((((v_2 & (u32(4)))) >> (u32(1))))))) | (((((y_1 & (u32(4)))) >> (u32(2))))));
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
    var _S38 : vec3<f32> = normalize(direction_0 - vec3<f32>(dot(direction_0, to_eye_1)) * to_eye_1);
    slice_0.tangent_0 = _S38;
    slice_0.normal_8 = vec2<f32>(dot(normal_9, to_eye_1), dot(normal_9, _S38));
    return slice_0;
}

fn contact_0( p_3 : vec3<f32>,  n_2 : vec3<f32>,  pixel_2 : f32,  size_7 : vec2<i32>,  shift_2 : f32) -> f32
{
    if(((u_0.sun_0.w) <= 0.0f))
    {
        return 1.0f;
    }
    var walk_8 : ContactWalk_0;
    walk_8.size_3 = size_7;
    walk_8.start_0 = p_3 + n_2 * vec3<f32>(pixel_2);
    walk_8.walk_0 = u_0.sun_0.xyz * vec3<f32>(u_0.sun_0.w);
    return contact_visibility_0(walk_8, u_0.sun_0.w, shift_2);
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
fn fs_ssao( _S39 : pixelInput_0, @builtin(position) svPosition_1 : vec4<f32>) -> pixelOutput_0
{
    var size_8 : vec2<i32> = depth_size_0();
    var _S40 : vec2<f32> = svPosition_1.xy;
    var texel_10 : vec2<i32> = gtao_site_0(vec2<i32>(_S40), size_8 - vec2<i32>(i32(1)));
    var depth_8 : f32 = load_depth_0(texel_10);
    var nearness_1 : f32 = gtao_nearness_0(depth_8, - u_0.proj_0.data_0[i32(2)][i32(2)]);
    var open_0 : vec4<f32> = vec4<f32>(1.0f, nearness_1, 1.0f, 1.0f);
    if((depth_8 <= 0.0f))
    {
        var _S41 : pixelOutput_0 = pixelOutput_0( open_0 );
        return _S41;
    }
    var p_4 : vec3<f32> = view_pos_at_0(texel_10, size_8, depth_8);
    var across_0 : vec2<f32> = screen_radius_0(p_4, vec3<f32>(1.0f, 0.0f, 0.0f), size_8);
    var along_4 : vec2<f32> = screen_radius_0(p_4, vec3<f32>(0.0f, 1.0f, 0.0f), size_8);
    var reach_3 : f32 = length(across_0);
    if((reach_3 < 1.0f))
    {
        var _S42 : pixelOutput_0 = pixelOutput_0( open_0 );
        return _S42;
    }
    var _S43 : f32 = min(1.0f, 0.5f * f32(size_8.y) / reach_3);
    var around_0 : ViewDepth_0;
    around_0.size_0 = size_8;
    var n_3 : vec3<f32> = gtao_normal_0(around_0, texel_10, depth_8, nearness_1, p_4, vec3<f32>(0.0f));
    var noise_0 : vec2<f32> = gtao_noise_0(vec2<u32>(_S40));
    var turn_0 : f32 = noise_0.x * 3.1415927410125732f;
    var _S44 : f32 = cos(turn_0);
    var _S45 : f32 = sin(turn_0);
    var pixels_0 : vec2<f32> = (vec2<f32>(_S44) * across_0 + vec2<f32>(_S45) * along_4) * vec2<f32>(_S43);
    var pixel_count_0 : f32 = length(pixels_0);
    var v_3 : vec3<f32> = normalize(- p_4);
    var _S46 : GtaoSlice_0 = gtao_slice_0(v_3, n_3, vec3<f32>(_S44, _S45, 0.0f));
    var side_1 : DepthSide_0;
    side_1.texel_6 = texel_10;
    side_1.size_5 = size_8;
    var _S47 : vec2<f32> = pixels_0 / vec2<f32>(pixel_count_0);
    side_1.along_3 = _S47;
    side_1.p_0 = p_4;
    side_1.n_0 = n_3;
    side_1.v_1 = v_3;
    var _S48 : f32 = noise_0.y;
    var hidden_2 : f32 = gtao_side_0(side_1, _S46.normal_8, pixel_count_0, _S48);
    side_1.along_3 = - _S47;
    var hidden_3 : f32 = hidden_2 + gtao_side_0(side_1, vec2<f32>(_S46.normal_8.x, - _S46.normal_8.y), pixel_count_0, _S48);
    if(((dot(n_3, u_0.sun_0.xyz)) <= 0.0f))
    {
        var _S49 : pixelOutput_0 = pixelOutput_0( vec4<f32>(saturate(1.0f - hidden_3), nearness_1, 1.0f, 0.0f) );
        return _S49;
    }
    var _S50 : pixelOutput_0 = pixelOutput_0( vec4<f32>(saturate(1.0f - hidden_3), nearness_1, contact_0(p_4, n_3, u_0.params_0.x / reach_3, size_8, _S48), 1.0f) );
    return _S50;
}

fn load_occlusion_0( texel_11 : vec2<i32>) -> vec4<f32>
{
    var _S51 : vec3<i32> = vec3<i32>(texel_11, i32(0));
    return (textureLoad((aoTex_0), ((_S51)).xy, ((_S51)).z));
}

fn nearness_or_none_0( texel_12 : vec2<i32>,  size_9 : vec2<i32>) -> f32
{
    var _S52 : f32;
    if(outside_0(texel_12, size_9))
    {
        _S52 = 1.0e+06f;
    }
    else
    {
        _S52 = load_occlusion_0(texel_12).y;
    }
    return _S52;
}

fn nearness_slope_0( texel_13 : vec2<i32>,  step_1 : vec2<i32>,  size_10 : vec2<i32>,  nearness_2 : f32) -> f32
{
    var _S53 : vec2<i32> = vec2<i32>(i32(2)) * step_1;
    return gtao_slope_0(vec2<f32>(nearness_or_none_0(texel_13 - step_1, size_10), nearness_or_none_0(texel_13 - _S53, size_10)), nearness_2, vec2<f32>(nearness_or_none_0(texel_13 + step_1, size_10), nearness_or_none_0(texel_13 + _S53, size_10)), 0.0099999997764825821f * nearness_2);
}

fn gtao_blur_weight_0( offset_1 : vec2<i32>) -> f32
{
    var share_1 : vec2<f32> = select(vec2<f32>(1.0f), vec2<f32>(0.5f), (abs(offset_1)) == vec2<i32>(i32(2)));
    return share_1.x * share_1.y;
}

fn gtao_same_surface_0( nearness_3 : f32,  expected_0 : f32) -> f32
{
    var strayed_0 : f32 = (nearness_3 / max(expected_0, 1.00000001168609742e-07f) - 1.0f) / 0.0099999997764825821f;
    return 1.0f / (1.0f + strayed_0 * strayed_0);
}

struct pixelOutput_1
{
    @location(0) output_1 : vec4<f32>,
};

struct pixelInput_1
{
    @location(0) uv_3 : vec2<f32>,
};

@fragment
fn fs_blur( _S54 : pixelInput_1, @builtin(position) svPosition_2 : vec4<f32>) -> pixelOutput_1
{
    var w_1 : u32;
    var h_2 : u32;
    {var dim = textureDimensions((aoTex_0));((w_1)) = dim.x;((h_2)) = dim.y;};
    var size_11 : vec2<i32> = vec2<i32>(i32(w_1), i32(h_2));
    var _S55 : vec2<i32> = vec2<i32>(svPosition_2.xy);
    var nearness_4 : f32 = load_occlusion_0(_S55).y;
    var _S56 : vec2<f32> = vec2<f32>(nearness_slope_0(_S55, vec2<i32>(i32(1), i32(0)), size_11, nearness_4), nearness_slope_0(_S55, vec2<i32>(i32(0), i32(1)), size_11, nearness_4));
    var _S57 : vec2<f32> = vec2<f32>(0.0f);
    var y_2 : i32 = i32(-2);
    var total_0 : vec2<f32> = _S57;
    var weights_0 : vec2<f32> = _S57;
    loop
    {
        if((y_2 <= i32(2)))
        {
        }
        else
        {
            break;
        }
        var x_2 : i32 = i32(-2);
        var total_1 : vec2<f32> = total_0;
        var weights_1 : vec2<f32> = weights_0;
        loop
        {
            if((x_2 <= i32(2)))
            {
            }
            else
            {
                break;
            }
            var offset_2 : vec2<i32> = vec2<i32>(x_2, y_2);
            var _S58 : vec2<i32> = _S55 + offset_2;
            if(outside_0(_S58, size_11))
            {
                x_2 = x_2 + i32(1);
                continue;
            }
            var other_0 : vec4<f32> = load_occlusion_0(_S58);
            var weight_0 : vec2<f32> = vec2<f32>((gtao_blur_weight_0(offset_2) * gtao_same_surface_0(other_0.y, nearness_4 + dot(_S56, vec2<f32>(offset_2))))) * vec2<f32>(1.0f, other_0.w);
            var weights_2 : vec2<f32> = weights_1 + weight_0;
            total_1 = total_1 + weight_0 * other_0.xz;
            weights_1 = weights_2;
            x_2 = x_2 + i32(1);
        }
        y_2 = y_2 + i32(1);
        total_0 = total_1;
        weights_0 = weights_1;
    }
    var _S59 : f32 = weights_0.y;
    var lit_0 : f32;
    if((_S59 > 0.0f))
    {
        lit_0 = total_0.y / _S59;
    }
    else
    {
        lit_0 = 1.0f;
    }
    var _S60 : pixelOutput_1 = pixelOutput_1( vec4<f32>(total_0.x / weights_0.x, nearness_4, lit_0, 1.0f) );
    return _S60;
}

