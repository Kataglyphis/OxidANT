import path_estimator;

// glTF BLEND for a ray: it passes a surface as often as the surface leaves uncovered, so the mean of many rays is the blend.

// What decides which blended surfaces a ray meets. All of them, as shadows take them in every mode:
static const uint MEETS_EVERY_BLEND = 0u;
// Those that cover more than half of what lies behind them: what a pixel's depth and normal stand for.
static const uint MEETS_MOST_BLENDS = 1u;
// Every one that raster draws, so not the back of glass with one side, nor what covers nothing.
static const uint MEETS_SEEN_BLENDS = 2u;
// The ray tracer looks through so many surfaces less one; the last one counts as solid.
static const uint BLEND_LAYERS = 8u;

// The choice of ray `ray` of a path at this point of its numbers. It draws none, so a path without glass stays as it was.
uint blend_choice(PathRng rng, uint ray)
{
    return mix_bits(rng.seed ^ mix_bits(rng.index ^ mix_bits(rng.dimension * 4u + ray))) | 4u;
}

// Whether a ray of that choice passes a blended triangle; the same in whatever order a traversal comes to its triangles.
bool passes_blend(uint choice, uint mesh, uint primitive, float alpha)
{
    if (choice == MEETS_EVERY_BLEND)
        return false;
    float drawn = float(mix_bits(choice ^ mix_bits(primitive ^ mix_bits(mesh))) >> 8u) / 16777216.0;
    float fixed_chance = choice == MEETS_MOST_BLENDS ? 0.5 : 0.0;
    return (choice <= MEETS_SEEN_BLENDS ? fixed_chance : drawn) >= alpha;
}

// Where a ray that met a surface at `t` goes on behind it.
float behind_blend(float t)
{
    return t * 1.00001 + 1e-6;
}
