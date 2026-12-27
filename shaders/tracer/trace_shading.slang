// What the ray- and path-traced kernels share: their bindings, the camera's rays, a hit's material as the forward pass reads it, and the sky.

import ambient;
import blend_chance;
import bvh_traverse;
import camera_ray;
import cloud_shadow;
import drawn_sky;
import emitters;
import fog;
import gltf_material;
import path_integrator;
import photo_sky;
import punctual_light;
import ray_cone;
import scene_depth;
import sky_model;
import sky_view;
import sky_visibility;
import surface_lighting;
import thin_film;
import transmission;
import volumetric_clouds;

// render::tracer::modes::KERNEL_GROUP_SIZE: each kernel's workgroup is this square of pixels.
static const uint TRACE_GROUP_SIZE = 8;

// render::tracer::modes::TraceFrameUniforms; `size` stays first, as trace_resolve.slang reads only it.
struct TraceFrame
{
    uint4 size;              // width, height, the path tracer's bounce cap, 1 + the samples of the views before when a denoiser follows, else 0
    float4x4 inv_view_proj;  // clip to world: the raster camera's, the viewport's lens shift included
    float4 light_dir;        // towards the sun, unit; w: the sky's sun-disk intensity
    float4 light_radiance;   // colour times intensity; w: the sky's light, the raster's ambient strength times its environment's
    float4 furnace;          // the white furnace's sky radiance, metallic, roughness; w: 1 when on
    float4x4 view_proj;      // world to clip, the raster's, so a hit's depth is the one raster writes
    uint4 lights;            // punctual light count, 1 when an environment is bound, the prefiltered map's top mip, sky.slang's mode
    float4 sky_turn;         // x: the sky's yaw about up; y: the tangent of the sun's angular radius; z: the sky table's edge, or 0; w: 1 when paths draw the emitters
    float4 sky_ground;       // rgb: the sunlit ground's radiance under a photo sky, 0 where the bake holds a ground
    float4 cloud_shadow_gate; // x: 1 while the clouds shadow the sun, so the map holds this frame's bake; y, z: the path tracer's lens radius, 0 for a pinhole, and its focus distance; w: the share of its pixel a ray-traced camera ray reads textures over
    CloudParams cloud_params; // the clouds as the raster's CloudFrame packs them
    FogParams fog;
    SkyVisibilityGrid seen;  // the raster's sky visibility, which only the ray-traced mode's ambient light reads
};

// One dispatch's pixels and samples, bound at a dynamic offset: render::tracer::modes::TraceDispatch.
struct TraceTile
{
    uint4 rect;     // first pixel x, y, then width, height
    uint4 samples;  // first sample, count, samples the accumulation held before this dispatch, the firefly clamp's bits
};

[vk::binding(0, 0)] ConstantBuffer<TraceFrame> traceFrame;
// One running mean per pixel, row-major; WebGPU has no read-write rgba32f storage texture. Alpha: the primary hit's NDC depth.
[vk::binding(1, 0)] RWStructuredBuffer<float4> traceAccumulation;
[vk::binding(2, 0)] ConstantBuffer<TraceTile> traceTile;
// The raster's punctual lights, sky and IBL maps, at render::tracer::modes::TRACE_LIGHTS_GROUP.
[vk::binding(0, 2)] StructuredBuffer<float4> tracerLights;
// The cube map the sky pass draws, its black stand-in without one: what a path-traced camera miss sees.
[vk::binding(1, 2)] TextureCube<float4> tracerSkybox;
// The raster's baked IBL maps, the 1x1 stand-ins without an environment, and their clamping sampler.
[vk::binding(2, 2)] TextureCube<float4> tracerIrradiance;
[vk::binding(3, 2)] TextureCube<float4> tracerPrefiltered;
[vk::binding(4, 2)] Texture2D<float4> tracerBrdfLut;
[vk::binding(5, 2)] SamplerState tracerIblSampler;
// The clouds' optical depth towards the sun, cloud_shadow.slang's map; a 1x1 stand-in while the gate is off.
[vk::binding(6, 2)] Texture2D<float> tracerCloudShadow;
// The computed sky's table, as the sky pass binds it.
[vk::binding(7, 2)] Texture2D<float4> tracerSkyView;
// The share of the sun's light that reaches the fog, as the raster's passes read it; the path tracer traces it instead.
[vk::binding(8, 2)] Texture3D<float4> tracerFogVolume;
// The scene's sky visibility, or a texel while traceFrame.seen holds no grid.
[vk::binding(9, 2)] Texture3D<float4> tracerSkyVisibility;
// sky_table.slang's cells, face below face; a texture, since the kernels use every storage buffer WebGPU grants.
[vk::binding(10, 2)] Texture2D<float4> tracerSkyTable;

