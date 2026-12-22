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

fn VectorInputs_f32x3_1( this_3 : ptr<function, VectorInputs_0>) -> vec3<f32>
{
    var x_1 : f32 = VectorInputs_f32_0(&((*this_3)));
    var y_1 : f32 = VectorInputs_f32_0(&((*this_3)));
    var z_1 : f32 = VectorInputs_f32_0(&((*this_3)));
    return vec3<f32>(x_1, y_1, z_1);
}

fn VectorInputs_f32x4_0( this_4 : ptr<function, VectorInputs_0>) -> vec4<f32>
{
    var xyz_0 : vec3<f32> = VectorInputs_f32x3_1(&((*this_4)));
    var w_0 : f32 = VectorInputs_f32_0(&((*this_4)));
    return vec4<f32>(xyz_0, w_0);
}

fn VectorInputs_f32x4_1( this_5 : ptr<function, VectorInputs_0>) -> vec4<f32>
{
    var xyz_1 : vec3<f32> = VectorInputs_f32x3_1(&((*this_5)));
    var w_1 : f32 = VectorInputs_f32_0(&((*this_5)));
    return vec4<f32>(xyz_1, w_1);
}

fn matrix_input_0( inputs_1 : ptr<function, VectorInputs_0>) -> mat4x4<f32>
{
    var row0_0 : vec4<f32> = VectorInputs_f32x4_1(&((*inputs_1)));
    var row1_0 : vec4<f32> = VectorInputs_f32x4_1(&((*inputs_1)));
    var row2_0 : vec4<f32> = VectorInputs_f32x4_1(&((*inputs_1)));
    var row3_0 : vec4<f32> = VectorInputs_f32x4_1(&((*inputs_1)));
    return mat4x4<f32>(row0_0, row1_0, row2_0, row3_0);
}

fn is_weighted_0( weights_0 : vec4<f32>) -> bool
{
    return (dot(weights_0, vec4<f32>(1.0f))) > 0.00009999999747379f;
}

