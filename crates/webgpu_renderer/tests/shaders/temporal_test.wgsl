@binding(0) @group(0) var<storage, read> vectorInputs_0 : array<u32>;

@binding(1) @group(0) var<storage, read_write> vectorOutputs_0 : array<u32>;

struct MovedEdge_0
{
     near_shade_0 : vec3<f32>,
     far_shade_0 : vec3<f32>,
     depths_0 : vec2<f32>,
     edge_0 : i32,
     was_0 : i32,
     size_0 : vec2<i32>,
     spanned_0 : f32,
};

struct TemporalFrame_0
{
     reprojection_0 : mat4x4<f32>,
     jitter_0 : vec2<f32>,
     sky_depth_0 : f32,
     frames_0 : f32,
     held_0 : bool,
     exposure_0 : f32,
};

fn MovedEdge_shade_0( this_0 : MovedEdge_0,  texel_0 : vec2<i32>,  at_0 : i32) -> vec3<f32>
{
    var _S1 : i32 = texel_0.x;
    var _S2 : vec3<f32>;
    if(_S1 < at_0)
    {
        _S2 = this_0.near_shade_0;
    }
    else
    {
        _S2 = this_0.far_shade_0;
    }
    return _S2 * vec3<f32>((1.0f + 0.125f * f32(((_S1 + i32(3) * texel_0.y) & (i32(3))))));
}

fn MovedEdge_color_0( this_1 : MovedEdge_0,  texel_1 : vec2<i32>) -> vec3<f32>
{
    return MovedEdge_shade_0(this_1, texel_1, this_1.edge_0);
}

fn exposure_luminance_0( color_0 : vec3<f32>) -> f32
{
    return dot(color_0, vec3<f32>(0.2125999927520752f, 0.71520000696182251f, 0.07220000028610229f));
}

fn temporal_shown_0( radiance_0 : vec3<f32>,  exposure_1 : f32) -> vec3<f32>
{
    var exposed_0 : vec3<f32> = radiance_0 * vec3<f32>(exposure_1);
    return exposed_0 / vec3<f32>((1.0f + exposure_luminance_0(exposed_0)));
}

fn MovedEdge_last_0( this_2 : MovedEdge_0,  texel_2 : vec2<i32>) -> vec4<f32>
{
    var _S3 : vec3<f32> = MovedEdge_shade_0(this_2, texel_2, this_2.was_0);
    var _S4 : f32;
    if((texel_2.x) < (this_2.was_0))
    {
        _S4 = this_2.spanned_0;
    }
    else
    {
        _S4 = 0.5f * this_2.spanned_0;
    }
    return vec4<f32>(_S3, _S4);
}

fn temporal_ycocg_0( rgb_0 : vec3<f32>) -> vec3<f32>
{
    return vec3<f32>(dot(rgb_0, vec3<f32>(0.25f, 0.5f, 0.25f)), 0.5f * (rgb_0.x - rgb_0.z), dot(rgb_0, vec3<f32>(-0.25f, 0.5f, -0.25f)));
}

fn MovedEdge_depth_0( this_3 : MovedEdge_0,  texel_3 : vec2<i32>) -> f32
{
    var _S5 : f32;
    if((texel_3.x) < (this_3.edge_0))
    {
        _S5 = this_3.depths_0.x;
    }
    else
    {
        _S5 = this_3.depths_0.y;
    }
    return _S5;
}

fn fullscreen_uv_to_ndc_0( uv_0 : vec2<f32>) -> vec2<f32>
{
    return vec2<f32>(uv_0.x * 2.0f - 1.0f, 1.0f - uv_0.y * 2.0f);
}

fn temporal_place_0( frame_0 : TemporalFrame_0,  ndc_0 : vec2<f32>,  depth_0 : f32) -> vec2<f32>
{
    var shown_0 : vec2<f32> = ndc_0 - frame_0.jitter_0;
    var _S6 : f32;
    if(depth_0 <= 0.0f)
    {
        _S6 = frame_0.sky_depth_0;
    }
    else
    {
        _S6 = depth_0;
    }
    var last_0 : vec4<f32> = (((vec4<f32>(shown_0, _S6, 1.0f)) * (frame_0.reprojection_0)));
    var _S7 : f32 = last_0.w;
    var _S8 : vec2<f32>;
    if(_S7 > 0.0f)
    {
        _S8 = ndc_0 + (last_0.xy / vec2<f32>(_S7) - shown_0);
    }
    else
    {
        _S8 = vec2<f32>(2.0f, 0.0f);
    }
    return _S8;
}

