import ambient;
import brdf;
import cascade_visibility;
import cloud_shadow;
__exported import debug_view;
import fog;
__exported import frame_sun;
import fullscreen;
import gtao;
import layered_brdf;
import light_tiles;
import limits;
import punctual_light;
import punctual_shadow;
import sky_visibility;
__exported import surface_lighting;
import thin_film;
import traced_occlusion;
import transmission;
import volumetric_clouds;

// The lighting forward.slang's forward and deferred lighting passes share, so the two paths cannot drift apart.

struct IblParams
{
    float4 enabled_maxmip_intensity; // x: 1 with a baked environment, y: its top prefiltered mip, z: intensity, w: its yaw about up
    float4 ground; // rgb: the sunlit ground's radiance under a photo sky, times the intensity, 0 where the bake holds a ground
    SkyVisibilityGrid seen;
};

[vk::binding(0, 1)] ConstantBuffer<IblParams> iblParams;
[vk::binding(1, 1)] TextureCube<float4> irradianceMap;
[vk::binding(2, 1)] TextureCube<float4> prefilteredMap;
[vk::binding(3, 1)] Texture2D<float4> brdfLut;
[vk::binding(4, 1)] SamplerState iblSampler;
// The scene's sky visibility, or a texel while iblParams.seen holds no grid.
[vk::binding(5, 1)] Texture3D<float4> skyVisibility;

// ssao.slang's half-size target: the occlusion only the ambient and IBL light take, its nearness, the sun past contact shadows.
[vk::binding(1, 2)] Texture2D<float4> ambientOcclusionTex;
// The share of the sun's light that reaches the fog, as fog_volume.slang fills it; a 1x1x1 stand-in while its reach is 0.
[vk::binding(3, 2)] Texture3D<float4> fogVolume;
// occlusion_passes.slang's two shares a pixel on a deferred frame that traces them, one unread pair on any other.
[vk::binding(4, 2)] StructuredBuffer<uint2> tracedShares;

// ssao.slang's second half-size target with bent normals: the way its hidden light came from in view space, nearness.
[vk::binding(5, 2)] Texture2D<float4> hiddenWayTex;

// scene_behind.slang's picture and depth behind the transmissive surfaces, level by level; a texel where there are none.
[vk::binding(6, 2)] Texture2D<float4> sceneBehind;

// One group for the lights and their tile grid: WebGPU allows 4 bind groups (maxBindGroups), so no group 4.
[vk::binding(0, 3)] StructuredBuffer<float4> punctualLights;
[vk::binding(1, 3)] StructuredBuffer<uint2> tileLightGrid;
[vk::binding(2, 3)] StructuredBuffer<uint> tileLightIndices;
// One layer per cube face (slot * 6 + face): a 2D array needs no cube-array support, which WebGPU compatibility lacks.
[vk::binding(3, 3)] DepthTexture2DArray punctualShadowMap;

// Visibility (1 = lit) of the sun.
float shadow_visibility(float3 worldPos, float3 n, float nDotL)
{
    int count = clamp(int(frame.shadow_params.x), 0, CASCADE_COUNT);
    float viewDepth = dot(worldPos - frame.camera_position.xyz, frame.shadow_view_dir.xyz);
    int radius = clamp(int(frame.shadow_params.y), 0, MAX_PCF_RADIUS);
    FrameCascadeMap map;
    return cascaded_visibility(map, worldPos, viewDepth, frame.cascade_splits.xy, count, n, nDotL, radius,
        frame.shadow_bias_scale.w);
}

// The debug view this frame shows, DEBUG_VIEW_OFF for the lit picture.
uint frame_debug_view()
{
    return uint(frame.debug_view.x);
}

// What this frame's debug view shows of a surface as the G-buffer hands it over, so both raster paths agree.
float3 frame_debug_color(SurfacePoint s)
{
    float viewDepth = dot(s.position - frame.camera_position.xyz, frame.shadow_view_dir.xyz);
    int count = clamp(int(frame.shadow_params.x), 0, CASCADE_COUNT);
    FrameCascadeMap map;
    CascadeSearch found = find_cascade(map, s.position, viewDepth, frame.cascade_splits.xy, count);
    return debug_view_color(frame_debug_view(), s, viewDepth, frame.debug_view.y, found.cascade);
}

// The sky's share the clouds let through to a surface, exactly 1 without them.
float frame_cloud_ambient(float3 worldPos, float3 n)
{
    if (frame.cloud_shadow_gate.x < 0.5)
        return 1.0;
    FrameCloudShadowTexels texels;
    return cloud_ambient_transmittance(texels, cloud_unpack(frame.cloud_params), normalize(frame.light_dir_ambient.xyz),
        worldPos, n);
}

// This pass's 2D array of cube faces, one 2x2 PCF tap of a light's slot.
struct FaceTaps : IPunctualShadowTaps
{
    int slot;

