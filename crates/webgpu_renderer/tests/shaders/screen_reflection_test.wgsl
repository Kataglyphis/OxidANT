@binding(0) @group(0) var<storage, read> vectorInputs_0 : array<u32>;

@binding(1) @group(0) var<storage, read_write> vectorOutputs_0 : array<u32>;

struct SsrHit_0
{
     place_0 : vec3<f32>,
     share_0 : f32,
};

struct WallOnFloor_0
{
     size_0 : vec2<i32>,
     floorLine_0 : vec2<f32>,
     low_0 : vec2<i32>,
     high_0 : vec2<i32>,
     wall_0 : f32,
};

struct SsrRay_0
{
     start_0 : vec3<f32>,
     step_0 : vec3<f32>,
     reach_0 : f32,
};

fn ssr_level_size_0( size_1 : vec2<i32>,  level_0 : i32) -> vec2<i32>
{
    return max((size_1 >> (vec2<u32>(u32(level_0)))), vec2<i32>(i32(1), i32(1)));
}

fn ssr_texel_0( ray_0 : SsrRay_0,  t_0 : f32,  size_2 : vec2<i32>,  level_1 : i32) -> vec2<i32>
{
    var _S1 : vec2<f32> = ray_0.step_0.xy;
    var _S2 : vec2<i32> = vec2<i32>(i32(1));
    return min(((clamp(vec2<i32>(floor(ray_0.start_0.xy + _S1 * vec2<f32>(t_0) + vec2<f32>(0.0099999997764825821f) * vec2<f32>((vec2<i32>(sign((_S1))))))), vec2<i32>(i32(0), i32(0)), size_2 - _S2)) >> (vec2<u32>(u32(level_1)))), ssr_level_size_0(size_2, level_1) - _S2);
}

fn ssr_way_0( border_0 : f32,  start_1 : f32,  step_1 : f32) -> f32
{
    var _S3 : f32;
    if(step_1 == 0.0f)
    {
        _S3 = 1.0e+09f;
    }
    else
    {
        _S3 = (border_0 - start_1) / step_1;
    }
    return _S3;
}

fn ssr_leaves_0( ray_1 : SsrRay_0,  texel_0 : vec2<i32>,  size_3 : vec2<i32>,  level_2 : i32) -> f32
{
    var count_0 : vec2<i32> = ssr_level_size_0(size_3, level_2);
    var _S4 : u32 = u32(level_2);
    var low_1 : vec2<i32> = (texel_0 << (vec2<u32>(_S4)));
    var _S5 : i32;
    if(((texel_0.x + i32(1)) >= (count_0.x)))
    {
        _S5 = size_3.x;
    }
    else
    {
        _S5 = low_1.x + ((i32(1) << (_S4)));
    }
    var _S6 : i32;
    if(((texel_0.y + i32(1)) >= (count_0.y)))
    {
        _S6 = size_3.y;
    }
    else
    {
        _S6 = low_1.y + ((i32(1) << (_S4)));
    }
    var _S7 : f32 = ray_1.step_0.x;
    if((_S7 > 0.0f))
    {
    }
    else
    {
        _S5 = low_1.x;
    }
    var _S8 : f32 = ssr_way_0(f32(_S5), ray_1.start_0.x, _S7);
    var _S9 : f32 = ray_1.step_0.y;
    if((_S9 > 0.0f))
    {
        _S5 = _S6;
    }
    else
    {
        _S5 = low_1.y;
    }
    return min(_S8, ssr_way_0(f32(_S5), ray_1.start_0.y, _S9));
}

