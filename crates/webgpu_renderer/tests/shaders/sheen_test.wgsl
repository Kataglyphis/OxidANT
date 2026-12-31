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

fn sheen_distribution_0( n_dot_h_0 : f32,  roughness_0 : f32) -> f32
{
    var power_0 : f32 = 1.0f / (roughness_0 * roughness_0);
    return (2.0f + power_0) * pow(max(1.0f - n_dot_h_0 * n_dot_h_0, 1.00000001168609742e-07f), 0.5f * power_0) / 6.2831854820251465f;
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

fn sheen_hiding_0( cosine_0 : f32,  roughness_1 : f32) -> f32
{
    var smoothness_0 : f32 = 1.0f - roughness_1 * roughness_1;
    var t_0 : f32 = smoothness_0 * smoothness_0;
    var a_0 : f32 = mix(21.547300338745117f, 25.324499130249023f, t_0);
    var b_0 : f32 = mix(3.8298699855804443f, 3.324350118637085f, t_0);
    var c_0 : f32 = mix(0.19822999835014343f, 0.16800999641418457f, t_0);
    var d_0 : f32 = mix(-1.9775999784469604f, -1.2739299535751343f, t_0);
    var e_0 : f32 = mix(-4.3205399513244629f, -4.8596701622009277f, t_0);
    var x_1 : f32 = clamp(cosine_0, 9.9999997473787516e-05f, 1.0f);
    var _S2 : bool = (x_1 < 0.5f);
    var near_0 : f32;
    if(_S2)
    {
        near_0 = x_1;
    }
    else
    {
        near_0 = 1.0f - x_1;
    }
    var curve_0 : f32 = a_0 / (1.0f + b_0 * pow(max(near_0, 1.00000001168609742e-07f), c_0)) + d_0 * near_0 + e_0;
    if(_S2)
    {
        return exp(curve_0);
    }
    return exp(2.0f * (a_0 / (1.0f + b_0 * pow(0.5f, c_0)) + d_0 * 0.5f + e_0) - curve_0);
}

fn sheen_lobe_0( n_0 : vec3<f32>,  v_0 : vec3<f32>,  l_0 : vec3<f32>,  roughness_2 : f32) -> f32
{
    var n_dot_l_0 : f32 = dot(n_0, l_0);
    if((n_dot_l_0 <= 0.0f))
    {
        return 0.0f;
    }
    var _S3 : f32 = max(dot(n_0, v_0), 9.9999997473787516e-05f);
    return sheen_distribution_0(saturate(dot(n_0, normalize(v_0 + l_0))), roughness_2) / ((1.0f + sheen_hiding_0(_S3, roughness_2) + sheen_hiding_0(n_dot_l_0, roughness_2)) * 4.0f * _S3);
}

fn sheen_energy_0( n_dot_v_0 : f32,  roughness_3 : f32) -> f32
{
    var u_0 : f32 = 2.0f * sqrt(clamp(n_dot_v_0, 9.9999997473787516e-05f, 1.0f)) - 1.0f;
    var _S4 : vec4<f32> = vec4<f32>((2.7000000476837158f * sqrt(clamp(roughness_3, 0.070000000298023224f, 1.0f)) - 1.7000000476837158f));
    var _S5 : f32 = u_0 * u_0;
    return exp(dot(((((vec4<f32>(0.62050002813339233f, 1.2259500026702881f, 0.1979299932718277f, -0.2125999927520752f) * _S4 + vec4<f32>(-1.1440900564193726f, -2.0266199111938477f, -1.0843700170516968f, -0.11653999984264374f)) * _S4 + vec4<f32>(0.33842000365257263f, 1.5206600427627563f, 1.5649000406265259f, 0.45194000005722046f)) * _S4 + vec4<f32>(0.027739999815821648f, -1.8876199722290039f, -1.3797199726104736f, -0.24627000093460083f)) * _S4 + vec4<f32>(0.67765998840332031f, 2.0054600238800049f, 1.4270700216293335f, 0.49434998631477356f)) * _S4 + vec4<f32>(-1.1346999406814575f, -1.7041300535202026f, -0.94463998079299927f, -0.4380899965763092f), vec4<f32>(1.0f, u_0, _S5, _S5 * u_0)));
}

@compute
@workgroup_size(1, 1, 1)
fn sheen_test_main(@builtin(global_invocation_id) tid_0 : vec3<u32>)
{
    var _S6 : u32 = tid_0.x;
    var inputs_1 : VectorInputs_0 = vector_inputs_0(_S6);
    var n_1 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var v_1 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var l_1 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var cosine_1 : f32 = VectorInputs_f32_0(&(inputs_1));
    var roughness_4 : f32 = VectorInputs_f32_0(&(inputs_1));
    var outputs_1 : VectorOutputs_0 = vector_outputs_0(_S6);
    VectorOutputs_put_1(&(outputs_1), sheen_distribution_0(cosine_1, roughness_4));
    VectorOutputs_put_1(&(outputs_1), sheen_hiding_0(cosine_1, roughness_4));
    VectorOutputs_put_1(&(outputs_1), sheen_lobe_0(n_1, v_1, l_1, roughness_4));
    VectorOutputs_put_1(&(outputs_1), sheen_energy_0(cosine_1, roughness_4));
    return;
}

