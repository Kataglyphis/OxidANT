import blend_chance;
import bvh_traverse;
import camera_ray;
import denoise;
import fog;
import fullscreen;
import hdr_safe;
import layered_bounce;
import layered_brdf;
import noise;
import path_estimator;
import path_integrator;
import ray_cone;
import scene_depth;
import sun_disk;
import surface_lighting;
import thin_film;
import thin_lens;
import trace_constants;
import trace_shading;
import transmission;

// The ray- and path-traced modes' kernels: each dispatch shades one tile into the accumulation, which trace_resolve.slang copies into the HDR target.

// The depth of thin glass before the sky, so that the sky pass leaves it and the clouds lie before it.
static const float NEXT_TO_FAR = 1e-9;
// The rays a frosted surface sends on for a ray-traced pixel.
static const uint GLASS_RAYS = 8u;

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

// The fit once per hit: every light, the ambient and what lies behind glass share it.
float2 toward_eye(inout TracedSurface s, float3 v)
{
    // As the path tracer: a normal tilted away from the viewer bends nothing.
    if (s.layers.transmission > 0.0 && dot(s.normal, v) < 1e-4)
        s.normal = s.face_normal;
    SurfaceLayers layers = s.layers;
    float2 energy = layers_toward(layers, s.normal, v, s.roughness);
    film_toward(layers, surface_reflectance(s.albedo, s.metallic, s.dielectric), s.normal, v);
    s.layers = layers;
    return energy;
}

// A hit's light towards the eye, before the fog; the sun's shadow rays turn with the pixel.
float3 ray_traced_light(TracedSurface s, float3 v, float2 energy, uint2 pixel)
{
    if (s.unlit)
        return s.albedo;
    float turn = (float(bayer_rank(pixel)) + 0.5) / 64.0;
    return direct_light(s, v, energy, turn) + traced_ambient(s, v, energy) + s.emissive * coat_transmission(s.layers);
}

// What the sky pass draws along `dir`, for glass before it.
float3 sky_behind_glass(Fog fog, float3 dir)
{
    TracerScene scene;
    TracerFogVolume volume;
    return fogged(volume, fog, scene.camera_sky(dir), fog.eye + dir * fog_sky_distance(fog));
}

// Where a ray goes on through the glass at `s`, `left` taking what the surface keeps; all of it turns back past total reflection.
TracedSegment behind_glass(TracedSurface s, float3 v, float2 energy, RayCone cone, float2 u, inout float3 left, inout float3 medium)
{
    SurfaceLayers layers = s.layers;
    s.dielectric = dielectric_seen(s.dielectric, layers, s.normal);
    TracedSegment next;
    next.tmin = TRACE_TMIN;
    next.tmax = TRACE_TMAX;
    next.cone = cone;
    next.blends = MEETS_SEEN_BLENDS;
    if (dot(layers.through, layers.through) > 0.0)
    {
        left *= through_share(s.albedo, s.metallic, hit_reflectance(s), energy, layers) * layers_transmission(layers);
        next.direction = through_direction(s.normal, layers, u);
        if (layers.thickness > 0.0)
            medium = layers.absorption;
    }
    else
        next.direction = reflect(-v, s.normal);
    next.origin = ray_start(s, next.direction);
    return next;
}

// The C++ ray-traced mode; alpha is the NDC depth of what is no glass for the clouds, as raytrace.rgen.slang writes it.
float4 ray_trace_pixel(uint2 pixel)
{
    TraceRay eye = pixel_ray(float2(pixel) + 0.5);
    eye.blends = MEETS_SEEN_BLENDS;
    CameraRay middle = { eye.origin, eye.direction, eye.tmax };
    RayCone seen = pixel_cone(middle, float2(pixel) + 0.5, traceFrame.cloud_shadow_gate.w);
    Fog fog = fog_unpack(traceFrame.fog);
    TracerFogVolume volume;
    float turn = (float(bayer_rank(pixel)) + 0.5) / 64.0;
    float3 color = float3(0.0);
    float depth = FAR_DEPTH;
    uint rays = 1u;
    // One closest-hit call site: a frosted pane's other rays start at the eye again.
    for (uint i = 0u; i < rays; i++)
    {
        TraceRay ray = eye;
        RayCone cone = seen;
        // The pixel moves both numbers: rays at fixed widths of the lobe would never reach its tail.
        float2 u = float2((float(i) + frac(64.0 * turn * 0.61803399)) / float(GLASS_RAYS), frac(float(i) * 0.61803399 + turn));
        float3 left = float3(1.0);
        float3 medium = float3(0.0);
        // How far along the ray the last blended surface lies, up to which the medium has taken its part.
        float walked = 0.0;
        // The air's light before the last glass, which seen_at gives what lies behind it once more.
        float3 air = float3(0.0);
        // What lies before the first glass is the same for all its rays, so the first one counts it.
        bool shared = true;
        for (uint layer = 0u; layer < BLEND_LAYERS; layer++)
        {
            TraceHit hit = trace_closest(ray);
            if (hit.instance == TRACE_NO_HIT)
            {
                // At the far plane's depth the sky pass draws over a miss, against the traced depth.
                if (layer > 0u)
                    color += left * max(sky_behind_glass(fog, ray.direction) - air, float3(0.0));
                break;
            }
            TracedSurface s = shade_hit(ray, hit, cone);
            left *= body_left(medium, hit.t - walked);
            bool glass = s.layers.transmission > 0.0 && s.coverage == 1.0;
            float covered = glass || layer + 1u == BLEND_LAYERS ? 1.0 : s.coverage;
            float2 energy = toward_eye(s, -ray.direction);
            // From inside a body it mirrors the body, not the sky.
            if (s.layers.bend >= 1.0 && (i == 0u || !shared))
                color += left * covered
                         * max(seen_at(volume, fog, ray_traced_light(s, -ray.direction, energy, pixel), s.position) - air, float3(0.0));
            if (i == 0u)
                depth = max(depth, !glass && covered > 0.5 && depth <= NEXT_TO_FAR ? ndc_depth(ray, hit) : NEXT_TO_FAR);
            if (!glass)
            {
                // Front to back through the blended surfaces, as raster lays them over each other back to front.
                left *= 1.0 - covered;
                if (covered == 1.0)
                    break;
                walked = hit.t;
                ray.tmin = behind_blend(hit.t);
                continue;
            }
            if (shared)
            {
                rays = s.layers.through_alpha > 0.0 ? GLASS_RAYS : 1u;
                left /= float(rays);
                shared = false;
            }
            air = seen_at(volume, fog, float3(0.0), s.position);
            TracedSegment next = behind_glass(s, -ray.direction, energy, bounced_cone(cone, hit.t, CLEAR_DENSITY), u, left, medium);
            ray = trace_ray(next);
            cone = next.cone;
            walked = 0.0;
        }
    }
    return float4(color, depth);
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
