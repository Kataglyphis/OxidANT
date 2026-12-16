import hdr_safe;
import volumetric_clouds;

// The clouds' shadow on the sun's light for both renderers: a sun-space map of the box's optical depth, and its lookup.

// Texels per side of the map; each renderer allocates it at this size, and a test pins its own constant to it.
static const int CLOUD_SHADOW_EXTENT = 512;
// The bake's [numthreads] side in both renderers: 256 invocations, WebGPU's per-workgroup limit.
static const int CLOUD_SHADOW_WORKGROUP = 16;
// A low sun's chord through the slab would take the march's 4x cap, and the map rebakes every frame the wind blows.
static const int CLOUD_SHADOW_MAX_STEPS = 16;

// The map's orthographic frame: u and v span the plane facing the sun, centre and half_extent its rectangle there.
struct CloudShadowSpace
{
    float3 u;
    float3 v;
    float2 centre;
    float2 half_extent;
};

// A texel's optical depth: the C++ engine's sampled image, a texture in WGSL, or a test's function.
interface ICloudShadowTexels
{
    float optical_depth(int2 texel);
};

// The box's exact projected bounds along toLight, so a low sun's view of the box's sides fits too.
CloudShadowSpace cloud_shadow_space(Clouds cloud, float3 toLight)
{
    // Overhead, cross(up, toLight) would vanish.
    float3 reference = abs(toLight.y) > 0.999 ? float3(1.0, 0.0, 0.0) : float3(0.0, 1.0, 0.0);
    CloudShadowSpace space;
    space.u = normalize(cross(reference, toLight));
    space.v = cross(toLight, space.u);
    space.centre = float2(dot(space.u, cloud.offset), dot(space.v, cloud.offset));
    space.half_extent = float2(dot(abs(space.u), cloud.radius), dot(abs(space.v), cloud.radius));
    return space;
}

// Where a world point falls on the map, in texels: texel (0, 0)'s centre is (0, 0).
float2 cloud_shadow_texel_position(CloudShadowSpace space, float3 position)
{
    float2 planar = float2(dot(space.u, position), dot(space.v, position));
    float2 unit = (planar - space.centre) / space.half_extent;
    return (unit * 0.5 + 0.5) * float(CLOUD_SHADOW_EXTENT) - 0.5;
}

// One texel's optical depth through the whole box along toLight, from light_optical_depth over the full chord.
float cloud_shadow_bake(ICloudNoise noise, Clouds settings, float3 toLight, uint2 texel)
{
    CloudShadowSpace space = cloud_shadow_space(settings, toLight);
    float2 unit = (float2(texel) + 0.5) / float(CLOUD_SHADOW_EXTENT) * 2.0 - 1.0;
    float2 planar = space.centre + unit * space.half_extent;
    // Past the box's far side from the sun, so the march's entry is the box's own.
    float beyond = dot(toLight, settings.offset) - 2.0 * length(settings.radius);
    float3 origin = space.u * planar.x + space.v * planar.y + toLight * beyond;
    float2 oT;
    if (!box_intersect(origin, toLight, settings, oT))
        return 0.0;
    Clouds cloud = settings;
    cloud.num_march_steps_to_light = min(cloud_march_steps(settings, oT.y - max(oT.x, 0.0)), CLOUD_SHADOW_MAX_STEPS);
    return light_optical_depth(noise, origin, toLight, cloud);
}

// The four texels around a map position, weighted by hand: core WebGPU filters no r32float.
float cloud_shadow_bilinear(ICloudShadowTexels texels, float2 position)
{
    float2 base = floor(position);
    float2 f = position - base;
    int2 lo = clamp(int2(base), int2(0), int2(CLOUD_SHADOW_EXTENT - 1));
    int2 hi = clamp(int2(base) + 1, int2(0), int2(CLOUD_SHADOW_EXTENT - 1));
    float top = lerp(texels.optical_depth(lo), texels.optical_depth(int2(hi.x, lo.y)), f.x);
    float bottom = lerp(texels.optical_depth(int2(lo.x, hi.y)), texels.optical_depth(hi), f.x);
    return lerp(top, bottom, f.y);
}

// The sun's transmittance through the clouds to `position`: 1 exactly off the box's shadow, its share inside the box.
float cloud_sun_transmittance(ICloudShadowTexels texels, Clouds cloud, float3 toLight, float3 position)
{
    float2 oT;
    if (!box_intersect(position, toLight, cloud, oT))
        return 1.0;
    // Only the chord between the point and the sun shades it; even density along the chord is assumed.
    float chord = oT.y - oT.x;
    float ahead = chord > 0.0 ? saturate((oT.y - max(oT.x, 0.0)) / chord) : 0.0;
    float tau = cloud_shadow_bilinear(texels, cloud_shadow_texel_position(cloud_shadow_space(cloud, toLight), position));
    // By its bits, as hdr_safe does, so a broken texel lights instead of poisoning the HDR target.
    tau = is_finite(tau) && tau > 0.0 ? tau : 0.0;
    return exp(-tau * ahead);
}
