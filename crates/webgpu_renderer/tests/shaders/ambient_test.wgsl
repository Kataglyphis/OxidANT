@binding(0) @group(0) var<storage, read> vectorInputs_0 : array<u32>;

@binding(1) @group(0) var<storage, read_write> vectorOutputs_0 : array<u32>;

struct SkySeen_0
{
     diffuse_0 : vec3<f32>,
     mirror_0 : vec3<f32>,
};

fn share_below_horizon_0( height_0 : f32,  roughness_0 : f32) -> f32
{
    var sharpness_0 : f32 = 0.5f * (1.0f / max(roughness_0 * roughness_0, 9.9999997473787516e-05f) + sqrt(roughness_0));
    return 0.5f - 0.5f * sharpness_0 * height_0 / sqrt(1.0f + (sharpness_0 * sharpness_0 - 1.0f) * height_0 * height_0);
}

fn EchoMaps_energy_0( nDotV_0 : f32,  roughness_1 : f32) -> vec2<f32>
{
    return vec2<f32>(0.5f * nDotV_0 + 0.25f, 0.10000000149011612f * roughness_1);
}

fn turn_about_up_0( dir_0 : vec3<f32>,  yaw_0 : f32) -> vec3<f32>
{
    var c_0 : f32 = cos(yaw_0);
    var s_0 : f32 = sin(yaw_0);
    var _S1 : f32 = dir_0.x;
    var _S2 : f32 = dir_0.z;
    return vec3<f32>(c_0 * _S1 + s_0 * _S2, dir_0.y, c_0 * _S2 - s_0 * _S1);
}

fn EchoMaps_irradiance_0( n_0 : vec3<f32>) -> vec3<f32>
{
    var _S3 : vec3<f32> = vec3<f32>(0.5f);
    return n_0 * _S3 + _S3;
}

fn EchoMaps_reflection_0( r_0 : vec3<f32>,  roughness_2 : f32) -> vec3<f32>
{
    var _S4 : vec3<f32> = vec3<f32>(0.5f);
    return (r_0 * _S4 + _S4) * vec3<f32>((1.0f - 0.5f * roughness_2));
}

fn hemisphere_irradiance_0( n_1 : vec3<f32>) -> vec3<f32>
{
    var _S5 : f32 = n_1.y;
    return mix(vec3<f32>(0.18000000715255737f, 0.15999999642372131f, 0.15000000596046448f) * vec3<f32>(0.69999998807907104f), mix(vec3<f32>(0.55000001192092896f, 0.62000000476837158f, 0.72000002861022949f), vec3<f32>(0.090000003576278687f, 0.15999999642372131f, 0.34999999403953552f), vec3<f32>(pow(clamp(_S5, 0.0f, 1.0f), 0.69999998807907104f))), vec3<f32>(clamp(_S5 * 0.5f + 0.5f, 0.0f, 1.0f)));
}

fn sky_gradient_0( dir_1 : vec3<f32>) -> vec3<f32>
{
    var _S6 : f32 = dir_1.y;
    if((_S6 >= 0.0f))
    {
        return mix(vec3<f32>(0.55000001192092896f, 0.62000000476837158f, 0.72000002861022949f), vec3<f32>(0.090000003576278687f, 0.15999999642372131f, 0.34999999403953552f), vec3<f32>(pow(clamp(_S6, 0.0f, 1.0f), 0.69999998807907104f)));
    }
    else
    {
        return mix(vec3<f32>(0.55000001192092896f, 0.62000000476837158f, 0.72000002861022949f), vec3<f32>(0.18000000715255737f, 0.15999999642372131f, 0.15000000596046448f), vec3<f32>(clamp(- _S6 * 3.0f, 0.0f, 1.0f)));
    }
}

fn multiscatter_gain_0( energy_0 : vec2<f32>,  reflectance_0 : vec4<f32>) -> vec3<f32>
{
    return vec3<f32>(1.0f) + reflectance_0.xyz * vec3<f32>((1.0f / max(energy_0.x + energy_0.y, 0.0010000000474974513f) - 1.0f));
}

fn specular_albedo_0( energy_1 : vec2<f32>,  reflectance_1 : vec4<f32>) -> vec3<f32>
{
    return multiscatter_gain_0(energy_1, reflectance_1) * (reflectance_1.xyz * vec3<f32>(energy_1.x) + vec3<f32>((reflectance_1.w * energy_1.y)));
}

