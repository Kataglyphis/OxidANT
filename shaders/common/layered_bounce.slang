// The path tracers' bounce off a surface with layers; one without is path_estimator.slang's, number for number.

import anisotropy;
import brdf;
import constants;
import layered_brdf;
import path_estimator;
import surface_lighting;
import transmission;

// A smaller share of the light is what rounding leaves of none.
static const float LEAST_SHARE = 1e-6;

// The chance of a lobe with this share; one in ten at least, for left to the others' samples a narrow one sparkles.
float lobe_chance(float share)
{
    return share > LEAST_SHARE ? max(share, 0.1) : 0.0;
}

// The chance to sample each lobe by its share of the light: coat, base GGX, cosine, sheen; the transmitted one has the rest.
float4 layered_chances(float3 albedo, float metallic, float4 reflectance, float2 energy, SurfaceLayers layers)
{
    const float3 LUMA = float3(0.2126, 0.7152, 0.0722);
    float3 mirrored = specular_albedo(energy, reflectance);
    float3 scattered = saturate(float3(1.0) - mirrored) * (1.0 - metallic) * albedo * (1.0 - layers.transmission);
    float under_coat = coat_transmission(layers);
    float under_all = layers_transmission(layers);
    float4 share = float4(coat_albedo(layers), under_all * dot(mirrored, LUMA), under_all * dot(scattered, LUMA),
        under_coat * dot(sheen_albedo(layers), LUMA));
    float4 chances = float4(lobe_chance(share.x), lobe_chance(share.y), lobe_chance(share.z), lobe_chance(share.w));
    float through = under_all * dot(through_share(albedo, metallic, reflectance, energy, layers), LUMA);
    return chances / (chances.x + chances.y + chances.z + chances.w + lobe_chance(through));
}

// The chance layered_chances leaves the light that goes through; exactly 0 where none does, for there is no direction then.
float through_chance(float4 chances, SurfaceLayers layers)
{
    if (layers.transmission <= 0.0 || dot(layers.through, layers.through) <= 0.0)
        return 0.0;
    return saturate(1.0 - (chances.x + chances.y + chances.z + chances.w));
}

// The density base_direction draws the direction that mirrors v at h with.
float base_pdf(float3 n, float3 v, float3 h, float roughness, SurfaceLayers layers)
{
    if (layers.anisotropy > 0.0)
        return stretched_pdf(stretched_frame(n, layers.stretch, v), stretched_frame(n, layers.stretch, h), layers.stretch_alpha);
    return ggx_visible_normal_pdf(max(dot(n, v), 1e-4), max(dot(n, h), 0.0), roughness * roughness);
}

// The density layered_bounce draws `l` with, over all of its lobes.
float layered_pdf(float3 n, float3 v, float3 l, float roughness, SurfaceLayers layers, float4 chances)
{
    float3 h = normalize(v + l);
    // No lobe draws a half vector behind its own normal, and the coat's normal is not the base's.
    float mirrored = dot(n, h) > 0.0 ? chances.y * base_pdf(n, v, h, roughness, layers) : 0.0;
    float pdf = mirrored + chances.z * max(dot(n, l), 0.0) / PI;
    if (dot(n, l) > 0.0)
        pdf += chances.w / (2.0 * PI);
    float3 coat_n = layers.coat_normal;
    if (chances.x > 0.0 && dot(coat_n, h) > 0.0)
    {
        pdf += chances.x * ggx_visible_normal_pdf(max(dot(coat_n, v), 1e-4), max(dot(coat_n, h), 0.0),
            layers.coat_roughness * layers.coat_roughness);
    }
    return pdf + through_chance(chances, layers) * through_density(layers, n, l);
}

// v mirrored at a GGX microfacet of a surface along n; alpha is distribution_ggx's.
float3 mirrored_direction(float3 n, float3 v, float alpha, float2 u)
{
    float3 t;
    float3 b;
    orthonormal_basis(n, t, b);
    float3 h = sample_ggx_visible_normal(float3(dot(v, t), dot(v, b), dot(v, n)), alpha, u);
    return normalize(reflect(-v, h.x * t + h.y * b + h.z * n));
}

// v mirrored at a microfacet of the surface below the layers.
float3 base_direction(float3 n, float3 v, float roughness, SurfaceLayers layers, float2 u)
{
    if (layers.anisotropy <= 0.0)
        return mirrored_direction(n, v, roughness * roughness, u);
    float3 h = stretched_normal(stretched_frame(n, layers.stretch, v), layers.stretch_alpha, u);
    return normalize(reflect(-v, h.x * layers.stretch + h.y * cross(n, layers.stretch) + h.z * n));
}

