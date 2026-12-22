@binding(0) @group(0) var<storage, read> vectorInputs_0 : array<u32>;

@binding(1) @group(0) var<storage, read_write> vectorOutputs_0 : array<u32>;

struct Fog_0
{
     density_0 : f32,
     eye_height_0 : f32,
     inverse_height_0 : f32,
     reach_0 : f32,
     sky_0 : vec3<f32>,
     anisotropy_0 : f32,
     eye_0 : vec3<f32>,
     shade_0 : f32,
     axis_0 : vec3<f32>,
     corner_0 : vec3<f32>,
     across_0 : vec4<f32>,
     down_0 : vec4<f32>,
     to_sun_0 : vec3<f32>,
     sun_0 : vec3<f32>,
};

fn fog_air_0( height_0 : f32) -> f32
{
    return exp(- max(height_0, 0.0f));
}

fn fog_air_below_0( height_1 : f32) -> f32
{
    return min(height_1, 0.0f) - fog_air_0(height_1);
}

fn fog_optical_depth_0( fog_0 : Fog_0,  rise_0 : f32,  distance_0 : f32) -> f32
{
    var climb_0 : f32 = rise_0 * distance_0 * fog_0.inverse_height_0;
    var mean_0 : f32;
    if((abs(climb_0)) < 0.00999999977648258f)
    {
        mean_0 = fog_air_0(fog_0.eye_height_0 + 0.5f * climb_0);
    }
    else
    {
        mean_0 = (fog_air_below_0(fog_0.eye_height_0 + climb_0) - fog_air_below_0(fog_0.eye_height_0)) / climb_0;
    }
    return fog_0.density_0 * distance_0 * mean_0;
}

fn fog_place_0( fog_1 : Fog_0,  position_0 : vec3<f32>) -> vec3<f32>
{
    var way_0 : vec3<f32> = position_0 - fog_1.eye_0;
    var depth_0 : f32 = dot(way_0, fog_1.axis_0);
    var aside_0 : vec3<f32> = way_0 / vec3<f32>(depth_0) - fog_1.corner_0;
    return vec3<f32>(dot(aside_0, fog_1.across_0.xyz) * fog_1.across_0.w, dot(aside_0, fog_1.down_0.xyz) * fog_1.down_0.w, log(1.0f + (exp(3.0f) - 1.0f) * saturate(depth_0 / max(fog_1.reach_0, 9.99999997475242708e-07f))) / 3.0f * 0.9921875f);
}

fn SlopedVolume_sunlit_0( place_0 : vec3<f32>) -> f32
{
    return dot(place_0, vec3<f32>(0.25f, 0.25f, 0.5f));
}

fn phase_HG_0( cosTheta_0 : f32,  g_0 : f32) -> f32
{
    var _S1 : f32 = g_0 * g_0;
    var denom_0 : f32 = 1.0f + _S1 - 2.0f * g_0 * cosTheta_0;
    return 0.07957746833562851f * ((1.0f - _S1) / (denom_0 * sqrt(denom_0)));
}

fn fog_glow_0( fog_2 : Fog_0,  dir_0 : vec3<f32>) -> vec3<f32>
{
    return fog_2.sun_0 * vec3<f32>(phase_HG_0(dot(dir_0, fog_2.to_sun_0), fog_2.anisotropy_0));
}

fn hdr_safe_0( radiance_0 : vec3<f32>) -> vec3<f32>
{
    var _S2 : vec3<f32> = vec3<f32>(0.0f);
    return clamp(select(radiance_0, _S2, (((bitcast<vec3<u32>>((radiance_0))) & (vec3<u32>(u32(2147483647))))) > vec3<u32>(u32(2139095040))), _S2, vec3<f32>(65000.0f));
}