fn fullscreen_ndc_to_uv_0( ndc_1 : vec2<f32>) -> vec2<f32>
{
    return vec2<f32>(ndc_1.x * 0.5f + 0.5f, 0.5f - ndc_1.y * 0.5f);
}

fn temporal_history_0( texels_0 : MovedEdge_0,  at_1 : vec2<f32>,  size_1 : vec2<i32>,  exposure_2 : f32) -> vec4<f32>
{
    var _S9 : vec2<f32> = at_1 - vec2<f32>(0.5f);
    var first_0 : vec2<f32> = floor(_S9);
    var f_0 : vec2<f32> = _S9 - first_0;
    var _S10 : vec2<f32> = vec2<f32>(0.60000002384185791f);
    var _S11 : vec2<f32> = _S10 * f_0;
    var _S12 : vec2<f32> = vec2<f32>(1.0f);
    var _S13 : vec2<f32> = vec2<f32>(1.39999997615814209f) * f_0;
    var _S14 : array<vec2<f32>, i32(4)> = array<vec2<f32>, i32(4)>( _S11 * (f_0 * (vec2<f32>(2.0f) - f_0) - _S12), _S12 + f_0 * f_0 * (_S13 - vec2<f32>(2.40000009536743164f)), f_0 * (_S10 + f_0 * (vec2<f32>(1.79999995231628418f) - _S13)), _S11 * f_0 * (f_0 - _S12) );
    var _S15 : vec4<f32> = vec4<f32>(0.0f);
    var _S16 : vec2<f32> = vec2<f32>(0.0f);
    var y_0 : i32 = i32(0);
    var sum_0 : vec4<f32> = _S15;
    var total_0 : vec2<f32> = _S16;
    for(;;)
    {
        if(y_0 < i32(4))
        {
        }
        else
        {
            break;
        }
        var x_0 : i32 = i32(0);
        var sum_1 : vec4<f32> = sum_0;
        var total_1 : vec2<f32> = total_0;
        for(;;)
        {
            if(x_0 < i32(4))
            {
            }
            else
            {
                break;
            }
            var across_0 : bool;
            if(x_0 == i32(1))
            {
                across_0 = true;
            }
            else
            {
                across_0 = x_0 == i32(2);
            }
            var down_0 : bool;
            if(y_0 == i32(1))
            {
                down_0 = true;
            }
            else
            {
                down_0 = y_0 == i32(2);
            }
            var _S17 : bool;
            if(!across_0)
            {
                _S17 = !down_0;
            }
            else
            {
                _S17 = false;
            }
            if(_S17)
            {
                x_0 = x_0 + i32(1);
                continue;
            }
            var weight_0 : f32 = _S14[x_0].x * _S14[y_0].y;
            var _S18 : bool;
            if(across_0)
            {
                _S18 = down_0;
            }
            else
            {
                _S18 = false;
            }
            var counted_0 : f32;
            if(_S18)
            {
                counted_0 = weight_0;
            }
            else
            {
                counted_0 = 0.0f;
            }
            var _S19 : vec2<i32> = vec2<i32>(i32(1));
            var last_1 : vec4<f32> = MovedEdge_last_0(texels_0, clamp(vec2<i32>(first_0) + vec2<i32>(x_0, y_0) - _S19, vec2<i32>(i32(0)), size_1 - _S19));
            var total_2 : vec2<f32> = total_1 + vec2<f32>(weight_0, counted_0);
            sum_1 = sum_1 + vec4<f32>(vec3<f32>(weight_0) * temporal_shown_0(last_1.xyz, exposure_2), counted_0 * last_1.w);
            total_1 = total_2;
            x_0 = x_0 + i32(1);
        }
        y_0 = y_0 + i32(1);
        sum_0 = sum_1;
        total_0 = total_1;
    }
    return sum_0 / vec4<f32>(vec3<f32>(total_0.x), total_0.y);
}