fn ambient_split_sum_0( irradiance_0 : vec3<f32>,  reflection_0 : vec3<f32>,  albedo_0 : vec3<f32>,  metallic_0 : f32,  reflectance_2 : vec4<f32>,  energy_2 : vec2<f32>) -> vec3<f32>
{
    var specularAlbedo_0 : vec3<f32> = specular_albedo_0(energy_2, reflectance_2);
    return saturate(vec3<f32>(1.0f) - specularAlbedo_0) * vec3<f32>((1.0f - metallic_0)) * albedo_0 * irradiance_0 + reflection_0 * specularAlbedo_0;
}

fn sky_ambient_0( baked_0 : bool,  sky_yaw_0 : f32,  ground_0 : vec3<f32>,  n_2 : vec3<f32>,  v_0 : vec3<f32>,  albedo_1 : vec3<f32>,  metallic_1 : f32,  roughness_3 : f32,  reflectance_3 : vec4<f32>,  surfaceEnergy_0 : vec2<f32>,  seen_0 : SkySeen_0) -> vec3<f32>
{
    var r_1 : vec3<f32> = reflect(- v_0, n_2);
    var down_0 : f32 = share_below_horizon_0(n_2.y, 1.0f);
    var aside_0 : f32 = share_below_horizon_0(r_1.y, roughness_3);
    var lit_0 : vec3<f32>;
    var irradiance_1 : vec3<f32>;
    var reflection_1 : vec3<f32>;
    var energy_3 : vec2<f32>;
    if(baked_0)
    {
        var _S7 : vec2<f32> = EchoMaps_energy_0(max(dot(n_2, v_0), 0.0f), roughness_3);
        var _S8 : vec3<f32> = EchoMaps_irradiance_0(turn_about_up_0(n_2, sky_yaw_0));
        var _S9 : vec3<f32> = EchoMaps_reflection_0(turn_about_up_0(r_1, sky_yaw_0), roughness_3);
        if((all(((ground_0 <= vec3<f32>(0.0f))))))
        {
            var irradiance_2 : vec3<f32> = _S8 * vec3<f32>(mix(seen_0.diffuse_0.x, seen_0.diffuse_0.y, down_0));
            var reflection_2 : vec3<f32> = _S9 * vec3<f32>(mix(seen_0.mirror_0.x, seen_0.mirror_0.y, aside_0));
            if(((max(seen_0.diffuse_0.z, seen_0.mirror_0.z)) > 0.0f))
            {
                lit_0 = EchoMaps_irradiance_0(vec3<f32>(0.0f, -1.0f, 0.0f));
            }
            else
            {
                lit_0 = ground_0;
            }
            irradiance_1 = irradiance_2;
            reflection_1 = reflection_2;
        }
        else
        {
            var _S10 : vec3<f32> = _S8 * vec3<f32>(seen_0.diffuse_0.x) + ground_0 * vec3<f32>((down_0 * seen_0.diffuse_0.y));
            var _S11 : vec3<f32> = _S9 * vec3<f32>(seen_0.mirror_0.x) + ground_0 * vec3<f32>((aside_0 * seen_0.mirror_0.y));
            lit_0 = ground_0;
            irradiance_1 = _S10;
            reflection_1 = _S11;
        }
        energy_3 = _S7;
    }
    else
    {
        var irradiance_3 : vec3<f32> = hemisphere_irradiance_0(n_2) * vec3<f32>(mix(seen_0.diffuse_0.x, seen_0.diffuse_0.y, down_0));
        var _S12 : vec3<f32> = mix(sky_gradient_0(r_1) * vec3<f32>(mix(seen_0.mirror_0.x, seen_0.mirror_0.y, aside_0)), irradiance_3, vec3<f32>((roughness_3 * roughness_3)));
        lit_0 = hemisphere_irradiance_0(vec3<f32>(0.0f, -1.0f, 0.0f));
        energy_3 = surfaceEnergy_0;
        irradiance_1 = irradiance_3;
        reflection_1 = _S12;
    }
    return ambient_split_sum_0(irradiance_1 + lit_0 * vec3<f32>(seen_0.diffuse_0.z), reflection_1 + lit_0 * vec3<f32>(seen_0.mirror_0.z), albedo_1, metallic_1, reflectance_3, energy_3);
}

fn sky_all_seen_0() -> SkySeen_0
{
    var seen_1 : SkySeen_0;
    const _S13 : vec3<f32> = vec3<f32>(1.0f, 1.0f, 0.0f);
    seen_1.diffuse_0 = _S13;
    seen_1.mirror_0 = _S13;
    return seen_1;
}

