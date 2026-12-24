import fullscreen;
import hdr_display;

// The last pass on an HDR surface; both renderers draw the scene and their editor into pictures of the surface's size first.

// Tonemapped and sRGB-encoded, above 1 where only an HDR display follows.
[vk::binding(0, 0)] Texture2D<float4> hdrScene;
// The editor alone, premultiplied, in sRGB codes.
[vk::binding(1, 0)] Texture2D<float4> hdrEditor;

struct HdrPresentUniforms
{
    // x: hdr_surface's white.
    float4 params;
};
[vk::binding(2, 0)] ConstantBuffer<HdrPresentUniforms> hdrPresent;

[shader("vertex")]
FullscreenVsOut vs_main(uint vid : SV_VertexID)
{
    return fullscreen_vs(vid);
}

[shader("fragment")]
float4 fs_main(FullscreenVsOut In) : SV_Target
{
    int3 at = int3(int2(In.svPosition.xy), 0);
    return float4(hdr_surface(hdrScene.Load(at).rgb, hdrEditor.Load(at), hdrPresent.params.x), 1.0);
}
