import kernel_vectors;
import sun_disk;

// Every public sun_disk.slang function, one thread per case of vectors/sun_disk.json.

[shader("compute")]
[numthreads(1, 1, 1)]
void sun_disk_test_main(uint3 tid : SV_DispatchThreadID)
{
    VectorInputs inputs = vector_inputs(tid.x);
    float2 u = inputs.f32x2();
    float3 l = inputs.f32x3();
    float tanRadius = inputs.f32();
    float2 at = inputs.f32x2();
    uint index = inputs.u32();
    float turn = inputs.f32();
    uint traced = inputs.u32();
    uint lit = inputs.u32();

    VectorOutputs outputs = vector_outputs(tid.x);
    outputs.put(unit_disk_point(u));
    outputs.put(sun_disk_direction(l, tanRadius, at));
    outputs.put(sun_ray_count(tanRadius));
    outputs.put(sun_ray_point(index, turn));
    outputs.put(sun_rays_agree(traced, lit) ? 1u : 0u);
}
