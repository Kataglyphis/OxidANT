import constants;
import noise;

// Ground-truth ambient occlusion (Jimenez et al. 2016), but distance fades the light an occluder hides, as for a ray.

// The share of the radius over which an occluder fades out, so one that leaves it does not pop.
static const float GTAO_FALLOFF = 0.615;
// How far off a surface, against the eye's distance, a texel counts half; one further off its plane tells of no slope.
static const float GTAO_SURFACE_TOLERANCE = 0.01;
// Stands for a texel outside the image: no two depths predict it.
static const float GTAO_NO_TEXEL = 1e6;
// Samples on either side of a pixel's one slice; the blur averages sixteen turned slices.
static const int GTAO_STEPS = 8;
// A sample that raises the horizon but counts this much less than the last starts a search between, to so few pixels.
static const float GTAO_JUMP = 0.3;
static const float GTAO_GAP = 1.5;
// What rises over the surface by this sine stands before a point; what rises less is the surface itself, in part.
static const float GTAO_BODY_RISE = 0.1;
// A body may reach back over a point from a front this many radii away.
static const float GTAO_BODY_DEPTH = 3.0;
// The gtao_rise of a sample that meets nothing.
static const float4 GTAO_SKY = float4(0.0, 0.0, -1.0, 0.0);

// The full-size pixel whose occlusion a half-size texel holds; `last` is the target's last one.
int2 gtao_site(int2 texel, int2 last)
{
    return min(2 * texel + 1, last);
}

// A plane's slope to the next texel, from the side that predicts `center`; 0, facing the eye, where neither does.
float gtao_slope(float2 before, float center, float2 after, float tolerance)
{
    float behind = abs(2.0 * before.x - before.y - center);
    float ahead = abs(2.0 * after.x - after.y - center);
    if (min(behind, ahead) > tolerance) return 0.0;
    return ahead < behind ? after.x - center : center - before.x;
}

// The depth around a pixel; each pass reads its own.
interface IGtaoDepth
{
    // GTAO_NO_TEXEL outside the image.
    float depth(int2 texel);
    // Where the texel's centre lies at `depth`.
    float3 position(int2 texel, float depth);
};

float gtao_depth_slope<T : IGtaoDepth>(T texels, int2 texel, int2 step, float depth, float tolerance)
{
    float2 before = float2(texels.depth(texel - step), texels.depth(texel - 2 * step));
    float2 after = float2(texels.depth(texel + step), texels.depth(texel + 2 * step));
    return gtao_slope(before, depth, after, tolerance);
}

// The unit normal, towards `eye`, of the surface that the texel shows at `p`, from the neighbours that lie on it.
float3 gtao_normal<T : IGtaoDepth>(T texels, int2 texel, float depth, float nearness, float3 p, float3 eye)
{
    int2 right = int2(1, 0);
    int2 down = int2(0, 1);
    float tolerance = GTAO_SURFACE_TOLERANCE * nearness;
    float3 across = texels.position(texel + right, depth + gtao_depth_slope(texels, texel, right, depth, tolerance)) - p;
    float3 along = texels.position(texel + down, depth + gtao_depth_slope(texels, texel, down, depth, tolerance)) - p;
    float3 n = normalize(cross(across, along));
    // Whichever way the target's rows run.
    return dot(n, p - eye) > 0.0 ? -n : n;
}

// A plane through the view vector. Its other side is the same slice with `normal.y` turned round.
struct GtaoSlice
{
    float3 tangent; // in the plane, across the view vector
    float2 normal;  // the surface normal's projection: x along the view vector, y along the tangent
};

// The slice that holds `to_eye` and `direction`; both unit, and not parallel.
GtaoSlice gtao_slice(float3 to_eye, float3 normal, float3 direction)
{
    GtaoSlice slice;
    slice.tangent = normalize(direction - dot(direction, to_eye) * to_eye);
    slice.normal = float2(dot(normal, to_eye), dot(normal, slice.tangent));
    return slice;
}

// How much an occluder `distance` away counts: fully when near, not at all from `radius` on.
float gtao_falloff(float distance, float radius)
{
    return saturate((radius - distance) / (radius * GTAO_FALLOFF));
}

