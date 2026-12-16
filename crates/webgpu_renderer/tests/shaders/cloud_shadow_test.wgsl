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

fn VectorInputs_u32_1( this_1 : ptr<function, VectorInputs_0>) -> u32
{
    var word_1 : u32 = vectorInputs_0[(*this_1).at_0];
    (*this_1).at_0 = (*this_1).at_0 + u32(1);
    return word_1;
}

fn VectorInputs_f32_0( this_2 : ptr<function, VectorInputs_0>) -> f32
{
    var _S1 : u32 = VectorInputs_u32_1(&((*this_2)));
    return (bitcast<f32>((_S1)));
}

fn VectorInputs_f32_1( this_3 : ptr<function, VectorInputs_0>) -> f32
{
    var _S2 : u32 = VectorInputs_u32_1(&((*this_3)));
    return (bitcast<f32>((_S2)));
}

fn VectorInputs_f32x3_0( this_4 : ptr<function, VectorInputs_0>) -> vec3<f32>
{
    var x_0 : f32 = VectorInputs_f32_1(&((*this_4)));
    var y_0 : f32 = VectorInputs_f32_1(&((*this_4)));
    var z_0 : f32 = VectorInputs_f32_1(&((*this_4)));
    return vec3<f32>(x_0, y_0, z_0);
}

fn VectorInputs_f32x3_1( this_5 : ptr<function, VectorInputs_0>) -> vec3<f32>
{
    var x_1 : f32 = VectorInputs_f32_1(&((*this_5)));
    var y_1 : f32 = VectorInputs_f32_1(&((*this_5)));
    var z_1 : f32 = VectorInputs_f32_1(&((*this_5)));
    return vec3<f32>(x_1, y_1, z_1);
}

fn VectorInputs_f32x4_0( this_6 : ptr<function, VectorInputs_0>) -> vec4<f32>
{
    var xyz_0 : vec3<f32> = VectorInputs_f32x3_1(&((*this_6)));
    var w_0 : f32 = VectorInputs_f32_1(&((*this_6)));
    return vec4<f32>(xyz_0, w_0);
}

