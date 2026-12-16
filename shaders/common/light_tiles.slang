import limits;

// The tile-light grid's lookup both renderers' punctual lighting loops through; the CPU binner is render_core's tile_grid.

// The lights one fragment shades: `count` from `offset` of the index list when `listed`, else lights 0..count.
struct TileLights
{
    uint count;
    uint offset;
    bool listed;
};

// Where a renderer keeps the grid: each tile's [count, offset] and the index list behind them.
interface ITileLightGrid
{
    uint2 entry(uint tile);
    uint light(uint at);
};

// A grid of no tiles (tileW 0) shades all `lightCount` lights, as does a tile that counts more than it lists.
TileLights tile_lights<G : ITileLightGrid>(G grid, float2 fragCoord, uint tileW, uint tileH, uint lightCount)
{
    TileLights lights = { lightCount, 0u, false };
    if (tileW == 0u || tileH == 0u)
        return lights;
    uint tx = min(uint(fragCoord.x) / uint(LIGHT_TILE_SIZE), tileW - 1u);
    uint ty = min(uint(fragCoord.y) / uint(LIGHT_TILE_SIZE), tileH - 1u);
    uint2 entry = grid.entry(ty * tileW + tx);
    // The binning is conservative, so an empty tile shades nothing; an overflowing one lists none and shades all.
    if (entry.x <= uint(MAX_LIGHTS_PER_TILE))
    {
        lights.count = entry.x;
        lights.offset = entry.y;
        lights.listed = true;
    }
    return lights;
}

// The light the `j`th iteration over `lights` shades.
uint tile_light_index<G : ITileLightGrid>(G grid, TileLights lights, uint j)
{
    return lights.listed ? grid.light(lights.offset + j) : j;
}
