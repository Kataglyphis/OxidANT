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

fn VectorInputs_f32x3_0( this_3 : ptr<function, VectorInputs_0>) -> vec3<f32>
{
    var x_0 : f32 = VectorInputs_f32_0(&((*this_3)));
    var y_0 : f32 = VectorInputs_f32_0(&((*this_3)));
    var z_0 : f32 = VectorInputs_f32_0(&((*this_3)));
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
    var color_0 : vec3<f32> = max(radiance_0, vec3<f32>(0.0f));
    var _S2 : f32 = min(color_0.x, min(color_0.y, color_0.z));
    var offset_0 : f32;
    if(_S2 < 0.07999999821186066f)
    {
        offset_0 = _S2 - 6.25f * _S2 * _S2;
    }
    else
    {
        offset_0 = 0.03999999910593033f;
    }
    var color_1 : vec3<f32> = color_0 - vec3<f32>(offset_0);
    var _S3 : f32 = max(color_1.x, max(color_1.y, color_1.z));
    if(_S3 < 0.75999999046325684f)
    {
        return color_1;
    }
    var new_peak_0 : f32 = 1.0f - 0.0576000027358532f / (_S3 + 0.24000000953674316f - 0.75999999046325684f);
    return mix(color_1 * vec3<f32>((new_peak_0 / _S3)), vec3<f32>(new_peak_0), vec3<f32>((1.0f - 1.0f / (0.15000000596046448f * (_S3 - new_peak_0) + 1.0f))));
}

fn VectorOutputs_put_0( this_4 : ptr<function, VectorOutputs_0>,  word_2 : u32)
{
    vectorOutputs_0[(*this_4).at_1] = word_2;
    (*this_4).at_1 = (*this_4).at_1 + u32(1);
    return;
}

fn VectorOutputs_put_1( this_5 : ptr<function, VectorOutputs_0>,  value_0 : f32)
{
    VectorOutputs_put_0(&((*this_5)), (bitcast<u32>((value_0))));
    return;
}

fn VectorOutputs_put_2( this_6 : ptr<function, VectorOutputs_0>,  value_1 : f32)
{
    VectorOutputs_put_0(&((*this_6)), (bitcast<u32>((value_1))));
    return;
}

fn VectorOutputs_put_3( this_7 : ptr<function, VectorOutputs_0>,  value_2 : vec3<f32>)
{
    VectorOutputs_put_2(&((*this_7)), value_2.x);
    VectorOutputs_put_2(&((*this_7)), value_2.y);
    VectorOutputs_put_2(&((*this_7)), value_2.z);
    return;
}

fn agx_tonemap_0( radiance_1 : vec3<f32>) -> vec3<f32>
{
    var _S4 : f32 = radiance_1.x;
    var _S5 : f32 = radiance_1.y;
    var _S6 : f32 = 0.07843360304832458f * _S5;
    var _S7 : f32 = radiance_1.z;
    var x_1 : vec3<f32> = (clamp(log2(max(vec3<f32>(0.84247905015945435f * _S4 + _S6 + 0.07922374457120895f * _S7, 0.04232824221253395f * _S4 + 0.87846863269805908f * _S5 + 0.07916612923145294f * _S7, 0.04237565398216248f * _S4 + _S6 + 0.87914299964904785f * _S7), vec3<f32>(1.00000001335143196e-10f))), vec3<f32>(-12.47393035888671875f), vec3<f32>(4.02606916427612305f)) - vec3<f32>(-12.47393035888671875f)) / vec3<f32>(16.5f);
    var curve_0 : vec3<f32> = x_1 * (x_1 * (x_1 * (x_1 * (x_1 * (vec3<f32>(15.5f) * x_1 - vec3<f32>(40.1399993896484375f)) + vec3<f32>(31.95999908447265625f)) - vec3<f32>(6.86800003051757812f)) + vec3<f32>(0.42980000376701355f)) + vec3<f32>(0.11909999698400497f)) - vec3<f32>(0.0023199999704957f);
    var _S8 : f32 = curve_0.x;
    var _S9 : f32 = curve_0.y;
    var _S10 : f32 = curve_0.z;
    var _S11 : vec3<f32> = vec3<f32>(0.0f);
    return clamp(pow(max(vec3<f32>(1.19687902927398682f * _S8 - 0.09802088141441345f * _S9 - 0.09902974218130112f * _S10, -0.05289685353636742f * _S8 + 1.15190315246582031f * _S9 - 0.09896117448806763f * _S10, -0.05297163501381874f * _S8 - 0.09804344922304153f * _S9 + 1.15107369422912598f * _S10), _S11), vec3<f32>(2.20000004768371582f)), _S11, vec3<f32>(1.0f));
}

