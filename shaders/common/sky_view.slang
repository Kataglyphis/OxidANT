import constants;

// How a direction finds its texel in the table render_core::atmosphere bakes, for sky passes, path tracers and bakes.

// Columns by azimuth from the sun, rows by elevation from down to up, half of them on each side of the horizon.
static const int2 SKY_VIEW_SIZE = int2(64, 96);
// How far the horizon lies under eye level, in radians: the table's eye stands half a kilometre up.
static const float HORIZON_DIP = 0.012538834;
// The drawn disk's radiance over the sun's light: far under the real one's 15000, so a bloom keeps the disk's shape.
static const float SUN_DISK_GAIN = 10.0;

interface ISkyViewTexels
{
    float3 texel(int2 at);
}

// A direction's elevation over the horizon as the table's eye sees it.
float over_horizon(float3 dir)
{
    return atan2(dir.y, length(dir.xz)) + HORIZON_DIP;
}

// The column and row of dir; the horizon is the last row under it and the first over it, so ground and sky never mix.
float2 sky_view_place(float3 dir, float3 sun)
{
    const float LAST = float(SKY_VIEW_SIZE.y / 2 - 1);
    // Half the chord between the azimuths is the sine of half the angle: exact at the sun, where a cosine loses digits.
    float2 apart = dir.xz / max(length(dir.xz), 1e-6) - sun.xz / max(length(sun.xz), 1e-6);
    float column = min(0.5 * length(apart), 1.0) * float(SKY_VIEW_SIZE.x - 1);
    float over = over_horizon(dir);
    if (over < 0.0)
        return float2(column, LAST - LAST * sqrt(min(-over / (0.5 * PI - HORIZON_DIP), 1.0)));
    return float2(column, LAST + 1.0 + LAST * sqrt(min(over / (0.5 * PI + HORIZON_DIP), 1.0)));
}

// The sky's radiance towards dir, the sun's disk aside; dir and sun are unit vectors.
float3 sky_view_radiance<T : ISkyViewTexels>(T texels, float3 dir, float3 sun)
{
    const int HORIZON = SKY_VIEW_SIZE.y / 2;
    float2 place = sky_view_place(dir, sun);
    int last_row = place.y < float(HORIZON) ? HORIZON - 2 : SKY_VIEW_SIZE.y - 2;
    int2 first = min(int2(place), int2(SKY_VIEW_SIZE.x - 2, last_row));
    float2 blend = place - float2(first);
    float3 low = lerp(texels.texel(first), texels.texel(first + int2(1, 0)), blend.x);
    float3 high = lerp(texels.texel(first + int2(0, 1)), texels.texel(first + int2(1, 1)), blend.x);
    return lerp(low, high, blend.y);
}

// The sun's disk, which the ground hides, for the light it casts and the tangent of its angular radius.
float3 sky_view_sun(float3 dir, float3 sun, float3 light, float tan_radius)
{
    float along = dot(dir, sun);
    if (tan_radius <= 0.0 || along <= 0.0 || over_horizon(dir) < 0.0)
        return float3(0.0);
    float rim = length(cross(dir, sun)) / (along * tan_radius);
    return light * (SUN_DISK_GAIN * (1.0 - smoothstep(0.9, 1.1, rim)));
}

// What the eye sees towards dir: the sky and the sun in it.
float3 computed_sky<T : ISkyViewTexels>(T texels, float3 dir, float3 sun, float3 light, float tan_radius)
{
    return sky_view_radiance(texels, dir, sun) + sky_view_sun(dir, sun, light, tan_radius);
}