fn temporal_clip_0( history_0 : vec3<f32>,  mean_0 : vec3<f32>,  reach_0 : vec3<f32>) -> vec3<f32>
{
    var offset_0 : vec3<f32> = history_0 - mean_0;
    var units_0 : vec3<f32> = abs(offset_0) / max(reach_0, vec3<f32>(0.00009999999747379f));
    var _S20 : f32 = max(units_0.x, max(units_0.y, units_0.z));
    var _S21 : vec3<f32>;
    if(_S20 > 1.0f)
    {
        _S21 = mean_0 + offset_0 / vec3<f32>(_S20);
    }
    else
    {
        _S21 = history_0;
    }
    return _S21;
}

fn temporal_frames_0( before_0 : f32,  moved_0 : f32,  most_0 : f32) -> f32
{
    return min(before_0 * saturate(1.0f - moved_0 / 0.10000000149011612f) + 1.0f, most_0);
}

fn temporal_rgb_0( ycocg_0 : vec3<f32>) -> vec3<f32>
{
    var _S22 : f32 = ycocg_0.x;
    var _S23 : f32 = ycocg_0.z;
    var magenta_0 : f32 = _S22 - _S23;
    var _S24 : f32 = ycocg_0.y;
    return vec3<f32>(magenta_0 + _S24, _S22 + _S23, magenta_0 - _S24);
}

fn temporal_radiance_0( shown_1 : vec3<f32>,  exposure_3 : f32) -> vec3<f32>
{
    return shown_1 / vec3<f32>((max(1.0f - exposure_luminance_0(shown_1), 0.00000999999974738f) * exposure_3));
}

fn hdr_safe_0( radiance_1 : vec3<f32>) -> vec3<f32>
{
    var _S25 : vec3<f32> = vec3<f32>(0.0f);
    return clamp(select(radiance_1, _S25, (((bitcast<vec3<u32>>((radiance_1))) & (vec3<u32>(u32(2147483647))))) > vec3<u32>(u32(2139095040))), _S25, vec3<f32>(65000.0f));
}

fn temporal_resolve_0( texels_1 : MovedEdge_0,  texel_4 : vec2<i32>,  size_2 : vec2<i32>,  frame_1 : TemporalFrame_0) -> vec4<f32>
{
    var color_1 : vec3<f32> = MovedEdge_color_0(texels_1, texel_4);
    if((frame_1.frames_0) < 1.0f)
    {
        return vec4<f32>(color_1, 1.0f);
    }
    var shown_2 : vec3<f32> = temporal_shown_0(color_1, frame_1.exposure_0);
    var last_2 : vec4<f32>;
    if(frame_1.held_0)
    {
        var _S26 : vec4<f32> = MovedEdge_last_0(texels_1, texel_4);
        last_2 = _S26;
        last_2[i32(3)] = min(_S26.w + 1.0f, frame_1.frames_0);
        var _S27 : vec3<f32> = temporal_shown_0(last_2.xyz, frame_1.exposure_0);
        last_2.x = _S27.x;
        last_2.y = _S27.y;
        last_2.z = _S27.z;
    }
    else
    {
        var _S28 : vec3<f32> = vec3<f32>(0.0f);
        var nearest_0 : f32 = 0.0f;
        var y_1 : i32 = i32(-1);
        var sum_2 : vec3<f32> = _S28;
        var squares_0 : vec3<f32> = _S28;
        for(;;)
        {
            if(y_1 <= i32(1))
            {
            }
            else
            {
                break;
            }
            var x_1 : i32 = i32(-1);
            for(;;)
            {
                if(x_1 <= i32(1))
                {
                }
                else
                {
                    break;
                }
                var other_0 : vec2<i32> = clamp(texel_4 + vec2<i32>(x_1, y_1), vec2<i32>(i32(0)), size_2 - vec2<i32>(i32(1)));
                var around_0 : vec3<f32> = temporal_ycocg_0(temporal_shown_0(MovedEdge_color_0(texels_1, other_0), frame_1.exposure_0));
                var sum_3 : vec3<f32> = sum_2 + around_0;
                var squares_1 : vec3<f32> = squares_0 + around_0 * around_0;
                var _S29 : f32 = max(nearest_0, MovedEdge_depth_0(texels_1, other_0));
                var _S30 : i32 = x_1 + i32(1);
                nearest_0 = _S29;
                x_1 = _S30;
                sum_2 = sum_3;
                squares_0 = squares_1;
            }
            y_1 = y_1 + i32(1);
        }
        var _S31 : vec2<f32> = vec2<f32>(size_2);
        var place_0 : vec2<f32> = temporal_place_0(frame_1, fullscreen_uv_to_ndc_0((vec2<f32>(texel_4) + vec2<f32>(0.5f)) / _S31), nearest_0);
        if((any(((abs(place_0)) > vec2<f32>(1.0f)))))
        {
            return vec4<f32>(color_1, 1.0f);
        }
        var _S32 : vec4<f32> = temporal_history_0(texels_1, fullscreen_ndc_to_uv_0(place_0) * _S31, size_2, frame_1.exposure_0);
        last_2 = _S32;
        var _S33 : vec3<f32> = vec3<f32>(9.0f);
        var mean_1 : vec3<f32> = sum_2 / _S33;
        var history_1 : vec3<f32> = temporal_ycocg_0(_S32.xyz);
        var kept_0 : vec3<f32> = temporal_clip_0(history_1, mean_1, vec3<f32>(1.25f) * sqrt(max(squares_0 / _S33 - mean_1 * mean_1, _S28)));
        last_2[i32(3)] = temporal_frames_0(_S32.w, length(kept_0 - history_1), frame_1.frames_0);
        var _S34 : vec3<f32> = temporal_rgb_0(kept_0);
        last_2.x = _S34.x;
        last_2.y = _S34.y;
        last_2.z = _S34.z;
    }
    return vec4<f32>(hdr_safe_0(temporal_radiance_0(mix(last_2.xyz, shown_2, vec3<f32>((1.0f / last_2.w))), frame_1.exposure_0)), last_2.w);
}

