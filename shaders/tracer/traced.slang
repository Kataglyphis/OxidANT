import blend_chance;
import bvh_traverse;
import camera_ray;
import denoise;
import fog;
import fullscreen;
import glass_rays;
import hdr_safe;
import layered_brdf;
import noise;
import path_estimator;
import path_integrator;
import ray_cone;
import scene_depth;
import sun_disk;
import thin_lens;
import trace_constants;
import trace_shading;
import transmission;

// The ray- and path-traced modes' kernels: each dispatch shades one tile into the accumulation, which trace_resolve.slang copies into the HDR target.

// The depth of thin glass before the sky, so that the sky pass leaves it and the clouds lie before it.
static const float NEXT_TO_FAR = 1e-9;

// The sun over its disk and every punctual light, each shadow ray as raytrace.rchit.slang traces it; `turn` is the pixel's and `medium` what absorbs there.
float3 direct_light<let GLASS : bool>(TracedSurface s, float3 v, float2 energy, float turn, float3 medium)
{
    TracerScene<GLASS, true> scene;
    float tan_radius = scene.sun_tan_radius();
    // The disk's middle lights the surface; its points only decide how much of it the surface sees.
    LightSample sun = sun_light_sample(scene, s, v, energy, scene.sun_direction());
    uint sun_rays = any(sun.radiance > 0.0) ? sun_ray_count(tan_radius) : 0u;
    uint traced = 0u;
    uint sunlit = 0u;
    float3 sunshine = float3(0.0);
    bool tinted = false;
    float3 lit = float3(0.0);
    // One shadow-ray call site, as in next_event: SwiftShader inlines a whole traversal per call site.
    for (uint i = 0u; i < sun_rays + scene.punctual_count(); i++)
    {
        LightSample light = sun;
        if (i >= sun_rays)
            light = punctual_sample(s, v, energy, scene.punctual(i - sun_rays));
        else if (tan_radius > 0.0)
            light.l = sun_disk_direction(sun.l, tan_radius, sun_ray_point(i, turn));
        light.glass = PASSES_ALL_GLASS;
        float3 left = any(light.radiance > 0.0) ? light_left(scene, s, light, medium) : float3(0.0);
        if (i >= sun_rays)
        {
            lit += light.radiance * left;
            continue;
        }
        traced++;
        sunshine += left;
        sunlit += any(left > 0.0) ? 1u : 0u;
        tinted = tinted || (any(left > 0.0) && any(left < 1.0));
        // On to the punctual lights once the rim has settled the disk, which it cannot do for glass of many colours.
        if (!tinted && sun_rays_agree(traced, sunlit))
            i = sun_rays - 1u;
    }
    return lit + sun.radiance * (sunshine / float(max(traced, 1u)));
}

// A hit's light towards the eye through `medium`, before the fog; the sun's shadow rays turn with the pixel.
float3 ray_traced_light<let GLASS : bool>(TracedSurface s, float3 v, float2 energy, uint2 pixel, float3 medium)
{
    if (s.unlit)
        return s.albedo;
    float turn = (float(bayer_rank(pixel)) + 0.5) / 64.0;
    return direct_light<GLASS>(s, v, energy, turn, medium) + traced_ambient(s, v, energy) + s.emissive * coat_transmission(s.layers);
}

// What the sky pass draws along `dir`, for glass before it.
float3 sky_behind_glass(Fog fog, float3 dir)
{
    TracerScene<true, true> scene;
    TracerFogVolume volume;
    return fogged(volume, fog, scene.camera_sky(dir), fog.eye + dir * fog_sky_distance(fog));
}

