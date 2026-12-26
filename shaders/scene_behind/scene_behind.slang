import fullscreen;

// What transmissive surfaces show: the lit picture with its depth, then level by level half as large for the frosted ones.

[vk::binding(0, 0)] Texture2D<float4> source;
[vk::binding(1, 0)] SamplerState sourceSampler;
[vk::binding(2, 0)] DepthTexture2D sourceDepth;

[shader("vertex")]
FullscreenVsOut vs_main(uint vid : SV_VertexID)
{
    return fullscreen_vs(vid);
}

// The finest level; its alpha is the depth, whose mean over a level still says how near the picture lies.
[shader("fragment")]
float4 fs_copy(FullscreenVsOut In) : SV_Target
{
    int3 texel = int3(int2(In.svPosition.xy), 0);
    return float4(source.Load(texel).rgb, sourceDepth.Load(texel));
}

// A level from the one before it, which is all that `source` shows: one tap between four texels.
[shader("fragment")]
float4 fs_half(FullscreenVsOut In) : SV_Target
{
    return source.SampleLevel(sourceSampler, In.uv, 0.0);
}