    float lit(float3 d, float reference)
    {
        return punctualShadowMap.SampleCmpLevelZero(shadowSampler, punctual_shadow_face_coord(d, slot), reference);
    }
}

// This pass's storage buffers behind light_tiles.slang's lookup.
struct ForwardTileGrid : ITileLightGrid
{
    uint2 entry(uint tile)
    {
        return tileLightGrid[tile];
    }

    uint light(uint at)
    {
        return tileLightIndices[at];
    }
};

float3 punctual_lighting(float3 worldPos, float3 n, float3 v, float3 albedo,
    float metallic, float roughness, float4 reflectance, float2 energy, SurfaceLayers layers, float4 fragCoord)
{
    float3 total = float3(0.0);
    uint shadowCubes = uint(frame.shadow_params.w);
    ForwardTileGrid grid;
    TileLights tile = tile_lights(grid, fragCoord.xy, uint(frame.cascade_splits.z), uint(frame.cascade_splits.w),
        uint(frame.camera_position.w));

    for (uint j = 0u; j < tile.count; j++)
    {
        uint lightIdx = tile_light_index(grid, tile, j);
        PunctualLight light = unpack_punctual_light(punctualLights[lightIdx * 4u], punctualLights[lightIdx * 4u + 1u],
            punctualLights[lightIdx * 4u + 2u], punctualLights[lightIdx * 4u + 3u]);
        PunctualIncidence incidence = punctual_incidence(light, worldPos);
        if (incidence.attenuation <= 0.0) continue;
        float visibility = 1.0;
        PunctualShadow shadow = unpack_punctual_shadow(punctualLights[lightIdx * 4u + 3u]);
        if (shadow.slot >= 0 && uint(shadow.slot) < shadowCubes && layers_face(layers, n, incidence.l))
        {
            uint width, height, faces;
            punctualShadowMap.GetDimensions(width, height, faces);
            FaceTaps taps = { shadow.slot };
            float3 lit = goes_through(layers, n, incidence.l) ? -n : n;
            visibility = punctual_shadow_visibility(taps, shadow, light.position, worldPos, lit, incidence.l, float(width));
        }
        total += layered_direct(n, v, incidence.l, albedo, metallic, roughness, reflectance,
            light.radiance * incidence.attenuation * visibility, energy, layers);
    }
    return total;
}

// The baked environment at its intensity; level 0 for the LUT, legal after the deferred early return.
struct ForwardAmbientMaps : IAmbientMaps
{
    float3 irradiance(float3 n)
    {
        return irradianceMap.SampleLevel(iblSampler, n, 0.0).xyz * iblParams.enabled_maxmip_intensity.z;
    }
    float3 reflection(float3 r, float roughness)
    {
        float lod = roughness * iblParams.enabled_maxmip_intensity.y;
        return prefilteredMap.SampleLevel(iblSampler, r, lod).xyz * iblParams.enabled_maxmip_intensity.z;
    }
    float2 energy(float nDotV, float roughness)
    {
        return brdfLut.SampleLevel(iblSampler, float2(nDotV, roughness), 0.0).rg;
    }
}

// This pass's occlusion target behind gtao.slang's upsample.
struct ForwardSkyVisibility : ISkyVisibility
{
    float4 texel(float3 place)
    {
        return skyVisibility.SampleLevel(iblSampler, place, 0.0);
    }
};

struct ForwardOcclusionTexels : IGtaoTexels
{
    float2 occlusion(int2 texel)
    {
        return ambientOcclusionTex.Load(int3(texel, 0)).xy;
    }
};

struct ForwardContactTexels : IGtaoTexels
{
    float2 occlusion(int2 texel)
    {
        return ambientOcclusionTex.Load(int3(texel, 0)).zy;
    }
};

// Whether rays found `share` for the fragment; what they start from lies behind a BLEND surface.
bool share_is_traced(uint share, bool blended)
{
    return !blended && (share == OCCLUSION_SUN ? frame.traced_shares.x : frame.traced_shares.y) > 0.5;
}

float traced_share(float4 fragCoord, uint share)
{
    uint2 words = tracedShares[uint(fragCoord.y) * uint(frame.traced_shares.z) + uint(fragCoord.x)];
    return occlusion_unpack_share(share == OCCLUSION_SUN ? words.x : words.y, 0.0).light.x;
}

// The sun's share contact shadows let through at the fragment, as frame_occlusion brings it up; 1 without them.
float frame_contact(float4 fragCoord, bool blended)
{
    if (blended || frame.ambient_occlusion.z <= 0.0) return 1.0;
    uint w, h;
    ambientOcclusionTex.GetDimensions(w, h);
    ForwardContactTexels texels;
    float nearness = gtao_nearness(fragCoord.z, frame.ambient_occlusion.y);
    return gtao_upsample(texels, int2(fragCoord.xy), int2(int(w), int(h)), nearness);
}

