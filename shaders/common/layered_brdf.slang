// A surface with the KHR_materials extensions' layers on it, lit; without one every function here is brdf.slang's.

import anisotropy;
import brdf;
import sheen;
import surface_lighting;
import transmission;

// The share of the light towards the viewer the coat keeps from what lies below: its own directional albedo.
float coat_albedo(SurfaceLayers layers)
{
    return layers.coat * specular_albedo(layers.coat_energy, PLAIN_DIELECTRIC).x;
}

// What the coat lets through of the light from below it, the surface's own emission included.
float coat_transmission(SurfaceLayers layers)
{
    return 1.0 - coat_albedo(layers);
}

// What a sheen returns of a uniform sky towards the viewer; never more than fell on it.
float3 sheen_albedo(SurfaceLayers layers)
{
    return layers.sheen * min(layers.sheen_seen, 1.0);
}

// The share of the light from below the sheen that its fibres let through, one for all colours as the extension asks.
float sheen_transmission(SurfaceLayers layers)
{
    float3 kept = sheen_albedo(layers);
    return 1.0 - max(kept.r, max(kept.g, kept.b));
}

// The share of the base's light that gets out past all layers.
float layers_transmission(SurfaceLayers layers)
{
    return coat_transmission(layers) * sheen_transmission(layers);
}

// What the whole surface returns of a uniform sky towards the viewer, whose base alone would return `below`.
float3 layered_albedo(float3 below, SurfaceLayers layers)
{
    return below * layers_transmission(layers) + sheen_albedo(layers) * coat_transmission(layers) + coat_albedo(layers);
}

// The coat's part of layers_toward, all that coat_transmission needs.
void coat_toward(inout SurfaceLayers layers, float3 n, float3 v)
{
    if (layers.coat <= 0.0)
        return;
    // A smooth normal that turns away from the viewer has no lobe to shade, so the shading normal stands in.
    if (dot(layers.coat_normal, v) < 1e-4)
        layers.coat_normal = n;
    layers.coat_energy = ggx_energy(dot(layers.coat_normal, v), layers.coat_roughness);
}

// Fills in what depends on the viewer, once per shading point; returns the base's energy for the functions below.
float2 layers_toward(inout SurfaceLayers layers, float3 n, float3 v, float roughness)
{
    coat_toward(layers, n, v);
    if (has_sheen(layers))
        layers.sheen_seen = sheen_energy(dot(n, v), layers.sheen_roughness);
    if (layers.transmission > 0.0)
        glass_toward(layers, n, v);
    if (layers.anisotropy > 0.0)
    {
        float3 stretch = layers.stretch - n * dot(n, layers.stretch);
        // A mesh without tangents, or a normal along them, names no direction: the lobe stays round.
        if (dot(stretch, stretch) < 1e-4)
            layers.anisotropy = 0.0;
        else
        {
            layers.stretch = normalize(stretch);
            layers.stretch_alpha = stretched_alpha(roughness, layers.anisotropy);
            return stretched_energy(stretched_frame(n, layers.stretch, v), layers.stretch_alpha);
        }
    }
    return ggx_energy(dot(n, v), roughness);
}

// Whether light from `l` falls on the surface, on its coat, whose normals differ under a normal map, or through it.
bool layers_face(SurfaceLayers layers, float3 n, float3 l)
{
    return dot(n, l) > 0.0 || goes_through(layers, n, l) || (layers.coat > 0.0 && dot(layers.coat_normal, l) > 0.0);
}

// brdf_smith_k of the surface below the layers, whose lobe KHR_materials_anisotropy stretches.
float3 base_brdf(float3 n, float3 v, float3 l, float3 albedo, float metallic, float roughness, float4 reflectance,
    float3 radiance, float2 energy, SurfaceLayers layers, bool sampled)
{
    if (layers.anisotropy > 0.0)
        return stretched_brdf(stretched_frame(n, layers.stretch, v), stretched_frame(n, layers.stretch, l), albedo, metallic,
            layers.stretch_alpha, reflectance, radiance, energy, sampled);
    float k = sampled ? smith_k_sampled(roughness) : smith_k_analytic(roughness);
    return brdf_smith_k(n, v, l, albedo, metallic, roughness, reflectance, radiance, k, energy);
}

// f n.l times the radiance: coat over sheen over base; `sampled` picks brdf_sampled's remap, not brdf_direct's.
float3 layered_brdf(float3 n, float3 v, float3 l, float3 albedo, float metallic, float roughness, float4 reflectance,
    float3 radiance, float2 energy, SurfaceLayers layers, bool sampled)
{
    float3 below;
    if (goes_through(layers, n, l))
        below = through_share(albedo, metallic, reflectance, energy, layers) * radiance * through_density(layers, n, l);
    else
        below = base_brdf(n, v, l, albedo * (1.0 - layers.transmission), metallic, roughness, reflectance, radiance, energy, layers,
            sampled);
    if (has_sheen(layers))
    {
        float3 fibres = layers.sheen * radiance * (sheen_lobe(n, v, l, layers.sheen_roughness) / max(layers.sheen_seen, 1.0));
        below = below * sheen_transmission(layers) + fibres;
    }
    if (layers.coat <= 0.0)
        return below;
    // Straight through there is no half vector, and light from behind meets no coat.
    if (dot(layers.coat_normal, l) <= 0.0)
        return below * coat_transmission(layers);
    float coat_k = sampled ? smith_k_sampled(layers.coat_roughness) : smith_k_analytic(layers.coat_roughness);
    // A black dielectric: the coat reflects and has no colour of its own.
    float3 coat = brdf_smith_k(layers.coat_normal, v, l, float3(0.0), 0.0, layers.coat_roughness, PLAIN_DIELECTRIC,
        radiance, coat_k, layers.coat_energy);
    return below * coat_transmission(layers) + coat * layers.coat;
}

// What a raster mode shows of the picture behind a transmissive surface; a body's far side takes its share once more.
float3 layered_view_through(float3 albedo, float metallic, float4 reflectance, float2 energy, SurfaceLayers layers)
{
    if (dot(layers.through, layers.through) <= 0.0)
        return float3(0.0);
    float3 left = through_share(albedo, metallic, reflectance, energy, layers) * layers_transmission(layers);
    return layers.thickness > 0.0 ? left * left * body_left(layers.absorption, layers.thickness) : left;
}

// brdf_direct over all layers.
float3 layered_direct(float3 n, float3 v, float3 l, float3 albedo, float metallic, float roughness, float4 reflectance,
    float3 radiance, float2 energy, SurfaceLayers layers)
{
    return layered_brdf(n, v, l, albedo, metallic, roughness, reflectance, radiance, energy, layers, false);
}

// brdf_sampled over all layers.
float3 layered_sampled(float3 n, float3 v, float3 l, float3 albedo, float metallic, float roughness, float4 reflectance,
    float2 energy, SurfaceLayers layers)
{
    return layered_brdf(n, v, l, albedo, metallic, roughness, reflectance, float3(1.0), energy, layers, true);
}
