@binding(0) @group(0) var<storage, read> vectorInputs_0 : array<u32>;

@binding(1) @group(0) var<storage, read_write> vectorOutputs_0 : array<u32>;

struct TwoCards_0
{
     normal_0 : vec2<f32>,
     edge_0 : f32,
     card_0 : f32,
     wallEdge_0 : f32,
     wall_0 : f32,
     texel_0 : f32,
};

fn golden_turn_0( direction_0 : vec2<f32>) -> vec2<f32>
{
    var _S1 : f32 = direction_0.x;
    var _S2 : f32 = direction_0.y;
    return vec2<f32>(_S1 * -0.7373688817024231f - _S2 * 0.67549031972885132f, _S1 * 0.67549031972885132f + _S2 * -0.7373688817024231f);
}

fn TwoCards_past_card_0( this_0 : TwoCards_0,  uv_0 : vec2<f32>) -> f32
{
    return dot(uv_0, this_0.normal_0) - this_0.edge_0;
}

fn TwoCards_past_wall_0( this_1 : TwoCards_0,  uv_1 : vec2<f32>) -> f32
{
    return dot(uv_1, vec2<f32>(- this_1.normal_0.y, this_1.normal_0.x)) - this_1.wallEdge_0;
}

fn TwoCards_depth_0( this_2 : TwoCards_0,  uv_2 : vec2<f32>) -> f32
{
    if((TwoCards_past_card_0(this_2, uv_2)) > 0.0f)
    {
        return this_2.card_0;
    }
    var _S3 : f32;
    if((TwoCards_past_wall_0(this_2, uv_2)) > 0.0f)
    {
        _S3 = this_2.wall_0;
    }
    else
    {
        _S3 = 1.0f;
    }
    return _S3;
}

fn TwoCards_lit_0( this_3 : TwoCards_0,  uv_3 : vec2<f32>,  reference_0 : f32) -> f32
{
    var overCard_0 : f32;
    if(reference_0 > (this_3.card_0))
    {
        overCard_0 = saturate(0.5f - TwoCards_past_card_0(this_3, uv_3) / this_3.texel_0);
    }
    else
    {
        overCard_0 = 1.0f;
    }
    var overWall_0 : f32;
    if(reference_0 > (this_3.wall_0))
    {
        overWall_0 = saturate(0.5f - TwoCards_past_wall_0(this_3, uv_3) / this_3.texel_0);
    }
    else
    {
        overWall_0 = 1.0f;
    }
    return min(overCard_0, overWall_0);
}

fn soft_visibility_0( taps_0 : TwoCards_0,  uv_4 : vec2<f32>,  texel_1 : f32,  reference_1 : f32,  uv_depth_slope_0 : vec2<f32>,  reach_0 : f32,  least_0 : f32) -> f32
{
    var r_0 : f32;
    var _S4 : f32 = least_0 + texel_1;
    var _S5 : f32 = max(reach_0 * reference_1, least_0) + texel_1;
    const _S6 : vec2<f32> = vec2<f32>(1.0f, 0.0f);
    var turn_0 : vec2<f32> = _S6;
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
        var _S7 : bool = i_0 < i32(8);
        if(_S7)
        {
            r_0 = _S4 * sqrt((f32(i_0) + 0.5f) / 8.0f);
        }
        else
        {
            r_0 = _S4 * pow(_S5 / _S4, (f32(i_0 - i32(8)) + 0.5f) / 16.0f);
        }
        var offset_0 : vec2<f32> = turn_0 * vec2<f32>(r_0);
        var _S8 : vec2<f32> = golden_turn_0(turn_0);
        var gap_0 : f32 = min(reference_1 + dot(uv_depth_slope_0, offset_0), 1.0f) - TwoCards_depth_0(taps_0, uv_4 + offset_0);
        if(gap_0 > 0.0f)
        {
            var _S9 : f32 = min((reach_0 * gap_0 + _S4) / r_0, 1.0f);
            var share_0 : f32 = _S9 * _S9;
            var share_1 : f32 = share_0 * share_0;
            var weights_1 : f32 = weights_0 + share_1;
            gaps_0 = gaps_0 + share_1 * gap_0;
            weights_0 = weights_1;
        }
        else
        {
            var open_1 : f32;
            if(_S7)
            {
                open_1 = open_0 + 0.125f;
            }
            else
            {
                open_1 = open_0;
            }
            open_0 = open_1;
        }
        var _S10 : i32 = i_0 + i32(1);
        turn_0 = _S8;
        i_0 = _S10;
    }
    if(weights_0 <= 0.0f)
    {
        return 1.0f;
    }
    var _S11 : f32 = max(reach_0 * gaps_0 / weights_0, least_0);
    turn_0 = _S6;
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
        var r_1 : f32 = _S11 * sqrt((f32(i_0) + 0.5f) / 32.0f);
        var offset_1 : vec2<f32> = turn_0 * vec2<f32>(r_1);
        var _S12 : vec2<f32> = golden_turn_0(turn_0);
        var lit_0 : f32 = r_0 + TwoCards_lit_0(taps_0, uv_4 + offset_1, min(reference_1 + dot(uv_depth_slope_0, offset_1), 1.0f) - 0.80000001192092896f * open_0 * max(r_1 - _S4, 0.0f) / reach_0);
        var _S13 : i32 = i_0 + i32(1);
        turn_0 = _S12;
        i_0 = _S13;
        r_0 = lit_0;
    }
    return r_0 / 32.0f;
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