fn WallOnFloor_nearest_0( this_0 : WallOnFloor_0,  texel_1 : vec2<i32>,  level_3 : i32) -> f32
{
    var count_1 : vec2<i32> = ssr_level_size_0(this_0.size_0, level_3);
    var _S10 : u32 = u32(level_3);
    var from_0 : vec2<i32> = (texel_1 << (vec2<u32>(_S10)));
    var _S11 : i32 = texel_1.x + i32(1);
    var _S12 : i32;
    if((_S11 >= (count_1.x)))
    {
        _S12 = this_0.size_0.x;
    }
    else
    {
        _S12 = (_S11 << (_S10));
    }
    var _S13 : i32 = texel_1.y + i32(1);
    var _S14 : i32;
    if((_S13 >= (count_1.y)))
    {
        _S14 = this_0.size_0.y;
    }
    else
    {
        _S14 = (_S13 << (_S10));
    }
    var past_0 : vec2<i32> = vec2<i32>(_S12, _S14);
    var lowest_0 : f32 = this_0.floorLine_0.x + this_0.floorLine_0.y * (f32(_S14) - 0.5f);
    var meets_0 : bool;
    if((all(((from_0 < (this_0.high_0))))))
    {
        meets_0 = (all(((past_0 > (this_0.low_0)))));
    }
    else
    {
        meets_0 = false;
    }
    var _S15 : f32;
    if(meets_0)
    {
        _S15 = this_0.wall_0;
    }
    else
    {
        _S15 = 0.0f;
    }
    return max(max(lowest_0, _S15), 0.0f);
}

fn ssr_back_0( depth_0 : f32,  infinity_0 : f32) -> f32
{
    return infinity_0 + (depth_0 - infinity_0) / 1.0299999713897705f;
}

fn fullscreen_uv_to_ndc_0( uv_0 : vec2<f32>) -> vec2<f32>
{
    return vec2<f32>(uv_0.x * 2.0f - 1.0f, 1.0f - uv_0.y * 2.0f);
}

fn ssr_rise_0( plane_0 : vec4<f32>,  uv_1 : vec2<f32>,  depth_1 : f32) -> f32
{
    return dot(plane_0, vec4<f32>(fullscreen_uv_to_ndc_0(uv_1), depth_1, 1.0f));
}

fn ssr_march_0( depths_0 : WallOnFloor_0,  size_4 : vec2<i32>,  levels_0 : i32,  ray_2 : SsrRay_0,  plane_1 : vec4<f32>,  infinity_1 : f32,  steps_0 : i32) -> SsrHit_0
{
    var hit_0 : SsrHit_0;
    hit_0.place_0 = ray_2.start_0;
    hit_0.share_0 = 0.0f;
    var t_1 : f32 = ssr_leaves_0(ray_2, ssr_texel_0(ray_2, 0.0f, size_4, i32(0)), size_4, i32(0));
    var i_0 : i32 = i32(0);
    var level_4 : i32 = i32(0);
    loop
    {
        var _S16 : bool;
        if((i_0 < steps_0))
        {
            _S16 = (t_1 < (ray_2.reach_0));
        }
        else
        {
            _S16 = false;
        }
        if(_S16)
        {
        }
        else
        {
            break;
        }
        var texel_2 : vec2<i32> = ssr_texel_0(ray_2, t_1, size_4, level_4);
        var _S17 : f32 = max(min(ssr_leaves_0(ray_2, texel_2, size_4, level_4), ray_2.reach_0), t_1);
        var _S18 : f32 = ray_2.start_0.z;
        var _S19 : f32 = ray_2.step_0.z;
        var enters_0 : f32 = _S18 + _S19 * t_1;
        var leaves_0 : f32 = _S18 + _S19 * _S17;
        var nearest_0 : f32 = WallOnFloor_nearest_0(depths_0, texel_2, level_4);
        if(((min(enters_0, leaves_0)) > nearest_0))
        {
            var _S20 : i32 = min(level_4 + i32(1), levels_0 - i32(1));
            t_1 = _S17;
            level_4 = _S20;
            i_0 = i_0 + i32(1);
            continue;
        }
        var falls_0 : f32;
        if((enters_0 > nearest_0))
        {
            falls_0 = clamp((nearest_0 - _S18) / _S19, t_1, _S17);
        }
        else
        {
            falls_0 = t_1;
        }
        if((level_4 > i32(0)))
        {
            var _S21 : i32 = level_4 - i32(1);
            t_1 = falls_0;
            level_4 = _S21;
            i_0 = i_0 + i32(1);
            continue;
        }
        var back_0 : f32 = ssr_back_0(nearest_0, infinity_1);
        var _S22 : f32 = min(max(enters_0, leaves_0), nearest_0);
        var uv_2 : vec2<f32> = (vec2<f32>(texel_2) + vec2<f32>(0.5f)) / vec2<f32>(size_4);
        var _S23 : bool;
        if((nearest_0 > 0.0f))
        {
            _S23 = (_S22 > back_0);
        }
        else
        {
            _S23 = false;
        }
        var _S24 : bool;
        if(_S23)
        {
            _S24 = ((ssr_rise_0(plane_1, uv_2, nearest_0)) > 0.0020000000949949026f);
        }
        else
        {
            _S24 = false;
        }
        if(_S24)
        {
            hit_0.place_0 = ray_2.start_0 + ray_2.step_0 * vec3<f32>(falls_0);
            hit_0.share_0 = saturate(2.0f * (_S22 - back_0) / (nearest_0 - back_0));
            return hit_0;
        }
        t_1 = _S17;
        i_0 = i_0 + i32(1);
    }
    return hit_0;
}

