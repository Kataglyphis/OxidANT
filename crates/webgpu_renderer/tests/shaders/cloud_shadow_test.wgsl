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
    if(((abs(toLight_0.y)) > 0.99900001287460327f))
    {
        reference_0 = vec3<f32>(1.0f, 0.0f, 0.0f);
    }
    else
    {
        reference_0 = vec3<f32>(0.0f, 1.0f, 0.0f);
    }
    var space_0 : CloudShadowSpace_0;
    var _S3 : vec3<f32> = normalize(cross(reference_0, toLight_0));
    space_0.u_0 = _S3;
    var _S4 : vec3<f32> = cross(toLight_0, _S3);
    space_0.v_0 = _S4;
    space_0.centre_0 = vec2<f32>(dot(_S3, cloud_0.offset_0), dot(_S4, cloud_0.offset_0));
    space_0.half_extent_0 = vec2<f32>(dot(abs(_S3), cloud_0.radius_0), dot(abs(_S4), cloud_0.radius_0));
    return space_0;
}

fn VectorOutputs_put_0( this_5 : ptr<function, VectorOutputs_0>,  word_1 : u32)
{
    vectorOutputs_0[(*this_5).at_1] = word_1;
    (*this_5).at_1 = (*this_5).at_1 + u32(1);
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

fn VectorOutputs_put_3( this_8 : ptr<function, VectorOutputs_0>,  value_2 : vec2<f32>)
{
    VectorOutputs_put_1(&((*this_8)), value_2.x);
    VectorOutputs_put_1(&((*this_8)), value_2.y);
    return;
}

fn cloud_shadow_texel_position_0( space_1 : CloudShadowSpace_0,  position_0 : vec3<f32>) -> vec2<f32>
{
    var _S5 : vec2<f32> = vec2<f32>(0.5f);
    return ((vec2<f32>(dot(space_1.u_0, position_0), dot(space_1.v_0, position_0)) - space_1.centre_0) / space_1.half_extent_0 * _S5 + _S5) * vec2<f32>(512.0f) - _S5;
}

fn box_intersect_0( ro_0 : vec3<f32>,  rd_0 : vec3<f32>,  cloud_1 : Clouds_0,  oT_0 : ptr<function, vec2<f32>>) -> bool
{
    (*oT_0) = vec2<f32>(0.0f, 0.0f);
    var m_0 : vec3<f32> = vec3<f32>(1.0f) / select(rd_0, vec3<f32>(1.00000000317107685e-30f), rd_0 == vec3<f32>(0.0f));
    var k_0 : vec3<f32> = abs(m_0) * cloud_1.radius_0;
    var _S6 : vec3<f32> = - (m_0 * (ro_0 - cloud_1.offset_0));
    var t1_0 : vec3<f32> = _S6 - k_0;
    var t2_0 : vec3<f32> = _S6 + k_0;
    var _S7 : f32 = max(max(t1_0.x, t1_0.y), t1_0.z);
    var _S8 : f32 = min(min(t2_0.x, t2_0.y), t2_0.z);
    var _S9 : bool;
    if((_S7 > _S8))
    {
        _S9 = true;
    }
    else
    {
        _S9 = (_S8 < 0.0f);
    }
    if(_S9)
    {
        return false;
    }
    (*oT_0) = vec2<f32>(_S7, _S8);
    return true;
}

fn cloud_thinnest_extent_0( cloud_2 : Clouds_0) -> f32
{
    return 2.0f * min(min(cloud_2.radius_0.x, cloud_2.radius_0.y), cloud_2.radius_0.z);
}

fn cloud_march_steps_0( cloud_3 : Clouds_0,  marchLength_0 : f32) -> i32
{
    var _S10 : f32 = f32(cloud_3.num_march_steps_0);
    return i32(clamp(ceil(_S10 * marchLength_0 / cloud_thinnest_extent_0(cloud_3)), _S10, min(f32(cloud_3.num_march_steps_0 * i32(4)), 128.0f)));
}

struct ConstantNoise_0
{
     value_3 : vec4<f32>,
};

fn ConstantNoise_sample_noise_0( this_9 : ConstantNoise_0,  uvw_0 : vec3<f32>) -> vec4<f32>
{
    return this_9.value_3;
}

fn sample_density_0( noise_0 : ConstantNoise_0,  position_1 : vec3<f32>,  cloud_4 : Clouds_0) -> f32
{
    var local_0 : vec3<f32> = position_1 - cloud_4.offset_0 - cloud_4.wind_offset_0;
    var _S11 : vec3<f32> = vec3<f32>(0.5f);
    var noiseCoarse_0 : vec4<f32> = ConstantNoise_sample_noise_0(noise_0, fract(local_0 / vec3<f32>(256.0f) + _S11));
    var _S12 : f32 = (1.0f - cloud_4.pillowness_0) * 0.125f;
    var noiseFine_0 : vec4<f32> = ConstantNoise_sample_noise_0(noise_0, fract(local_0 / vec3<f32>(64.0f) + _S11));
    return (cloud_4.pillowness_0 * 0.25f * max(0.0f, noiseCoarse_0.x - cloud_4.threshold_0) * cloud_4.scale_0 + _S12 * max(0.0f, noiseCoarse_0.y - cloud_4.threshold_0) * cloud_4.scale_0 + _S12 * max(0.0f, noiseCoarse_0.z - cloud_4.threshold_0) * cloud_4.scale_0) * (1.0f - cloud_4.cirrus_effect_0) + max(0.0f, noiseCoarse_0.w - cloud_4.threshold_0) * cloud_4.scale_0 * cloud_4.cirrus_effect_0 + (0.60000002384185791f * max(0.0f, noiseFine_0.x - cloud_4.threshold_0) * cloud_4.scale_0 + 0.15000000596046448f * max(0.0f, noiseFine_0.y - cloud_4.threshold_0) * cloud_4.scale_0 + 0.15000000596046448f * max(0.0f, noiseFine_0.z - cloud_4.threshold_0) * cloud_4.scale_0) * 0.30000001192092896f;
}

fn light_optical_depth_0( noise_1 : ConstantNoise_0,  samplePos_0 : vec3<f32>,  directionToLight_0 : vec3<f32>,  cloud_5 : Clouds_0) -> f32
{
    var oT_1 : vec2<f32>;
    var intersection_0 : bool = box_intersect_0(samplePos_0, directionToLight_0, cloud_5, &(oT_1));
    if(!intersection_0)
    {
        return 0.0f;
    }
    var _S13 : f32 = max(oT_1.x, 0.0f);
    var _S14 : f32 = (oT_1.y - _S13) / f32(cloud_5.num_march_steps_to_light_0);
    var i_0 : i32 = i32(0);
    var totalDensity_0 : f32 = 0.0f;
    loop
    {
        if((i_0 < (cloud_5.num_march_steps_to_light_0)))
        {
        }
        else
        {
            break;
        }
        var totalDensity_1 : f32 = totalDensity_0 + sample_density_0(noise_1, samplePos_0 + directionToLight_0 * vec3<f32>((_S13 + (f32(i_0) + 0.5f) * _S14)), cloud_5) * _S14;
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
    var oT_2 : vec2<f32>;
    var _S15 : bool = box_intersect_0(origin_0, toLight_1, settings_0, &(oT_2));
    if(!_S15)
    {
        return 0.0f;
    }
    var cloud_6 : Clouds_0 = settings_0;
    cloud_6.num_march_steps_to_light_0 = min(cloud_march_steps_0(settings_0, oT_2.y - max(oT_2.x, 0.0f)), i32(16));
    return light_optical_depth_0(noise_2, origin_0, toLight_1, cloud_6);
}

struct RampTexels_0
{
     ramp_0 : vec3<f32>,
     broken_0 : u32,
};

fn RampTexels_optical_depth_0( this_10 : RampTexels_0,  texel_1 : vec2<i32>) -> f32
{
    var _S16 : f32;
    if((this_10.broken_0) != u32(0))
    {
        _S16 = (bitcast<f32>((this_10.broken_0)));
    }
    else
    {
        _S16 = this_10.ramp_0.x + this_10.ramp_0.y * f32(texel_1.x) + this_10.ramp_0.z * f32(texel_1.y);
    }
    return _S16;
}

fn cloud_shadow_bilinear_0( texels_0 : RampTexels_0,  position_2 : vec2<f32>) -> f32
{
    var base_0 : vec2<f32> = floor(position_2);
    var f_0 : vec2<f32> = position_2 - base_0;
    var _S17 : vec2<i32> = vec2<i32>(base_0);
    var _S18 : vec2<i32> = vec2<i32>(i32(0));
    var _S19 : vec2<i32> = vec2<i32>(i32(511));
    var lo_0 : vec2<i32> = clamp(_S17, _S18, _S19);
    var hi_0 : vec2<i32> = clamp(_S17 + vec2<i32>(i32(1)), _S18, _S19);
    var _S20 : f32 = f_0.x;
    return mix(mix(RampTexels_optical_depth_0(texels_0, lo_0), RampTexels_optical_depth_0(texels_0, vec2<i32>(hi_0.x, lo_0.y)), _S20), mix(RampTexels_optical_depth_0(texels_0, vec2<i32>(lo_0.x, hi_0.y)), RampTexels_optical_depth_0(texels_0, hi_0), _S20), f_0.y);
}

fn is_finite_0( x_1 : f32) -> bool
{
    return (((bitcast<u32>((x_1))) & (u32(2139095040)))) != u32(2139095040);
}

fn cloud_sunward_depth_0( texels_1 : RampTexels_0,  cloud_7 : Clouds_0,  toLight_2 : vec3<f32>,  position_3 : vec3<f32>) -> f32
{
    var _S21 : f32 = cloud_shadow_bilinear_0(texels_1, cloud_shadow_texel_position_0(cloud_shadow_space_0(cloud_7, toLight_2), position_3));
    var _S22 : bool;
    if(is_finite_0(_S21))
    {
        _S22 = (_S21 > 0.0f);
    }
    else
    {
        _S22 = false;
    }
    var _S23 : f32;
    if(_S22)
    {
        _S23 = _S21;
    }
    else
    {
        _S23 = 0.0f;
    }
    return _S23;
}

fn cloud_sun_transmittance_0( texels_2 : RampTexels_0,  cloud_8 : Clouds_0,  toLight_3 : vec3<f32>,  position_4 : vec3<f32>) -> f32
{
    var oT_3 : vec2<f32>;
    var _S24 : bool = box_intersect_0(position_4, toLight_3, cloud_8, &(oT_3));
    if(!_S24)
    {
        return 1.0f;
    }
    var chord_0 : f32 = oT_3.y - oT_3.x;
    var ahead_0 : f32;
    if((chord_0 > 0.0f))
    {
        ahead_0 = saturate((oT_3.y - max(oT_3.x, 0.0f)) / chord_0);
    }
    else
    {
        ahead_0 = 0.0f;
    }
    return exp(- cloud_sunward_depth_0(texels_2, cloud_8, toLight_3, position_4) * ahead_0);
}

fn cloud_sky_transmittance_0( texels_3 : RampTexels_0,  cloud_9 : Clouds_0,  toLight_4 : vec3<f32>,  position_5 : vec3<f32>,  dir_0 : vec3<f32>) -> f32
{
    var oT_4 : vec2<f32>;
    var _S25 : bool = box_intersect_0(position_5, dir_0, cloud_9, &(oT_4));
    if(!_S25)
    {
        return 1.0f;
    }
    var _S26 : f32 = max(oT_4.x, 0.0f);
    var ahead_1 : f32 = oT_4.y - _S26;
    var middle_0 : vec3<f32> = position_5 + dir_0 * vec3<f32>((_S26 + 0.5f * ahead_1));
    var sunward_0 : vec2<f32>;
    var _S27 : bool = box_intersect_0(middle_0, toLight_4, cloud_9, &(sunward_0));
    if(!_S27)
    {
        return 1.0f;
    }
    return 1.0f / (1.0f + 0.375f * (cloud_sunward_depth_0(texels_3, cloud_9, toLight_4, middle_0) * ahead_1 / max(sunward_0.y - sunward_0.x, 9.99999997475242708e-07f)));
}

fn cloud_corner_share_0( corner_0 : vec2<f32>,  height_0 : f32) -> f32
{
    var reach_0 : vec2<f32> = sqrt(corner_0 * corner_0 + vec2<f32>((height_0 * height_0)));
    var slope_0 : vec2<f32> = corner_0 / reach_0;
    return (slope_0.x * atan(corner_0.y / reach_0.x) + slope_0.y * atan(corner_0.x / reach_0.y)) / 6.2831854820251465f;
}

fn cloud_ambient_transmittance_0( texels_4 : RampTexels_0,  cloud_10 : Clouds_0,  toLight_5 : vec3<f32>,  position_6 : vec3<f32>,  n_0 : vec3<f32>) -> f32
{
    var centre_1 : vec3<f32> = cloud_10.offset_0 - position_6;
    var _S28 : bool = (all((((abs(centre_1)) < (cloud_10.radius_0)))));
    var _S29 : f32 = 0.0099999997764825821f * min(min(cloud_10.radius_0.x, cloud_10.radius_0.y), cloud_10.radius_0.z);
    var face_0 : i32 = i32(0);
    var lost_0 : f32 = 0.0f;
    loop
    {
        if((face_0 < i32(6)))
        {
        }
        else
        {
            break;
        }
        var axis_0 : i32 = face_0 / i32(2);
        var across_0 : i32 = (axis_0 + i32(1)) % i32(3);
        var along_0 : i32 = (axis_0 + i32(2)) % i32(3);
        var side_0 : f32;
        if((face_0 % i32(2)) == i32(0))
        {
            side_0 = 1.0f;
        }
        else
        {
            side_0 = -1.0f;
        }
        var _S30 : f32 = side_0 * centre_1[axis_0];
        var _S31 : f32;
        if(_S28)
        {
            _S31 = cloud_10.radius_0[axis_0];
        }
        else
        {
            _S31 = - cloud_10.radius_0[axis_0];
        }
        var distance_0 : f32 = _S30 + _S31;
        if((distance_0 <= 0.0f))
        {
            face_0 = face_0 + i32(1);
            continue;
        }
        var _S32 : f32 = max(distance_0, _S29);
        var middle_1 : vec2<f32> = vec2<f32>(centre_1[across_0], centre_1[along_0]);
        var half_0 : vec2<f32> = vec2<f32>(cloud_10.radius_0[across_0], cloud_10.radius_0[along_0]);
        var lo_1 : vec2<f32> = middle_1 - half_0;
        var hi_1 : vec2<f32> = middle_1 + half_0;
        var share_0 : f32 = cloud_corner_share_0(hi_1, _S32) - cloud_corner_share_0(vec2<f32>(lo_1.x, hi_1.y), _S32) - cloud_corner_share_0(vec2<f32>(hi_1.x, lo_1.y), _S32) + cloud_corner_share_0(lo_1, _S32);
        var _S33 : vec2<f32> = vec2<f32>(_S32);
        var _S34 : vec2<f32> = atan(lo_1 / _S33);
        var _S35 : vec2<f32> = atan(hi_1 / _S33);
        var i_1 : i32 = i32(0);
        var seen_0 : f32 = 0.0f;
        var faceLost_0 : f32 = 0.0f;
        loop
        {
            if((i_1 < i32(9)))
            {
            }
            else
            {
                break;
            }
            var slope_1 : vec2<f32> = tan(mix(_S34, _S35, (vec2<f32>(f32(i_1 % i32(3)), f32(i_1 / i32(3))) + vec2<f32>(0.5f)) / vec2<f32>(3.0f)));
            var towards_0 : vec3<f32>;
            if(axis_0 == i32(0))
            {
                towards_0 = vec3<f32>(side_0, slope_1.x, slope_1.y);
            }
            else
            {
                if(axis_0 == i32(1))
                {
                    towards_0 = vec3<f32>(slope_1.y, side_0, slope_1.x);
                }
                else
                {
                    towards_0 = vec3<f32>(slope_1.x, slope_1.y, side_0);
                }
            }
            var stretch_0 : vec2<f32> = vec2<f32>(1.0f) + slope_1 * slope_1;
            var reach_1 : f32 = dot(towards_0, towards_0);
            var weight_0 : f32 = stretch_0.x * stretch_0.y / (reach_1 * reach_1);
            var seen_1 : f32 = seen_0 + weight_0;
            var _S36 : f32 = max(dot(n_0, towards_0), 0.0f);
            if((_S36 > 0.0f))
            {
                faceLost_0 = faceLost_0 + weight_0 * _S36 * (1.0f - cloud_sky_transmittance_0(texels_4, cloud_10, toLight_5, position_6, normalize(towards_0)));
            }
            i_1 = i_1 + i32(1);
            seen_0 = seen_1;
        }
        lost_0 = lost_0 + share_0 * faceLost_0 / seen_0;
        face_0 = face_0 + i32(1);
    }
    return 1.0f - saturate(lost_0);
}

@compute
@workgroup_size(1, 1, 1)
fn cloud_shadow_test_main(@builtin(global_invocation_id) tid_0 : vec3<u32>)
{
    var _S37 : u32 = tid_0.x;
    var inputs_1 : VectorInputs_0 = vector_inputs_0(_S37);
    var cloud_11 : Clouds_0;
    var _S38 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    cloud_11.radius_0 = _S38;
    var _S39 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    cloud_11.offset_0 = _S39;
    var toLight_6 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var position_7 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var texelX_0 : u32 = VectorInputs_u32_0(&(inputs_1));
    var texelY_0 : u32 = VectorInputs_u32_0(&(inputs_1));
    var noise_3 : ConstantNoise_0;
    var _S40 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_1));
    noise_3.value_3 = _S40;
    var _S41 : f32 = VectorInputs_f32_0(&(inputs_1));
    cloud_11.scale_0 = _S41;
    var _S42 : f32 = VectorInputs_f32_0(&(inputs_1));
    cloud_11.threshold_0 = _S42;
    var _S43 : f32 = VectorInputs_f32_0(&(inputs_1));
    cloud_11.pillowness_0 = _S43;
    var _S44 : f32 = VectorInputs_f32_0(&(inputs_1));
    cloud_11.cirrus_effect_0 = _S44;
    var _S45 : i32 = VectorInputs_i32_0(&(inputs_1));
    cloud_11.num_march_steps_0 = _S45;
    cloud_11.num_march_steps_to_light_0 = i32(1);
    cloud_11.powder_effect_0 = false;
    cloud_11.wind_offset_0 = vec3<f32>(0.0f);
    var texels_5 : RampTexels_0;
    var _S46 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    texels_5.ramp_0 = _S46;
    var _S47 : u32 = VectorInputs_u32_0(&(inputs_1));
    texels_5.broken_0 = _S47;
    var dir_1 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var outputs_1 : VectorOutputs_0 = vector_outputs_0(_S37);
    var space_3 : CloudShadowSpace_0 = cloud_shadow_space_0(cloud_11, toLight_6);
    VectorOutputs_put_2(&(outputs_1), space_3.u_0);
    VectorOutputs_put_2(&(outputs_1), space_3.v_0);
    VectorOutputs_put_3(&(outputs_1), space_3.centre_0);
    VectorOutputs_put_3(&(outputs_1), space_3.half_extent_0);
    var _S48 : vec2<f32> = cloud_shadow_texel_position_0(space_3, position_7);
    VectorOutputs_put_3(&(outputs_1), _S48);
    VectorOutputs_put_1(&(outputs_1), cloud_shadow_bake_0(noise_3, cloud_11, toLight_6, vec2<u32>(texelX_0, texelY_0)));
    var ramp_1 : RampTexels_0 = texels_5;
    ramp_1.broken_0 = u32(0);
    VectorOutputs_put_1(&(outputs_1), cloud_shadow_bilinear_0(ramp_1, _S48));
    VectorOutputs_put_1(&(outputs_1), cloud_sunward_depth_0(texels_5, cloud_11, toLight_6, position_7));
    VectorOutputs_put_1(&(outputs_1), cloud_sun_transmittance_0(texels_5, cloud_11, toLight_6, position_7));
    VectorOutputs_put_1(&(outputs_1), cloud_sky_transmittance_0(texels_5, cloud_11, toLight_6, position_7, dir_1));
    VectorOutputs_put_1(&(outputs_1), cloud_corner_share_0(position_7.xz - _S39.xz, 1.0f + abs(position_7.y)));
    VectorOutputs_put_1(&(outputs_1), cloud_ambient_transmittance_0(texels_5, cloud_11, toLight_6, position_7, dir_1));
    return;
}

