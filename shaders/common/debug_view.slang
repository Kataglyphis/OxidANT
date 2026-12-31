import tonemappers;
// Callers build surface_lighting.slang's SurfacePoint.
__exported import surface_lighting;

// The debug views both renderers draw in place of the lit picture; the display shows them without any effect.

// kataglyphis_render_core::debug_view::DebugView's values.
static const uint DEBUG_VIEW_OFF = 0u;
static const uint DEBUG_VIEW_BASE_COLOR = 1u;
static const uint DEBUG_VIEW_NORMAL = 2u;
static const uint DEBUG_VIEW_ROUGHNESS = 3u;
static const uint DEBUG_VIEW_METALLIC = 4u;
static const uint DEBUG_VIEW_EMISSIVE = 5u;
static const uint DEBUG_VIEW_OCCLUSION = 6u;
static const uint DEBUG_VIEW_DIELECTRIC_REFLECTANCE = 7u;
static const uint DEBUG_VIEW_DEPTH = 8u;
static const uint DEBUG_VIEW_SHADOW_CASCADES = 9u;
static const uint DEBUG_VIEW_WIREFRAME = 10u;

// The codes a wireframe's faces and edges show as.
static const float3 DEBUG_WIRE_FACE = float3(0.125, 0.125, 0.125);
static const float3 DEBUG_WIRE_EDGE = float3(0.25, 1.0, 0.75);

// The linear colour that the display's sRGB encode turns into the code value: a share of 0.5 shows as 128.
float3 debug_code(float3 value)
{
    return srgb_to_linear(saturate(value));
}

// How near a surface is: 1 at the eye, 0 at reach and past it.
float debug_nearness(float viewDepth, float reach)
{
    return saturate(1.0 - viewDepth / max(reach, 1e-6));
}

// The code of a cascade: red, green and blue from the finest on, grey for -1, where no map covers the point.
float3 debug_cascade_code(int cascade)
{
    if (cascade == 0) return float3(1.0, 0.25, 0.25);
    if (cascade == 1) return float3(0.25, 1.0, 0.25);
    if (cascade == 2) return float3(0.25, 0.25, 1.0);
    return float3(0.5, 0.5, 0.5);
}

// The linear colour view shows of a surface: a colour as light, any other value as the code it is read off by.
float3 debug_view_color(uint view, SurfacePoint s, float viewDepth, float reach, int cascade)
{
    if (view == DEBUG_VIEW_BASE_COLOR) return saturate(s.albedo);
    if (view == DEBUG_VIEW_EMISSIVE) return saturate(s.emissive);
    if (view == DEBUG_VIEW_DIELECTRIC_REFLECTANCE) return saturate(s.dielectric.rgb);
    if (view == DEBUG_VIEW_NORMAL) return debug_code(s.n * 0.5 + 0.5);
    if (view == DEBUG_VIEW_ROUGHNESS) return debug_code(float3(s.roughness));
    // An unlit surface's G-buffer texel holds -1 here, which shows as 0.
    if (view == DEBUG_VIEW_METALLIC) return debug_code(float3(s.metallic));
    if (view == DEBUG_VIEW_OCCLUSION) return debug_code(float3(s.occlusion));
    if (view == DEBUG_VIEW_DEPTH) return debug_code(float3(debug_nearness(viewDepth, reach)));
    if (view == DEBUG_VIEW_SHADOW_CASCADES) return debug_code(debug_cascade_code(cascade));
    return debug_code(DEBUG_WIRE_FACE);
}
