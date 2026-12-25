import blend_chance;
import bvh_traverse;
import camera_ray;
import denoise;
import fog;
import fullscreen;
import hdr_safe;
import layered_brdf;
import noise;
import path_estimator;
import path_integrator;
import ray_cone;
import scene_depth;
import sun_disk;
import surface_lighting;
import thin_lens;
import trace_shading;

// The ray- and path-traced modes' kernels: each dispatch shades one tile into the accumulation, which trace_resolve.slang copies into the HDR target.

// The depth of thin glass before the sky, so that the sky pass leaves it and the clouds lie before it.
static const float NEXT_TO_FAR = 1e-9;

// The sun over its disk and every punctual light, each shadow ray as raytrace.rchit.slang traces it; `turn` is the pixel's.
float3 direct_light(TracedSurface s, float3 v, float2 energy, float turn)
{
    TracerScene scene;
    float tan_radius = scene.sun_tan_radius();
    // The disk's middle lights the surface; its points only decide how much of it the surface sees.
    LightSample sun = sun_light_sample(scene, s, v, energy, scene.sun_direction());
    uint sun_rays = any(sun.radiance > 0.0) ? sun_ray_count(tan_radius) : 0u;
    uint traced = 0u;
    uint sunlit = 0u;
    float3 lit = float3(0.0);
    // One shadow-ray call site, as in next_event: SwiftShader inlines a whole traversal per call site.
    for (uint i = 0u; i < sun_rays + scene.punctual_count(); i++)
    {
        LightSample light = sun;
        if (i >= sun_rays)
            light = punctual_sample(s, v, energy, scene.punctual(i - sun_rays));
        else if (tan_radius > 0.0)
            light.l = sun_disk_direction(sun.l, tan_radius, sun_ray_point(i, turn));
        float3 arrived = shadowed(scene, s, light);
        if (i >= sun_rays)
        {
            lit += arrived;
            continue;
        }
        traced++;
        sunlit += any(arrived > 0.0) ? 1u : 0u;
        // On to the punctual lights once the rim has settled the disk.
        if (sun_rays_agree(traced, sunlit))
            i = sun_rays - 1u;
    }
    return lit + sun.radiance * (float(sunlit) / float(max(traced, 1u)));
}

// A hit's light towards the eye, before the fog; the sun's shadow rays turn with the pixel.
float3 ray_traced_light(TracedSurface s, float3 v, uint2 pixel)
{
    if (s.unlit)
        return s.albedo;
    // The fit once per hit: every light and the ambient share it.
    SurfaceLayers layers = s.layers;
    float2 energy = layers_toward(layers, s.normal, v, s.roughness);
    s.layers = layers;
    float turn = (float(bayer_rank(pixel)) + 0.5) / 64.0;
    return direct_light(s, v, energy, turn) + traced_ambient(s, v, energy) + s.emissive * coat_transmission(layers);
}

// What the sky pass draws along `dir`, for glass before it.
float3 sky_behind_glass(Fog fog, float3 dir)
{
    TracerScene scene;
    TracerFogVolume volume;
    return fogged(volume, fog, scene.camera_sky(dir), fog.eye + dir * fog_sky_distance(fog));
}

// The C++ ray-traced mode; alpha is the hit's NDC depth for the clouds, as raytrace.rgen.slang writes it.
float4 ray_trace_pixel(uint2 pixel)
{
    TraceRay ray = pixel_ray(float2(pixel) + 0.5);
    ray.blends = MEETS_SEEN_BLENDS;
    CameraRay middle = { ray.origin, ray.direction, ray.tmax };
    RayCone cone = pixel_cone(middle, float2(pixel) + 0.5, traceFrame.cloud_shadow_gate.w);
    Fog fog = fog_unpack(traceFrame.fog);
    TracerFogVolume volume;
    float3 color = float3(0.0);
    float left = 1.0;
    float depth = FAR_DEPTH;
    // Front to back through the blended surfaces, as raster lays them over each other back to front.
    for (uint layer = 0u; layer < BLEND_LAYERS && left > 0.0; layer++)
    {
        TraceHit hit = trace_closest(ray);
        if (hit.instance == TRACE_NO_HIT)
            break;
        TracedSurface s = shade_hit(ray, hit, cone);
        float covered = layer + 1u < BLEND_LAYERS ? s.coverage : 1.0;
        color += left * covered * seen_at(volume, fog, ray_traced_light(s, -ray.direction, pixel), s.position);
        if (depth == FAR_DEPTH && covered > 0.5)
            depth = ndc_depth(ray, hit);
        left *= 1.0 - covered;
        ray.tmin = behind_blend(hit.t);
    }
    // At the far plane's depth the sky pass draws over a miss, against the traced depth.
    if (left == 1.0)
        return float4(0.0, 0.0, 0.0, FAR_DEPTH);
    if (left > 0.0)
        color += left * sky_behind_glass(fog, ray.direction);
    return float4(color, max(depth, NEXT_TO_FAR));
}

