// The path tracer's denoiser, one for both renderers: spatiotemporal variance-guided filtering (Schied et al. 2017).

import fullscreen;
import hdr_safe;
import scene_depth;

// The filter's passes; each reaches twice as far as the last.
static const uint DENOISE_PASSES = 5u;
// The samples a pixel keeps of the views before at most, and the new ones after which it has forgotten them.
static const float DENOISE_KEPT = 64.0;
static const float DENOISE_FORGOTTEN = 512.0;
// Below as many samples a pixel's own spread says too little, so its neighbours' counts as well.
static const float DENOISE_TRUSTED = 16.0;
// Standard deviations that two pixels' light may lie apart and still be one noise.
static const float DENOISE_REACH = 3.0;
// How far off a pixel's plane its surface goes on, as a share of its distance.
static const float DENOISE_PLANE = 0.01;
// The least a surface is taken to reflect, so that its light can be told apart from it.
static const float DENOISE_LEAST = 0.02;

// What a pixel shows, and where.
struct DenoiseSurface
{
    float3 position;
    float3 normal;
    // From the eye along its axis.
    float distance;
    bool hit;
    // 1 where all of the pixel shows this surface, 0 where a tenth of its samples or more met something else.
    float whole;
};

// The light that arrives at a pixel's surface, how much that mean varies, and the samples in it.
struct DenoiseLight
{
    float3 light;
    float variance;
    float samples;
};

// Beside the path tracer's mean: the first hits' albedo and normals over its samples, in w the light squared and as it is.
struct DenoiseGuide
{
    float4 albedo;
    float4 normal;
};

// What every pass reads: render_core::denoise::DenoiseUniforms.
struct DenoiseFrame
{
    uint4 size;                   // width, height, the samples in the mean, the filter pass's step, 0 to settle
    float4x4 clip_to_world;
    float4x4 last_world_to_clip;  // the view the last pictures were drawn from
    float4x4 last_clip_to_world;
    uint4 last;                   // x: 1 when the last pictures show the same scene under the same light
};

interface IDenoiseLights
{
    DenoiseLight light(int2 pixel);
}

interface IDenoiseTexels : IDenoiseLights
{
    int2 size();
    DenoiseSurface surface(int2 pixel);
}

// The surface a pixel at `ndc` shows at `depth`; FAR_DEPTH holds none.
DenoiseSurface denoise_surface(float4x4 clip_to_world, float2 ndc, float depth, float3 normal)
{
    float4 at = mul(clip_to_world, float4(ndc, depth, 1.0));
    DenoiseSurface o;
    o.position = at.xyz / at.w;
    o.normal = normal;
    o.distance = 1.0 / at.w;
    o.hit = depth != FAR_DEPTH;
    o.whole = 1.0;
    return o;
}

// Where a view of `size` pixels saw `position`, in pixels from its corner; far outside it when that lies behind the eye.
float2 denoise_place(float4x4 world_to_clip, float3 position, float2 size)
{
    float4 clip = mul(world_to_clip, float4(position, 1.0));
    return clip.w > 0.0 ? fullscreen_ndc_to_uv(clip.xy / clip.w) * size : float2(-1e6);
}

// The light and its deviation in four halves; `f32tof16` would ask a Vulkan device for 16-bit types.
uint2 denoise_pack_light(DenoiseLight light)
{
    float4 held = min(float4(light.light, sqrt(light.variance)), HDR_MAX);
    return uint2(packHalf2x16(held.xy), packHalf2x16(held.zw));
}

DenoiseLight denoise_unpack_light(uint2 words)
{
    DenoiseLight o;
    float2 blue_and_deviation = unpackHalf2x16ToFloat(words.y);
    o.light = float3(unpackHalf2x16ToFloat(words.x), blue_and_deviation.x);
    float deviation = blue_and_deviation.y;
    o.variance = deviation * deviation;
    o.samples = 0.0;
    return o;
}