fn VectorInputs_i32_0( this_7 : ptr<function, VectorInputs_0>) -> i32
{
    var _S3 : u32 = VectorInputs_u32_1(&((*this_7)));
    return (bitcast<i32>((_S3)));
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

struct CloudShadowSpace_0
{
     u_0 : vec3<f32>,
     v_0 : vec3<f32>,
     centre_0 : vec2<f32>,
     half_extent_0 : vec2<f32>,
};

struct Clouds_0
{
     num_march_steps_0 : i32,
     num_march_steps_to_light_0 : i32,
     radius_0 : vec3<f32>,
     offset_0 : vec3<f32>,
     threshold_0 : f32,
     scale_0 : f32,
     pillowness_0 : f32,
     cirrus_effect_0 : f32,
     powder_effect_0 : bool,
     wind_offset_0 : vec3<f32>,
};

fn cloud_shadow_space_0( cloud_0 : Clouds_0,  toLight_0 : vec3<f32>) -> CloudShadowSpace_0
{
    var reference_0 : vec3<f32>;
    if((abs(toLight_0.y)) > 0.99900001287460327f)
    {
        reference_0 = vec3<f32>(1.0f, 0.0f, 0.0f);
    }
    else
    {
        reference_0 = vec3<f32>(0.0f, 1.0f, 0.0f);
    }
    var space_0 : CloudShadowSpace_0;
    var _S4 : vec3<f32> = normalize(cross(reference_0, toLight_0));
    space_0.u_0 = _S4;
    var _S5 : vec3<f32> = cross(toLight_0, _S4);
    space_0.v_0 = _S5;
    space_0.centre_0 = vec2<f32>(dot(_S4, cloud_0.offset_0), dot(_S5, cloud_0.offset_0));
    space_0.half_extent_0 = vec2<f32>(dot(abs(_S4), cloud_0.radius_0), dot(abs(_S5), cloud_0.radius_0));
    return space_0;
}

fn VectorOutputs_put_0( this_8 : ptr<function, VectorOutputs_0>,  word_2 : u32)
{
    vectorOutputs_0[(*this_8).at_1] = word_2;
    (*this_8).at_1 = (*this_8).at_1 + u32(1);
    return;
}

fn VectorOutputs_put_1( this_9 : ptr<function, VectorOutputs_0>,  value_0 : f32)
{
    VectorOutputs_put_0(&((*this_9)), (bitcast<u32>((value_0))));
    return;
}

fn VectorOutputs_put_2( this_10 : ptr<function, VectorOutputs_0>,  value_1 : f32)
{
    VectorOutputs_put_0(&((*this_10)), (bitcast<u32>((value_1))));
    return;
}

fn VectorOutputs_put_3( this_11 : ptr<function, VectorOutputs_0>,  value_2 : vec3<f32>)
{
    VectorOutputs_put_2(&((*this_11)), value_2.x);
    VectorOutputs_put_2(&((*this_11)), value_2.y);
    VectorOutputs_put_2(&((*this_11)), value_2.z);
    return;
}

fn VectorOutputs_put_4( this_12 : ptr<function, VectorOutputs_0>,  value_3 : vec2<f32>)
{
    VectorOutputs_put_2(&((*this_12)), value_3.x);
    VectorOutputs_put_2(&((*this_12)), value_3.y);
    return;
}

fn cloud_shadow_texel_position_0( space_1 : CloudShadowSpace_0,  position_0 : vec3<f32>) -> vec2<f32>
{
    var _S6 : vec2<f32> = vec2<f32>(0.5f);
    return ((vec2<f32>(dot(space_1.u_0, position_0), dot(space_1.v_0, position_0)) - space_1.centre_0) / space_1.half_extent_0 * _S6 + _S6) * vec2<f32>(512.0f) - _S6;
}

fn box_intersect_0( ro_0 : vec3<f32>,  rd_0 : vec3<f32>,  cloud_1 : Clouds_0,  oT_0 : ptr<function, vec2<f32>>) -> bool
{
    (*oT_0) = vec2<f32>(0.0f, 0.0f);
    var m_0 : vec3<f32> = vec3<f32>(1.0f) / select(rd_0, vec3<f32>(1.00000000317107685e-30f), rd_0 == vec3<f32>(0.0f));
    var k_0 : vec3<f32> = abs(m_0) * cloud_1.radius_0;
    var _S7 : vec3<f32> = (vec3<f32>(0) - m_0 * (ro_0 - cloud_1.offset_0));
    var t1_0 : vec3<f32> = _S7 - k_0;
    var t2_0 : vec3<f32> = _S7 + k_0;
    var _S8 : f32 = max(max(t1_0.x, t1_0.y), t1_0.z);
    var _S9 : f32 = min(min(t2_0.x, t2_0.y), t2_0.z);
    var _S10 : bool;
    if(_S8 > _S9)
    {
        _S10 = true;
    }
    else
    {
        _S10 = _S9 < 0.0f;
    }
    if(_S10)
    {
        return false;
    }
    (*oT_0) = vec2<f32>(_S8, _S9);
    return true;
}

fn box_intersect_1( ro_1 : vec3<f32>,  rd_1 : vec3<f32>,  cloud_2 : Clouds_0,  oT_1 : ptr<function, vec2<f32>>) -> bool
{
    (*oT_1) = vec2<f32>(0.0f, 0.0f);
    var m_1 : vec3<f32> = vec3<f32>(1.0f) / select(rd_1, vec3<f32>(1.00000000317107685e-30f), rd_1 == vec3<f32>(0.0f));
    var k_1 : vec3<f32> = abs(m_1) * cloud_2.radius_0;
    var _S11 : vec3<f32> = (vec3<f32>(0) - m_1 * (ro_1 - cloud_2.offset_0));
    var t1_1 : vec3<f32> = _S11 - k_1;
    var t2_1 : vec3<f32> = _S11 + k_1;
    var _S12 : f32 = max(max(t1_1.x, t1_1.y), t1_1.z);
    var _S13 : f32 = min(min(t2_1.x, t2_1.y), t2_1.z);
    var _S14 : bool;
    if(_S12 > _S13)
    {
        _S14 = true;
    }
    else
    {
        _S14 = _S13 < 0.0f;
    }
    if(_S14)
    {
        return false;
    }
    (*oT_1) = vec2<f32>(_S12, _S13);
    return true;
}

fn cloud_thinnest_extent_0( cloud_3 : Clouds_0) -> f32
{
    return 2.0f * min(min(cloud_3.radius_0.x, cloud_3.radius_0.y), cloud_3.radius_0.z);
}

fn cloud_march_steps_0( cloud_4 : Clouds_0,  marchLength_0 : f32) -> i32
{
    var _S15 : f32 = f32(cloud_4.num_march_steps_0);
    return i32(clamp(ceil(_S15 * marchLength_0 / cloud_thinnest_extent_0(cloud_4)), _S15, min(f32(cloud_4.num_march_steps_0 * i32(4)), 128.0f)));
}

struct ConstantNoise_0
{
     value_4 : vec4<f32>,
};

fn ConstantNoise_sample_noise_0( this_13 : ConstantNoise_0,  uvw_0 : vec3<f32>) -> vec4<f32>
{
    return this_13.value_4;
}

fn sample_density_0( noise_0 : ConstantNoise_0,  position_1 : vec3<f32>,  cloud_5 : Clouds_0) -> f32
{
    var local_0 : vec3<f32> = position_1 - cloud_5.offset_0 - cloud_5.wind_offset_0;
    var _S16 : vec3<f32> = vec3<f32>(0.5f);
    var noiseCoarse_0 : vec4<f32> = ConstantNoise_sample_noise_0(noise_0, fract(local_0 / vec3<f32>(256.0f) + _S16));
    var _S17 : f32 = (1.0f - cloud_5.pillowness_0) * 0.125f;
    var noiseFine_0 : vec4<f32> = ConstantNoise_sample_noise_0(noise_0, fract(local_0 / vec3<f32>(64.0f) + _S16));
    return (cloud_5.pillowness_0 * 0.25f * max(0.0f, noiseCoarse_0.x - cloud_5.threshold_0) * cloud_5.scale_0 + _S17 * max(0.0f, noiseCoarse_0.y - cloud_5.threshold_0) * cloud_5.scale_0 + _S17 * max(0.0f, noiseCoarse_0.z - cloud_5.threshold_0) * cloud_5.scale_0) * (1.0f - cloud_5.cirrus_effect_0) + max(0.0f, noiseCoarse_0.w - cloud_5.threshold_0) * cloud_5.scale_0 * cloud_5.cirrus_effect_0 + (0.60000002384185791f * max(0.0f, noiseFine_0.x - cloud_5.threshold_0) * cloud_5.scale_0 + 0.15000000596046448f * max(0.0f, noiseFine_0.y - cloud_5.threshold_0) * cloud_5.scale_0 + 0.15000000596046448f * max(0.0f, noiseFine_0.z - cloud_5.threshold_0) * cloud_5.scale_0) * 0.30000001192092896f;
}

fn light_optical_depth_0( noise_1 : ConstantNoise_0,  samplePos_0 : vec3<f32>,  directionToLight_0 : vec3<f32>,  cloud_6 : Clouds_0) -> f32
{
    var oT_2 : vec2<f32>;
    var intersection_0 : bool = box_intersect_0(samplePos_0, directionToLight_0, cloud_6, &(oT_2));
    if(!intersection_0)
    {
        return 0.0f;
    }
    var _S18 : f32 = max(oT_2.x, 0.0f);
    var _S19 : f32 = (oT_2.y - _S18) / f32(cloud_6.num_march_steps_to_light_0);
    var i_0 : i32 = i32(0);
    var totalDensity_0 : f32 = 0.0f;
    for(;;)
    {
        if(i_0 < (cloud_6.num_march_steps_to_light_0))
        {
        }
        else
        {
            break;
        }
        var totalDensity_1 : f32 = totalDensity_0 + sample_density_0(noise_1, samplePos_0 + directionToLight_0 * vec3<f32>((_S18 + (f32(i_0) + 0.5f) * _S19)), cloud_6) * _S19;
        i_0 = i_0 + i32(1);
        totalDensity_0 = totalDensity_1;
    }
    return totalDensity_0;
}

fn cloud_shadow_bake_0( noise_2 : ConstantNoise_0,  settings_0 : Clouds_0,  toLight_1 : vec3<f32>,  texel_0 : vec2<u32>) -> f32
{
    var space_2 : CloudShadowSpace_0 = cloud_shadow_space_0(settings_0, toLight_1);
    var planar_0 : vec2<f32> = space_2.centre_0 + ((vec2<f32>(texel_0) + vec2<f32>(0.5f)) / vec2<f32>(512.0f) * vec2<f32>(2.0f) - vec2<f32>(1.0f)) * space_2.half_extent_0;
    var origin_0 : vec3<f32> = space_2.u_0 * vec3<f32>(planar_0.x) + space_2.v_0 * vec3<f32>(planar_0.y) + toLight_1 * vec3<f32>((dot(toLight_1, settings_0.offset_0) - 2.0f * length(settings_0.radius_0)));
    var oT_3 : vec2<f32>;
    var _S20 : bool = box_intersect_1(origin_0, toLight_1, settings_0, &(oT_3));
    if(!_S20)
    {
        return 0.0f;
    }
    var cloud_7 : Clouds_0 = settings_0;
    cloud_7.num_march_steps_to_light_0 = min(cloud_march_steps_0(settings_0, oT_3.y - max(oT_3.x, 0.0f)), i32(16));
    return light_optical_depth_0(noise_2, origin_0, toLight_1, cloud_7);
}

struct RampTexels_0
{
     ramp_0 : vec3<f32>,
     broken_0 : u32,
};

fn RampTexels_optical_depth_0( this_14 : RampTexels_0,  texel_1 : vec2<i32>) -> f32
{
    var _S21 : f32;
    if((this_14.broken_0) != u32(0))
    {
        _S21 = (bitcast<f32>((this_14.broken_0)));
    }
    else
    {
        _S21 = this_14.ramp_0.x + this_14.ramp_0.y * f32(texel_1.x) + this_14.ramp_0.z * f32(texel_1.y);
    }
    return _S21;
}

fn cloud_shadow_bilinear_0( texels_0 : RampTexels_0,  position_2 : vec2<f32>) -> f32
{
    var base_0 : vec2<f32> = floor(position_2);
    var f_0 : vec2<f32> = position_2 - base_0;
    var _S22 : vec2<i32> = vec2<i32>(base_0);
    var _S23 : vec2<i32> = vec2<i32>(i32(0));
    var _S24 : vec2<i32> = vec2<i32>(i32(511));
    var lo_0 : vec2<i32> = clamp(_S22, _S23, _S24);
    var hi_0 : vec2<i32> = clamp(_S22 + vec2<i32>(i32(1)), _S23, _S24);
    var _S25 : f32 = f_0.x;
    return mix(mix(RampTexels_optical_depth_0(texels_0, lo_0), RampTexels_optical_depth_0(texels_0, vec2<i32>(hi_0.x, lo_0.y)), _S25), mix(RampTexels_optical_depth_0(texels_0, vec2<i32>(lo_0.x, hi_0.y)), RampTexels_optical_depth_0(texels_0, hi_0), _S25), f_0.y);
}

fn is_finite_0( x_2 : f32) -> bool
{
    return (((bitcast<u32>((x_2))) & (u32(2139095040)))) != u32(2139095040);
}

fn cloud_sun_transmittance_0( texels_1 : RampTexels_0,  cloud_8 : Clouds_0,  toLight_2 : vec3<f32>,  position_3 : vec3<f32>) -> f32
{
    var oT_4 : vec2<f32>;
    var _S26 : bool = box_intersect_1(position_3, toLight_2, cloud_8, &(oT_4));
    if(!_S26)
    {
        return 1.0f;
    }
    var chord_0 : f32 = oT_4.y - oT_4.x;
    var ahead_0 : f32;
    if(chord_0 > 0.0f)
    {
        ahead_0 = saturate((oT_4.y - max(oT_4.x, 0.0f)) / chord_0);
    }
    else
    {
        ahead_0 = 0.0f;
    }
    var _S27 : f32 = cloud_shadow_bilinear_0(texels_1, cloud_shadow_texel_position_0(cloud_shadow_space_0(cloud_8, toLight_2), position_3));
    var _S28 : bool;
    if(is_finite_0(_S27))
    {
        _S28 = _S27 > 0.0f;
    }
    else
    {
        _S28 = false;
    }
    var tau_0 : f32;
    if(_S28)
    {
        tau_0 = _S27;
    }
    else
    {
        tau_0 = 0.0f;
    }
    return exp(- tau_0 * ahead_0);
}

@compute
@workgroup_size(1, 1, 1)
fn cloud_shadow_test_main(@builtin(global_invocation_id) tid_0 : vec3<u32>)
{
    var _S29 : u32 = tid_0.x;
    var inputs_1 : VectorInputs_0 = vector_inputs_0(_S29);
    var cloud_9 : Clouds_0;
    var _S30 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    cloud_9.radius_0 = _S30;
    var _S31 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    cloud_9.offset_0 = _S31;
    var toLight_3 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var position_4 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var texelX_0 : u32 = VectorInputs_u32_0(&(inputs_1));
    var texelY_0 : u32 = VectorInputs_u32_0(&(inputs_1));
    var noise_3 : ConstantNoise_0;
    var _S32 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_1));
    noise_3.value_4 = _S32;
    var _S33 : f32 = VectorInputs_f32_0(&(inputs_1));
    cloud_9.scale_0 = _S33;
    var _S34 : f32 = VectorInputs_f32_0(&(inputs_1));
    cloud_9.threshold_0 = _S34;
    var _S35 : f32 = VectorInputs_f32_0(&(inputs_1));
    cloud_9.pillowness_0 = _S35;
    var _S36 : f32 = VectorInputs_f32_0(&(inputs_1));
    cloud_9.cirrus_effect_0 = _S36;
    var _S37 : i32 = VectorInputs_i32_0(&(inputs_1));
    cloud_9.num_march_steps_0 = _S37;
    cloud_9.num_march_steps_to_light_0 = i32(1);
    cloud_9.powder_effect_0 = false;
    cloud_9.wind_offset_0 = vec3<f32>(0.0f);
    var texels_2 : RampTexels_0;
    var _S38 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    texels_2.ramp_0 = _S38;
    var _S39 : u32 = VectorInputs_u32_0(&(inputs_1));
    texels_2.broken_0 = _S39;
    var outputs_1 : VectorOutputs_0 = vector_outputs_0(_S29);
    var space_3 : CloudShadowSpace_0 = cloud_shadow_space_0(cloud_9, toLight_3);
    VectorOutputs_put_3(&(outputs_1), space_3.u_0);
    VectorOutputs_put_3(&(outputs_1), space_3.v_0);
    VectorOutputs_put_4(&(outputs_1), space_3.centre_0);
    VectorOutputs_put_4(&(outputs_1), space_3.half_extent_0);
    var _S40 : vec2<f32> = cloud_shadow_texel_position_0(space_3, position_4);
    VectorOutputs_put_4(&(outputs_1), _S40);
    VectorOutputs_put_1(&(outputs_1), cloud_shadow_bake_0(noise_3, cloud_9, toLight_3, vec2<u32>(texelX_0, texelY_0)));
    var ramp_1 : RampTexels_0 = texels_2;
    ramp_1.broken_0 = u32(0);
    VectorOutputs_put_1(&(outputs_1), cloud_shadow_bilinear_0(ramp_1, _S40));
    VectorOutputs_put_1(&(outputs_1), cloud_sun_transmittance_0(texels_2, cloud_9, toLight_3, position_4));
    return;
}

