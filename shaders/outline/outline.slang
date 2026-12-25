import fullscreen;

// The line round the part an editor picked, over the finished picture: the pixels beside its silhouette.

struct OutlineUniforms
{
    float4 color;  // as the target stores it
    float4 params; // x: how many pixels wide the line is; yzw: unused
};
[vk::binding(0, 0)] ConstantBuffer<OutlineUniforms> u;
// How much of each pixel the part covers.
[vk::binding(1, 0)] Texture2D<float4> silhouette;

[shader("vertex")]
FullscreenVsOut vs_main(uint vid : SV_VertexID)
{
    return fullscreen_vs(vid);
}

// The most any pixel in reach covers, whole up to the line's width and gone a pixel further.
float reached(int2 texel, int2 size, float width)
{
    int reach = int(ceil(width));
    float most = 0.0;
    for (int y = -reach; y <= reach; ++y)
    {
        for (int x = -reach; x <= reach; ++x)
        {
            int2 at = texel + int2(x, y);
            float weight = saturate(width + 1.0 - length(float2(int2(x, y))));
            if (weight <= 0.0 || any(at < int2(0)) || any(at >= size)) continue;
            most = max(most, weight * silhouette.Load(int3(at, 0)).r);
        }
    }
    return most;
}

[shader("fragment")]
float4 fs_main(FullscreenVsOut In) : SV_Target
{
    uint width, height;
    silhouette.GetDimensions(width, height);
    int2 texel = int2(In.svPosition.xy);
    float inside = silhouette.Load(int3(texel, 0)).r;
    // A pixel the part's edge crosses is shared: the line has what the part leaves of it.
    float line = reached(texel, int2(int(width), int(height)), u.params.x) * (1.0 - inside);
    return float4(u.color.rgb, 1.0) * (u.color.a * line);
}
