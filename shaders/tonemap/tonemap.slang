import aces;
import color_lut;
import exposure;
import fullscreen;
import hdr_display;
import tonemappers;

// Rust/WebGPU tonemap: tonemap.wgsl is generated from this file; bindings match forward.rs's TonemapPass.

[vk::binding(0, 0)] Texture2D<float4> hdrTex;
[vk::binding(1, 0)] SamplerState hdrSampler;
[vk::binding(2, 0)] Texture2D<float4> bloomTex;
// Premultiplied cloud colour and 1 - transmittance from cloud_march.slang; read only while params.z is set.
[vk::binding(6, 0)] Texture2D<float4> cloudTex;

// The loaded colour table, or a texel that nothing reads.
[vk::binding(7, 0)] Texture3D<float4> colorLut;

struct ToneTable : IColorLut
{
    float3 texel(int3 at)
    {
        return colorLut.Load(int4(at, 0)).rgb;
    }
};

// display.y of a debug view, whose values pass as they are.
static const uint DISPLAY_PLAIN = 2u;

struct TonemapUniforms
{
    // x: bloom strength, y: how much the colour table grades, z: 1 composites clouds, w: 1 encodes sRGB (web).
    float4 params;
    // x: TONEMAPPER_*; y: 1 dithers, 2 only encodes; z: the table's colours a side or 0; w: an HDR peak in paper whites as float bits or 0.
    uint4 display;
};
[vk::binding(3, 0)] ConstantBuffer<TonemapUniforms> tonemapUniforms;

// [adapted EV, target EV] from cs_reduce_exposure, the one exposure source (bloom reads it too).
[vk::binding(5, 0)] StructuredBuffer<float> exposureState;

// Returned directly: a copy into a local struct makes Slang emit FullscreenVsOut with two @location(0), which Tint rejects.
[shader("vertex")]
FullscreenVsOut vs_main(uint vid : SV_VertexID)
{
    return fullscreen_vs(vid);
}

[shader("fragment")]
float4 fs_main(FullscreenVsOut In) : SV_Target
{
    float3 hdr = hdrTex.Sample(hdrSampler, In.uv).rgb;
    float3 bloom = bloomTex.Sample(hdrSampler, In.uv).rgb;
    float exposure = exposure_scale(exposureState[0]);
    float4 cloud = float4(0.0);
    if (tonemapUniforms.params.z > 0.5)
        cloud = cloudTex.Sample(hdrSampler, In.uv);
    // Premultiplied-over in linear HDR, before exposure and the tonemap, so sky and geometry get the same composite.
    float transmittance = 1.0 - cloud.a;
    // Every tonemapper is flat long before 1e4, and capping there keeps ACES's x*x terms off Inf/Inf = NaN.
    float3 scene = min((cloud.rgb + hdr * transmittance) * exposure
                       + bloom * tonemapUniforms.params.x, float3(1e4));
    bool plain = tonemapUniforms.display.y == DISPLAY_PLAIN;
    float3 mapped = hdr;
    if (!plain)
    {
        ToneTable table;
        mapped = apply_tonemapper(tonemapUniforms.display.x, scene);
        mapped = graded(table, int(tonemapUniforms.display.z), tonemapUniforms.params.y, mapped);
    }
    float peak = asfloat(tonemapUniforms.display.w);
    // Sixteen bits a channel show no bands, so nothing is dithered.
    if (peak > 0.0)
        return float4(linear_to_srgb(plain ? mapped : hdr_highlights(mapped, peak)), 1.0);
    uint2 pixel = uint2(In.svPosition.xy);
    bool dither = tonemapUniforms.display.y == 1u;

    // WebGPU canvases have no sRGB surface format, so the web encodes here (docs/shaders.md#color-space).
    if (tonemapUniforms.params.w > 0.5)
        return float4(encode_display(mapped, pixel, dither), 1.0);
    // An sRGB target encodes what it is given, so the dithered code goes back to linear for it.
    if (dither)
        return float4(srgb_to_linear(encode_display(mapped, pixel, true)), 1.0);
    return float4(mapped, 1.0);
}
