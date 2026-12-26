@binding(0) @group(0) var<storage, read> vectorInputs_0 : array<u32>;

@binding(1) @group(0) var<storage, read_write> vectorOutputs_0 : array<u32>;

struct TwoWalls_0
{
     nearness_0 : f32,
     edge_0 : i32,
};

struct GtaoOcclusionValues_0
{
     texels_0 : TwoWalls_0,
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

fn GtaoOcclusionValues_value_0( this_1 : GtaoOcclusionValues_0,  texel_1 : vec2<i32>,  nearness_1 : ptr<function, f32>) -> vec3<f32>
{
    var held_0 : vec2<f32> = TwoWalls_occlusion_0(this_1.texels_0, texel_1);
    (*nearness_1) = held_0.y;
    return vec3<f32>(held_0.x, 0.0f, 0.0f);
}

fn gtao_same_surface_0( nearness_2 : f32,  expected_0 : f32) -> f32
{
    var strayed_0 : f32 = (nearness_2 / max(expected_0, 1.00000001168609742e-07f) - 1.0f) / 0.0099999997764825821f;
    return 1.0f / (1.0f + strayed_0 * strayed_0);
}

fn gtao_upsample_values_0( texels_1 : GtaoOcclusionValues_0,  pixel_0 : vec2<i32>,  halfSize_0 : vec2<i32>,  nearness_3 : f32,  open_0 : vec3<f32>) -> vec3<f32>
{
    var _S3 : vec2<i32> = vec2<i32>(i32(1));
    var _S4 : vec2<i32> = pixel_0 - _S3;
    var _S5 : vec2<i32> = (_S4 >> (vec2<u32>(u32(1))));
    var _S6 : vec2<f32> = vec2<f32>(0.5f) * vec2<f32>((_S4 & (_S3)));
    var _S7 : vec3<f32> = vec3<f32>(0.0f);
    var range_0 : vec2<f32> = vec2<f32>(1.0e+06f, 0.0f);
    var i_0 : i32 = i32(0);
    var total_0 : vec3<f32> = _S7;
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
        var _S8 : vec2<i32> = _S5 + corner_0;
        var at_0 : vec2<i32> = clamp(_S8, vec2<i32>(i32(0)), halfSize_0 - _S3);
        var surface_0 : f32;
        var value_0 : vec3<f32> = GtaoOcclusionValues_value_0(texels_1, at_0, &(surface_0));
        var axis_0 : vec2<f32> = mix(vec2<f32>(1.0f) - _S6, _S6, vec2<f32>(corner_0));
        var weight_0 : f32 = axis_0.x * axis_0.y * gtao_same_surface_0(surface_0, nearness_3);
        var total_1 : vec3<f32> = total_0 + vec3<f32>(weight_0) * value_0;
        var weights_1 : f32 = weights_0 + weight_0;
        var reach_0 : vec2<f32>;
        if((any((at_0 != _S8))))
        {
            reach_0 = vec2<f32>(0.0f, 1.0e+06f);
        }
        else
        {
            reach_0 = vec2<f32>(surface_0);
        }
        var _S9 : vec2<f32> = vec2<f32>(min(range_0.x, reach_0.x), max(range_0.y, reach_0.y));
        var _S10 : i32 = i_0 + i32(1);
        range_0 = _S9;
        i_0 = _S10;
        total_0 = total_1;
        weights_0 = weights_1;
    }
    var _S11 : f32 = range_0.y;
    var _S12 : f32 = range_0.x;
    var slack_0 : f32 = 0.5f * (_S11 - _S12);
    return mix(open_0, total_0 / vec3<f32>(weights_0), vec3<f32>(gtao_same_surface_0(clamp(nearness_3, _S12 - slack_0, _S11 + slack_0), nearness_3)));
}

struct TwoWallsValues_0
{
     walls_0 : TwoWalls_0,
};

fn TwoWallsValues_value_0( this_2 : TwoWallsValues_0,  texel_2 : vec2<i32>,  nearness_4 : ptr<function, f32>) -> vec3<f32>
{
    var held_1 : vec2<f32> = TwoWalls_occlusion_0(this_2.walls_0, texel_2);
    (*nearness_4) = held_1.y;
    var _S13 : f32 = held_1.x;
    return vec3<f32>(_S13, - _S13, _S13 * _S13);
}

