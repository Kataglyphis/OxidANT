@binding(0) @group(0) var<storage, read> vectorInputs_0 : array<u32>;

@binding(1) @group(0) var<storage, read_write> vectorOutputs_0 : array<u32>;

struct TwoWalls_0
{
     nearness_0 : f32,
     edge_0 : i32,
};

fn TwoWalls_occlusion_0( this_0 : TwoWalls_0,  texel_0 : vec2<i32>) -> vec2<f32>
{
    var _S1 : i32 = texel_0.x;
    var shade_0 : f32 = f32(((i32(3) * _S1 + i32(5) * texel_0.y) & (i32(7)))) / 8.0f;
    var _S2 : f32;
    if((_S1 < (this_0.edge_0)))
    {
        _S2 = this_0.nearness_0;
    }
    else
    {
        _S2 = 0.5f * this_0.nearness_0;
    }
    return vec2<f32>(shade_0, _S2);
}

fn gtao_same_surface_0( nearness_1 : f32,  expected_0 : f32) -> f32
{
    var strayed_0 : f32 = (nearness_1 / max(expected_0, 1.00000001168609742e-07f) - 1.0f) / 0.0099999997764825821f;
    return 1.0f / (1.0f + strayed_0 * strayed_0);
}

fn gtao_upsample_0( texels_0 : TwoWalls_0,  pixel_0 : vec2<i32>,  halfSize_0 : vec2<i32>,  nearness_2 : f32) -> f32
{
    var _S3 : vec2<i32> = vec2<i32>(i32(1));
    var _S4 : vec2<i32> = pixel_0 - _S3;
    var _S5 : vec2<i32> = (_S4 >> (vec2<u32>(u32(1))));
    var _S6 : vec2<f32> = vec2<f32>(0.5f) * vec2<f32>((_S4 & (_S3)));
    var range_0 : vec2<f32> = vec2<f32>(1.0e+06f, 0.0f);
    var i_0 : i32 = i32(0);
    var total_0 : f32 = 0.0f;
    var weights_0 : f32 = 0.0f;
    loop
    {
        if((i_0 < i32(4)))
        {
        }
        else
        {
            break;
        }
        var corner_0 : vec2<i32> = vec2<i32>((i_0 & (i32(1))), (i_0 >> (u32(1))));
        var _S7 : vec2<i32> = _S5 + corner_0;
        var at_0 : vec2<i32> = clamp(_S7, vec2<i32>(i32(0)), halfSize_0 - _S3);
        var texel_1 : vec2<f32> = TwoWalls_occlusion_0(texels_0, at_0);
        var axis_0 : vec2<f32> = mix(vec2<f32>(1.0f) - _S6, _S6, vec2<f32>(corner_0));
        var weight_0 : f32 = axis_0.x * axis_0.y * gtao_same_surface_0(texel_1.y, nearness_2);
        var total_1 : f32 = total_0 + weight_0 * texel_1.x;
        var weights_1 : f32 = weights_0 + weight_0;
        var reach_0 : vec2<f32>;
        if((any((at_0 != _S7))))
        {
            reach_0 = vec2<f32>(0.0f, 1.0e+06f);
        }
        else
        {
            reach_0 = texel_1.yy;
        }
        var _S8 : vec2<f32> = vec2<f32>(min(range_0.x, reach_0.x), max(range_0.y, reach_0.y));
        var _S9 : i32 = i_0 + i32(1);
        range_0 = _S8;
        i_0 = _S9;
        total_0 = total_1;
        weights_0 = weights_1;
    }
    var _S10 : f32 = range_0.y;
    var _S11 : f32 = range_0.x;
    var slack_0 : f32 = 0.5f * (_S10 - _S11);
    return mix(1.0f, total_0 / weights_0, gtao_same_surface_0(clamp(nearness_2, _S11 - slack_0, _S10 + slack_0), nearness_2));
}

