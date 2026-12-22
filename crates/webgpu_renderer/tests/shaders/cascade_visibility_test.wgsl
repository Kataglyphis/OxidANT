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

fn ramp_0( uv_0 : vec2<f32>,  reference_0 : f32) -> f32
{
    return saturate(0.5f + 2.0f * (uv_0.x - 0.5f) - 4.0f * (reference_0 - 0.5f));
}

fn ScaledMap_lit_0( this_0 : ScaledMap_0,  cascade_1 : i32,  uv_1 : vec2<f32>,  reference_1 : f32) -> f32
{
    return ramp_0(uv_1, reference_1) / f32((i32(1) << (u32(cascade_1))));
}

fn CascadeLayer_lit_0( this_1 : CascadeLayer_0,  uv_2 : vec2<f32>,  reference_2 : f32) -> f32
{
    return ScaledMap_lit_0(this_1.map_0, this_1.cascade_0, uv_2, reference_2);
}

fn pcf_visibility_0( taps_0 : CascadeLayer_0,  uv_3 : vec2<f32>,  texel_0 : vec2<f32>,  reference_3 : f32,  uv_depth_slope_0 : vec2<f32>,  radius_0 : i32) -> f32
{
    var _S1 : i32 = - radius_0;
    var y_0 : i32 = _S1;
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
        var x_0 : i32 = _S1;
        for(;;)
        {
            if(x_0 <= radius_0)
            {
            }
            else
            {
                break;
            }
            var offset_0 : vec2<f32> = vec2<f32>(f32(x_0), f32(y_0)) * texel_0;
            var sum_1 : f32 = sum_0 + CascadeLayer_lit_0(taps_0, uv_3 + offset_0, reference_3 + dot(uv_depth_slope_0, offset_0));
            x_0 = x_0 + i32(1);
            sum_0 = sum_1;
        }
        y_0 = y_0 + i32(1);
    }
    var _S2 : i32 = i32(2) * radius_0 + i32(1);
    return sum_0 / f32(_S2 * _S2);
}

struct CascadeHit_0
{
     uv_4 : vec2<f32>,
     depth_0 : f32,
     inside_0 : bool,
};

fn cascade_bias_0( nDotL_0 : f32,  biasScale_1 : f32) -> f32
{
    return max(0.0020000000949949f * (1.0f - nDotL_0), 0.00050000002374873f) * biasScale_1;
}

