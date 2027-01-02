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

fn no_layers_0() -> SurfaceLayers_0
{
    var layers_0 : SurfaceLayers_0;
    layers_0.coat_0 = 0.0f;
    layers_0.coat_roughness_0 = 0.0f;
    var _S2 : vec3<f32> = vec3<f32>(0.0f);
    layers_0.coat_normal_0 = _S2;
    var _S3 : vec2<f32> = vec2<f32>(0.0f);
    layers_0.coat_energy_0 = _S3;
    layers_0.sheen_0 = _S2;
    layers_0.sheen_roughness_0 = 0.0f;
    layers_0.sheen_seen_0 = 0.0f;
    layers_0.anisotropy_0 = 0.0f;
    layers_0.stretch_0 = _S2;
    layers_0.stretch_alpha_0 = _S3;
    layers_0.transmission_0 = 0.0f;
    layers_0.through_alpha_0 = 0.0f;
    layers_0.thickness_0 = 0.0f;
    layers_0.dispersion_0 = 0.0f;
    layers_0.bend_0 = 1.0f;
    layers_0.absorption_0 = _S2;
    layers_0.through_0 = _S2;
    layers_0.film_0 = 0.0f;
    layers_0.film_ior_0 = 1.0f;
    layers_0.film_thickness_0 = 0.0f;
    layers_0.film_seen_0 = vec4<f32>(0.0f);
    return layers_0;
}

struct GBufferTexels_0
{
     normalMetallic_0 : vec4<f32>,
     albedoOcclusion_0 : vec4<f32>,
     roughnessEmissive_0 : vec4<f32>,
     dielectric_0 : vec4<f32>,
};

struct SurfacePoint_0
{
     position_0 : vec3<f32>,
     n_0 : vec3<f32>,
     albedo_0 : vec3<f32>,
     metallic_0 : f32,
     dielectric_1 : vec4<f32>,
     roughness_0 : f32,
     occlusion_0 : f32,
     emissive_0 : vec3<f32>,
     layers_1 : SurfaceLayers_0,
};

fn gbuffer_pack_0( s_0 : SurfacePoint_0,  unlit_0 : bool) -> GBufferTexels_0
{
    var t_0 : GBufferTexels_0;
    var _S4 : f32;
    if(unlit_0)
    {
        _S4 = -1.0f;
    }
    else
    {
        _S4 = s_0.metallic_0;
    }
    t_0.normalMetallic_0 = vec4<f32>(s_0.n_0, _S4);
    t_0.albedoOcclusion_0 = vec4<f32>(s_0.albedo_0, s_0.occlusion_0);
    t_0.roughnessEmissive_0 = vec4<f32>(s_0.roughness_0, s_0.emissive_0);
    t_0.dielectric_0 = vec4<f32>(sqrt(saturate(s_0.dielectric_1.xyz)), s_0.dielectric_1.w);
    return t_0;
}

fn normalize_or_0( v_0 : vec3<f32>,  fallback_0 : vec3<f32>) -> vec3<f32>
{
    var _S5 : vec3<f32>;
    if(((dot(v_0, v_0)) > 1.00000000317107685e-30f))
    {
        _S5 = normalize(v_0);
    }
    else
    {
        _S5 = fallback_0;
    }
    return _S5;
}