struct VectorInputs_0
{
     at_0 : u32,
};

fn vector_inputs_0( case_index_0 : u32) -> VectorInputs_0
{
    var inputs_0 : VectorInputs_0;
    inputs_0.at_0 = u32(2) + case_index_0 * vectorInputs_0[i32(0)];
    return inputs_0;
}

fn top_row_clip_y_0() -> f32
{
    return 1.0f;
}

fn VectorInputs_u32_0( this_1 : ptr<function, VectorInputs_0>) -> u32
{
    var word_0 : u32 = vectorInputs_0[(*this_1).at_0];
    (*this_1).at_0 = (*this_1).at_0 + u32(1);
    return word_0;
}

fn VectorInputs_f32_0( this_2 : ptr<function, VectorInputs_0>) -> f32
{
    var _S25 : u32 = VectorInputs_u32_0(&((*this_2)));
    return (bitcast<f32>((_S25)));
}

fn VectorInputs_f32x3_0( this_3 : ptr<function, VectorInputs_0>) -> vec3<f32>
{
    var x_0 : f32 = VectorInputs_f32_0(&((*this_3)));
    var y_0 : f32 = VectorInputs_f32_0(&((*this_3)));
    var z_0 : f32 = VectorInputs_f32_0(&((*this_3)));
    return vec3<f32>(x_0, y_0, z_0);
}

fn VectorInputs_f32x4_0( this_4 : ptr<function, VectorInputs_0>) -> vec4<f32>
{
    var xyz_0 : vec3<f32> = VectorInputs_f32x3_0(&((*this_4)));
    var w_0 : f32 = VectorInputs_f32_0(&((*this_4)));
    return vec4<f32>(xyz_0, w_0);
}

fn VectorInputs_i32_0( this_5 : ptr<function, VectorInputs_0>) -> i32
{
    var _S26 : u32 = VectorInputs_u32_0(&((*this_5)));
    return (bitcast<i32>((_S26)));
}

fn pair_input_0( inputs_1 : ptr<function, VectorInputs_0>) -> vec2<i32>
{
    var x_1 : i32 = VectorInputs_i32_0(&((*inputs_1)));
    var y_1 : i32 = VectorInputs_i32_0(&((*inputs_1)));
    return vec2<i32>(x_1, y_1);
}

fn VectorInputs_f32x2_0( this_6 : ptr<function, VectorInputs_0>) -> vec2<f32>
{
    var x_2 : f32 = VectorInputs_f32_0(&((*this_6)));
    var y_2 : f32 = VectorInputs_f32_0(&((*this_6)));
    return vec2<f32>(x_2, y_2);
}

