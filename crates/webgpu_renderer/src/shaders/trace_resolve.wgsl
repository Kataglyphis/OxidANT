struct TraceResolveParams_std140_0
{
    @align(16) size_0 : vec4<u32>,
};

@binding(0) @group(0) var<uniform> resolveParams_0 : TraceResolveParams_std140_0;
@binding(1) @group(0) var<storage, read> resolveAccumulation_0 : array<vec4<f32>>;

@binding(2) @group(0) var<storage, read> resolveLight_0 : array<vec2<u32>>;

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

struct ResolveOut_0
{
    @location(0) colour_0 : vec4<f32>,
    @builtin(frag_depth) depth_0 : f32,
};

struct pixelInput_0
{
    @location(0) uv_1 : vec2<f32>,
};

@fragment
fn fs_main( _S1 : pixelInput_0, @builtin(position) svPosition_1 : vec4<f32>) -> ResolveOut_0
{
    var _S2 : vec2<u32> = vec2<u32>(svPosition_1.xy);
    var traced_0 : vec4<f32> = resolveAccumulation_0[_S2.y * resolveParams_0.size_0.x + _S2.x];
    var o_1 : ResolveOut_0;
    o_1.colour_0 = vec4<f32>(traced_0.xyz, 1.0f);
    o_1.depth_0 = traced_0.w;
    return o_1;
}

struct DenoiseLight_0
{
     light_0 : vec3<f32>,
     variance_0 : f32,
     samples_0 : f32,
};

fn denoise_unpack_light_0( words_0 : vec2<u32>) -> DenoiseLight_0
{
    var blue_and_deviation_0 : vec2<f32> = unpack2x16float(words_0.y);
    var o_2 : DenoiseLight_0;
    o_2.light_0 = vec3<f32>(unpack2x16float(words_0.x), blue_and_deviation_0.x);
    var deviation_0 : f32 = blue_and_deviation_0.y;
    o_2.variance_0 = deviation_0 * deviation_0;
    o_2.samples_0 = 0.0f;
    return o_2;
}

fn denoise_shown_0( traced_1 : vec4<f32>,  albedo_0 : vec3<f32>,  light_1 : vec3<f32>) -> vec3<f32>
{
    var _S3 : vec3<f32>;
    if((traced_1.w) == 0.0f)
    {
        _S3 = traced_1.xyz;
    }
    else
    {
        _S3 = light_1 * max(albedo_0, vec3<f32>(0.019999999552965164f));
    }
    return _S3;
}

fn hdr_safe_0( radiance_0 : vec3<f32>) -> vec3<f32>
{
    var _S4 : vec3<f32> = vec3<f32>(0.0f);
    return clamp(select(radiance_0, _S4, ((((bitcast<vec3<u32>>((radiance_0))) & (vec3<u32>(u32(2147483647))))) > vec3<u32>(u32(2139095040)))), _S4, vec3<f32>(65000.0f));
}

struct pixelInput_1
{
    @location(0) uv_2 : vec2<f32>,
};

@fragment
fn fs_denoised( _S5 : pixelInput_1, @builtin(position) svPosition_2 : vec4<f32>) -> ResolveOut_0
{
    var _S6 : vec2<u32> = vec2<u32>(svPosition_2.xy);
    var index_0 : u32 = _S6.y * resolveParams_0.size_0.x + _S6.x;
    var traced_2 : vec4<f32> = resolveAccumulation_0[index_0];
    var o_3 : ResolveOut_0;
    o_3.colour_0 = vec4<f32>(hdr_safe_0(denoise_shown_0(traced_2, resolveAccumulation_0[index_0 + resolveParams_0.size_0.x * resolveParams_0.size_0.y].xyz, denoise_unpack_light_0(resolveLight_0[index_0]).light_0)), 1.0f);
    o_3.depth_0 = traced_2.w;
    return o_3;
}