// The pixel this thread shades, or false past the dispatch's rect.
bool tile_pixel(uint2 thread, out uint2 pixel)
{
    pixel = traceTile.rect.xy + thread;
    return thread.x < traceTile.rect.z && thread.y < traceTile.rect.w;
}

uint pixel_index(uint2 pixel)
{
    return pixel.y * traceFrame.size.x + pixel.x;
}

// How wide `ray`, the camera's through `pixel`, is over `share` of that pixel.
RayCone pixel_cone(CameraRay ray, float2 pixel, float share)
{
    return camera_cone(ray, camera_ray_through_pixel(traceFrame.inv_view_proj, pixel + float2(0.0, 1.0), float2(traceFrame.size.xy)), share);
}

// The raster camera's ray through `pixel` (top-left origin, in pixels), from its near plane to its far plane.
TraceRay pixel_ray(float2 pixel)
{
    CameraRay camera = camera_ray_through_pixel(traceFrame.inv_view_proj, pixel, float2(traceFrame.size.xy));
    TraceRay ray;
    ray.origin = camera.origin;
    ray.tmin = 0.0;
    ray.direction = camera.direction;
    ray.tmax = camera.length;
    ray.blends = MEETS_EVERY_BLEND;
    return ray;
}

// The NDC depth raster writes for a world point, 1 for nothing hit, as a cleared depth buffer holds.
float ndc_depth(TraceRay ray, TraceHit hit)
{
    if (hit.instance == TRACE_NO_HIT)
        return FAR_DEPTH;
    float4 clip = mul(traceFrame.view_proj, float4(ray.origin + ray.direction * hit.t, 1.0));
    return saturate(clip.z / clip.w);
}

// A slot's texel under the hit, or without DRESSED what a slot without a texture reads.
float4 hit_texel<let DRESSED : bool>(TraceSurface s, TraceMaterial m, uint slot)
{
    if (!DRESSED)
        return slot_fallback(slot);
    return sample_material_slot(s.material, m, slot, s.uvs, s.footprint);
}

// The hit's material, read like the forward pass over the cone's footprint; the kernels trace unit-length rays.
// Without DRESSED no material of the scene has a texture or a layer.
TracedSurface shade_hit<let DRESSED : bool>(TraceRay ray, TraceHit hit, RayCone cone)
{
    TraceSurface s = trace_surface(ray, hit, cone);
    TraceMaterial m = load_material(s.material);
    float4 base = hit_texel<DRESSED>(s, m, SLOT_BASE_COLOR);
    float4 mr = hit_texel<DRESSED>(s, m, SLOT_METALLIC_ROUGHNESS);
    float4 normal = hit_texel<DRESSED>(s, m, SLOT_NORMAL);
    float4 emission = hit_texel<DRESSED>(s, m, SLOT_EMISSIVE);
    float4 occlusion = hit_texel<DRESSED>(s, m, SLOT_OCCLUSION);
    TracedSurface o;
    o.position = s.position;
    o.face_normal = s.front_face ? s.geometric_normal : -s.geometric_normal;
    o.normal = apply_normal_map(s.normal, s.tangent, tangent_space_normal(normal.xyz, m.normal_scale), s.front_face);
    o.albedo = m.base_color.rgb * base.rgb * s.color.rgb;
    o.emissive = m.emissive * emission.rgb;
    o.metallic = material_metallic(m.metallic, mr.b);
    o.dielectric = m.dielectric;
    o.roughness = material_roughness(m.roughness, mr.g);
    o.occlusion = material_occlusion(m.occlusion_strength, occlusion.r);
    o.coverage = int(m.flags & ALPHA_MODE_MASK) == ALPHA_BLEND ? saturate(m.base_color.a * base.a * s.color.a) : 1.0;
    o.unlit = (m.flags & MATERIAL_UNLIT) != 0u;
    o.layers = no_layers();
    if (DRESSED)
    {
        o.layers = material_layers(m.lobes, m.sheen, s.normal, s.tangent, s.front_face);
        lay_glass(o.layers, m.glass, m.absorption, o.roughness, s.front_face);
        lay_film(o.layers, m.film);
    }
    o.emitter_density = 0.0;
    return o;
}

// Punctual light `index` of the raster's buffer.
[ForceInline]
PunctualLight tracer_punctual(uint index)
{
    return unpack_punctual_light(tracerLights[index * 4u], tracerLights[index * 4u + 1u], tracerLights[index * 4u + 2u],
        tracerLights[index * 4u + 3u]);
}