// A unit normal on an octahedron, 12 bits each way, with a count of up to 255 samples.
uint denoise_pack_normal(float3 normal, float samples)
{
    float3 n = normal / max(abs(normal.x) + abs(normal.y) + abs(normal.z), 1e-6);
    float2 folded = (1.0 - abs(n.yx)) * float2(n.x < 0.0 ? -1.0 : 1.0, n.y < 0.0 ? -1.0 : 1.0);
    uint2 at = uint2(round((n.z < 0.0 ? folded : n.xy) * 2047.0 + 2047.0));
    return at.x | (at.y << 12) | (uint(min(samples, 255.0)) << 24);
}

// xyz: the normal, w: the samples.
float4 denoise_unpack_normal(uint word)
{
    float2 at = float2(float(word & 0xfffu), float((word >> 12) & 0xfffu)) / 2047.0 - 1.0;
    float3 n = float3(at, 1.0 - abs(at.x) - abs(at.y));
    float under = max(-n.z, 0.0);
    n.xy += float2(n.x < 0.0 ? under : -under, n.y < 0.0 ? under : -under);
    return float4(normalize(n), float(word >> 24));
}

DenoiseLight denoise_dark()
{
    DenoiseLight o;
    o.light = float3(0.0);
    o.variance = 0.0;
    o.samples = 0.0;
    return o;
}

float denoise_luma(float3 light)
{
    return dot(light, float3(0.2126, 0.7152, 0.0722));
}

// What a surface makes of the light, and 1 where the picture shows fog instead: it keeps the filter off a texture's detail.
float3 denoise_albedo(float3 albedo, float metallic, float3 reflectance, float3 fog_left)
{
    return lerp(float3(1.0), clamp(albedo * (1.0 - metallic) + reflectance, DENOISE_LEAST, 1.0), fog_left);
}

// The light that makes a surface of `albedo` look like this.
float3 denoise_light(float3 radiance, float3 albedo)
{
    return radiance / max(albedo, DENOISE_LEAST);
}

DenoiseGuide denoise_no_guide()
{
    DenoiseGuide o;
    o.albedo = float4(0.0);
    o.normal = float4(0.0);
    return o;
}

// `sum` with one more sample, which brought `radiance` from a surface of `albedo` and `normal`.
DenoiseGuide denoise_added(DenoiseGuide sum, float3 radiance, float3 albedo, float3 normal)
{
    float luma = denoise_luma(denoise_light(radiance, albedo));
    sum.albedo += float4(albedo, luma * luma);
    sum.normal += float4(normal, luma);
    return sum;
}

// The mean over the `held` samples of `mean` and the `added` ones of `sum`.
DenoiseGuide denoise_averaged(DenoiseGuide mean, float held, DenoiseGuide sum, float added)
{
    if (held > 0.0)
    {
        sum.albedo += mean.albedo * held;
        sum.normal += mean.normal * held;
    }
    sum.albedo /= held + added;
    sum.normal /= held + added;
    return sum;
}

// What a pixel whose mean and depth are `traced` shows of its filtered light; the sky was never filtered.
float3 denoise_shown(float4 traced, float3 albedo, float3 light)
{
    return traced.a == FAR_DEPTH ? traced.rgb : light * max(albedo, DENOISE_LEAST);
}

// The variance of a mean over `samples` samples from the mean of their light and of its square.
float denoise_mean_variance(float2 moments, float samples)
{
    return max(moments.y - moments.x * moments.x, 0.0) / max(samples, 1.0);
}

// Whether a surface through `position` goes on through `centre`, which the eye sees at `distance`.
bool denoise_on_plane(float3 centre, float3 position, float3 normal, float distance)
{
    return abs(dot(normal, centre - position)) <= DENOISE_PLANE * distance;
}

