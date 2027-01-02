import constants;
import gltf_material;
import hdr_safe;

// How both renderers' raster and deferred passes combine a surface point's lighting terms.

// What the KHR_materials extensions lay on a surface: no_layers() for a caller that knows of none.
struct SurfaceLayers
{
    // KHR_materials_clearcoat's factor, 0 without a coat, and the coat's own roughness.
    float coat;
    float coat_roughness;
    // The smooth normal the coat follows, facing the viewer: the material's normal map bends only what lies below.
    float3 coat_normal;
    // ggx_energy of the coat towards the viewer, which layered_brdf.slang's layers_toward fills in.
    float2 coat_energy;
    // KHR_materials_sheen's colour, black without one, its roughness and sheen_energy towards the viewer.
    float3 sheen;
    float sheen_roughness;
    float sheen_seen;
    // KHR_materials_anisotropy's strength, 0 without it, the way its highlights stretch and anisotropy.slang's widths.
    float anisotropy;
    float3 stretch;
    float2 stretch_alpha;
    // KHR_materials_transmission's share of the light, 0 for none, and transmission.slang's alpha of its lobe, 0 for clear glass.
    float transmission;
    float through_alpha;
    // KHR_materials_volume's thickness, 0 for a thin wall, the index behind the surface over the viewer's side's, 1 for that.
    float thickness;
    float bend;
    // KHR_materials_dispersion's 20 over the Abbe number, 0 where the glass bends every colour alike.
    float dispersion;
    // How much of each colour a unit behind the surface absorbs, and glass_toward's way.
    float3 absorption;
    float3 through;
    // KHR_materials_iridescence's share of the highlight, 0 without a film, its index and its nanometres.
    float film;
    float film_ior;
    float film_thickness;
    // What the base mirrors under the film as the viewer sees it, which thin_film.slang's film_toward fills in.
    float4 film_seen;
};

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
    SurfaceLayers layers;
};

// A plain dielectric's reflectance: 4 % at normal incidence (an index of refraction of 1.5), all of it at grazing angles.
static const float4 PLAIN_DIELECTRIC = float4(0.04, 0.04, 0.04, 1.0);

// rgb: the reflectance at normal incidence, a: at grazing angles. A metal's is its albedo, any other surface's its own.
float4 surface_reflectance(float3 albedo, float metallic, float4 dielectric)
{
    return lerp(dielectric, float4(albedo, 1.0), metallic);
}

SurfaceLayers no_layers()
{
    SurfaceLayers layers;
    layers.coat = 0.0;
    layers.coat_roughness = 0.0;
    layers.coat_normal = float3(0.0);
    layers.coat_energy = float2(0.0);
    layers.sheen = float3(0.0);
    layers.sheen_roughness = 0.0;
    layers.sheen_seen = 0.0;
    layers.anisotropy = 0.0;
    layers.stretch = float3(0.0);
    layers.stretch_alpha = float2(0.0);
    layers.transmission = 0.0;
    layers.through_alpha = 0.0;
    layers.thickness = 0.0;
    layers.dispersion = 0.0;
    layers.bend = 1.0;
    layers.absorption = float3(0.0);
    layers.through = float3(0.0);
    layers.film = 0.0;
    layers.film_ior = 1.0;
    layers.film_thickness = 0.0;
    layers.film_seen = float4(0.0);
    return layers;
}

bool has_sheen(SurfaceLayers layers)
{
    return max(layers.sheen.r, max(layers.sheen.g, layers.sheen.b)) > 0.0;
}

// Whether anything lies on the surface; without it every path shades as it did before there were layers.
bool has_layers(SurfaceLayers layers)
{
    return layers.coat > 0.0 || has_sheen(layers) || layers.anisotropy > 0.0 || layers.transmission > 0.0 || layers.film > 0.0;
}

// The layers of a material's rows (kataglyphis_assets' MaterialLayers) on a vertex frame as apply_normal_map takes it.
SurfaceLayers material_layers(float4 lobes, float4 sheen, float3 normal, float4 tangent, bool front_face)
{
    SurfaceLayers layers = no_layers();
    layers.coat = lobes.x;
    layers.coat_roughness = max(lobes.y, MIN_ROUGHNESS);
    layers.coat_normal = front_face ? normal : -normal;
    layers.sheen = sheen.rgb;
    layers.sheen_roughness = max(sheen.a, MIN_SHEEN_ROUGHNESS);
    layers.anisotropy = lobes.z;
    // Counter-clockwise from the tangent; a back face turns the whole frame round, which leaves the line it is.
    float3 t = normalize_or(tangent.xyz - normal * dot(normal, tangent.xyz), float3(0.0));
    layers.stretch = cos(lobes.w) * t + sin(lobes.w) * tangent.w * cross(normal, t);
    return layers;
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