struct FloorSide_0
{
     foot_0 : f32,
     fade_0 : f32,
     height_0 : f32,
     body_0 : vec2<f32>,
     girth_0 : f32,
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
    var _S12 : f32 = max(length(normal_0), 9.99999997475242708e-07f);
    var facing_0 : vec2<f32> = normal_0 / vec2<f32>(_S12);
    var sine_0 : f32 = saturate(rise_0 / _S12);
    return facing_0.x * sine_0 - facing_0.y * sqrt(1.0f - sine_0 * sine_0);
}

fn gtao_arc_0( x_0 : f32) -> f32
{
    var a_0 : f32 = abs(x_0);
    var rest_0 : f32 = 1.0f - a_0;
    var arc_0 : f32 = rest_0 * sqrt(rest_0) * (1.5707963705062866f + a_0 * (0.35595250129699707f + a_0 * (0.011464400216937065f * a_0 - 0.052162598818540573f)));
    var _S13 : f32;
    if((x_0 < 0.0f))
    {
        _S13 = 3.1415927410125732f - arc_0;
    }
    else
    {
        _S13 = arc_0;
    }
    return _S13;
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
    var _S14 : bool;
    if(((rise_1.x) > (walk_1.raised_0)))
    {
        _S14 = ((walk_1.share_0 - rise_1.y) > 0.30000001192092896f);
    }
    else
    {
        _S14 = false;
    }
    return _S14;
}

fn gtao_left_0( walk_2 : GtaoWalk_0,  normal_3 : vec2<f32>,  front_0 : f32) -> f32
{
    return min(walk_2.left_0, gtao_visible_0(normal_3, max(gtao_horizon_0(normal_3, walk_2.raised_0), front_0)));
}

fn gtao_step_0( walk_3 : GtaoWalk_0,  normal_4 : vec2<f32>,  rise_2 : vec4<f32>) -> GtaoWalk_0
{
    var next_0 : GtaoWalk_0 = walk_3;
    next_0.raised_0 = max(walk_3.raised_0, rise_2.x);
    var _S15 : f32 = rise_2.y;
    next_0.share_0 = _S15;
    var _S16 : f32 = min(0.5f * (max(walk_3.share_0, _S15) + _S15), 2.0f * _S15);
    var over_0 : f32 = gtao_left_0(next_0, normal_4, -1.0f);
    var _S17 : f32 = rise_2.z;
    var _S18 : f32 = walk_3.fronts_0.x;
    var _S19 : f32 = gtao_left_0(next_0, normal_4, min(_S17, min(_S18, walk_3.fronts_0.y)));
    next_0.left_0 = _S19;
    var _S20 : f32 = rise_2.w;
    var _S21 : f32 = walk_3.unders_0.x;
    next_0.hidden_0 = next_0.hidden_0 + ((walk_3.left_0 - over_0) * _S16 + (over_0 - _S19) * max(_S20, max(_S21, walk_3.unders_0.y)));
    next_0.fronts_0 = vec2<f32>(_S17, _S18);
    next_0.unders_0 = vec2<f32>(_S20, _S21);
    return next_0;
}

fn FloorSide_rise_0( this_1 : FloorSide_0,  distance_0 : f32) -> vec4<f32>
{
    var _S22 : f32 = max(distance_0 - this_1.foot_0, 0.0f);
    var _S23 : bool;
    if((_S22 > 0.0f))
    {
        _S23 = (_S22 < (this_1.girth_0));
    }
    else
    {
        _S23 = false;
    }
    var met_0 : vec2<f32>;
    if(_S23)
    {
        met_0 = this_1.body_0;
    }
    else
    {
        met_0 = vec2<f32>(-1.0f, 0.0f);
    }
    return vec4<f32>(this_1.height_0 * _S22 / (_S22 + 0.25f * this_1.fade_0), saturate(1.0f - _S22 / this_1.fade_0), met_0);
}