struct VectorInputs_0
{
     at_2 : u32,
};

fn vector_inputs_0( case_index_0 : u32) -> VectorInputs_0
{
    var inputs_0 : VectorInputs_0;
    inputs_0.at_2 = u32(2) + case_index_0 * vectorInputs_0[i32(0)];
    return inputs_0;
}

fn VectorInputs_u32_0( this_4 : ptr<function, VectorInputs_0>) -> u32
{
    var word_0 : u32 = vectorInputs_0[(*this_4).at_2];
    (*this_4).at_2 = (*this_4).at_2 + u32(1);
    return word_0;
}

fn VectorInputs_u32_1( this_5 : ptr<function, VectorInputs_0>) -> u32
{
    var word_1 : u32 = vectorInputs_0[(*this_5).at_2];
    (*this_5).at_2 = (*this_5).at_2 + u32(1);
    return word_1;
}

fn VectorInputs_f32_0( this_6 : ptr<function, VectorInputs_0>) -> f32
{
    var _S35 : u32 = VectorInputs_u32_1(&((*this_6)));
    return (bitcast<f32>((_S35)));
}

fn VectorInputs_f32_1( this_7 : ptr<function, VectorInputs_0>) -> f32
{
    var _S36 : u32 = VectorInputs_u32_1(&((*this_7)));
    return (bitcast<f32>((_S36)));
}

fn VectorInputs_f32x3_0( this_8 : ptr<function, VectorInputs_0>) -> vec3<f32>
{
    var x_2 : f32 = VectorInputs_f32_1(&((*this_8)));
    var y_2 : f32 = VectorInputs_f32_1(&((*this_8)));
    var z_0 : f32 = VectorInputs_f32_1(&((*this_8)));
    return vec3<f32>(x_2, y_2, z_0);
}

fn VectorInputs_f32x3_1( this_9 : ptr<function, VectorInputs_0>) -> vec3<f32>
{
    var x_3 : f32 = VectorInputs_f32_1(&((*this_9)));
    var y_3 : f32 = VectorInputs_f32_1(&((*this_9)));
    var z_1 : f32 = VectorInputs_f32_1(&((*this_9)));
    return vec3<f32>(x_3, y_3, z_1);
}

