import constants;
import path_estimator;

// The sun as a disk, for both renderers' shadow rays: a random point of it per path, a fixed pattern per ray-traced pixel.

// A ray-traced pixel's shadow rays to a sun with a size: these near its rim and one inside first, the rest if they split.
static const uint SUN_RIM_RAYS = 4u;
static const uint SUN_RAYS = 16u;

// Two uniform numbers as a point of the unit disk, uniform by area.
float2 unit_disk_point(float2 u)
{
    float angle = 2.0 * PI * u.y;
    return sqrt(u.x) * float2(cos(angle), sin(angle));
}

// Towards the sun's point `at` of the unit disk; tan_radius is the tangent of its angular radius.
float3 sun_disk_direction(float3 l, float tan_radius, float2 at)
{
    float3 t;
    float3 b;
    orthonormal_basis(l, t, b);
    return normalize(l + (t * at.x + b * at.y) * tan_radius);
}

// A hard sun needs one shadow ray.
uint sun_ray_count(float tan_radius)
{
    return tan_radius > 0.0 ? SUN_RAYS : 1u;
}

// Shadow ray `index` as a point of the unit disk, each in the middle of an equal share of its area; `turn` in [0, 1) is the pixel's.
float2 sun_ray_point(uint index, float turn)
{
    const float GOLDEN_SECTION = 0.6180339887;
    if (index < SUN_RIM_RAYS)
        return unit_disk_point(float2(1.0 - 0.5 * float(SUN_RIM_RAYS) / float(SUN_RAYS),
            (float(index) + turn) / float(SUN_RIM_RAYS)));
    float inner = float(index - SUN_RIM_RAYS);
    return unit_disk_point(float2((inner + 0.5) / float(SUN_RAYS), frac(inner * GOLDEN_SECTION + turn)));
}

// Whether the rays traced so far settle the pixel: the rim's and the first inside it all reach the sun, or none does.
bool sun_rays_agree(uint traced, uint lit)
{
    // The rim alone would miss a caster that looks smaller than the sun.
    return traced == SUN_RIM_RAYS + 1u && (lit == 0u || lit == traced);
}