// ray_trace_pixel for a scene where every ray ends at its first hit: the same picture, without the loops through glass.
float4 ray_trace_solid_pixel(uint2 pixel)
{
    TraceRay ray = pixel_ray(float2(pixel) + 0.5);
    TraceHit hit = trace_closest(ray);
    // At the far plane's depth the sky pass draws over a miss, against the traced depth.
    if (hit.instance == TRACE_NO_HIT)
        return float4(0.0, 0.0, 0.0, FAR_DEPTH);
    CameraRay middle = { ray.origin, ray.direction, ray.tmax };
    TracedSurface s = shade_hit<true>(ray, hit, pixel_cone(middle, float2(pixel) + 0.5, traceFrame.cloud_shadow_gate.w));
    float2 energy = toward_eye(s, -ray.direction);
    TracerFogVolume volume;
    float3 light = ray_traced_light<false>(s, -ray.direction, energy, pixel, float3(0.0));
    return float4(seen_at(volume, fog_unpack(traceFrame.fog), light, s.position), ndc_depth(ray, hit));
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
    uint colors = 1u;
    // One closest-hit call site: a frosted pane's other rays start at the eye again.
    for (uint i = 0u; i < rays; i++)
    {
        TraceRay ray = eye;
        RayCone cone = seen;
        float3 left = float3(1.0);
        float3 medium = float3(0.0);
        // How far along the ray the last blended surface lies, up to which the medium has taken its part.
        float walked = 0.0;
        // The air's light before the last glass, which seen_at gives what lies behind it once more.
        float3 air = float3(0.0);
        // What lies before the first glass is the same for all its rays, so the first one counts it.
        bool shared = true;
        // Glass that does not disperse takes no notice of it.
        uint channel = i % ALL_COLORS;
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
            TracedSurface s = shade_hit<true>(ray, hit, cone);
            left *= body_left(medium, hit.t - walked);
            bool glass = looks_through(s);
            float covered = glass || layer + 1u == BLEND_LAYERS ? 1.0 : s.coverage;
            float2 energy = toward_eye(s, -ray.direction);
            // From inside a body it mirrors the body, not the sky.
            if (s.layers.bend >= 1.0 && (i == 0u || !shared))
                color += left * covered
                         * max(seen_at(volume, fog, ray_traced_light<true>(s, -ray.direction, energy, pixel, medium), s.position) - air, float3(0.0));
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
                colors = glass_colors(s.layers);
                channel = colors > 1u ? channel : ALL_COLORS;
                rays = colors * (s.layers.through_alpha > 0.0 ? GLASS_RAYS : 1u);
                left *= only_color(channel) * (float(colors) / float(rays));
                shared = false;
            }
            air = seen_at(volume, fog, float3(0.0), s.position);
            GlassWay way = behind_glass(s, -ray.direction, energy, glass_draw(i / colors, turn), channel);
            left *= way.left;
            medium = way.crossed ? way.absorption : medium;
            cone = bounced_cone(cone, hit.t, CLEAR_DENSITY);
            TracedSegment next = { way.origin, TRACE_TMIN, way.direction, TRACE_TMAX, cone, MEETS_SEEN_BLENDS };
            ray = trace_ray(next);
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

// cs_ray_trace for a scene without glass and blended surfaces.
[shader("compute")]
[numthreads(TRACE_GROUP_SIZE, TRACE_GROUP_SIZE, 1)]
void cs_ray_trace_solid(uint3 id : SV_DispatchThreadID)
{
    uint2 pixel;
    if (!tile_pixel(id.xy, pixel))
        return;
    float4 traced = ray_trace_solid_pixel(pixel);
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
float3 trace_pixel_path<let FULL : bool>(uint2 pixel, inout PathRng rng, inout PathDepth depth)
{
    float2 jitter = rng_next_pair(rng);
    TracerScene<FULL, FULL> scene;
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
void path_trace_thread<let FULL : bool>(uint2 thread)
{
    uint2 pixel;
    if (!tile_pixel(thread, pixel))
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
        float3 path = clamp_sample(hdr_safe(trace_pixel_path<FULL>(pixel, rng, probe)), asfloat(traceTile.samples.w));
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

[shader("compute")]
[numthreads(TRACE_GROUP_SIZE, TRACE_GROUP_SIZE, 1)]
void cs_path_trace(uint3 id : SV_DispatchThreadID)
{
    path_trace_thread<true>(id.xy);
}

// cs_path_trace for a scene without glass, blended surfaces, textures and layers.
[shader("compute")]
[numthreads(TRACE_GROUP_SIZE, TRACE_GROUP_SIZE, 1)]
void cs_path_trace_plain(uint3 id : SV_DispatchThreadID)
{
    path_trace_thread<false>(id.xy);
}