fn VectorInputs_f32x2_0( this_10 : ptr<function, VectorInputs_0>) -> vec2<f32>
{
    var x_4 : f32 = VectorInputs_f32_1(&((*this_10)));
    var y_4 : f32 = VectorInputs_f32_1(&((*this_10)));
    return vec2<f32>(x_4, y_4);
}

fn VectorInputs_f32x4_0( this_11 : ptr<function, VectorInputs_0>) -> vec4<f32>
{
    var xyz_0 : vec3<f32> = VectorInputs_f32x3_1(&((*this_11)));
    var w_0 : f32 = VectorInputs_f32_1(&((*this_11)));
    return vec4<f32>(xyz_0, w_0);
}

fn fullscreen_ndc_uv_y_sign_0() -> f32
{
    return -1.0f;
}

fn VectorInputs_i32_0( this_12 : ptr<function, VectorInputs_0>) -> i32
{
    var _S37 : u32 = VectorInputs_u32_1(&((*this_12)));
    return (bitcast<i32>((_S37)));
}

fn VectorInputs_i32_1( this_13 : ptr<function, VectorInputs_0>) -> i32
{
    var _S38 : u32 = VectorInputs_u32_1(&((*this_13)));
    return (bitcast<i32>((_S38)));
}

fn pair_input_0( inputs_1 : ptr<function, VectorInputs_0>) -> vec2<i32>
{
    var x_5 : i32 = VectorInputs_i32_1(&((*inputs_1)));
    var y_5 : i32 = VectorInputs_i32_1(&((*inputs_1)));
    return vec2<i32>(x_5, y_5);
}

struct VectorOutputs_0
{
     at_3 : u32,
};

fn vector_outputs_0( case_index_1 : u32) -> VectorOutputs_0
{
    var outputs_0 : VectorOutputs_0;
    outputs_0.at_3 = case_index_1 * vectorInputs_0[i32(1)];
    return outputs_0;
}

fn VectorOutputs_put_0( this_14 : ptr<function, VectorOutputs_0>,  word_2 : u32)
{
    vectorOutputs_0[(*this_14).at_3] = word_2;
    (*this_14).at_3 = (*this_14).at_3 + u32(1);
    return;
}

fn VectorOutputs_put_1( this_15 : ptr<function, VectorOutputs_0>,  value_0 : f32)
{
    VectorOutputs_put_0(&((*this_15)), (bitcast<u32>((value_0))));
    return;
}

fn VectorOutputs_put_2( this_16 : ptr<function, VectorOutputs_0>,  value_1 : f32)
{
    VectorOutputs_put_0(&((*this_16)), (bitcast<u32>((value_1))));
    return;
}

fn VectorOutputs_put_3( this_17 : ptr<function, VectorOutputs_0>,  value_2 : vec3<f32>)
{
    VectorOutputs_put_2(&((*this_17)), value_2.x);
    VectorOutputs_put_2(&((*this_17)), value_2.y);
    VectorOutputs_put_2(&((*this_17)), value_2.z);
    return;
}

fn VectorOutputs_put_4( this_18 : ptr<function, VectorOutputs_0>,  value_3 : vec3<f32>)
{
    VectorOutputs_put_2(&((*this_18)), value_3.x);
    VectorOutputs_put_2(&((*this_18)), value_3.y);
    VectorOutputs_put_2(&((*this_18)), value_3.z);
    return;
}

fn temporal_stored_0( radiance_2 : vec3<f32>) -> vec3<f32>
{
    return (bitcast<vec3<f32>>(((((bitcast<vec3<u32>>((radiance_2))) + vec3<u32>(u32(4096))) & (vec3<u32>(u32(4294959104)))))));
}

fn VectorOutputs_put_5( this_19 : ptr<function, VectorOutputs_0>,  value_4 : vec2<f32>)
{
    VectorOutputs_put_2(&((*this_19)), value_4.x);
    VectorOutputs_put_2(&((*this_19)), value_4.y);
    return;
}

fn VectorOutputs_put_6( this_20 : ptr<function, VectorOutputs_0>,  value_5 : vec4<f32>)
{
    VectorOutputs_put_4(&((*this_20)), value_5.xyz);
    VectorOutputs_put_2(&((*this_20)), value_5.w);
    return;
}

