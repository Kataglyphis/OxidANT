@binding(0) @group(0) var<storage, read> vectorInputs_0 : array<u32>;

@binding(1) @group(0) var<storage, read_write> vectorOutputs_0 : array<u32>;

struct SlopedSky_0
{
     slope_0 : vec3<f32>,
};

fn over_horizon_0( dir_0 : vec3<f32>) -> f32
{
    return atan2(dir_0.y, length(dir_0.xz)) + 0.01253883354365826f;
}

fn sky_view_place_0( dir_1 : vec3<f32>,  sun_0 : vec3<f32>) -> vec2<f32>
{
    var _S1 : vec2<f32> = dir_1.xz;
    var _S2 : vec2<f32> = sun_0.xz;
    var column_0 : f32 = min(0.5f * length(_S1 / vec2<f32>(max(length(_S1), 9.99999997475242708e-07f)) - _S2 / vec2<f32>(max(length(_S2), 9.99999997475242708e-07f))), 1.0f) * 63.0f;
    var over_0 : f32 = over_horizon_0(dir_1);
    if(over_0 < 0.0f)
    {
        return vec2<f32>(column_0, 47.0f - 47.0f * sqrt(min(- over_0 / 1.5582575798034668f, 1.0f)));
    }
    return vec2<f32>(column_0, 48.0f + 47.0f * sqrt(min(over_0 / 1.58333516120910645f, 1.0f)));
}

fn SlopedSky_texel_0( this_0 : SlopedSky_0,  at_0 : vec2<i32>) -> vec3<f32>
{
    var _S3 : bool;
    if((any((at_0 < vec2<i32>(i32(0))))))
    {
        _S3 = true;
    }
    else
    {
        _S3 = (any((at_0 >= vec2<i32>(i32(64), i32(96)))));
    }
    if(_S3)
    {
        return vec3<f32>(0.0f);
    }
    var _S4 : i32 = at_0.y;
    var over_1 : f32;
    if(_S4 < i32(48))
    {
        over_1 = 0.0f;
    }
    else
    {
        over_1 = 100.0f;
    }
    var _S5 : i32 = at_0.x;
    return vec3<f32>(this_0.slope_0.x * f32(_S5) + 1.0f, this_0.slope_0.y * f32(_S4) + over_1, this_0.slope_0.z * f32(_S5 * _S4) + over_1);
}

fn sky_view_radiance_0( texels_0 : SlopedSky_0,  dir_2 : vec3<f32>,  sun_1 : vec3<f32>) -> vec3<f32>
{
    var place_0 : vec2<f32> = sky_view_place_0(dir_2, sun_1);
    var last_row_0 : i32;
    if((place_0.y) < 48.0f)
    {
        last_row_0 = i32(46);
    }
    else
    {
        last_row_0 = i32(94);
    }
    var first_0 : vec2<i32> = min(vec2<i32>(place_0), vec2<i32>(i32(62), last_row_0));
    var blend_0 : vec2<f32> = place_0 - vec2<f32>(first_0);
    var _S6 : vec3<f32> = vec3<f32>(blend_0.x);
    return mix(mix(SlopedSky_texel_0(texels_0, first_0), SlopedSky_texel_0(texels_0, first_0 + vec2<i32>(i32(1), i32(0))), _S6), mix(SlopedSky_texel_0(texels_0, first_0 + vec2<i32>(i32(0), i32(1))), SlopedSky_texel_0(texels_0, first_0 + vec2<i32>(i32(1), i32(1))), _S6), vec3<f32>(blend_0.y));
}

fn sky_view_sun_0( dir_3 : vec3<f32>,  sun_2 : vec3<f32>,  light_0 : vec3<f32>,  tan_radius_0 : f32) -> vec3<f32>
{
    var along_0 : f32 = dot(dir_3, sun_2);
    var _S7 : bool;
    if(tan_radius_0 <= 0.0f)
    {
        _S7 = true;
    }
    else
    {
        _S7 = along_0 <= 0.0f;
    }
    if(_S7)
    {
        _S7 = true;
    }
    else
    {
        _S7 = (over_horizon_0(dir_3)) < 0.0f;
    }
    if(_S7)
    {
        return vec3<f32>(0.0f);
    }
    return light_0 * vec3<f32>((10.0f * (1.0f - smoothstep(0.89999997615814209f, 1.10000002384185791f, length(cross(dir_3, sun_2)) / (along_0 * tan_radius_0)))));
}

