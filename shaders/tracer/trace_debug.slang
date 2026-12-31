import blend_chance;
import bvh_traverse;
import ray_cone;

// Traces a buffer of rays against the tracer's scene, for the tests that hold the GPU traversal to the CPU one.

struct TraceDebugParams
{
    uint ray_count;
    uint pad0;
    uint pad1;
    uint pad2;
};

[vk::binding(0, 0)] ConstantBuffer<TraceDebugParams> debugParams;
// Two float4 per ray: (origin, tmin), (direction, tmax).
[vk::binding(1, 0)] StructuredBuffer<float4> debugRays;
// Four float4 per ray, see render::tracer::debug::DebugHit.
[vk::binding(2, 0)] RWStructuredBuffer<float4> debugHits;

static const uint DEBUG_HIT_STRIDE = 4;

TraceRay debug_ray(uint index)
{
    float4 a = debugRays[index * 2u];
    float4 b = debugRays[index * 2u + 1u];
    TraceRay ray;
    ray.origin = a.xyz;
    ray.tmin = a.w;
    ray.direction = b.xyz;
    ray.tmax = b.w;
    ray.blends = MEETS_EVERY_BLEND;
    return ray;
}

// The tracer's scene with every triangle let through, so a walk meets all that the ray does.
static uint surfacesMet = 0u;

struct CountingBvh : IBvhScene
{
    TracerBvh scene;
    uint top_root()
    {
        return scene.top_root();
    }
    BvhNode node(uint index, bool in_mesh)
    {
        return scene.node(index, in_mesh);
    }
    [mutating] BvhEntry enter(uint instance, TraceRay ray)
    {
        return scene.enter(instance, ray);
    }
    BvhCorners corners(uint triangle)
    {
        BvhCorners c = scene.corners(triangle);
        c.masked = true;
        return c;
    }
    bool lets_through(BvhCandidate candidate, TraceRay ray)
    {
        surfacesMet++;
        return true;
    }
};

[shader("compute")]
[numthreads(64, 1, 1)]
void cs_trace_closest(uint3 id : SV_DispatchThreadID)
{
    if (id.x >= debugParams.ray_count)
        return;
    TraceRay ray = debug_ray(id.x);
    TraceHit hit = trace_closest(ray);
    uint out_index = id.x * DEBUG_HIT_STRIDE;
    debugHits[out_index] = float4(hit.t, asfloat(hit.instance), asfloat(hit.triangle), hit.barycentrics.x);
    if (hit.instance == TRACE_NO_HIT)
    {
        debugHits[out_index + 1u] = float4(0.0, 0.0, 0.0, 0.0);
        debugHits[out_index + 2u] = float4(0.0, 0.0, 0.0, 0.0);
        debugHits[out_index + 3u] = float4(0.0, 0.0, 0.0, 0.0);
        return;
    }
    RayCone thin = { 0.0, 0.0 };
    TraceSurface s = trace_surface(ray, hit, thin);
    TraceMaterial m = load_material(s.material);
    float4 base = sample_material_finest(s.material, m, SLOT_BASE_COLOR, s.uvs);
    debugHits[out_index + 1u] = float4(hit.barycentrics.y, asfloat(s.material), s.front_face ? 1.0 : 0.0, s.tangent.w);
    debugHits[out_index + 2u] = float4(s.normal, s.color.a);
    debugHits[out_index + 3u] = float4(s.uvs.xy, base.r, base.a);
}

[shader("compute")]
[numthreads(64, 1, 1)]
void cs_trace_any(uint3 id : SV_DispatchThreadID)
{
    if (id.x >= debugParams.ray_count)
        return;
    bool blocked = trace_any(debug_ray(id.x));
    uint out_index = id.x * DEBUG_HIT_STRIDE;
    debugHits[out_index] = float4(blocked ? 1.0 : 0.0, 0.0, 0.0, 0.0);
}

[shader("compute")]
[numthreads(64, 1, 1)]
void cs_count_surfaces(uint3 id : SV_DispatchThreadID)
{
    if (id.x >= debugParams.ray_count)
        return;
    CountingBvh scene;
    walk_bvh(scene, debug_ray(id.x), false);
    debugHits[id.x * DEBUG_HIT_STRIDE] = float4(float(surfacesMet), 0.0, 0.0, 0.0);
}
