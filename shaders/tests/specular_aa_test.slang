import kernel_vectors;
import specular_aa;

// Every public specular_aa.slang function, one thread per case of vectors/specular_aa.json.

[shader("compute")]
[numthreads(1, 1, 1)]
void specular_aa_test_main(uint3 tid : SV_DispatchThreadID)
{
    VectorInputs inputs = vector_inputs(tid.x);
    float roughness = inputs.f32();
    float3 across = inputs.f32x3();
    float3 down = inputs.f32x3();

    VectorOutputs outputs = vector_outputs(tid.x);
    outputs.put(roughness_over_pixel(roughness, across, down));
}
