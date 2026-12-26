import emitters;
import kernel_vectors;

// Every public emitters.slang function, one thread per case of vectors/emitters.json.

// Instances of two meshes in turn, one of `parts` glowing triangles and one of a single one, whose cells follow formulas.
struct SteppedEmitters : IEmitters
{
    uint instances;
    uint parts;
    EmitterCorners corners;

    uint emitter_instances()
    {
        return instances;
    }
    EmitterCell emitter_instance(uint index)
    {
        EmitterCell o = { 0.25 * float(index % 5u), (index + 3u) % instances, 0.125 * float(index % 4u), index % 2u * (parts + 1u) };
        return o;
    }
    EmitterCell emitter_triangle(uint index)
    {
        uint second = parts + 1u;
        uint head = index < second ? 0u : second;
        uint count = index < second ? parts : 1u;
        uint place = index - head - 1u;
        // Every third triangle glows, from the second one on.
        EmitterCell o = { 0.25 * float(index % 5u), (place + 2u) % count, 0.0625 * float(1u + index % 3u), 3u * place + 1u };
        EmitterCell counts = { 0.0, 0u, 0.0, count };
        return index == head ? counts : o;
    }
    // Every triangle a step away from the last, every instance a step above it.
    EmitterCorners emitter_corners(uint instance, uint triangle)
    {
        float3 step = float3(0.5 * float(triangle), float(instance), 0.0);
        EmitterCorners o;
        o.a = corners.a + step;
        o.b = corners.b + step;
        o.c = corners.c + step;
        return o;
    }
};

[shader("compute")]
[numthreads(1, 1, 1)]
void emitters_test_main(uint3 tid : SV_DispatchThreadID)
{
    VectorInputs inputs = vector_inputs(tid.x);
    SteppedEmitters table;
    table.instances = inputs.u32();
    table.parts = inputs.u32();
    table.corners.a = inputs.f32x3();
    table.corners.b = inputs.f32x3();
    table.corners.c = inputs.f32x3();
    float2 which = inputs.f32x2();
    float2 part = inputs.f32x2();
    float2 place = inputs.f32x2();
    uint instance = inputs.u32();
    uint triangle = inputs.u32();
    float chance = inputs.f32();
    float3 l = inputs.f32x3();
    float distance = inputs.f32();

    VectorOutputs outputs = vector_outputs(tid.x);
    float3 span = emitter_span(table.corners);
    outputs.put(span);
    outputs.put(density_over(chance, span));
    outputs.put(triangle_point(place));
    outputs.put(emitter_density(table, instance, triangle));
    EmitterPoint drawn = { 0u, 0u, float2(0.0), float3(0.0), float3(0.0), 0.0 };
    if (table.instances > 0u)
        drawn = draw_emitter(table, which, part, place);
    outputs.put(drawn.instance);
    outputs.put(drawn.triangle);
    outputs.put(drawn.barycentrics);
    outputs.put(drawn.position);
    outputs.put(drawn.normal);
    outputs.put(drawn.density);
    // The two halves of the estimate must agree on how densely a point is drawn.
    outputs.put(emitter_density(table, drawn.instance, drawn.triangle));
    outputs.put(emitter_pdf(drawn.density, drawn.normal, l, distance));
}