// DenoiseSurface::whole from the mean of the samples' normals, which are 0 where they missed the surface.
float denoise_whole(float3 mean_normal)
{
    return saturate(10.0 * length(mean_normal) - 9.0);
}

// How surely `b` goes on with the surface of `a`: along its plane, facing the same way.
float denoise_same_surface(DenoiseSurface a, DenoiseSurface b)
{
    if (!a.hit || !b.hit)
        return 0.0;
    float facing = saturate(dot(a.normal, b.normal));
    float off = abs(dot(a.normal, b.position - a.position)) / (DENOISE_PLANE * a.distance);
    return pow(facing, 64.0) * exp(-off);
}

// How surely two pixels' light differs by noise alone.
float denoise_same_light(float a, float b, float variance)
{
    return exp(-abs(a - b) / (DENOISE_REACH * sqrt(variance) + 1e-5));
}

// The new mean with what the views before knew, `most` samples of it, which counts less and less as new samples come.
DenoiseLight denoise_joined(DenoiseLight now, DenoiseLight before, float most = DENOISE_KEPT)
{
    float kept = min(before.samples, most) * saturate(1.0 - now.samples / DENOISE_FORGOTTEN);
    float share = now.samples / max(now.samples + kept, 1.0);
    DenoiseLight o;
    o.light = lerp(before.light, now.light, share);
    o.variance = share * share * now.variance + (1.0 - share) * (1.0 - share) * before.variance;
    o.samples = now.samples + kept;
    return o;
}

// The light the last view had between its texels at `place`, in pixels from its corner, where they show this surface.
DenoiseLight denoise_before<T : IDenoiseTexels>(T last, float2 place, DenoiseSurface now)
{
    DenoiseLight o = denoise_dark();
    float2 at = place - 0.5;
    int2 first = int2(floor(at));
    float2 part = at - floor(at);
    float total = 0.0;
    for (int i = 0; i < 4; i++)
    {
        int2 step = int2(i & 1, i >> 1);
        int2 pixel = first + step;
        if (any(pixel < 0) || any(pixel >= last.size()))
            continue;
        float weight = (step.x == 1 ? part.x : 1.0 - part.x) * (step.y == 1 ? part.y : 1.0 - part.y);
        weight *= denoise_same_surface(now, last.surface(pixel));
        DenoiseLight tap = last.light(pixel);
        o.light += tap.light * weight;
        o.variance += tap.variance * weight;
        o.samples += tap.samples * weight;
        total += weight;
    }
    // A sliver of the surface says nothing.
    if (total < 0.1)
        return denoise_dark();
    o.light /= total;
    o.variance /= total;
    // Not divided: half a surface vouches for half as many samples.
    return o;
}

// How much the light varies over the surface around a pixel.
float denoise_spread<T : IDenoiseTexels>(T texels, int2 pixel)
{
    DenoiseSurface centre = texels.surface(pixel);
    float2 moments = float2(0.0);
    float total = 0.0;
    for (int i = 0; i < 25; i++)
    {
        int2 tap = pixel + int2(i % 5, i / 5) - 2;
        if (any(tap < 0) || any(tap >= texels.size()))
            continue;
        DenoiseSurface there = texels.surface(tap);
        float weight = denoise_same_surface(centre, there) * there.whole;
        float luma = denoise_luma(texels.light(tap).light);
        moments += float2(luma, luma * luma) * weight;
        total += weight;
    }
    moments /= max(total, 1.0);
    return max(moments.y - moments.x * moments.x, 0.0);
}

// The pixel's variance with its neighbours', as one pixel's own estimate is noise too.
float denoise_steadied<T : IDenoiseTexels>(T texels, int2 pixel)
{
    float sum = 0.0;
    float total = 0.0;
    for (int i = 0; i < 9; i++)
    {
        int2 step = int2(i % 3, i / 3) - 1;
        int2 tap = pixel + step;
        if (any(tap < 0) || any(tap >= texels.size()))
            continue;
        float weight = (step.x == 0 ? 2.0 : 1.0) * (step.y == 0 ? 2.0 : 1.0);
        sum += texels.light(tap).variance * weight;
        total += weight;
    }
    return sum / total;
}

