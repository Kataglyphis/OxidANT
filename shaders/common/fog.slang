import constants;
import hdr_safe;
import limits;
import volumetric_clouds;

// Height fog: air that thins with height and scatters the sky's and the sun's light once; fog_column finds its shadows.

// How often a column looks for the sun within a slice.
static const int FOG_SLICE_SAMPLES = 4;
// The depths grow by e to this power from the eye to the last slice, so the near slices are thin.
static const float FOG_SLICE_GROWTH = 3.0;
// The sky stands behind this many of the fog's heights.
static const float FOG_SKY_HEIGHTS = 1e6;
// How far ahead the far air's haze sends light: atmosphere/air.rs's haze_phase.
static const float FAR_HAZE_AHEAD = 0.8;

// render_core::fog::FogParams, one frame's fog as its camera sees it: the last member of every pass's uniforms.
struct FogParams
{
    float4 air;    // density, the eye's height, one over the height, the reach: see Fog
    float4 sky;    // rgb: the mean radiance of the sky around it, a: phase_HG's g for the sun's light
    float4 eye;    // w: how much of the sun's light a shadow takes away, the raster modes' shadow strength
    float4 axis;   // the way the camera looks
    float4 corner; // the way to the picture's corner at uv 0, one unit deep into the view
    float4 across; // from there to the corner at uv (1, 0); w: one over its squared length
    float4 down;   // and to the one at (0, 1), likewise
    float4 to_sun; // the way to the middle of the sun
    float4 sun;    // the light it sends into the scene
    // The far air, which is there under the computed sky alone; render_core::atmosphere::FarAir says what each is.
    float4 far_takes;
    float4 far_molecules;
    float4 far_haze;
    float4 far_glow;
};

struct Fog
{
    float density;        // the optical depth of one unit of the air at the fog's base; 0 without fog
    float eye_height;     // the eye's height over the base, in the fog's heights
    float inverse_height; // one over the height in which the air thins by e
    float reach;          // how deep into the view the volume goes; 0 without one, when the sun reaches all of the fog
    float3 sky;
    float anisotropy;
    float3 eye;
    float shade;
    float3 axis;
    float3 corner;
    float4 across;
    float4 down;
    float3 to_sun;
    float3 sun;
    float3 far_takes;     // the far air's optical depth of one unit, a channel each; 0 without any
    float3 far_molecules; // the sun's light that endless air sends to the eye, over its molecules' phase function
    float3 far_haze;      // and over its haze's
    float3 far_glow;      // the light it scattered more than once, alike from every side
};

Fog fog_unpack(FogParams params)
{
    Fog fog;
    fog.density = params.air.x;
    fog.eye_height = params.air.y;
    fog.inverse_height = params.air.z;
    fog.reach = params.air.w;
    fog.sky = params.sky.rgb;
    fog.anisotropy = params.sky.a;
    fog.eye = params.eye.xyz;
    fog.shade = params.eye.w;
    fog.axis = params.axis.xyz;
    fog.corner = params.corner.xyz;
    fog.across = params.across;
    fog.down = params.down;
    fog.to_sun = params.to_sun.xyz;
    fog.sun = params.sun.rgb;
    fog.far_takes = params.far_takes.rgb;
    fog.far_molecules = params.far_molecules.rgb;
    fog.far_haze = params.far_haze.rgb;
    fog.far_glow = params.far_glow.rgb;
    return fog;
}

// How dense the air is `height` of the fog's heights over its base, where it is 1; below the base it gets no denser.
float fog_air(float height)
{
    return exp(-max(height, 0.0));
}

// All the air under `height`, less a constant: its derivative is fog_air.
float fog_air_below(float height)
{
    return min(height, 0.0) - fog_air(height);
}

// The optical depth of the first `distance` along a ray from the eye that rises by `rise` a unit.
float fog_optical_depth(Fog fog, float rise, float distance)
{
    float climb = rise * distance * fog.inverse_height;
    // The air's mean over the way: a ray that hardly climbs takes the middle's, as the quotient loses its digits there.
    float mean = abs(climb) < 1e-2
                     ? fog_air(fog.eye_height + 0.5 * climb)
                     : (fog_air_below(fog.eye_height + climb) - fog_air_below(fog.eye_height)) / climb;
    return fog.density * distance * mean;
}

// How far along such a ray the optical depth is `depth`: fog_optical_depth's inverse.
float fog_distance(Fog fog, float rise, float depth)
{
    float rise_in_heights = rise * fog.inverse_height;
    float climb = depth / max(fog.density * fog_air(fog.eye_height), 1e-30) * rise_in_heights;
    if (abs(climb) < 1e-2)
        return depth / max(fog.density * fog_air(fog.eye_height + 0.5 * climb), 1e-30);
    float below = fog_air_below(fog.eye_height) + depth * rise_in_heights / fog.density;
    float height = below < -1.0 ? below + 1.0 : -log(max(-below, 1e-30));
    return (height - fog.eye_height) / rise_in_heights;
}

// The path tracer's point of the fog on the first `distance` of such a ray, drawn by the light it sends to the eye.
float fog_drawn_distance(Fog fog, float rise, float distance, float u)
{
    float hidden = 1.0 - exp(-fog_optical_depth(fog, rise, distance));
    return clamp(fog_distance(fog, rise, -log(max(1.0 - u * hidden, 1e-7))), 0.0, distance);
}

// What the fog along `dir` sends to the eye of the sun's light, were it opaque and the sun reached all of it.
float3 fog_glow(Fog fog, float3 dir)
{
    return fog.sun * phase_HG(dot(dir, fog.to_sun), fog.anisotropy);
}

// How far away the sky stands: behind all of the fog.
float fog_sky_distance(Fog fog)
{
    return FOG_SKY_HEIGHTS / fog.inverse_height;
}

