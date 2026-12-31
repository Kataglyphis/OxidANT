import hdr_display;
import kernel_vectors;

// Every public hdr_display.slang function, one thread per case of vectors/hdr_display.json.

[shader("compute")]
[numthreads(1, 1, 1)]
void hdr_display_test_main(uint3 tid : SV_DispatchThreadID)
{
    VectorInputs inputs = vector_inputs(tid.x);
    float3 mapped = inputs.f32x3();
    float peak = inputs.f32();
    float3 encoded = inputs.f32x3();
    float4 ui = float4(inputs.f32x3(), inputs.f32());
    float white = inputs.f32();

    VectorOutputs outputs = vector_outputs(tid.x);
    outputs.put(hdr_highlights(mapped, peak));
    outputs.put(hdr_surface(encoded, ui, white));
}