// One pass of the filter: 25 pixels `step` apart, each as far as it shows the same surface under the same light.
DenoiseLight denoise_filtered<T : IDenoiseTexels>(T texels, int2 pixel, int step)
{
    DenoiseSurface surface = texels.surface(pixel);
    DenoiseLight centre = texels.light(pixel);
    if (!surface.hit)
        return centre;
    float variance = denoise_steadied(texels, pixel);
    float luma = denoise_luma(centre.light);
    float3 light = float3(0.0);
    float spread = 0.0;
    float total = 0.0;
    for (int i = 0; i < 25; i++)
    {
        int2 off = int2(i % 5, i / 5) - 2;
        int2 tap = pixel + off * step;
        if (any(tap < 0) || any(tap >= texels.size()))
            continue;
        DenoiseLight there = texels.light(tap);
        // Shares of 6, 4 and 1 of a cubic spline, each way.
        int2 far = abs(off);
        float weight = (far.x == 0 ? 6.0 : (far.x == 1 ? 4.0 : 1.0)) * (far.y == 0 ? 6.0 : (far.y == 1 ? 4.0 : 1.0));
        if (any(off != 0))
        {
            DenoiseSurface around = texels.surface(tap);
            weight *= denoise_same_surface(surface, around) * around.whole
                      * denoise_same_light(luma, denoise_luma(there.light), variance);
        }
        light += there.light * weight;
        spread += there.variance * weight * weight;
        total += weight;
    }
    DenoiseLight o;
    o.light = light / total;
    o.variance = spread / (total * total);
    o.samples = centre.samples;
    return o;
}

// The filtered light, drawn back to the pixel's own at an edge: not whole, or further off around it than noise explains.
DenoiseLight denoise_settled<F : IDenoiseTexels, O : IDenoiseLights>(F filtered, O own, int2 pixel)
{
    DenoiseLight o = filtered.light(pixel);
    DenoiseSurface surface = filtered.surface(pixel);
    if (!surface.hit)
        return o;
    float apart = 0.0;
    float noise = 0.0;
    for (int i = 0; i < 9; i++)
    {
        int2 tap = pixel + int2(i % 3, i / 3) - 1;
        if (any(tap < 0) || any(tap >= filtered.size()))
            continue;
        DenoiseSurface around = filtered.surface(tap);
        float weight = denoise_same_surface(surface, around) * around.whole;
        DenoiseLight found = own.light(tap);
        float off = denoise_luma(abs(found.light - filtered.light(tap).light));
        apart += off * off * weight;
        noise += found.variance * weight;
    }
    DenoiseLight found = own.light(pixel);
    float sure = max(1.0 - surface.whole, saturate(1.0 - noise / max(apart, 1e-12)));
    // One sample tells neither.
    o.light = lerp(o.light, found.light, sure * (1.0 - 1.0 / max(found.samples, 1.0)));
    return o;
}

// A pixel's young mean, its light's mean and squares' mean in `moments`, steadied by its neighbours and by the last view.
DenoiseLight denoise_begun<N : IDenoiseTexels, L : IDenoiseTexels>(N now, int2 pixel, float2 moments, L last, float2 place,
    bool has_last, float most = DENOISE_KEPT)
{
    DenoiseLight o = now.light(pixel);
    DenoiseSurface surface = now.surface(pixel);
    if (!surface.hit)
        return o;
    o.variance = denoise_mean_variance(moments, o.samples);
    if (o.samples < DENOISE_TRUSTED)
        o.variance = max(o.variance, denoise_spread(now, pixel));
    if (!has_last)
        return o;
    return denoise_joined(o, denoise_before(last, place, surface), most);
}
