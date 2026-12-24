@binding(0) @group(0) var hdrTex_0 : texture_2d<f32>;

@binding(1) @group(0) var hdrSampler_0 : sampler;

@binding(2) @group(0) var bloomTex_0 : texture_2d<f32>;

@binding(5) @group(0) var<storage, read> exposureState_0 : array<f32>;

struct TonemapUniforms_std140_0
{
    @align(16) params_0 : vec4<f32>,
    @align(16) display_0 : vec4<u32>,
};

@binding(3) @group(0) var<uniform> tonemapUniforms_0 : TonemapUniforms_std140_0;
@binding(6) @group(0) var cloudTex_0 : texture_2d<f32>;

@binding(7) @group(0) var colorLut_0 : texture_3d<f32>;

fn ToneTable_texel_0( at_0 : vec3<i32>) -> vec3<f32>
{
    var _S1 : vec4<i32> = vec4<i32>(at_0, i32(0));
    return (textureLoad((colorLut_0), ((_S1)).xyz, ((_S1)).w)).xyz;
}

fn lut_color_0( size_0 : i32,  encoded_0 : vec3<f32>) -> vec3<f32>
{
    var at_1 : vec3<f32> = saturate(encoded_0) * vec3<f32>(f32(size_0 - i32(1)));
    var _S2 : vec3<i32> = min(vec3<i32>(at_1), vec3<i32>((size_0 - i32(2))));
    var inside_0 : vec3<f32> = at_1 - vec3<f32>(_S2);
    var _S3 : f32 = inside_0.x;
    var _S4 : f32 = inside_0.y;
    var _S5 : f32 = inside_0.z;
    var _S6 : f32 = max(_S3, max(_S4, _S5));
    var _S7 : f32 = min(_S3, min(_S4, _S5));
    var middle_0 : f32 = _S3 + _S4 + _S5 - _S6 - _S7;
    var first_0 : vec3<i32>;
    if((_S4 >= _S5))
    {
        first_0 = vec3<i32>(i32(0), i32(1), i32(0));
    }
    else
    {
        first_0 = vec3<i32>(i32(0), i32(0), i32(1));
    }
    var _S8 : bool;
    if((_S3 >= _S4))
    {
        _S8 = (_S3 >= _S5);
    }
    else
    {
        _S8 = false;
    }
    if(_S8)
    {
        first_0 = vec3<i32>(i32(1), i32(0), i32(0));
    }
    var second_0 : vec3<i32>;
    if((_S4 <= _S3))
    {
        second_0 = vec3<i32>(i32(1), i32(0), i32(1));
    }
    else
    {
        second_0 = vec3<i32>(i32(0), i32(1), i32(1));
    }
    if((_S5 <= _S3))
    {
        _S8 = (_S5 <= _S4);
    }
    else
    {
        _S8 = false;
    }
    if(_S8)
    {
        second_0 = vec3<i32>(i32(1), i32(1), i32(0));
    }
    return ToneTable_texel_0(_S2) * vec3<f32>((1.0f - _S6)) + ToneTable_texel_0(_S2 + first_0) * vec3<f32>((_S6 - middle_0)) + ToneTable_texel_0(_S2 + second_0) * vec3<f32>((middle_0 - _S7)) + ToneTable_texel_0(_S2 + vec3<i32>(i32(1))) * vec3<f32>(_S7);
}

fn linear_to_srgb_0( c_0 : vec3<f32>) -> vec3<f32>
{
    return select(vec3<f32>(1.0549999475479126f) * pow(max(c_0, vec3<f32>(0.0f)), vec3<f32>(0.4166666567325592f)) - vec3<f32>(0.054999999701976776f), c_0 * vec3<f32>(12.920000076293945f), (c_0 < vec3<f32>(0.0031308000907301903f)));
}

fn srgb_to_linear_0( encoded_1 : vec3<f32>) -> vec3<f32>
{
    return select(pow((max(encoded_1, vec3<f32>(0.0f)) + vec3<f32>(0.054999999701976776f)) / vec3<f32>(1.0549999475479126f), vec3<f32>(2.4000000953674316f)), encoded_1 / vec3<f32>(12.920000076293945f), (encoded_1 < vec3<f32>(0.040449999272823334f)));
}

fn graded_0( size_1 : i32,  strength_0 : f32,  display_1 : vec3<f32>) -> vec3<f32>
{
    var _S9 : bool;
    if((size_1 < i32(2)))
    {
        _S9 = true;
    }
    else
    {
        _S9 = (strength_0 <= 0.0f);
    }
    if(_S9)
    {
        return display_1;
    }
    var encoded_2 : vec3<f32> = linear_to_srgb_0(display_1);
    return srgb_to_linear_0(saturate(mix(encoded_2, lut_color_0(size_1, encoded_2), vec3<f32>(strength_0))));
}

