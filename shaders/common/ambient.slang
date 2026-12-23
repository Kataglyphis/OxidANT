import brdf;
import photo_sky;
import sky_model;

// The sky's share of a surface's light, which both renderers' raster and ray-traced modes add after shadowing.

// The split sum's combine: the diffuse lobe takes 1 - E_spec of the irradiance, the specular lobe E_spec of the reflection.
float3 ambient_split_sum(float3 irradiance, float3 reflection, float3 albedo, float metallic, float4 reflectance, float2 energy)
{
    float3 specularAlbedo = specular_albedo(energy, reflectance);
    float3 diffuse = saturate(float3(1.0) - specularAlbedo) * (1.0 - metallic) * albedo * irradiance;
    return diffuse + reflection * specularAlbedo;
}

// Without a baked environment; no sun disk: brdf_direct's lobe carries the sun, and its shadow must take the glint.
float3 analytic_ambient(float3 n, float3 v, float3 albedo, float metallic, float roughness, float4 reflectance, float2 energy)
{
    float3 irradiance = hemisphere_irradiance(n);
    float3 reflection = lerp(sky_gradient(reflect(-v, n)), irradiance, roughness * roughness);
    return ambient_split_sum(irradiance, reflection, albedo, metallic, reflectance, energy);
}

// A renderer's baked environment: its irradiance and prefiltered cubes and the split sum's table.
interface IAmbientMaps
{
    float3 irradiance(float3 n);
    // roughness picks the prefiltered mip.
    float3 reflection(float3 r, float roughness);
    float2 energy(float nDotV, float roughness);
}

// How much of a lobe about a direction this high lies below the horizon: a diffuse surface's at roughness 1.
float share_below_horizon(float height, float roughness)
{
    // A fit to the prefilter's GGX lobe, within 0.01 of the integral; at roughness 1 exactly (1 - height) / 2.
    float sharpness = 0.5 * (1.0 / max(roughness * roughness, 1e-4) + sqrt(roughness));
    return 0.5 - 0.5 * sharpness * height / sqrt(1.0 + (sharpness * sharpness - 1.0) * height * height);
}

// The sky's light on a surface: the baked maps, turned as the drawn sky is, over the ground, or the analytic sky.
float3 sky_ambient<M : IAmbientMaps>(M maps, bool baked, float sky_yaw, float3 ground, float3 n, float3 v,
    float3 albedo, float metallic, float roughness, float4 reflectance, float2 surfaceEnergy)
{
    // A uniform flag: every invocation takes one side, so none pays for the other's samples or sky.
    if (baked)
    {
        float2 energy = maps.energy(max(dot(n, v), 0.0), roughness);
        float3 r = reflect(-v, n);
        float3 irradiance = maps.irradiance(turn_about_up(n, sky_yaw)) + ground * share_below_horizon(n.y, 1.0);
        float3 reflection = maps.reflection(turn_about_up(r, sky_yaw), roughness)
                            + ground * share_below_horizon(r.y, roughness);
        return ambient_split_sum(irradiance, reflection, albedo, metallic, reflectance, energy);
    }
    return analytic_ambient(n, v, albedo, metallic, roughness, reflectance, surfaceEnergy);
}