struct TracerSkyViewTexels : ISkyViewTexels
{
    float3 texel(int2 at)
    {
        return tracerSkyView.Load(int3(at, 0)).rgb;
    }
};

// The tracer's IBL maps, read as the forward pass reads its own.
struct TracerAmbientMaps : IAmbientMaps
{
    float3 irradiance(float3 n)
    {
        return tracerIrradiance.SampleLevel(tracerIblSampler, n, 0.0).rgb;
    }
    float3 reflection(float3 r, float roughness)
    {
        return tracerPrefiltered.SampleLevel(tracerIblSampler, r, roughness * float(traceFrame.lights.z)).rgb;
    }
    float2 energy(float nDotV, float roughness)
    {
        return tracerBrdfLut.SampleLevel(tracerIblSampler, float2(nDotV, roughness), 0.0).rg;
    }
}

// The tracer's cloud-shadow map, read texel by texel.
struct TracerCloudShadowTexels : ICloudShadowTexels
{
    float optical_depth(int2 texel)
    {
        return tracerCloudShadow.Load(int3(texel, 0));
    }
}

struct TracerFogVolume : IFogVolume
{
    float sunlit(float3 place)
    {
        return tracerFogVolume.SampleLevel(tracerIblSampler, place, 0.0).r;
    }
};

struct TracerSkyVisibility : ISkyVisibility
{
    float4 texel(float3 place)
    {
        return tracerSkyVisibility.SampleLevel(tracerIblSampler, place, 0.0);
    }
};

// The raster's ambient term, which only the clouds dim, as in every C++ mode: the baked IBL with an environment, else the analytic sky.
float3 traced_ambient(TracedSurface s, float3 v, float2 energy)
{
    TracerAmbientMaps maps;
    TracerSkyVisibility volume;
    float3 ambient = layered_ambient(maps, traceFrame.lights.y != 0u, traceFrame.sky_turn.x, traceFrame.sky_ground.rgb, volume,
        traceFrame.seen, s.position, s.normal, v, s.albedo, s.metallic, s.roughness, hit_reflectance(s), energy, s.layers);
    float clouds = 1.0;
    if (traceFrame.cloud_shadow_gate.x >= 0.5)
    {
        TracerCloudShadowTexels texels;
        clouds = cloud_ambient_transmittance(texels, cloud_unpack(traceFrame.cloud_params), traceFrame.light_dir.xyz,
            s.position, s.normal);
    }
    return traceFrame.light_radiance.w * s.occlusion * clouds * ambient;
}

// The ray segment as bvh_traverse traces it.
[ForceInline]
TraceRay trace_ray(TracedSegment segment)
{
    TraceRay ray;
    ray.origin = segment.origin;
    ray.tmin = segment.tmin;
    ray.direction = segment.direction;
    ray.tmax = segment.tmax;
    ray.blends = segment.blends;
    return ray;
}