fn computed_sky_0( texels_1 : SlopedSky_0,  dir_4 : vec3<f32>,  sun_3 : vec3<f32>,  light_1 : vec3<f32>,  tan_radius_1 : f32) -> vec3<f32>
{
    return sky_view_radiance_0(texels_1, dir_4, sun_3) + sky_view_sun_0(dir_4, sun_3, light_1, tan_radius_1);
}

struct VectorInputs_0
{
     at_1 : u32,
};

fn vector_inputs_0( case_index_0 : u32) -> VectorInputs_0
{
    var inputs_0 : VectorInputs_0;
    inputs_0.at_1 = u32(2) + case_index_0 * vectorInputs_0[i32(0)];
    return inputs_0;
}

fn VectorInputs_u32_0( this_1 : ptr<function, VectorInputs_0>) -> u32
{
    var word_0 : u32 = vectorInputs_0[(*this_1).at_1];
    (*this_1).at_1 = (*this_1).at_1 + u32(1);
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

struct VectorOutputs_0
{
     at_2 : u32,
};

fn vector_outputs_0( case_index_1 : u32) -> VectorOutputs_0
{
    var outputs_0 : VectorOutputs_0;
    outputs_0.at_2 = case_index_1 * vectorInputs_0[i32(1)];
    return outputs_0;
}

fn VectorOutputs_put_0( this_5 : ptr<function, VectorOutputs_0>,  word_1 : u32)
{
    vectorOutputs_0[(*this_5).at_2] = word_1;
    (*this_5).at_2 = (*this_5).at_2 + u32(1);
    return;
}

fn VectorOutputs_put_1( this_6 : ptr<function, VectorOutputs_0>,  value_0 : f32)
{
    VectorOutputs_put_0(&((*this_6)), (bitcast<u32>((value_0))));
    return;
}

fn VectorOutputs_put_2( this_7 : ptr<function, VectorOutputs_0>,  value_1 : f32)
{
    VectorOutputs_put_0(&((*this_7)), (bitcast<u32>((value_1))));
    return;
}

fn VectorOutputs_put_3( this_8 : ptr<function, VectorOutputs_0>,  value_2 : vec2<f32>)
{
    VectorOutputs_put_2(&((*this_8)), value_2.x);
    VectorOutputs_put_2(&((*this_8)), value_2.y);
    return;
}

fn VectorOutputs_put_4( this_9 : ptr<function, VectorOutputs_0>,  value_3 : vec3<f32>)
{
    VectorOutputs_put_2(&((*this_9)), value_3.x);
    VectorOutputs_put_2(&((*this_9)), value_3.y);
    VectorOutputs_put_2(&((*this_9)), value_3.z);
    return;
}

@compute
@workgroup_size(1, 1, 1)
fn sky_view_test_main(@builtin(global_invocation_id) tid_0 : vec3<u32>)
{
    var _S10 : u32 = tid_0.x;
    var inputs_1 : VectorInputs_0 = vector_inputs_0(_S10);
    var dir_5 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var sun_4 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var texels_2 : SlopedSky_0;
    var _S11 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    texels_2.slope_0 = _S11;
    var light_2 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var tanRadius_0 : f32 = VectorInputs_f32_0(&(inputs_1));
    var outputs_1 : VectorOutputs_0 = vector_outputs_0(_S10);
    VectorOutputs_put_1(&(outputs_1), over_horizon_0(dir_5));
    VectorOutputs_put_3(&(outputs_1), sky_view_place_0(dir_5, sun_4));
    VectorOutputs_put_4(&(outputs_1), sky_view_radiance_0(texels_2, dir_5, sun_4));
    VectorOutputs_put_4(&(outputs_1), sky_view_sun_0(dir_5, sun_4, light_2, tanRadius_0));
    VectorOutputs_put_4(&(outputs_1), computed_sky_0(texels_2, dir_5, sun_4, light_2, tanRadius_0));
    return;
}

