import color_lut;
import kernel_vectors;

// Every public color_lut.slang function, one thread per case of vectors/color_lut.json.

// A table whose colours bend and mix, so that no other corner of a cell gives the same.
struct BentTable : IColorLut
{
    int size;

    float3 texel(int3 at)
    {
        float3 c = float3(at) / float(size - 1);
        return c * c * 0.75 + c.zxy * 0.25;
    }
};

[shader("compute")]
[numthreads(1, 1, 1)]
void color_lut_test_main(uint3 tid : SV_DispatchThreadID)
{
    VectorInputs inputs = vector_inputs(tid.x);
    int size = inputs.i32();
    float3 encoded = inputs.f32x3();
    float strength = inputs.f32();
    float3 display = inputs.f32x3();

    BentTable table;
    table.size = max(size, 2);
    VectorOutputs outputs = vector_outputs(tid.x);
    outputs.put(lut_color(table, table.size, encoded));
    outputs.put(graded(table, size, strength, display));
}