// A sample's sine over the surface (x), so a flat one hides nothing, share (y), cosine to the eye (z), body share (w).
float4 gtao_rise(float3 offset, float3 normal, float3 to_eye, float radius)
{
    float distance = length(offset);
    float2 cosines = float2(dot(offset, normal), dot(offset, to_eye)) / max(distance, 1e-6);
    // On the surface the cosine only says how the image's texels round.
    float front = lerp(-1.0, cosines.y, saturate(cosines.x / GTAO_BODY_RISE));
    // A body's underside hangs as near over the point as it hangs low, however far off the front that the image shows.
    float under = gtao_falloff(dot(offset, normal), radius) * gtao_falloff(distance, GTAO_BODY_DEPTH * radius);
    return float4(cosines.x, gtao_falloff(distance, radius), front, under);
}

// The horizon over the highest rise on the side of a slice that `normal.y` points along: its cosine to the view vector.
float gtao_horizon(float2 normal, float rise)
{
    float in_plane = max(length(normal), 1e-6);
    float2 facing = normal / in_plane;
    float sine = saturate(rise / in_plane);
    return facing.x * sine - facing.y * sqrt(1.0 - sine * sine);
}

// acos(x) - x sqrt(1 - x^2) for x in [-1, 1], fitted to within 7e-6: the native acos is dearer and differs by device.
float gtao_arc(float x)
{
    float a = abs(x);
    float rest = 1.0 - a;
    float arc = rest * sqrt(rest) * (0.5 * PI + a * (0.3559525 + a * (0.0114644 * a - 0.0521626)));
    return x < 0.0 ? PI - arc : arc;
}

// The cosine-weighted light that side sees over its horizon, the paper's inner integral without angles.
float gtao_visible(float2 normal, float horizon)
{
    float h = clamp(horizon, -1.0, 1.0);
    return 0.5 * (normal.x * (1.0 - h * h) + normal.y * gtao_arc(h));
}

// A walk along one side of a slice, away from the point.
struct GtaoWalk
{
    float raised; // the highest rise so far
    float left;   // the light over it
    float share;  // how much the last sample counted
    float hidden; // the light lost so far: none on a flat surface, however its slice turns
    float2 fronts; // the last two samples' cosines to the eye
    float2 unders; // and their bodies' shares
};

GtaoWalk gtao_walk(float2 normal)
{
    GtaoWalk walk;
    walk.raised = 0.0;
    walk.left = gtao_visible(normal, gtao_horizon(normal, 0.0));
    walk.share = 1.0;
    walk.hidden = 0.0;
    walk.fronts = float2(-1.0);
    walk.unders = float2(0.0);
    return walk;
}

// The light left over the horizon and beside a body that goes on behind its `front`, a cosine to the eye; -1 for none.
float gtao_left(GtaoWalk walk, float2 normal, float front)
{
    return min(walk.left, gtao_visible(normal, max(gtao_horizon(normal, walk.raised), front)));
}

// The light under the next gtao_rise counts by the mean of both shares, by twice its own at most, lest it cast a halo.
GtaoWalk gtao_step(GtaoWalk walk, float2 normal, float4 rise)
{
    GtaoWalk next = walk;
    next.raised = max(walk.raised, rise.x);
    next.share = rise.y;
    float counted = min(0.5 * (max(walk.share, rise.y) + rise.y), 2.0 * rise.y);
    float over = gtao_left(next, normal, -1.0);
    // Three samples in a row before the point meet a body, which goes on behind what the image shows of it, not a wire.
    next.left = gtao_left(next, normal, min(rise.z, min(walk.fronts.x, walk.fronts.y)));
    float under = max(rise.w, max(walk.unders.x, walk.unders.y));
    next.hidden += (walk.left - over) * counted + (over - next.left) * under;
    next.fronts = float2(rise.z, walk.fronts.x);
    next.unders = float2(rise.w, walk.unders.x);
    return next;
}

// The light a whole walk lost: two samples on a body where it broke off still tell one, the last alone half of one.
float gtao_end(GtaoWalk walk, float2 normal)
{
    float two = gtao_left(walk, normal, min(walk.fronts.x, walk.fronts.y));
    float one = gtao_left(walk, normal, walk.fronts.x);
    return walk.hidden + (walk.left - two) * max(walk.unders.x, walk.unders.y) + 0.5 * (two - one) * walk.unders.x;
}

// Whether a sample raises the horizon but counts so much less than the last that what lies between them matters.
bool gtao_jumps(GtaoWalk walk, float4 rise)
{
    return rise.x > walk.raised && walk.share - rise.y > GTAO_JUMP;
}

