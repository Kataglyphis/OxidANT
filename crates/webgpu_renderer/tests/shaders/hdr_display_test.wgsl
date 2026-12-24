@binding(0) @group(0) var<storage, read> vectorInputs_0 : array<u32>;

@binding(1) @group(0) var<storage, read_write> vectorOutputs_0 : array<u32>;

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

fn VectorInputs_u32_0( this_0 : ptr<function, VectorInputs_0>) -> u32
{
    var word_0 : u32 = vectorInputs_0[(*this_0).at_0];
    (*this_0).at_0 = (*this_0).at_0 + u32(1);
    return word_0;
}

fn VectorInputs_f32_0( this_1 : ptr<function, VectorInputs_0>) -> f32
{
    var _S1 : u32 = VectorInputs_u32_0(&((*this_1)));
    return (bitcast<f32>((_S1)));
}

fn VectorInputs_f32x3_0( this_2 : ptr<function, VectorInputs_0>) -> vec3<f32>
{
    var x_0 : f32 = VectorInputs_f32_0(&((*this_2)));
    var y_0 : f32 = VectorInputs_f32_0(&((*this_2)));
    var z_0 : f32 = VectorInputs_f32_0(&((*this_2)));
    return vec3<f32>(x_0, y_0, z_0);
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

fn hdr_highlights_0( mapped_0 : vec3<f32>,  peak_0 : f32) -> vec3<f32>
{
    var _S2 : f32 = max(mapped_0.x, max(mapped_0.y, mapped_0.z));
    var _S3 : bool;
    if((peak_0 <= 1.0f))
    {
        _S3 = true;
    }
    else
    {
        _S3 = (_S2 <= 0.5f);
    }
    if(_S3)
    {
        return mapped_0;
    }
    var room_0 : f32 = (peak_0 - 0.5f) / 0.5f;
    var _S4 : f32 = min((_S2 - 0.5f) / 0.5f, 1.0f);
    return mapped_0 * vec3<f32>(((0.5f + 0.5f * _S4 * room_0 / (room_0 - (room_0 - 1.0f) * _S4)) / _S2));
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

fn VectorOutputs_put_2( this_5 : ptr<function, VectorOutputs_0>,  value_1 : vec3<f32>)
{
    VectorOutputs_put_1(&((*this_5)), value_1.x);
    VectorOutputs_put_1(&((*this_5)), value_1.y);
    VectorOutputs_put_1(&((*this_5)), value_1.z);
    return;
}

fn srgb_to_linear_0( encoded_0 : vec3<f32>) -> vec3<f32>
{
    return select(pow((max(encoded_0, vec3<f32>(0.0f)) + vec3<f32>(0.054999999701976776f)) / vec3<f32>(1.0549999475479126f), vec3<f32>(2.4000000953674316f)), encoded_0 / vec3<f32>(12.920000076293945f), (encoded_0 < vec3<f32>(0.040449999272823334f)));
}

fn hdr_surface_0( encoded_scene_0 : vec3<f32>,  ui_0 : vec4<f32>,  white_0 : f32) -> vec3<f32>
{
    var encoded_1 : vec3<f32> = ui_0.xyz + encoded_scene_0 * vec3<f32>((1.0f - ui_0.w));
    if((white_0 <= 0.0f))
    {
        return encoded_1;
    }
    return srgb_to_linear_0(encoded_1) * vec3<f32>(white_0);
}

@compute
@workgroup_size(1, 1, 1)
fn hdr_display_test_main(@builtin(global_invocation_id) tid_0 : vec3<u32>)
{
    var _S5 : u32 = tid_0.x;
    var inputs_1 : VectorInputs_0 = vector_inputs_0(_S5);
    var mapped_1 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var peak_1 : f32 = VectorInputs_f32_0(&(inputs_1));
    var encoded_2 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var _S6 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var _S7 : f32 = VectorInputs_f32_0(&(inputs_1));
    var ui_1 : vec4<f32> = vec4<f32>(_S6, _S7);
    var white_1 : f32 = VectorInputs_f32_0(&(inputs_1));
    var outputs_1 : VectorOutputs_0 = vector_outputs_0(_S5);
    VectorOutputs_put_2(&(outputs_1), hdr_highlights_0(mapped_1, peak_1));
    VectorOutputs_put_2(&(outputs_1), hdr_surface_0(encoded_2, ui_1, white_1));
    return;
}

