// The display transforms both renderers' post passes pick from, and the dither after their sRGB encode.

import aces;

// The editor's order, as TonemapUniforms and PushConstantPost carry it; any other value draws ACES.
static const uint TONEMAPPER_ACES = 0u;
static const uint TONEMAPPER_PBR_NEUTRAL = 1u;
static const uint TONEMAPPER_AGX = 2u;

// Khronos PBR Neutral: 0.8 less the toe's 0.04, and how far a compressed highlight desaturates.
static const float NEUTRAL_START_COMPRESSION = 0.76;
static const float NEUTRAL_DESATURATION = 0.15;

// AgX's log2 window around middle grey, in stops.
static const float AGX_MIN_EV = -12.47393;
static const float AGX_MAX_EV = 4.026069;

// Khronos PBR Neutral (2024): a base colour lit by unit white light shows unchanged below the compression.
float3 pbr_neutral_tonemap(float3 radiance)
{
    float3 color = max(radiance, float3(0.0));
    float low = min(color.r, min(color.g, color.b));
    float offset = low < 0.08 ? low - 6.25 * low * low : 0.04;
    color -= offset;
    float peak = max(color.r, max(color.g, color.b));
    if (peak < NEUTRAL_START_COMPRESSION)
        return color;
    float d = 1.0 - NEUTRAL_START_COMPRESSION;
    float new_peak = 1.0 - d * d / (peak + d - NEUTRAL_START_COMPRESSION);
    color *= new_peak / peak;
    float g = 1.0 - 1.0 / (NEUTRAL_DESATURATION * (peak - new_peak) + 1.0);
    return lerp(color, float3(new_peak), g);
}

// Troy Sobotka's AgX with its default look, the sigmoid as Wrensch's sixth-order fit; linear display out.
float3 agx_tonemap(float3 radiance)
{
    float3 inset = float3(
        0.842479062 * radiance.r + 0.0784336 * radiance.g + 0.0792237451 * radiance.b,
        0.0423282423 * radiance.r + 0.878468637 * radiance.g + 0.0791661275 * radiance.b,
        0.0423756549 * radiance.r + 0.0784336 * radiance.g + 0.879142974 * radiance.b);
    // The floor keeps log2 off zero and negatives; the window clamps it to AGX_MIN_EV anyway.
    float3 ev = clamp(log2(max(inset, float3(1e-10))), float3(AGX_MIN_EV), float3(AGX_MAX_EV));
    float3 x = (ev - AGX_MIN_EV) / (AGX_MAX_EV - AGX_MIN_EV);
    float3 curve = x * (x * (x * (x * (x * (15.5 * x - 40.14) + 31.96) - 6.868) + 0.4298) + 0.1191) - 0.00232;
    float3 outset = float3(
        1.19687901 * curve.r - 0.0980208811 * curve.g - 0.0990297441 * curve.b,
        -0.0528968518 * curve.r + 1.15190313 * curve.g - 0.0989611768 * curve.b,
        -0.0529716355 * curve.r - 0.0980434501 * curve.g + 1.15107367 * curve.b);
    // The curve's output is display-encoded for a 2.2 gamma display, which the sRGB encode after it restores.
    return clamp(pow(max(outset, float3(0.0)), float3(2.2)), float3(0.0), float3(1.0));
}

// The linear display colour `tonemapper` shows for a radiance.
float3 apply_tonemapper(uint tonemapper, float3 radiance)
{
    if (tonemapper == TONEMAPPER_PBR_NEUTRAL)
        return pbr_neutral_tonemap(radiance);
    if (tonemapper == TONEMAPPER_AGX)
        return agx_tonemap(radiance);
    return aces_tonemap(radiance);
}

// An 8x8 Bayer threshold, centred: every aligned tile sums to zero, and |offset| < 1/2 keeps an exact code exact.
float dither_offset(uint2 pixel)
{
    uint y = pixel.y & 7u;
    uint v = (pixel.x & 7u) ^ y;
    uint rank = ((v & 1u) << 5) | ((y & 1u) << 4) | ((v & 2u) << 2) | ((y & 2u) << 1) | ((v & 4u) >> 1) | ((y & 4u) >> 2);
    return (float(rank) + 0.5) / 64.0 - 0.5;
}

// The sRGB encode; a dithered one rounds to a whole code here, since a target truncating through fp16 writes one low.
float3 encode_display(float3 display, uint2 pixel, bool dither)
{
    float3 encoded = linear_to_srgb(display);
    if (dither)
    {
        encoded += dither_offset(pixel) / 255.0;
        encoded = floor(encoded * 255.0 + 0.5) / 255.0;
    }
    return encoded;
}

// linear_to_srgb's inverse, for a target whose format encodes the shader's output again.
float3 srgb_to_linear(float3 encoded)
{
    float3 low = encoded / 12.92;
    float3 high = pow((max(encoded, float3(0.0)) + 0.055) / 1.055, float3(2.4));
    return select(encoded < float3(0.04045), low, high);
}
