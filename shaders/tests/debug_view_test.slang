import debug_view;
import kernel_vectors;

// Every public debug_view.slang function, one thread per case of vectors/debug_view.json.

[shader("compute")]
[numthreads(1, 1, 1)]
void debug_view_test_main(uint3 tid : SV_DispatchThreadID)
{
    VectorInputs inputs = vector_inputs(tid.x);
    uint view = inputs.u32();
    SurfacePoint s;
    s.position = float3(0.0);
    s.n = inputs.f32x3();
    s.albedo = inputs.f32x3();
    s.metallic = inputs.f32();
    s.roughness = inputs.f32();
    s.occlusion = inputs.f32();
    s.emissive = inputs.f32x3();
    s.dielectric = inputs.f32x4();
    float viewDepth = inputs.f32();
    float reach = inputs.f32();
    int cascade = inputs.i32();

    VectorOutputs outputs = vector_outputs(tid.x);
    outputs.put(debug_code(s.n));
    outputs.put(debug_nearness(viewDepth, reach));
    outputs.put(debug_cascade_code(cascade));
    outputs.put(debug_view_color(view, s, viewDepth, reach, cascade));
}