fn fullscreen_ndc_uv_y_sign_0() -> f32
{
    return -1.0f;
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

fn cascade_visibility_0( taps_1 : CascadeLayer_0,  lightSpace_2 : mat4x4<f32>,  hit_0 : CascadeHit_0,  n_2 : vec3<f32>,  nDotL_1 : f32,  biasScale_2 : f32,  texel_1 : vec2<f32>,  radius_1 : i32) -> f32
{
    return pcf_visibility_0(taps_1, hit_0.uv_4, texel_1, hit_0.depth_0 - cascade_bias_0(nDotL_1, biasScale_2), cascade_depth_slope_0(lightSpace_2, n_2), radius_1);
}

fn CascadeLayer_x24init_0( map_1 : ScaledMap_0,  cascade_2 : i32) -> CascadeLayer_0
{
    var _S3 : CascadeLayer_0;
    _S3.map_0 = map_1;
    _S3.cascade_0 = cascade_2;
    return _S3;
}

fn RampTaps_lit_0( uv_5 : vec2<f32>,  reference_4 : f32) -> f32
{
    return ramp_0(uv_5, reference_4);
}

fn pcf_visibility_1( uv_6 : vec2<f32>,  texel_2 : vec2<f32>,  reference_5 : f32,  uv_depth_slope_1 : vec2<f32>,  radius_2 : i32) -> f32
{
    var _S4 : i32 = - radius_2;
    var y_1 : i32 = _S4;
    var sum_2 : f32 = 0.0f;
    for(;;)
    {
        if(y_1 <= radius_2)
        {
        }
        else
        {
            break;
        }
        var x_1 : i32 = _S4;
        for(;;)
        {
            if(x_1 <= radius_2)
            {
            }
            else
            {
                break;
            }
            var offset_1 : vec2<f32> = vec2<f32>(f32(x_1), f32(y_1)) * texel_2;
            var sum_3 : f32 = sum_2 + RampTaps_lit_0(uv_6 + offset_1, reference_5 + dot(uv_depth_slope_1, offset_1));
            x_1 = x_1 + i32(1);
            sum_2 = sum_3;
        }
        y_1 = y_1 + i32(1);
    }
    var _S5 : i32 = i32(2) * radius_2 + i32(1);
    return sum_2 / f32(_S5 * _S5);
}

struct CascadeSearch_0
{
     cascade_3 : i32,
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

fn ScaledMap_light_space_0( this_2 : ScaledMap_0,  cascade_4 : i32) -> mat4x4<f32>
{
    var scale_0 : f32;
    if(cascade_4 == i32(0))
    {
        scale_0 = 1.0f;
    }
    else
    {
        if(cascade_4 == i32(1))
        {
            scale_0 = 0.375f;
        }
        else
        {
            scale_0 = 0.125f;
        }
    }
    var m_0 : mat4x4<f32> = this_2.lightSpace_0;
    m_0[i32(0)] = m_0[i32(0)] * vec4<f32>(scale_0);
    m_0[i32(1)] = m_0[i32(1)] * vec4<f32>(scale_0);
    return m_0;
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
    var _S6 : vec2<f32> = fullscreen_ndc_to_uv_0(proj_0.xy);
    hit_2.uv_4 = _S6;
    var _S7 : f32 = proj_0.z;
    hit_2.depth_0 = _S7;
    var _S8 : bool;
    if((_S6.x) >= 0.0f)
    {
        _S8 = (hit_2.uv_4.x) <= 1.0f;
    }
    else
    {
        _S8 = false;
    }
    if(_S8)
    {
        _S8 = (hit_2.uv_4.y) >= 0.0f;
    }
    else
    {
        _S8 = false;
    }
    if(_S8)
    {
        _S8 = (hit_2.uv_4.y) <= 1.0f;
    }
    else
    {
        _S8 = false;
    }
    if(_S8)
    {
        _S8 = _S7 >= 0.0f;
    }
    else
    {
        _S8 = false;
    }
    if(_S8)
    {
        _S8 = _S7 <= 1.0f;
    }
    else
    {
        _S8 = false;
    }
    hit_2.inside_0 = _S8;
    return hit_2;
}

fn find_cascade_0( spaces_0 : ScaledMap_0,  worldPos_1 : vec3<f32>,  viewDepth_1 : f32,  splits_1 : vec2<f32>,  count_1 : i32) -> CascadeSearch_0
{
    var found_0 : CascadeSearch_0;
    found_0.cascade_3 = i32(-1);
    found_0.hit_1.uv_4 = vec2<f32>(0.0f);
    found_0.hit_1.depth_0 = 0.0f;
    found_0.hit_1.inside_0 = false;
    if(count_1 <= i32(0))
    {
        return found_0;
    }
    var cascade_5 : i32 = select_cascade_0(viewDepth_1, splits_1, count_1);
    for(;;)
    {
        if(cascade_5 < count_1)
        {
        }
        else
        {
            break;
        }
        var hit_3 : CascadeHit_0 = cascade_hit_0(ScaledMap_light_space_0(spaces_0, cascade_5), worldPos_1);
        if(hit_3.inside_0)
        {
            found_0.cascade_3 = cascade_5;
            found_0.hit_1 = hit_3;
            return found_0;
        }
        cascade_5 = cascade_5 + i32(1);
    }
    return found_0;
}

fn cascade_fade_0( viewDepth_2 : f32,  splits_2 : vec2<f32>,  cascade_6 : i32,  count_2 : i32) -> f32
{
    if((cascade_6 + i32(1)) >= count_2)
    {
        return 0.0f;
    }
    var _S9 : bool = cascade_6 == i32(0);
    var start_0 : f32;
    if(_S9)
    {
        start_0 = 0.0f;
    }
    else
    {
        start_0 = splits_2.x;
    }
    var end_0 : f32;
    if(_S9)
    {
        end_0 = splits_2.x;
    }
    else
    {
        end_0 = splits_2.y;
    }
    var _S10 : f32 = max((end_0 - start_0) * 0.10000000149011612f, 9.99999997475242708e-07f);
    return saturate((viewDepth_2 - (end_0 - _S10)) / _S10);
}

fn ScaledMap_bias_scale_0( this_3 : ScaledMap_0,  cascade_7 : i32) -> f32
{
    return this_3.biasScale_0 * f32(cascade_7 + i32(1));
}

fn ScaledMap_texel_0( this_4 : ScaledMap_0) -> vec2<f32>
{
    return this_4.step_0;
}

fn cascaded_visibility_0( map_2 : ScaledMap_0,  worldPos_2 : vec3<f32>,  viewDepth_3 : f32,  splits_3 : vec2<f32>,  count_3 : i32,  n_3 : vec3<f32>,  nDotL_2 : f32,  radius_3 : i32) -> f32
{
    var found_1 : CascadeSearch_0 = find_cascade_0(map_2, worldPos_2, viewDepth_3, splits_3, count_3);
    if((found_1.cascade_3) < i32(0))
    {
        return 1.0f;
    }
    var fade_0 : f32 = cascade_fade_0(viewDepth_3, splits_3, found_1.cascade_3, count_3);
    var weight_0 : f32 = 1.0f - fade_0;
    var hit_4 : CascadeHit_0 = found_1.hit_1;
    var i_0 : i32 = i32(0);
    var cascade_8 : i32 = found_1.cascade_3;
    var lit_0 : f32 = 0.0f;
    var total_0 : f32 = 0.0f;
    for(;;)
    {
        var _S11 : bool;
        if(i_0 < i32(2))
        {
            _S11 = weight_0 > 0.0f;
        }
        else
        {
            _S11 = false;
        }
        if(_S11)
        {
        }
        else
        {
            break;
        }
        var lit_1 : f32;
        var total_1 : f32;
        if(hit_4.inside_0)
        {
            var total_2 : f32 = total_0 + weight_0;
            lit_1 = lit_0 + weight_0 * cascade_visibility_0(CascadeLayer_x24init_0(map_2, cascade_8), ScaledMap_light_space_0(map_2, cascade_8), hit_4, n_3, nDotL_2, ScaledMap_bias_scale_0(map_2, cascade_8), ScaledMap_texel_0(map_2), radius_3);
            total_1 = total_2;
        }
        else
        {
            lit_1 = lit_0;
            total_1 = total_0;
        }
        var _S12 : bool;
        if(i_0 > i32(0))
        {
            _S12 = true;
        }
        else
        {
            _S12 = fade_0 <= 0.0f;
        }
        if(_S12)
        {
            total_0 = total_1;
            lit_0 = lit_1;
            break;
        }
        var cascade_9 : i32 = cascade_8 + i32(1);
        var _S13 : CascadeHit_0 = cascade_hit_0(ScaledMap_light_space_0(map_2, cascade_9), worldPos_2);
        var _S14 : i32 = i_0 + i32(1);
        weight_0 = fade_0;
        hit_4 = _S13;
        i_0 = _S14;
        cascade_8 = cascade_9;
        lit_0 = lit_1;
        total_0 = total_1;
    }
    if(total_0 > 0.0f)
    {
        weight_0 = lit_0 / total_0;
    }
    else
    {
        weight_0 = 1.0f;
    }
    return weight_0;
}

fn cascade_visibility_1( lightSpace_4 : mat4x4<f32>,  hit_5 : CascadeHit_0,  n_4 : vec3<f32>,  nDotL_3 : f32,  biasScale_3 : f32,  texel_3 : vec2<f32>,  radius_4 : i32) -> f32
{
    return pcf_visibility_1(hit_5.uv_4, texel_3, hit_5.depth_0 - cascade_bias_0(nDotL_3, biasScale_3), cascade_depth_slope_0(lightSpace_4, n_4), radius_4);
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

fn VectorInputs_u32_0( this_5 : ptr<function, VectorInputs_0>) -> u32
{
    var word_0 : u32 = vectorInputs_0[(*this_5).at_0];
    (*this_5).at_0 = (*this_5).at_0 + u32(1);
    return word_0;
}

fn VectorInputs_f32_0( this_6 : ptr<function, VectorInputs_0>) -> f32
{
    var _S15 : u32 = VectorInputs_u32_0(&((*this_6)));
    return (bitcast<f32>((_S15)));
}

fn VectorInputs_f32_1( this_7 : ptr<function, VectorInputs_0>) -> f32
{
    var _S16 : u32 = VectorInputs_u32_0(&((*this_7)));
    return (bitcast<f32>((_S16)));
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

fn VectorInputs_f32x4_0( this_10 : ptr<function, VectorInputs_0>) -> vec4<f32>
{
    var xyz_0 : vec3<f32> = VectorInputs_f32x3_1(&((*this_10)));
    var w_0 : f32 = VectorInputs_f32_1(&((*this_10)));
    return vec4<f32>(xyz_0, w_0);
}

fn VectorInputs_f32x2_0( this_11 : ptr<function, VectorInputs_0>) -> vec2<f32>
{
    var x_4 : f32 = VectorInputs_f32_1(&((*this_11)));
    var y_4 : f32 = VectorInputs_f32_1(&((*this_11)));
    return vec2<f32>(x_4, y_4);
}

fn VectorInputs_i32_0( this_12 : ptr<function, VectorInputs_0>) -> i32
{
    var _S17 : u32 = VectorInputs_u32_0(&((*this_12)));
    return (bitcast<i32>((_S17)));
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

fn VectorOutputs_put_0( this_13 : ptr<function, VectorOutputs_0>,  word_1 : u32)
{
    vectorOutputs_0[(*this_13).at_1] = word_1;
    (*this_13).at_1 = (*this_13).at_1 + u32(1);
    return;
}

fn VectorOutputs_put_1( this_14 : ptr<function, VectorOutputs_0>,  word_2 : u32)
{
    vectorOutputs_0[(*this_14).at_1] = word_2;
    (*this_14).at_1 = (*this_14).at_1 + u32(1);
    return;
}

fn fullscreen_uv_to_ndc_0( uv_7 : vec2<f32>) -> vec2<f32>
{
    return vec2<f32>(uv_7.x * 2.0f - 1.0f, 1.0f - uv_7.y * 2.0f);
}

fn VectorOutputs_put_2( this_15 : ptr<function, VectorOutputs_0>,  value_0 : f32)
{
    VectorOutputs_put_1(&((*this_15)), (bitcast<u32>((value_0))));
    return;
}

fn VectorOutputs_put_3( this_16 : ptr<function, VectorOutputs_0>,  value_1 : f32)
{
    VectorOutputs_put_1(&((*this_16)), (bitcast<u32>((value_1))));
    return;
}

fn VectorOutputs_put_4( this_17 : ptr<function, VectorOutputs_0>,  value_2 : vec2<f32>)
{
    VectorOutputs_put_3(&((*this_17)), value_2.x);
    VectorOutputs_put_3(&((*this_17)), value_2.y);
    return;
}

fn ScaledMap_x24init_0( lightSpace_5 : mat4x4<f32>,  biasScale_4 : f32,  step_1 : vec2<f32>) -> ScaledMap_0
{
    var _S18 : ScaledMap_0;
    _S18.lightSpace_0 = lightSpace_5;
    _S18.biasScale_0 = biasScale_4;
    _S18.step_0 = step_1;
    return _S18;
}

@compute
@workgroup_size(1, 1, 1)
fn cascade_visibility_test_main(@builtin(global_invocation_id) tid_0 : vec3<u32>)
{
    var _S19 : u32 = tid_0.x;
    var inputs_1 : VectorInputs_0 = vector_inputs_0(_S19);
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
    var texel_4 : vec2<f32> = VectorInputs_f32x2_0(&(inputs_1));
    var radius_5 : i32 = VectorInputs_i32_0(&(inputs_1));
    var lightSpace_6 : mat4x4<f32> = mat4x4<f32>(row0_0, row1_0, row2_0, row3_0);
    var hit_6 : CascadeHit_0 = cascade_hit_0(lightSpace_6, world_0);
    var outputs_1 : VectorOutputs_0 = vector_outputs_0(_S19);
    var _S20 : i32 = select_cascade_0(viewDepth_4, splits_4, count_4);
    VectorOutputs_put_0(&(outputs_1), u32(_S20));
    VectorOutputs_put_4(&(outputs_1), fullscreen_uv_to_ndc_0(hit_6.uv_4));
    VectorOutputs_put_2(&(outputs_1), hit_6.depth_0);
    var _S21 : u32;
    if(hit_6.inside_0)
    {
        _S21 = u32(1);
    }
    else
    {
        _S21 = u32(0);
    }
    VectorOutputs_put_0(&(outputs_1), _S21);
    VectorOutputs_put_2(&(outputs_1), cascade_bias_0(nDotL_4, biasScale_5));
    VectorOutputs_put_4(&(outputs_1), cascade_depth_slope_0(lightSpace_6, n_5) * vec2<f32>(1.0f, fullscreen_ndc_uv_y_sign_0()));
    VectorOutputs_put_2(&(outputs_1), cascade_visibility_1(lightSpace_6, hit_6, n_5, nDotL_4, biasScale_5, texel_4, radius_5));
    var map_3 : ScaledMap_0 = ScaledMap_x24init_0(lightSpace_6, biasScale_5, texel_4);
    VectorOutputs_put_0(&(outputs_1), u32(find_cascade_0(map_3, world_0, viewDepth_4, splits_4, count_4).cascade_3 + i32(1)));
    VectorOutputs_put_2(&(outputs_1), cascade_fade_0(viewDepth_4, splits_4, _S20, count_4));
    VectorOutputs_put_2(&(outputs_1), cascaded_visibility_0(map_3, world_0, viewDepth_4, splits_4, count_4, n_5, nDotL_4, radius_5));
    return;
}