fn gtao_end_0( walk_4 : GtaoWalk_0,  normal_5 : vec2<f32>) -> f32
{
    var _S24 : f32 = walk_4.fronts_0.x;
    var two_0 : f32 = gtao_left_0(walk_4, normal_5, min(_S24, walk_4.fronts_0.y));
    var _S25 : f32 = walk_4.unders_0.x;
    return walk_4.hidden_0 + (walk_4.left_0 - two_0) * max(_S25, walk_4.unders_0.y) + 0.5f * (two_0 - gtao_left_0(walk_4, normal_5, _S24)) * _S25;
}

fn gtao_side_0( side_0 : FloorSide_0,  normal_6 : vec2<f32>,  reach_1 : f32,  shift_0 : f32) -> f32
{
    var _S26 : GtaoWalk_0 = gtao_walk_0(normal_6);
    const _S27 : vec4<f32> = vec4<f32>(0.0f, 1.0f, -1.0f, 0.0f);
    var beyond_0 : f32 = 0.0f;
    var at_1 : f32 = 0.0f;
    var walk_5 : GtaoWalk_0 = _S26;
    var ahead_0 : vec4<f32> = _S27;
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
            search_0 = gtao_jumps_0(walk_5, ahead_0);
        }
        else
        {
            search_0 = false;
        }
        var _S28 : f32 = 0.5f * (at_1 + beyond_0);
        var distance_1 : f32;
        var at_2 : f32;
        var walk_6 : GtaoWalk_0;
        if(!search_0)
        {
            var _S29 : GtaoWalk_0 = gtao_step_0(walk_5, normal_6, ahead_0);
            var _S30 : f32 = f32(steps_0);
            var t_0 : f32 = (_S30 + shift_0) / 8.0f;
            var _S31 : i32 = steps_0 + i32(1);
            distance_1 = max(reach_1 * t_0 * sqrt(t_0), _S30 + 1.0f);
            walk_6 = _S29;
            at_2 = beyond_0;
            steps_0 = _S31;
        }
        else
        {
            distance_1 = _S28;
            walk_6 = walk_5;
            at_2 = at_1;
        }
        var rise_3 : vec4<f32> = FloorSide_rise_0(side_0, distance_1);
        var _S32 : bool;
        if(search_0)
        {
            _S32 = !gtao_jumps_0(walk_6, rise_3);
        }
        else
        {
            _S32 = false;
        }
        if(_S32)
        {
            var _S33 : GtaoWalk_0 = gtao_step_0(walk_6, normal_6, rise_3);
            at_1 = distance_1;
            walk_5 = _S33;
        }
        else
        {
            beyond_0 = distance_1;
            at_1 = at_2;
            walk_5 = walk_6;
            ahead_0 = rise_3;
        }
        i_1 = i_1 + i32(1);
    }
    return gtao_end_0(gtao_step_0(walk_5, normal_6, ahead_0), normal_6);
}

struct LinedDepth_0
{
     texel_2 : vec2<i32>,
     before_0 : vec2<f32>,
     center_0 : f32,
     after_0 : vec2<f32>,
};

fn LinedDepth_depth_0( this_2 : LinedDepth_0,  at_3 : vec2<i32>) -> f32
{
    var off_0 : vec2<i32> = at_3 - this_2.texel_2;
    var _S34 : i32 = off_0.x;
    var shown_0 : f32;
    if(_S34 == i32(0))
    {
        shown_0 = this_2.center_0;
    }
    else
    {
        if(_S34 == i32(-1))
        {
            shown_0 = this_2.before_0.x;
        }
        else
        {
            if(_S34 == i32(-2))
            {
                shown_0 = this_2.before_0.y;
            }
            else
            {
                if(_S34 == i32(1))
                {
                    shown_0 = this_2.after_0.x;
                }
                else
                {
                    shown_0 = this_2.after_0.y;
                }
            }
        }
    }
    return shown_0 + 0.0020000000949949026f * f32(off_0.y);
}