fn fogged_0( fog_3 : Fog_0,  color_0 : vec3<f32>,  position_1 : vec3<f32>) -> vec3<f32>
{
    if((fog_3.density_0) <= 0.0f)
    {
        return color_0;
    }
    var way_1 : vec3<f32> = position_1 - fog_3.eye_0;
    var distance_1 : f32 = length(way_1);
    var dir_1 : vec3<f32> = way_1 / vec3<f32>(distance_1);
    var _S3 : f32 = dir_1.y;
    var left_0 : f32 = exp(- fog_optical_depth_0(fog_3, _S3, distance_1));
    var sunlit_0 : f32;
    var left_within_0 : f32;
    if((fog_3.reach_0) > 0.0f)
    {
        var _S4 : f32 = exp(- fog_optical_depth_0(fog_3, _S3, distance_1 * min(fog_3.reach_0 / dot(way_1, fog_3.axis_0), 1.0f)));
        sunlit_0 = SlopedVolume_sunlit_0(fog_place_0(fog_3, position_1));
        left_within_0 = _S4;
    }
    else
    {
        sunlit_0 = 1.0f;
        left_within_0 = 1.0f;
    }
    return hdr_safe_0(color_0 * vec3<f32>(left_0) + fog_3.sky_0 * vec3<f32>((1.0f - left_0)) + fog_glow_0(fog_3, dir_1) * vec3<f32>((sunlit_0 * (1.0f - left_within_0) + left_within_0 - left_0)));
}

struct KeptSlices_0
{
     kept_0 : vec3<f32>,
};

fn fog_slice_depth_0( fog_4 : Fog_0,  slice_0 : f32) -> f32
{
    return fog_4.reach_0 * (exp(3.0f * ((slice_0 + 0.5f) / 63.5f)) - 1.0f) / (exp(3.0f) - 1.0f);
}

fn fog_point_0( fog_5 : Fog_0,  uv_0 : vec2<f32>,  depth_1 : f32) -> vec3<f32>
{
    return fog_5.eye_0 + (fog_5.corner_0 + fog_5.across_0.xyz * vec3<f32>(uv_0.x) + fog_5.down_0.xyz * vec3<f32>(uv_0.y)) * vec3<f32>(depth_1);
}

fn SlopedSun_sunlit_0( position_2 : vec3<f32>,  depth_2 : f32) -> f32
{
    return saturate(0.5f + 0.10000000149011612f * position_2.x - 0.00999999977648258f * depth_2);
}

fn KeptSlices_store_0( this_0 : ptr<function, KeptSlices_0>,  slice_1 : i32,  sunlit_1 : f32)
{
    if(slice_1 == i32(0))
    {
        (*this_0).kept_0[i32(0)] = sunlit_1;
    }
    else
    {
        if(slice_1 == i32(20))
        {
            (*this_0).kept_0[i32(1)] = sunlit_1;
        }
        else
        {
            if(slice_1 == i32(63))
            {
                (*this_0).kept_0[i32(2)] = sunlit_1;
            }
        }
    }
    return;
}

