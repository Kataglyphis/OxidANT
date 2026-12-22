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
};

@binding(1) @group(0) var<uniform> u_0 : SsaoUniforms_std140_0;
@binding(2) @group(0) var aoTex_0 : texture_2d<f32>;

struct DepthSide_0
{
     texel_0 : vec2<i32>,
     size_0 : vec2<i32>,
     along_0 : vec2<f32>,
     p_0 : vec3<f32>,
     n_0 : vec3<f32>,
     v_0 : vec3<f32>,
};

struct GtaoWalk_0
{
     raised_0 : f32,
     left_0 : f32,
     share_0 : f32,
     hidden_0 : f32,
     fronts_0 : vec2<f32>,
     unders_0 : vec2<f32>,
};

fn gtao_horizon_0( normal_0 : vec2<f32>,  rise_0 : f32) -> f32
{
    var _S1 : f32 = max(length(normal_0), 9.99999997475242708e-07f);
    var facing_0 : vec2<f32> = normal_0 / vec2<f32>(_S1);
    var sine_0 : f32 = saturate(rise_0 / _S1);
    return facing_0.x * sine_0 - facing_0.y * sqrt(1.0f - sine_0 * sine_0);
}

fn gtao_arc_0( x_0 : f32) -> f32
{
    var a_0 : f32 = abs(x_0);
    var rest_0 : f32 = 1.0f - a_0;
    var arc_0 : f32 = rest_0 * sqrt(rest_0) * (1.57079637050628662f + a_0 * (0.35595250129699707f + a_0 * (0.01146440021693707f * a_0 - 0.05216259881854057f)));
    var _S2 : f32;
    if(x_0 < 0.0f)
    {
        _S2 = 3.14159274101257324f - arc_0;
    }
    else
    {
        _S2 = arc_0;
    }
    return _S2;
}

fn gtao_visible_0( normal_1 : vec2<f32>,  horizon_0 : f32) -> f32
{
    var h_0 : f32 = clamp(horizon_0, -1.0f, 1.0f);
    return 0.5f * (normal_1.x * (1.0f - h_0 * h_0) + normal_1.y * gtao_arc_0(h_0));
}

fn gtao_walk_0( normal_2 : vec2<f32>) -> GtaoWalk_0
{
    var walk_0 : GtaoWalk_0;
    walk_0.raised_0 = 0.0f;
    walk_0.left_0 = gtao_visible_0(normal_2, gtao_horizon_0(normal_2, 0.0f));
    walk_0.share_0 = 1.0f;
    walk_0.hidden_0 = 0.0f;
    walk_0.fronts_0 = vec2<f32>(-1.0f);
    walk_0.unders_0 = vec2<f32>(0.0f);
    return walk_0;
}

fn gtao_jumps_0( walk_1 : GtaoWalk_0,  rise_1 : vec4<f32>) -> bool
{
    var _S3 : bool;
    if((rise_1.x) > (walk_1.raised_0))
    {
        _S3 = (walk_1.share_0 - rise_1.y) > 0.30000001192092896f;
    }
    else
    {
        _S3 = false;
    }
    return _S3;
}

fn gtao_left_0( walk_2 : GtaoWalk_0,  normal_3 : vec2<f32>,  front_0 : f32) -> f32
{
    return min(walk_2.left_0, gtao_visible_0(normal_3, max(gtao_horizon_0(normal_3, walk_2.raised_0), front_0)));
}

fn gtao_step_0( walk_3 : GtaoWalk_0,  normal_4 : vec2<f32>,  rise_2 : vec4<f32>) -> GtaoWalk_0
{
    var next_0 : GtaoWalk_0 = walk_3;
    next_0.raised_0 = max(walk_3.raised_0, rise_2.x);
    var _S4 : f32 = rise_2.y;
    next_0.share_0 = _S4;
    var _S5 : f32 = min(0.5f * (max(walk_3.share_0, _S4) + _S4), 2.0f * _S4);
    var over_0 : f32 = gtao_left_0(next_0, normal_4, -1.0f);
    var _S6 : f32 = rise_2.z;
    var _S7 : f32 = walk_3.fronts_0.x;
    var _S8 : f32 = gtao_left_0(next_0, normal_4, min(_S6, min(_S7, walk_3.fronts_0.y)));
    next_0.left_0 = _S8;
    var _S9 : f32 = rise_2.w;
    var _S10 : f32 = walk_3.unders_0.x;
    next_0.hidden_0 = next_0.hidden_0 + ((walk_3.left_0 - over_0) * _S5 + (over_0 - _S8) * max(_S9, max(_S10, walk_3.unders_0.y)));
    next_0.fronts_0 = vec2<f32>(_S6, _S7);
    next_0.unders_0 = vec2<f32>(_S9, _S10);
    return next_0;
}