fn gtao_slope_0( before_1 : vec2<f32>,  center_1 : f32,  after_1 : vec2<f32>,  tolerance_0 : f32) -> f32
{
    var _S35 : f32 = before_1.x;
    var behind_0 : f32 = abs(2.0f * _S35 - before_1.y - center_1);
    var _S36 : f32 = after_1.x;
    var ahead_1 : f32 = abs(2.0f * _S36 - after_1.y - center_1);
    if(((min(behind_0, ahead_1)) > tolerance_0))
    {
        return 0.0f;
    }
    var _S37 : f32;
    if((ahead_1 < behind_0))
    {
        _S37 = _S36 - center_1;
    }
    else
    {
        _S37 = center_1 - _S35;
    }
    return _S37;
}

fn gtao_depth_slope_0( texels_1 : LinedDepth_0,  texel_3 : vec2<i32>,  step_0 : vec2<i32>,  depth_0 : f32,  tolerance_1 : f32) -> f32
{
    var _S38 : vec2<i32> = vec2<i32>(i32(2)) * step_0;
    return gtao_slope_0(vec2<f32>(LinedDepth_depth_0(texels_1, texel_3 - step_0), LinedDepth_depth_0(texels_1, texel_3 - _S38)), depth_0, vec2<f32>(LinedDepth_depth_0(texels_1, texel_3 + step_0), LinedDepth_depth_0(texels_1, texel_3 + _S38)), tolerance_1);
}

fn LinedDepth_position_0( this_3 : LinedDepth_0,  at_4 : vec2<i32>,  depth_1 : f32) -> vec3<f32>
{
    return vec3<f32>(0.019999999552965164f * f32(at_4.x), -0.019999999552965164f * f32(at_4.y), -1.0f) / vec3<f32>(depth_1);
}

fn gtao_normal_0( texels_2 : LinedDepth_0,  texel_4 : vec2<i32>,  depth_2 : f32,  nearness_3 : f32,  p_0 : vec3<f32>,  eye_0 : vec3<f32>) -> vec3<f32>
{
    const right_0 : vec2<i32> = vec2<i32>(i32(1), i32(0));
    const down_0 : vec2<i32> = vec2<i32>(i32(0), i32(1));
    var tolerance_2 : f32 = 0.0099999997764825821f * nearness_3;
    var n_0 : vec3<f32> = normalize(cross(LinedDepth_position_0(texels_2, texel_4 + right_0, depth_2 + gtao_depth_slope_0(texels_2, texel_4, right_0, depth_2, tolerance_2)) - p_0, LinedDepth_position_0(texels_2, texel_4 + down_0, depth_2 + gtao_depth_slope_0(texels_2, texel_4, down_0, depth_2, tolerance_2)) - p_0));
    var _S39 : vec3<f32>;
    if(((dot(n_0, p_0 - eye_0)) > 0.0f))
    {
        _S39 = - n_0;
    }
    else
    {
        _S39 = n_0;
    }
    return _S39;
}

struct VectorInputs_0
{
     at_5 : u32,
};

fn vector_inputs_0( case_index_0 : u32) -> VectorInputs_0
{
    var inputs_0 : VectorInputs_0;
    inputs_0.at_5 = u32(2) + case_index_0 * vectorInputs_0[i32(0)];
    return inputs_0;
}

fn VectorInputs_u32_0( this_4 : ptr<function, VectorInputs_0>) -> u32
{
    var word_0 : u32 = vectorInputs_0[(*this_4).at_5];
    (*this_4).at_5 = (*this_4).at_5 + u32(1);
    return word_0;
}

fn VectorInputs_f32_0( this_5 : ptr<function, VectorInputs_0>) -> f32
{
    var _S40 : u32 = VectorInputs_u32_0(&((*this_5)));
    return (bitcast<f32>((_S40)));
}

fn VectorInputs_f32x3_0( this_6 : ptr<function, VectorInputs_0>) -> vec3<f32>
{
    var x_1 : f32 = VectorInputs_f32_0(&((*this_6)));
    var y_0 : f32 = VectorInputs_f32_0(&((*this_6)));
    var z_0 : f32 = VectorInputs_f32_0(&((*this_6)));
    return vec3<f32>(x_1, y_0, z_0);
}

