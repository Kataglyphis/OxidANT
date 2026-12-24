import hdr_safe;

// How both renderers' raster and deferred passes combine a surface point's lighting terms.

// What lighting needs of a surface point, whether a forward pass sampled it or a deferred pass read it back.
struct SurfacePoint
{
    float3 position;
    float3 n;
    float3 albedo;
    float metallic;
    // The dielectric's reflectance, as gltf_material.slang's materials carry it: surface_reflectance's third input.
    float4 dielectric;
    float roughness;
    float occlusion;
    float3 emissive;
};

// A plain dielectric's reflectance: 4 % at normal incidence (an index of refraction of 1.5), all of it at grazing angles.
static const float4 PLAIN_DIELECTRIC = float4(0.04, 0.04, 0.04, 1.0);

// rgb: the reflectance at normal incidence, a: at grazing angles. A metal's is its albedo, any other surface's its own.
float4 surface_reflectance(float3 albedo, float metallic, float4 dielectric)
{
    return lerp(dielectric, float4(albedo, 1.0), metallic);
}

// SSAO's factor on a surface's ambient and IBL light, never its direct light; a BLEND surface's texel lies behind it.
float screen_space_occlusion(float occlusion, float strength, bool blended)
{
    return blended ? 1.0 : lerp(1.0, saturate(occlusion), saturate(strength));
}

// The lit HDR colour: the sun's direct light shadowed by strength, then the unshadowed punctual, ambient and emissive.
float3 surface_lighting(float3 sunDirect, float sunVisibility, float shadowStrength, float3 punctual, float3 ambient,
    float3 emissive)
{
    return hdr_safe(sunDirect * lerp(1.0, sunVisibility, shadowStrength) + punctual + ambient + emissive);
}
