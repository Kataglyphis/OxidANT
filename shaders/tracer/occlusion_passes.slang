import fullscreen;
import traced_occlusion;

// A frame's rays to what its lighting reads: cs_join, cs_filter DENOISE_PASSES times, and once more to settle.

[vk::binding(0, 0)] ConstantBuffer<OcclusionFrame> occlusionFrame;
[vk::binding(1, 0)] DepthTexture2D occlusionDepth;
// occlusion_found's words.
[vk::binding(2, 0)] StructuredBuffer<uint2> occlusionFound;
// Both shares, the normal with the samples, and the depth of the last frame, then of this one.
[vk::binding(3, 0)] StructuredBuffer<uint4> occlusionLast;
[vk::binding(4, 0)] RWStructuredBuffer<uint4> occlusionNext;
// Both shares; the last pass leaves them for the lighting.
[vk::binding(5, 0)] StructuredBuffer<uint2> occlusionFrom;
[vk::binding(6, 0)] RWStructuredBuffer<uint2> occlusionTo;

int2 picture_size()
{
    return int2(occlusionFrame.view.size.xy);
}

uint texel_index(int2 pixel)
{
    return uint(pixel.y) * occlusionFrame.view.size.x + uint(pixel.x);
}

DenoiseSurface seen_surface(float4x4 clip_to_world, int2 pixel, float depth, uint normal)
{
    float2 ndc = fullscreen_uv_to_ndc((float2(pixel) + 0.5) / float2(occlusionFrame.view.size.xy));
    return denoise_surface(clip_to_world, ndc, depth, denoise_unpack_normal(normal).xyz);
}

DenoiseSurface drawn_surface(int2 pixel)
{
    return seen_surface(occlusionFrame.view.clip_to_world, pixel, occlusionDepth.Load(int3(pixel, 0)),
        occlusionFound[texel_index(pixel)].y);
}

struct FoundTexels : IDenoiseTexels
{
    uint share;

    int2 size()
    {
        return picture_size();
    }
    DenoiseSurface surface(int2 pixel)
    {
        return drawn_surface(pixel);
    }
    DenoiseLight light(int2 pixel)
    {
        DenoiseLight o;
        o.light = float3(occlusion_unpack(occlusionFound[texel_index(pixel)].x, share));
        o.variance = 0.0;
        o.samples = float(occlusionFrame.view.size.z);
        return o;
    }
};

struct LastTexels : IDenoiseTexels
{
    uint share;

    int2 size()
    {
        return picture_size();
    }
    DenoiseSurface surface(int2 pixel)
    {
        uint4 words = occlusionLast[texel_index(pixel)];
        return seen_surface(occlusionFrame.view.last_clip_to_world, pixel, asfloat(words.w), words.z);
    }
    DenoiseLight light(int2 pixel)
    {
        uint4 words = occlusionLast[texel_index(pixel)];
        return occlusion_unpack_share(share == OCCLUSION_SUN ? words.x : words.y, denoise_unpack_normal(words.z).w);
    }
};

// What the join left: the shares before the filter.
struct JoinedTexels : IDenoiseTexels
{
    uint share;

    int2 size()
    {
        return picture_size();
    }
    DenoiseSurface surface(int2 pixel)
    {
        return drawn_surface(pixel);
    }
    DenoiseLight light(int2 pixel)
    {
        uint4 words = occlusionNext[texel_index(pixel)];
        return occlusion_unpack_share(share == OCCLUSION_SUN ? words.x : words.y, denoise_unpack_normal(words.z).w);
    }
};

struct FilterTexels : IDenoiseTexels
{
    uint share;

    int2 size()
    {
        return picture_size();
    }
    DenoiseSurface surface(int2 pixel)
    {
        return drawn_surface(pixel);
    }
    DenoiseLight light(int2 pixel)
    {
        uint2 words = occlusionFrom[texel_index(pixel)];
        return occlusion_unpack_share(share == OCCLUSION_SUN ? words.x : words.y, 0.0);
    }
};

DenoiseLight joined_share(int2 pixel, uint share)
{
    FoundTexels found;
    found.share = share;
    LastTexels last;
    last.share = share;
    return occlusion_joined(found, last, pixel, occlusionFrame, share);
}

uint filtered_share(int2 pixel, uint share)
{
    FilterTexels texels;
    texels.share = share;
    if (!occlusion_noisy(occlusionFrame, share))
        return occlusion_pack_share(texels.light(pixel));
    JoinedTexels own;
    own.share = share;
    int step = int(occlusionFrame.view.size.w);
    DenoiseLight open;
    if (step == 0)
        open = denoise_settled(texels, own, pixel);
    else
        open = denoise_filtered(texels, pixel, step);
    return occlusion_pack_share(open);
}

[shader("compute")]
[numthreads(8, 8, 1)]
void cs_join(uint3 id : SV_DispatchThreadID)
{
    int2 pixel = int2(id.xy);
    if (any(pixel >= picture_size()))
        return;
    DenoiseLight sun = joined_share(pixel, OCCLUSION_SUN);
    DenoiseLight sky = joined_share(pixel, OCCLUSION_SKY);
    uint2 shares = uint2(occlusion_pack_share(sun), occlusion_pack_share(sky));
    uint index = texel_index(pixel);
    float3 normal = denoise_unpack_normal(occlusionFound[index].y).xyz;
    occlusionTo[index] = shares;
    occlusionNext[index] = uint4(shares, denoise_pack_normal(normal, max(sun.samples, sky.samples)),
        asuint(occlusionDepth.Load(int3(pixel, 0))));
}

[shader("compute")]
[numthreads(8, 8, 1)]
void cs_filter(uint3 id : SV_DispatchThreadID)
{
    int2 pixel = int2(id.xy);
    if (any(pixel >= picture_size()))
        return;
    occlusionTo[texel_index(pixel)] = uint2(filtered_share(pixel, OCCLUSION_SUN), filtered_share(pixel, OCCLUSION_SKY));
}