fn gtao_upsample_values_1( texels_2 : TwoWallsValues_0,  pixel_1 : vec2<i32>,  halfSize_1 : vec2<i32>,  nearness_5 : f32,  open_1 : vec3<f32>) -> vec3<f32>
{
    var _S14 : vec2<i32> = vec2<i32>(i32(1));
    var _S15 : vec2<i32> = pixel_1 - _S14;
    var _S16 : vec2<i32> = (_S15 >> (vec2<u32>(u32(1))));
    var _S17 : vec2<f32> = vec2<f32>(0.5f) * vec2<f32>((_S15 & (_S14)));
    var _S18 : vec3<f32> = vec3<f32>(0.0f);
    var range_1 : vec2<f32> = vec2<f32>(1.0e+06f, 0.0f);
    var i_1 : i32 = i32(0);
    var total_2 : vec3<f32> = _S18;
    var weights_2 : f32 = 0.0f;
    loop
    {
        if((i_1 < i32(4)))
        {
        }
        else
        {
            break;
        }
        var corner_1 : vec2<i32> = vec2<i32>((i_1 & (i32(1))), (i_1 >> (u32(1))));
        var _S19 : vec2<i32> = _S16 + corner_1;
        var at_1 : vec2<i32> = clamp(_S19, vec2<i32>(i32(0)), halfSize_1 - _S14);
        var surface_1 : f32;
        var value_1 : vec3<f32> = TwoWallsValues_value_0(texels_2, at_1, &(surface_1));
        var axis_1 : vec2<f32> = mix(vec2<f32>(1.0f) - _S17, _S17, vec2<f32>(corner_1));
        var weight_1 : f32 = axis_1.x * axis_1.y * gtao_same_surface_0(surface_1, nearness_5);
        var total_3 : vec3<f32> = total_2 + vec3<f32>(weight_1) * value_1;
        var weights_3 : f32 = weights_2 + weight_1;
        var reach_1 : vec2<f32>;
        if((any((at_1 != _S19))))
        {
            reach_1 = vec2<f32>(0.0f, 1.0e+06f);
        }
        else
        {
            reach_1 = vec2<f32>(surface_1);
        }
        var _S20 : vec2<f32> = vec2<f32>(min(range_1.x, reach_1.x), max(range_1.y, reach_1.y));
        var _S21 : i32 = i_1 + i32(1);
        range_1 = _S20;
        i_1 = _S21;
        total_2 = total_3;
        weights_2 = weights_3;
    }
    var _S22 : f32 = range_1.y;
    var _S23 : f32 = range_1.x;
    var slack_1 : f32 = 0.5f * (_S22 - _S23);
    return mix(open_1, total_2 / vec3<f32>(weights_2), vec3<f32>(gtao_same_surface_0(clamp(nearness_5, _S23 - slack_1, _S22 + slack_1), nearness_5)));
}

struct GtaoWalk_0
{
     raised_0 : f32,
     left_0 : f32,
     share_0 : f32,
     hidden_0 : f32,
     fronts_0 : vec2<f32>,
     unders_0 : vec2<f32>,
     open_2 : f32,
     way_0 : vec2<f32>,
};

struct FloorSide_0
{
     foot_0 : f32,
     fade_0 : f32,
     height_0 : f32,
     body_0 : vec2<f32>,
     girth_0 : f32,
};

fn gtao_horizon_0( normal_0 : vec2<f32>,  rise_0 : f32) -> f32
{
    var _S24 : f32 = max(length(normal_0), 9.99999997475242708e-07f);
    var facing_0 : vec2<f32> = normal_0 / vec2<f32>(_S24);
    var sine_0 : f32 = saturate(rise_0 / _S24);
    return facing_0.x * sine_0 - facing_0.y * sqrt(1.0f - sine_0 * sine_0);
}

fn gtao_arc_0( x_0 : f32) -> f32
{
    var a_0 : f32 = abs(x_0);
    var rest_0 : f32 = 1.0f - a_0;
    var arc_0 : f32 = rest_0 * sqrt(rest_0) * (1.5707963705062866f + a_0 * (0.35595250129699707f + a_0 * (0.011464400216937065f * a_0 - 0.052162598818540573f)));
    var _S25 : f32;
    if((x_0 < 0.0f))
    {
        _S25 = 3.1415927410125732f - arc_0;
    }
    else
    {
        _S25 = arc_0;
    }
    return _S25;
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
    var _S26 : f32 = gtao_horizon_0(normal_2, 0.0f);
    walk_0.open_2 = _S26;
    var _S27 : vec2<f32> = vec2<f32>(0.0f);
    walk_0.way_0 = _S27;
    walk_0.left_0 = gtao_visible_0(normal_2, _S26);
    walk_0.share_0 = 1.0f;
    walk_0.hidden_0 = 0.0f;
    walk_0.fronts_0 = vec2<f32>(-1.0f);
    walk_0.unders_0 = _S27;
    return walk_0;
}

fn gtao_jumps_0( walk_1 : GtaoWalk_0,  rise_1 : vec4<f32>) -> bool
{
    var _S28 : bool;
    if(((rise_1.x) > (walk_1.raised_0)))
    {
        _S28 = ((walk_1.share_0 - rise_1.y) > 0.30000001192092896f);
    }
    else
    {
        _S28 = false;
    }
    return _S28;
}

fn gtao_left_0( walk_2 : GtaoWalk_0,  normal_3 : vec2<f32>,  front_0 : f32) -> f32
{
    return min(walk_2.left_0, gtao_visible_0(normal_3, max(gtao_horizon_0(normal_3, walk_2.raised_0), front_0)));
}

