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
     far_takes_0 : vec3<f32>,
     far_molecules_0 : vec3<f32>,
     far_haze_0 : vec3<f32>,
     far_glow_0 : vec3<f32>,
};

fn far_air_left_0( fog_0 : Fog_0,  distance_0 : f32) -> vec3<f32>
{
    return exp(- fog_0.far_takes_0 * vec3<f32>(distance_0));
}

fn far_air_light_0( fog_1 : Fog_0,  dir_0 : vec3<f32>) -> vec3<f32>
{
    var cosine_0 : f32 = dot(dir_0, fog_1.to_sun_0);
    var spread_0 : f32 = 1.6400001049041748f - 1.6000000238418579f * cosine_0;
    return (fog_1.far_molecules_0 + fog_1.far_haze_0 * vec3<f32>((0.71999990940093994f / (2.6400001049041748f * spread_0 * sqrt(spread_0))))) * vec3<f32>((0.059683103114366531f * (1.0f + cosine_0 * cosine_0))) + fog_1.far_glow_0;
}

fn hdr_safe_0( radiance_0 : vec3<f32>) -> vec3<f32>
{
    var _S1 : vec3<f32> = vec3<f32>(0.0f);
    return clamp(select(radiance_0, _S1, ((((bitcast<vec3<u32>>((radiance_0))) & (vec3<u32>(u32(2147483647))))) > vec3<u32>(u32(2139095040)))), _S1, vec3<f32>(65000.0f));
}

fn through_far_air_0( fog_2 : Fog_0,  color_0 : vec3<f32>,  position_0 : vec3<f32>) -> vec3<f32>
{
    if(((fog_2.far_takes_0.x) <= 0.0f))
    {
        return color_0;
    }
    var way_0 : vec3<f32> = position_0 - fog_2.eye_0;
    var distance_1 : f32 = length(way_0);
    var left_0 : vec3<f32> = far_air_left_0(fog_2, distance_1);
    return hdr_safe_0(color_0 * left_0 + far_air_light_0(fog_2, way_0 / vec3<f32>(distance_1)) * (vec3<f32>(1.0f) - left_0));
}

fn fog_air_0( height_0 : f32) -> f32
{
    return exp(- max(height_0, 0.0f));
}

fn fog_air_below_0( height_1 : f32) -> f32
{
    return min(height_1, 0.0f) - fog_air_0(height_1);
}

fn fog_optical_depth_0( fog_3 : Fog_0,  rise_0 : f32,  distance_2 : f32) -> f32
{
    var climb_0 : f32 = rise_0 * distance_2 * fog_3.inverse_height_0;
    var mean_0 : f32;
    if(((abs(climb_0)) < 0.0099999997764825821f))
    {
        mean_0 = fog_air_0(fog_3.eye_height_0 + 0.5f * climb_0);
    }
    else
    {
        mean_0 = (fog_air_below_0(fog_3.eye_height_0 + climb_0) - fog_air_below_0(fog_3.eye_height_0)) / climb_0;
    }
    return fog_3.density_0 * distance_2 * mean_0;
}

fn fog_place_0( fog_4 : Fog_0,  position_1 : vec3<f32>) -> vec3<f32>
{
    var way_1 : vec3<f32> = position_1 - fog_4.eye_0;
    var depth_0 : f32 = dot(way_1, fog_4.axis_0);
    var aside_0 : vec3<f32> = way_1 / vec3<f32>(depth_0) - fog_4.corner_0;
    return vec3<f32>(dot(aside_0, fog_4.across_0.xyz) * fog_4.across_0.w, dot(aside_0, fog_4.down_0.xyz) * fog_4.down_0.w, log(1.0f + (exp(3.0f) - 1.0f) * saturate(depth_0 / max(fog_4.reach_0, 9.99999997475242708e-07f))) / 3.0f * 0.9921875f);
}

fn SlopedVolume_sunlit_0( place_0 : vec3<f32>) -> f32
{
    return dot(place_0, vec3<f32>(0.25f, 0.25f, 0.5f));
}

fn phase_HG_0( cosTheta_0 : f32,  g_0 : f32) -> f32
{
    var _S2 : f32 = g_0 * g_0;
    var denom_0 : f32 = 1.0f + _S2 - 2.0f * g_0 * cosTheta_0;
    return 0.07957746833562851f * ((1.0f - _S2) / (denom_0 * sqrt(denom_0)));
}

