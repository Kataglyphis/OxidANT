// The ambient light's shares where a scene hides the sky, from the grid kataglyphis_assets::sky_visibility bakes.

// The grid's parts, one behind the other along z: the open sky, the open ground, the lit surfaces before them.
static const int SKY_VISIBILITY_PARTS = 3;
// render_core::atmosphere::GROUND_ALBEDO: the lit part holds what surfaces send back, the ambient light the ground's light.
static const float SKY_GROUND_ALBEDO = 0.3;

// Where the grid lies; extent_cell.w is a cell's edge, 0 without a grid.
struct SkyVisibilityGrid
{
    // The rows that take a world position to 0..1 across the grid.
    float4 across;
    float4 up;
    float4 along;
    // xyz: the grid's edges in the space it was baked in.
    float4 extent_cell;
};

// A uniform's grid as a value: naga refuses a pointer into a uniform as an argument.
[ForceInline]
SkyVisibilityGrid sky_grid(SkyVisibilityGrid uniform_grid)
{
    SkyVisibilityGrid grid;
    grid.across = uniform_grid.across;
    grid.up = uniform_grid.up;
    grid.along = uniform_grid.along;
    grid.extent_cell = uniform_grid.extent_cell;
    return grid;
}

// A renderer's baked grid, filtered; its z spans every part.
interface ISkyVisibility
{
    float4 texel(float3 place);
};

// What a surface sees all around (`diffuse`) and where it mirrors: x the sky, y the lit ground, z lit surfaces in grounds.
struct SkySeen
{
    float3 diffuse;
    float3 mirror;
};

// Nothing stands in the way.
SkySeen sky_all_seen()
{
    SkySeen seen;
    seen.diffuse = float3(1.0, 1.0, 0.0);
    seen.mirror = float3(1.0, 1.0, 0.0);
    return seen;
}

// How high a diffuse surface's light comes in on average, in the half it takes it from.
float sky_mean_height(float height)
{
    return lerp(0.4244132, 2.0 / 3.0, height * height);
}

// One direction's shares off the three fits, `high` in place of its height and its sideways part shortened by `reach`.
float3 sky_shares(float4 sky, float4 ground, float4 lit, float3 toward, float high, float reach)
{
    float4 half_moments = float4(1.0, reach * toward.x, 2.0 * (high - 0.5), reach * toward.z);
    float3 shares = saturate(float3(dot(sky, half_moments), dot(ground, half_moments), dot(lit, float4(1.0, reach * toward))));
    return shares * float3(1.0, 1.0, 1.0 / SKY_GROUND_ALBEDO);
}

SkySeen sky_seen<V : ISkyVisibility>(V volume, SkyVisibilityGrid grid, float3 position, float3 n, float3 v,
    float roughness)
{
    float cell = grid.extent_cell.w;
    if (cell <= 0.0)
        return sky_all_seen();
    float3 extent = grid.extent_cell.xyz;
    float3x3 turn = float3x3(grid.across.xyz * extent.x, grid.up.xyz * extent.y, grid.along.xyz * extent.z);
    float3 normal = normalize(mul(turn, n));
    float3 mirror = normalize(mul(turn, reflect(-v, n)));
    float4 at = float4(position, 1.0);
    // Half a cell off the surface, so a wall's far side weighs less.
    float3 place = float3(dot(grid.across, at), dot(grid.up, at), dot(grid.along, at)) + normal * (0.5 * cell / extent);
    // Filtering may not reach into the next part.
    float rim = 0.5 * cell / extent.z;
    place.z = clamp(place.z, rim, 1.0 - rim);
    float parts = float(SKY_VISIBILITY_PARTS);
    float4 sky = volume.texel(float3(place.xy, place.z / parts));
    float4 ground = volume.texel(float3(place.xy, (place.z + 1.0) / parts));
    float4 lit = volume.texel(float3(place.xy, (place.z + 2.0) / parts));

    SkySeen seen;
    seen.diffuse = sky_shares(sky, ground, lit, normal, sky_mean_height(normal.y), 2.0 / 3.0);
    float height = lerp(abs(mirror.y), sky_mean_height(mirror.y), roughness);
    seen.mirror = sky_shares(sky, ground, lit, mirror, height, lerp(1.0, 2.0 / 3.0, roughness));
    return seen;
}