fn gtao_visible_way_0( normal_4 : vec2<f32>,  horizon_1 : f32) -> vec2<f32>
{
    var h_1 : f32 = clamp(horizon_1, -1.0f, 1.0f);
    var _S29 : f32 = h_1 * h_1;
    var across_0 : f32 = sqrt(1.0f - _S29);
    var mixed_0 : f32 = across_0 * across_0 * across_0;
    var cubed_0 : f32 = _S29 * h_1;
    var _S30 : f32 = normal_4.x;
    var _S31 : f32 = normal_4.y;
    return vec2<f32>(_S30 * (1.0f - cubed_0) + _S31 * mixed_0, _S30 * mixed_0 + _S31 * (2.0f - 3.0f * h_1 + cubed_0)) / vec2<f32>(3.0f);
}

fn gtao_step_0( walk_3 : GtaoWalk_0,  normal_5 : vec2<f32>,  rise_2 : vec4<f32>) -> GtaoWalk_0
{
    var next_0 : GtaoWalk_0 = walk_3;
    var _S32 : f32 = max(walk_3.raised_0, rise_2.x);
    next_0.raised_0 = _S32;
    var _S33 : f32 = rise_2.y;
    next_0.share_0 = _S33;
    var _S34 : f32 = min(0.5f * (max(walk_3.share_0, _S33) + _S33), 2.0f * _S33);
    var over_0 : f32 = gtao_left_0(next_0, normal_5, -1.0f);
    var _S35 : f32 = rise_2.z;
    var _S36 : f32 = walk_3.fronts_0.x;
    var _S37 : f32 = min(_S35, min(_S36, walk_3.fronts_0.y));
    var _S38 : f32 = gtao_left_0(next_0, normal_5, _S37);
    next_0.left_0 = _S38;
    var _S39 : f32 = rise_2.w;
    var _S40 : f32 = walk_3.unders_0.x;
    var _S41 : f32 = max(_S39, max(_S40, walk_3.unders_0.y));
    next_0.hidden_0 = next_0.hidden_0 + ((walk_3.left_0 - over_0) * _S34 + (over_0 - _S38) * _S41);
    var _S42 : f32 = max(walk_3.open_2, gtao_horizon_0(normal_5, _S32));
    var _S43 : f32 = max(_S42, _S37);
    next_0.open_2 = _S43;
    var over_way_0 : vec2<f32> = gtao_visible_way_0(normal_5, _S42);
    next_0.way_0 = next_0.way_0 + ((gtao_visible_way_0(normal_5, walk_3.open_2) - over_way_0) * vec2<f32>(_S34) + (over_way_0 - gtao_visible_way_0(normal_5, _S43)) * vec2<f32>(_S41));
    next_0.fronts_0 = vec2<f32>(_S35, _S36);
    next_0.unders_0 = vec2<f32>(_S39, _S40);
    return next_0;
}

fn FloorSide_rise_0( this_3 : FloorSide_0,  distance_0 : f32) -> vec4<f32>
{
    var _S44 : f32 = max(distance_0 - this_3.foot_0, 0.0f);
    var _S45 : bool;
    if((_S44 > 0.0f))
    {
        _S45 = (_S44 < (this_3.girth_0));
    }
    else
    {
        _S45 = false;
    }
    var met_0 : vec2<f32>;
    if(_S45)
    {
        met_0 = this_3.body_0;
    }
    else
    {
        met_0 = vec2<f32>(-1.0f, 0.0f);
    }
    return vec4<f32>(this_3.height_0 * _S44 / (_S44 + 0.25f * this_3.fade_0), saturate(1.0f - _S44 / this_3.fade_0), met_0);
}