struct VectorOutputs_0
{
     at_1 : u32,
};

fn vector_outputs_0( case_index_1 : u32) -> VectorOutputs_0
{
    var outputs_0 : VectorOutputs_0;
    outputs_0.at_1 = case_index_1 * vectorInputs_0[i32(1)];
    return outputs_0;
}

fn VectorOutputs_put_0( this_7 : ptr<function, VectorOutputs_0>,  word_1 : u32)
{
    vectorOutputs_0[(*this_7).at_1] = word_1;
    (*this_7).at_1 = (*this_7).at_1 + u32(1);
    return;
}

fn ssr_last_source_0( texel_3 : vec2<i32>,  size_5 : vec2<i32>,  source_0 : vec2<i32>) -> vec2<i32>
{
    var _S27 : vec2<i32> = vec2<i32>(i32(1));
    var _S28 : vec2<i32> = min(texel_3 * vec2<i32>(i32(2)) + _S27, source_0 - _S27);
    var _S29 : i32;
    if(((texel_3.x + i32(1)) >= (size_5.x)))
    {
        _S29 = source_0.x - i32(1);
    }
    else
    {
        _S29 = _S28.x;
    }
    var _S30 : i32;
    if(((texel_3.y + i32(1)) >= (size_5.y)))
    {
        _S30 = source_0.y - i32(1);
    }
    else
    {
        _S30 = _S28.y;
    }
    return vec2<i32>(_S29, _S30);
}

fn fullscreen_ndc_to_uv_0( ndc_0 : vec2<f32>) -> vec2<f32>
{
    return vec2<f32>(ndc_0.x * 0.5f + 0.5f, 0.5f - ndc_0.y * 0.5f);
}

fn ssr_ray_0( from_1 : vec4<f32>,  way_0 : vec4<f32>,  size_6 : vec2<i32>) -> SsrRay_0
{
    var _S31 : vec2<f32> = vec2<f32>(size_6);
    var ndc_1 : vec3<f32> = from_1.xyz / vec3<f32>(from_1.w);
    var _S32 : vec2<f32> = ndc_1.xy;
    var uv_3 : vec2<f32> = fullscreen_ndc_to_uv_0(_S32);
    var _S33 : f32 = way_0.w;
    var off_0 : vec3<f32> = way_0.xyz - ndc_1 * vec3<f32>(_S33);
    var across_0 : vec2<f32> = (fullscreen_ndc_to_uv_0(_S32 + off_0.xy) - uv_3) * _S31;
    var _S34 : f32 = max(abs(across_0.x), abs(across_0.y));
    var ray_3 : SsrRay_0;
    ray_3.start_0 = vec3<f32>(uv_3 * _S31, ndc_1.z);
    ray_3.step_0 = vec3<f32>(0.0f, 0.0f, 0.0f);
    ray_3.reach_0 = 0.0f;
    if((_S34 <= (9.9999997473787516e-05f * length(way_0))))
    {
        return ray_3;
    }
    var _S35 : vec3<f32> = vec3<f32>(select(across_0, vec2<f32>(0.0f, 0.0f), ((abs(across_0)) < vec2<f32>((9.9999997473787516e-06f * _S34)))), off_0.z) / vec3<f32>(_S34);
    ray_3.step_0 = _S35;
    var reach_1 : f32;
    if(((_S35.x) > 0.0f))
    {
        reach_1 = _S31.x;
    }
    else
    {
        reach_1 = 0.0f;
    }
    var _S36 : f32 = ssr_way_0(reach_1, ray_3.start_0.x, ray_3.step_0.x);
    if(((ray_3.step_0.y) > 0.0f))
    {
        reach_1 = _S31.y;
    }
    else
    {
        reach_1 = 0.0f;
    }
    var _S37 : f32 = min(_S36, ssr_way_0(reach_1, ray_3.start_0.y, ray_3.step_0.y));
    if(((ray_3.step_0.z) > 0.0f))
    {
        reach_1 = min(_S37, (1.0f - ray_3.start_0.z) / ray_3.step_0.z);
    }
    else
    {
        reach_1 = _S37;
    }
    if((_S33 > 0.0f))
    {
        reach_1 = min(reach_1, _S34 / _S33);
    }
    ray_3.reach_0 = max(reach_1, 0.0f);
    return ray_3;
}

