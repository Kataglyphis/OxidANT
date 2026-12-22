import fullscreen;
import limits;
// Callers implement shadow_pcf.slang's IShadowTaps.
__exported import shadow_pcf;

// The sun's cascaded shadow for both renderers: each binds its own map through IShadowTaps; both search with find_cascade.

// A world point in one cascade: its map uv on this target, its depth, and whether the cascade's box holds it.
struct CascadeHit
{
    float2 uv;
    float depth;
    bool inside;
};

// The first cascade whose split lies beyond viewDepth, else the last of count; splits holds the first two splits.
int select_cascade(float viewDepth, float2 splits, int count)
{
    int selected = 0;
    if (viewDepth >= splits.x) selected = 1;
    if (viewDepth >= splits.y) selected = 2;
    return min(selected, count - 1);
}

// worldPos through one cascade's light matrix; uv follows the target's NDC rows, as the shadow pass rasterised them.
CascadeHit cascade_hit(float4x4 lightSpace, float3 worldPos)
{
    float4 lightSpacePos = mul(lightSpace, float4(worldPos, 1.0));
    float3 proj = lightSpacePos.xyz / lightSpacePos.w;
    CascadeHit hit;
    hit.uv = fullscreen_ndc_to_uv(proj.xy);
    hit.depth = proj.z;
    hit.inside = hit.uv.x >= 0.0 && hit.uv.x <= 1.0 && hit.uv.y >= 0.0 && hit.uv.y <= 1.0 && proj.z >= 0.0
                 && proj.z <= 1.0;
    return hit;
}

// One cascade's light matrix by index, from the renderer's own uniforms.
interface ICascadeSpaces
{
    float4x4 light_space(int cascade);
};

// The cascade that holds a point and its hit there; cascade is -1 when none does.
struct CascadeSearch
{
    int cascade;
    CascadeHit hit;
};

// The selected cascade, else the first coarser one whose box holds worldPos, so a miss is lit only past the last.
CascadeSearch find_cascade<S : ICascadeSpaces>(S spaces, float3 worldPos, float viewDepth, float2 splits, int count)
{
    CascadeSearch found;
    found.cascade = -1;
    found.hit.uv = float2(0.0);
    found.hit.depth = 0.0;
    found.hit.inside = false;
    if (count <= 0) return found;
    for (int cascade = select_cascade(viewDepth, splits, count); cascade < count; cascade++)
    {
        CascadeHit hit = cascade_hit(spaces.light_space(cascade), worldPos);
        if (hit.inside)
        {
            found.cascade = cascade;
            found.hit = hit;
            return found;
        }
    }
    return found;
}

// The slope-scaled depth bias, times a cascade's depth range against the reference box's.
float cascade_bias(float nDotL, float biasScale)
{
    return max(0.002 * (1.0 - nDotL), 0.0005) * biasScale;
}

// The receiver plane's depth per unit of this target's map uv.
float2 cascade_depth_slope(float4x4 lightSpace, float3 n)
{
    return receiver_plane_depth_slope(lightSpace, n, fullscreen_ndc_uv_y_sign());
}

// Lit fraction of a hit: (2 radius + 1)^2 taps a texel apart, each at the biased receiver plane's depth beneath it.
float cascade_visibility<T : IShadowTaps>(T taps, float4x4 lightSpace, CascadeHit hit, float3 n, float nDotL,
    float biasScale, float2 texel, int radius)
{
    float reference = hit.depth - cascade_bias(nDotL, biasScale);
    return pcf_visibility(taps, hit.uv, texel, reference, cascade_depth_slope(lightSpace, n), radius);
}

// How far a point has faded into the cascade after its own: 0 until the last CASCADE_FADE_PERCENT of the slice, 1 at its split.
float cascade_fade(float viewDepth, float2 splits, int cascade, int count)
{
    if (cascade + 1 >= count) return 0.0;
    float start = cascade == 0 ? 0.0 : splits.x;
    float end = cascade == 0 ? splits.x : splits.y;
    float band = max((end - start) * (float(CASCADE_FADE_PERCENT) / 100.0), 1e-6);
    return saturate((viewDepth - (end - band)) / band);
}

// A renderer's cascaded map: its light matrices, its comparison sampler per layer and what each cascade's bias scales by.
interface ICascadeMap : ICascadeSpaces
{
    // The comparison sampler's lit fraction in one cascade's layer; 1 outside [0, 1]^2, where neither border reads lit.
    float lit(int cascade, float2 uv, float reference);
    float bias_scale(int cascade);
    // One texel in map uv.
    float2 texel();
};

// One cascade's layer of a map, as pcf_visibility taps it.
struct CascadeLayer<M : ICascadeMap> : IShadowTaps
{
    M map;
    int cascade;

    float lit(float2 uv, float reference)
    {
        return map.lit(cascade, uv, reference);
    }
};

// Visibility (1 = lit) of the sun, faded across each split so the coarser map's softer edge never starts at a line.
float cascaded_visibility<M : ICascadeMap>(M map, float3 worldPos, float viewDepth, float2 splits, int count, float3 n,
    float nDotL, int radius)
{
    CascadeSearch found = find_cascade(map, worldPos, viewDepth, splits, count);
    if (found.cascade < 0) return 1.0;
    int cascade = found.cascade;
    CascadeHit hit = found.hit;
    float fade = cascade_fade(viewDepth, splits, cascade, count);
    float weight = 1.0 - fade;
    float lit = 0.0;
    float total = 0.0;
    // One tap loop for both cascades; the coarser one runs only inside the band.
    for (int i = 0; i < 2 && weight > 0.0; i++)
    {
        if (hit.inside)
        {
            CascadeLayer<M> layer = { map, cascade };
            lit += weight * cascade_visibility(layer, map.light_space(cascade), hit, n, nDotL, map.bias_scale(cascade),
                map.texel(), radius);
            total += weight;
        }
        if (i > 0 || fade <= 0.0) break;
        cascade++;
        weight = fade;
        hit = cascade_hit(map.light_space(cascade), worldPos);
    }
    return total > 0.0 ? lit / total : 1.0;
}