fn gtao_walked_0( side_0 : FloorSide_0,  normal_6 : vec2<f32>,  reach_2 : f32,  shift_0 : f32) -> GtaoWalk_0
{
    var _S46 : GtaoWalk_0 = gtao_walk_0(normal_6);
    const _S47 : vec4<f32> = vec4<f32>(0.0f, 1.0f, -1.0f, 0.0f);
    var beyond_0 : f32 = 0.0f;
    var at_2 : f32 = 0.0f;
    var walk_4 : GtaoWalk_0 = _S46;
    var ahead_0 : vec4<f32> = _S47;
    var i_2 : i32 = i32(0);
    var steps_0 : i32 = i32(0);
    loop
    {
        if((i_2 < i32(8)))
        {
        }
        else
        {
            break;
        }
        var search_0 : bool;
        if(((beyond_0 - at_2) > 1.5f))
        {
            search_0 = gtao_jumps_0(walk_4, ahead_0);
        }
        else
        {
            search_0 = false;
        }
        var _S48 : f32 = 0.5f * (at_2 + beyond_0);
        var distance_1 : f32;
        var at_3 : f32;
        var walk_5 : GtaoWalk_0;
        if(!search_0)
        {
            var _S49 : GtaoWalk_0 = gtao_step_0(walk_4, normal_6, ahead_0);
            var _S50 : f32 = f32(steps_0);
            var t_0 : f32 = (_S50 + shift_0) / 8.0f;
            var _S51 : i32 = steps_0 + i32(1);
            distance_1 = max(reach_2 * t_0 * sqrt(t_0), _S50 + 1.0f);
            walk_5 = _S49;
            at_3 = beyond_0;
            steps_0 = _S51;
        }
        else
        {
            distance_1 = _S48;
            walk_5 = walk_4;
            at_3 = at_2;
        }
        var rise_3 : vec4<f32> = FloorSide_rise_0(side_0, distance_1);
        var _S52 : bool;
        if(search_0)
        {
            _S52 = !gtao_jumps_0(walk_5, rise_3);
        }
        else
        {
            _S52 = false;
        }
        if(_S52)
        {
            var _S53 : GtaoWalk_0 = gtao_step_0(walk_5, normal_6, rise_3);
            at_2 = distance_1;
            walk_4 = _S53;
        }
        else
        {
            beyond_0 = distance_1;
            at_2 = at_3;
            walk_4 = walk_5;
            ahead_0 = rise_3;
        }
        i_2 = i_2 + i32(1);
    }
    return gtao_step_0(walk_4, normal_6, ahead_0);
}

fn gtao_upsample_0( texels_3 : TwoWalls_0,  pixel_2 : vec2<i32>,  halfSize_2 : vec2<i32>,  nearness_6 : f32) -> f32
{
    var values_0 : GtaoOcclusionValues_0;
    values_0.texels_0 = texels_3;
    return gtao_upsample_values_0(values_0, pixel_2, halfSize_2, nearness_6, vec3<f32>(1.0f, 0.0f, 0.0f)).x;
}

fn gtao_end_0( walk_6 : GtaoWalk_0,  normal_7 : vec2<f32>) -> f32
{
    var _S54 : f32 = walk_6.fronts_0.x;
    var two_0 : f32 = gtao_left_0(walk_6, normal_7, min(_S54, walk_6.fronts_0.y));
    var _S55 : f32 = walk_6.unders_0.x;
    return walk_6.hidden_0 + (walk_6.left_0 - two_0) * max(_S55, walk_6.unders_0.y) + 0.5f * (two_0 - gtao_left_0(walk_6, normal_7, _S54)) * _S55;
}

fn gtao_side_0( side_1 : FloorSide_0,  normal_8 : vec2<f32>,  reach_3 : f32,  shift_1 : f32) -> f32
{
    return gtao_end_0(gtao_walked_0(side_1, normal_8, reach_3, shift_1), normal_8);
}

struct LinedDepth_0
{
     texel_3 : vec2<i32>,
     before_0 : vec2<f32>,
     center_0 : f32,
     after_0 : vec2<f32>,
};

fn LinedDepth_depth_0( this_4 : LinedDepth_0,  at_4 : vec2<i32>) -> f32
{
    var off_0 : vec2<i32> = at_4 - this_4.texel_3;
    var _S56 : i32 = off_0.x;
    var shown_0 : f32;
    if(_S56 == i32(0))
    {
        shown_0 = this_4.center_0;
    }
    else
    {
        if(_S56 == i32(-1))
        {
            shown_0 = this_4.before_0.x;
        }
        else
        {
            if(_S56 == i32(-2))
            {
                shown_0 = this_4.before_0.y;
            }
            else
            {
                if(_S56 == i32(1))
                {
                    shown_0 = this_4.after_0.x;
                }
                else
                {
                    shown_0 = this_4.after_0.y;
                }
            }
        }
    }
    return shown_0 + 0.0020000000949949026f * f32(off_0.y);
}

fn gtao_slope_0( before_1 : vec2<f32>,  center_1 : f32,  after_1 : vec2<f32>,  tolerance_0 : f32) -> f32
{
    var _S57 : f32 = before_1.x;
    var behind_0 : f32 = abs(2.0f * _S57 - before_1.y - center_1);
    var _S58 : f32 = after_1.x;
    var ahead_1 : f32 = abs(2.0f * _S58 - after_1.y - center_1);
    if(((min(behind_0, ahead_1)) > tolerance_0))
    {
        return 0.0f;
    }
    var _S59 : f32;
    if((ahead_1 < behind_0))
    {
        _S59 = _S58 - center_1;
    }
    else
    {
        _S59 = center_1 - _S57;
    }
    return _S59;
}

fn gtao_depth_slope_0( texels_4 : LinedDepth_0,  texel_4 : vec2<i32>,  step_0 : vec2<i32>,  depth_0 : f32,  tolerance_1 : f32) -> f32
{
    var _S60 : vec2<i32> = vec2<i32>(i32(2)) * step_0;
    return gtao_slope_0(vec2<f32>(LinedDepth_depth_0(texels_4, texel_4 - step_0), LinedDepth_depth_0(texels_4, texel_4 - _S60)), depth_0, vec2<f32>(LinedDepth_depth_0(texels_4, texel_4 + step_0), LinedDepth_depth_0(texels_4, texel_4 + _S60)), tolerance_1);
}