// The ambient occlusion at the fragment: the rays', or SSAO brought up from half size on its own surface; 1 while both are off or for a BLEND surface.
float frame_occlusion(float4 fragCoord, bool blended)
{
    if (blended || frame.ambient_occlusion.x <= 0.0) return 1.0;
    if (share_is_traced(OCCLUSION_SKY, blended))
        return screen_space_occlusion(traced_share(fragCoord, OCCLUSION_SKY), frame.ambient_occlusion.x, blended);
    uint w, h;
    ambientOcclusionTex.GetDimensions(w, h);
    ForwardOcclusionTexels texels;
    float nearness = gtao_nearness(fragCoord.z, frame.ambient_occlusion.y);
    float occlusion = gtao_upsample(texels, int2(fragCoord.xy), int2(int(w), int(h)), nearness);
    return screen_space_occlusion(occlusion, frame.ambient_occlusion.x, blended);
}

struct ForwardWayTexels : IGtaoValues
{
    float3 value(int2 texel, out float nearness)
    {
        float4 held = hiddenWayTex.Load(int3(texel, 0));
        nearness = held.w;
        return held.xyz;
    }
};

// Where the sky's diffuse light on the fragment comes from, as far as the image shows; `n` itself without bent normals.
float3 frame_bent_normal(float4 fragCoord, float3 n, bool blended)
{
    if (frame.view_right.w <= 0.5 || blended) return n;
    uint w, h;
    hiddenWayTex.GetDimensions(w, h);
    ForwardWayTexels texels;
    float nearness = gtao_nearness(fragCoord.z, frame.ambient_occlusion.y);
    float3 way = gtao_upsample_values(texels, int2(fragCoord.xy), int2(int(w), int(h)), nearness, float3(0.0));
    way = frame.view_right.xyz * way.x + frame.view_up.xyz * way.y + frame.view_back.xyz * way.z;
    return bent_normal(n, way * saturate(frame.ambient_occlusion.x));
}

// What this frame leaves of the sky's light at a surface.
float frame_sky_share(SurfacePoint s, float4 fragCoord, bool blended)
{
    return frame.light_dir_ambient.w * s.occlusion * frame_occlusion(fragCoord, blended) * frame_cloud_ambient(s.position, s.n);
}

// The ambient term from the baked environment, or from the analytic sky and the surface's energy without one.
float3 ibl_ambient(SurfacePoint s, float3 v, float4 reflectance, float2 surfaceEnergy, float4 fragCoord, bool blended)
{
    ForwardAmbientMaps maps;
    ForwardSkyVisibility volume;
    float3 ambient = layered_ambient(maps, iblParams.enabled_maxmip_intensity.x > 0.5, iblParams.enabled_maxmip_intensity.w,
        iblParams.ground.rgb, volume, iblParams.seen, s.position, s.n, v, s.albedo, s.metallic, s.roughness, reflectance,
        surfaceEnergy, s.layers, frame_bent_normal(fragCoord, s.n, blended));
    return frame_sky_share(s, fragCoord, blended) * ambient;
}

// What a surface without layers mirrors of the light it stands in: the sky's part of it, and how much of any other.
struct MirroredSky
{
    float3 light;
    float3 albedo;
};

// The specular half of ibl_ambient, to the last factor.
MirroredSky mirrored_sky(SurfacePoint s, float3 v, float4 fragCoord)
{
    ForwardAmbientMaps maps;
    ForwardSkyVisibility volume;
    SurfaceLayers layers = no_layers();
    float2 energy = layers_toward(layers, s.n, v, s.roughness);
    SkyLight light = surface_sky(maps, iblParams.enabled_maxmip_intensity.x > 0.5, iblParams.enabled_maxmip_intensity.w,
        iblParams.ground.rgb, volume, iblParams.seen, s.position, s.n, v, s.roughness, energy, layers, s.n);
    MirroredSky mirrored;
    mirrored.albedo = specular_albedo(light.energy, surface_reflectance(s.albedo, s.metallic, s.dielectric));
    mirrored.light = frame_sky_share(s, fragCoord, false) * light.reflection * mirrored.albedo;
    return mirrored;
}

