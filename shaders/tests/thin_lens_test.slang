import camera_ray;
import kernel_vectors;
import thin_lens;

// Every public thin_lens.slang function, one thread per case of vectors/thin_lens.json.

[shader("compute")]
[numthreads(1, 1, 1)]
void thin_lens_test_main(uint3 tid : SV_DispatchThreadID)
{
    VectorInputs inputs = vector_inputs(tid.x);
    float4 row0 = inputs.f32x4();
    float4 row1 = inputs.f32x4();
    float4 row2 = inputs.f32x4();
    float4 row3 = inputs.f32x4();
    float2 ndc = inputs.f32x2();
    float radius = inputs.f32();
    float focus = inputs.f32();
    float2 u = inputs.f32x2();
    float4x4 clip_to_world = float4x4(row0, row1, row2, row3);

    VectorOutputs outputs = vector_outputs(tid.x);
    CameraRay ray = thin_lens_ray(clip_to_world, camera_ray(clip_to_world, ndc), radius, focus, u);
    outputs.put(ray.origin);
    outputs.put(ray.direction);
    outputs.put(ray.length);
}