fn outside_0( texel_1 : vec2<i32>,  size_1 : vec2<i32>) -> bool
{
    var _S11 : bool;
    if((any((texel_1 < vec2<i32>(i32(0))))))
    {
        _S11 = true;
    }
    else
    {
        _S11 = (any((texel_1 >= size_1)));
    }
    return _S11;
}

fn load_depth_0( texel_2 : vec2<i32>) -> f32
{
    var _S12 : vec3<i32> = vec3<i32>(texel_2, i32(0));
    return (textureLoad((depthTex_0), ((_S12)).xy, ((_S12)).z));
}

fn fullscreen_uv_to_ndc_0( uv_0 : vec2<f32>) -> vec2<f32>
{
    return vec2<f32>(uv_0.x * 2.0f - 1.0f, 1.0f - uv_0.y * 2.0f);
}

fn view_pos_at_0( texel_3 : vec2<i32>,  size_2 : vec2<i32>,  depth_0 : f32) -> vec3<f32>
{
    var v_1 : vec4<f32> = (((vec4<f32>(fullscreen_uv_to_ndc_0((vec2<f32>(texel_3) + vec2<f32>(0.5f)) / vec2<f32>(size_2)), depth_0, 1.0f)) * (mat4x4<f32>(u_0.inv_proj_0.data_0[i32(0)][i32(0)], u_0.inv_proj_0.data_0[i32(1)][i32(0)], u_0.inv_proj_0.data_0[i32(2)][i32(0)], u_0.inv_proj_0.data_0[i32(3)][i32(0)], u_0.inv_proj_0.data_0[i32(0)][i32(1)], u_0.inv_proj_0.data_0[i32(1)][i32(1)], u_0.inv_proj_0.data_0[i32(2)][i32(1)], u_0.inv_proj_0.data_0[i32(3)][i32(1)], u_0.inv_proj_0.data_0[i32(0)][i32(2)], u_0.inv_proj_0.data_0[i32(1)][i32(2)], u_0.inv_proj_0.data_0[i32(2)][i32(2)], u_0.inv_proj_0.data_0[i32(3)][i32(2)], u_0.inv_proj_0.data_0[i32(0)][i32(3)], u_0.inv_proj_0.data_0[i32(1)][i32(3)], u_0.inv_proj_0.data_0[i32(2)][i32(3)], u_0.inv_proj_0.data_0[i32(3)][i32(3)]))));
    return v_1.xyz / vec3<f32>(v_1.w);
}

fn gtao_falloff_0( distance_0 : f32,  radius_0 : f32) -> f32
{
    return saturate((radius_0 - distance_0) / (radius_0 * 0.61500000953674316f));
}

fn gtao_rise_0( offset_0 : vec3<f32>,  normal_5 : vec3<f32>,  to_eye_0 : vec3<f32>,  radius_1 : f32) -> vec4<f32>
{
    var distance_1 : f32 = length(offset_0);
    var _S13 : f32 = dot(offset_0, normal_5);
    var cosines_0 : vec2<f32> = vec2<f32>(_S13, dot(offset_0, to_eye_0)) / vec2<f32>(max(distance_1, 9.99999997475242708e-07f));
    var _S14 : f32 = cosines_0.x;
    return vec4<f32>(_S14, gtao_falloff_0(distance_1, radius_1), mix(-1.0f, cosines_0.y, saturate(_S14 / 0.10000000149011612f)), gtao_falloff_0(_S13, radius_1) * gtao_falloff_0(distance_1, 3.0f * radius_1));
}

fn DepthSide_rise_0( this_0 : DepthSide_0,  distance_2 : f32) -> vec4<f32>
{
    var _S15 : vec2<i32> = vec2<i32>(floor(vec2<f32>(this_0.texel_0) + vec2<f32>(0.5f) + this_0.along_0 * vec2<f32>(distance_2)));
    if(outside_0(_S15, this_0.size_0))
    {
        return vec4<f32>(0.0f, 0.0f, -1.0f, 0.0f);
    }
    var depth_1 : f32 = load_depth_0(_S15);
    if(depth_1 <= 0.0f)
    {
        return vec4<f32>(0.0f, 0.0f, -1.0f, 0.0f);
    }
    return gtao_rise_0(view_pos_at_0(_S15, this_0.size_0, depth_1) - this_0.p_0, this_0.n_0, this_0.v_0, u_0.params_0.x);
}