fn LinedDepth_position_0( this_5 : LinedDepth_0,  at_5 : vec2<i32>,  depth_1 : f32) -> vec3<f32>
{
    return vec3<f32>(0.019999999552965164f * f32(at_5.x), -0.019999999552965164f * f32(at_5.y), -1.0f) / vec3<f32>(depth_1);
}

fn gtao_normal_0( texels_5 : LinedDepth_0,  texel_5 : vec2<i32>,  depth_2 : f32,  nearness_7 : f32,  p_0 : vec3<f32>,  eye_0 : vec3<f32>) -> vec3<f32>
{
    const right_0 : vec2<i32> = vec2<i32>(i32(1), i32(0));
    const down_0 : vec2<i32> = vec2<i32>(i32(0), i32(1));
    var tolerance_2 : f32 = 0.0099999997764825821f * nearness_7;
    var n_0 : vec3<f32> = normalize(cross(LinedDepth_position_0(texels_5, texel_5 + right_0, depth_2 + gtao_depth_slope_0(texels_5, texel_5, right_0, depth_2, tolerance_2)) - p_0, LinedDepth_position_0(texels_5, texel_5 + down_0, depth_2 + gtao_depth_slope_0(texels_5, texel_5, down_0, depth_2, tolerance_2)) - p_0));
    var _S61 : vec3<f32>;
    if(((dot(n_0, p_0 - eye_0)) > 0.0f))
    {
        _S61 = - n_0;
    }
    else
    {
        _S61 = n_0;
    }
    return _S61;
}

struct VectorInputs_0
{
     at_6 : u32,
};

fn vector_inputs_0( case_index_0 : u32) -> VectorInputs_0
{
    var inputs_0 : VectorInputs_0;
    inputs_0.at_6 = u32(2) + case_index_0 * vectorInputs_0[i32(0)];
    return inputs_0;
}

fn VectorInputs_u32_0( this_6 : ptr<function, VectorInputs_0>) -> u32
{
    var word_0 : u32 = vectorInputs_0[(*this_6).at_6];
    (*this_6).at_6 = (*this_6).at_6 + u32(1);
    return word_0;
}

fn VectorInputs_f32_0( this_7 : ptr<function, VectorInputs_0>) -> f32
{
    var _S62 : u32 = VectorInputs_u32_0(&((*this_7)));
    return (bitcast<f32>((_S62)));
}

fn VectorInputs_f32x3_0( this_8 : ptr<function, VectorInputs_0>) -> vec3<f32>
{
    var x_1 : f32 = VectorInputs_f32_0(&((*this_8)));
    var y_0 : f32 = VectorInputs_f32_0(&((*this_8)));
    var z_0 : f32 = VectorInputs_f32_0(&((*this_8)));
    return vec3<f32>(x_1, y_0, z_0);
}

fn VectorInputs_f32x2_0( this_9 : ptr<function, VectorInputs_0>) -> vec2<f32>
{
    var x_2 : f32 = VectorInputs_f32_0(&((*this_9)));
    var y_1 : f32 = VectorInputs_f32_0(&((*this_9)));
    return vec2<f32>(x_2, y_1);
}

fn VectorInputs_i32_0( this_10 : ptr<function, VectorInputs_0>) -> i32
{
    var _S63 : u32 = VectorInputs_u32_0(&((*this_10)));
    return (bitcast<i32>((_S63)));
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
     normal_9 : vec2<f32>,
};

fn gtao_slice_0( to_eye_0 : vec3<f32>,  normal_10 : vec3<f32>,  direction_0 : vec3<f32>) -> GtaoSlice_0
{
    var slice_0 : GtaoSlice_0;
    var _S64 : vec3<f32> = normalize(direction_0 - vec3<f32>(dot(direction_0, to_eye_0)) * to_eye_0);
    slice_0.tangent_0 = _S64;
    slice_0.normal_9 = vec2<f32>(dot(normal_10, to_eye_0), dot(normal_10, _S64));
    return slice_0;
}

fn gtao_nearness_0( depth_3 : f32,  infinity_0 : f32) -> f32
{
    return max(depth_3 - infinity_0, 1.00000001168609742e-07f);
}

fn gtao_site_0( texel_6 : vec2<i32>,  last_0 : vec2<i32>) -> vec2<i32>
{
    return min(vec2<i32>(i32(2)) * texel_6 + vec2<i32>(i32(1)), last_0);
}

struct VectorOutputs_0
{
     at_7 : u32,
};

fn vector_outputs_0( case_index_1 : u32) -> VectorOutputs_0
{
    var outputs_0 : VectorOutputs_0;
    outputs_0.at_7 = case_index_1 * vectorInputs_0[i32(1)];
    return outputs_0;
}

