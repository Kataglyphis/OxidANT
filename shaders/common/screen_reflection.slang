import fullscreen;
import scene_depth;

// What a mirror shows of the picture itself: a ray walked over a pyramid of the nearest depths, and what a hit counts.

// How thick what stands in the picture is taken to be, as a share of its distance: the depth shows its front alone.
static const float SSR_THICKNESS = 0.03;
// What rises less than this share of its distance over a mirror's plane is the mirror itself.
static const float SSR_OWN_SURFACE = 0.002;
// How far past a texel's border the next one is looked up, in pixels: more than the pixels' coordinates round by.
static const float SSR_NUDGE = 0.01;
// A ray that drifts less than this off a side of the picture runs along it; what is left is rounding.
static const float SSR_DRIFT = 1e-5;
// Enough to cross a picture of 4K pixels; a ray that hides behind something wide for longer finds nothing.
static const int SSR_STEPS = 96;
// Stands for a way that never ends, in pixels.
static const float SSR_ENDLESS = 1e9;
// The share of the picture's width and height over which a reflection fades out before its edge.
static const float SSR_EDGE = 0.1;
// The last share of the roughness limit, over which the reflections give way to the sky's.
static const float SSR_ROUGHNESS_FADE = 0.25;
// A face counts whole from this cosine back to the mirror on; the picture never shows the side of one turned away.
static const float SSR_FACING = 0.2;
// A level's blur, in pixels, over the width that holds half of a lobe's light, whose angle is twice its alpha.
static const float SSR_LOBE = 3.4;

// A mirrored ray over the picture, `start` + `step` * t up to t = `reach`: straight in pixels and in depth.
struct SsrRay
{
    float3 start;
    float3 step; // a pixel along the side it crosses faster
    float reach; // 0 for a ray that stays in its pixel
};

struct SsrHit
{
    float3 place; // pixels, and the ray's depth
    float share;  // 0 without a hit, below 1 where the ray came by behind what it met
};

// The picture's depths: a texel of level n holds the nearest of 2^n pixels a side, level 0 the depths themselves.
interface ISsrDepths
{
    float nearest(int2 texel, int level);
};

// A level's texels; the last one of an odd side holds what is left over.
int2 ssr_level_size(int2 size, int level)
{
    return max(size >> level, int2(1, 1));
}

// The last texel of the level below that lies under `texel`; the first is twice it.
int2 ssr_last_source(int2 texel, int2 size, int2 source)
{
    int2 last = min(texel * 2 + 1, source - 1);
    return int2(texel.x + 1 >= size.x ? source.x - 1 : last.x, texel.y + 1 >= size.y ? source.y - 1 : last.y);
}

// The texel of `level` a place in the picture falls into, looked up a nudge along the ray.
int2 ssr_texel(SsrRay ray, float t, int2 size, int level)
{
    float2 at = ray.start.xy + ray.step.xy * t + SSR_NUDGE * sign(ray.step.xy);
    int2 pixel = clamp(int2(floor(at)), int2(0, 0), size - 1);
    return min(pixel >> level, ssr_level_size(size, level) - 1);
}

// How far along one side of the picture the way from `start` is to `border`.
float ssr_way(float border, float start, float step)
{
    return step == 0.0 ? SSR_ENDLESS : (border - start) / step;
}

// The ray from the clip position `from` along `way`, its direction in clip space, over a picture of `size` pixels.
SsrRay ssr_ray(float4 from, float4 way, int2 size)
{
    float2 pixels = float2(size);
    float3 ndc = from.xyz / from.w;
    float2 uv = fullscreen_ndc_to_uv(ndc.xy);
    // Where the projected point sets off to, times its w: its picture is a straight line.
    float3 off = way.xyz - ndc * way.w;
    float2 across = (fullscreen_ndc_to_uv(ndc.xy + off.xy) - uv) * pixels;
    float widest = max(abs(across.x), abs(across.y));
    SsrRay ray;
    ray.start = float3(uv * pixels, ndc.z);
    ray.step = float3(0.0, 0.0, 0.0);
    ray.reach = 0.0;
    // Straight to or from the eye.
    if (widest <= 1e-4 * length(way)) return ray;
    across = select(abs(across) < SSR_DRIFT * widest, float2(0.0, 0.0), across);
    ray.step = float3(across, off.z) / widest;
    float reach = min(ssr_way(ray.step.x > 0.0 ? pixels.x : 0.0, ray.start.x, ray.step.x),
        ssr_way(ray.step.y > 0.0 ? pixels.y : 0.0, ray.start.y, ray.step.y));
    // To the near plane, or to where the ray vanishes in the distance.
    if (ray.step.z > 0.0) reach = min(reach, (NEAR_DEPTH - ray.start.z) / ray.step.z);
    if (way.w > 0.0) reach = min(reach, widest / way.w);
    ray.reach = max(reach, 0.0);
    return ray;
}

