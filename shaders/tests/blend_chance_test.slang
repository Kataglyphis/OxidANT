import blend_chance;
import kernel_vectors;
import path_estimator;

// Every public blend_chance.slang function, one thread per case of vectors/blend_chance.json.

[shader("compute")]
[numthreads(1, 1, 1)]
void blend_chance_test_main(uint3 tid : SV_DispatchThreadID)
{
    VectorInputs inputs = vector_inputs(tid.x);
    PathRng rng;
    rng.seed = inputs.u32();
    rng.index = inputs.u32();
    rng.dimension = inputs.u32();
    uint ray = inputs.u32();
    uint choice = inputs.u32();
    uint mesh = inputs.u32();
    uint primitive = inputs.u32();
    float alpha = inputs.f32();
    float t = inputs.f32();

    VectorOutputs outputs = vector_outputs(tid.x);
    uint chosen = blend_choice(rng, ray);
    outputs.put(chosen);
    outputs.put(passes_blend(choice, mesh, primitive, alpha) ? 1u : 0u);
    outputs.put(passes_blend(chosen, mesh, primitive, alpha) ? 1u : 0u);
    outputs.put(behind_blend(t));
}
