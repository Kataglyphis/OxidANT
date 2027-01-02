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

fn surface_reflectance_0( albedo_0 : vec3<f32>,  metallic_0 : f32,  dielectric_0 : vec4<f32>) -> vec4<f32>
{
    return mix(dielectric_0, vec4<f32>(albedo_0, 1.0f), vec4<f32>(metallic_0));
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

fn hdr_safe_0( radiance_0 : vec3<f32>) -> vec3<f32>
{
    var _S2 : vec3<f32> = vec3<f32>(0.0f);
    return clamp(select(radiance_0, _S2, ((((bitcast<vec3<u32>>((radiance_0))) & (vec3<u32>(u32(2147483647))))) > vec3<u32>(u32(2139095040)))), _S2, vec3<f32>(65000.0f));
}

fn surface_lighting_0( sunDirect_0 : vec3<f32>,  sunVisibility_0 : f32,  shadowStrength_0 : f32,  punctual_0 : vec3<f32>,  ambient_0 : vec3<f32>,  emissive_0 : vec3<f32>) -> vec3<f32>
{
    return hdr_safe_0(sunDirect_0 * vec3<f32>(mix(1.0f, sunVisibility_0, shadowStrength_0)) + punctual_0 + ambient_0 + emissive_0);
}

fn screen_space_occlusion_0( occlusion_0 : f32,  strength_0 : f32,  blended_0 : bool) -> f32
{
    var _S3 : f32;
    if(blended_0)
    {
        _S3 = 1.0f;
    }
    else
    {
        _S3 = mix(1.0f, saturate(occlusion_0), saturate(strength_0));
    }
    return _S3;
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
    var _S4 : vec3<f32> = vec3<f32>(0.0f);
    layers_0.coat_normal_0 = _S4;
    var _S5 : vec2<f32> = vec2<f32>(0.0f);
    layers_0.coat_energy_0 = _S5;
    layers_0.sheen_0 = _S4;
    layers_0.sheen_roughness_0 = 0.0f;
    layers_0.sheen_seen_0 = 0.0f;
    layers_0.anisotropy_0 = 0.0f;
    layers_0.stretch_0 = _S4;
    layers_0.stretch_alpha_0 = _S5;
    layers_0.transmission_0 = 0.0f;
    layers_0.through_alpha_0 = 0.0f;
    layers_0.thickness_0 = 0.0f;
    layers_0.dispersion_0 = 0.0f;
    layers_0.bend_0 = 1.0f;
    layers_0.absorption_0 = _S4;
    layers_0.through_0 = _S4;
    layers_0.film_0 = 0.0f;
    layers_0.film_ior_0 = 1.0f;
    layers_0.film_thickness_0 = 0.0f;
    layers_0.film_seen_0 = vec4<f32>(0.0f);
    return layers_0;
}

fn VectorOutputs_put_4( this_8 : ptr<function, VectorOutputs_0>,  value_3 : vec2<f32>)
{
    VectorOutputs_put_1(&((*this_8)), value_3.x);
    VectorOutputs_put_1(&((*this_8)), value_3.y);
    return;
}

fn has_sheen_0( layers_1 : SurfaceLayers_0) -> bool
{
    return ((max(layers_1.sheen_0.x, max(layers_1.sheen_0.y, layers_1.sheen_0.z))) > 0.0f);
}

fn has_layers_0( layers_2 : SurfaceLayers_0) -> bool
{
    var _S6 : bool;
    if(((layers_2.coat_0) > 0.0f))
    {
        _S6 = true;
    }
    else
    {
        _S6 = has_sheen_0(layers_2);
    }
    if(_S6)
    {
        _S6 = true;
    }
    else
    {
        _S6 = ((layers_2.anisotropy_0) > 0.0f);
    }
    if(_S6)
    {
        _S6 = true;
    }
    else
    {
        _S6 = ((layers_2.transmission_0) > 0.0f);
    }
    if(_S6)
    {
        _S6 = true;
    }
    else
    {
        _S6 = ((layers_2.film_0) > 0.0f);
    }
    return _S6;
}

fn normalize_or_0( v_0 : vec3<f32>,  fallback_0 : vec3<f32>) -> vec3<f32>
{
    var _S7 : vec3<f32>;
    if(((dot(v_0, v_0)) > 1.00000000317107685e-30f))
    {
        _S7 = normalize(v_0);
    }
    else
    {
        _S7 = fallback_0;
    }
    return _S7;
}

fn material_layers_0( lobes_0 : vec4<f32>,  sheen_1 : vec4<f32>,  normal_0 : vec3<f32>,  tangent_0 : vec4<f32>,  front_face_0 : bool) -> SurfaceLayers_0
{
    var layers_3 : SurfaceLayers_0 = no_layers_0();
    layers_3.coat_0 = lobes_0.x;
    layers_3.coat_roughness_0 = max(lobes_0.y, 0.045000001788139343f);
    var _S8 : vec3<f32>;
    if(front_face_0)
    {
        _S8 = normal_0;
    }
    else
    {
        _S8 = - normal_0;
    }
    layers_3.coat_normal_0 = _S8;
    layers_3.sheen_0 = sheen_1.xyz;
    layers_3.sheen_roughness_0 = max(sheen_1.w, 0.070000000298023224f);
    layers_3.anisotropy_0 = lobes_0.z;
    var _S9 : vec3<f32> = tangent_0.xyz;
    var t_0 : vec3<f32> = normalize_or_0(_S9 - normal_0 * vec3<f32>(dot(normal_0, _S9)), vec3<f32>(0.0f));
    var _S10 : f32 = lobes_0.w;
    layers_3.stretch_0 = vec3<f32>(cos(_S10)) * t_0 + vec3<f32>((sin(_S10) * tangent_0.w)) * cross(normal_0, t_0);
    return layers_3;
}

@compute
@workgroup_size(1, 1, 1)
fn surface_lighting_test_main(@builtin(global_invocation_id) tid_0 : vec3<u32>)
{
    var _S11 : u32 = tid_0.x;
    var inputs_1 : VectorInputs_0 = vector_inputs_0(_S11);
    var albedo_1 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var metallic_1 : f32 = VectorInputs_f32_0(&(inputs_1));
    var dielectric_1 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_1));
    var sun_0 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var visibility_0 : f32 = VectorInputs_f32_0(&(inputs_1));
    var strength_1 : f32 = VectorInputs_f32_0(&(inputs_1));
    var punctual_1 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var ambient_1 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var emissive_1 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var occlusion_1 : f32 = VectorInputs_f32_0(&(inputs_1));
    var occlusionStrength_0 : f32 = VectorInputs_f32_0(&(inputs_1));
    var blended_1 : u32 = VectorInputs_u32_0(&(inputs_1));
    var lobes_1 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_1));
    var sheen_2 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_1));
    var vertex_normal_0 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var tangent_1 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_1));
    var _S12 : u32 = VectorInputs_u32_0(&(inputs_1));
    var front_face_1 : bool = _S12 != u32(0);
    var outputs_1 : VectorOutputs_0 = vector_outputs_0(_S11);
    VectorOutputs_put_3(&(outputs_1), surface_reflectance_0(albedo_1, metallic_1, dielectric_1));
    VectorOutputs_put_2(&(outputs_1), surface_lighting_0(sun_0, visibility_0, strength_1, punctual_1, ambient_1, emissive_1));
    VectorOutputs_put_1(&(outputs_1), screen_space_occlusion_0(occlusion_1, occlusionStrength_0, blended_1 != u32(0)));
    var none_0 : SurfaceLayers_0 = no_layers_0();
    VectorOutputs_put_4(&(outputs_1), vec2<f32>(none_0.coat_0, none_0.coat_roughness_0));
    VectorOutputs_put_3(&(outputs_1), vec4<f32>(none_0.sheen_0, none_0.sheen_roughness_0));
    VectorOutputs_put_3(&(outputs_1), vec4<f32>(none_0.stretch_0, none_0.anisotropy_0));
    var _S13 : u32;
    if(has_layers_0(none_0))
    {
        _S13 = u32(1);
    }
    else
    {
        _S13 = u32(0);
    }
    VectorOutputs_put_0(&(outputs_1), _S13);
    var layers_4 : SurfaceLayers_0 = material_layers_0(lobes_1, sheen_2, vertex_normal_0, tangent_1, front_face_1);
    if(has_layers_0(layers_4))
    {
        _S13 = u32(1);
    }
    else
    {
        _S13 = u32(0);
    }
    VectorOutputs_put_0(&(outputs_1), _S13);
    VectorOutputs_put_4(&(outputs_1), vec2<f32>(layers_4.coat_0, layers_4.coat_roughness_0));
    VectorOutputs_put_2(&(outputs_1), layers_4.coat_normal_0);
    if(has_sheen_0(layers_4))
    {
        _S13 = u32(1);
    }
    else
    {
        _S13 = u32(0);
    }
    VectorOutputs_put_0(&(outputs_1), _S13);
    VectorOutputs_put_3(&(outputs_1), vec4<f32>(layers_4.sheen_0, layers_4.sheen_roughness_0));
    VectorOutputs_put_3(&(outputs_1), vec4<f32>(layers_4.stretch_0, layers_4.anisotropy_0));
    return;
}

