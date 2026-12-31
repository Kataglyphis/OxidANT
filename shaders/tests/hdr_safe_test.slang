import hdr_safe;
import kernel_vectors;

// Every public hdr_safe.slang function, one thread per case of vectors/hdr_safe.json; both renderers' runners check it.

[shader("compute")]
[numthreads(1, 1, 1)]
void hdr_safe_test_main(uint3 tid : SV_DispatchThreadID)
{
    VectorInputs inputs = vector_inputs(tid.x);
    // Bits, so a case can hand it NaN and the infinities, which JSON cannot spell.
    uint x = inputs.u32();
    uint y = inputs.u32();
    uint z = inputs.u32();
    float limit = inputs.f32();

    VectorOutputs outputs = vector_outputs(tid.x);
    outputs.put(hdr_safe(asfloat(uint3(x, y, z))));
    outputs.put(clamp_sample(hdr_safe(asfloat(uint3(x, y, z))), limit));
    outputs.put(is_finite(asfloat(x)) ? 1u : 0u);
    outputs.put(is_finite(asfloat(y)) ? 1u : 0u);
    outputs.put(is_finite(asfloat(z)) ? 1u : 0u);
}