struct FullscreenVsOut_0
{
    @builtin(position) svPosition_0 : vec4<f32>,
    @location(0) uv_0 : vec2<f32>,
};

fn fullscreen_vs_0( vid_0 : u32) -> FullscreenVsOut_0
{
    var x_0 : f32 = f32(vid_0 / u32(2)) * 4.0f - 1.0f;
    var y_0 : f32 = f32(vid_0 % u32(2)) * 4.0f - 1.0f;
    var o_0 : FullscreenVsOut_0;
    o_0.svPosition_0 = vec4<f32>(x_0, y_0, 0.0f, 1.0f);
    o_0.uv_0 = vec2<f32>((x_0 + 1.0f) * 0.5f, 1.0f - (y_0 + 1.0f) * 0.5f);
    return o_0;
}

@vertex
fn vs_main(@builtin(vertex_index) vid_1 : u32) -> FullscreenVsOut_0
{
    return fullscreen_vs_0(vid_1);
}

fn exposure_scale_0( ev_0 : f32) -> f32
{
    return exp2(ev_0);
}

fn pbr_neutral_tonemap_0( radiance_0 : vec3<f32>) -> vec3<f32>
{
    var _S10 : vec3<f32> = max(radiance_0, vec3<f32>(0.0f));
    var _S11 : f32 = min(_S10.x, min(_S10.y, _S10.z));
    var offset_0 : f32;
    if((_S11 < 0.079999998211860657f))
    {
        offset_0 = _S11 - 6.25f * _S11 * _S11;
    }
    else
    {
        offset_0 = 0.039999999105930328f;
    }
    var color_0 : vec3<f32> = _S10 - vec3<f32>(offset_0);
    var _S12 : f32 = max(color_0.x, max(color_0.y, color_0.z));
    if((_S12 < 0.75999999046325684f))
    {
        return color_0;
    }
    var new_peak_0 : f32 = 1.0f - 0.057600002735853195f / (_S12 + 0.24000000953674316f - 0.75999999046325684f);
    return mix(color_0 * vec3<f32>((new_peak_0 / _S12)), vec3<f32>(new_peak_0), vec3<f32>((1.0f - 1.0f / (0.15000000596046448f * (_S12 - new_peak_0) + 1.0f))));
}

