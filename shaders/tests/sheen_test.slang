import kernel_vectors;
import sheen;

// Every public sheen.slang function, one thread per case of vectors/sheen.json; both renderers' runners check it.

[shader("compute")]
[numthreads(1, 1, 1)]
void sheen_test_main(uint3 tid : SV_DispatchThreadID)
{
    VectorInputs inputs = vector_inputs(tid.x);
    float3 n = inputs.f32x3();
    float3 v = inputs.f32x3();
    float3 l = inputs.f32x3();
    float cosine = inputs.f32();
    float roughness = inputs.f32();

    VectorOutputs outputs = vector_outputs(tid.x);
    outputs.put(sheen_distribution(cosine, roughness));
    outputs.put(sheen_hiding(cosine, roughness));
    outputs.put(sheen_lobe(n, v, l, roughness));
    outputs.put(sheen_energy(cosine, roughness));
}
