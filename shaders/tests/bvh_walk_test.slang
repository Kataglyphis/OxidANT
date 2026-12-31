import bvh_walk;
import kernel_vectors;

// Every public bvh_walk.slang function, one thread per case of vectors/bvh_walk.json; both renderers' runners check it.

// Two instances of one mesh: a card at z = 0 with a twin, behind a card at z = 1 whose far half is cut out; a ray with a choice passes that one's back too.
struct TwoStands : IBvhScene
{
    bool empty;

    uint top_root()
    {
        return empty ? TRACE_NO_HIT : 0u;
    }

    // Both levels are a root over two leaves. The mesh's hold triangle 0, and triangles 1 and 2.
    BvhNode node(uint index, bool in_mesh)
    {
        BvhNode found;
        found.lo = float3(-1.0, -1.0, 0.0);
        found.hi = float3(1.0, 1.0, 1.0);
        found.first = index == 0u ? 1u : index - 1u;
        found.count = index == 0u ? 0u : (in_mesh ? index : 1u);
        if (in_mesh && index == 1u)
            found.hi.z = 0.0;
        if (!in_mesh && index != 1u)
        {
            found.lo = float3(index == 0u ? -1.0 : 1.0, -2.0, -2.0);
            found.hi = float3(5.0, 2.0, index == 0u ? 1.0 : 0.0);
        }
        return found;
    }

    // The second instance is twice as large and stands at (3, 0, -2).
    [mutating] BvhEntry enter(uint instance, TraceRay ray)
    {
        BvhEntry entry;
        entry.origin = instance == 0u ? ray.origin : (ray.origin - float3(3.0, 0.0, -2.0)) * 0.5;
        entry.direction = instance == 0u ? ray.direction : ray.direction * 0.5;
        entry.root = 0u;
        return entry;
    }

    BvhCorners corners(uint triangle)
    {
        float z = triangle == 1u ? 1.0 : 0.0;
        BvhCorners c;
        c.p0 = float3(-1.0, -1.0, z);
        c.p1 = float3(1.0, -1.0, z);
        c.p2 = float3(-1.0, 1.0, z);
        c.masked = triangle == 1u;
        return c;
    }

    bool lets_through(BvhCandidate candidate, TraceRay ray)
    {
        return candidate.barycentrics.x > 0.5 || (ray.blends != 0u && !candidate.front);
    }
};

[shader("compute")]
[numthreads(1, 1, 1)]
void bvh_walk_test_main(uint3 tid : SV_DispatchThreadID)
{
    VectorInputs inputs = vector_inputs(tid.x);
    TraceRay ray;
    ray.origin = inputs.f32x3();
    ray.direction = inputs.f32x3();
    ray.tmin = inputs.f32();
    ray.tmax = inputs.f32();
    TwoStands scene;
    scene.empty = inputs.u32() != 0u;
    ray.blends = inputs.u32();
    BvhNode box;
    box.lo = inputs.f32x3();
    box.hi = inputs.f32x3();
    box.first = 0u;
    box.count = 1u;
    float3 p0 = inputs.f32x3();
    float3 p1 = inputs.f32x3();
    float3 p2 = inputs.f32x3();
    float t = inputs.f32();
    uint instance = inputs.u32();
    uint triangle = inputs.u32();
    TraceHit best = trace_miss(inputs.f32());
    best.instance = inputs.u32();
    best.triangle = inputs.u32();

    VectorOutputs outputs = vector_outputs(tid.x);
    float3 inv = safe_inverse(ray.direction);
    outputs.put(nudge(ray.direction.x));
    outputs.put(inv);
    outputs.put(box_entry(box, ray.origin, inv, ray.tmin, ray.tmax));
    LevelRay level = level_ray(ray.origin, ray.direction);
    outputs.put(longest_axis(ray.direction));
    outputs.put(axis_last(ray.direction, level.axis));
    outputs.put(level.slant);
    outputs.put(seen_corner(level, p0));
    outputs.put(edge_side(p1.xy, p2.xy));
    outputs.put(intersect_triangle(level, p0, p1, p2));
    outputs.put(trace_closer(t, instance, triangle, best) ? 1u : 0u);
    TraceHit miss = trace_miss(ray.tmax);
    outputs.put(miss.t);
    outputs.put(miss.instance);
    TraceHit hit = walk_bvh(scene, ray, false);
    outputs.put(hit.t);
    outputs.put(hit.instance);
    outputs.put(hit.triangle);
    outputs.put(hit.barycentrics);
    outputs.put(walk_bvh(scene, ray, true).instance != TRACE_NO_HIT ? 1u : 0u);
}