// A cosine-weighted direction about n, as sample_bounce draws its own.
float3 scattered_direction(float3 n, float2 u)
{
    float theta = 2.0 * PI * u.x;
    float z = 2.0 * u.y - 1.0;
    float r = sqrt(max(1.0 - z * z, 0.0));
    float3 direction = n + float3(r * cos(theta), r * sin(theta), z);
    return normalize(dot(direction, direction) < 1e-8 ? n : direction);
}

// Where light that goes through the surface leads: straight on through clear glass, else about that; 0 past total reflection.
float3 through_direction(float3 n, SurfaceLayers layers, float2 u)
{
    if (layers.through_alpha <= 0.0 || dot(layers.through, layers.through) <= 0.0)
        return -layers.through;
    float3 mirrored = mirrored_direction(n, layers.through, layers.through_alpha, u);
    return mirrored - n * (2.0 * max(dot(n, mirrored), 0.0));
}

// Any direction over the surface alike: the sheen's rim lies where a cosine lobe has few samples.
float3 even_direction(float3 n, float2 u)
{
    float3 t;
    float3 b;
    orthonormal_basis(n, t, b);
    float phi = 2.0 * PI * u.x;
    float across = sqrt(max(1.0 - u.y * u.y, 0.0));
    return normalize(across * cos(phi) * t + across * sin(phi) * b + u.y * n);
}

// bounce_towards over the layers: any lobe could have drawn the direction, so the density is that of all.
Bounce layered_towards(float3 direction, float3 n, float3 face_normal, float3 v, float3 albedo, float metallic, float roughness,
    float4 reflectance, float2 energy, SurfaceLayers layers)
{
    if (!has_layers(layers))
        return bounce_towards(direction, n, face_normal, v, albedo, metallic, roughness, reflectance, energy);
    Bounce o;
    o.direction = normalize(direction);
    o.weight = float3(0.0);
    o.pdf = 0.0;
    float side = goes_through(layers, n, o.direction) ? -1.0 : 1.0;
    // Past the face normal light would leak through the surface; past both shading normals there is no lobe.
    if (dot(face_normal, o.direction) * side <= 0.0 || !layers_face(layers, n, o.direction))
        return o;
    float4 chances = layered_chances(albedo, metallic, reflectance, energy, layers);
    o.pdf = layered_pdf(n, v, o.direction, roughness, layers, chances);
    o.weight = layered_sampled(n, v, o.direction, albedo, metallic, roughness, reflectance, energy, layers) / max(o.pdf, 1e-6);
    return o;
}

// sample_bounce over the layers: one lobe picked, the direction weighed by the density of all.
Bounce layered_bounce(float3 n, float3 face_normal, float3 v, float3 albedo, float metallic, float roughness,
    float4 reflectance, float2 energy, SurfaceLayers layers, inout PathRng rng)
{
    if (!has_layers(layers))
        return sample_bounce(n, face_normal, v, albedo, metallic, roughness, reflectance, energy, rng);
    float4 chances = layered_chances(albedo, metallic, reflectance, energy, layers);
    float2 u = rng_next_pair(rng);
    float glossy = chances.x + chances.y;
    float through = through_chance(chances, layers);
    float3 direction;
    if (through > 0.0 && u.x >= 1.0 - through)
    {
        direction = through_direction(n, layers, float2(saturate((u.x - 1.0 + through) / through), u.y));
        // No other lobe finds clear glass's one way, so its share over its chance is all there is to weigh.
        if (layers.through_alpha <= 0.0)
        {
            Bounce clear;
            clear.direction = direction;
            clear.pdf = CLEAR_DENSITY;
            clear.weight = through_share(albedo, metallic, reflectance, energy, layers) * (layers_transmission(layers) / through)
                           * (dot(face_normal, direction) < 0.0 ? 1.0 : 0.0);
            return clear;
        }
    }
    else if (u.x < chances.x)
        direction = mirrored_direction(layers.coat_normal, v, layers.coat_roughness * layers.coat_roughness,
            float2(u.x / chances.x, u.y));
    else if (u.x < glossy)
        direction = base_direction(n, v, roughness, layers, float2((u.x - chances.x) / chances.y, u.y));
    else if (u.x < glossy + chances.z || chances.w <= 0.0)
        direction = scattered_direction(n, float2(saturate((u.x - glossy) / max(chances.z, 1e-6)), u.y));
    else
        direction = even_direction(n, float2(saturate((u.x - glossy - chances.z) / chances.w), u.y));
    return layered_towards(direction, n, face_normal, v, albedo, metallic, roughness, reflectance, energy, layers);
}
