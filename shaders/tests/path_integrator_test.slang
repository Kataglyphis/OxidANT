import emitters;
import fog;
import kernel_vectors;
import layered_brdf;
import path_estimator;
import path_integrator;
import punctual_light;
import surface_lighting;
import thin_film;
import trace_constants;
import transmission;

// Every public path_integrator.slang function, one thread per case of vectors/path_integrator.json; both renderers' runners check it.

// The lamp's height over the floor and half its side.
static const float LAMP_HEIGHT = 3.0;
static const float LAMP_REACH = 1.5;
// The lowest of the panes over the floor, and how far apart they are.
static const float PANE_HEIGHT = 0.5;
static const float PANE_STEP = 0.0625;

// A floor at y = 0 seen from above, under a sky: every hit is the case's surface, and a wall blocks lights beyond l.x 0.5.
struct FloorScene : ITracedScene
{
    TracedSurface floor;
    float3 sun_l;
    float3 sun_rad;
    PunctualLight light;
    uint lights;
    float4 furnace;
    float sun_t;
    float sun_tan;
    FogParams air;
    uint table_edge;
    float table_yaw;
    // What a square lamp of two triangles over the floor sends; black for no lamp.
    float3 lamp;
    // Glass over the whole floor, pane over pane; with a thickness every two are the skins of a body.
    uint panes;
    TracedSurface pane;
    float4 pane_glass;
    float4 pane_absorption;

    // The closest pane along the ray.
    bool pane_hit(TracedSegment ray, out TracedSurface s)
    {
        s = pane;
        float nearest = ray.tmax;
        bool found = false;
        for (uint i = 0u; i < panes; i++)
        {
            float t = (PANE_HEIGHT + PANE_STEP * float(i) - ray.origin.y) / ray.direction.y;
            if (t < ray.tmin || t > nearest)
                continue;
            found = true;
            nearest = t;
            s.position = ray.origin + ray.direction * t;
            s.face_normal = float3(0.0, ray.direction.y > 0.0 ? -1.0 : 1.0, 0.0);
            s.normal = s.face_normal;
            lay_glass(s.layers, pane_glass, pane_absorption, pane.roughness, (i % 2u == 0u) == (ray.direction.y > 0.0));
        }
        return found;
    }
    // It dims with the width of the ray that sees it, as a fine texture would change.
    TracedSurface lamp_surface(TracedSegment ray, float t)
    {
        TracedSurface s = floor;
        s.position = ray.origin + ray.direction * t;
        s.face_normal = float3(0.0, -1.0, 0.0);
        s.normal = -floor.normal;
        s.emissive = lamp / (1.0 + ray.cone.width + ray.cone.spread * t);
        return s;
    }
    TracedSurface emitter_surface(TracedSegment ray, EmitterPoint drawn)
    {
        return lamp_surface(ray, ray.tmax);
    }
    uint emitter_instances()
    {
        return any(lamp > 0.0) ? 2u : 0u;
    }
    // The first instance does not glow and hands every draw to the second.
    EmitterCell emitter_instance(uint index)
    {
        EmitterCell o = { float(index), 1u, float(index), 0u };
        return o;
    }
    EmitterCell emitter_triangle(uint index)
    {
        // The second triangle sends three times the first one's light.
        EmitterCell head = { 0.0, 0u, 0.0, 2u };
        EmitterCell first = { 0.5, 1u, 0.25, 0u };
        EmitterCell second = { 1.0, 1u, 0.75, 1u };
        return index == 0u ? head : (index == 1u ? first : second);
    }
    EmitterCorners emitter_corners(uint instance, uint triangle)
    {
        EmitterCorners o;
        o.a = float3(-LAMP_REACH, LAMP_HEIGHT, -LAMP_REACH);
        o.b = triangle == 0u ? float3(LAMP_REACH, LAMP_HEIGHT, -LAMP_REACH) : float3(LAMP_REACH, LAMP_HEIGHT, LAMP_REACH);
        o.c = triangle == 0u ? float3(LAMP_REACH, LAMP_HEIGHT, LAMP_REACH) : float3(-LAMP_REACH, LAMP_HEIGHT, LAMP_REACH);
        return o;
    }
    bool closest(TracedSegment ray, out TracedSurface s)
    {
        if (pane_hit(ray, s))
            return true;
        float up = (LAMP_HEIGHT - ray.origin.y) / ray.direction.y;
        float3 at = ray.origin + ray.direction * up;
        if (any(lamp > 0.0) && ray.direction.y > 0.0 && abs(at.x) < LAMP_REACH && abs(at.z) < LAMP_REACH && up <= ray.tmax)
        {
            s = lamp_surface(ray, up);
            s.emitter_density = emitter_density(this, 1u, at.x > at.z ? 0u : 1u);
            return true;
        }
        float t = -ray.origin.y / ray.direction.y;
        bool found = ray.direction.y < 0.0 && t >= ray.tmin && t <= ray.tmax;
        s = floor;
        s.position = found ? ray.origin + ray.direction * t : float3(0.0);
        return found;
    }
    uint blocker(TracedSegment ray, bool any_hit, out TracedSurface s)
    {
        if (pane_hit(ray, s))
            return BLOCKED_BY_GLASS;
        return ray.direction.x < 0.5 ? BLOCKED_BY_NOTHING : BLOCKED_BY_SOLID;
    }
    float3 camera_sky(float3 dir)
    {
        return dir * 0.5 + 0.5;
    }
    float3 bounce_sky(float3 origin, float3 dir)
    {
        return (dir * 0.5 + 0.5) * (0.25 + 0.01 * origin.x);
    }
    uint sky_table_edge()
    {
        return table_edge;
    }
    // sky_table_test.slang's SteppedTable.
    float table_share(uint index)
    {
        return 0.25 + 0.5 * float(index % 5u);
    }
    float4 sky_table_cell(uint index)
    {
        uint other = (index + 7u) % (6u * table_edge * table_edge);
        return float4(0.25 * float(index % 5u), float(other), table_share(index), table_share(other));
    }
    float sky_table_yaw()
    {
        return table_yaw;
    }
    float3 sun_direction()
    {
        return sun_l;
    }
    float sun_tan_radius()
    {
        return sun_tan;
    }
    float3 sun_radiance()
    {
        return sun_rad;
    }
    float sun_transmittance(float3 position)
    {
        return sun_t;
    }
    Fog fog()
    {
        return fog_unpack(air);
    }
    uint punctual_count()
    {
        return lights;
    }
    PunctualLight punctual(uint index)
    {
        // Each light a step further along z and dimmer than the last, so which one a pick takes shows.
        PunctualLight l = light;
        l.position.z += 0.5 * float(index);
        l.radiance /= 1.0 + float(index);
        return l;
    }
    bool furnace_on()
    {
        return furnace.w > 0.5;
    }
    float3 furnace_sky()
    {
        return float3(furnace.x);
    }
    float2 furnace_material()
    {
        return furnace.yz;
    }
};

