import constants;
import contact_shadow;
import fullscreen;
import gtao;
import scene_depth;

// Both renderers' half-size image: ambient occlusion, nearness, the sun past contact shadows, whether the surface faces it.

struct SsaoUniforms
{
    float4x4 proj;
    float4x4 inv_proj;
    float4 params; // x: how far away an occluder still hides the sky, in view space; yzw: unused
    float4 sun;    // xyz: towards the sun in view space, w: how far off a contact shadow's caster may stand, 0 without them
};
[vk::binding(0, 0)] DepthTexture2D depthTex;
[vk::binding(1, 0)] ConstantBuffer<SsaoUniforms> u;
[vk::binding(2, 0)] Texture2D<float4> aoTex;

// The most of the image's height an occluder is looked for in, or a close-up's steps would skip over thin ones.
static const float MAX_REACH = 0.5;

bool outside(int2 texel, int2 size)
{
    return any(texel < int2(0)) || any(texel >= size);
}

int2 depth_size()
{
    uint w, h;
    depthTex.GetDimensions(w, h);
    return int2(int(w), int(h));
}

float load_depth(int2 texel)
{
    return depthTex.Load(int3(texel, 0));
}

float depth_or_none(int2 texel, int2 size)
{
    return outside(texel, size) ? GTAO_NO_TEXEL : load_depth(texel);
}

float depth_slope(int2 texel, int2 step, int2 size, float depth, float tolerance)
{
    float2 before = float2(depth_or_none(texel - step, size), depth_or_none(texel - 2 * step, size));
    float2 after = float2(depth_or_none(texel + step, size), depth_or_none(texel + 2 * step, size));
    return gtao_slope(before, depth, after, tolerance);
}

// The view-space position at a texel's centre.
float3 view_pos_at(int2 texel, int2 size, float depth)
{
    float2 uv = (float2(texel) + 0.5) / float2(size);
    float4 v = mul(u.inv_proj, float4(fullscreen_uv_to_ndc(uv), depth, 1.0));
    return v.xyz / v.w;
}

float3 surface_normal(int2 texel, int2 size, float depth, float nearness, float3 p)
{
    int2 right = int2(1, 0);
    int2 down = int2(0, 1);
    float tolerance = GTAO_SURFACE_TOLERANCE * nearness;
    float3 across = view_pos_at(texel + right, size, depth + depth_slope(texel, right, size, depth, tolerance)) - p;
    float3 along = view_pos_at(texel + down, size, depth + depth_slope(texel, down, size, depth, tolerance)) - p;
    float3 n = normalize(cross(across, along));
    // Towards the eye, whichever way the target's rows run.
    return dot(n, p) > 0.0 ? -n : n;
}

// What the depth shows from `p`, the surface at `texel` with the normal `n`, in the direction `along`, one pixel long.
struct DepthSide : IGtaoSide
{
    int2 texel;
    int2 size;
    float2 along;
    float3 p;
    float3 n;
    float3 v;

    float4 rise(float distance)
    {
        int2 other = int2(floor(float2(texel) + 0.5 + along * distance));
        if (outside(other, size)) return GTAO_SKY;
        float depth = load_depth(other);
        // The sky hides nothing, and a projection without a far plane has no position for it.
        if (depth <= FAR_DEPTH) return GTAO_SKY;
        return gtao_rise(view_pos_at(other, size, depth) - p, n, v, u.params.x);
    }
};

// The walk from `start` to `start + walk` in view space, over the depth.
struct ContactWalk : IContactDepth
{
    int2 size;
    float3 start;
    float3 walk;

    float buried(float along)
    {
        float3 at = start + walk * along;
        float4 clip = mul(u.proj, float4(at, 1.0));
        if (clip.w <= 0.0) return -1.0;
        int2 texel = int2(floor(fullscreen_ndc_to_uv(clip.xy / clip.w) * float2(size)));
        if (outside(texel, size)) return -1.0;
        float depth = load_depth(texel);
        // The eye looks down -z, and the sky hides nothing.
        return depth <= FAR_DEPTH ? -1.0 : view_pos_at(texel, size, depth).z - at.z;
    }
};

// The sun's share at `p`, which faces it; `pixel` is a pixel's size there.
float contact(float3 p, float3 n, float pixel, int2 size, float shift)
{
    if (u.sun.w <= 0.0) return 1.0;
    ContactWalk walk;
    walk.size = size;
    // Off the surface by what a texel's depth may stray within it.
    walk.start = p + n * pixel;
    walk.walk = u.sun.xyz * u.sun.w;
    return contact_visibility(walk, u.sun.w, shift);
}