// The tracer's scene for path_integrator.slang: bvh_traverse's rays, the raster's sky, lights and IBL.
// Without GLASS no material lets a ray on, so the kernels leave out what follows one through it.
struct TracerScene<let GLASS : bool, let DRESSED : bool> : ITracedScene
{
    [ForceInline]
    bool closest(TracedSegment segment, out TracedSurface s)
    {
        TraceRay ray = trace_ray(segment);
        TraceHit hit = trace_closest(ray);
        bool found = hit.instance != TRACE_NO_HIT;
        s = found ? shade_hit<DRESSED>(ray, hit, segment.cone) : no_surface();
        if (any(s.emissive > 0.0))
            s.emitter_density = emitter_density(this, hit.instance, hit.triangle);
        return found;
    }
    [ForceInline]
    uint blocker(TracedSegment segment, bool any_hit, out TracedSurface s)
    {
        TraceRay ray = trace_ray(segment);
        TraceHit hit = trace_shadow(ray, any_hit);
        s = no_surface();
        if (hit.instance == TRACE_NO_HIT)
            return BLOCKED_BY_NOTHING;
        if (!GLASS)
            return BLOCKED_BY_SOLID;
        TraceMaterial m = load_material(tracerTriangles[hit.triangle].w & TRIANGLE_MATERIAL);
        // A blended surface keeps its whole shadow, whatever else it is, and an unlit one shows its colour alone.
        if (m.glass.x <= 0.0 || int(m.flags & ALPHA_MODE_MASK) == ALPHA_BLEND || (m.flags & MATERIAL_UNLIT) != 0u)
            return BLOCKED_BY_SOLID;
        if (!any_hit)
            s = shade_hit<DRESSED>(ray, hit, segment.cone);
        return BLOCKED_BY_GLASS;
    }
    TracedSurface emitter_surface(TracedSegment segment, EmitterPoint drawn)
    {
        TraceHit hit;
        hit.t = segment.tmax;
        hit.instance = drawn.instance;
        hit.triangle = drawn.triangle;
        hit.barycentrics = drawn.barycentrics;
        TracedSurface s = shade_hit<DRESSED>(trace_ray(segment), hit, segment.cone);
        // A mirrored instance turns the world's winding, not its mesh's.
        bool mirrored = (load_instance(drawn.instance).flags & INSTANCE_MIRRORED) != 0u;
        BvhCandidate at = { drawn.instance, drawn.triangle, drawn.barycentrics, (dot(drawn.normal, segment.direction) < 0.0) != mirrored };
        if (alpha_lets_through(at, segment.blends))
            s.emissive = float3(0.0);
        return s;
    }
    uint emitter_instances()
    {
        return traceFrame.sky_turn.w > 0.5 ? tracerInfo.instance_count : 0u;
    }
    EmitterCell emitter_instance(uint index)
    {
        return load_instance_emitter(index);
    }
    EmitterCell emitter_triangle(uint index)
    {
        return load_triangle_emitter(index);
    }
    EmitterCorners emitter_corners(uint instance, uint triangle)
    {
        return world_corners(instance, triangle);
    }
    [ForceInline]
    float3 camera_sky(float3 dir)
    {
        float mode = float(traceFrame.lights.w);
        float3 sun = traceFrame.light_dir.xyz;
        float3 image;
        if (sky_is_computed(mode))
        {
            TracerSkyViewTexels texels;
            image = computed_sky(texels, dir, sun, traceFrame.light_radiance.rgb, traceFrame.sky_turn.y);
        }
        else
            image = tracerSkybox.SampleLevel(tracerIblSampler, turn_about_up(dir, traceFrame.sky_turn.x), 0.0).rgb;
        return drawn_sky(mode, image, dir, sun, traceFrame.light_dir.w);
    }
    [ForceInline]
    float3 bounce_sky(float3 origin, float3 dir)
    {
        float3 baked = tracerPrefiltered.SampleLevel(tracerIblSampler, turn_about_up(dir, traceFrame.sky_turn.x), 0.0).rgb
                       + traceFrame.sky_ground.rgb * share_below_horizon(dir.y, 0.0);
        float3 sky = traceFrame.lights.y != 0u ? baked : sky_gradient(dir);
        if (traceFrame.cloud_shadow_gate.x >= 0.5)
        {
            TracerCloudShadowTexels texels;
            sky *= cloud_sky_transmittance(texels, cloud_unpack(traceFrame.cloud_params), traceFrame.light_dir.xyz, origin,
                dir);
        }
        return sky * traceFrame.light_radiance.w;
    }
    [ForceInline]
    uint sky_table_edge()
    {
        return uint(traceFrame.sky_turn.z);
    }
    [ForceInline]
    float4 sky_table_cell(uint index)
    {
        uint edge = sky_table_edge();
        return tracerSkyTable.Load(int3(int(index % edge), int(index / edge), 0));
    }
    [ForceInline]
    float sky_table_yaw()
    {
        return traceFrame.sky_turn.x;
    }
    [ForceInline]
    float3 sun_direction()
    {
        return traceFrame.light_dir.xyz;
    }
    [ForceInline]
    float sun_tan_radius()
    {
        return traceFrame.sky_turn.y;
    }

    float3 sun_radiance()
    {
        return traceFrame.light_radiance.rgb;
    }
    [ForceInline]
    float sun_transmittance(float3 position)
    {
        if (traceFrame.cloud_shadow_gate.x < 0.5)
            return 1.0;
        TracerCloudShadowTexels texels;
        return cloud_sun_transmittance(texels, cloud_unpack(traceFrame.cloud_params), traceFrame.light_dir.xyz, position);
    }
    Fog fog()
    {
        return fog_unpack(traceFrame.fog);
    }
    [ForceInline]
    uint punctual_count()
    {
        return traceFrame.lights.x;
    }
    [ForceInline]
    PunctualLight punctual(uint index)
    {
        return tracer_punctual(index);
    }
    [ForceInline]
    bool furnace_on()
    {
        return traceFrame.furnace.w > 0.5;
    }
    [ForceInline]
    float3 furnace_sky()
    {
        return float3(traceFrame.furnace.x);
    }
    [ForceInline]
    float2 furnace_material()
    {
        return traceFrame.furnace.yz;
    }
}