fn gbuffer_unpack_0( t_1 : GBufferTexels_0,  position_1 : vec3<f32>) -> SurfacePoint_0
{
    var s_1 : SurfacePoint_0;
    s_1.position_0 = position_1;
    s_1.n_0 = normalize_or_0(t_1.normalMetallic_0.xyz, vec3<f32>(0.0f, 1.0f, 0.0f));
    s_1.albedo_0 = t_1.albedoOcclusion_0.xyz;
    s_1.metallic_0 = t_1.normalMetallic_0.w;
    s_1.roughness_0 = t_1.roughnessEmissive_0.x;
    s_1.occlusion_0 = t_1.albedoOcclusion_0.w;
    s_1.emissive_0 = t_1.roughnessEmissive_0.yzw;
    var _S6 : vec3<f32> = t_1.dielectric_0.xyz;
    s_1.dielectric_1 = vec4<f32>(_S6 * _S6, t_1.dielectric_0.w);
    s_1.layers_1 = no_layers_0();
    return s_1;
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

fn VectorOutputs_put_0( this_4 : ptr<function, VectorOutputs_0>,  word_1 : u32)
{
    vectorOutputs_0[(*this_4).at_1] = word_1;
    (*this_4).at_1 = (*this_4).at_1 + u32(1);
    return;
}

fn VectorOutputs_put_1( this_5 : ptr<function, VectorOutputs_0>,  value_0 : f32)
{
    VectorOutputs_put_0(&((*this_5)), (bitcast<u32>((value_0))));
    return;
}

fn VectorOutputs_put_2( this_6 : ptr<function, VectorOutputs_0>,  value_1 : vec3<f32>)
{
    VectorOutputs_put_1(&((*this_6)), value_1.x);
    VectorOutputs_put_1(&((*this_6)), value_1.y);
    VectorOutputs_put_1(&((*this_6)), value_1.z);
    return;
}

fn VectorOutputs_put_3( this_7 : ptr<function, VectorOutputs_0>,  value_2 : vec4<f32>)
{
    VectorOutputs_put_2(&((*this_7)), value_2.xyz);
    VectorOutputs_put_1(&((*this_7)), value_2.w);
    return;
}

fn gbuffer_unlit_0( normalMetallic_1 : vec4<f32>) -> bool
{
    return ((normalMetallic_1.w) < -0.5f);
}

fn has_sheen_0( layers_2 : SurfaceLayers_0) -> bool
{
    return ((max(layers_2.sheen_0.x, max(layers_2.sheen_0.y, layers_2.sheen_0.z))) > 0.0f);
}

fn has_layers_0( layers_3 : SurfaceLayers_0) -> bool
{
    var _S7 : bool;
    if(((layers_3.coat_0) > 0.0f))
    {
        _S7 = true;
    }
    else
    {
        _S7 = has_sheen_0(layers_3);
    }
    if(_S7)
    {
        _S7 = true;
    }
    else
    {
        _S7 = ((layers_3.anisotropy_0) > 0.0f);
    }
    if(_S7)
    {
        _S7 = true;
    }
    else
    {
        _S7 = ((layers_3.transmission_0) > 0.0f);
    }
    if(_S7)
    {
        _S7 = true;
    }
    else
    {
        _S7 = ((layers_3.film_0) > 0.0f);
    }
    return _S7;
}

@compute
@workgroup_size(1, 1, 1)
fn gbuffer_test_main(@builtin(global_invocation_id) tid_0 : vec3<u32>)
{
    var _S8 : u32 = tid_0.x;
    var inputs_1 : VectorInputs_0 = vector_inputs_0(_S8);
    var s_2 : SurfacePoint_0;
    var _S9 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    s_2.position_0 = _S9;
    var _S10 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    s_2.n_0 = _S10;
    var _S11 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    s_2.albedo_0 = _S11;
    var _S12 : f32 = VectorInputs_f32_0(&(inputs_1));
    s_2.metallic_0 = _S12;
    var _S13 : f32 = VectorInputs_f32_0(&(inputs_1));
    s_2.roughness_0 = _S13;
    var _S14 : f32 = VectorInputs_f32_0(&(inputs_1));
    s_2.occlusion_0 = _S14;
    var _S15 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    s_2.emissive_0 = _S15;
    var _S16 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_1));
    s_2.dielectric_1 = _S16;
    s_2.layers_1 = no_layers_0();
    var _S17 : u32 = VectorInputs_u32_0(&(inputs_1));
    var unlit_1 : bool = _S17 != u32(0);
    var stored_0 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_1));
    var packed_0 : GBufferTexels_0 = gbuffer_pack_0(s_2, unlit_1);
    var read_0 : GBufferTexels_0 = packed_0;
    read_0.normalMetallic_0 = stored_0;
    var back_0 : SurfacePoint_0 = gbuffer_unpack_0(read_0, _S9);
    var outputs_1 : VectorOutputs_0 = vector_outputs_0(_S8);
    VectorOutputs_put_3(&(outputs_1), packed_0.normalMetallic_0);
    VectorOutputs_put_3(&(outputs_1), packed_0.albedoOcclusion_0);
    VectorOutputs_put_3(&(outputs_1), packed_0.roughnessEmissive_0);
    VectorOutputs_put_3(&(outputs_1), packed_0.dielectric_0);
    var _S18 : u32;
    if(gbuffer_unlit_0(stored_0))
    {
        _S18 = u32(1);
    }
    else
    {
        _S18 = u32(0);
    }
    VectorOutputs_put_0(&(outputs_1), _S18);
    VectorOutputs_put_2(&(outputs_1), back_0.position_0);
    VectorOutputs_put_2(&(outputs_1), back_0.n_0);
    VectorOutputs_put_2(&(outputs_1), back_0.albedo_0);
    VectorOutputs_put_2(&(outputs_1), vec3<f32>(back_0.metallic_0, back_0.roughness_0, back_0.occlusion_0));
    VectorOutputs_put_2(&(outputs_1), back_0.emissive_0);
    VectorOutputs_put_3(&(outputs_1), back_0.dielectric_1);
    if(has_layers_0(back_0.layers_1))
    {
        _S18 = u32(1);
    }
    else
    {
        _S18 = u32(0);
    }
    VectorOutputs_put_0(&(outputs_1), _S18);
    return;
}

