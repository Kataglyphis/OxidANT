// Both renderers' path tracer: a scene gives its rays, its sky and its lights, and trace_path walks one path over them.

import blend_chance;
import constants;
import denoise;
import emitters;
import fog;
import layered_bounce;
import layered_brdf;
import path_estimator;
import punctual_light;
import ray_cone;
import sky_table;
import sun_disk;
import surface_lighting;
import trace_constants;
import thin_film;
import transmission;

// A hit as both renderers shade it.
struct TracedSurface
{
    float3 position;
    // Both face the ray's origin: the face normal offsets the next ray and bounds it, the shading normal lights.
    float3 face_normal;
    float3 normal;
    float3 albedo;
    float3 emissive;
    float metallic;
    // surface_reflectance's third input.
    float4 dielectric;
    float roughness;
    float occlusion;
    // How much of what lies behind it a BLEND surface covers, 1 for the others. A path meets it that often and never reads it.
    float coverage;
    bool unlit;
    SurfaceLayers layers;
    // emitter_density of the triangle it lies on: 0 for a surface that does not glow, or that only bounces find.
    float emitter_density;
};

// A ray over [tmin, tmax] along a unit direction.
struct TracedSegment
{
    float3 origin;
    float tmin;
    float3 direction;
    float tmax;
    RayCone cone;
    uint blends; // which blended surfaces it meets, blend_chance.slang's choice
};

// A light's unshadowed term at a surface, and the shadow ray that decides it.
struct LightSample
{
    float3 radiance;
    float3 l;
    float distance;
    // The blended surfaces that shadow it: all, but for light that bounces find too, which reaches both the same way.
    uint blends;
};

// What a renderer gives its path tracer: the C++ engine's over ray queries, OxidANT's over bvh_traverse.
interface ITracedScene : ISkyTable, IEmitters
{
    // The closest surface along the segment, its textures as wide as the cone; false when the segment hits nothing.
    bool closest(TracedSegment ray, out TracedSurface s);
    // Whether nothing that `blends` meets lies within `distance` along `l` from the surface, MASK cut-outs alpha-tested.
    bool visible(TracedSurface s, float3 l, float distance, uint blends);
    // A drawn point of a glowing triangle as closest would shade it for `ray`; black where its alpha lets the ray through.
    TracedSurface emitter_surface(TracedSegment ray, EmitterPoint drawn);
    // What a camera ray that hits nothing sees: the drawn sky.
    float3 camera_sky(float3 dir);
    // What a bounce from `origin` that misses gets, the sky table's light: the raster's ambient sky through the clouds.
    float3 bounce_sky(float3 origin, float3 dir);
    // Towards the middle of the sun, unit.
    float3 sun_direction();
    // The tangent of the sun's angular radius; 0 for a hard sun.
    float sun_tan_radius();
    float3 sun_radiance();
    // The share of the sun's light the clouds let through to `position`: 1 without clouds.
    float sun_transmittance(float3 position);
    // The fog the camera looks through; its density is 0 without one.
    Fog fog();
    uint punctual_count();
    PunctualLight punctual(uint index);
    bool furnace_on();
    // The white furnace's uniform sky.
    float3 furnace_sky();
    // The white furnace's surface: metallic, roughness.
    float2 furnace_material();
}

// What a miss leaves in closest's surface: nothing shades it, and the depth probe reads only its position.
[ForceInline]
TracedSurface no_surface()
{
    TracedSurface s = {};
    return s;
}

float4 hit_reflectance(TracedSurface s)
{
    return filmed(surface_reflectance(s.albedo, s.metallic, s.dielectric), s.layers);
}

// Where a ray along `l` leaves the surface: off the side it goes to.
float3 ray_start(TracedSurface s, float3 l)
{
    float side = goes_through(s.layers, s.normal, l) ? -1.0 : 1.0;
    return s.position + s.face_normal * (TRACE_SURFACE_OFFSET * side);
}

[ForceInline]
LightSample unlit_sample()
{
    LightSample o;
    o.radiance = float3(0.0);
    o.l = float3(0.0, 1.0, 0.0);
    o.distance = 0.0;
    o.blends = MEETS_EVERY_BLEND;
    return o;
}

// A directional light towards `l`, through the raster's BRDF; energy and s.layers are the hit's from layers_toward.
LightSample sun_sample(TracedSurface s, float3 v, float2 energy, float3 l, float3 radiance)
{
    LightSample o = unlit_sample();
    o.l = l;
    o.distance = TRACE_TMAX;
    if (!layers_face(s.layers, s.normal, l))
        return o;
    o.radiance = layered_direct(s.normal, v, l, s.albedo, s.metallic, s.roughness, hit_reflectance(s), radiance, energy,
        s.layers);
    return o;
}

