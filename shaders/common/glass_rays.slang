import layered_bounce;
import layered_brdf;
import path_integrator;
import surface_lighting;
import thin_film;
import transmission;

// How the ray-traced modes look through a transmissive surface: one ray through clear glass, a few through frosted.

// The rays a frosted surface sends on for a ray-traced pixel.
static const uint GLASS_RAYS = 8u;

// Whether a camera ray goes on through `s`; an unlit material shows its colour alone, as it does in every mode.
bool looks_through(TracedSurface s)
{
    return !s.unlit && s.layers.transmission > 0.0 && s.coverage == 1.0;
}

// The ways each of those rays is split into: dispersing glass sends every colour on alone.
uint glass_colors(SurfaceLayers layers)
{
    return layers.dispersion > 0.0 ? ALL_COLORS : 1u;
}

// The numbers that turn ray `ray` of a pixel in a frosted lobe. The pixel moves both: fixed widths would never reach its tail.
float2 glass_draw(uint ray, float turn)
{
    return float2((float(ray) + frac(64.0 * turn * 0.61803399)) / float(GLASS_RAYS), frac(float(ray) * 0.61803399 + turn));
}

// The fit once per hit: every light, the ambient and what lies behind glass share it.
float2 toward_eye(inout TracedSurface s, float3 v)
{
    // As the path tracer: a normal tilted away from the viewer bends nothing.
    if (s.layers.transmission > 0.0 && dot(s.normal, v) < 1e-4)
        s.normal = s.face_normal;
    SurfaceLayers layers = s.layers;
    float2 energy = layers_toward(layers, s.normal, v, s.roughness);
    film_toward(layers, surface_reflectance(s.albedo, s.metallic, s.dielectric), s.normal, v);
    s.layers = layers;
    return energy;
}

// Where a camera ray goes on behind a surface, and what is left of its light there.
struct GlassWay
{
    float3 origin;
    float3 direction;
    float3 left;
    // Whether it changed sides of a body, whose `absorption` then takes the last one's place.
    bool crossed;
    float3 absorption;
};

// The way of `color`, a channel or ALL_COLORS, through the glass at `s`, which toward_eye has seen; past total reflection it turns back.
GlassWay behind_glass(TracedSurface s, float3 v, float2 energy, float2 u, uint color)
{
    SurfaceLayers layers = s.layers;
    if (layers.dispersion > 0.0 && color < ALL_COLORS)
    {
        take_color(layers, color);
        glass_toward(layers, s.normal, v);
        s.layers = layers;
    }
    s.dielectric = dielectric_seen(s.dielectric, layers, s.normal);
    GlassWay way;
    way.left = float3(1.0);
    way.crossed = false;
    way.absorption = layers.absorption;
    if (dot(layers.through, layers.through) > 0.0)
    {
        way.left = through_share(s.albedo, s.metallic, hit_reflectance(s), energy, layers) * layers_transmission(layers);
        way.direction = through_direction(s.normal, layers, u);
        way.crossed = layers.thickness > 0.0;
    }
    else
        way.direction = reflect(-v, s.normal);
    way.origin = ray_start(s, way.direction);
    return way;
}
