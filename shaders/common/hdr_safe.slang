// The clamp every write to an RGBA16F HDR target ends in, on both renderers.

// Below fp16's 65504: a larger radiance stores as +Inf, and ACES turns Inf into NaN.
static const float HDR_MAX = 65000.0;

// WGSL may assume floats are finite, so a NaN is found by its bits; clamp then caps +Inf.
float3 hdr_safe(float3 radiance)
{
    bool3 nan = (asuint(radiance) & 0x7FFFFFFFu) > 0x7F800000u;
    return clamp(select(nan, float3(0.0), radiance), float3(0.0), float3(HDR_MAX));
}

// The path tracer's firefly clamp: a sample brighter than `limit` keeps its colour and drops to it; 0 turns it off. What it
// cuts is missing from the mean, so a reference picture does without.
float3 clamp_sample(float3 radiance, float limit)
{
    float peak = max(radiance.r, max(radiance.g, radiance.b));
    return limit > 0.0 && peak > limit ? radiance * (limit / peak) : radiance;
}

// False for NaN and both infinities, read from the exponent bits for the same reason; x == x may fold to true.
bool is_finite(float x)
{
    return (asuint(x) & 0x7F800000u) != 0x7F800000u;
}