fn VectorOutputs_put_0( this_11 : ptr<function, VectorOutputs_0>,  word_1 : u32)
{
    vectorOutputs_0[(*this_11).at_7] = word_1;
    (*this_11).at_7 = (*this_11).at_7 + u32(1);
    return;
}

fn VectorOutputs_put_1( this_12 : ptr<function, VectorOutputs_0>,  value_2 : f32)
{
    VectorOutputs_put_0(&((*this_12)), (bitcast<u32>((value_2))));
    return;
}

fn VectorOutputs_put_2( this_13 : ptr<function, VectorOutputs_0>,  value_3 : vec2<f32>)
{
    VectorOutputs_put_1(&((*this_13)), value_3.x);
    VectorOutputs_put_1(&((*this_13)), value_3.y);
    return;
}

fn VectorOutputs_put_3( this_14 : ptr<function, VectorOutputs_0>,  value_4 : vec3<f32>)
{
    VectorOutputs_put_1(&((*this_14)), value_4.x);
    VectorOutputs_put_1(&((*this_14)), value_4.y);
    VectorOutputs_put_1(&((*this_14)), value_4.z);
    return;
}

fn gtao_falloff_0( distance_2 : f32,  radius_0 : f32) -> f32
{
    return saturate((radius_0 - distance_2) / (radius_0 * 0.61500000953674316f));
}

fn gtao_rise_0( offset_0 : vec3<f32>,  normal_11 : vec3<f32>,  to_eye_1 : vec3<f32>,  radius_1 : f32) -> vec4<f32>
{
    var distance_3 : f32 = length(offset_0);
    var _S65 : f32 = dot(offset_0, normal_11);
    var cosines_0 : vec2<f32> = vec2<f32>(_S65, dot(offset_0, to_eye_1)) / vec2<f32>(max(distance_3, 9.99999997475242708e-07f));
    var _S66 : f32 = cosines_0.x;
    return vec4<f32>(_S66, gtao_falloff_0(distance_3, radius_1), mix(-1.0f, cosines_0.y, saturate(_S66 / 0.10000000149011612f)), gtao_falloff_0(_S65, radius_1) * gtao_falloff_0(distance_3, 3.0f * radius_1));
}

fn VectorOutputs_put_4( this_15 : ptr<function, VectorOutputs_0>,  value_5 : vec4<f32>)
{
    VectorOutputs_put_3(&((*this_15)), value_5.xyz);
    VectorOutputs_put_1(&((*this_15)), value_5.w);
    return;
}

fn bayer_rank_0( pixel_3 : vec2<u32>) -> u32
{
    var y_3 : u32 = ((pixel_3.y) & (u32(7)));
    var v_0 : u32 = ((((pixel_3.x) & (u32(7)))) ^ (y_3));
    return (((((((((((((v_0 & (u32(1)))) << (u32(5)))) | (((((y_3 & (u32(1)))) << (u32(4))))))) | (((((v_0 & (u32(2)))) << (u32(2))))))) | (((((y_3 & (u32(2)))) << (u32(1))))))) | (((((v_0 & (u32(4)))) >> (u32(1))))))) | (((((y_3 & (u32(4)))) >> (u32(2))))));
}

fn gtao_noise_0( pixel_4 : vec2<u32>) -> vec2<f32>
{
    var rank_0 : f32 = f32(((bayer_rank_0(pixel_4)) >> (u32(2))));
    return vec2<f32>((rank_0 + 0.5f) / 16.0f, fract(0.5f + rank_0 * 0.6180340051651001f));
}

fn gtao_blur_weight_0( offset_1 : vec2<i32>) -> f32
{
    var share_1 : vec2<f32> = select(vec2<f32>(1.0f), vec2<f32>(0.5f), (abs(offset_1)) == vec2<i32>(i32(2)));
    return share_1.x * share_1.y;
}

fn gtao_end_way_0( walk_7 : GtaoWalk_0,  normal_12 : vec2<f32>) -> vec2<f32>
{
    var _S67 : f32 = walk_7.fronts_0.x;
    var two_1 : vec2<f32> = gtao_visible_way_0(normal_12, max(walk_7.open_2, min(_S67, walk_7.fronts_0.y)));
    var _S68 : f32 = walk_7.unders_0.x;
    return walk_7.way_0 + (gtao_visible_way_0(normal_12, walk_7.open_2) - two_1) * vec2<f32>(max(_S68, walk_7.unders_0.y)) + vec2<f32>(0.5f) * (two_1 - gtao_visible_way_0(normal_12, max(walk_7.open_2, _S67))) * vec2<f32>(_S68);
}