// What one side of a slice meets; each pass reads its own depth.
interface IGtaoSide
{
    // gtao_rise of what the image shows `distance` pixels from the point.
    float4 rise(float distance);
};

// The light a side loses within `reach` pixels; where a sample leaps, the next ones halve the gap: a wall's foot.
float gtao_side<T : IGtaoSide>(T side, float2 normal, float reach, float shift)
{
    GtaoWalk walk = gtao_walk(normal);
    // The walk has come to `at`; the sample `ahead`, at `beyond`, is not in it yet. The first is the point itself.
    float4 ahead = float4(0.0, 1.0, -1.0, 0.0);
    float at = 0.0;
    float beyond = 0.0;
    int steps = 0;
    for (int i = 0; i < GTAO_STEPS; i++)
    {
        bool search = beyond - at > GTAO_GAP && gtao_jumps(walk, ahead);
        float distance = 0.5 * (at + beyond);
        if (!search)
        {
            walk = gtao_step(walk, normal, ahead);
            at = beyond;
            // Denser near the point, and each step leaves the last one's texel.
            float t = (float(steps) + shift) / float(GTAO_STEPS);
            distance = max(reach * t * sqrt(t), float(steps) + 1.0);
            steps++;
        }
        float4 rise = side.rise(distance);
        if (search && !gtao_jumps(walk, rise))
        {
            walk = gtao_step(walk, normal, rise);
            at = distance;
        }
        else
        {
            ahead = rise;
            beyond = distance;
        }
    }
    return gtao_end(gtao_step(walk, normal, ahead), normal);
}

// A pixel's turn of its slice (x) and shift of its steps (y), in [0, 1): a blur over any 4x4 pixels averages all 16.
float2 gtao_noise(uint2 pixel)
{
    float rank = float(bayer_rank(pixel) >> 2);
    return float2((rank + 0.5) / 16.0, frac(0.5 + rank * 0.61803399));
}

// A texel's share of the blur's 5x5 footprint: its outer ring counts half, which makes it four pixels wide.
float gtao_blur_weight(int2 offset)
{
    float2 share = select(abs(offset) == int2(2), float2(0.5), float2(1.0));
    return share.x * share.y;
}

// Proportional to 1 / distance, so linear over a plane's image; `infinity` is the depth of a point infinitely far away.
float gtao_nearness(float depth, float infinity)
{
    return max(depth - infinity, 1e-7);
}

// How much a texel belongs to the surface that has the nearness `expected` there: 1 on it, a half at the tolerance.
float gtao_same_surface(float nearness, float expected)
{
    float strayed = (nearness / max(expected, 1e-7) - 1.0) / GTAO_SURFACE_TOLERANCE;
    return 1.0 / (1.0 + strayed * strayed);
}

// A lit pass's own half-size target behind the upsample.
interface IGtaoTexels
{
    // The occlusion at texel, and the nearness of the surface it was taken on.
    float2 occlusion(int2 texel);
};

// A full-size pixel's occlusion from the texels on its own surface; one on none of theirs, as a wire, keeps its light.
float gtao_upsample<T : IGtaoTexels>(T texels, int2 pixel, int2 halfSize, float nearness)
{
    int2 base = (pixel - 1) >> 1;
    float2 f = 0.5 * float2((pixel - 1) & 1);
    float total = 0.0;
    float weights = 0.0;
    float2 range = float2(GTAO_NO_TEXEL, 0.0);
    for (int i = 0; i < 4; i++)
    {
        int2 corner = int2(i & 1, i >> 1);
        int2 at = clamp(base + corner, int2(0), halfSize - 1);
        float2 texel = texels.occlusion(at);
        float2 axis = lerp(1.0 - f, f, float2(corner));
        float weight = axis.x * axis.y * gtao_same_surface(texel.y, nearness);
        total += weight * texel.x;
        weights += weight;
        // Past the image's edge no texel tells how far the surface goes on.
        float2 reach = any(at != base + corner) ? float2(0.0, GTAO_NO_TEXEL) : texel.yy;
        range = float2(min(range.x, reach.x), max(range.y, reach.y));
    }
    // A multisampled pixel's depth may lie half a pixel's slope off its texel's.
    float slack = 0.5 * (range.y - range.x);
    float met = gtao_same_surface(clamp(nearness, range.x - slack, range.y + slack), nearness);
    return lerp(1.0, total / weights, met);
}