// How deep into the view slice `slice` of the volume ends; -0.5 is the eye.
float fog_slice_depth(Fog fog, float slice)
{
    float along = (slice + 0.5) / (float(FOG_SLICES) - 0.5);
    return fog.reach * (exp(FOG_SLICE_GROWTH * along) - 1.0) / (exp(FOG_SLICE_GROWTH) - 1.0);
}

// The point `depth` into the view that the picture shows at `uv`.
float3 fog_point(Fog fog, float2 uv, float depth)
{
    return fog.eye + (fog.corner + fog.across.xyz * uv.x + fog.down.xyz * uv.y) * depth;
}

// Where the volume holds the way from the eye to `position`: a slice ends in its texel's middle.
float3 fog_place(Fog fog, float3 position)
{
    float3 way = position - fog.eye;
    float depth = dot(way, fog.axis);
    float3 aside = way / depth - fog.corner;
    float grown = 1.0 + (exp(FOG_SLICE_GROWTH) - 1.0) * saturate(depth / max(fog.reach, 1e-6));
    return float3(dot(aside, fog.across.xyz) * fog.across.w, dot(aside, fog.down.xyz) * fog.down.w,
        log(grown) / FOG_SLICE_GROWTH * (1.0 - 0.5 / float(FOG_SLICES)));
}

// The share of the sun's light that gets to a point `depth` into the view, past what casts a shadow on it.
interface IFogSun
{
    float sunlit(float3 position, float depth);
};

// Where a column's slices go.
interface IFogSlices
{
    [mutating] void store(int slice, float sunlit);
};

// One column: a slice holds the sunlit share of the fog before its end, each bit weighed by the light it sends the eye.
void fog_column<L : IFogSun, S : IFogSlices>(L sun, inout S slices, Fog fog, int2 column)
{
    float lit = 0.0;
    float total = 0.0;
    float start = 0.0;
    for (int slice = 0; slice < FOG_SLICES; slice++)
    {
        float end = fog_slice_depth(fog, float(slice));
        float stride = (end - start) / float(FOG_SLICE_SAMPLES);
        for (int i = 0; i < FOG_SLICE_SAMPLES; i++)
        {
            float depth = start + (float(i) + 0.5) * stride;
            // Each from another place of the column's square (Roberts' R2 sequence), so a shaft's edge has no steps.
            float2 inside = frac(float(slice * FOG_SLICE_SAMPLES + i) * float2(0.7548777, 0.5698403) + 0.5);
            float2 uv = (float2(column) + inside) / float2(float(FOG_COLUMNS), float(FOG_ROWS));
            float3 position = fog_point(fog, uv, depth);
            float3 way = position - fog.eye;
            float distance = length(way);
            float weight = stride * fog_air(fog.eye_height + way.y * fog.inverse_height)
                           * exp(-fog_optical_depth(fog, way.y / distance, distance));
            lit += weight * lerp(1.0, sun.sunlit(position, depth), fog.shade);
            total += weight;
        }
        start = end;
        // Air too thin to weigh counts as lit.
        slices.store(slice, (lit + 1e-30) / (total + 1e-30));
    }
}

// The volume as a renderer binds it: its value at one of fog_place's places, filtered.
interface IFogVolume
{
    float sunlit(float3 place);
};

// `color`, which stands at `position`, as the eye sees it through the fog.
float3 fogged<V : IFogVolume>(V volume, Fog fog, float3 color, float3 position)
{
    if (fog.density <= 0.0)
        return color;
    float3 way = position - fog.eye;
    float distance = length(way);
    float3 dir = way / distance;
    float left = exp(-fog_optical_depth(fog, dir.y, distance));
    // The volume ends at its reach; the sun counts as reaching all the fog past it.
    float left_within = 1.0;
    float sunlit = 1.0;
    if (fog.reach > 0.0)
    {
        left_within = exp(-fog_optical_depth(fog, dir.y, distance * min(fog.reach / dot(way, fog.axis), 1.0)));
        sunlit = volume.sunlit(fog_place(fog, position));
    }
    float lit = sunlit * (1.0 - left_within) + left_within - left;
    return hdr_safe(color * left + fog.sky * (1.0 - left) + fog_glow(fog, dir) * lit);
}

// The share of a light that is left after `distance` of the far air, a clear day's between the scene and the eye.
float3 far_air_left(Fog fog, float distance)
{
    return exp(-fog.far_takes * distance);
}

// What the far air along `dir` sends to the eye, were there no end to it.
float3 far_air_light(Fog fog, float3 dir)
{
    float cosine = dot(dir, fog.to_sun);
    float g = FAR_HAZE_AHEAD;
    float spread = 1.0 + g * g - 2.0 * g * cosine;
    float even = 3.0 / (16.0 * PI) * (1.0 + cosine * cosine);
    float ahead = 2.0 * (1.0 - g * g) / ((2.0 + g * g) * spread * sqrt(spread));
    return (fog.far_molecules + fog.far_haze * ahead) * even + fog.far_glow;
}

// `color`, which stands at `position`, as the eye sees it through the far air. The sky has its own air in it already.
float3 through_far_air(Fog fog, float3 color, float3 position)
{
    if (fog.far_takes.x <= 0.0)
        return color;
    float3 way = position - fog.eye;
    float distance = length(way);
    float3 left = far_air_left(fog, distance);
    return hdr_safe(color * left + far_air_light(fog, way / distance) * (1.0 - left));
}

// `color` of a surface at `position` as the eye sees it: through the far air, and through the fog, which lies nearer.
float3 seen_at<V : IFogVolume>(V volume, Fog fog, float3 color, float3 position)
{
    return fogged(volume, fog, through_far_air(fog, color, position), position);
}