fn VectorInputs_f32x2_0( this_7 : ptr<function, VectorInputs_0>) -> vec2<f32>
{
    var x_2 : f32 = VectorInputs_f32_0(&((*this_7)));
    var y_1 : f32 = VectorInputs_f32_0(&((*this_7)));
    return vec2<f32>(x_2, y_1);
}

fn VectorInputs_i32_0( this_8 : ptr<function, VectorInputs_0>) -> i32
{
    var _S41 : u32 = VectorInputs_u32_0(&((*this_8)));
    return (bitcast<i32>((_S41)));
}

fn pair_input_0( inputs_1 : ptr<function, VectorInputs_0>) -> vec2<i32>
{
    var x_3 : i32 = VectorInputs_i32_0(&((*inputs_1)));
    var y_2 : i32 = VectorInputs_i32_0(&((*inputs_1)));
    return vec2<i32>(x_3, y_2);
}

struct GtaoSlice_0
{
     tangent_0 : vec3<f32>,
     normal_7 : vec2<f32>,
};

fn gtao_slice_0( to_eye_0 : vec3<f32>,  normal_8 : vec3<f32>,  direction_0 : vec3<f32>) -> GtaoSlice_0
{
    var slice_0 : GtaoSlice_0;
    var _S42 : vec3<f32> = normalize(direction_0 - vec3<f32>(dot(direction_0, to_eye_0)) * to_eye_0);
    slice_0.tangent_0 = _S42;
    slice_0.normal_7 = vec2<f32>(dot(normal_8, to_eye_0), dot(normal_8, _S42));
    return slice_0;
}

fn gtao_nearness_0( depth_3 : f32,  infinity_0 : f32) -> f32
{
    return max(depth_3 - infinity_0, 1.00000001168609742e-07f);
}

fn gtao_site_0( texel_5 : vec2<i32>,  last_0 : vec2<i32>) -> vec2<i32>
{
    return min(vec2<i32>(i32(2)) * texel_5 + vec2<i32>(i32(1)), last_0);
}

struct VectorOutputs_0
{
     at_6 : u32,
};

fn vector_outputs_0( case_index_1 : u32) -> VectorOutputs_0
{
    var outputs_0 : VectorOutputs_0;
    outputs_0.at_6 = case_index_1 * vectorInputs_0[i32(1)];
    return outputs_0;
}

fn VectorOutputs_put_0( this_9 : ptr<function, VectorOutputs_0>,  word_1 : u32)
{
    vectorOutputs_0[(*this_9).at_6] = word_1;
    (*this_9).at_6 = (*this_9).at_6 + u32(1);
    return;
}

fn VectorOutputs_put_1( this_10 : ptr<function, VectorOutputs_0>,  value_0 : f32)
{
    VectorOutputs_put_0(&((*this_10)), (bitcast<u32>((value_0))));
    return;
}

fn VectorOutputs_put_2( this_11 : ptr<function, VectorOutputs_0>,  value_1 : vec2<f32>)
{
    VectorOutputs_put_1(&((*this_11)), value_1.x);
    VectorOutputs_put_1(&((*this_11)), value_1.y);
    return;
}

fn VectorOutputs_put_3( this_12 : ptr<function, VectorOutputs_0>,  value_2 : vec3<f32>)
{
    VectorOutputs_put_1(&((*this_12)), value_2.x);
    VectorOutputs_put_1(&((*this_12)), value_2.y);
    VectorOutputs_put_1(&((*this_12)), value_2.z);
    return;
}

fn gtao_falloff_0( distance_2 : f32,  radius_0 : f32) -> f32
{
    return saturate((radius_0 - distance_2) / (radius_0 * 0.61500000953674316f));
}