fn agx_tonemap_0( radiance_1 : vec3<f32>) -> vec3<f32>
{
    var _S13 : f32 = radiance_1.x;
    var _S14 : f32 = radiance_1.y;
    var _S15 : f32 = 0.078433603048324585f * _S14;
    var _S16 : f32 = radiance_1.z;
    var x_1 : vec3<f32> = (clamp(log2(max(vec3<f32>(0.84247905015945435f * _S13 + _S15 + 0.079223744571208954f * _S16, 0.042328242212533951f * _S13 + 0.87846863269805908f * _S14 + 0.079166129231452942f * _S16, 0.042375653982162476f * _S13 + _S15 + 0.87914299964904785f * _S16), vec3<f32>(1.00000001335143196e-10f))), vec3<f32>(-12.473930358886719f), vec3<f32>(4.026069164276123f)) - vec3<f32>(-12.473930358886719f)) / vec3<f32>(16.5f);
    var curve_0 : vec3<f32> = x_1 * (x_1 * (x_1 * (x_1 * (x_1 * (vec3<f32>(15.5f) * x_1 - vec3<f32>(40.139999389648438f)) + vec3<f32>(31.959999084472656f)) - vec3<f32>(6.8680000305175781f)) + vec3<f32>(0.42980000376701355f)) + vec3<f32>(0.11909999698400497f)) - vec3<f32>(0.0023199999704957008f);
    var _S17 : f32 = curve_0.x;
    var _S18 : f32 = curve_0.y;
    var _S19 : f32 = curve_0.z;
    var _S20 : vec3<f32> = vec3<f32>(0.0f);
    return clamp(pow(max(vec3<f32>(1.1968790292739868f * _S17 - 0.098020881414413452f * _S18 - 0.099029742181301117f * _S19, -0.052896853536367416f * _S17 + 1.1519031524658203f * _S18 - 0.098961174488067627f * _S19, -0.052971635013818741f * _S17 - 0.098043449223041534f * _S18 + 1.151073694229126f * _S19), _S20), vec3<f32>(2.2000000476837158f)), _S20, vec3<f32>(1.0f));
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

fn hdr_highlights_0( mapped_0 : vec3<f32>,  peak_0 : f32) -> vec3<f32>
{
    var _S21 : f32 = max(mapped_0.x, max(mapped_0.y, mapped_0.z));
    var _S22 : bool;
    if((peak_0 <= 1.0f))
    {
        _S22 = true;
    }
    else
    {
        _S22 = (_S21 <= 0.5f);
    }
    if(_S22)
    {
        return mapped_0;
    }
    var room_0 : f32 = (peak_0 - 0.5f) / 0.5f;
    var _S23 : f32 = min((_S21 - 0.5f) / 0.5f, 1.0f);
    return mapped_0 * vec3<f32>(((0.5f + 0.5f * _S23 * room_0 / (room_0 - (room_0 - 1.0f) * _S23)) / _S21));
}

fn bayer_rank_0( pixel_0 : vec2<u32>) -> u32
{
    var y_1 : u32 = ((pixel_0.y) & (u32(7)));
    var v_0 : u32 = ((((pixel_0.x) & (u32(7)))) ^ (y_1));
    return (((((((((((((v_0 & (u32(1)))) << (u32(5)))) | (((((y_1 & (u32(1)))) << (u32(4))))))) | (((((v_0 & (u32(2)))) << (u32(2))))))) | (((((y_1 & (u32(2)))) << (u32(1))))))) | (((((v_0 & (u32(4)))) >> (u32(1))))))) | (((((y_1 & (u32(4)))) >> (u32(2))))));
}

fn dither_offset_0( pixel_1 : vec2<u32>) -> f32
{
    return (f32(bayer_rank_0(pixel_1)) + 0.5f) / 64.0f - 0.5f;
}

fn encode_display_0( display_2 : vec3<f32>,  pixel_2 : vec2<u32>,  dither_0 : bool) -> vec3<f32>
{
    var encoded_3 : vec3<f32> = linear_to_srgb_0(display_2);
    var encoded_4 : vec3<f32>;
    if(dither_0)
    {
        var _S24 : vec3<f32> = vec3<f32>(255.0f);
        encoded_4 = floor((encoded_3 + vec3<f32>((dither_offset_0(pixel_2) / 255.0f))) * _S24 + vec3<f32>(0.5f)) / _S24;
    }
    else
    {
        encoded_4 = encoded_3;
    }
    return encoded_4;
}

struct pixelOutput_0
{
    @location(0) output_0 : vec4<f32>,
};

struct pixelInput_0
{
    @location(0) uv_1 : vec2<f32>,
};

@fragment
fn fs_main( _S25 : pixelInput_0, @builtin(position) svPosition_1 : vec4<f32>) -> pixelOutput_0
{
    var hdr_0 : vec3<f32> = (textureSample((hdrTex_0), (hdrSampler_0), (_S25.uv_1))).xyz;
    var bloom_0 : vec3<f32> = (textureSample((bloomTex_0), (hdrSampler_0), (_S25.uv_1))).xyz;
    var exposure_0 : f32 = exposure_scale_0(exposureState_0[i32(0)]);
    var _S26 : vec4<f32> = vec4<f32>(0.0f);
    var cloud_0 : vec4<f32>;
    if(((tonemapUniforms_0.params_0.z) > 0.5f))
    {
        cloud_0 = (textureSample((cloudTex_0), (hdrSampler_0), (_S25.uv_1)));
    }
    else
    {
        cloud_0 = _S26;
    }
    var _S27 : vec3<f32> = min((cloud_0.xyz + hdr_0 * vec3<f32>((1.0f - cloud_0.w))) * vec3<f32>(exposure_0) + bloom_0 * vec3<f32>(tonemapUniforms_0.params_0.x), vec3<f32>(10000.0f));
    var plain_0 : bool = (tonemapUniforms_0.display_0.y) == u32(2);
    var mapped_1 : vec3<f32>;
    if(!plain_0)
    {
        mapped_1 = graded_0(i32(tonemapUniforms_0.display_0.z), tonemapUniforms_0.params_0.y, apply_tonemapper_0(tonemapUniforms_0.display_0.x, _S27));
    }
    else
    {
        mapped_1 = hdr_0;
    }
    var peak_1 : f32 = (bitcast<f32>((tonemapUniforms_0.display_0.w)));
    if((peak_1 > 0.0f))
    {
        if(plain_0)
        {
        }
        else
        {
            mapped_1 = hdr_highlights_0(mapped_1, peak_1);
        }
        var _S28 : pixelOutput_0 = pixelOutput_0( vec4<f32>(linear_to_srgb_0(mapped_1), 1.0f) );
        return _S28;
    }
    var _S29 : vec2<u32> = vec2<u32>(svPosition_1.xy);
    var dither_1 : bool = (tonemapUniforms_0.display_0.y) == u32(1);
    if(((tonemapUniforms_0.params_0.w) > 0.5f))
    {
        var _S30 : pixelOutput_0 = pixelOutput_0( vec4<f32>(encode_display_0(mapped_1, _S29, dither_1), 1.0f) );
        return _S30;
    }
    if(dither_1)
    {
        var _S31 : pixelOutput_0 = pixelOutput_0( vec4<f32>(srgb_to_linear_0(encode_display_0(mapped_1, _S29, true)), 1.0f) );
        return _S31;
    }
    var _S32 : pixelOutput_0 = pixelOutput_0( vec4<f32>(mapped_1, 1.0f) );
    return _S32;
}