fn VectorOutputs_put_1( this_8 : ptr<function, VectorOutputs_0>,  value_0 : f32)
{
    VectorOutputs_put_0(&((*this_8)), (bitcast<u32>((value_0))));
    return;
}

fn VectorOutputs_put_2( this_9 : ptr<function, VectorOutputs_0>,  value_1 : vec3<f32>)
{
    VectorOutputs_put_1(&((*this_9)), value_1.x);
    VectorOutputs_put_1(&((*this_9)), value_1.y);
    VectorOutputs_put_1(&((*this_9)), value_1.z);
    return;
}

fn ssr_plane_0( inv_view_proj_0 : mat4x4<f32>,  position_0 : vec3<f32>,  n_0 : vec3<f32>) -> vec4<f32>
{
    return (((inv_view_proj_0) * (vec4<f32>(n_0, - dot(n_0, position_0)))));
}

fn ssr_roughness_share_0( roughness_0 : f32,  limit_0 : f32) -> f32
{
    return saturate((limit_0 - roughness_0) / max(0.25f * limit_0, 9.9999997473787516e-05f));
}

fn ssr_hit_share_0( uv_4 : vec2<f32>,  facing_0 : f32) -> f32
{
    var inside_0 : vec2<f32> = saturate(min(uv_4, vec2<f32>(1.0f) - uv_4) / vec2<f32>(0.10000000149011612f));
    return inside_0.x * inside_0.y * saturate(facing_0 / 0.20000000298023224f);
}

fn ssr_level_0( roughness_1 : f32,  run_0 : f32,  pixel_0 : f32) -> f32
{
    return log2(max(3.4000000953674316f * roughness_1 * roughness_1 * run_0 / max(pixel_0, 9.99999997475242708e-07f), 1.0f));
}

