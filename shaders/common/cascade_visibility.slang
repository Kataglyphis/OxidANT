import fullscreen;
import limits;
// Callers implement shadow_pcf.slang's IShadowTaps.
__exported import soft_shadow;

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

// How far a cone about the light axis opens in map uv per unit of map depth at a tangent of 1; the fit's boxes are square.
float cascade_cone_reach(float4x4 lightSpace)
{
    return 0.5 * length(lightSpace[0].xyz) / length(lightSpace[2].xyz);
}

// A map tapped along the light's rows, whichever way this target's uv runs: a spiral of taps falls on the same ground on both.
struct LightRowTaps<T : IShadowTaps> : IShadowTaps
{
    T taps;

    float lit(float2 at, float reference)
    {
        return taps.lit(light_rows(at), reference);
    }

    float depth(float2 at)
    {
        return taps.depth(light_rows(at));
    }
};

// A map uv, or a step or slope in it, with y along the light's NDC rows, and back.
float2 light_rows(float2 uv)
{
    return float2(uv.x, uv.y * fullscreen_ndc_uv_y_sign());
}

// Lit fraction of a hit, taps on the biased receiver plane: a square for a hard sun, a disk for one of radius sunTan.
float cascade_visibility<T : IShadowTaps>(T taps, float4x4 lightSpace, CascadeHit hit, float3 n, float nDotL,
    float biasScale, float2 texel, int radius, float sunTan)
{
    float reference = hit.depth - cascade_bias(nDotL, biasScale);
    float2 slope = cascade_depth_slope(lightSpace, n);
    if (sunTan <= 0.0)
        return pcf_visibility(taps, hit.uv, texel, reference, slope, radius);
    // Not `= { taps }`: slangc 2026.23.1 and 2026.24.2 emit different WGSL for that.
    LightRowTaps<T> rows;
    rows.taps = taps;
    return soft_visibility(rows, light_rows(hit.uv), texel.x, reference, light_rows(slope),
        sunTan * cascade_cone_reach(lightSpace), pcf_disk_radius(radius) * texel.x);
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

// A renderer's cascaded map: its light matrices, its taps per layer and what each cascade's bias scales by.
interface ICascadeMap : ICascadeSpaces
{
    // IShadowTaps' two taps, in one cascade's layer.
    float lit(int cascade, float2 uv, float reference);
    float depth(int cascade, float2 uv);
    float bias_scale(int cascade);
    // One texel in map uv.
    float2 texel();
};

// One cascade's layer of a map, as the filters tap it.
struct CascadeLayer<M : ICascadeMap> : IShadowTaps
{
    M map;
    int cascade;

    float lit(float2 uv, float reference)
    {
        return map.lit(cascade, uv, reference);
    }

    float depth(float2 uv)
    {
        return map.depth(cascade, uv);
    }
};

// Visibility (1 = lit) of the sun, faded across each split so the coarser map's softer edge never starts at a line.
float cascaded_visibility<M : ICascadeMap>(M map, float3 worldPos, float viewDepth, float2 splits, int count, float3 n,
    float nDotL, int radius, float sunTan)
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
                map.texel(), radius, sunTan);
            total += weight;
        }
        if (i > 0 || fade <= 0.0) break;
        cascade++;
        weight = fade;
        hit = cascade_hit(map.light_space(cascade), worldPos);
    }
    return total > 0.0 ? lit / total : 1.0;
}