fn fog_glow_0( fog_5 : Fog_0,  dir_1 : vec3<f32>) -> vec3<f32>
{
    return fog_5.sun_0 * vec3<f32>(phase_HG_0(dot(dir_1, fog_5.to_sun_0), fog_5.anisotropy_0));
}

fn fogged_0( fog_6 : Fog_0,  color_1 : vec3<f32>,  position_2 : vec3<f32>) -> vec3<f32>
{
    if(((fog_6.density_0) <= 0.0f))
    {
        return color_1;
    }
    var way_2 : vec3<f32> = position_2 - fog_6.eye_0;
    var distance_3 : f32 = length(way_2);
    var dir_2 : vec3<f32> = way_2 / vec3<f32>(distance_3);
    var _S3 : f32 = dir_2.y;
    var left_1 : f32 = exp(- fog_optical_depth_0(fog_6, _S3, distance_3));
    var sunlit_0 : f32;
    var left_within_0 : f32;
    if(((fog_6.reach_0) > 0.0f))
    {
        var _S4 : f32 = exp(- fog_optical_depth_0(fog_6, _S3, distance_3 * min(fog_6.reach_0 / dot(way_2, fog_6.axis_0), 1.0f)));
        sunlit_0 = SlopedVolume_sunlit_0(fog_place_0(fog_6, position_2));
        left_within_0 = _S4;
    }
    else
    {
        sunlit_0 = 1.0f;
        left_within_0 = 1.0f;
    }
    return hdr_safe_0(color_1 * vec3<f32>(left_1) + fog_6.sky_0 * vec3<f32>((1.0f - left_1)) + fog_glow_0(fog_6, dir_2) * vec3<f32>((sunlit_0 * (1.0f - left_within_0) + left_within_0 - left_1)));
}

fn seen_at_0( fog_7 : Fog_0,  color_2 : vec3<f32>,  position_3 : vec3<f32>) -> vec3<f32>
{
    return fogged_0(fog_7, through_far_air_0(fog_7, color_2, position_3), position_3);
}

struct KeptSlices_0
{
     kept_0 : vec3<f32>,
};

fn fog_slice_depth_0( fog_8 : Fog_0,  slice_0 : f32) -> f32
{
    return fog_8.reach_0 * (exp(3.0f * ((slice_0 + 0.5f) / 63.5f)) - 1.0f) / (exp(3.0f) - 1.0f);
}

fn fog_point_0( fog_9 : Fog_0,  uv_0 : vec2<f32>,  depth_1 : f32) -> vec3<f32>
{
    return fog_9.eye_0 + (fog_9.corner_0 + fog_9.across_0.xyz * vec3<f32>(uv_0.x) + fog_9.down_0.xyz * vec3<f32>(uv_0.y)) * vec3<f32>(depth_1);
}

