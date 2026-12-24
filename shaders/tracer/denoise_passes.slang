import denoise;
import fullscreen;

// Both renderers' denoiser, from the path tracer's means to the HDR image: cs_join, cs_filter DENOISE_PASSES times, once more to settle.

// render_core::denoise::DenoiseUniforms.
struct DenoiseFrame
{
    uint4 size;                   // width, height, the samples in the mean, the filter pass's step, 0 to settle
    float4x4 clip_to_world;
    float4x4 last_world_to_clip;  // the view the last pictures were drawn from
    float4x4 last_clip_to_world;
    uint4 last;                   // x: 1 when the last pictures show the same scene under the same light
};

[vk::binding(0, 0)] ConstantBuffer<DenoiseFrame> denoiseFrame;
// The path tracer's three pictures: its mean with the depth, the first hits' albedo and their normals, a moment behind each.
[vk::binding(1, 0)] StructuredBuffer<float4> denoiseTraced;
// The light, the normal with the samples, and the depth of the last view, then of this one.
[vk::binding(2, 0)] StructuredBuffer<uint4> denoiseLast;
[vk::binding(3, 0)] RWStructuredBuffer<uint4> denoiseNext;
[vk::binding(4, 0)] StructuredBuffer<uint2> denoiseFrom;
[vk::binding(5, 0)] RWStructuredBuffer<uint2> denoiseTo;

int2 picture_size()
{
    return int2(denoiseFrame.size.xy);
}

uint texel_index(int2 pixel)
{
    return uint(pixel.y) * denoiseFrame.size.x + uint(pixel.x);
}

float2 texel_ndc(int2 pixel)
{
    return fullscreen_uv_to_ndc((float2(pixel) + 0.5) / float2(denoiseFrame.size.xy));
}

DenoiseSurface traced_surface(int2 pixel)
{
    uint index = texel_index(pixel);
    float3 normal = denoiseTraced[index + 2u * denoiseFrame.size.x * denoiseFrame.size.y].xyz;
    DenoiseSurface o = denoise_surface(denoiseFrame.clip_to_world, texel_ndc(pixel), denoiseTraced[index].a,
        normal / max(length(normal), 1e-6));
    o.whole = denoise_whole(normal);
    return o;
}

// The path tracer's mean, without what its surface does to the light.
struct TracedTexels : IDenoiseTexels
{
    int2 size()
    {
        return picture_size();
    }
    DenoiseSurface surface(int2 pixel)
    {
        return traced_surface(pixel);
    }
    DenoiseLight light(int2 pixel)
    {
        uint index = texel_index(pixel);
        DenoiseLight o;
        o.light = denoise_light(denoiseTraced[index].rgb, denoiseTraced[index + denoiseFrame.size.x * denoiseFrame.size.y].rgb);
        o.variance = 0.0;
        o.samples = float(denoiseFrame.size.z);
        return o;
    }
}

struct LastTexels : IDenoiseTexels
{
    int2 size()
    {
        return picture_size();
    }
    DenoiseSurface surface(int2 pixel)
    {
        uint4 words = denoiseLast[texel_index(pixel)];
        return denoise_surface(denoiseFrame.last_clip_to_world, texel_ndc(pixel), asfloat(words.w),
            denoise_unpack_normal(words.z).xyz);
    }
    DenoiseLight light(int2 pixel)
    {
        uint4 words = denoiseLast[texel_index(pixel)];
        DenoiseLight o = denoise_unpack_light(words.xy);
        o.samples = denoise_unpack_normal(words.z).w;
        return o;
    }
}

// What the join left: the light before the filter.
struct JoinedTexels : IDenoiseTexels
{
    int2 size()
    {
        return picture_size();
    }
    DenoiseSurface surface(int2 pixel)
    {
        return traced_surface(pixel);
    }
    DenoiseLight light(int2 pixel)
    {
        uint4 words = denoiseNext[texel_index(pixel)];
        DenoiseLight o = denoise_unpack_light(words.xy);
        o.samples = denoise_unpack_normal(words.z).w;
        return o;
    }
}

struct FilterTexels : IDenoiseTexels
{
    int2 size()
    {
        return picture_size();
    }
    DenoiseSurface surface(int2 pixel)
    {
        return traced_surface(pixel);
    }
    DenoiseLight light(int2 pixel)
    {
        return denoise_unpack_light(denoiseFrom[texel_index(pixel)]);
    }
}

[shader("compute")]
[numthreads(8, 8, 1)]
void cs_join(uint3 id : SV_DispatchThreadID)
{
    int2 pixel = int2(id.xy);
    if (any(pixel >= picture_size()))
        return;
    uint index = texel_index(pixel);
    uint pixels = denoiseFrame.size.x * denoiseFrame.size.y;
    TracedTexels now;
    LastTexels last;
    DenoiseSurface surface = now.surface(pixel);
    float2 moments = float2(denoiseTraced[index + 2u * pixels].w, denoiseTraced[index + pixels].w);
    float2 place = denoise_place(denoiseFrame.last_world_to_clip, surface.position, float2(denoiseFrame.size.xy));
    DenoiseLight light = denoise_begun(now, pixel, moments, last, place, denoiseFrame.last.x != 0u);
    uint2 packed = denoise_pack_light(light);
    denoiseTo[index] = packed;
    denoiseNext[index] = uint4(packed, denoise_pack_normal(surface.normal, light.samples), asuint(denoiseTraced[index].a));
}

[shader("compute")]
[numthreads(8, 8, 1)]
void cs_filter(uint3 id : SV_DispatchThreadID)
{
    int2 pixel = int2(id.xy);
    if (any(pixel >= picture_size()))
        return;
    FilterTexels texels;
    JoinedTexels own;
    int step = int(denoiseFrame.size.w);
    DenoiseLight light;
    if (step == 0)
        light = denoise_settled(texels, own, pixel);
    else
        light = denoise_filtered(texels, pixel, step);
    denoiseTo[texel_index(pixel)] = denoise_pack_light(light);
}
