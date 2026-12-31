import kernel_vectors;
import sky_table;

// Every public sky_table.slang function, one thread per case of vectors/sky_table.json.

// Cells that keep a draw by their column and hand it seven cells on, each with a share of its own.
struct SteppedTable : ISkyTable
{
    uint edge;
    float yaw;

    uint sky_table_edge()
    {
        return edge;
    }
    float share(uint index)
    {
        return 0.25 + 0.5 * float(index % 5u);
    }
    float4 sky_table_cell(uint index)
    {
        uint other = (index + 7u) % (6u * edge * edge);
        return float4(0.25 * float(index % 5u), float(other), share(index), share(other));
    }
    float sky_table_yaw()
    {
        return yaw;
    }
};

[shader("compute")]
[numthreads(1, 1, 1)]
void sky_table_test_main(uint3 tid : SV_DispatchThreadID)
{
    VectorInputs inputs = vector_inputs(tid.x);
    SteppedTable table;
    table.edge = inputs.u32();
    table.yaw = inputs.f32();
    float3 dir = inputs.f32x3();
    uint face = inputs.u32();
    float2 uv = inputs.f32x2();
    float share = inputs.f32();
    float2 pick = inputs.f32x2();
    float2 within = inputs.f32x2();

    VectorOutputs outputs = vector_outputs(tid.x);
    float3 looked = cube_direction(face, uv);
    outputs.put(looked);
    CubePlace back = cube_place(looked);
    outputs.put(back.face);
    outputs.put(back.uv);
    CubePlace place = cube_place(dir);
    outputs.put(place.face);
    outputs.put(place.uv);
    outputs.put(sky_cell_density(share, uv));
    outputs.put(sky_table_pdf(table, dir));
    SkyDraw drawn = { float3(0.0), 0.0 };
    if (table.edge > 0u)
        drawn = draw_sky(table, pick, within);
    outputs.put(drawn.direction);
    outputs.put(drawn.pdf);
    // The two halves of the estimate must agree on what a drawn direction's density is.
    outputs.put(table.edge > 0u ? sky_table_pdf(table, drawn.direction) : 0.0);
}
