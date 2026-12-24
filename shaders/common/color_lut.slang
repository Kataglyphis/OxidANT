import aces;
import tonemappers;

// A colour grade as a cube of colours (.cube files), laid over the display-encoded picture by both renderers' post passes.

// The cube as a renderer binds it, red along x.
interface IColorLut
{
    float3 texel(int3 at);
};

// What the table shows for `encoded`, its nearest four colours blended (tetrahedral), so greys between its greys stay grey.
float3 lut_color<L : IColorLut>(L lut, int size, float3 encoded)
{
    float3 at = saturate(encoded) * float(size - 1);
    int3 cell = min(int3(at), int3(size - 2));
    float3 inside = at - float3(cell);
    float most = max(inside.x, max(inside.y, inside.z));
    float least = min(inside.x, min(inside.y, inside.z));
    float middle = inside.x + inside.y + inside.z - most - least;
    // From the cell's darkest corner to its brightest, one axis at a time, the furthest first.
    int3 first = inside.y >= inside.z ? int3(0, 1, 0) : int3(0, 0, 1);
    if (inside.x >= inside.y && inside.x >= inside.z)
        first = int3(1, 0, 0);
    int3 second = inside.y <= inside.x ? int3(1, 0, 1) : int3(0, 1, 1);
    if (inside.z <= inside.x && inside.z <= inside.y)
        second = int3(1, 1, 0);
    return lut.texel(cell) * (1.0 - most) + lut.texel(cell + first) * (most - middle)
           + lut.texel(cell + second) * (middle - least) + lut.texel(cell + 1) * least;
}

// The linear display colour under `strength` of the table's grade; `size` 0 is no table.
float3 graded<L : IColorLut>(L lut, int size, float strength, float3 display)
{
    if (size < 2 || strength <= 0.0)
        return display;
    float3 encoded = linear_to_srgb(display);
    return srgb_to_linear(saturate(lerp(encoded, lut_color(lut, size, encoded), strength)));
}