fn fog_column_0( slices_0 : ptr<function, KeptSlices_0>,  fog_6 : Fog_0,  column_0 : vec2<i32>)
{
    var start_0 : f32 = 0.0f;
    var slice_2 : i32 = i32(0);
    var lit_0 : f32 = 0.0f;
    var total_0 : f32 = 0.0f;
    for(;;)
    {
        if(slice_2 < i32(64))
        {
        }
        else
        {
            break;
        }
        var end_0 : f32 = fog_slice_depth_0(fog_6, f32(slice_2));
        var _S5 : f32 = (end_0 - start_0) / 4.0f;
        var i_0 : i32 = i32(0);
        for(;;)
        {
            if(i_0 < i32(4))
            {
            }
            else
            {
                break;
            }
            var depth_3 : f32 = start_0 + (f32(i_0) + 0.5f) * _S5;
            var position_3 : vec3<f32> = fog_point_0(fog_6, (vec2<f32>(column_0) + fract(vec2<f32>(f32(slice_2 * i32(4) + i_0)) * vec2<f32>(0.75487768650054932f, 0.56984031200408936f) + vec2<f32>(0.5f))) / vec2<f32>(160.0f, 96.0f), depth_3);
            var way_2 : vec3<f32> = position_3 - fog_6.eye_0;
            var distance_2 : f32 = length(way_2);
            var _S6 : f32 = way_2.y;
            var weight_0 : f32 = _S5 * fog_air_0(fog_6.eye_height_0 + _S6 * fog_6.inverse_height_0) * exp(- fog_optical_depth_0(fog_6, _S6 / distance_2, distance_2));
            var lit_1 : f32 = lit_0 + weight_0 * mix(1.0f, SlopedSun_sunlit_0(position_3, depth_3), fog_6.shade_0);
            var total_1 : f32 = total_0 + weight_0;
            i_0 = i_0 + i32(1);
            lit_0 = lit_1;
            total_0 = total_1;
        }
        KeptSlices_store_0(&((*slices_0)), slice_2, (lit_0 + 1.00000000317107685e-30f) / (total_0 + 1.00000000317107685e-30f));
        var _S7 : i32 = slice_2 + i32(1);
        start_0 = end_0;
        slice_2 = _S7;
    }
    return;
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

fn VectorInputs_u32_0( this_1 : ptr<function, VectorInputs_0>) -> u32
{
    var word_0 : u32 = vectorInputs_0[(*this_1).at_0];
    (*this_1).at_0 = (*this_1).at_0 + u32(1);
    return word_0;
}

fn VectorInputs_f32_0( this_2 : ptr<function, VectorInputs_0>) -> f32
{
    var _S8 : u32 = VectorInputs_u32_0(&((*this_2)));
    return (bitcast<f32>((_S8)));
}

fn VectorInputs_f32_1( this_3 : ptr<function, VectorInputs_0>) -> f32
{
    var _S9 : u32 = VectorInputs_u32_0(&((*this_3)));
    return (bitcast<f32>((_S9)));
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

fn VectorInputs_f32x2_0( this_7 : ptr<function, VectorInputs_0>) -> vec2<f32>
{
    var x_2 : f32 = VectorInputs_f32_1(&((*this_7)));
    var y_2 : f32 = VectorInputs_f32_1(&((*this_7)));
    return vec2<f32>(x_2, y_2);
}

fn VectorInputs_i32_0( this_8 : ptr<function, VectorInputs_0>) -> i32
{
    var _S10 : u32 = VectorInputs_u32_0(&((*this_8)));
    return (bitcast<i32>((_S10)));
}

struct FogParams_0
{
     air_0 : vec4<f32>,
     sky_1 : vec4<f32>,
     eye_1 : vec4<f32>,
     axis_1 : vec4<f32>,
     corner_1 : vec4<f32>,
     across_1 : vec4<f32>,
     down_1 : vec4<f32>,
     to_sun_1 : vec4<f32>,
     sun_1 : vec4<f32>,
};

fn fog_unpack_0( params_0 : FogParams_0) -> Fog_0
{
    var fog_7 : Fog_0;
    fog_7.density_0 = params_0.air_0.x;
    fog_7.eye_height_0 = params_0.air_0.y;
    fog_7.inverse_height_0 = params_0.air_0.z;
    fog_7.reach_0 = params_0.air_0.w;
    fog_7.sky_0 = params_0.sky_1.xyz;
    fog_7.anisotropy_0 = params_0.sky_1.w;
    fog_7.eye_0 = params_0.eye_1.xyz;
    fog_7.shade_0 = params_0.eye_1.w;
    fog_7.axis_0 = params_0.axis_1.xyz;
    fog_7.corner_0 = params_0.corner_1.xyz;
    fog_7.across_0 = params_0.across_1;
    fog_7.down_0 = params_0.down_1;
    fog_7.to_sun_0 = params_0.to_sun_1.xyz;
    fog_7.sun_0 = params_0.sun_1.xyz;
    return fog_7;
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

fn VectorOutputs_put_0( this_9 : ptr<function, VectorOutputs_0>,  word_1 : u32)
{
    vectorOutputs_0[(*this_9).at_1] = word_1;
    (*this_9).at_1 = (*this_9).at_1 + u32(1);
    return;
}

fn VectorOutputs_put_1( this_10 : ptr<function, VectorOutputs_0>,  value_0 : f32)
{
    VectorOutputs_put_0(&((*this_10)), (bitcast<u32>((value_0))));
    return;
}

fn VectorOutputs_put_2( this_11 : ptr<function, VectorOutputs_0>,  value_1 : f32)
{
    VectorOutputs_put_0(&((*this_11)), (bitcast<u32>((value_1))));
    return;
}

fn VectorOutputs_put_3( this_12 : ptr<function, VectorOutputs_0>,  value_2 : vec3<f32>)
{
    VectorOutputs_put_2(&((*this_12)), value_2.x);
    VectorOutputs_put_2(&((*this_12)), value_2.y);
    VectorOutputs_put_2(&((*this_12)), value_2.z);
    return;
}

fn VectorOutputs_put_4( this_13 : ptr<function, VectorOutputs_0>,  value_3 : vec3<f32>)
{
    VectorOutputs_put_2(&((*this_13)), value_3.x);
    VectorOutputs_put_2(&((*this_13)), value_3.y);
    VectorOutputs_put_2(&((*this_13)), value_3.z);
    return;
}

fn VectorOutputs_put_5( this_14 : ptr<function, VectorOutputs_0>,  value_4 : vec4<f32>)
{
    VectorOutputs_put_4(&((*this_14)), value_4.xyz);
    VectorOutputs_put_2(&((*this_14)), value_4.w);
    return;
}

fn fog_distance_0( fog_8 : Fog_0,  rise_1 : f32,  depth_4 : f32) -> f32
{
    var rise_in_heights_0 : f32 = rise_1 * fog_8.inverse_height_0;
    var climb_1 : f32 = depth_4 / max(fog_8.density_0 * fog_air_0(fog_8.eye_height_0), 1.00000000317107685e-30f) * rise_in_heights_0;
    if((abs(climb_1)) < 0.00999999977648258f)
    {
        return depth_4 / max(fog_8.density_0 * fog_air_0(fog_8.eye_height_0 + 0.5f * climb_1), 1.00000000317107685e-30f);
    }
    var below_0 : f32 = fog_air_below_0(fog_8.eye_height_0) + depth_4 * rise_in_heights_0 / fog_8.density_0;
    var height_2 : f32;
    if(below_0 < -1.0f)
    {
        height_2 = below_0 + 1.0f;
    }
    else
    {
        height_2 = - log(max(- below_0, 1.00000000317107685e-30f));
    }
    return (height_2 - fog_8.eye_height_0) / rise_in_heights_0;
}

fn fog_drawn_distance_0( fog_9 : Fog_0,  rise_2 : f32,  distance_3 : f32,  u_0 : f32) -> f32
{
    return clamp(fog_distance_0(fog_9, rise_2, - log(max(1.0f - u_0 * (1.0f - exp(- fog_optical_depth_0(fog_9, rise_2, distance_3))), 1.00000001168609742e-07f))), 0.0f, distance_3);
}

fn fog_sky_distance_0( fog_10 : Fog_0) -> f32
{
    return 1.0e+06f / fog_10.inverse_height_0;
}

@compute
@workgroup_size(1, 1, 1)
fn fog_test_main(@builtin(global_invocation_id) tid_0 : vec3<u32>)
{
    var _S11 : u32 = tid_0.x;
    var inputs_1 : VectorInputs_0 = vector_inputs_0(_S11);
    var params_1 : FogParams_0;
    var _S12 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_1));
    params_1.air_0 = _S12;
    var _S13 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_1));
    params_1.sky_1 = _S13;
    var _S14 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_1));
    params_1.eye_1 = _S14;
    var _S15 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    params_1.axis_1 = vec4<f32>(_S15, 0.0f);
    var _S16 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    params_1.corner_1 = vec4<f32>(_S16, 0.0f);
    var _S17 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_1));
    params_1.across_1 = _S17;
    var _S18 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_1));
    params_1.down_1 = _S18;
    var _S19 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    params_1.to_sun_1 = vec4<f32>(_S19, 0.0f);
    var _S20 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    params_1.sun_1 = vec4<f32>(_S20, 0.0f);
    var height_3 : f32 = VectorInputs_f32_0(&(inputs_1));
    var rise_3 : f32 = VectorInputs_f32_0(&(inputs_1));
    var distance_4 : f32 = VectorInputs_f32_0(&(inputs_1));
    var u_1 : f32 = VectorInputs_f32_0(&(inputs_1));
    var slice_3 : f32 = VectorInputs_f32_0(&(inputs_1));
    var uv_1 : vec2<f32> = VectorInputs_f32x2_0(&(inputs_1));
    var depth_5 : f32 = VectorInputs_f32_0(&(inputs_1));
    var x_3 : i32 = VectorInputs_i32_0(&(inputs_1));
    var _S21 : i32 = VectorInputs_i32_0(&(inputs_1));
    var column_1 : vec2<i32> = vec2<i32>(x_3, _S21);
    var color_1 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var position_4 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var fog_11 : Fog_0 = fog_unpack_0(params_1);
    var outputs_1 : VectorOutputs_0 = vector_outputs_0(_S11);
    VectorOutputs_put_5(&(outputs_1), vec4<f32>(fog_11.density_0, fog_11.eye_height_0, fog_11.inverse_height_0, fog_11.reach_0));
    VectorOutputs_put_5(&(outputs_1), vec4<f32>(fog_11.sky_0, fog_11.anisotropy_0));
    VectorOutputs_put_5(&(outputs_1), vec4<f32>(fog_11.eye_0, fog_11.shade_0));
    VectorOutputs_put_3(&(outputs_1), fog_11.axis_0);
    VectorOutputs_put_3(&(outputs_1), fog_11.corner_0);
    VectorOutputs_put_5(&(outputs_1), fog_11.across_0);
    VectorOutputs_put_5(&(outputs_1), fog_11.down_0);
    VectorOutputs_put_3(&(outputs_1), fog_11.to_sun_0);
    VectorOutputs_put_3(&(outputs_1), fog_11.sun_0);
    VectorOutputs_put_1(&(outputs_1), fog_air_0(height_3));
    VectorOutputs_put_1(&(outputs_1), fog_air_below_0(height_3));
    var optical_depth_0 : f32 = fog_optical_depth_0(fog_11, rise_3, distance_4);
    VectorOutputs_put_1(&(outputs_1), exp(- optical_depth_0));
    var foggy_0 : bool = (fog_11.density_0) > 0.0f;
    var _S22 : f32;
    if(foggy_0)
    {
        _S22 = fog_distance_0(fog_11, rise_3, min(0.5f * optical_depth_0, 2.0f));
    }
    else
    {
        _S22 = 0.0f;
    }
    VectorOutputs_put_1(&(outputs_1), _S22);
    if(foggy_0)
    {
        _S22 = fog_drawn_distance_0(fog_11, rise_3, distance_4, u_1);
    }
    else
    {
        _S22 = 0.0f;
    }
    VectorOutputs_put_1(&(outputs_1), _S22);
    VectorOutputs_put_3(&(outputs_1), fog_glow_0(fog_11, fog_11.axis_0));
    VectorOutputs_put_1(&(outputs_1), fog_slice_depth_0(fog_11, slice_3));
    VectorOutputs_put_3(&(outputs_1), fog_point_0(fog_11, uv_1, depth_5));
    VectorOutputs_put_3(&(outputs_1), fog_place_0(fog_11, position_4));
    var slices_1 : KeptSlices_0;
    slices_1.kept_0 = vec3<f32>(0.0f);
    if((fog_11.reach_0) > 0.0f)
    {
        fog_column_0(&(slices_1), fog_11, column_1);
    }
    VectorOutputs_put_3(&(outputs_1), slices_1.kept_0);
    VectorOutputs_put_3(&(outputs_1), fogged_0(fog_11, color_1, position_4));
    var _S23 : f32 = fog_sky_distance_0(fog_11);
    VectorOutputs_put_3(&(outputs_1), fogged_0(fog_11, color_1, fog_11.eye_0 + normalize(position_4 - fog_11.eye_0) * vec3<f32>(_S23)));
    VectorOutputs_put_1(&(outputs_1), _S23);
    return;
}

