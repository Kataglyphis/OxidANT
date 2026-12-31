import path_estimator;

// A scene's glowing triangles as lights: one table picks an instance by its light, one a triangle of its mesh.

// A cell of either table, as kataglyphis_assets' emitter_table builds it.
struct EmitterCell
{
    float keep;   // the chance to keep a draw that lands here
    uint other;   // the cell that gets it otherwise
    float chance; // how often all draws together end here
    uint item;    // what it stands for
};

struct EmitterCorners
{
    float3 a;
    float3 b;
    float3 c;
};

// What a renderer gives of its glowing triangles; those without a cell are found by bounces alone.
interface IEmitters
{
    // The scene's instances, a cell each; 0 for no table, which draws nothing.
    uint emitter_instances();
    // An instance's cell; its item is the head of its mesh's triangles.
    EmitterCell emitter_instance(uint index);
    // A head, whose item counts the cells behind it, or one of those: its item is a triangle, in ascending order.
    EmitterCell emitter_triangle(uint index);
    // A triangle's corners in the world, as rays meet it now.
    EmitterCorners emitter_corners(uint instance, uint triangle);
}

// A point of a glowing triangle, drawn evenly over it.
struct EmitterPoint
{
    uint instance;
    uint triangle;
    float2 barycentrics; // of the second and the third corner
    float3 position;
    float3 normal;
    float density; // how densely draw_emitter picks the point, per area
};

// Twice the triangle's area along its normal.
float3 emitter_span(EmitterCorners corners)
{
    return cross(corners.b - corners.a, corners.c - corners.a);
}

// The floor keeps the density of a triangle a pose collapsed finite; it sends no light anyway.
float density_over(float chance, float3 span)
{
    return chance / max(0.5 * length(span), 1e-20);
}

// Barycentrics evenly over a triangle, neighbours from neighbours (Heitz 2019).
float2 triangle_point(float2 u)
{
    return u.y > u.x ? float2(0.5 * u.x, u.y - 0.5 * u.x) : float2(u.x - 0.5 * u.y, 0.5 * u.y);
}

// A point by its light from three uniform pairs: the instance, the triangle and the place on it. Needs a table.
EmitterPoint draw_emitter<T : IEmitters>(T table, float2 which, float2 part, float2 place)
{
    EmitterPoint o;
    o.instance = drawn_index(which.x, table.emitter_instances());
    EmitterCell of_instance = table.emitter_instance(o.instance);
    if (which.y >= of_instance.keep)
    {
        o.instance = of_instance.other;
        of_instance = table.emitter_instance(o.instance);
    }
    uint first = of_instance.item + 1u;
    EmitterCell of_triangle = table.emitter_triangle(first + drawn_index(part.x, table.emitter_triangle(of_instance.item).item));
    if (part.y >= of_triangle.keep)
        of_triangle = table.emitter_triangle(first + of_triangle.other);
    o.triangle = of_triangle.item;
    o.barycentrics = triangle_point(place);
    EmitterCorners corners = table.emitter_corners(o.instance, o.triangle);
    o.position = corners.a * (1.0 - o.barycentrics.x - o.barycentrics.y) + corners.b * o.barycentrics.x
                 + corners.c * o.barycentrics.y;
    float3 span = emitter_span(corners);
    o.normal = span / max(length(span), 1e-20);
    o.density = density_over(of_instance.chance * of_triangle.chance, span);
    return o;
}

// How densely draw_emitter picks each point of a triangle that a ray met, per area; 0 if it never does.
float emitter_density<T : IEmitters>(T table, uint instance, uint triangle)
{
    if (table.emitter_instances() == 0u)
        return 0.0;
    EmitterCell of_instance = table.emitter_instance(instance);
    if (of_instance.chance <= 0.0)
        return 0.0;
    uint low = of_instance.item + 1u;
    uint count = table.emitter_triangle(of_instance.item).item;
    // The last cell whose triangle is not past this one, halving what is left.
    while (count > 1u)
    {
        uint ahead = count / 2u;
        if (table.emitter_triangle(low + ahead).item <= triangle)
            low += ahead;
        count -= ahead;
    }
    EmitterCell of_triangle = table.emitter_triangle(low);
    if (of_triangle.item != triangle)
        return 0.0;
    return density_over(of_instance.chance * of_triangle.chance, emitter_span(table.emitter_corners(instance, triangle)));
}

// The density per steradian, seen from `distance` away along the unit `l`, of a point picked by `density` per area.
float emitter_pdf(float density, float3 normal, float3 l, float distance)
{
    return density * distance * distance / max(abs(dot(normal, l)), 1e-6);
}
