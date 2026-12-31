// Whether a world box can show in a view: inside its frustum, and not behind the farthest depths a frame has drawn.

import fullscreen;
import scene_depth;

// World units a box may lie outside a normalised plane, `render_core::frustum`'s PLANE_TOLERANCE.
static const float PLANE_TOLERANCE = 1e-4;
// A plane whose squared normal is shorter culls nothing, so six zero planes switch the test off.
static const float MIN_NORMAL_LENGTH_SQUARED = 1e-16;

// Of its own depth: how far a box must lie behind what hides it, more than a projection's rounding.
static const float HI_Z_MARGIN = 1e-5;
// Below any corner in front of a camera, so the division stays finite.
static const float SMALLEST_W = 1e-20;

// lerp(lo, hi, UNIT_CORNERS[i]) walks a box's eight corners.
static const float3 UNIT_CORNERS[8] = {
    float3(0.0, 0.0, 0.0), float3(1.0, 0.0, 0.0),
    float3(0.0, 1.0, 0.0), float3(1.0, 1.0, 0.0),
    float3(0.0, 0.0, 1.0), float3(1.0, 0.0, 1.0),
    float3(0.0, 1.0, 1.0), float3(1.0, 1.0, 1.0),
};

// The depth buffer's pixels a box covers, both ends included, and its nearest corner's depth.
struct HiZFootprint
{
    uint2 lo;
    uint2 hi;
    float nearest;
    // False for a box that reaches behind the camera or whose bounds are unknown: nothing may hide it.
    bool bounded;
};

// An inverted or NaN box is unknown bounds, which render.
bool box_known(float3 lo, float3 hi)
{
    return all(lo <= hi);
}

// Behind an inward plane with the corner nearest to its inside.
bool box_outside_plane(float4 plane, float3 lo, float3 hi)
{
    if (dot(plane.xyz, plane.xyz) < MIN_NORMAL_LENGTH_SQUARED)
        return false;
    float3 p = float3(plane.x >= 0.0 ? hi.x : lo.x, plane.y >= 0.0 ? hi.y : lo.y, plane.z >= 0.0 ? hi.z : lo.z);
    return dot(plane.xyz, p) + plane.w < -PLANE_TOLERANCE;
}

// Level 0 has half the depth buffer's side, rounded down, and the last level one texel.
uint2 hi_z_size(uint2 depth_size, uint level)
{
    return max(depth_size >> (level + 1u), uint2(1u, 1u));
}

// The last source texel under `texel`; the first is twice it, and an odd side's last texel takes the one left over.
uint2 hi_z_last_source(uint2 texel, uint2 size, uint2 source_size)
{
    uint2 last = source_size - uint2(1u, 1u);
    uint2 pair_end = min(texel * 2u + uint2(1u, 1u), last);
    return uint2(texel.x + 1u >= size.x ? last.x : pair_end.x, texel.y + 1u >= size.y ? last.y : pair_end.y);
}

// The texel of `level` whose sources hold this depth pixel.
uint2 hi_z_texel(uint2 pixel, uint2 depth_size, uint level)
{
    return min(pixel >> (level + 1u), hi_z_size(depth_size, level) - uint2(1u, 1u));
}

HiZFootprint hi_z_footprint(float4x4 view_proj, float3 lo, float3 hi, uint2 depth_size)
{
    bool bounded = box_known(lo, hi);
    float nearest = FAR_DEPTH;
    float2 uv_lo = float2(1.0, 1.0);
    float2 uv_hi = float2(0.0, 0.0);
    for (uint i = 0u; i < 8u; ++i)
    {
        float4 clip = mul(view_proj, float4(lerp(lo, hi, UNIT_CORNERS[i]), 1.0));
        bounded = bounded && clip.w > 0.0;
        float w = max(clip.w, SMALLEST_W);
        float2 uv = clamp(fullscreen_ndc_to_uv(clip.xy / w), float2(0.0, 0.0), float2(1.0, 1.0));
        uv_lo = min(uv_lo, uv);
        uv_hi = max(uv_hi, uv);
        nearest = max(nearest, clip.z / w);
    }
    uint2 last = depth_size - uint2(1u, 1u);
    float2 size = float2(depth_size);
    HiZFootprint footprint;
    footprint.lo = bounded ? min(uint2(uv_lo * size), last) : uint2(0u, 0u);
    footprint.hi = bounded ? min(uint2(uv_hi * size), last) : last;
    footprint.nearest = bounded ? nearest : NEAR_DEPTH;
    footprint.bounded = bounded;
    return footprint;
}

// The finest level on which a footprint spans at most two texels a side.
uint hi_z_level(HiZFootprint footprint, uint levels)
{
    uint2 span = footprint.hi - footprint.lo;
    uint widest = max(span.x, span.y);
    uint level = widest < 2u ? 0u : firstbithigh(widest);
    return min(level, levels - 1u);
}

// `farthest`: the depths under the footprint's four corner texels; what stands before all of them hides the box.
bool hi_z_hides(HiZFootprint footprint, float4 farthest)
{
    float behind = min(min(farthest.x, farthest.y), min(farthest.z, farthest.w));
    return footprint.bounded && footprint.nearest * (1.0 + HI_Z_MARGIN) < behind;
}