// The scene's sun at the surface, seen along `l`, dimmed by the clouds between them before its shadow ray.
LightSample sun_light_sample<S : ITracedScene>(S scene, TracedSurface s, float3 v, float2 energy, float3 l)
{
    return sun_sample(s, v, energy, l, scene.sun_radiance() * scene.sun_transmittance(s.position));
}

// Towards a random point of the scene's sun; a hard one draws no number, so its paths stay the ones they were.
float3 drawn_sun_direction<S : ITracedScene>(S scene, inout PathRng rng)
{
    float3 l = scene.sun_direction();
    float tan_radius = scene.sun_tan_radius();
    if (tan_radius > 0.0)
        l = sun_disk_direction(l, tan_radius, unit_disk_point(rng_next_pair(rng)));
    return l;
}

// A punctual light as punctual_lighting lights it, its shadow ray stopping short of the light.
LightSample punctual_sample(TracedSurface s, float3 v, float2 energy, PunctualLight light)
{
    LightSample o = unlit_sample();
    PunctualIncidence incidence = punctual_incidence(light, s.position);
    o.l = incidence.l;
    o.distance = incidence.distance * TRACE_LIGHT_SPAN;
    if (incidence.attenuation <= 0.0 || !layers_face(s.layers, s.normal, incidence.l))
        return o;
    o.radiance = layered_direct(s.normal, v, incidence.l, s.albedo, s.metallic, s.roughness, hit_reflectance(s),
        light.radiance * incidence.attenuation, energy, s.layers);
    return o;
}

// Its term, or nothing when the shadow ray is blocked; a zero term traces no ray.
float3 shadowed<S : ITracedScene>(S scene, TracedSurface s, LightSample light)
{
    return any(light.radiance > 0.0) && scene.visible(s, light.l, light.distance, light.blends) ? light.radiance : float3(0.0);
}

// The lights one pick weighs at most; past it, one drawn light stands for each of this many stretches of the list.
static const uint LIGHT_CANDIDATES = 16u;

// One punctual light for one shadow ray, picked by its unshadowed light here, over its chance (resampled importance sampling).
LightSample picked_punctual_sample<S : ITracedScene>(S scene, TracedSurface s, float3 v, float2 energy, inout PathRng rng)
{
    const float3 LUMA = float3(0.2126, 0.7152, 0.0722);
    LightSample picked = unlit_sample();
    uint count = scene.punctual_count();
    // No draw without lights.
    if (count == 0u)
        return picked;
    uint candidates = min(count, LIGHT_CANDIDATES);
    float2 u = rng_next_pair(rng);
    float total = 0.0;
    float chosen = 1.0;
    for (uint i = 0u; i < candidates; i++)
    {
        uint first = i * count / candidates;
        uint stretch = (i + 1u) * count / candidates - first;
        LightSample light = punctual_sample(s, v, energy, scene.punctual(first + drawn_index(u.y, stretch)));
        light.radiance *= float(stretch);
        float weight = dot(light.radiance, LUMA);
        if (weight <= 0.0)
            continue;
        total += weight;
        float share = weight / total;
        // One number decides every step: what is left of it past a decision is uniform again.
        if (u.x <= share)
        {
            picked = light;
            chosen = weight;
            u.x /= share;
        }
        else
            u.x = (u.x - share) / (1.0 - share);
    }
    picked.radiance *= total / chosen;
    return picked;
}

// The sky along a direction drawn by its light, for the share of it that bounces do not bring.
LightSample sky_light_sample<S : ITracedScene>(S scene, TracedSurface s, float3 v, float2 energy, inout PathRng rng)
{
    LightSample o = unlit_sample();
    // No draw without a table.
    if (scene.sky_table_edge() == 0u)
        return o;
    float2 pick = rng_next_pair(rng);
    SkyDraw sky = draw_sky(scene, pick, rng_next_pair(rng));
    Bounce bounce = layered_towards(sky.direction, s.normal, s.face_normal, v, s.albedo, s.metallic, s.roughness,
        hit_reflectance(s), energy, s.layers);
    o.l = bounce.direction;
    o.distance = TRACE_TMAX;
    o.blends = blend_choice(rng, 1u);
    if (bounce.pdf <= 0.0 || sky.pdf <= 0.0)
        return o;
    // f n.l over the table's density: the bounce's weight has its own density in it.
    o.radiance = bounce.weight * (bounce.pdf / sky.pdf * power_heuristic(sky.pdf, bounce.pdf))
                 * scene.bounce_sky(s.position, o.l);
    return o;
}

