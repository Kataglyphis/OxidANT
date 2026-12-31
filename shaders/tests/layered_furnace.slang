import constants;
import layered_bounce;
import layered_brdf;
import path_estimator;
import sky_table;
import surface_lighting;
import transmission;

// A layered surface in a uniform sky of radiance 1, lit by its bounces alone and with a sky table, for layered_furnace.rs.

// The samples of one invocation, and the invocations of one surface.
static const uint FURNACE_SAMPLES = 4096u;
static const uint FURNACE_CHUNKS = 16u;

struct FurnaceSurface
{
    float4 normal;        // the shading normal; w: metallic
    float4 vertex_normal; // the face's and the coat's normal; w: roughness
    float4 view;          // towards the eye; w: the albedo
    float4 lobes;         // material_layers' two rows
    float4 sheen;
    float4 glass;         // lay_glass's first row; w: seen from outside
};

[vk::binding(0, 0)] StructuredBuffer<FurnaceSurface> furnaceSurfaces;
[vk::binding(1, 0)] StructuredBuffer<float4> furnaceCells;
// Means: the bounces' light, theirs and the table's together, the share of bounces that leave, layered_towards' density.
[vk::binding(2, 0)] RWStructuredBuffer<float4> furnaceResults;

struct FurnaceTable : ISkyTable
{
    uint edge;

    uint sky_table_edge()
    {
        return edge;
    }
    float4 sky_table_cell(uint index)
    {
        return furnaceCells[index];
    }
    float sky_table_yaw()
    {
        return 0.0;
    }
};

FurnaceTable furnace_table()
{
    uint count;
    uint stride;
    furnaceCells.GetDimensions(count, stride);
    FurnaceTable table;
    table.edge = uint(sqrt(float(count) / 6.0) + 0.5);
    return table;
}

[shader("compute")]
[numthreads(1, 1, 1)]
void cs_layered_furnace(uint3 id : SV_DispatchThreadID)
{
    FurnaceTable table = furnace_table();
    uint row = id.x / FURNACE_CHUNKS;
    FurnaceSurface given = furnaceSurfaces[row];
    float3 n = given.normal.xyz;
    float3 face_normal = given.vertex_normal.xyz;
    float3 v = given.view.xyz;
    float3 albedo = float3(given.view.w);
    float metallic = given.normal.w;
    float roughness = given.vertex_normal.w;
    SurfaceLayers layers = material_layers(given.lobes, given.sheen, face_normal, float4(1.0, 0.0, 0.0, 1.0), true);
    lay_glass(layers, given.glass, float4(0.0), roughness, given.glass.w > 0.5);
    float2 energy = layers_toward(layers, n, v, roughness);
    float4 reflectance = surface_reflectance(albedo, metallic, dielectric_seen(PLAIN_DIELECTRIC, layers, n));
    float4 sum = float4(0.0);
    for (uint i = 0u; i < FURNACE_SAMPLES; i++)
    {
        PathRng rng = path_rng_seed(row, (id.x % FURNACE_CHUNKS) * FURNACE_SAMPLES + i);
        Bounce next = layered_bounce(n, face_normal, v, albedo, metallic, roughness, reflectance, energy, layers, rng);
        float2 pick = rng_next_pair(rng);
        SkyDraw sky = draw_sky(table, pick, rng_next_pair(rng));
        Bounce asked = layered_towards(sky.direction, n, face_normal, v, albedo, metallic, roughness, reflectance, energy, layers);
        float both = next.weight.x * power_heuristic(next.pdf, sky_table_pdf(table, next.direction));
        if (sky.pdf > 0.0)
            both += asked.weight.x * (asked.pdf / sky.pdf * power_heuristic(sky.pdf, asked.pdf));
        float2 u = rng_next_pair(rng);
        float up = 2.0 * u.y - 1.0;
        float across = sqrt(max(1.0 - up * up, 0.0));
        float3 anywhere = float3(across * cos(2.0 * PI * u.x), across * sin(2.0 * PI * u.x), up);
        Bounce even = layered_towards(anywhere, n, face_normal, v, albedo, metallic, roughness, reflectance, energy, layers);
        sum += float4(next.weight.x, both, next.pdf > 0.0 ? 1.0 : 0.0, 4.0 * PI * even.pdf);
    }
    furnaceResults[id.x] = sum / float(FURNACE_SAMPLES);
}
