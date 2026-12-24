import contact_shadow;
import kernel_vectors;

// Every public contact_shadow.slang function, one thread per case of vectors/contact_shadow.json.

// A caster from the share `front` of the walk to `back`, behind whose surface the walk sinks by `slope` per share.
struct OneCaster : IContactDepth
{
    float front;
    float back;
    float slope;

    float buried(float along)
    {
        return along > front && along < back ? slope * (along - front) : -1.0;
    }
};

[shader("compute")]
[numthreads(1, 1, 1)]
void contact_shadow_test_main(uint3 tid : SV_DispatchThreadID)
{
    VectorInputs inputs = vector_inputs(tid.x);
    float buried = inputs.f32();
    float reach = inputs.f32();
    float along = inputs.f32();
    OneCaster caster;
    caster.front = inputs.f32();
    caster.back = inputs.f32();
    caster.slope = inputs.f32();
    float shift = inputs.f32();

    VectorOutputs outputs = vector_outputs(tid.x);
    outputs.put(contact_hidden(buried, reach, along));
    outputs.put(contact_visibility(caster, reach, shift));
}
