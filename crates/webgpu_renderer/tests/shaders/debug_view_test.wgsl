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

fn VectorInputs_f32x4_0( this_3 : ptr<function, VectorInputs_0>) -> vec4<f32>
{
    var xyz_0 : vec3<f32> = VectorInputs_f32x3_0(&((*this_3)));
    var w_0 : f32 = VectorInputs_f32_0(&((*this_3)));
    return vec4<f32>(xyz_0, w_0);
}

fn VectorInputs_i32_0( this_4 : ptr<function, VectorInputs_0>) -> i32
{
    var _S2 : u32 = VectorInputs_u32_0(&((*this_4)));
    return (bitcast<i32>((_S2)));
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

fn srgb_to_linear_0( encoded_0 : vec3<f32>) -> vec3<f32>
{
    return select(pow((max(encoded_0, vec3<f32>(0.0f)) + vec3<f32>(0.054999999701976776f)) / vec3<f32>(1.0549999475479126f), vec3<f32>(2.4000000953674316f)), encoded_0 / vec3<f32>(12.920000076293945f), (encoded_0 < vec3<f32>(0.040449999272823334f)));
}

fn debug_code_0( value_0 : vec3<f32>) -> vec3<f32>
{
    return srgb_to_linear_0(saturate(value_0));
}

fn VectorOutputs_put_0( this_5 : ptr<function, VectorOutputs_0>,  word_1 : u32)
{
    vectorOutputs_0[(*this_5).at_1] = word_1;
    (*this_5).at_1 = (*this_5).at_1 + u32(1);
    return;
}

fn VectorOutputs_put_1( this_6 : ptr<function, VectorOutputs_0>,  value_1 : f32)
{
    VectorOutputs_put_0(&((*this_6)), (bitcast<u32>((value_1))));
    return;
}

fn VectorOutputs_put_2( this_7 : ptr<function, VectorOutputs_0>,  value_2 : vec3<f32>)
{
    VectorOutputs_put_1(&((*this_7)), value_2.x);
    VectorOutputs_put_1(&((*this_7)), value_2.y);
    VectorOutputs_put_1(&((*this_7)), value_2.z);
    return;
}

fn debug_nearness_0( viewDepth_0 : f32,  reach_0 : f32) -> f32
{
    return saturate(1.0f - viewDepth_0 / max(reach_0, 9.99999997475242708e-07f));
}

fn debug_cascade_code_0( cascade_0 : i32) -> vec3<f32>
{
    if(cascade_0 == i32(0))
    {
        return vec3<f32>(1.0f, 0.25f, 0.25f);
    }
    if(cascade_0 == i32(1))
    {
        return vec3<f32>(0.25f, 1.0f, 0.25f);
    }
    if(cascade_0 == i32(2))
    {
        return vec3<f32>(0.25f, 0.25f, 1.0f);
    }
    return vec3<f32>(0.5f, 0.5f, 0.5f);
}

struct SurfaceLayers_0
{
     coat_0 : f32,
     coat_roughness_0 : f32,
     coat_normal_0 : vec3<f32>,
     coat_energy_0 : vec2<f32>,
     sheen_0 : vec3<f32>,
     sheen_roughness_0 : f32,
     sheen_seen_0 : f32,
     anisotropy_0 : f32,
     stretch_0 : vec3<f32>,
     stretch_alpha_0 : vec2<f32>,
     transmission_0 : f32,
     through_alpha_0 : f32,
     thickness_0 : f32,
     bend_0 : f32,
     dispersion_0 : f32,
     absorption_0 : vec3<f32>,
     through_0 : vec3<f32>,
     film_0 : f32,
     film_ior_0 : f32,
     film_thickness_0 : f32,
     film_seen_0 : vec4<f32>,
};

struct SurfacePoint_0
{
     position_0 : vec3<f32>,
     n_0 : vec3<f32>,
     albedo_0 : vec3<f32>,
     metallic_0 : f32,
     dielectric_0 : vec4<f32>,
     roughness_0 : f32,
     occlusion_0 : f32,
     emissive_0 : vec3<f32>,
     layers_0 : SurfaceLayers_0,
};

fn debug_view_color_0( view_0 : u32,  s_0 : SurfacePoint_0,  viewDepth_1 : f32,  reach_1 : f32,  cascade_1 : i32) -> vec3<f32>
{
    if(view_0 == u32(1))
    {
        return saturate(s_0.albedo_0);
    }
    if(view_0 == u32(5))
    {
        return saturate(s_0.emissive_0);
    }
    if(view_0 == u32(7))
    {
        return saturate(s_0.dielectric_0.xyz);
    }
    if(view_0 == u32(2))
    {
        var _S3 : vec3<f32> = vec3<f32>(0.5f);
        return debug_code_0(s_0.n_0 * _S3 + _S3);
    }
    if(view_0 == u32(3))
    {
        return debug_code_0(vec3<f32>(s_0.roughness_0));
    }
    if(view_0 == u32(4))
    {
        return debug_code_0(vec3<f32>(s_0.metallic_0));
    }
    if(view_0 == u32(6))
    {
        return debug_code_0(vec3<f32>(s_0.occlusion_0));
    }
    if(view_0 == u32(8))
    {
        return debug_code_0(vec3<f32>(debug_nearness_0(viewDepth_1, reach_1)));
    }
    if(view_0 == u32(9))
    {
        return debug_code_0(debug_cascade_code_0(cascade_1));
    }
    return debug_code_0(vec3<f32>(0.125f, 0.125f, 0.125f));
}

@compute
@workgroup_size(1, 1, 1)
fn debug_view_test_main(@builtin(global_invocation_id) tid_0 : vec3<u32>)
{
    var _S4 : u32 = tid_0.x;
    var inputs_1 : VectorInputs_0 = vector_inputs_0(_S4);
    var view_1 : u32 = VectorInputs_u32_0(&(inputs_1));
    var s_1 : SurfacePoint_0;
    s_1.position_0 = vec3<f32>(0.0f);
    var _S5 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    s_1.n_0 = _S5;
    var _S6 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    s_1.albedo_0 = _S6;
    var _S7 : f32 = VectorInputs_f32_0(&(inputs_1));
    s_1.metallic_0 = _S7;
    var _S8 : f32 = VectorInputs_f32_0(&(inputs_1));
    s_1.roughness_0 = _S8;
    var _S9 : f32 = VectorInputs_f32_0(&(inputs_1));
    s_1.occlusion_0 = _S9;
    var _S10 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    s_1.emissive_0 = _S10;
    var _S11 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_1));
    s_1.dielectric_0 = _S11;
    var viewDepth_2 : f32 = VectorInputs_f32_0(&(inputs_1));
    var reach_2 : f32 = VectorInputs_f32_0(&(inputs_1));
    var cascade_2 : i32 = VectorInputs_i32_0(&(inputs_1));
    var outputs_1 : VectorOutputs_0 = vector_outputs_0(_S4);
    VectorOutputs_put_2(&(outputs_1), debug_code_0(_S5));
    VectorOutputs_put_1(&(outputs_1), debug_nearness_0(viewDepth_2, reach_2));
    VectorOutputs_put_2(&(outputs_1), debug_cascade_code_0(cascade_2));
    VectorOutputs_put_2(&(outputs_1), debug_view_color_0(view_1, s_1, viewDepth_2, reach_2, cascade_2));
    return;
}

