import constants;
import hdr_safe;
import volumetric_clouds;

// The clouds' shadow on the sun's light for both renderers: a sun-space map of the box's optical depth, and its lookup.

// Texels per side of the map; each renderer allocates it at this size, and a test pins its own constant to it.
static const int CLOUD_SHADOW_EXTENT = 512;
// The bake's [numthreads] side in both renderers: 256 invocations, WebGPU's per-workgroup limit.
static const int CLOUD_SHADOW_WORKGROUP = 16;
// A low sun's chord through the slab would take the march's 4x cap, and the map rebakes every frame the wind blows.
static const int CLOUD_SHADOW_MAX_STEPS = 16;
// The two-stream loss of diffuse light per unit of optical depth, 0.75 (1 - g) at the march's first g of 0.5.
static const float CLOUD_SKY_LOSS = 0.375;
// Rays per side of the grid the raster and ray-traced ambient reads the clouds along; the path tracer has its own rays.
static const int CLOUD_SKY_RAYS = 3;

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

// The whole box's optical depth on the sun's line through `position`.
float cloud_sunward_depth(ICloudShadowTexels texels, Clouds cloud, float3 toLight, float3 position)
{
    float tau = cloud_shadow_bilinear(texels, cloud_shadow_texel_position(cloud_shadow_space(cloud, toLight), position));
    // By its bits, as hdr_safe does, so a broken texel lights instead of poisoning the HDR target.
    return is_finite(tau) && tau > 0.0 ? tau : 0.0;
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
    return exp(-cloud_sunward_depth(texels, cloud, toLight, position) * ahead);
}

// The sky's light arriving along unit `dir`: scattering passes most of it on, so it fades slower than the sun's beam.
float cloud_sky_transmittance(ICloudShadowTexels texels, Clouds cloud, float3 toLight, float3 position, float3 dir)
{
    float2 oT;
    if (!box_intersect(position, dir, cloud, oT))
        return 1.0;
    float start = max(oT.x, 0.0);
    float ahead = oT.y - start;
    // The sun's map stands in for the depth along `dir`, read at the chord's middle.
    float3 middle = position + dir * (start + 0.5 * ahead);
    float2 sunward;
    if (!box_intersect(middle, toLight, cloud, sunward))
        return 1.0;
    float chord = max(sunward.y - sunward.x, 1e-6);
    float tau = cloud_sunward_depth(texels, cloud, toLight, middle) * ahead / chord;
    return 1.0 / (1.0 + CLOUD_SKY_LOSS * tau);
}

// An upward point's sky share behind a level sheet's corner; a rectangle's share is its corners' alternating sum.
float cloud_corner_share(float2 corner, float height)
{
    float2 reach = sqrt(corner * corner + height * height);
    float2 slope = corner / reach;
    return (slope.x * atan(corner.y / reach.x) + slope.y * atan(corner.x / reach.y)) / (2.0 * PI);
}

// The sky's light a surface facing `n` keeps, exactly 1 under an empty box: the box faces the point sees cover it once.
float cloud_ambient_transmittance(ICloudShadowTexels texels, Clouds cloud, float3 toLight, float3 position, float3 n)
{
    float3 centre = cloud.offset - position;
    bool inside = all(abs(centre) < cloud.radius);
    // A distance near 0 would scale the shares' rounding up; a hundredth of the box is out of sight.
    float nearest = 0.01 * min(min(cloud.radius.x, cloud.radius.y), cloud.radius.z);
    float lost = 0.0;
    for (int face = 0; face < 6; face++)
    {
        int axis = face / 2;
        int across = (axis + 1) % 3;
        int along = (axis + 2) % 3;
        float side = face % 2 == 0 ? 1.0 : -1.0;
        // From outside the near faces hold the box, from inside every far one does.
        float distance = side * centre[axis] + (inside ? cloud.radius[axis] : -cloud.radius[axis]);
        if (distance <= 0.0)
            continue;
        distance = max(distance, nearest);
        float2 middle = float2(centre[across], centre[along]);
        float2 half = float2(cloud.radius[across], cloud.radius[along]);
        float2 lo = middle - half;
        float2 hi = middle + half;
        float share = cloud_corner_share(hi, distance) - cloud_corner_share(float2(lo.x, hi.y), distance)
            - cloud_corner_share(float2(hi.x, lo.y), distance) + cloud_corner_share(lo, distance);
        // Even steps in angle, so a surface's rays reach the horizon it faces.
        float2 first = atan(lo / distance);
        float2 last = atan(hi / distance);
        float seen = 0.0;
        float faceLost = 0.0;
        for (int i = 0; i < CLOUD_SKY_RAYS * CLOUD_SKY_RAYS; i++)
        {
            float2 cell = (float2(float(i % CLOUD_SKY_RAYS), float(i / CLOUD_SKY_RAYS)) + 0.5) / float(CLOUD_SKY_RAYS);
            float2 slope = tan(lerp(first, last, cell));
            // Whole vectors: Direct3D's FXC refuses a write to a component picked at run time.
            float3 towards = axis == 0 ? float3(side, slope.x, slope.y)
                : axis == 1 ? float3(slope.y, side, slope.x) : float3(slope.x, slope.y, side);
            // The face's area in this step, as a surface looking straight at it sees it.
            float2 stretch = 1.0 + slope * slope;
            float reach = dot(towards, towards);
            float weight = stretch.x * stretch.y / (reach * reach);
            seen += weight;
            // From that cosine to n's own, so clouds behind the surface take nothing.
            float facing = max(dot(n, towards), 0.0);
            if (facing > 0.0)
                faceLost += weight * facing
                    * (1.0 - cloud_sky_transmittance(texels, cloud, toLight, position, normalize(towards)));
        }
        lost += share * faceLost / seen;
    }
    return 1.0 - saturate(lost);
}