fn VectorInputs_u32_0( this_4 : ptr<function, VectorInputs_0>) -> u32
{
    var word_0 : u32 = vectorInputs_0[(*this_4).at_0];
    (*this_4).at_0 = (*this_4).at_0 + u32(1);
    return word_0;
}

fn VectorInputs_f32_0( this_5 : ptr<function, VectorInputs_0>) -> f32
{
    var _S14 : u32 = VectorInputs_u32_0(&((*this_5)));
    return (bitcast<f32>((_S14)));
}

fn VectorInputs_f32_1( this_6 : ptr<function, VectorInputs_0>) -> f32
{
    var _S15 : u32 = VectorInputs_u32_0(&((*this_6)));
    return (bitcast<f32>((_S15)));
}

fn VectorInputs_f32x2_0( this_7 : ptr<function, VectorInputs_0>) -> vec2<f32>
{
    var x_0 : f32 = VectorInputs_f32_1(&((*this_7)));
    var y_0 : f32 = VectorInputs_f32_1(&((*this_7)));
    return vec2<f32>(x_0, y_0);
}

fn VectorInputs_i32_0( this_8 : ptr<function, VectorInputs_0>) -> i32
{
    var _S16 : u32 = VectorInputs_u32_0(&((*this_8)));
    return (bitcast<i32>((_S16)));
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

fn VectorOutputs_put_0( this_9 : ptr<function, VectorOutputs_0>,  word_1 : u32)
{
    vectorOutputs_0[(*this_9).at_1] = word_1;
    (*this_9).at_1 = (*this_9).at_1 + u32(1);
    return;
}

fn VectorOutputs_put_1( this_10 : ptr<function, VectorOutputs_0>,  value_0 : f32)
{
    VectorOutputs_put_0(&((*this_10)), (bitcast<u32>((value_0))));
    return;
}

fn VectorOutputs_put_2( this_11 : ptr<function, VectorOutputs_0>,  value_1 : f32)
{
    VectorOutputs_put_0(&((*this_11)), (bitcast<u32>((value_1))));
    return;
}

fn VectorOutputs_put_3( this_12 : ptr<function, VectorOutputs_0>,  value_2 : vec2<f32>)
{
    VectorOutputs_put_2(&((*this_12)), value_2.x);
    VectorOutputs_put_2(&((*this_12)), value_2.y);
    return;
}

fn pcf_disk_radius_0( radius_0 : i32) -> f32
{
    return 2.0f * sqrt(f32(radius_0 * (radius_0 + i32(1))) / 3.0f);
}

@compute
@workgroup_size(1, 1, 1)
fn soft_shadow_test_main(@builtin(global_invocation_id) tid_0 : vec3<u32>)
{
    var _S17 : u32 = tid_0.x;
    var inputs_1 : VectorInputs_0 = vector_inputs_0(_S17);
    var uv_5 : vec2<f32> = VectorInputs_f32x2_0(&(inputs_1));
    var texel_2 : f32 = VectorInputs_f32_0(&(inputs_1));
    var reference_2 : f32 = VectorInputs_f32_0(&(inputs_1));
    var slope_0 : vec2<f32> = VectorInputs_f32x2_0(&(inputs_1));
    var reach_1 : f32 = VectorInputs_f32_0(&(inputs_1));
    var least_1 : f32 = VectorInputs_f32_0(&(inputs_1));
    var taps_1 : TwoCards_0;
    var _S18 : vec2<f32> = VectorInputs_f32x2_0(&(inputs_1));
    taps_1.normal_0 = _S18;
    var _S19 : f32 = VectorInputs_f32_0(&(inputs_1));
    taps_1.edge_0 = _S19;
    var _S20 : f32 = VectorInputs_f32_0(&(inputs_1));
    taps_1.card_0 = _S20;
    var _S21 : f32 = VectorInputs_f32_0(&(inputs_1));
    taps_1.wallEdge_0 = _S21;
    var _S22 : f32 = VectorInputs_f32_0(&(inputs_1));
    taps_1.wall_0 = _S22;
    taps_1.texel_0 = texel_2;
    var radius_1 : i32 = VectorInputs_i32_0(&(inputs_1));
    var outputs_1 : VectorOutputs_0 = vector_outputs_0(_S17);
    VectorOutputs_put_3(&(outputs_1), golden_turn_0(_S18));
    VectorOutputs_put_1(&(outputs_1), pcf_disk_radius_0(radius_1));
    VectorOutputs_put_1(&(outputs_1), soft_visibility_0(taps_1, uv_5, texel_2, reference_2, slope_0, reach_1, least_1));
    return;
}