@compute
@workgroup_size(1, 1, 1)
fn screen_reflection_test_main(@builtin(global_invocation_id) tid_0 : vec3<u32>)
{
    var _S38 : u32 = tid_0.x;
    var inputs_2 : VectorInputs_0 = vector_inputs_0(_S38);
    var _S39 : f32 = - top_row_clip_y_0();
    var turned_0 : vec4<f32> = vec4<f32>(1.0f, _S39, 1.0f, 1.0f);
    var _S40 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_2));
    var from_2 : vec4<f32> = _S40 * turned_0;
    var _S41 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_2));
    var way_1 : vec4<f32> = _S41 * turned_0;
    var _S42 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_2));
    var row0_0 : vec4<f32> = _S42 * turned_0;
    var _S43 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_2));
    var row1_0 : vec4<f32> = _S43 * turned_0;
    var _S44 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_2));
    var row2_0 : vec4<f32> = _S44 * turned_0;
    var _S45 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_2));
    var row3_0 : vec4<f32> = _S45 * turned_0;
    var position_1 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_2));
    var normal_0 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_2));
    var infinity_2 : f32 = VectorInputs_f32_0(&(inputs_2));
    var depths_1 : WallOnFloor_0;
    var _S46 : vec2<i32> = pair_input_0(&(inputs_2));
    depths_1.size_0 = _S46;
    var _S47 : vec2<f32> = VectorInputs_f32x2_0(&(inputs_2));
    depths_1.floorLine_0 = _S47;
    var _S48 : vec2<i32> = pair_input_0(&(inputs_2));
    depths_1.low_0 = _S48;
    var _S49 : vec2<i32> = pair_input_0(&(inputs_2));
    depths_1.high_0 = _S49;
    var _S50 : f32 = VectorInputs_f32_0(&(inputs_2));
    depths_1.wall_0 = _S50;
    var levels_1 : i32 = VectorInputs_i32_0(&(inputs_2));
    var steps_1 : i32 = VectorInputs_i32_0(&(inputs_2));
    var level_5 : i32 = VectorInputs_i32_0(&(inputs_2));
    var texel_4 : vec2<i32> = pair_input_0(&(inputs_2));
    var along_0 : f32 = VectorInputs_f32_0(&(inputs_2));
    var border_1 : f32 = VectorInputs_f32_0(&(inputs_2));
    var uv_5 : vec2<f32> = VectorInputs_f32x2_0(&(inputs_2));
    var facing_1 : f32 = VectorInputs_f32_0(&(inputs_2));
    var roughness_2 : f32 = VectorInputs_f32_0(&(inputs_2));
    var limit_1 : f32 = VectorInputs_f32_0(&(inputs_2));
    var run_1 : f32 = VectorInputs_f32_0(&(inputs_2));
    var pixel_1 : f32 = VectorInputs_f32_0(&(inputs_2));
    var outputs_1 : VectorOutputs_0 = vector_outputs_0(_S38);
    var count_2 : vec2<i32> = ssr_level_size_0(_S46, level_5);
    VectorOutputs_put_0(&(outputs_1), u32(count_2.x));
    VectorOutputs_put_0(&(outputs_1), u32(count_2.y));
    var last_0 : vec2<i32> = ssr_last_source_0(texel_4, count_2, ssr_level_size_0(_S46, max(level_5 - i32(1), i32(0))));
    VectorOutputs_put_0(&(outputs_1), u32(last_0.x));
    VectorOutputs_put_0(&(outputs_1), u32(last_0.y));
    var ray_4 : SsrRay_0 = ssr_ray_0(from_2, way_1, _S46);
    VectorOutputs_put_1(&(outputs_1), ssr_way_0(border_1, ray_4.start_0.x, ray_4.step_0.x));
    VectorOutputs_put_2(&(outputs_1), ray_4.start_0);
    VectorOutputs_put_2(&(outputs_1), ray_4.step_0);
    VectorOutputs_put_1(&(outputs_1), ray_4.reach_0);
    var found_0 : vec2<i32> = ssr_texel_0(ray_4, along_0, _S46, level_5);
    VectorOutputs_put_0(&(outputs_1), u32(found_0.x));
    VectorOutputs_put_0(&(outputs_1), u32(found_0.y));
    VectorOutputs_put_1(&(outputs_1), ssr_leaves_0(ray_4, found_0, _S46, level_5));
    var plane_2 : vec4<f32> = ssr_plane_0(mat4x4<f32>(row0_0, row1_0, row2_0, row3_0), position_1, normal_0);
    VectorOutputs_put_2(&(outputs_1), plane_2.xyz * vec3<f32>(1.0f, _S39, 1.0f));
    VectorOutputs_put_1(&(outputs_1), plane_2.w);
    VectorOutputs_put_1(&(outputs_1), ssr_rise_0(plane_2, uv_5, _S50));
    VectorOutputs_put_1(&(outputs_1), ssr_back_0(_S50, infinity_2));
    var hit_1 : SsrHit_0 = ssr_march_0(depths_1, _S46, levels_1, ray_4, plane_2, infinity_2, steps_1);
    VectorOutputs_put_2(&(outputs_1), hit_1.place_0);
    VectorOutputs_put_1(&(outputs_1), hit_1.share_0);
    VectorOutputs_put_1(&(outputs_1), ssr_roughness_share_0(roughness_2, limit_1));
    VectorOutputs_put_1(&(outputs_1), ssr_hit_share_0(uv_5, facing_1));
    VectorOutputs_put_1(&(outputs_1), ssr_level_0(roughness_2, run_1, pixel_1));
    return;
}