fn gtao_rise_0( offset_0 : vec3<f32>,  normal_9 : vec3<f32>,  to_eye_1 : vec3<f32>,  radius_1 : f32) -> vec4<f32>
{
    var distance_3 : f32 = length(offset_0);
    var _S43 : f32 = dot(offset_0, normal_9);
    var cosines_0 : vec2<f32> = vec2<f32>(_S43, dot(offset_0, to_eye_1)) / vec2<f32>(max(distance_3, 9.99999997475242708e-07f));
    var _S44 : f32 = cosines_0.x;
    return vec4<f32>(_S44, gtao_falloff_0(distance_3, radius_1), mix(-1.0f, cosines_0.y, saturate(_S44 / 0.10000000149011612f)), gtao_falloff_0(_S43, radius_1) * gtao_falloff_0(distance_3, 3.0f * radius_1));
}

fn VectorOutputs_put_4( this_13 : ptr<function, VectorOutputs_0>,  value_3 : vec4<f32>)
{
    VectorOutputs_put_3(&((*this_13)), value_3.xyz);
    VectorOutputs_put_1(&((*this_13)), value_3.w);
    return;
}

fn bayer_rank_0( pixel_1 : vec2<u32>) -> u32
{
    var y_3 : u32 = ((pixel_1.y) & (u32(7)));
    var v_0 : u32 = ((((pixel_1.x) & (u32(7)))) ^ (y_3));
    return (((((((((((((v_0 & (u32(1)))) << (u32(5)))) | (((((y_3 & (u32(1)))) << (u32(4))))))) | (((((v_0 & (u32(2)))) << (u32(2))))))) | (((((y_3 & (u32(2)))) << (u32(1))))))) | (((((v_0 & (u32(4)))) >> (u32(1))))))) | (((((y_3 & (u32(4)))) >> (u32(2))))));
}

fn gtao_noise_0( pixel_2 : vec2<u32>) -> vec2<f32>
{
    var rank_0 : f32 = f32(((bayer_rank_0(pixel_2)) >> (u32(2))));
    return vec2<f32>((rank_0 + 0.5f) / 16.0f, fract(0.5f + rank_0 * 0.6180340051651001f));
}

fn gtao_blur_weight_0( offset_1 : vec2<i32>) -> f32
{
    var share_1 : vec2<f32> = select(vec2<f32>(1.0f), vec2<f32>(0.5f), (abs(offset_1)) == vec2<i32>(i32(2)));
    return share_1.x * share_1.y;
}

