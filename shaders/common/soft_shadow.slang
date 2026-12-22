// Callers implement shadow_pcf.slang's IShadowTaps.
__exported import shadow_pcf;

// Percentage-closer soft shadows (Fernando 2005): a light with a size over a map shadow_pcf.slang taps, for both renderers' sun.

// The blocker search's taps; the first of them stay inside the least disk, the rest spread out to the widest cone.
static const int SOFT_SEARCH_TAPS = 24;
static const int SOFT_NEAR_TAPS = 8;
// The comparison taps that fill the penumbra's disk.
static const int SOFT_FILTER_TAPS = 32;
// A comparison tap counts only blockers whose own cone reaches this far towards it, so a wall beside the receiver casts nothing.
static const float SOFT_CONE_SHARE = 0.8;

// The next direction of a sunflower spiral, the golden angle on, so any run of taps spreads evenly.
float2 golden_turn(float2 direction)
{
    const float2 TURN = float2(-0.7373688781, 0.6754902943);
    return float2(direction.x * TURN.x - direction.y * TURN.y, direction.x * TURN.y + direction.y * TURN.x);
}

// The disk, in texels, as soft as pcf_visibility's square of taps: both spread the edge by the same variance.
float pcf_disk_radius(int radius)
{
    return 2.0 * sqrt(float(radius * (radius + 1)) / 3.0);
}

// Lit fraction under a light whose cone opens `reach` of map uv per unit of map depth, through a disk no smaller than `least`.
float soft_visibility<T : IShadowTaps>(T taps, float2 uv, float texel, float reference, float2 uv_depth_slope, float reach,
    float least)
{
    // A bilinear tap at the disk's rim reads a texel further out.
    float slack = least + texel;
    // Every blocker lies between the map's near plane and the receiver, so no cone is wider than the near plane's.
    float widest = max(reach * reference, least) + texel;
    float gaps = 0.0;
    float weights = 0.0;
    float open = 0.0;
    float2 turn = float2(1.0, 0.0);
    for (int i = 0; i < SOFT_SEARCH_TAPS; i++)
    {
        // Each doubling of the distance takes equally many taps: a near blocker's shadow is narrow and dark, a far one's wide and faint.
        float r = i < SOFT_NEAR_TAPS
          ? slack * sqrt((float(i) + 0.5) / float(SOFT_NEAR_TAPS))
          : slack * pow(widest / slack, (float(i - SOFT_NEAR_TAPS) + 0.5) / float(SOFT_SEARCH_TAPS - SOFT_NEAR_TAPS));
        float2 offset = turn * r;
        turn = golden_turn(turn);
        // Capped at the far plane, which a cleared texel holds: past it nothing blocks.
        float gap = min(reference + dot(uv_depth_slope, offset), 1.0) - taps.depth(uv + offset);
        if (gap > 0.0)
        {
            // Outside its own cone a blocker weighs less the further out it lies, so none leaves the mean at a line.
            float share = min((reach * gap + slack) / r, 1.0);
            share *= share;
            share *= share;
            gaps += share * gap;
            weights += share;
        }
        else if (i < SOFT_NEAR_TAPS)
            open += 1.0 / float(SOFT_NEAR_TAPS);
    }
    if (weights <= 0.0)
        return 1.0;
    float radius = max(reach * gaps / weights, least);
    float lit = 0.0;
    turn = float2(1.0, 0.0);
    for (int i = 0; i < SOFT_FILTER_TAPS; i++)
    {
        float r = radius * sqrt((float(i) + 0.5) / float(SOFT_FILTER_TAPS));
        float2 offset = turn * r;
        turn = golden_turn(turn);
        // A map shows what lies on top: where that covers the receiver, what is lower beside it may go on over it too.
        float cone = SOFT_CONE_SHARE * open * max(r - slack, 0.0) / reach;
        lit += taps.lit(uv + offset, min(reference + dot(uv_depth_slope, offset), 1.0) - cone);
    }
    return lit / float(SOFT_FILTER_TAPS);
}
