import ambient;
import kernel_vectors;
import layered_brdf;
import sky_visibility;
import surface_lighting;

// Every public ambient.slang function, one thread per case of vectors/ambient.json; both renderers' runners check it.

// Maps that return their own arguments, rescaled, so the vectors check which lookups sky_ambient makes.
struct EchoMaps : IAmbientMaps
{
    float3 irradiance(float3 n)
    {
        return n * 0.5 + 0.5;
    }
    float3 reflection(float3 r, float roughness)
    {
        return (r * 0.5 + 0.5) * (1.0 - 0.5 * roughness);
    }
    float2 energy(float nDotV, float roughness)
    {
        return float2(0.5 * nDotV + 0.25, 0.1 * roughness);
    }
};

// A volume whose sky opens to one side, so the vectors check that each layer looks along its own normal.
struct SlopedVolume : ISkyVisibility
{
    float4 base;

    float4 texel(float3 place)
    {
        return base + float4(0.0, 0.1, 0.2, -0.1) * place.z;
    }
};

[shader("compute")]
[numthreads(1, 1, 1)]
void ambient_test_main(uint3 tid : SV_DispatchThreadID)
{
    VectorInputs inputs = vector_inputs(tid.x);
    float3 n = inputs.f32x3();
    float3 v = inputs.f32x3();
    float3 albedo = inputs.f32x3();
    float metallic = inputs.f32();
    float roughness = inputs.f32();
    float3 f0 = inputs.f32x3();
    float4 reflectance = float4(f0, inputs.f32());
    float2 energy = inputs.f32x2();
    float3 irradiance = inputs.f32x3();
    float3 reflection = inputs.f32x3();
    bool baked = inputs.u32() != 0u;
    float sky_yaw = inputs.f32();
    float3 ground = inputs.f32x3();
    SkySeen seen;
    seen.diffuse = inputs.f32x3();
    seen.mirror = inputs.f32x3();
    SlopedVolume volume;
    volume.base = inputs.f32x4();
    float4 lobes = inputs.f32x4();
    float4 sheen = inputs.f32x4();
    float3 vertex_normal = inputs.f32x3();
    float4 tangent = inputs.f32x4();
    float3 way = inputs.f32x3();
    EchoMaps maps;
    // A cube of ten units about the origin, in cells of half a unit.
    SkyVisibilityGrid grid;
    grid.across = float4(0.1, 0.0, 0.0, 0.5);
    grid.up = float4(0.0, 0.1, 0.0, 0.5);
    grid.along = float4(0.0, 0.0, 0.1, 0.5);
    grid.extent_cell = float4(10.0, 10.0, 10.0, 0.5);
    SurfaceLayers layers = material_layers(lobes, sheen, vertex_normal, tangent, true);
    float2 toward = layers_toward(layers, n, v, roughness);

    VectorOutputs outputs = vector_outputs(tid.x);
    outputs.put(ambient_split_sum(irradiance, reflection, albedo, metallic, reflectance, energy));
    outputs.put(analytic_ambient(n, v, albedo, metallic, roughness, reflectance, energy));
    outputs.put(sky_ambient(maps, baked, sky_yaw, ground, n, v, albedo, metallic, roughness, reflectance, energy));
    outputs.put(sky_ambient(maps, baked, sky_yaw, ground, n, v, albedo, metallic, roughness, reflectance, energy,
        seen));
    outputs.put(share_below_horizon(n.y, roughness));
    float3 aside = normalize(float3(v.z, v.y, v.x));
    SkyLight light = sky_light(maps, baked, sky_yaw, ground, n, aside, dot(n, v), roughness, energy, seen);
    outputs.put(light.irradiance);
    outputs.put(light.reflection);
    outputs.put(light.energy);
    outputs.put(layered_ambient(maps, baked, sky_yaw, ground, volume, grid, float3(1.0, 0.5, -2.0), n, v, albedo, metallic,
        roughness, reflectance, toward, layers));
    float3 bent = bent_normal(n, way);
    outputs.put(bent);
    outputs.put(layered_ambient(maps, baked, sky_yaw, ground, volume, grid, float3(1.0, 0.5, -2.0), n, v, albedo, metallic,
        roughness, reflectance, toward, layers, bent));
    SkyLight lit = surface_sky(maps, baked, sky_yaw, ground, volume, grid, float3(1.0, 0.5, -2.0), n, v, roughness, toward,
        layers, bent);
    outputs.put(lit.irradiance);
    outputs.put(lit.reflection);
    outputs.put(lit.energy);
}