// A normal tilted away from the viewer leaves no lobe to shade, so the face normal shades; raster has no such rule.
float3 facing_normal(TracedSurface s, float3 v)
{
    return dot(s.normal, v) < 1e-4 ? s.face_normal : s.normal;
}

// A surface's own light towards the unit `v`, as trace_path adds it: its coat keeps some.
float3 emission_towards(TracedSurface s, float3 v)
{
    SurfaceLayers layers = s.layers;
    coat_toward(layers, facing_normal(s, v), v);
    return s.emissive * coat_transmission(layers);
}

// A glowing triangle's light from a point drawn by it, for the share of it that bounces do not bring.
LightSample emitter_light_sample<S : ITracedScene>(S scene, TracedSurface s, TracedSegment arrived, float2 energy, inout PathRng rng)
{
    LightSample o = unlit_sample();
    // No draw without a table.
    if (scene.emitter_instances() == 0u)
        return o;
    float2 which = rng_next_pair(rng);
    float2 part = rng_next_pair(rng);
    EmitterPoint drawn = draw_emitter(scene, which, part, rng_next_pair(rng));
    // From where the shadow ray and the next bounce leave.
    TracedSegment ray;
    ray.origin = ray_start(s, drawn.position - s.position);
    ray.tmin = TRACE_TMIN;
    ray.tmax = distance(drawn.position, ray.origin);
    // Where no bounce looks.
    if (ray.tmax <= ray.tmin || ray.tmax >= TRACE_TMAX)
        return o;
    Bounce bounce = layered_towards(drawn.position - ray.origin, s.normal, s.face_normal, -arrived.direction, s.albedo, s.metallic,
        s.roughness, hit_reflectance(s), energy, s.layers);
    ray.direction = bounce.direction;
    // As wide as the bounce that this draw stands in for, so both read one lamp.
    ray.cone = bounced_cone(arrived.cone, distance(arrived.origin, s.position), bounce.pdf);
    // Glass before the lamp and a lamp of glass let it through as often as they do a bounce.
    ray.blends = blend_choice(rng, 2u);
    o.blends = ray.blends;
    o.l = bounce.direction;
    o.distance = ray.tmax * TRACE_LIGHT_SPAN;
    float pdf = emitter_pdf(drawn.density, drawn.normal, o.l, ray.tmax);
    if (bounce.pdf <= 0.0 || pdf <= 0.0)
        return o;
    // f n.l over the draw's density, as in sky_light_sample.
    o.radiance = bounce.weight * (bounce.pdf / pdf * power_heuristic(pdf, bounce.pdf))
                 * emission_towards(scene.emitter_surface(ray, drawn), -o.l);
    return o;
}

// How much of a hit's own light the ray that found it brings: a draw brings the rest of what a bounce of density `pdf` finds.
float emission_share(TracedSurface s, TracedSegment ray, uint bounce, float pdf)
{
    if (bounce == 0u)
        return 1.0;
    return power_heuristic(pdf, emitter_pdf(s.emitter_density, s.face_normal, ray.direction, distance(s.position, ray.origin)));
}

// What the fog before a camera ray's end does to the picture.
struct PathFog
{
    float3 left;         // the share of the light from the ray's end that still reaches the eye
    float3 sky;          // the sky's light the fog sends there, and all the light of the far air before a surface
    TracedSurface point; // a point of the fog, drawn by the light it sends; nothing but its position counts
    LightSample sun;     // the sun's light that point stands for, before its shadow ray
};

PathFog no_path_fog()
{
    PathFog o;
    o.left = float3(1.0);
    o.sky = float3(0.0);
    o.point = no_surface();
    o.sun = unlit_sample();
    return o;
}

// The scene's fog along a camera ray to the surface at `position`, or to the sky. It draws no number without fog.
PathFog path_fog<S : ITracedScene>(S scene, float3 dir, bool hit, float3 position, inout PathRng rng)
{
    PathFog o = no_path_fog();
    Fog fog = scene.fog();
    if (scene.furnace_on())
        return o;
    float distance = hit ? dot(position - fog.eye, dir) : fog_sky_distance(fog);
    // The sky has its own air in it.
    if (hit && fog.far_takes.x > 0.0)
    {
        o.left = far_air_left(fog, distance);
        o.sky = far_air_light(fog, dir) * (1.0 - o.left);
    }
    if (fog.density <= 0.0)
        return o;
    float left = exp(-fog_optical_depth(fog, dir.y, distance));
    o.left *= left;
    o.sky = o.sky * left + fog.sky * (1.0 - left);
    o.point.position = fog.eye + dir * fog_drawn_distance(fog, dir.y, distance, rng_next(rng));
    o.sun.l = drawn_sun_direction(scene, rng);
    o.sun.distance = TRACE_TMAX;
    // The disk's middle glows, as in the raster modes; its points only decide how much of it the fog sees.
    o.sun.radiance = fog_glow(fog, dir) * ((1.0 - left) * scene.sun_transmittance(o.point.position));
    return o;
}

