import vertex_pose;
import kernel_vectors;

// Every public vertex_pose.slang function, one thread per case of vectors/vertex_pose.json; both renderers' runners check it.

float4x4 matrix_input(inout VectorInputs inputs)
{
    float4 row0 = inputs.f32x4();
    float4 row1 = inputs.f32x4();
    float4 row2 = inputs.f32x4();
    float4 row3 = inputs.f32x4();
    return float4x4(row0, row1, row2, row3);
}

[shader("compute")]
[numthreads(1, 1, 1)]
void vertex_pose_test_main(uint3 tid : SV_DispatchThreadID)
{
    VectorInputs inputs = vector_inputs(tid.x);
    float4x4 joint0 = matrix_input(inputs);
    float4x4 joint1 = matrix_input(inputs);
    float4x4 joint2 = matrix_input(inputs);
    float4x4 joint3 = matrix_input(inputs);
    float4 weights = inputs.f32x4();
    float3 normal = inputs.f32x3();
    float4 tangent = inputs.f32x4();
    float3 to_viewer = inputs.f32x3();
    bool unsure = inputs.u32() != 0u;

    // An unweighted vertex has no blend, so its own matrix stands in, as in both renderers.
    float4x4 model = joint0;
    if (is_weighted(weights)) model = blend_joints(joint0, joint1, joint2, joint3, weights);
    VectorOutputs outputs = vector_outputs(tid.x);
    outputs.put(is_weighted(weights) ? 1u : 0u);
    outputs.put(model[0]);
    outputs.put(model[1]);
    outputs.put(model[2]);
    outputs.put(model[3]);
    outputs.put(posed_normal((float3x3)model, normal));
    outputs.put(posed_tangent((float3x3)model, tangent));
    outputs.put(shows_front(true, unsure, normal, to_viewer) ? 1u : 0u);
    outputs.put(shows_front(false, unsure, normal, to_viewer) ? 1u : 0u);
}
