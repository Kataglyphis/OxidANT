@binding(0) @group(0) var<storage, read> vectorInputs_0 : array<u32>;

@binding(1) @group(0) var<storage, read_write> vectorOutputs_0 : array<u32>;

struct BentTable_0
{
     size_0 : i32,
};

fn linear_to_srgb_0( c_0 : vec3<f32>) -> vec3<f32>
{
    return select(vec3<f32>(1.0549999475479126f) * pow(max(c_0, vec3<f32>(0.0f)), vec3<f32>(0.4166666567325592f)) - vec3<f32>(0.054999999701976776f), c_0 * vec3<f32>(12.920000076293945f), (c_0 < vec3<f32>(0.0031308000907301903f)));
}

fn BentTable_texel_0( this_0 : BentTable_0,  at_0 : vec3<i32>) -> vec3<f32>
{
    var c_1 : vec3<f32> = vec3<f32>(at_0) / vec3<f32>(f32(this_0.size_0 - i32(1)));
    return c_1 * c_1 * vec3<f32>(0.75f) + c_1.zxy * vec3<f32>(0.25f);
}

fn lut_color_0( lut_0 : BentTable_0,  size_1 : i32,  encoded_0 : vec3<f32>) -> vec3<f32>
{
    var at_1 : vec3<f32> = saturate(encoded_0) * vec3<f32>(f32(size_1 - i32(1)));
    var _S1 : vec3<i32> = min(vec3<i32>(at_1), vec3<i32>((size_1 - i32(2))));
    var inside_0 : vec3<f32> = at_1 - vec3<f32>(_S1);
    var _S2 : f32 = inside_0.x;
    var _S3 : f32 = inside_0.y;
    var _S4 : f32 = inside_0.z;
    var _S5 : f32 = max(_S2, max(_S3, _S4));
    var _S6 : f32 = min(_S2, min(_S3, _S4));
    var middle_0 : f32 = _S2 + _S3 + _S4 - _S5 - _S6;
    var first_0 : vec3<i32>;
    if((_S3 >= _S4))
    {
        first_0 = vec3<i32>(i32(0), i32(1), i32(0));
    }
    else
    {
        first_0 = vec3<i32>(i32(0), i32(0), i32(1));
    }
    var _S7 : bool;
    if((_S2 >= _S3))
    {
        _S7 = (_S2 >= _S4);
    }
    else
    {
        _S7 = false;
    }
    if(_S7)
    {
        first_0 = vec3<i32>(i32(1), i32(0), i32(0));
    }
    var second_0 : vec3<i32>;
    if((_S3 <= _S2))
    {
        second_0 = vec3<i32>(i32(1), i32(0), i32(1));
    }
    else
    {
        second_0 = vec3<i32>(i32(0), i32(1), i32(1));
    }
    if((_S4 <= _S2))
    {
        _S7 = (_S4 <= _S3);
    }
    else
    {
        _S7 = false;
    }
    if(_S7)
    {
        second_0 = vec3<i32>(i32(1), i32(1), i32(0));
    }
    return BentTable_texel_0(lut_0, _S1) * vec3<f32>((1.0f - _S5)) + BentTable_texel_0(lut_0, _S1 + first_0) * vec3<f32>((_S5 - middle_0)) + BentTable_texel_0(lut_0, _S1 + second_0) * vec3<f32>((middle_0 - _S6)) + BentTable_texel_0(lut_0, _S1 + vec3<i32>(i32(1))) * vec3<f32>(_S6);
}

fn srgb_to_linear_0( encoded_1 : vec3<f32>) -> vec3<f32>
{
    return select(pow((max(encoded_1, vec3<f32>(0.0f)) + vec3<f32>(0.054999999701976776f)) / vec3<f32>(1.0549999475479126f), vec3<f32>(2.4000000953674316f)), encoded_1 / vec3<f32>(12.920000076293945f), (encoded_1 < vec3<f32>(0.040449999272823334f)));
}

fn graded_0( lut_1 : BentTable_0,  size_2 : i32,  strength_0 : f32,  display_0 : vec3<f32>) -> vec3<f32>
{
    var _S8 : bool;
    if((size_2 < i32(2)))
    {
        _S8 = true;
    }
    else
    {
        _S8 = (strength_0 <= 0.0f);
    }
    if(_S8)
    {
        return display_0;
    }
    var encoded_2 : vec3<f32> = linear_to_srgb_0(display_0);
    return srgb_to_linear_0(saturate(mix(encoded_2, lut_color_0(lut_1, size_2, encoded_2), vec3<f32>(strength_0))));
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

fn VectorInputs_u32_0( this_1 : ptr<function, VectorInputs_0>) -> u32
{
    var word_0 : u32 = vectorInputs_0[(*this_1).at_2];
    (*this_1).at_2 = (*this_1).at_2 + u32(1);
    return word_0;
}

fn VectorInputs_i32_0( this_2 : ptr<function, VectorInputs_0>) -> i32
{
    var _S9 : u32 = VectorInputs_u32_0(&((*this_2)));
    return (bitcast<i32>((_S9)));
}

fn VectorInputs_f32_0( this_3 : ptr<function, VectorInputs_0>) -> f32
{
    var _S10 : u32 = VectorInputs_u32_0(&((*this_3)));
    return (bitcast<f32>((_S10)));
}

fn VectorInputs_f32x3_0( this_4 : ptr<function, VectorInputs_0>) -> vec3<f32>
{
    var x_0 : f32 = VectorInputs_f32_0(&((*this_4)));
    var y_0 : f32 = VectorInputs_f32_0(&((*this_4)));
    var z_0 : f32 = VectorInputs_f32_0(&((*this_4)));
    return vec3<f32>(x_0, y_0, z_0);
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

fn VectorOutputs_put_0( this_5 : ptr<function, VectorOutputs_0>,  word_1 : u32)
{
    vectorOutputs_0[(*this_5).at_3] = word_1;
    (*this_5).at_3 = (*this_5).at_3 + u32(1);
    return;
}

fn VectorOutputs_put_1( this_6 : ptr<function, VectorOutputs_0>,  value_0 : f32)
{
    VectorOutputs_put_0(&((*this_6)), (bitcast<u32>((value_0))));
    return;
}

fn VectorOutputs_put_2( this_7 : ptr<function, VectorOutputs_0>,  value_1 : vec3<f32>)
{
    VectorOutputs_put_1(&((*this_7)), value_1.x);
    VectorOutputs_put_1(&((*this_7)), value_1.y);
    VectorOutputs_put_1(&((*this_7)), value_1.z);
    return;
}

@compute
@workgroup_size(1, 1, 1)
fn color_lut_test_main(@builtin(global_invocation_id) tid_0 : vec3<u32>)
{
    var _S11 : u32 = tid_0.x;
    var inputs_1 : VectorInputs_0 = vector_inputs_0(_S11);
    var size_3 : i32 = VectorInputs_i32_0(&(inputs_1));
    var encoded_3 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var strength_1 : f32 = VectorInputs_f32_0(&(inputs_1));
    var display_1 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var table_0 : BentTable_0;
    var _S12 : i32 = max(size_3, i32(2));
    table_0.size_0 = _S12;
    var outputs_1 : VectorOutputs_0 = vector_outputs_0(_S11);
    VectorOutputs_put_2(&(outputs_1), lut_color_0(table_0, _S12, encoded_3));
    VectorOutputs_put_2(&(outputs_1), graded_0(table_0, size_3, strength_1, display_1));
    return;
}

