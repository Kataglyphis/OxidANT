import kernel_vectors;
import light_tiles;

// Every public light_tiles.slang function, one thread per case of vectors/light_tiles.json; both renderers' runners check it.

// Every tile counts `count` lights; its offset names the tile and each index its slot, so the outputs show what was read.
struct PatternGrid : ITileLightGrid
{
    uint count;

    uint2 entry(uint tile)
    {
        return uint2(count, tile * 64u + 5u);
    }

    uint light(uint at)
    {
        return at * 3u + 1u;
    }
};

[shader("compute")]
[numthreads(1, 1, 1)]
void light_tiles_test_main(uint3 tid : SV_DispatchThreadID)
{
    VectorInputs inputs = vector_inputs(tid.x);
    float2 frag = inputs.f32x2();
    uint tileW = inputs.u32();
    uint tileH = inputs.u32();
    uint lightCount = inputs.u32();
    uint entryCount = inputs.u32();
    uint j = inputs.u32();

    PatternGrid grid = { entryCount };
    TileLights tile = tile_lights(grid, frag, tileW, tileH, lightCount);
    VectorOutputs outputs = vector_outputs(tid.x);
    outputs.put(tile.count);
    outputs.put(tile.offset);
    outputs.put(tile.listed ? 1u : 0u);
    outputs.put(tile_light_index(grid, tile, j));
}
