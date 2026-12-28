import kernel_vectors;
import sky_visibility;

// Every public sky_visibility.slang function, one thread per case of vectors/sky_visibility.json.

// A volume that is linear in the place, so the vectors check where each part is looked up.
struct EchoVolume : ISkyVisibility
{
    float4 base;

    float4 texel(float3 place)
    {
        return base + float4(0.3, -0.2, 0.1, 0.25) * place.x + float4(-0.1, 0.2, 0.3, -0.3) * place.y
               + float4(-0.4, 0.3, -0.2, 0.2) * place.z;
    }
};

[shader("compute")]
[numthreads(1, 1, 1)]
void sky_visibility_test_main(uint3 tid : SV_DispatchThreadID)
{
    VectorInputs inputs = vector_inputs(tid.x);
    EchoVolume volume;
    volume.base = inputs.f32x4();
    SkyVisibilityGrid grid;
    grid.across = inputs.f32x4();
    grid.up = inputs.f32x4();
    grid.along = inputs.f32x4();
    grid.extent_cell = inputs.f32x4();
    float3 position = inputs.f32x3();
    float3 n = inputs.f32x3();
    float3 v = inputs.f32x3();
    float roughness = inputs.f32();

    VectorOutputs outputs = vector_outputs(tid.x);
    SkySeen all = sky_all_seen();
    outputs.put(all.diffuse);
    outputs.put(all.mirror);
    outputs.put(sky_mean_height(n.y));
    outputs.put(sky_shares(volume.base, grid.across, grid.up, n, abs(n.y), roughness));
    SkySeen seen = sky_seen(volume, grid, position, n, v, roughness);
    outputs.put(seen.diffuse);
    outputs.put(seen.mirror);
    SkyVisibilityGrid copied = sky_grid(grid);
    outputs.put(copied.across);
    outputs.put(copied.up);
    outputs.put(copied.along);
    outputs.put(copied.extent_cell);
}
