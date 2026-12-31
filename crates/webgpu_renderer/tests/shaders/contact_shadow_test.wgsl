@binding(0) @group(0) var<storage, read> vectorInputs_0 : array<u32>;

@binding(1) @group(0) var<storage, read_write> vectorOutputs_0 : array<u32>;

struct OneCaster_0
{
     front_0 : f32,
     back_0 : f32,
     slope_0 : f32,
};

fn OneCaster_buried_0( this_0 : OneCaster_0,  along_0 : f32) -> f32
{
    var _S1 : bool;
    if((along_0 > (this_0.front_0)))
    {
        _S1 = (along_0 < (this_0.back_0));
    }
    else
    {
        _S1 = false;
    }
    var _S2 : f32;
    if(_S1)
    {
        _S2 = this_0.slope_0 * (along_0 - this_0.front_0);
    }
    else
    {
        _S2 = -1.0f;
    }
    return _S2;
}

fn contact_hidden_0( buried_0 : f32,  reach_0 : f32,  along_1 : f32) -> f32
{
    var _S3 : bool;
    if((buried_0 <= 0.0f))
    {
        _S3 = true;
    }
    else
    {
        _S3 = (buried_0 >= (0.25f * reach_0));
    }
    if(_S3)
    {
        return 0.0f;
    }
    return saturate((1.0f - along_1) / 0.30000001192092896f);
}

fn contact_visibility_0( depth_0 : OneCaster_0,  reach_1 : f32,  shift_0 : f32) -> f32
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
        var _S4 : i32 = i_0 + i32(1);
        var along_2 : f32 = (f32(_S4) - shift_0) / 12.0f;
        var _S5 : f32 = max(hidden_0, contact_hidden_0(OneCaster_buried_0(depth_0, along_2), reach_1, along_2));
        hidden_0 = _S5;
        i_0 = _S4;
    }
    return 1.0f - hidden_0;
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

fn VectorInputs_u32_0( this_1 : ptr<function, VectorInputs_0>) -> u32
{
    var word_0 : u32 = vectorInputs_0[(*this_1).at_0];
    (*this_1).at_0 = (*this_1).at_0 + u32(1);
    return word_0;
}

fn VectorInputs_f32_0( this_2 : ptr<function, VectorInputs_0>) -> f32
{
    var _S6 : u32 = VectorInputs_u32_0(&((*this_2)));
    return (bitcast<f32>((_S6)));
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

fn VectorOutputs_put_0( this_3 : ptr<function, VectorOutputs_0>,  word_1 : u32)
{
    vectorOutputs_0[(*this_3).at_1] = word_1;
    (*this_3).at_1 = (*this_3).at_1 + u32(1);
    return;
}

fn VectorOutputs_put_1( this_4 : ptr<function, VectorOutputs_0>,  value_0 : f32)
{
    VectorOutputs_put_0(&((*this_4)), (bitcast<u32>((value_0))));
    return;
}

@compute
@workgroup_size(1, 1, 1)
fn contact_shadow_test_main(@builtin(global_invocation_id) tid_0 : vec3<u32>)
{
    var _S7 : u32 = tid_0.x;
    var inputs_1 : VectorInputs_0 = vector_inputs_0(_S7);
    var buried_1 : f32 = VectorInputs_f32_0(&(inputs_1));
    var reach_2 : f32 = VectorInputs_f32_0(&(inputs_1));
    var along_3 : f32 = VectorInputs_f32_0(&(inputs_1));
    var caster_0 : OneCaster_0;
    var _S8 : f32 = VectorInputs_f32_0(&(inputs_1));
    caster_0.front_0 = _S8;
    var _S9 : f32 = VectorInputs_f32_0(&(inputs_1));
    caster_0.back_0 = _S9;
    var _S10 : f32 = VectorInputs_f32_0(&(inputs_1));
    caster_0.slope_0 = _S10;
    var shift_1 : f32 = VectorInputs_f32_0(&(inputs_1));
    var outputs_1 : VectorOutputs_0 = vector_outputs_0(_S7);
    VectorOutputs_put_1(&(outputs_1), contact_hidden_0(buried_1, reach_2, along_3));
    VectorOutputs_put_1(&(outputs_1), contact_visibility_0(caster_0, reach_2, shift_1));
    return;
}

