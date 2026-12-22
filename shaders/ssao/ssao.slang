import constants;
import fullscreen;
import gtao;
import scene_depth;

// Both renderers' half-size ambient occlusion (x) and its surfaces' nearness (y), which keeps the blur to one surface.

struct SsaoUniforms
{
    float4x4 proj;
    float4x4 inv_proj;
    float4 params; // x: how far away an occluder still hides the sky, in view space; yzw: unused
};
[vk::binding(0, 0)] Texture2D<float> depthTex;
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
    float4 open = float4(1.0, nearness, 0.0, 1.0);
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
    return float4(saturate(1.0 - hidden), nearness, 0.0, 1.0);
}

float2 load_occlusion(int2 texel)
{
    return aoTex.Load(int3(texel, 0)).xy;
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
    float total = 0.0;
    float weights = 0.0;
    for (int y = -2; y <= 2; y++)
    {
        for (int x = -2; x <= 2; x++)
        {
            int2 offset = int2(x, y);
            if (outside(texel + offset, size)) continue;
            float2 other = load_occlusion(texel + offset);
            float expected = nearness + dot(slope, float2(offset));
            float weight = gtao_blur_weight(offset) * gtao_same_surface(other.y, expected);
            total += weight * other.x;
            weights += weight;
        }
    }
    // The texel's own weight is 1.
    return float4(total / weights, nearness, 0.0, 1.0);
}