[shader("compute")]
[numthreads(TRACE_GROUP_SIZE, TRACE_GROUP_SIZE, 1)]
void cs_ray_trace(uint3 id : SV_DispatchThreadID)
{
    uint2 pixel;
    if (!tile_pixel(id.xy, pixel))
        return;
    float4 traced = ray_trace_pixel(pixel);
    traceAccumulation[pixel_index(pixel)] = float4(hdr_safe(traced.rgb), traced.a);
}

// The camera's segment through `pixel` (top-left origin, in pixels), from its near plane to its far plane.
TracedSegment camera_segment(float2 pixel)
{
    CameraRay ray = camera_ray_through_pixel(traceFrame.inv_view_proj, pixel, float2(traceFrame.size.xy));
    TracedSegment segment = { ray.origin, 0.0, ray.direction, ray.length, pixel_cone(ray, pixel, PATH_PIXEL_SHARE), MEETS_MOST_BLENDS };
    return segment;
}

// One path from a point jittered inside the pixel, over the tracer's scene.
float3 trace_pixel_path(uint2 pixel, inout PathRng rng, inout PathDepth depth)
{
    float2 jitter = rng_next_pair(rng);
    TracerScene scene;
    TracedSegment camera = camera_segment(float2(pixel) + jitter);
    float2 lens = traceFrame.cloud_shadow_gate.yz;
    // A pinhole draws no numbers for its lens, so its picture is the one without this branch.
    if (lens.x > 0.0)
    {
        CameraRay ray = { camera.origin, camera.direction, camera.tmax };
        ray = thin_lens_ray(traceFrame.inv_view_proj, ray, lens.x, lens.y, rng_next_pair(rng));
        camera.origin = ray.origin;
        camera.direction = ray.direction;
        camera.tmax = ray.length;
    }
    return trace_path(scene, camera, traceFrame.size.z, rng, depth);
}

// The NDC depth raster writes for the probe's surface, FAR_DEPTH for nothing hit, as a cleared depth buffer holds.
float probe_depth(PathDepth depth)
{
    float4 clip = mul(traceFrame.view_proj, float4(depth.position, 1.0));
    return depth.hit ? saturate(clip.z / clip.w) : FAR_DEPTH;
}

// Adds the dispatch's samples to the pixel's running mean; the first after a reset overwrites what was there.
[shader("compute")]
[numthreads(TRACE_GROUP_SIZE, TRACE_GROUP_SIZE, 1)]
void cs_path_trace(uint3 id : SV_DispatchThreadID)
{
    uint2 pixel;
    if (!tile_pixel(id.xy, pixel))
        return;
    uint index = pixel_index(pixel);
    // The frame's first chunk probes the depth through its first sample's pass; its later chunks keep it.
    PathDepth probe = no_depth();
    probe.wanted = traceTile.samples.x == 0u;
    probe.ray = camera_segment(float2(pixel) + 0.5);
    if (!probe.wanted)
    {
        float2 ndc = fullscreen_uv_to_ndc((float2(pixel) + 0.5) / float2(traceFrame.size.xy));
        DenoiseSurface middle = denoise_surface(traceFrame.inv_view_proj, ndc, traceAccumulation[index].a, float3(0.0));
        probe.hit = middle.hit;
        probe.position = middle.position;
    }
    float3 sum = float3(0.0);
    DenoiseGuide seen = denoise_no_guide();
    // A moved view that keeps the last one's light draws other numbers: the same ones would bring the same noise.
    uint stream = max(traceFrame.size.w, 1u) - 1u + traceTile.samples.z;
    for (uint i = 0u; i < traceTile.samples.y; i++)
    {
        // The sample's index in the mean picks its numbers, so tiles and chunks never change what a pixel draws.
        PathRng rng = path_rng_seed(index, stream + i);
        float3 path = clamp_sample(hdr_safe(trace_pixel_path(pixel, rng, probe)), asfloat(traceTile.samples.w));
        sum += path;
        seen = denoise_added(seen, path, probe.albedo, probe.normal);
        probe.wanted = false;
    }
    float before = float(traceTile.samples.z);
    float4 held = traceAccumulation[index];
    float3 previous = traceTile.samples.z > 0u ? held.rgb : float3(0.0);
    float depth = traceTile.samples.x == 0u ? probe_depth(probe) : held.a;
    float added = float(traceTile.samples.y);
    traceAccumulation[index] = float4((previous * before + sum) / (before + added), depth);
    if (traceFrame.size.w == 0u)
        return;
    // The denoiser's two pictures lie behind the mean.
    uint pixels = traceFrame.size.x * traceFrame.size.y;
    DenoiseGuide guide = { traceAccumulation[index + pixels], traceAccumulation[index + 2u * pixels] };
    guide = denoise_averaged(guide, before, seen, added);
    traceAccumulation[index + pixels] = guide.albedo;
    traceAccumulation[index + 2u * pixels] = guide.normal;
}