@compute
@workgroup_size(1, 1, 1)
fn gtao_test_main(@builtin(global_invocation_id) tid_0 : vec3<u32>)
{
    var _S69 : u32 = tid_0.x;
    var inputs_2 : VectorInputs_0 = vector_inputs_0(_S69);
    var toEye_0 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_2));
    var normal_13 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_2));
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
    var pixel_5 : vec2<i32> = pair_input_0(&(inputs_2));
    var texel_7 : vec2<i32> = pair_input_0(&(inputs_2));
    var size_0 : vec2<i32> = pair_input_0(&(inputs_2));
    var before_2 : vec2<f32> = VectorInputs_f32x2_0(&(inputs_2));
    var center_2 : f32 = VectorInputs_f32_0(&(inputs_2));
    var after_2 : vec2<f32> = VectorInputs_f32x2_0(&(inputs_2));
    var tolerance_3 : f32 = VectorInputs_f32_0(&(inputs_2));
    var depth_4 : f32 = VectorInputs_f32_0(&(inputs_2));
    var infinity_1 : f32 = VectorInputs_f32_0(&(inputs_2));
    var walls_1 : TwoWalls_0;
    var _S70 : f32 = VectorInputs_f32_0(&(inputs_2));
    walls_1.nearness_0 = _S70;
    var _S71 : i32 = VectorInputs_i32_0(&(inputs_2));
    walls_1.edge_0 = _S71;
    var floorSide_0 : FloorSide_0;
    var _S72 : f32 = VectorInputs_f32_0(&(inputs_2));
    floorSide_0.foot_0 = _S72;
    var _S73 : f32 = VectorInputs_f32_0(&(inputs_2));
    floorSide_0.fade_0 = _S73;
    var _S74 : f32 = VectorInputs_f32_0(&(inputs_2));
    floorSide_0.height_0 = _S74;
    floorSide_0.body_0 = body_1;
    var _S75 : f32 = VectorInputs_f32_0(&(inputs_2));
    floorSide_0.girth_0 = _S75;
    var reach_4 : f32 = VectorInputs_f32_0(&(inputs_2));
    var shift_2 : f32 = VectorInputs_f32_0(&(inputs_2));
    var slice_1 : GtaoSlice_0 = gtao_slice_0(toEye_0, normal_13, direction_1);
    var other_0 : vec2<f32> = vec2<f32>(slice_1.normal_9.x, - slice_1.normal_9.y);
    var _S76 : f32 = rises_0.x;
    var _S77 : f32 = gtao_horizon_0(slice_1.normal_9, _S76);
    var _S78 : f32 = rises_0.y;
    var _S79 : f32 = gtao_horizon_0(other_0, _S78);
    var raised_1 : vec2<f32> = vec2<f32>(_S77, _S79);
    var nearness_8 : f32 = gtao_nearness_0(depth_4, infinity_1);
    var _S80 : vec2<i32> = vec2<i32>(i32(2));
    var _S81 : vec2<i32> = pixel_5 / _S80;
    var site_0 : vec2<i32> = gtao_site_0(_S81, size_0 - vec2<i32>(i32(1)));
    var _S82 : GtaoWalk_0 = gtao_walk_0(slice_1.normal_9);
    var _S83 : GtaoWalk_0 = gtao_walk_0(other_0);
    var met_1 : array<GtaoWalk_0, i32(2)>;
    met_1[i32(0)] = _S82;
    met_1[i32(1)] = _S83;
    met_1[i32(0)].fronts_0 = fronts_1;
    met_1[i32(1)].fronts_0 = fronts_1;
    met_1[i32(0)].unders_0 = unders_1;
    met_1[i32(1)].unders_0 = unders_1;
    var _S84 : GtaoWalk_0 = gtao_step_0(met_1[i32(0)], slice_1.normal_9, vec4<f32>(_S76, shares_0.x, body_1));
    var _S85 : GtaoWalk_0 = gtao_step_0(met_1[i32(1)], other_0, vec4<f32>(_S78, shares_0.y, body_1));
    var _S86 : vec4<f32> = vec4<f32>(next_1.x, nextShares_0.x, body_1);
    var _S87 : GtaoWalk_0 = gtao_step_0(_S84, slice_1.normal_9, _S86);
    var _S88 : vec4<f32> = vec4<f32>(next_1.y, nextShares_0.y, body_1);
    var _S89 : GtaoWalk_0 = gtao_step_0(_S85, other_0, _S88);
    var outputs_1 : VectorOutputs_0 = vector_outputs_0(_S69);
    VectorOutputs_put_0(&(outputs_1), u32(site_0.x));
    VectorOutputs_put_0(&(outputs_1), u32(site_0.y));
    VectorOutputs_put_1(&(outputs_1), gtao_slope_0(before_2, center_2, after_2, tolerance_3));
    var lined_0 : LinedDepth_0;
    lined_0.texel_3 = pixel_5;
    lined_0.before_0 = before_2;
    lined_0.center_0 = center_2;
    lined_0.after_0 = after_2;
    VectorOutputs_put_2(&(outputs_1), vec2<f32>(gtao_depth_slope_0(lined_0, pixel_5, vec2<i32>(i32(1), i32(0)), center_2, tolerance_3), gtao_depth_slope_0(lined_0, pixel_5, vec2<i32>(i32(0), i32(1)), center_2, tolerance_3)));
    VectorOutputs_put_3(&(outputs_1), gtao_normal_0(lined_0, pixel_5, center_2, center_2, LinedDepth_position_0(lined_0, pixel_5, center_2), vec3<f32>(0.0f)));
    VectorOutputs_put_3(&(outputs_1), slice_1.tangent_0);
    VectorOutputs_put_2(&(outputs_1), slice_1.normal_9);
    VectorOutputs_put_1(&(outputs_1), gtao_falloff_0(length(offset_2), radius_2));
    VectorOutputs_put_4(&(outputs_1), gtao_rise_0(offset_2, normal_13, toEye_0, radius_2));
    VectorOutputs_put_2(&(outputs_1), raised_1);
    VectorOutputs_put_1(&(outputs_1), gtao_arc_0(cosine_0));
    VectorOutputs_put_2(&(outputs_1), vec2<f32>(gtao_visible_0(slice_1.normal_9, _S77), gtao_visible_0(other_0, _S79)));
    VectorOutputs_put_2(&(outputs_1), vec2<f32>(_S82.left_0, _S83.left_0));
    VectorOutputs_put_2(&(outputs_1), vec2<f32>(_S82.hidden_0, _S83.hidden_0));
    VectorOutputs_put_2(&(outputs_1), _S82.fronts_0);
    VectorOutputs_put_2(&(outputs_1), _S82.unders_0);
    var _S90 : f32 = body_1.x;
    VectorOutputs_put_2(&(outputs_1), vec2<f32>(gtao_left_0(met_1[i32(0)], slice_1.normal_9, _S90), gtao_left_0(met_1[i32(1)], other_0, _S90)));
    VectorOutputs_put_2(&(outputs_1), vec2<f32>(_S84.left_0, _S85.left_0));
    VectorOutputs_put_2(&(outputs_1), vec2<f32>(_S84.hidden_0, _S85.hidden_0));
    VectorOutputs_put_2(&(outputs_1), vec2<f32>(_S87.raised_0, _S89.raised_0));
    VectorOutputs_put_2(&(outputs_1), vec2<f32>(_S87.share_0, _S89.share_0));
    VectorOutputs_put_2(&(outputs_1), vec2<f32>(_S87.hidden_0, _S89.hidden_0));
    VectorOutputs_put_2(&(outputs_1), _S84.fronts_0);
    VectorOutputs_put_2(&(outputs_1), _S84.unders_0);
    VectorOutputs_put_2(&(outputs_1), vec2<f32>(gtao_end_0(met_1[i32(0)], slice_1.normal_9), gtao_end_0(_S85, other_0)));
    VectorOutputs_put_0(&(outputs_1), select(u32(0), u32(1), gtao_jumps_0(_S84, _S86)));
    VectorOutputs_put_0(&(outputs_1), select(u32(0), u32(1), gtao_jumps_0(_S85, _S88)));
    VectorOutputs_put_1(&(outputs_1), gtao_side_0(floorSide_0, slice_1.normal_9, reach_4, shift_2));
    VectorOutputs_put_2(&(outputs_1), gtao_noise_0(vec2<u32>(pixel_5)));
    VectorOutputs_put_1(&(outputs_1), gtao_blur_weight_0(texel_7));
    VectorOutputs_put_1(&(outputs_1), nearness_8);
    VectorOutputs_put_1(&(outputs_1), gtao_same_surface_0(nearness_8, _S70));
    var _S91 : TwoWalls_0 = walls_1;
    var _S92 : vec2<i32> = size_0 / _S80;
    VectorOutputs_put_1(&(outputs_1), gtao_upsample_0(_S91, pixel_5, _S92, nearness_8));
    VectorOutputs_put_2(&(outputs_1), gtao_visible_way_0(slice_1.normal_9, _S77));
    VectorOutputs_put_2(&(outputs_1), gtao_visible_way_0(other_0, _S79));
    VectorOutputs_put_2(&(outputs_1), vec2<f32>(_S87.open_2, _S89.open_2));
    VectorOutputs_put_2(&(outputs_1), _S87.way_0);
    VectorOutputs_put_2(&(outputs_1), _S89.way_0);
    VectorOutputs_put_2(&(outputs_1), gtao_end_way_0(met_1[i32(0)], slice_1.normal_9));
    VectorOutputs_put_2(&(outputs_1), gtao_end_way_0(_S85, other_0));
    VectorOutputs_put_2(&(outputs_1), gtao_end_way_0(gtao_walked_0(floorSide_0, slice_1.normal_9, reach_4, shift_2), slice_1.normal_9));
    var values_1 : TwoWallsValues_0;
    values_1.walls_0 = walls_1;
    var _S93 : TwoWallsValues_0 = values_1;
    var _S94 : vec2<i32> = size_0 / _S80;
    VectorOutputs_put_3(&(outputs_1), gtao_upsample_values_1(_S93, pixel_5, _S94, nearness_8, vec3<f32>(0.0f, 0.5f, 0.0f)));
    return;
}

