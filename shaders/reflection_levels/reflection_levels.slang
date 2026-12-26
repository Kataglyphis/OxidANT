import fullscreen;
import hdr_safe;
import scene_depth;
import screen_reflection;

// What fs_reflections marches over and looks up: the nearest depths, halved level by level, and the picture, blurred.

[vk::binding(0, 0)] DepthTexture2D sceneDepth;
// The level below, or the lit picture itself for the first one.
[vk::binding(1, 0)] Texture2D<float> depthBelow;
[vk::binding(2, 0)] Texture2D<float4> litBelow;
[vk::binding(3, 0)] SamplerState litSampler;

[shader("vertex")]
FullscreenVsOut vs_main(uint vid : SV_VertexID)
{
    return fullscreen_vs(vid);
}

// Level 1 from the depth buffer, whose size `size` is.
[shader("fragment")]
float fs_nearest_first(FullscreenVsOut In) : SV_Target
{
    uint width, height;
    sceneDepth.GetDimensions(width, height);
    int2 source = int2(int(width), int(height));
    int2 texel = int2(In.svPosition.xy);
    int2 last = ssr_last_source(texel, ssr_level_size(source, 1), source);
    float nearest = FAR_DEPTH;
    for (int y = 2 * texel.y; y <= last.y; y++)
        for (int x = 2 * texel.x; x <= last.x; x++)
            nearest = max(nearest, sceneDepth.Load(int3(x, y, 0)));
    return nearest;
}

[shader("fragment")]
float fs_nearest(FullscreenVsOut In) : SV_Target
{
    uint width, height;
    depthBelow.GetDimensions(width, height);
    int2 source = int2(int(width), int(height));
    int2 texel = int2(In.svPosition.xy);
    int2 last = ssr_last_source(texel, ssr_level_size(source, 1), source);
    float nearest = FAR_DEPTH;
    for (int y = 2 * texel.y; y <= last.y; y++)
        for (int x = 2 * texel.x; x <= last.x; x++)
            nearest = max(nearest, depthBelow.Load(int3(x, y, 0)));
    return nearest;
}

// The lit picture itself, with 0 in its alpha where nothing stands before the sky.
[shader("fragment")]
float4 fs_lit_first(FullscreenVsOut In) : SV_Target
{
    int3 texel = int3(int2(In.svPosition.xy), 0);
    if (sceneDepth.Load(texel) <= FAR_DEPTH) return float4(0.0, 0.0, 0.0, 0.0);
    return float4(hdr_safe(litBelow.Load(texel).rgb), 1.0);
}

// Four taps that weigh the sixteen texels round a level's texel by 1, 3, 3, 1 a side.
[shader("fragment")]
float4 fs_lit(FullscreenVsOut In) : SV_Target
{
    uint width, height;
    litBelow.GetDimensions(width, height);
    float2 aside = 0.75 / float2(float(width), float(height));
    float4 sum = litBelow.SampleLevel(litSampler, In.uv + aside, 0.0);
    sum += litBelow.SampleLevel(litSampler, In.uv - aside, 0.0);
    sum += litBelow.SampleLevel(litSampler, In.uv + float2(aside.x, -aside.y), 0.0);
    sum += litBelow.SampleLevel(litSampler, In.uv + float2(-aside.x, aside.y), 0.0);
    return 0.25 * sum;
}