fn blend_joints_0( joint0_0 : mat4x4<f32>,  joint1_0 : mat4x4<f32>,  joint2_0 : mat4x4<f32>,  joint3_0 : mat4x4<f32>,  weights_1 : vec4<f32>) -> mat4x4<f32>
{
    var _S2 : mat4x4<f32> = mat4x4<f32>(weights_1.x, weights_1.x, weights_1.x, weights_1.x, weights_1.x, weights_1.x, weights_1.x, weights_1.x, weights_1.x, weights_1.x, weights_1.x, weights_1.x, weights_1.x, weights_1.x, weights_1.x, weights_1.x);
    var _S3 : mat4x4<f32> = mat4x4<f32>(weights_1.y, weights_1.y, weights_1.y, weights_1.y, weights_1.y, weights_1.y, weights_1.y, weights_1.y, weights_1.y, weights_1.y, weights_1.y, weights_1.y, weights_1.y, weights_1.y, weights_1.y, weights_1.y);
    var _S4 : mat4x4<f32> = mat4x4<f32>(weights_1.z, weights_1.z, weights_1.z, weights_1.z, weights_1.z, weights_1.z, weights_1.z, weights_1.z, weights_1.z, weights_1.z, weights_1.z, weights_1.z, weights_1.z, weights_1.z, weights_1.z, weights_1.z);
    var _S5 : mat4x4<f32> = mat4x4<f32>(weights_1.w, weights_1.w, weights_1.w, weights_1.w, weights_1.w, weights_1.w, weights_1.w, weights_1.w, weights_1.w, weights_1.w, weights_1.w, weights_1.w, weights_1.w, weights_1.w, weights_1.w, weights_1.w);
    var _S6 : mat4x4<f32> = mat4x4<f32>(joint0_0[0] * _S2[0], joint0_0[1] * _S2[1], joint0_0[2] * _S2[2], joint0_0[3] * _S2[3]) + mat4x4<f32>(joint1_0[0] * _S3[0], joint1_0[1] * _S3[1], joint1_0[2] * _S3[2], joint1_0[3] * _S3[3]) + mat4x4<f32>(joint2_0[0] * _S4[0], joint2_0[1] * _S4[1], joint2_0[2] * _S4[2], joint2_0[3] * _S4[3]) + mat4x4<f32>(joint3_0[0] * _S5[0], joint3_0[1] * _S5[1], joint3_0[2] * _S5[2], joint3_0[3] * _S5[3]);
    var _S7 : mat4x4<f32> = mat4x4<f32>(1.0f / dot(weights_1, vec4<f32>(1.0f)), 1.0f / dot(weights_1, vec4<f32>(1.0f)), 1.0f / dot(weights_1, vec4<f32>(1.0f)), 1.0f / dot(weights_1, vec4<f32>(1.0f)), 1.0f / dot(weights_1, vec4<f32>(1.0f)), 1.0f / dot(weights_1, vec4<f32>(1.0f)), 1.0f / dot(weights_1, vec4<f32>(1.0f)), 1.0f / dot(weights_1, vec4<f32>(1.0f)), 1.0f / dot(weights_1, vec4<f32>(1.0f)), 1.0f / dot(weights_1, vec4<f32>(1.0f)), 1.0f / dot(weights_1, vec4<f32>(1.0f)), 1.0f / dot(weights_1, vec4<f32>(1.0f)), 1.0f / dot(weights_1, vec4<f32>(1.0f)), 1.0f / dot(weights_1, vec4<f32>(1.0f)), 1.0f / dot(weights_1, vec4<f32>(1.0f)), 1.0f / dot(weights_1, vec4<f32>(1.0f)));
    return mat4x4<f32>(_S6[0] * _S7[0], _S6[1] * _S7[1], _S6[2] * _S7[2], _S6[3] * _S7[3]);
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

fn VectorOutputs_put_0( this_6 : ptr<function, VectorOutputs_0>,  word_1 : u32)
{
    vectorOutputs_0[(*this_6).at_1] = word_1;
    (*this_6).at_1 = (*this_6).at_1 + u32(1);
    return;
}

fn VectorOutputs_put_1( this_7 : ptr<function, VectorOutputs_0>,  word_2 : u32)
{
    vectorOutputs_0[(*this_7).at_1] = word_2;
    (*this_7).at_1 = (*this_7).at_1 + u32(1);
    return;
}

fn VectorOutputs_put_2( this_8 : ptr<function, VectorOutputs_0>,  value_0 : f32)
{
    VectorOutputs_put_1(&((*this_8)), (bitcast<u32>((value_0))));
    return;
}

fn VectorOutputs_put_3( this_9 : ptr<function, VectorOutputs_0>,  value_1 : vec3<f32>)
{
    VectorOutputs_put_2(&((*this_9)), value_1.x);
    VectorOutputs_put_2(&((*this_9)), value_1.y);
    VectorOutputs_put_2(&((*this_9)), value_1.z);
    return;
}

fn VectorOutputs_put_4( this_10 : ptr<function, VectorOutputs_0>,  value_2 : vec3<f32>)
{
    VectorOutputs_put_2(&((*this_10)), value_2.x);
    VectorOutputs_put_2(&((*this_10)), value_2.y);
    VectorOutputs_put_2(&((*this_10)), value_2.z);
    return;
}

fn VectorOutputs_put_5( this_11 : ptr<function, VectorOutputs_0>,  value_3 : vec4<f32>)
{
    VectorOutputs_put_4(&((*this_11)), value_3.xyz);
    VectorOutputs_put_2(&((*this_11)), value_3.w);
    return;
}

fn mirror_sign_0( m_0 : mat3x3<f32>) -> f32
{
    var _S8 : f32;
    if((dot(m_0[i32(0)], cross(m_0[i32(1)], m_0[i32(2)]))) < 0.0f)
    {
        _S8 = -1.0f;
    }
    else
    {
        _S8 = 1.0f;
    }
    return _S8;
}

fn normal_transform_0( m_1 : mat3x3<f32>) -> mat3x3<f32>
{
    var _S9 : mat3x3<f32> = mat3x3<f32>(cross(m_1[i32(1)], m_1[i32(2)]), cross(m_1[i32(2)], m_1[i32(0)]), cross(m_1[i32(0)], m_1[i32(1)]));
    var _S10 : mat3x3<f32> = mat3x3<f32>(mirror_sign_0(m_1), mirror_sign_0(m_1), mirror_sign_0(m_1), mirror_sign_0(m_1), mirror_sign_0(m_1), mirror_sign_0(m_1), mirror_sign_0(m_1), mirror_sign_0(m_1), mirror_sign_0(m_1));
    return mat3x3<f32>(_S9[0] * _S10[0], _S9[1] * _S10[1], _S9[2] * _S10[2]);
}

fn normalize_or_0( v_0 : vec3<f32>,  fallback_0 : vec3<f32>) -> vec3<f32>
{
    var _S11 : vec3<f32>;
    if((dot(v_0, v_0)) > 1.00000000317107685e-30f)
    {
        _S11 = normalize(v_0);
    }
    else
    {
        _S11 = fallback_0;
    }
    return _S11;
}

fn posed_normal_0( model_0 : mat3x3<f32>,  normal_0 : vec3<f32>) -> vec3<f32>
{
    return normalize_or_0((((normal_0) * (normal_transform_0(model_0)))), vec3<f32>(0.0f));
}

fn posed_tangent_0( model_1 : mat3x3<f32>,  tangent_0 : vec4<f32>) -> vec4<f32>
{
    return vec4<f32>(normalize_or_0((((tangent_0.xyz) * (model_1))), vec3<f32>(0.0f)), tangent_0.w * mirror_sign_0(model_1));
}

@compute
@workgroup_size(1, 1, 1)
fn vertex_pose_test_main(@builtin(global_invocation_id) tid_0 : vec3<u32>)
{
    var _S12 : u32 = tid_0.x;
    var inputs_2 : VectorInputs_0 = vector_inputs_0(_S12);
    var joint0_1 : mat4x4<f32> = matrix_input_0(&(inputs_2));
    var joint1_1 : mat4x4<f32> = matrix_input_0(&(inputs_2));
    var joint2_1 : mat4x4<f32> = matrix_input_0(&(inputs_2));
    var joint3_1 : mat4x4<f32> = matrix_input_0(&(inputs_2));
    var weights_2 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_2));
    var normal_1 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_2));
    var tangent_1 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_2));
    var _S13 : bool = is_weighted_0(weights_2);
    var model_2 : mat4x4<f32>;
    if(_S13)
    {
        model_2 = blend_joints_0(joint0_1, joint1_1, joint2_1, joint3_1, weights_2);
    }
    else
    {
        model_2 = joint0_1;
    }
    var outputs_1 : VectorOutputs_0 = vector_outputs_0(_S12);
    var _S14 : u32;
    if(_S13)
    {
        _S14 = u32(1);
    }
    else
    {
        _S14 = u32(0);
    }
    VectorOutputs_put_0(&(outputs_1), _S14);
    VectorOutputs_put_5(&(outputs_1), model_2[i32(0)]);
    VectorOutputs_put_5(&(outputs_1), model_2[i32(1)]);
    VectorOutputs_put_5(&(outputs_1), model_2[i32(2)]);
    VectorOutputs_put_5(&(outputs_1), model_2[i32(3)]);
    var _S15 : mat3x3<f32> = mat3x3<f32>(model_2[i32(0)].xyz, model_2[i32(1)].xyz, model_2[i32(2)].xyz);
    VectorOutputs_put_3(&(outputs_1), posed_normal_0(_S15, normal_1));
    VectorOutputs_put_5(&(outputs_1), posed_tangent_0(_S15, tangent_1));
    return;
}