fn aces_tonemap_0( x_2 : vec3<f32>) -> vec3<f32>
{
    return clamp(x_2 * (vec3<f32>(2.50999999046325684f) * x_2 + vec3<f32>(0.02999999932944775f)) / (x_2 * (vec3<f32>(2.43000006675720215f) * x_2 + vec3<f32>(0.5899999737739563f)) + vec3<f32>(0.14000000059604645f)), vec3<f32>(0.0f), vec3<f32>(1.0f));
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
    var qa_0 : vec3<f32> = vec3<f32>(2.50999999046325684f) - vec3<f32>(2.43000006675720215f) * y_1;
    var qb_0 : vec3<f32> = vec3<f32>(0.02999999932944775f) - vec3<f32>(0.5899999737739563f) * y_1;
    return ((vec3<f32>(0) - qb_0) + sqrt(qb_0 * qb_0 + vec3<f32>(4.0f) * qa_0 * vec3<f32>(0.14000000059604645f) * y_1)) / (vec3<f32>(2.0f) * qa_0);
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
    return select(vec3<f32>(1.0549999475479126f) * pow(max(c_0, vec3<f32>(0.0f)), vec3<f32>(0.4166666567325592f)) - vec3<f32>(0.05499999970197678f), c_0 * vec3<f32>(12.92000007629394531f), c_0 < vec3<f32>(0.00313080009073019f));
}

fn encode_display_0( display_1 : vec3<f32>,  pixel_2 : vec2<u32>,  dither_0 : bool) -> vec3<f32>
{
    var encoded_0 : vec3<f32> = linear_to_srgb_0(display_1);
    var encoded_1 : vec3<f32>;
    if(dither_0)
    {
        var _S12 : vec3<f32> = vec3<f32>(255.0f);
        encoded_1 = floor((encoded_0 + vec3<f32>((dither_offset_0(pixel_2) / 255.0f))) * _S12 + vec3<f32>(0.5f)) / _S12;
    }
    else
    {
        encoded_1 = encoded_0;
    }
    return encoded_1;
}

fn srgb_to_linear_0( encoded_2 : vec3<f32>) -> vec3<f32>
{
    return select(pow((max(encoded_2, vec3<f32>(0.0f)) + vec3<f32>(0.05499999970197678f)) / vec3<f32>(1.0549999475479126f), vec3<f32>(2.40000009536743164f)), encoded_2 / vec3<f32>(12.92000007629394531f), encoded_2 < vec3<f32>(0.04044999927282333f));
}

@compute
@workgroup_size(1, 1, 1)
fn tonemappers_test_main(@builtin(global_invocation_id) tid_0 : vec3<u32>)
{
    var _S13 : u32 = tid_0.x;
    var inputs_1 : VectorInputs_0 = vector_inputs_0(_S13);
    var radiance_3 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var tonemapper_1 : u32 = VectorInputs_u32_0(&(inputs_1));
    var photo_0 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var display_2 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var _S14 : u32 = VectorInputs_u32_0(&(inputs_1));
    var _S15 : u32 = VectorInputs_u32_0(&(inputs_1));
    var pixel_3 : vec2<u32> = vec2<u32>(_S14, _S15);
    var dither_1 : u32 = VectorInputs_u32_0(&(inputs_1));
    var outputs_1 : VectorOutputs_0 = vector_outputs_0(_S13);
    VectorOutputs_put_3(&(outputs_1), pbr_neutral_tonemap_0(radiance_3));
    VectorOutputs_put_3(&(outputs_1), agx_tonemap_0(radiance_3));
    VectorOutputs_put_3(&(outputs_1), apply_tonemapper_0(tonemapper_1, radiance_3));
    VectorOutputs_put_3(&(outputs_1), apply_tonemapper_0(tonemapper_1, aces_tonemap_inverse_0(photo_0)));
    VectorOutputs_put_1(&(outputs_1), dither_offset_0(pixel_3));
    var k_0 : u32 = u32(0);
    var tile_sum_0 : f32 = 0.0f;
    for(;;)
    {
        if(k_0 < u32(64))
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
    VectorOutputs_put_3(&(outputs_1), encode_display_0(display_2, pixel_3, dither_1 != u32(0)));
    VectorOutputs_put_3(&(outputs_1), srgb_to_linear_0(display_2));
    VectorOutputs_put_3(&(outputs_1), srgb_to_linear_0(linear_to_srgb_0(display_2)));
    return;
}