fn SlopedSun_sunlit_0( position_4 : vec3<f32>,  depth_2 : f32) -> f32
{
    return saturate(0.5f + 0.10000000149011612f * position_4.x - 0.0099999997764825821f * depth_2);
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

fn fog_column_0( slices_0 : ptr<function, KeptSlices_0>,  fog_10 : Fog_0,  column_0 : vec2<i32>)
{
    var start_0 : f32 = 0.0f;
    var slice_2 : i32 = i32(0);
    var lit_0 : f32 = 0.0f;
    var total_0 : f32 = 0.0f;
    loop
    {
        if((slice_2 < i32(64)))
        {
        }
        else
        {
            break;
        }
        var end_0 : f32 = fog_slice_depth_0(fog_10, f32(slice_2));
        var _S5 : f32 = (end_0 - start_0) / 4.0f;
        var i_0 : i32 = i32(0);
        loop
        {
            if((i_0 < i32(4)))
            {
            }
            else
            {
                break;
            }
            var depth_3 : f32 = start_0 + (f32(i_0) + 0.5f) * _S5;
            var position_5 : vec3<f32> = fog_point_0(fog_10, (vec2<f32>(column_0) + fract(vec2<f32>(f32(slice_2 * i32(4) + i_0)) * vec2<f32>(0.75487768650054932f, 0.56984031200408936f) + vec2<f32>(0.5f))) / vec2<f32>(160.0f, 96.0f), depth_3);
            var way_3 : vec3<f32> = position_5 - fog_10.eye_0;
            var distance_4 : f32 = length(way_3);
            var _S6 : f32 = way_3.y;
            var weight_0 : f32 = _S5 * fog_air_0(fog_10.eye_height_0 + _S6 * fog_10.inverse_height_0) * exp(- fog_optical_depth_0(fog_10, _S6 / distance_4, distance_4));
            var lit_1 : f32 = lit_0 + weight_0 * mix(1.0f, SlopedSun_sunlit_0(position_5, depth_3), fog_10.shade_0);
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

fn VectorInputs_f32x3_0( this_3 : ptr<function, VectorInputs_0>) -> vec3<f32>
{
    var x_0 : f32 = VectorInputs_f32_0(&((*this_3)));
    var y_0 : f32 = VectorInputs_f32_0(&((*this_3)));
    var z_0 : f32 = VectorInputs_f32_0(&((*this_3)));
    return vec3<f32>(x_0, y_0, z_0);
}

fn VectorInputs_f32x4_0( this_4 : ptr<function, VectorInputs_0>) -> vec4<f32>
{
    var xyz_0 : vec3<f32> = VectorInputs_f32x3_0(&((*this_4)));
    var w_0 : f32 = VectorInputs_f32_0(&((*this_4)));
    return vec4<f32>(xyz_0, w_0);
}

fn VectorInputs_f32x2_0( this_5 : ptr<function, VectorInputs_0>) -> vec2<f32>
{
    var x_1 : f32 = VectorInputs_f32_0(&((*this_5)));
    var y_1 : f32 = VectorInputs_f32_0(&((*this_5)));
    return vec2<f32>(x_1, y_1);
}

fn VectorInputs_i32_0( this_6 : ptr<function, VectorInputs_0>) -> i32
{
    var _S9 : u32 = VectorInputs_u32_0(&((*this_6)));
    return (bitcast<i32>((_S9)));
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
     far_takes_1 : vec4<f32>,
     far_molecules_1 : vec4<f32>,
     far_haze_1 : vec4<f32>,
     far_glow_1 : vec4<f32>,
};

fn fog_unpack_0( params_0 : FogParams_0) -> Fog_0
{
    var fog_11 : Fog_0;
    fog_11.density_0 = params_0.air_0.x;
    fog_11.eye_height_0 = params_0.air_0.y;
    fog_11.inverse_height_0 = params_0.air_0.z;
    fog_11.reach_0 = params_0.air_0.w;
    fog_11.sky_0 = params_0.sky_1.xyz;
    fog_11.anisotropy_0 = params_0.sky_1.w;
    fog_11.eye_0 = params_0.eye_1.xyz;
    fog_11.shade_0 = params_0.eye_1.w;
    fog_11.axis_0 = params_0.axis_1.xyz;
    fog_11.corner_0 = params_0.corner_1.xyz;
    fog_11.across_0 = params_0.across_1;
    fog_11.down_0 = params_0.down_1;
    fog_11.to_sun_0 = params_0.to_sun_1.xyz;
    fog_11.sun_0 = params_0.sun_1.xyz;
    fog_11.far_takes_0 = params_0.far_takes_1.xyz;
    fog_11.far_molecules_0 = params_0.far_molecules_1.xyz;
    fog_11.far_haze_0 = params_0.far_haze_1.xyz;
    fog_11.far_glow_0 = params_0.far_glow_1.xyz;
    return fog_11;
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

fn VectorOutputs_put_0( this_7 : ptr<function, VectorOutputs_0>,  word_1 : u32)
{
    vectorOutputs_0[(*this_7).at_1] = word_1;
    (*this_7).at_1 = (*this_7).at_1 + u32(1);
    return;
}

fn VectorOutputs_put_1( this_8 : ptr<function, VectorOutputs_0>,  value_0 : f32)
{
    VectorOutputs_put_0(&((*this_8)), (bitcast<u32>((value_0))));
    return;
}

fn VectorOutputs_put_2( this_9 : ptr<function, VectorOutputs_0>,  value_1 : vec3<f32>)
{
    VectorOutputs_put_1(&((*this_9)), value_1.x);
    VectorOutputs_put_1(&((*this_9)), value_1.y);
    VectorOutputs_put_1(&((*this_9)), value_1.z);
    return;
}

fn VectorOutputs_put_3( this_10 : ptr<function, VectorOutputs_0>,  value_2 : vec4<f32>)
{
    VectorOutputs_put_2(&((*this_10)), value_2.xyz);
    VectorOutputs_put_1(&((*this_10)), value_2.w);
    return;
}

fn fog_distance_0( fog_12 : Fog_0,  rise_1 : f32,  depth_4 : f32) -> f32
{
    var rise_in_heights_0 : f32 = rise_1 * fog_12.inverse_height_0;
    var climb_1 : f32 = depth_4 / max(fog_12.density_0 * fog_air_0(fog_12.eye_height_0), 1.00000000317107685e-30f) * rise_in_heights_0;
    if(((abs(climb_1)) < 0.0099999997764825821f))
    {
        return depth_4 / max(fog_12.density_0 * fog_air_0(fog_12.eye_height_0 + 0.5f * climb_1), 1.00000000317107685e-30f);
    }
    var below_0 : f32 = fog_air_below_0(fog_12.eye_height_0) + depth_4 * rise_in_heights_0 / fog_12.density_0;
    var height_2 : f32;
    if((below_0 < -1.0f))
    {
        height_2 = below_0 + 1.0f;
    }
    else
    {
        height_2 = - log(max(- below_0, 1.00000000317107685e-30f));
    }
    return (height_2 - fog_12.eye_height_0) / rise_in_heights_0;
}

fn fog_drawn_distance_0( fog_13 : Fog_0,  rise_2 : f32,  distance_5 : f32,  u_0 : f32) -> f32
{
    return clamp(fog_distance_0(fog_13, rise_2, - log(max(1.0f - u_0 * (1.0f - exp(- fog_optical_depth_0(fog_13, rise_2, distance_5))), 1.00000001168609742e-07f))), 0.0f, distance_5);
}

fn fog_sky_distance_0( fog_14 : Fog_0) -> f32
{
    return 1.0e+06f / fog_14.inverse_height_0;
}

@compute
@workgroup_size(1, 1, 1)
fn fog_test_main(@builtin(global_invocation_id) tid_0 : vec3<u32>)
{
    var _S10 : u32 = tid_0.x;
    var inputs_1 : VectorInputs_0 = vector_inputs_0(_S10);
    var params_1 : FogParams_0;
    var _S11 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_1));
    params_1.air_0 = _S11;
    var _S12 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_1));
    params_1.sky_1 = _S12;
    var _S13 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_1));
    params_1.eye_1 = _S13;
    var _S14 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    params_1.axis_1 = vec4<f32>(_S14, 0.0f);
    var _S15 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    params_1.corner_1 = vec4<f32>(_S15, 0.0f);
    var _S16 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_1));
    params_1.across_1 = _S16;
    var _S17 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_1));
    params_1.down_1 = _S17;
    var _S18 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    params_1.to_sun_1 = vec4<f32>(_S18, 0.0f);
    var _S19 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    params_1.sun_1 = vec4<f32>(_S19, 0.0f);
    var height_3 : f32 = VectorInputs_f32_0(&(inputs_1));
    var rise_3 : f32 = VectorInputs_f32_0(&(inputs_1));
    var distance_6 : f32 = VectorInputs_f32_0(&(inputs_1));
    var u_1 : f32 = VectorInputs_f32_0(&(inputs_1));
    var slice_3 : f32 = VectorInputs_f32_0(&(inputs_1));
    var uv_1 : vec2<f32> = VectorInputs_f32x2_0(&(inputs_1));
    var depth_5 : f32 = VectorInputs_f32_0(&(inputs_1));
    var x_2 : i32 = VectorInputs_i32_0(&(inputs_1));
    var _S20 : i32 = VectorInputs_i32_0(&(inputs_1));
    var column_1 : vec2<i32> = vec2<i32>(x_2, _S20);
    var color_3 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var position_6 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var _S21 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    params_1.far_takes_1 = vec4<f32>(_S21, 0.0f);
    var _S22 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    params_1.far_molecules_1 = vec4<f32>(_S22, 0.0f);
    var _S23 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    params_1.far_haze_1 = vec4<f32>(_S23, 0.0f);
    var _S24 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    params_1.far_glow_1 = vec4<f32>(_S24, 0.0f);
    var fog_15 : Fog_0 = fog_unpack_0(params_1);
    var outputs_1 : VectorOutputs_0 = vector_outputs_0(_S10);
    VectorOutputs_put_3(&(outputs_1), vec4<f32>(fog_15.density_0, fog_15.eye_height_0, fog_15.inverse_height_0, fog_15.reach_0));
    VectorOutputs_put_3(&(outputs_1), vec4<f32>(fog_15.sky_0, fog_15.anisotropy_0));
    VectorOutputs_put_3(&(outputs_1), vec4<f32>(fog_15.eye_0, fog_15.shade_0));
    VectorOutputs_put_2(&(outputs_1), fog_15.axis_0);
    VectorOutputs_put_2(&(outputs_1), fog_15.corner_0);
    VectorOutputs_put_3(&(outputs_1), fog_15.across_0);
    VectorOutputs_put_3(&(outputs_1), fog_15.down_0);
    VectorOutputs_put_2(&(outputs_1), fog_15.to_sun_0);
    VectorOutputs_put_2(&(outputs_1), fog_15.sun_0);
    VectorOutputs_put_1(&(outputs_1), fog_air_0(height_3));
    VectorOutputs_put_1(&(outputs_1), fog_air_below_0(height_3));
    var optical_depth_0 : f32 = fog_optical_depth_0(fog_15, rise_3, distance_6);
    VectorOutputs_put_1(&(outputs_1), exp(- optical_depth_0));
    var foggy_0 : bool = ((fog_15.density_0) > 0.0f);
    var _S25 : f32;
    if(foggy_0)
    {
        _S25 = fog_distance_0(fog_15, rise_3, min(0.5f * optical_depth_0, 2.0f));
    }
    else
    {
        _S25 = 0.0f;
    }
    VectorOutputs_put_1(&(outputs_1), _S25);
    if(foggy_0)
    {
        _S25 = fog_drawn_distance_0(fog_15, rise_3, distance_6, u_1);
    }
    else
    {
        _S25 = 0.0f;
    }
    VectorOutputs_put_1(&(outputs_1), _S25);
    VectorOutputs_put_2(&(outputs_1), fog_glow_0(fog_15, fog_15.axis_0));
    VectorOutputs_put_1(&(outputs_1), fog_slice_depth_0(fog_15, slice_3));
    VectorOutputs_put_2(&(outputs_1), fog_point_0(fog_15, uv_1, depth_5));
    VectorOutputs_put_2(&(outputs_1), fog_place_0(fog_15, position_6));
    var slices_1 : KeptSlices_0;
    slices_1.kept_0 = vec3<f32>(0.0f);
    if(((fog_15.reach_0) > 0.0f))
    {
        fog_column_0(&(slices_1), fog_15, column_1);
    }
    VectorOutputs_put_2(&(outputs_1), slices_1.kept_0);
    VectorOutputs_put_2(&(outputs_1), fogged_0(fog_15, color_3, position_6));
    var _S26 : f32 = fog_sky_distance_0(fog_15);
    VectorOutputs_put_2(&(outputs_1), fogged_0(fog_15, color_3, fog_15.eye_0 + normalize(position_6 - fog_15.eye_0) * vec3<f32>(_S26)));
    VectorOutputs_put_1(&(outputs_1), _S26);
    VectorOutputs_put_2(&(outputs_1), fog_15.far_takes_0);
    VectorOutputs_put_2(&(outputs_1), fog_15.far_molecules_0);
    VectorOutputs_put_2(&(outputs_1), fog_15.far_haze_0);
    VectorOutputs_put_2(&(outputs_1), fog_15.far_glow_0);
    VectorOutputs_put_2(&(outputs_1), far_air_left_0(fog_15, distance_6));
    VectorOutputs_put_2(&(outputs_1), far_air_light_0(fog_15, fog_15.axis_0));
    VectorOutputs_put_2(&(outputs_1), through_far_air_0(fog_15, color_3, position_6));
    VectorOutputs_put_2(&(outputs_1), seen_at_0(fog_15, color_3, position_6));
    return;
}