// What a body leaves of a light on its way to the surface; the sky and the sun lie past every body, as a bounce to them has it.
float3 body_left_of(LightSample light, TracedSurface s, float3 medium)
{
    return light.distance < TRACE_TMAX ? body_left(medium_along(s.layers, s.normal, light.l, medium), light.distance) : float3(1.0);
}

// The sun, one punctual light, the sky and one emitter on a surface and the sun in the fog before it, a shadow ray each.
float3 next_event<S : ITracedScene>(S scene, TracedSurface s, bool takes_light, bool bounces, TracedSegment arrived, float2 energy,
    float3 throughput, float3 medium, PathFog fog, inout PathRng rng)
{
    float3 v = -arrived.direction;
    if (scene.furnace_on())
        return float3(0.0);
    LightSample lights[5] = { unlit_sample(), unlit_sample(), unlit_sample(), unlit_sample(), fog.sun };
    if (takes_light)
    {
        float3 to_sun = drawn_sun_direction(scene, rng);
        lights[0] = sun_light_sample(scene, s, v, energy, to_sun);
        lights[1] = picked_punctual_sample(scene, s, v, energy, rng);
        // Only where a bounce would look for them too: the last surface of a path takes none of their light.
        if (bounces)
        {
            lights[2] = sky_light_sample(scene, s, v, energy, rng);
            lights[3] = emitter_light_sample(scene, s, arrived, energy, rng);
        }
        lights[0].radiance *= throughput;
        lights[1].radiance *= throughput * body_left_of(lights[1], s, medium);
        lights[2].radiance *= throughput;
        lights[3].radiance *= throughput * body_left_of(lights[3], s, medium);
    }
    float3 lit = float3(0.0);
    // One shadow-ray call site in a loop: SwiftShader inlines a whole traversal per call site, and compiles for minutes.
    for (uint i = 0u; i < 5u; i++)
    {
        TracedSurface from = s;
        if (i == 4u)
            from = fog.point;
        lit += shadowed(scene, from, lights[i]);
    }
    return lit;
}

// The furnace's one white surface everywhere, with its own metallic and roughness, and nothing emitted.
TracedSurface furnace_surface<S : ITracedScene>(S scene, TracedSurface s)
{
    float2 material = scene.furnace_material();
    s.albedo = float3(1.0);
    s.emissive = float3(0.0);
    s.unlit = false;
    s.layers = no_layers();
    s.metallic = material.x;
    s.roughness = clamp(material.y, MIN_ROUGHNESS, 1.0);
    return s;
}

// The sky a path ends in: a camera ray sees the drawn one, a bounce of density `pdf` its share of the ambient term's.
float3 path_miss<S : ITracedScene>(S scene, float3 origin, float3 dir, uint bounce, float pdf)
{
    float3 sky;
    if (scene.furnace_on())
        sky = scene.furnace_sky();
    else if (bounce == 0u)
        sky = scene.camera_sky(dir);
    else
        sky = scene.bounce_sky(origin, dir) * power_heuristic(pdf, sky_table_pdf(scene, dir));
    return sky;
}

// The clouds' depth probe: the unjittered ray through the pixel centre, and the first surface it meets.
struct PathDepth
{
    bool wanted;
    TracedSegment ray;
    bool hit;
    float3 position;
    // For the denoiser, what the path met first: how it reflects, 1 for light of its own, and its normal, 0 off the pixel's surface.
    float3 albedo;
    float3 normal;
};

PathDepth no_depth()
{
    PathDepth d;
    d.wanted = false;
    d.ray.origin = float3(0.0);
    d.ray.tmin = 0.0;
    d.ray.direction = float3(0.0, 0.0, 1.0);
    d.ray.tmax = 0.0;
    d.ray.cone.width = 0.0;
    d.ray.cone.spread = 0.0;
    d.ray.blends = MEETS_MOST_BLENDS;
    d.hit = false;
    d.position = float3(0.0);
    d.albedo = float3(1.0);
    d.normal = float3(0.0);
    return d;
}