// How far along the ray it leaves a texel of `level`; the last one reaches to the picture's border.
float ssr_leaves(SsrRay ray, int2 texel, int2 size, int level)
{
    int2 count = ssr_level_size(size, level);
    int2 low = texel << level;
    int2 high = int2(texel.x + 1 >= count.x ? size.x : low.x + (1 << level), texel.y + 1 >= count.y ? size.y : low.y + (1 << level));
    return min(ssr_way(float(ray.step.x > 0.0 ? high.x : low.x), ray.start.x, ray.step.x),
        ssr_way(float(ray.step.y > 0.0 ? high.y : low.y), ray.start.y, ray.step.y));
}

// The mirror's plane for ssr_rise, from the world to clip space.
float4 ssr_plane(float4x4 inv_view_proj, float3 position, float3 n)
{
    return mul(float4(n, -dot(n, position)), inv_view_proj);
}

// How high a pixel's surface stands over that plane, as a share of its distance.
float ssr_rise(float4 plane, float2 uv, float depth)
{
    return dot(plane, float4(fullscreen_uv_to_ndc(uv), depth, 1.0));
}

// The depth of what stands SSR_THICKNESS behind a depth; `infinity` is the depth of infinity.
float ssr_back(float depth, float infinity)
{
    return infinity + (depth - infinity) / (1.0 + SSR_THICKNESS);
}

// Walks `ray` over the picture by the largest texels it passes before, down to the first pixel whose surface it meets.
SsrHit ssr_march<T : ISsrDepths>(T depths, int2 size, int levels, SsrRay ray, float4 plane, float infinity, int steps)
{
    SsrHit hit;
    hit.place = ray.start;
    hit.share = 0.0;
    int level = 0;
    // The mirror fills the pixel the ray sets off from.
    float t = ssr_leaves(ray, ssr_texel(ray, 0.0, size, 0), size, 0);
    for (int i = 0; i < steps && t < ray.reach; i++)
    {
        int2 texel = ssr_texel(ray, t, size, level);
        float next = max(min(ssr_leaves(ray, texel, size, level), ray.reach), t);
        float enters = ray.start.z + ray.step.z * t;
        float leaves = ray.start.z + ray.step.z * next;
        float nearest = depths.nearest(texel, level);
        if (min(enters, leaves) > nearest)
        {
            t = next;
            level = min(level + 1, levels - 1);
            continue;
        }
        // Where the ray falls to the texel's nearest depth, before which nothing in it stands.
        float falls = enters > nearest ? clamp((nearest - ray.start.z) / ray.step.z, t, next) : t;
        if (level > 0)
        {
            t = falls;
            level--;
            continue;
        }
        float back = ssr_back(nearest, infinity);
        float met = min(max(enters, leaves), nearest);
        float2 uv = (float2(texel) + 0.5) / float2(size);
        if (nearest > FAR_DEPTH && met > back && ssr_rise(plane, uv, nearest) > SSR_OWN_SURFACE)
        {
            hit.place = ray.start + ray.step * falls;
            // Up to half the thickness behind the front, pixels alone may have come between; past it the hit thins out.
            hit.share = saturate(2.0 * (met - back) / (nearest - back));
            return hit;
        }
        t = next;
    }
    return hit;
}

// How far a reflection of this roughness is the picture's rather than the sky's.
float ssr_roughness_share(float roughness, float limit)
{
    return saturate((limit - roughness) / max(SSR_ROUGHNESS_FADE * limit, 1e-4));
}

// A hit's share by its place in the picture and by `facing`, the cosine of its normal to the way back to the mirror.
float ssr_hit_share(float2 uv, float facing)
{
    float2 inside = saturate(min(uv, 1.0 - uv) / SSR_EDGE);
    return inside.x * inside.y * saturate(facing / SSR_FACING);
}

// The lit picture's level that blurs as a lobe does which meets a surface `run` away, a pixel being `pixel` wide there.
float ssr_level(float roughness, float run, float pixel)
{
    return log2(max(SSR_LOBE * roughness * roughness * run / max(pixel, 1e-6), 1.0));
}
