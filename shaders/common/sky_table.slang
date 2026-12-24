import photo_sky;

// The sky's light as a table both path tracers draw directions from: an alias table over a cube map's texels.

// A renderer's table, as kataglyphis_assets' sky_table builds it, of what stands out in the sky its bounces find: no sun.
interface ISkyTable
{
    // Cells a side of each of the cube map's six faces; 0 for no table, which draws nothing.
    uint sky_table_edge();
    // Cell `index`, face by face and row by row: its chance to keep a draw, who gets it otherwise, both cells' shares.
    float4 sky_table_cell(uint index);
    // The yaw about up the sky turns its cube map by.
    float sky_table_yaw();
}

// A place on a cube map: the face in WebGPU's order, +X, -X, +Y, -Y, +Z, -Z, and its uv from the top left.
struct CubePlace
{
    uint face;
    float2 uv;
};

// A direction drawn from the table, and how densely the table draws there, per steradian.
struct SkyDraw
{
    float3 direction;
    float pdf;
};

float3 cube_direction(uint face, float2 uv)
{
    float a = 2.0 * uv.x - 1.0;
    float b = 1.0 - 2.0 * uv.y;
    float3 dir;
    switch (face)
    {
        case 0u: dir = float3(1.0, b, -a); break;
        case 1u: dir = float3(-1.0, b, a); break;
        case 2u: dir = float3(a, 1.0, -b); break;
        case 3u: dir = float3(a, -1.0, b); break;
        case 4u: dir = float3(a, b, 1.0); break;
        default: dir = float3(-a, b, -1.0); break;
    }
    return normalize(dir);
}

// Where cube_direction gives `dir`.
CubePlace cube_place(float3 dir)
{
    float3 along = abs(dir);
    CubePlace o;
    float2 at;
    if (along.x >= along.y && along.x >= along.z)
    {
        o.face = dir.x > 0.0 ? 0u : 1u;
        at = float2(dir.x > 0.0 ? -dir.z : dir.z, -dir.y) / along.x;
    }
    else if (along.y >= along.z)
    {
        o.face = dir.y > 0.0 ? 2u : 3u;
        at = float2(dir.x, dir.y > 0.0 ? dir.z : -dir.z) / along.y;
    }
    else
    {
        o.face = dir.z > 0.0 ? 4u : 5u;
        at = float2(dir.z > 0.0 ? dir.x : -dir.x, -dir.y) / along.z;
    }
    o.uv = 0.5 * at + 0.5;
    return o;
}

// The density per steradian at `uv` of a face, in a cell drawn `share` times as often as if all were drawn alike.
float sky_cell_density(float share, float2 uv)
{
    float2 at = 2.0 * uv - 1.0;
    // A face spans 4 / squared^1.5 steradians per unit of uv, and a cell 1 / 6 of the draws per unit times its share.
    float squared = 1.0 + dot(at, at);
    return share * squared * sqrt(squared) / 24.0;
}

// How densely draw_sky draws the unit direction `dir`, per steradian; 0 without a table.
float sky_table_pdf<T : ISkyTable>(T table, float3 dir)
{
    uint edge = table.sky_table_edge();
    if (edge == 0u)
        return 0.0;
    CubePlace place = cube_place(turn_about_up(dir, table.sky_table_yaw()));
    uint2 cell = min(uint2(place.uv * float(edge)), uint2(edge - 1u));
    return sky_cell_density(table.sky_table_cell((place.face * edge + cell.y) * edge + cell.x).z, place.uv);
}

// A direction by the sky's light, of a table with cells: the uniform `pick` finds the cell, `within` the place in it.
SkyDraw draw_sky<T : ISkyTable>(T table, float2 pick, float2 within)
{
    uint edge = table.sky_table_edge();
    uint cells = 6u * edge * edge;
    uint index = min(uint(pick.x * float(cells)), cells - 1u);
    float4 cell = table.sky_table_cell(index);
    // Its own number, not what is left of the first: that has too few bits for a cell's small chance.
    bool kept = pick.y < cell.x;
    if (!kept)
        index = uint(cell.y);
    uint row = index / edge;
    float2 uv = (float2(float(index % edge), float(row % edge)) + within) / float(edge);
    SkyDraw o;
    o.direction = turn_about_up(cube_direction(row / edge, uv), -table.sky_table_yaw());
    o.pdf = sky_cell_density(kept ? cell.z : cell.w, uv);
    return o;
}