// The lit HDR colour of `s`; fragCoord picks its light tile and its SSAO, which a surface that leaves no depth ignores.
float3 shade_surface(inout SurfacePoint s, float4 fragCoord, bool seenThrough, out float2 energy)
{
    float3 v = normalize(frame.camera_position.xyz - s.position);
    float3 l = normalize(frame.light_dir_ambient.xyz);

    float3 radiance = frame.light_color_intensity.rgb * frame.light_color_intensity.w;
    // The fit once per fragment, not once per light: the sun, every punctual light and the analytic ambient share it.
    SurfaceLayers layers = s.layers;
    energy = layers_toward(layers, s.n, v, s.roughness);
    float4 reflectance = reflectance_toward(layers, s.albedo, s.metallic, s.dielectric, s.n, v);
    s.layers = layers;
    // The side the sun lights: the far one of a surface its light goes through.
    float3 lit = goes_through(layers, s.n, l) ? -s.n : s.n;

    float3 directLight =
        layered_direct(s.n, v, l, s.albedo, s.metallic, s.roughness, reflectance, radiance, energy, layers);
    float shadowed;
    if (share_is_traced(OCCLUSION_SUN, seenThrough))
        shadowed = traced_share(fragCoord, OCCLUSION_SUN);
    else
    {
        // Per fragment: a per-vertex depth interpolates too far inside big triangles, picking coarse cascades.
        float mapped = shadow_visibility(s.position, lit, max(dot(lit, l), 0.0));
        // The maps and the depth find the same casters, so the darker one counts.
        shadowed = min(mapped, frame_contact(fragCoord, seenThrough));
    }
    float visibility = shadowed * frame_cloud_transmittance(s.position, l);

    float3 punctual =
        punctual_lighting(s.position, s.n, v, s.albedo, s.metallic, s.roughness, reflectance, energy, layers, fragCoord);
    float3 ambient = ibl_ambient(s, v, reflectance, energy, fragCoord, seenThrough);
    return surface_lighting(directLight, visibility, frame.shadow_params.z, punctual, ambient,
        s.emissive * coat_transmission(layers));
}

struct FrameFogVolume : IFogVolume
{
    float sunlit(float3 place)
    {
        return fogVolume.SampleLevel(iblSampler, place, 0.0).r;
    }
};

// The colour of what stands at `worldPos`, as the camera sees it.
float3 through_fog(float3 color, float3 worldPos)
{
    FrameFogVolume volume;
    return seen_at(volume, fog_unpack(frame.fog), color, worldPos);
}

// The picture behind at `uv`: one texel at level 0, and four taps from there on, which hide a level's squares.
float4 behind_at(float2 uv, float level)
{
    uint width, height, levels;
    sceneBehind.GetDimensions(0, width, height, levels);
    float2 aside = 0.5 * min(level, 1.0) * exp2(level) / float2(float(width), float(height));
    float4 taps = sceneBehind.SampleLevel(iblSampler, uv + aside, level) + sceneBehind.SampleLevel(iblSampler, uv - aside, level)
                  + sceneBehind.SampleLevel(iblSampler, uv + float2(aside.x, -aside.y), level)
                  + sceneBehind.SampleLevel(iblSampler, uv + float2(-aside.x, aside.y), level);
    return 0.25 * taps;
}

// How near the picture behind lies there, as gtao_nearness counts.
float behind_nearness(float2 uv, float level)
{
    return gtao_nearness(behind_at(uv, level).a, frame.ambient_occlusion.y);
}

// What a surface that shade_surface has shaded shows of the picture behind it: bent, blurred by its lobe, and absorbed.
float3 light_through(SurfacePoint s, float2 energy, float4 fragCoord)
{
    float3 v = normalize(frame.camera_position.xyz - s.position);
    SurfaceLayers layers = s.layers;
    float4 reflectance = reflectance_toward(layers, s.albedo, s.metallic, s.dielectric, s.n, v);
    uint width, height, levels;
    sceneBehind.GetDimensions(0, width, height, levels);
    // Where the light comes into the body on its far side: all that lies behind is taken for as far as that.
    float4 clip = mul(frame.view_proj, float4(s.position - layers.through * layers.thickness, 1.0));
    float near = gtao_nearness(clip.z / max(clip.w, 1e-6), frame.ambient_occlusion.y);
    float2 uv = fullscreen_ndc_to_uv(clip.xy / max(clip.w, 1e-6));
    // Bent to a surface before the glass, the way straight on stands in: the depth test says that is behind.
    if (clip.w <= 0.0 || behind_nearness(uv, 0.0) > gtao_nearness(fragCoord.z, frame.ambient_occlusion.y))
        uv = fragCoord.xy / float2(float(width), float(height));
    // Pixels a unit turn covers: the projection's scale is the length of its row, as the view only turns and moves.
    float focal = 0.5 * float(height) * length(frame.view_proj[1].xyz);
    float widest = behind_level(layers, focal, 1.0);
    float level = behind_level(layers, focal, 1.0 - behind_nearness(uv, 0.5 * widest) / near);
    float3 behind = behind_at(uv, min(level, float(levels) - 1.0)).rgb;
    // The picture has the air's light before the glass in it already, which the glass keeps nothing of.
    return layered_view_through(s.albedo, s.metallic, reflectance, energy, layers)
           * max(behind - through_fog(float3(0.0), s.position), float3(0.0));
}
