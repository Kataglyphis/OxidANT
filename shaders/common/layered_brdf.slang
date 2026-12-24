// A surface with the KHR_materials extensions' layers on it, lit; without one every function here is brdf.slang's.

import brdf;
import sheen;
import surface_lighting;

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

// Fills in what depends on the viewer, once per shading point; returns the base's energy, which the functions below take.
float2 layers_toward(inout SurfaceLayers layers, float3 n, float3 v, float roughness)
{
    if (layers.coat > 0.0)
    {
        // A smooth normal that turns away from the viewer has no lobe to shade, so the shading normal stands in.
        if (dot(layers.coat_normal, v) < 1e-4)
            layers.coat_normal = n;
        layers.coat_energy = ggx_energy(dot(layers.coat_normal, v), layers.coat_roughness);
    }
    if (has_sheen(layers))
        layers.sheen_seen = sheen_energy(dot(n, v), layers.sheen_roughness);
    return ggx_energy(dot(n, v), roughness);
}

// Whether light from `l` falls on the surface or on its coat, whose normals differ under a normal map.
bool layers_face(SurfaceLayers layers, float3 n, float3 l)
{
    return dot(n, l) > 0.0 || (layers.coat > 0.0 && dot(layers.coat_normal, l) > 0.0);
}

// f n.l times the radiance over all layers, the coat over the sheen over the base; `sampled` picks brdf_sampled's remap, else brdf_direct's.
float3 layered_brdf(float3 n, float3 v, float3 l, float3 albedo, float metallic, float roughness, float4 reflectance,
    float3 radiance, float2 energy, SurfaceLayers layers, bool sampled)
{
    float k = sampled ? smith_k_sampled(roughness) : smith_k_analytic(roughness);
    float3 below = brdf_smith_k(n, v, l, albedo, metallic, roughness, reflectance, radiance, k, energy);
    if (has_sheen(layers))
    {
        float3 fibres = layers.sheen * radiance * (sheen_lobe(n, v, l, layers.sheen_roughness) / max(layers.sheen_seen, 1.0));
        below = below * sheen_transmission(layers) + fibres;
    }
    if (layers.coat <= 0.0)
        return below;
    float coat_k = sampled ? smith_k_sampled(layers.coat_roughness) : smith_k_analytic(layers.coat_roughness);
    // A black dielectric: the coat reflects and has no colour of its own.
    float3 coat = brdf_smith_k(layers.coat_normal, v, l, float3(0.0), 0.0, layers.coat_roughness, PLAIN_DIELECTRIC,
        radiance, coat_k, layers.coat_energy);
    return below * coat_transmission(layers) + coat * layers.coat;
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