// The radius on screen, in pixels, along the view's x or y axis.
float2 screen_radius(float3 p, float3 axis, int2 size)
{
    float4 from = mul(u.proj, float4(p, 1.0));
    float4 to = mul(u.proj, float4(p + axis * u.params.x, 1.0));
    return (fullscreen_ndc_to_uv(to.xy / to.w) - fullscreen_ndc_to_uv(from.xy / from.w)) * float2(size);
}

[shader("vertex")]
FullscreenVsOut vs_main(uint vid : SV_VertexID)
{
    return fullscreen_vs(vid);
}

[shader("fragment")]
float4 fs_ssao(FullscreenVsOut In) : SV_Target
{
    int2 size = depth_size();
    int2 texel = gtao_site(int2(In.svPosition.xy), size - 1);
    float depth = load_depth(texel);
    float nearness = gtao_nearness(depth, -u.proj[2][2]);
    float4 open = float4(1.0, nearness, 1.0, 1.0);
    if (depth <= FAR_DEPTH) return open;

    float3 p = view_pos_at(texel, size, depth);
    float2 across = screen_radius(p, float3(1.0, 0.0, 0.0), size);
    float2 along = screen_radius(p, float3(0.0, 1.0, 0.0), size);
    float reach = length(across);
    // Nothing within the radius covers another texel.
    if (reach < 1.0) return open;
    float shown = min(1.0, MAX_REACH * float(size.y) / reach);

    float3 n = surface_normal(texel, size, depth, nearness, p);
    float2 noise = gtao_noise(uint2(In.svPosition.xy));
    float turn = noise.x * PI;
    // Parallel to the image, so equal steps along the slice are equal steps on screen, under a shifted lens too.
    float3 direction = float3(cos(turn), sin(turn), 0.0);
    float2 pixels = (direction.x * across + direction.y * along) * shown;
    float pixel_count = length(pixels);
    float3 v = normalize(-p);
    float2 normal = gtao_slice(v, n, direction).normal;
    DepthSide side;
    side.texel = texel;
    side.size = size;
    side.along = pixels / pixel_count;
    side.p = p;
    side.n = n;
    side.v = v;
    float hidden = gtao_side(side, normal, pixel_count, noise.y);
    side.along = -side.along;
    hidden += gtao_side(side, float2(normal.x, -normal.y), pixel_count, noise.y);
    // The blur leaves a surface facing away out, or its share would light the floor at a wall's foot.
    if (dot(n, u.sun.xyz) <= 0.0) return float4(saturate(1.0 - hidden), nearness, 1.0, 0.0);
    float lit = contact(p, n, u.params.x / reach, size, noise.y);
    return float4(saturate(1.0 - hidden), nearness, lit, 1.0);
}

float4 load_occlusion(int2 texel)
{
    return aoTex.Load(int3(texel, 0));
}

float nearness_or_none(int2 texel, int2 size)
{
    return outside(texel, size) ? GTAO_NO_TEXEL : load_occlusion(texel).y;
}

float nearness_slope(int2 texel, int2 step, int2 size, float nearness)
{
    float2 before = float2(nearness_or_none(texel - step, size), nearness_or_none(texel - 2 * step, size));
    float2 after = float2(nearness_or_none(texel + step, size), nearness_or_none(texel + 2 * step, size));
    return gtao_slope(before, nearness, after, GTAO_SURFACE_TOLERANCE * nearness);
}

[shader("fragment")]
float4 fs_blur(FullscreenVsOut In) : SV_Target
{
    uint w, h;
    aoTex.GetDimensions(w, h);
    int2 size = int2(int(w), int(h));
    int2 texel = int2(In.svPosition.xy);
    float nearness = load_occlusion(texel).y;
    float2 slope = float2(nearness_slope(texel, int2(1, 0), size, nearness),
        nearness_slope(texel, int2(0, 1), size, nearness));
    float2 total = float2(0.0);
    float2 weights = float2(0.0);
    for (int y = -2; y <= 2; y++)
    {
        for (int x = -2; x <= 2; x++)
        {
            int2 offset = int2(x, y);
            if (outside(texel + offset, size)) continue;
            float4 other = load_occlusion(texel + offset);
            float expected = nearness + dot(slope, float2(offset));
            float2 weight = gtao_blur_weight(offset) * gtao_same_surface(other.y, expected) * float2(1.0, other.w);
            total += weight * other.xz;
            weights += weight;
        }
    }
    // The texel's own weight is 1, for the sun only where it faces it.
    float lit = weights.y > 0.0 ? total.y / weights.y : 1.0;
    return float4(total.x / weights.x, nearness, lit, 1.0);
}