fn sky_ambient_1( baked_1 : bool,  sky_yaw_1 : f32,  ground_1 : vec3<f32>,  n_3 : vec3<f32>,  v_1 : vec3<f32>,  albedo_2 : vec3<f32>,  metallic_2 : f32,  roughness_4 : f32,  reflectance_4 : vec4<f32>,  surfaceEnergy_1 : vec2<f32>) -> vec3<f32>
{
    return sky_ambient_0(baked_1, sky_yaw_1, ground_1, n_3, v_1, albedo_2, metallic_2, roughness_4, reflectance_4, surfaceEnergy_1, sky_all_seen_0());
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

fn VectorInputs_u32_0( this_0 : ptr<function, VectorInputs_0>) -> u32
{
    var word_0 : u32 = vectorInputs_0[(*this_0).at_0];
    (*this_0).at_0 = (*this_0).at_0 + u32(1);
    return word_0;
}

fn VectorInputs_f32_0( this_1 : ptr<function, VectorInputs_0>) -> f32
{
    var _S14 : u32 = VectorInputs_u32_0(&((*this_1)));
    return (bitcast<f32>((_S14)));
}

fn VectorInputs_f32x3_0( this_2 : ptr<function, VectorInputs_0>) -> vec3<f32>
{
    var x_0 : f32 = VectorInputs_f32_0(&((*this_2)));
    var y_0 : f32 = VectorInputs_f32_0(&((*this_2)));
    var z_0 : f32 = VectorInputs_f32_0(&((*this_2)));
    return vec3<f32>(x_0, y_0, z_0);
}

fn VectorInputs_f32x2_0( this_3 : ptr<function, VectorInputs_0>) -> vec2<f32>
{
    var x_1 : f32 = VectorInputs_f32_0(&((*this_3)));
    var y_1 : f32 = VectorInputs_f32_0(&((*this_3)));
    return vec2<f32>(x_1, y_1);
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

fn analytic_ambient_0( n_4 : vec3<f32>,  v_2 : vec3<f32>,  albedo_3 : vec3<f32>,  metallic_3 : f32,  roughness_5 : f32,  reflectance_5 : vec4<f32>,  energy_4 : vec2<f32>) -> vec3<f32>
{
    var irradiance_4 : vec3<f32> = hemisphere_irradiance_0(n_4);
    return ambient_split_sum_0(irradiance_4, mix(sky_gradient_0(reflect(- v_2, n_4)), irradiance_4, vec3<f32>((roughness_5 * roughness_5))), albedo_3, metallic_3, reflectance_5, energy_4);
}

@compute
@workgroup_size(1, 1, 1)
fn ambient_test_main(@builtin(global_invocation_id) tid_0 : vec3<u32>)
{
    var _S15 : u32 = tid_0.x;
    var inputs_1 : VectorInputs_0 = vector_inputs_0(_S15);
    var n_5 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var v_3 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var albedo_4 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var metallic_4 : f32 = VectorInputs_f32_0(&(inputs_1));
    var roughness_6 : f32 = VectorInputs_f32_0(&(inputs_1));
    var f0_0 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var _S16 : f32 = VectorInputs_f32_0(&(inputs_1));
    var reflectance_6 : vec4<f32> = vec4<f32>(f0_0, _S16);
    var energy_5 : vec2<f32> = VectorInputs_f32x2_0(&(inputs_1));
    var irradiance_5 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var reflection_3 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var _S17 : u32 = VectorInputs_u32_0(&(inputs_1));
    var baked_2 : bool = _S17 != u32(0);
    var sky_yaw_2 : f32 = VectorInputs_f32_0(&(inputs_1));
    var ground_2 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var seen_2 : SkySeen_0;
    var _S18 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    seen_2.diffuse_0 = _S18;
    var _S19 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    seen_2.mirror_0 = _S19;
    var outputs_1 : VectorOutputs_0 = vector_outputs_0(_S15);
    VectorOutputs_put_2(&(outputs_1), ambient_split_sum_0(irradiance_5, reflection_3, albedo_4, metallic_4, reflectance_6, energy_5));
    VectorOutputs_put_2(&(outputs_1), analytic_ambient_0(n_5, v_3, albedo_4, metallic_4, roughness_6, reflectance_6, energy_5));
    VectorOutputs_put_2(&(outputs_1), sky_ambient_1(baked_2, sky_yaw_2, ground_2, n_5, v_3, albedo_4, metallic_4, roughness_6, reflectance_6, energy_5));
    VectorOutputs_put_2(&(outputs_1), sky_ambient_0(baked_2, sky_yaw_2, ground_2, n_5, v_3, albedo_4, metallic_4, roughness_6, reflectance_6, energy_5, seen_2));
    VectorOutputs_put_1(&(outputs_1), share_below_horizon_0(n_5.y, roughness_6));
    return;
}