fn gtao_end_0( walk_4 : GtaoWalk_0,  normal_6 : vec2<f32>) -> f32
{
    var _S16 : f32 = walk_4.fronts_0.x;
    var two_0 : f32 = gtao_left_0(walk_4, normal_6, min(_S16, walk_4.fronts_0.y));
    var _S17 : f32 = walk_4.unders_0.x;
    return walk_4.hidden_0 + (walk_4.left_0 - two_0) * max(_S17, walk_4.unders_0.y) + 0.5f * (two_0 - gtao_left_0(walk_4, normal_6, _S16)) * _S17;
}

fn gtao_side_0( side_0 : DepthSide_0,  normal_7 : vec2<f32>,  reach_0 : f32,  shift_0 : f32) -> f32
{
    var _S18 : GtaoWalk_0 = gtao_walk_0(normal_7);
    const _S19 : vec4<f32> = vec4<f32>(0.0f, 1.0f, -1.0f, 0.0f);
    var beyond_0 : f32 = 0.0f;
    var at_0 : f32 = 0.0f;
    var walk_5 : GtaoWalk_0 = _S18;
    var ahead_0 : vec4<f32> = _S19;
    var i_0 : i32 = i32(0);
    var steps_0 : i32 = i32(0);
    for(;;)
    {
        if(i_0 < i32(8))
        {
        }
        else
        {
            break;
        }
        var search_0 : bool;
        if((beyond_0 - at_0) > 1.5f)
        {
            search_0 = gtao_jumps_0(walk_5, ahead_0);
        }
        else
        {
            search_0 = false;
        }
        var _S20 : f32 = 0.5f * (at_0 + beyond_0);
        var distance_3 : f32;
        var at_1 : f32;
        var walk_6 : GtaoWalk_0;
        if(!search_0)
        {
            var _S21 : GtaoWalk_0 = gtao_step_0(walk_5, normal_7, ahead_0);
            var _S22 : f32 = f32(steps_0);
            var t_0 : f32 = (_S22 + shift_0) / 8.0f;
            var _S23 : i32 = steps_0 + i32(1);
            distance_3 = max(reach_0 * t_0 * sqrt(t_0), _S22 + 1.0f);
            walk_6 = _S21;
            at_1 = beyond_0;
            steps_0 = _S23;
        }
        else
        {
            distance_3 = _S20;
            walk_6 = walk_5;
            at_1 = at_0;
        }
        var rise_3 : vec4<f32> = DepthSide_rise_0(side_0, distance_3);
        var _S24 : bool;
        if(search_0)
        {
            _S24 = !gtao_jumps_0(walk_6, rise_3);
        }
        else
        {
            _S24 = false;
        }
        if(_S24)
        {
            var _S25 : GtaoWalk_0 = gtao_step_0(walk_6, normal_7, rise_3);
            at_0 = distance_3;
            walk_5 = _S25;
        }
        else
        {
            beyond_0 = distance_3;
            at_0 = at_1;
            walk_5 = walk_6;
            ahead_0 = rise_3;
        }
        i_0 = i_0 + i32(1);
    }
    return gtao_end_0(gtao_step_0(walk_5, normal_7, ahead_0), normal_7);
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

fn gtao_site_0( texel_4 : vec2<i32>,  last_0 : vec2<i32>) -> vec2<i32>
{
    return min(vec2<i32>(i32(2)) * texel_4 + vec2<i32>(i32(1)), last_0);
}

fn gtao_nearness_0( depth_2 : f32,  infinity_0 : f32) -> f32
{
    return max(depth_2 - infinity_0, 1.00000001168609742e-07f);
}

fn fullscreen_ndc_to_uv_0( ndc_0 : vec2<f32>) -> vec2<f32>
{
    return vec2<f32>(ndc_0.x * 0.5f + 0.5f, 0.5f - ndc_0.y * 0.5f);
}

fn screen_radius_0( p_1 : vec3<f32>,  axis_0 : vec3<f32>,  size_3 : vec2<i32>) -> vec2<f32>
{
    var from_0 : vec4<f32> = (((vec4<f32>(p_1, 1.0f)) * (mat4x4<f32>(u_0.proj_0.data_0[i32(0)][i32(0)], u_0.proj_0.data_0[i32(1)][i32(0)], u_0.proj_0.data_0[i32(2)][i32(0)], u_0.proj_0.data_0[i32(3)][i32(0)], u_0.proj_0.data_0[i32(0)][i32(1)], u_0.proj_0.data_0[i32(1)][i32(1)], u_0.proj_0.data_0[i32(2)][i32(1)], u_0.proj_0.data_0[i32(3)][i32(1)], u_0.proj_0.data_0[i32(0)][i32(2)], u_0.proj_0.data_0[i32(1)][i32(2)], u_0.proj_0.data_0[i32(2)][i32(2)], u_0.proj_0.data_0[i32(3)][i32(2)], u_0.proj_0.data_0[i32(0)][i32(3)], u_0.proj_0.data_0[i32(1)][i32(3)], u_0.proj_0.data_0[i32(2)][i32(3)], u_0.proj_0.data_0[i32(3)][i32(3)]))));
    var to_0 : vec4<f32> = (((vec4<f32>(p_1 + axis_0 * vec3<f32>(u_0.params_0.x), 1.0f)) * (mat4x4<f32>(u_0.proj_0.data_0[i32(0)][i32(0)], u_0.proj_0.data_0[i32(1)][i32(0)], u_0.proj_0.data_0[i32(2)][i32(0)], u_0.proj_0.data_0[i32(3)][i32(0)], u_0.proj_0.data_0[i32(0)][i32(1)], u_0.proj_0.data_0[i32(1)][i32(1)], u_0.proj_0.data_0[i32(2)][i32(1)], u_0.proj_0.data_0[i32(3)][i32(1)], u_0.proj_0.data_0[i32(0)][i32(2)], u_0.proj_0.data_0[i32(1)][i32(2)], u_0.proj_0.data_0[i32(2)][i32(2)], u_0.proj_0.data_0[i32(3)][i32(2)], u_0.proj_0.data_0[i32(0)][i32(3)], u_0.proj_0.data_0[i32(1)][i32(3)], u_0.proj_0.data_0[i32(2)][i32(3)], u_0.proj_0.data_0[i32(3)][i32(3)]))));
    return (fullscreen_ndc_to_uv_0(to_0.xy / vec2<f32>(to_0.w)) - fullscreen_ndc_to_uv_0(from_0.xy / vec2<f32>(from_0.w))) * vec2<f32>(size_3);
}

fn depth_or_none_0( texel_5 : vec2<i32>,  size_4 : vec2<i32>) -> f32
{
    var _S26 : f32;
    if(outside_0(texel_5, size_4))
    {
        _S26 = 1.0e+06f;
    }
    else
    {
        _S26 = load_depth_0(texel_5);
    }
    return _S26;
}

fn gtao_slope_0( before_0 : vec2<f32>,  center_0 : f32,  after_0 : vec2<f32>,  tolerance_0 : f32) -> f32
{
    var _S27 : f32 = before_0.x;
    var behind_0 : f32 = abs(2.0f * _S27 - before_0.y - center_0);
    var _S28 : f32 = after_0.x;
    var ahead_1 : f32 = abs(2.0f * _S28 - after_0.y - center_0);
    if((min(behind_0, ahead_1)) > tolerance_0)
    {
        return 0.0f;
    }
    var _S29 : f32;
    if(ahead_1 < behind_0)
    {
        _S29 = _S28 - center_0;
    }
    else
    {
        _S29 = center_0 - _S27;
    }
    return _S29;
}

fn depth_slope_0( texel_6 : vec2<i32>,  step_0 : vec2<i32>,  size_5 : vec2<i32>,  depth_3 : f32,  tolerance_1 : f32) -> f32
{
    var _S30 : vec2<i32> = vec2<i32>(i32(2)) * step_0;
    return gtao_slope_0(vec2<f32>(depth_or_none_0(texel_6 - step_0, size_5), depth_or_none_0(texel_6 - _S30, size_5)), depth_3, vec2<f32>(depth_or_none_0(texel_6 + step_0, size_5), depth_or_none_0(texel_6 + _S30, size_5)), tolerance_1);
}

fn surface_normal_0( texel_7 : vec2<i32>,  size_6 : vec2<i32>,  depth_4 : f32,  nearness_0 : f32,  p_2 : vec3<f32>) -> vec3<f32>
{
    const right_0 : vec2<i32> = vec2<i32>(i32(1), i32(0));
    const down_0 : vec2<i32> = vec2<i32>(i32(0), i32(1));
    var tolerance_2 : f32 = 0.00999999977648258f * nearness_0;
    var n_1 : vec3<f32> = normalize(cross(view_pos_at_0(texel_7 + right_0, size_6, depth_4 + depth_slope_0(texel_7, right_0, size_6, depth_4, tolerance_2)) - p_2, view_pos_at_0(texel_7 + down_0, size_6, depth_4 + depth_slope_0(texel_7, down_0, size_6, depth_4, tolerance_2)) - p_2));
    var _S31 : vec3<f32>;
    if((dot(n_1, p_2)) > 0.0f)
    {
        _S31 = (vec3<f32>(0) - n_1);
    }
    else
    {
        _S31 = n_1;
    }
    return _S31;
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
    var _S32 : vec3<f32> = normalize(direction_0 - vec3<f32>(dot(direction_0, to_eye_1)) * to_eye_1);
    slice_0.tangent_0 = _S32;
    slice_0.normal_8 = vec2<f32>(dot(normal_9, to_eye_1), dot(normal_9, _S32));
    return slice_0;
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
fn fs_ssao( _S33 : pixelInput_0, @builtin(position) svPosition_1 : vec4<f32>) -> pixelOutput_0
{
    var size_7 : vec2<i32> = depth_size_0();
    var _S34 : vec2<f32> = svPosition_1.xy;
    var texel_8 : vec2<i32> = gtao_site_0(vec2<i32>(_S34), size_7 - vec2<i32>(i32(1)));
    var depth_5 : f32 = load_depth_0(texel_8);
    var nearness_1 : f32 = gtao_nearness_0(depth_5, - u_0.proj_0.data_0[i32(2)][i32(2)]);
    var open_0 : vec4<f32> = vec4<f32>(1.0f, nearness_1, 0.0f, 1.0f);
    if(depth_5 <= 0.0f)
    {
        var _S35 : pixelOutput_0 = pixelOutput_0( open_0 );
        return _S35;
    }
    var p_3 : vec3<f32> = view_pos_at_0(texel_8, size_7, depth_5);
    var across_0 : vec2<f32> = screen_radius_0(p_3, vec3<f32>(1.0f, 0.0f, 0.0f), size_7);
    var along_1 : vec2<f32> = screen_radius_0(p_3, vec3<f32>(0.0f, 1.0f, 0.0f), size_7);
    var reach_1 : f32 = length(across_0);
    if(reach_1 < 1.0f)
    {
        var _S36 : pixelOutput_0 = pixelOutput_0( open_0 );
        return _S36;
    }
    var n_2 : vec3<f32> = surface_normal_0(texel_8, size_7, depth_5, nearness_1, p_3);
    var noise_0 : vec2<f32> = gtao_noise_0(vec2<u32>(_S34));
    var turn_0 : f32 = noise_0.x * 3.14159274101257324f;
    var _S37 : f32 = cos(turn_0);
    var _S38 : f32 = sin(turn_0);
    var pixels_0 : vec2<f32> = (vec2<f32>(_S37) * across_0 + vec2<f32>(_S38) * along_1) * vec2<f32>(min(1.0f, 0.5f * f32(size_7.y) / reach_1));
    var pixel_count_0 : f32 = length(pixels_0);
    var v_3 : vec3<f32> = normalize((vec3<f32>(0) - p_3));
    var _S39 : GtaoSlice_0 = gtao_slice_0(v_3, n_2, vec3<f32>(_S37, _S38, 0.0f));
    var side_1 : DepthSide_0;
    side_1.texel_0 = texel_8;
    side_1.size_0 = size_7;
    var _S40 : vec2<f32> = pixels_0 / vec2<f32>(pixel_count_0);
    side_1.along_0 = _S40;
    side_1.p_0 = p_3;
    side_1.n_0 = n_2;
    side_1.v_0 = v_3;
    var _S41 : f32 = noise_0.y;
    var hidden_1 : f32 = gtao_side_0(side_1, _S39.normal_8, pixel_count_0, _S41);
    side_1.along_0 = (vec2<f32>(0) - _S40);
    var _S42 : pixelOutput_0 = pixelOutput_0( vec4<f32>(saturate(1.0f - (hidden_1 + gtao_side_0(side_1, vec2<f32>(_S39.normal_8.x, - _S39.normal_8.y), pixel_count_0, _S41))), nearness_1, 0.0f, 1.0f) );
    return _S42;
}

fn load_occlusion_0( texel_9 : vec2<i32>) -> vec2<f32>
{
    var _S43 : vec3<i32> = vec3<i32>(texel_9, i32(0));
    return (textureLoad((aoTex_0), ((_S43)).xy, ((_S43)).z)).xy;
}

fn nearness_or_none_0( texel_10 : vec2<i32>,  size_8 : vec2<i32>) -> f32
{
    var _S44 : f32;
    if(outside_0(texel_10, size_8))
    {
        _S44 = 1.0e+06f;
    }
    else
    {
        _S44 = load_occlusion_0(texel_10).y;
    }
    return _S44;
}

fn nearness_slope_0( texel_11 : vec2<i32>,  step_1 : vec2<i32>,  size_9 : vec2<i32>,  nearness_2 : f32) -> f32
{
    var _S45 : vec2<i32> = vec2<i32>(i32(2)) * step_1;
    return gtao_slope_0(vec2<f32>(nearness_or_none_0(texel_11 - step_1, size_9), nearness_or_none_0(texel_11 - _S45, size_9)), nearness_2, vec2<f32>(nearness_or_none_0(texel_11 + step_1, size_9), nearness_or_none_0(texel_11 + _S45, size_9)), 0.00999999977648258f * nearness_2);
}

fn gtao_blur_weight_0( offset_1 : vec2<i32>) -> f32
{
    var share_1 : vec2<f32> = select(vec2<f32>(1.0f), vec2<f32>(0.5f), (abs(offset_1)) == vec2<i32>(i32(2)));
    return share_1.x * share_1.y;
}

fn gtao_same_surface_0( nearness_3 : f32,  expected_0 : f32) -> f32
{
    var strayed_0 : f32 = (nearness_3 / max(expected_0, 1.00000001168609742e-07f) - 1.0f) / 0.00999999977648258f;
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
fn fs_blur( _S46 : pixelInput_1, @builtin(position) svPosition_2 : vec4<f32>) -> pixelOutput_1
{
    var w_1 : u32;
    var h_2 : u32;
    {var dim = textureDimensions((aoTex_0));((w_1)) = dim.x;((h_2)) = dim.y;};
    var size_10 : vec2<i32> = vec2<i32>(i32(w_1), i32(h_2));
    var _S47 : vec2<i32> = vec2<i32>(svPosition_2.xy);
    var nearness_4 : f32 = load_occlusion_0(_S47).y;
    var _S48 : vec2<f32> = vec2<f32>(nearness_slope_0(_S47, vec2<i32>(i32(1), i32(0)), size_10, nearness_4), nearness_slope_0(_S47, vec2<i32>(i32(0), i32(1)), size_10, nearness_4));
    var y_2 : i32 = i32(-2);
    var total_0 : f32 = 0.0f;
    var weights_0 : f32 = 0.0f;
    for(;;)
    {
        if(y_2 <= i32(2))
        {
        }
        else
        {
            break;
        }
        var x_2 : i32 = i32(-2);
        var total_1 : f32 = total_0;
        var weights_1 : f32 = weights_0;
        for(;;)
        {
            if(x_2 <= i32(2))
            {
            }
            else
            {
                break;
            }
            var offset_2 : vec2<i32> = vec2<i32>(x_2, y_2);
            var _S49 : vec2<i32> = _S47 + offset_2;
            if(outside_0(_S49, size_10))
            {
                x_2 = x_2 + i32(1);
                continue;
            }
            var other_0 : vec2<f32> = load_occlusion_0(_S49);
            var weight_0 : f32 = gtao_blur_weight_0(offset_2) * gtao_same_surface_0(other_0.y, nearness_4 + dot(_S48, vec2<f32>(offset_2)));
            var weights_2 : f32 = weights_1 + weight_0;
            total_1 = total_1 + weight_0 * other_0.x;
            weights_1 = weights_2;
            x_2 = x_2 + i32(1);
        }
        y_2 = y_2 + i32(1);
        total_0 = total_1;
        weights_0 = weights_1;
    }
    var _S50 : pixelOutput_1 = pixelOutput_1( vec4<f32>(total_0 / weights_0, nearness_4, 0.0f, 1.0f) );
    return _S50;
}