// One path of at most `max_bounces` segments from `camera`, a ray from the near plane jittered inside its pixel.
float3 trace_path<S : ITracedScene>(S scene, TracedSegment camera, uint max_bounces, inout PathRng rng, inout PathDepth depth)
{
    // A wanted depth probe takes the loop's first pass: SwiftShader inlines one traversal per closest-hit call site.
    bool probing = depth.wanted;
    TracedSegment ray = probing ? depth.ray : camera;
    float3 throughput = float3(1.0);
    float3 radiance = float3(0.0);
    uint bounce = 0u;
    float bounce_pdf = 0.0;
    // Whether the path has met nothing but clear glass, which shows the sky the camera would see, and what its body absorbs.
    bool looking = true;
    float3 medium = float3(0.0);
    while (probing || bounce < max_bounces)
    {
        if (!probing && !russian_roulette_survives(bounce, throughput, rng))
            break;
        if (!probing)
            ray.blends = blend_choice(rng, 0u);
        TracedSurface s;
        bool hit = scene.closest(ray, s);
        // The depth behind glass, as raster has it: a clear one leaves none of its own.
        if (probing && hit && s.layers.transmission > 0.0)
        {
            ray.tmin = behind_blend(distance(ray.origin, s.position));
            continue;
        }
        if (probing)
        {
            depth.hit = hit;
            depth.position = s.position;
            probing = false;
            ray = camera;
            continue;
        }
        if (scene.furnace_on())
            s = furnace_surface(scene, s);
        PathFog fog = no_path_fog();
        // Scattered once, and only on the way to the eye: no bounce passes fog.
        if (bounce == 0u)
            fog = path_fog(scene, ray.direction, hit, s.position, rng);
        radiance += fog.sky;
        throughput *= fog.left;
        if (hit)
            throughput *= body_left(medium, distance(ray.origin, s.position));
        // KHR_materials_unlit ends the path at its albedo, a miss at the sky; emission joins before this surface absorbs.
        bool ends = !hit || s.unlit;
        float3 v = -ray.direction;
        s.normal = facing_normal(s, v);
        // The fit once per hit: both lights and the bounce share it.
        SurfaceLayers layers = s.layers;
        float2 energy = layers_toward(layers, s.normal, v, s.roughness);
        film_toward(layers, surface_reflectance(s.albedo, s.metallic, s.dielectric), s.normal, v);
        s.layers = layers;
        float3 own = s.unlit ? s.albedo : s.emissive * (coat_transmission(layers) * emission_share(s, ray, bounce, bounce_pdf));
        s.dielectric = dielectric_seen(s.dielectric, layers, s.normal);
        if (!hit)
            own = path_miss(scene, ray.origin, ray.direction, looking ? 0u : bounce, bounce_pdf);
        if (bounce == 0u)
        {
            bool shared = hit && depth.hit
                          && denoise_on_plane(depth.position, s.position, s.face_normal, distance(depth.position, ray.origin));
            depth.normal = shared ? s.normal : float3(0.0);
            // The layers' own part goes with the reflectance, or the light over a dark cloth would look brighter than it is.
            float3 mirrored = layered_albedo(hit_reflectance(s).rgb, layers);
            float3 scattered = s.albedo * layers_transmission(layers);
            depth.albedo = ends ? float3(1.0) : denoise_albedo(scattered, s.metallic, mirrored, fog.left);
        }
        radiance += throughput * own + next_event(scene, s, !ends, bounce + 1u < max_bounces, ray, energy, throughput,
            medium, fog, rng);
        if (ends)
            break;
        Bounce next = layered_bounce(s.normal, s.face_normal, v, s.albedo, s.metallic, s.roughness,
            hit_reflectance(s), energy, layers, rng);
        if (all(next.weight == float3(0.0)))
            break;
        throughput *= next.weight;
        bool through = goes_through(layers, s.normal, next.direction);
        medium = medium_along(layers, s.normal, next.direction, medium);
        looking = looking && through && next.pdf >= CLEAR_DENSITY;
        ray.cone = bounced_cone(ray.cone, distance(ray.origin, s.position), next.pdf);
        ray.origin = ray_start(s, next.direction);
        ray.tmin = TRACE_TMIN;
        // The bounce normalizes it, which tmin and tmax assume.
        ray.direction = next.direction;
        ray.tmax = TRACE_TMAX;
        bounce_pdf = next.pdf;
        bounce++;
    }
    return radiance;
}