@compute
@workgroup_size(1, 1, 1)
fn gtao_test_main(@builtin(global_invocation_id) tid_0 : vec3<u32>)
{
    var _S45 : u32 = tid_0.x;
    var inputs_2 : VectorInputs_0 = vector_inputs_0(_S45);
    var toEye_0 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_2));
    var normal_10 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_2));
    var direction_1 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_2));
    var offset_2 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_2));
    var radius_2 : f32 = VectorInputs_f32_0(&(inputs_2));
    var rises_0 : vec2<f32> = VectorInputs_f32x2_0(&(inputs_2));
    var shares_0 : vec2<f32> = VectorInputs_f32x2_0(&(inputs_2));
    var next_1 : vec2<f32> = VectorInputs_f32x2_0(&(inputs_2));
    var nextShares_0 : vec2<f32> = VectorInputs_f32x2_0(&(inputs_2));
    var fronts_1 : vec2<f32> = VectorInputs_f32x2_0(&(inputs_2));
    var unders_1 : vec2<f32> = VectorInputs_f32x2_0(&(inputs_2));
    var body_1 : vec2<f32> = VectorInputs_f32x2_0(&(inputs_2));
    var cosine_0 : f32 = VectorInputs_f32_0(&(inputs_2));
    var pixel_3 : vec2<i32> = pair_input_0(&(inputs_2));
    var texel_6 : vec2<i32> = pair_input_0(&(inputs_2));
    var size_0 : vec2<i32> = pair_input_0(&(inputs_2));
    var before_2 : vec2<f32> = VectorInputs_f32x2_0(&(inputs_2));
    var center_2 : f32 = VectorInputs_f32_0(&(inputs_2));
    var after_2 : vec2<f32> = VectorInputs_f32x2_0(&(inputs_2));
    var tolerance_3 : f32 = VectorInputs_f32_0(&(inputs_2));
    var depth_4 : f32 = VectorInputs_f32_0(&(inputs_2));
    var infinity_1 : f32 = VectorInputs_f32_0(&(inputs_2));
    var walls_0 : TwoWalls_0;
    var _S46 : f32 = VectorInputs_f32_0(&(inputs_2));
    walls_0.nearness_0 = _S46;
    var _S47 : i32 = VectorInputs_i32_0(&(inputs_2));
    walls_0.edge_0 = _S47;
    var floorSide_0 : FloorSide_0;
    var _S48 : f32 = VectorInputs_f32_0(&(inputs_2));
    floorSide_0.foot_0 = _S48;
    var _S49 : f32 = VectorInputs_f32_0(&(inputs_2));
    floorSide_0.fade_0 = _S49;
    var _S50 : f32 = VectorInputs_f32_0(&(inputs_2));
    floorSide_0.height_0 = _S50;
    floorSide_0.body_0 = body_1;
    var _S51 : f32 = VectorInputs_f32_0(&(inputs_2));
    floorSide_0.girth_0 = _S51;
    var reach_2 : f32 = VectorInputs_f32_0(&(inputs_2));
    var shift_1 : f32 = VectorInputs_f32_0(&(inputs_2));
    var slice_1 : GtaoSlice_0 = gtao_slice_0(toEye_0, normal_10, direction_1);
    var other_0 : vec2<f32> = vec2<f32>(slice_1.normal_7.x, - slice_1.normal_7.y);
    var _S52 : f32 = rises_0.x;
    var _S53 : f32 = gtao_horizon_0(slice_1.normal_7, _S52);
    var _S54 : f32 = rises_0.y;
    var _S55 : f32 = gtao_horizon_0(other_0, _S54);
    var raised_1 : vec2<f32> = vec2<f32>(_S53, _S55);
    var nearness_4 : f32 = gtao_nearness_0(depth_4, infinity_1);
    var _S56 : vec2<i32> = vec2<i32>(i32(2));
    var _S57 : vec2<i32> = pixel_3 / _S56;
    var site_0 : vec2<i32> = gtao_site_0(_S57, size_0 - vec2<i32>(i32(1)));
    var _S58 : GtaoWalk_0 = gtao_walk_0(slice_1.normal_7);
    var _S59 : GtaoWalk_0 = gtao_walk_0(other_0);
    var met_1 : array<GtaoWalk_0, i32(2)>;
    met_1[i32(0)] = _S58;
    met_1[i32(1)] = _S59;
    met_1[i32(0)].fronts_0 = fronts_1;
    met_1[i32(1)].fronts_0 = fronts_1;
    met_1[i32(0)].unders_0 = unders_1;
    met_1[i32(1)].unders_0 = unders_1;
    var _S60 : GtaoWalk_0 = gtao_step_0(met_1[i32(0)], slice_1.normal_7, vec4<f32>(_S52, shares_0.x, body_1));
    var _S61 : GtaoWalk_0 = gtao_step_0(met_1[i32(1)], other_0, vec4<f32>(_S54, shares_0.y, body_1));
    var _S62 : vec4<f32> = vec4<f32>(next_1.x, nextShares_0.x, body_1);
    var _S63 : GtaoWalk_0 = gtao_step_0(_S60, slice_1.normal_7, _S62);
    var _S64 : vec4<f32> = vec4<f32>(next_1.y, nextShares_0.y, body_1);
    var _S65 : GtaoWalk_0 = gtao_step_0(_S61, other_0, _S64);
    var outputs_1 : VectorOutputs_0 = vector_outputs_0(_S45);
    VectorOutputs_put_0(&(outputs_1), u32(site_0.x));
    VectorOutputs_put_0(&(outputs_1), u32(site_0.y));
    VectorOutputs_put_1(&(outputs_1), gtao_slope_0(before_2, center_2, after_2, tolerance_3));
    var lined_0 : LinedDepth_0;
    lined_0.texel_2 = pixel_3;
    lined_0.before_0 = before_2;
    lined_0.center_0 = center_2;
    lined_0.after_0 = after_2;
    VectorOutputs_put_2(&(outputs_1), vec2<f32>(gtao_depth_slope_0(lined_0, pixel_3, vec2<i32>(i32(1), i32(0)), center_2, tolerance_3), gtao_depth_slope_0(lined_0, pixel_3, vec2<i32>(i32(0), i32(1)), center_2, tolerance_3)));
    VectorOutputs_put_3(&(outputs_1), gtao_normal_0(lined_0, pixel_3, center_2, center_2, LinedDepth_position_0(lined_0, pixel_3, center_2), vec3<f32>(0.0f)));
    VectorOutputs_put_3(&(outputs_1), slice_1.tangent_0);
    VectorOutputs_put_2(&(outputs_1), slice_1.normal_7);
    VectorOutputs_put_1(&(outputs_1), gtao_falloff_0(length(offset_2), radius_2));
    VectorOutputs_put_4(&(outputs_1), gtao_rise_0(offset_2, normal_10, toEye_0, radius_2));
    VectorOutputs_put_2(&(outputs_1), raised_1);
    VectorOutputs_put_1(&(outputs_1), gtao_arc_0(cosine_0));
    VectorOutputs_put_2(&(outputs_1), vec2<f32>(gtao_visible_0(slice_1.normal_7, _S53), gtao_visible_0(other_0, _S55)));
    VectorOutputs_put_2(&(outputs_1), vec2<f32>(_S58.left_0, _S59.left_0));
    VectorOutputs_put_2(&(outputs_1), vec2<f32>(_S58.hidden_0, _S59.hidden_0));
    VectorOutputs_put_2(&(outputs_1), _S58.fronts_0);
    VectorOutputs_put_2(&(outputs_1), _S58.unders_0);
    var _S66 : f32 = body_1.x;
    VectorOutputs_put_2(&(outputs_1), vec2<f32>(gtao_left_0(met_1[i32(0)], slice_1.normal_7, _S66), gtao_left_0(met_1[i32(1)], other_0, _S66)));
    VectorOutputs_put_2(&(outputs_1), vec2<f32>(_S60.left_0, _S61.left_0));
    VectorOutputs_put_2(&(outputs_1), vec2<f32>(_S60.hidden_0, _S61.hidden_0));
    VectorOutputs_put_2(&(outputs_1), vec2<f32>(_S63.raised_0, _S65.raised_0));
    VectorOutputs_put_2(&(outputs_1), vec2<f32>(_S63.share_0, _S65.share_0));
    VectorOutputs_put_2(&(outputs_1), vec2<f32>(_S63.hidden_0, _S65.hidden_0));
    VectorOutputs_put_2(&(outputs_1), _S60.fronts_0);
    VectorOutputs_put_2(&(outputs_1), _S60.unders_0);
    VectorOutputs_put_2(&(outputs_1), vec2<f32>(gtao_end_0(met_1[i32(0)], slice_1.normal_7), gtao_end_0(_S61, other_0)));
    VectorOutputs_put_0(&(outputs_1), select(u32(0), u32(1), gtao_jumps_0(_S60, _S62)));
    VectorOutputs_put_0(&(outputs_1), select(u32(0), u32(1), gtao_jumps_0(_S61, _S64)));
    VectorOutputs_put_1(&(outputs_1), gtao_side_0(floorSide_0, slice_1.normal_7, reach_2, shift_1));
    VectorOutputs_put_2(&(outputs_1), gtao_noise_0(vec2<u32>(pixel_3)));
    VectorOutputs_put_1(&(outputs_1), gtao_blur_weight_0(texel_6));
    VectorOutputs_put_1(&(outputs_1), nearness_4);
    VectorOutputs_put_1(&(outputs_1), gtao_same_surface_0(nearness_4, _S46));
    var _S67 : TwoWalls_0 = walls_0;
    var _S68 : vec2<i32> = size_0 / _S56;
    VectorOutputs_put_1(&(outputs_1), gtao_upsample_0(_S67, pixel_3, _S68, nearness_4));
    return;
}

