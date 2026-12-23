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

fn pbr_neutral_tonemap_0( radiance_0 : vec3<f32>) -> vec3<f32>
{
    var _S2 : vec3<f32> = max(radiance_0, vec3<f32>(0.0f));
    var _S3 : f32 = min(_S2.x, min(_S2.y, _S2.z));
    var offset_0 : f32;
    if((_S3 < 0.079999998211860657f))
    {
        offset_0 = _S3 - 6.25f * _S3 * _S3;
    }
    else
    {
        offset_0 = 0.039999999105930328f;
    }
    var color_0 : vec3<f32> = _S2 - vec3<f32>(offset_0);
    var _S4 : f32 = max(color_0.x, max(color_0.y, color_0.z));
    if((_S4 < 0.75999999046325684f))
    {
        return color_0;
    }
    var new_peak_0 : f32 = 1.0f - 0.057600002735853195f / (_S4 + 0.24000000953674316f - 0.75999999046325684f);
    return mix(color_0 * vec3<f32>((new_peak_0 / _S4)), vec3<f32>(new_peak_0), vec3<f32>((1.0f - 1.0f / (0.15000000596046448f * (_S4 - new_peak_0) + 1.0f))));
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

fn VectorOutputs_put_2( this_5 : ptr<function, VectorOutputs_0>,  value_1 : vec3<f32>)
{
    VectorOutputs_put_1(&((*this_5)), value_1.x);
    VectorOutputs_put_1(&((*this_5)), value_1.y);
    VectorOutputs_put_1(&((*this_5)), value_1.z);
    return;
}

fn agx_tonemap_0( radiance_1 : vec3<f32>) -> vec3<f32>
{
    var _S5 : f32 = radiance_1.x;
    var _S6 : f32 = radiance_1.y;
    var _S7 : f32 = 0.078433603048324585f * _S6;
    var _S8 : f32 = radiance_1.z;
    var x_1 : vec3<f32> = (clamp(log2(max(vec3<f32>(0.84247905015945435f * _S5 + _S7 + 0.079223744571208954f * _S8, 0.042328242212533951f * _S5 + 0.87846863269805908f * _S6 + 0.079166129231452942f * _S8, 0.042375653982162476f * _S5 + _S7 + 0.87914299964904785f * _S8), vec3<f32>(1.00000001335143196e-10f))), vec3<f32>(-12.473930358886719f), vec3<f32>(4.026069164276123f)) - vec3<f32>(-12.473930358886719f)) / vec3<f32>(16.5f);
    var curve_0 : vec3<f32> = x_1 * (x_1 * (x_1 * (x_1 * (x_1 * (vec3<f32>(15.5f) * x_1 - vec3<f32>(40.139999389648438f)) + vec3<f32>(31.959999084472656f)) - vec3<f32>(6.8680000305175781f)) + vec3<f32>(0.42980000376701355f)) + vec3<f32>(0.11909999698400497f)) - vec3<f32>(0.0023199999704957008f);
    var _S9 : f32 = curve_0.x;
    var _S10 : f32 = curve_0.y;
    var _S11 : f32 = curve_0.z;
    var _S12 : vec3<f32> = vec3<f32>(0.0f);
    return clamp(pow(max(vec3<f32>(1.1968790292739868f * _S9 - 0.098020881414413452f * _S10 - 0.099029742181301117f * _S11, -0.052896853536367416f * _S9 + 1.1519031524658203f * _S10 - 0.098961174488067627f * _S11, -0.052971635013818741f * _S9 - 0.098043449223041534f * _S10 + 1.151073694229126f * _S11), _S12), vec3<f32>(2.2000000476837158f)), _S12, vec3<f32>(1.0f));
}

fn aces_tonemap_0( x_2 : vec3<f32>) -> vec3<f32>
{
    return clamp(x_2 * (vec3<f32>(2.5099999904632568f) * x_2 + vec3<f32>(0.029999999329447746f)) / (x_2 * (vec3<f32>(2.4300000667572021f) * x_2 + vec3<f32>(0.5899999737739563f)) + vec3<f32>(0.14000000059604645f)), vec3<f32>(0.0f), vec3<f32>(1.0f));
}

fn apply_tonemapper_0( tonemapper_0 : u32,  radiance_2 : vec3<f32>) -> vec3<f32>
{
    if(tonemapper_0 == u32(1))
    {
        return pbr_neutral_tonemap_0(radiance_2);
    }
    if(tonemapper_0 == u32(2))
    {
        return agx_tonemap_0(radiance_2);
    }
    return aces_tonemap_0(radiance_2);
}

fn aces_tonemap_inverse_0( display_0 : vec3<f32>) -> vec3<f32>
{
    var y_1 : vec3<f32> = clamp(display_0, vec3<f32>(0.0f), vec3<f32>(1.0f));
    var qa_0 : vec3<f32> = vec3<f32>(2.5099999904632568f) - vec3<f32>(2.4300000667572021f) * y_1;
    var qb_0 : vec3<f32> = vec3<f32>(0.029999999329447746f) - vec3<f32>(0.5899999737739563f) * y_1;
    return (- qb_0 + sqrt(qb_0 * qb_0 + vec3<f32>(4.0f) * qa_0 * vec3<f32>(0.14000000059604645f) * y_1)) / (vec3<f32>(2.0f) * qa_0);
}

fn bayer_rank_0( pixel_0 : vec2<u32>) -> u32
{
    var y_2 : u32 = ((pixel_0.y) & (u32(7)));
    var v_0 : u32 = ((((pixel_0.x) & (u32(7)))) ^ (y_2));
    return (((((((((((((v_0 & (u32(1)))) << (u32(5)))) | (((((y_2 & (u32(1)))) << (u32(4))))))) | (((((v_0 & (u32(2)))) << (u32(2))))))) | (((((y_2 & (u32(2)))) << (u32(1))))))) | (((((v_0 & (u32(4)))) >> (u32(1))))))) | (((((y_2 & (u32(4)))) >> (u32(2))))));
}

fn dither_offset_0( pixel_1 : vec2<u32>) -> f32
{
    return (f32(bayer_rank_0(pixel_1)) + 0.5f) / 64.0f - 0.5f;
}

fn linear_to_srgb_0( c_0 : vec3<f32>) -> vec3<f32>
{
    return select(vec3<f32>(1.0549999475479126f) * pow(max(c_0, vec3<f32>(0.0f)), vec3<f32>(0.4166666567325592f)) - vec3<f32>(0.054999999701976776f), c_0 * vec3<f32>(12.920000076293945f), (c_0 < vec3<f32>(0.0031308000907301903f)));
}

fn encode_display_0( display_1 : vec3<f32>,  pixel_2 : vec2<u32>,  dither_0 : bool) -> vec3<f32>
{
    var encoded_0 : vec3<f32> = linear_to_srgb_0(display_1);
    var encoded_1 : vec3<f32>;
    if(dither_0)
    {
        var _S13 : vec3<f32> = vec3<f32>(255.0f);
        encoded_1 = floor((encoded_0 + vec3<f32>((dither_offset_0(pixel_2) / 255.0f))) * _S13 + vec3<f32>(0.5f)) / _S13;
    }
    else
    {
        encoded_1 = encoded_0;
    }
    return encoded_1;
}

fn srgb_to_linear_0( encoded_2 : vec3<f32>) -> vec3<f32>
{
    return select(pow((max(encoded_2, vec3<f32>(0.0f)) + vec3<f32>(0.054999999701976776f)) / vec3<f32>(1.0549999475479126f), vec3<f32>(2.4000000953674316f)), encoded_2 / vec3<f32>(12.920000076293945f), (encoded_2 < vec3<f32>(0.040449999272823334f)));
}

@compute
@workgroup_size(1, 1, 1)
fn tonemappers_test_main(@builtin(global_invocation_id) tid_0 : vec3<u32>)
{
    var _S14 : u32 = tid_0.x;
    var inputs_1 : VectorInputs_0 = vector_inputs_0(_S14);
    var radiance_3 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var tonemapper_1 : u32 = VectorInputs_u32_0(&(inputs_1));
    var photo_0 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var display_2 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var _S15 : u32 = VectorInputs_u32_0(&(inputs_1));
    var _S16 : u32 = VectorInputs_u32_0(&(inputs_1));
    var pixel_3 : vec2<u32> = vec2<u32>(_S15, _S16);
    var dither_1 : u32 = VectorInputs_u32_0(&(inputs_1));
    var outputs_1 : VectorOutputs_0 = vector_outputs_0(_S14);
    VectorOutputs_put_2(&(outputs_1), pbr_neutral_tonemap_0(radiance_3));
    VectorOutputs_put_2(&(outputs_1), agx_tonemap_0(radiance_3));
    VectorOutputs_put_2(&(outputs_1), apply_tonemapper_0(tonemapper_1, radiance_3));
    VectorOutputs_put_2(&(outputs_1), apply_tonemapper_0(tonemapper_1, aces_tonemap_inverse_0(photo_0)));
    VectorOutputs_put_1(&(outputs_1), dither_offset_0(pixel_3));
    var k_0 : u32 = u32(0);
    var tile_sum_0 : f32 = 0.0f;
    loop
    {
        if((k_0 < u32(64)))
        {
        }
        else
        {
            break;
        }
        var tile_sum_1 : f32 = tile_sum_0 + dither_offset_0(((pixel_3 & (vec2<u32>(u32(4294967288))))) + vec2<u32>((k_0 & (u32(7))), (k_0 >> (u32(3)))));
        k_0 = k_0 + u32(1);
        tile_sum_0 = tile_sum_1;
    }
    VectorOutputs_put_1(&(outputs_1), tile_sum_0);
    VectorOutputs_put_2(&(outputs_1), encode_display_0(display_2, pixel_3, dither_1 != u32(0)));
    VectorOutputs_put_2(&(outputs_1), srgb_to_linear_0(display_2));
    VectorOutputs_put_2(&(outputs_1), srgb_to_linear_0(linear_to_srgb_0(display_2)));
    return;
}

