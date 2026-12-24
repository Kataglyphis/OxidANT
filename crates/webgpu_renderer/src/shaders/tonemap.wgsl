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
    var _S1 : vec3<f32> = max(radiance_0, vec3<f32>(0.0f));
    var _S2 : f32 = min(_S1.x, min(_S1.y, _S1.z));
    var offset_0 : f32;
    if((_S2 < 0.079999998211860657f))
    {
        offset_0 = _S2 - 6.25f * _S2 * _S2;
    }
    else
    {
        offset_0 = 0.039999999105930328f;
    }
    var color_0 : vec3<f32> = _S1 - vec3<f32>(offset_0);
    var _S3 : f32 = max(color_0.x, max(color_0.y, color_0.z));
    if((_S3 < 0.75999999046325684f))
    {
        return color_0;
    }
    var new_peak_0 : f32 = 1.0f - 0.057600002735853195f / (_S3 + 0.24000000953674316f - 0.75999999046325684f);
    return mix(color_0 * vec3<f32>((new_peak_0 / _S3)), vec3<f32>(new_peak_0), vec3<f32>((1.0f - 1.0f / (0.15000000596046448f * (_S3 - new_peak_0) + 1.0f))));
}

fn agx_tonemap_0( radiance_1 : vec3<f32>) -> vec3<f32>
{
    var _S4 : f32 = radiance_1.x;
    var _S5 : f32 = radiance_1.y;
    var _S6 : f32 = 0.078433603048324585f * _S5;
    var _S7 : f32 = radiance_1.z;
    var x_1 : vec3<f32> = (clamp(log2(max(vec3<f32>(0.84247905015945435f * _S4 + _S6 + 0.079223744571208954f * _S7, 0.042328242212533951f * _S4 + 0.87846863269805908f * _S5 + 0.079166129231452942f * _S7, 0.042375653982162476f * _S4 + _S6 + 0.87914299964904785f * _S7), vec3<f32>(1.00000001335143196e-10f))), vec3<f32>(-12.473930358886719f), vec3<f32>(4.026069164276123f)) - vec3<f32>(-12.473930358886719f)) / vec3<f32>(16.5f);
    var curve_0 : vec3<f32> = x_1 * (x_1 * (x_1 * (x_1 * (x_1 * (vec3<f32>(15.5f) * x_1 - vec3<f32>(40.139999389648438f)) + vec3<f32>(31.959999084472656f)) - vec3<f32>(6.8680000305175781f)) + vec3<f32>(0.42980000376701355f)) + vec3<f32>(0.11909999698400497f)) - vec3<f32>(0.0023199999704957008f);
    var _S8 : f32 = curve_0.x;
    var _S9 : f32 = curve_0.y;
    var _S10 : f32 = curve_0.z;
    var _S11 : vec3<f32> = vec3<f32>(0.0f);
    return clamp(pow(max(vec3<f32>(1.1968790292739868f * _S8 - 0.098020881414413452f * _S9 - 0.099029742181301117f * _S10, -0.052896853536367416f * _S8 + 1.1519031524658203f * _S9 - 0.098961174488067627f * _S10, -0.052971635013818741f * _S8 - 0.098043449223041534f * _S9 + 1.151073694229126f * _S10), _S11), vec3<f32>(2.2000000476837158f)), _S11, vec3<f32>(1.0f));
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

fn linear_to_srgb_0( c_0 : vec3<f32>) -> vec3<f32>
{
    return select(vec3<f32>(1.0549999475479126f) * pow(max(c_0, vec3<f32>(0.0f)), vec3<f32>(0.4166666567325592f)) - vec3<f32>(0.054999999701976776f), c_0 * vec3<f32>(12.920000076293945f), (c_0 < vec3<f32>(0.0031308000907301903f)));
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
    return select(pow((max(encoded_2, vec3<f32>(0.0f)) + vec3<f32>(0.054999999701976776f)) / vec3<f32>(1.0549999475479126f), vec3<f32>(2.4000000953674316f)), encoded_2 / vec3<f32>(12.920000076293945f), (encoded_2 < vec3<f32>(0.040449999272823334f)));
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
fn fs_main( _S13 : pixelInput_0, @builtin(position) svPosition_1 : vec4<f32>) -> pixelOutput_0
{
    var hdr_0 : vec3<f32> = (textureSample((hdrTex_0), (hdrSampler_0), (_S13.uv_1))).xyz;
    var bloom_0 : vec3<f32> = (textureSample((bloomTex_0), (hdrSampler_0), (_S13.uv_1))).xyz;
    var exposure_0 : f32 = exposure_scale_0(exposureState_0[i32(0)]);
    var _S14 : vec4<f32> = vec4<f32>(0.0f);
    var cloud_0 : vec4<f32>;
    if(((tonemapUniforms_0.params_0.z) > 0.5f))
    {
        cloud_0 = (textureSample((cloudTex_0), (hdrSampler_0), (_S13.uv_1)));
    }
    else
    {
        cloud_0 = _S14;
    }
    var _S15 : vec3<f32> = min((cloud_0.xyz + hdr_0 * vec3<f32>((1.0f - cloud_0.w))) * vec3<f32>(exposure_0) + bloom_0 * vec3<f32>(tonemapUniforms_0.params_0.x), vec3<f32>(10000.0f));
    var plain_0 : bool = (tonemapUniforms_0.display_0.z) != u32(0);
    var mapped_0 : vec3<f32>;
    if(plain_0)
    {
        mapped_0 = hdr_0;
    }
    else
    {
        mapped_0 = apply_tonemapper_0(tonemapUniforms_0.display_0.x, _S15);
    }
    var _S16 : vec2<u32> = vec2<u32>(svPosition_1.xy);
    var dither_1 : bool;
    if((tonemapUniforms_0.display_0.y) != u32(0))
    {
        dither_1 = !plain_0;
    }
    else
    {
        dither_1 = false;
    }
    if(((tonemapUniforms_0.params_0.w) > 0.5f))
    {
        var _S17 : pixelOutput_0 = pixelOutput_0( vec4<f32>(encode_display_0(mapped_0, _S16, dither_1), 1.0f) );
        return _S17;
    }
    if(dither_1)
    {
        var _S18 : pixelOutput_0 = pixelOutput_0( vec4<f32>(srgb_to_linear_0(encode_display_0(mapped_0, _S16, true)), 1.0f) );
        return _S18;
    }
    var _S19 : pixelOutput_0 = pixelOutput_0( vec4<f32>(mapped_0, 1.0f) );
    return _S19;
}

