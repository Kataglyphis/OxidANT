import anisotropy;
import brdf;
import layered_brdf;
import photo_sky;
import sky_model;
import sky_visibility;
import surface_lighting;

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

// Where the sky's diffuse light on a surface comes from: about `n`, less gtao.slang's gtao_visible_way of what is hidden.
float3 bent_normal(float3 n, float3 way)
{
    // The whole sky's light comes in by 2/3 of the normal.
    float3 left = n * (2.0 / 3.0) - way;
    // Light comes from over the surface, whatever the image's noise says.
    left += n * max(0.05 - dot(left, n), 0.0);
    return normalize(left);
}

// The sky's light on a surface before its material: from all around, from where it mirrors, and what its lobe keeps.
struct SkyLight
{
    float3 irradiance;
    float3 reflection;
    float2 energy;
};

// The baked maps' light, turned as the drawn sky is, over the ground, or the analytic sky's, as far as `seen` lets it.
SkyLight sky_light<M : IAmbientMaps>(M maps, bool baked, float sky_yaw, float3 ground, float3 n, float3 r, float n_dot_v,
    float roughness, float2 surfaceEnergy, SkySeen seen)
{
    float down = share_below_horizon(n.y, 1.0);
    float aside = share_below_horizon(r.y, roughness);
    float2 energy = surfaceEnergy;
    float3 irradiance, reflection, lit;
    // A uniform flag: every invocation takes one side, so none pays for the other's samples or sky.
    if (baked)
    {
        energy = maps.energy(max(n_dot_v, 0.0), roughness);
        irradiance = maps.irradiance(turn_about_up(n, sky_yaw));
        reflection = maps.reflection(turn_about_up(r, sky_yaw), roughness);
        lit = ground;
        // Without a ground of its own beside it the environment holds one, which its lower half shows.
        if (all(ground <= 0.0))
        {
            irradiance *= lerp(seen.diffuse.x, seen.diffuse.y, down);
            reflection *= lerp(seen.mirror.x, seen.mirror.y, aside);
            if (max(seen.diffuse.z, seen.mirror.z) > 0.0)
                lit = maps.irradiance(float3(0.0, -1.0, 0.0));
        }
        else
        {
            irradiance = irradiance * seen.diffuse.x + ground * (down * seen.diffuse.y);
            reflection = reflection * seen.mirror.x + ground * (aside * seen.mirror.y);
        }
    }
    else
    {
        irradiance = hemisphere_irradiance(n) * lerp(seen.diffuse.x, seen.diffuse.y, down);
        reflection = sky_gradient(r) * lerp(seen.mirror.x, seen.mirror.y, aside);
        reflection = lerp(reflection, irradiance, roughness * roughness);
        lit = hemisphere_irradiance(float3(0.0, -1.0, 0.0));
    }
    SkyLight light;
    light.irradiance = irradiance + lit * seen.diffuse.z;
    light.reflection = reflection + lit * seen.mirror.z;
    light.energy = energy;
    return light;
}

// sky_light on a material.
float3 sky_ambient<M : IAmbientMaps>(M maps, bool baked, float sky_yaw, float3 ground, float3 n, float3 v,
    float3 albedo, float metallic, float roughness, float4 reflectance, float2 surfaceEnergy, SkySeen seen)
{
    SkyLight light = sky_light(maps, baked, sky_yaw, ground, n, reflect(-v, n), dot(n, v), roughness, surfaceEnergy, seen);
    return ambient_split_sum(light.irradiance, light.reflection, albedo, metallic, reflectance, light.energy);
}

// The same where nothing hides the sky.
float3 sky_ambient<M : IAmbientMaps>(M maps, bool baked, float sky_yaw, float3 ground, float3 n, float3 v,
    float3 albedo, float metallic, float roughness, float4 reflectance, float2 surfaceEnergy)
{
    return sky_ambient(maps, baked, sky_yaw, ground, n, v, albedo, metallic, roughness, reflectance, surfaceEnergy,
        sky_all_seen());
}

// sky_light on a surface at `position`, as far as the volume lets it through, the diffuse light about `bent`.
SkyLight surface_sky<M : IAmbientMaps, V : ISkyVisibility>(M maps, bool baked, float sky_yaw, float3 ground, V volume,
    SkyVisibilityGrid grid, float3 position, float3 n, float3 v, float roughness, float2 energy, SurfaceLayers layers,
    float3 bent)
{
    SkySeen seen = sky_seen(volume, grid, position, n, v, roughness);
    float3 mirror = n;
    if (layers.anisotropy > 0.0)
    {
        mirror = stretched_mirror_normal(n, v, layers.stretch, roughness, layers.anisotropy);
        seen.mirror = sky_seen(volume, grid, position, mirror, v, roughness).mirror;
    }
    float3 r = reflect(-v, mirror);
    SkyLight sky = sky_light(maps, baked, sky_yaw, ground, bent, r, dot(n, v), roughness, energy, seen);
    // The baked table knows the round lobe alone.
    if (layers.anisotropy > 0.0)
        sky.energy = energy;
    return sky;
}

// sky_ambient of a surface and what lies on it, its diffuse light looked up about `bent`.
float3 layered_ambient<M : IAmbientMaps, V : ISkyVisibility>(M maps, bool baked, float sky_yaw, float3 ground, V volume,
    SkyVisibilityGrid grid, float3 position, float3 n, float3 v, float3 albedo, float metallic, float roughness,
    float4 reflectance, float2 energy, SurfaceLayers layers, float3 bent)
{
    SkyLight sky = surface_sky(maps, baked, sky_yaw, ground, volume, grid, position, n, v, roughness, energy, layers, bent);
    // What goes through scatters none of it; the modes add what lies behind.
    float3 below = ambient_split_sum(sky.irradiance, sky.reflection, albedo * (1.0 - layers.transmission), metallic, reflectance,
        sky.energy);
    // The fibres' lobe is wide, so they take the light from all around.
    if (has_sheen(layers))
        below = below * sheen_transmission(layers) + sheen_albedo(layers) * sky.irradiance;
    if (layers.coat <= 0.0)
        return below;
    SkySeen seen = sky_seen(volume, grid, position, layers.coat_normal, v, layers.coat_roughness);
    float3 coat = sky_ambient(maps, baked, sky_yaw, ground, layers.coat_normal, v, float3(0.0), 0.0, layers.coat_roughness,
        PLAIN_DIELECTRIC, layers.coat_energy, seen);
    return below * coat_transmission(layers) + coat * layers.coat;
}

// The same about the normal itself.
float3 layered_ambient<M : IAmbientMaps, V : ISkyVisibility>(M maps, bool baked, float sky_yaw, float3 ground, V volume,
    SkyVisibilityGrid grid, float3 position, float3 n, float3 v, float3 albedo, float metallic, float roughness,
    float4 reflectance, float2 energy, SurfaceLayers layers)
{
    return layered_ambient(maps, baked, sky_yaw, ground, volume, grid, position, n, v, albedo, metallic, roughness,
        reflectance, energy, layers, n);
}