@compute
@workgroup_size(1, 1, 1)
fn temporal_test_main(@builtin(global_invocation_id) tid_0 : vec3<u32>)
{
    var _S39 : u32 = tid_0.x;
    var inputs_2 : VectorInputs_0 = vector_inputs_0(_S39);
    var radiance_3 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_2));
    var shown_3 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_2));
    var history_2 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_2));
    var mean_2 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_2));
    var reach_1 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_2));
    var moved_1 : f32 = VectorInputs_f32_0(&(inputs_2));
    var ndc_2 : vec2<f32> = VectorInputs_f32x2_0(&(inputs_2));
    var depth_1 : f32 = VectorInputs_f32_0(&(inputs_2));
    var at_4 : vec2<f32> = VectorInputs_f32x2_0(&(inputs_2));
    var toLastX_0 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_2));
    var toLastY_0 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_2));
    var toLastW_0 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_2));
    var jitter_1 : vec2<f32> = VectorInputs_f32x2_0(&(inputs_2));
    var up_0 : f32 = - fullscreen_ndc_uv_y_sign_0();
    var mirrored_0 : vec4<f32> = vec4<f32>(1.0f, up_0, 1.0f, 1.0f);
    var frame_2 : TemporalFrame_0;
    frame_2.reprojection_0 = mat4x4<f32>(toLastX_0 * mirrored_0, toLastY_0 * mirrored_0 * vec4<f32>(up_0), vec4<f32>(0.0f), toLastW_0 * mirrored_0);
    frame_2.jitter_0 = vec2<f32>(jitter_1.x, jitter_1.y * up_0);
    var _S40 : f32 = VectorInputs_f32_0(&(inputs_2));
    frame_2.sky_depth_0 = _S40;
    var _S41 : f32 = VectorInputs_f32_0(&(inputs_2));
    frame_2.frames_0 = _S41;
    var _S42 : u32 = VectorInputs_u32_0(&(inputs_2));
    frame_2.held_0 = _S42 != u32(0);
    var _S43 : f32 = VectorInputs_f32_0(&(inputs_2));
    frame_2.exposure_0 = _S43;
    var texel_5 : vec2<i32> = pair_input_0(&(inputs_2));
    var picture_0 : MovedEdge_0;
    var _S44 : vec2<i32> = pair_input_0(&(inputs_2));
    picture_0.size_0 = _S44;
    var _S45 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_2));
    picture_0.near_shade_0 = _S45;
    var _S46 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_2));
    picture_0.far_shade_0 = _S46;
    var _S47 : vec2<f32> = VectorInputs_f32x2_0(&(inputs_2));
    picture_0.depths_0 = _S47;
    var _S48 : i32 = VectorInputs_i32_0(&(inputs_2));
    picture_0.edge_0 = _S48;
    var _S49 : i32 = VectorInputs_i32_0(&(inputs_2));
    picture_0.was_0 = _S49;
    var _S50 : f32 = VectorInputs_f32_0(&(inputs_2));
    picture_0.spanned_0 = _S50;
    var outputs_1 : VectorOutputs_0 = vector_outputs_0(_S39);
    VectorOutputs_put_3(&(outputs_1), temporal_shown_0(radiance_3, _S43));
    VectorOutputs_put_3(&(outputs_1), temporal_radiance_0(shown_3, _S43));
    VectorOutputs_put_3(&(outputs_1), temporal_stored_0(radiance_3));
    VectorOutputs_put_3(&(outputs_1), temporal_ycocg_0(radiance_3));
    VectorOutputs_put_3(&(outputs_1), temporal_rgb_0(history_2));
    VectorOutputs_put_5(&(outputs_1), temporal_place_0(frame_2, vec2<f32>(ndc_2.x, ndc_2.y * up_0), depth_1) * vec2<f32>(1.0f, up_0));
    VectorOutputs_put_3(&(outputs_1), temporal_clip_0(history_2, mean_2, reach_1));
    VectorOutputs_put_1(&(outputs_1), temporal_frames_0(_S50, moved_1, max(_S41, 1.0f)));
    VectorOutputs_put_6(&(outputs_1), temporal_history_0(picture_0, at_4, _S44, _S43));
    VectorOutputs_put_6(&(outputs_1), temporal_resolve_0(picture_0, texel_5, _S44, frame_2));
    return;
}