PathRng read_rng(inout VectorInputs inputs)
{
    uint seed = inputs.u32();
    uint index = inputs.u32();
    PathRng rng = { seed, index, inputs.u32() };
    return rng;
}

[shader("compute")]
[numthreads(1, 1, 1)]
void path_integrator_test_main(uint3 tid : SV_DispatchThreadID)
{
    VectorInputs inputs = vector_inputs(tid.x);
    FloorScene scene;
    scene.floor = no_surface();
    scene.floor.face_normal = float3(0.0, 1.0, 0.0);
    scene.floor.normal = inputs.f32x3();
    scene.floor.albedo = inputs.f32x3();
    scene.floor.emissive = inputs.f32x3();
    scene.floor.metallic = inputs.f32();
    scene.floor.roughness = inputs.f32();
    scene.floor.dielectric = inputs.f32x4();
    scene.floor.occlusion = 1.0;
    scene.floor.unlit = inputs.u32() != 0u;
    scene.sun_l = inputs.f32x3();
    scene.sun_rad = inputs.f32x3();
    float4 a = inputs.f32x4();
    float4 b = inputs.f32x4();
    float4 c = inputs.f32x4();
    float4 d = inputs.f32x4();
    scene.light = unpack_punctual_light(a, b, c, d);
    scene.lights = inputs.u32();
    scene.furnace = inputs.f32x4();
    TracedSegment camera;
    camera.cone.width = 0.25;
    camera.cone.spread = 0.125;
    camera.blends = 0u;
    camera.origin = inputs.f32x3();
    camera.tmin = 0.0;
    camera.direction = inputs.f32x3();
    camera.tmax = inputs.f32();
    uint max_bounces = inputs.u32();
    PathRng rng = read_rng(inputs);
    bool probe = inputs.u32() != 0u;
    TracedSurface s = scene.floor;
    s.position = inputs.f32x3();
    float3 v = inputs.f32x3();
    scene.sun_t = inputs.f32();
    scene.sun_tan = inputs.f32();
    float4 lobes = inputs.f32x4();
    float4 sheen = inputs.f32x4();
    float3 vertex_normal = inputs.f32x3();
    scene.floor.layers = material_layers(lobes, sheen, vertex_normal, inputs.f32x4(), true);
    float4 glass = inputs.f32x4();
    float4 absorption = inputs.f32x4();
    lay_glass(scene.floor.layers, glass, absorption, scene.floor.roughness, true);
    float4 film = inputs.f32x4();
    lay_film(scene.floor.layers, film);
    s.layers = scene.floor.layers;
    scene.air.air = inputs.f32x4();
    scene.air.sky = inputs.f32x4();
    scene.air.eye = float4(camera.origin, 1.0);
    scene.air.axis = float4(camera.direction, 0.0);
    scene.air.corner = float4(0.0);
    scene.air.across = float4(0.0);
    scene.air.down = float4(0.0);
    scene.air.to_sun = float4(scene.sun_l, 0.0);
    scene.air.sun = float4(scene.sun_rad, 0.0);
    scene.air.far_takes = float4(inputs.f32x3(), 0.0);
    scene.air.far_molecules = float4(inputs.f32x3(), 0.0);
    scene.air.far_haze = float4(inputs.f32x3(), 0.0);
    scene.air.far_glow = float4(inputs.f32x3(), 0.0);
    scene.table_edge = inputs.u32();
    scene.table_yaw = inputs.f32();
    float bounce_pdf = inputs.f32();
    scene.lamp = inputs.f32x3();
    scene.panes = inputs.u32();
    float4 pane = inputs.f32x4();
    scene.pane = no_surface();
    scene.pane.albedo = pane.rgb;
    scene.pane.roughness = pane.w;
    scene.pane.dielectric = scene.floor.dielectric;
    lay_film(scene.pane.layers, film);
    scene.pane_glass = inputs.f32x4();
    scene.pane_absorption = inputs.f32x4();
    SurfaceLayers layers = s.layers;
    float2 energy = layers_toward(layers, s.normal, v, s.roughness);
    film_toward(layers, surface_reflectance(s.albedo, s.metallic, s.dielectric), s.normal, v);
    s.layers = layers;

    VectorOutputs outputs = vector_outputs(tid.x);
    TracedSurface none = no_surface();
    outputs.put(float4(none.position.x + none.normal.y + none.face_normal.z, none.albedo.x + none.emissive.y, none.roughness + none.metallic + none.occlusion, float(none.unlit)));
    LightSample unlit = unlit_sample();
    outputs.put(hit_reflectance(s));
    outputs.put(ray_start(s, camera.direction));
    outputs.put(float4(unlit.radiance, unlit.distance));
    outputs.put(unlit.l);
    LightSample sun = sun_sample(s, v, energy, scene.sun_l, scene.sun_rad);
    outputs.put(sun.radiance);
    outputs.put(sun.l);
    outputs.put(sun.distance);
    outputs.put(sun_light_sample(scene, s, v, energy, scene.sun_l).radiance);
    PathRng drawn_rng = rng;
    outputs.put(drawn_sun_direction(scene, drawn_rng));
    outputs.put(drawn_rng.dimension);
    LightSample punctual = punctual_sample(s, v, energy, scene.light);
    outputs.put(punctual.radiance);
    outputs.put(punctual.l);
    outputs.put(punctual.distance);
    outputs.put(light_left(scene, s, punctual, absorption.rgb));
    outputs.put(light_left(scene, s, sun, absorption.rgb));
    LightSample shared = sun;
    shared.glass = PASSES_CLEAR_PANES;
    outputs.put(light_left(scene, s, shared, absorption.rgb));
    LightSample straight = sun;
    straight.glass = PASSES_ALL_GLASS;
    outputs.put(light_left(scene, s, straight, absorption.rgb));
    TracedSurface pane_above;
    TracedSegment upwards = { float3(0.0), 0.0, scene.sun_l, TRACE_TMAX, camera.cone, camera.blends };
    bool under_glass = scene.pane_hit(upwards, pane_above);
    outputs.put(under_glass ? straight_share(pane_above, scene.sun_l) : float3(0.0));
    uint passes = 0u;
    for (uint i = 0u; i < 3u; i++)
        passes += under_glass && passes_glass(pane_above.layers, i) ? 1u << i : 0u;
    outputs.put(passes);
    outputs.put(shadowed(scene, s, sun, absorption.rgb));
    outputs.put(shadowed(scene, s, punctual, absorption.rgb));
    PathRng picked_rng = rng;
    outputs.put(picked_punctual_sample(scene, s, v, energy, picked_rng).radiance);
    outputs.put(picked_rng.dimension);
    PathFog clear = no_path_fog();
    outputs.put(clear.left);
    outputs.put(clear.sky + clear.point.position + clear.sun.radiance);
    PathRng fog_rng = rng;
    PathFog misty = path_fog(scene, normalize(s.position - camera.origin), true, s.position, fog_rng);
    outputs.put(misty.left);
    outputs.put(misty.sky);
    outputs.put(misty.point.position);
    outputs.put(misty.sun.radiance);
    outputs.put(misty.sun.l);
    outputs.put(fog_rng.dimension);
    PathRng sky_rng = rng;
    PathFog before_sky = path_fog(scene, camera.direction, false, s.position, sky_rng);
    outputs.put(before_sky.left);
    outputs.put(before_sky.sky);
    TracedSegment arrived = camera;
    arrived.direction = -v;
    PathRng event_rng = rng;
    outputs.put(next_event(scene, s, true, max_bounces, arrived, energy, float3(1.0), absorption.rgb, clear, event_rng));
    outputs.put(event_rng.dimension);
    PathRng both_rng = rng;
    outputs.put(next_event(scene, s, true, max_bounces, arrived, energy, float3(0.5, 0.25, 0.125), absorption.rgb, misty, both_rng));
    PathRng fog_only_rng = rng;
    outputs.put(next_event(scene, s, false, max_bounces, arrived, energy, float3(1.0), absorption.rgb, misty, fog_only_rng));
    outputs.put(fog_only_rng.dimension);
    PathRng last_rng = rng;
    outputs.put(next_event(scene, s, true, 0u, arrived, energy, float3(1.0), absorption.rgb, clear, last_rng));
    outputs.put(last_rng.dimension);
    PathRng table_rng = rng;
    LightSample sky = sky_light_sample(scene, s, v, energy, table_rng);
    outputs.put(sky.radiance);
    outputs.put(sky.l);
    outputs.put(sky.distance);
    outputs.put(table_rng.dimension);
    outputs.put(facing_normal(s, v));
    outputs.put(emission_towards(scene.floor, v));
    PathRng lamp_rng = rng;
    LightSample lamp = emitter_light_sample(scene, s, arrived, energy, lamp_rng);
    outputs.put(lamp.radiance);
    outputs.put(lamp.l);
    outputs.put(lamp.distance);
    outputs.put(lamp_rng.dimension);
    TracedSegment up = { s.position, 0.0, float3(0.0, 1.0, 0.0), TRACE_TMAX, camera.cone, camera.blends };
    TracedSurface above;
    bool lit_above = scene.closest(up, above);
    outputs.put(lit_above ? above.emitter_density : 0.0);
    outputs.put(emission_share(above, up.origin, up.direction, 0u, bounce_pdf));
    outputs.put(emission_share(above, up.origin, up.direction, 1u, bounce_pdf));
    TracedSurface white = furnace_surface(scene, s);
    outputs.put(float4(white.albedo.x, white.emissive.x, white.metallic, white.roughness));
    outputs.put(float(white.unlit));
    outputs.put(has_layers(white.layers) ? 1u : 0u);
    outputs.put(path_miss(scene, camera.origin, camera.direction, 0u, bounce_pdf));
    outputs.put(path_miss(scene, camera.origin, camera.direction, 1u, bounce_pdf));
    PathDepth depth = no_depth();
    outputs.put(uint(depth.wanted) + 2u * uint(depth.hit));
    depth.wanted = probe;
    depth.ray = camera;
    PathRng path_rng = rng;
    outputs.put(trace_path(scene, camera, max_bounces, path_rng, depth));
    outputs.put(path_rng.dimension);
    outputs.put(uint(depth.hit));
    outputs.put(depth.position);
    outputs.put(depth.albedo);
}
