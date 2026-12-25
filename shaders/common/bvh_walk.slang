// Both renderers' walk over a two-level BVH: a scene gives its nodes, instances and triangles, walk_bvh a ray's hit.

// kataglyphis_assets::bvh's depth limits: a top-level path (32) and a mesh's path (64) below it.
static const uint TRACE_STACK_SIZE = 96;
static const uint TRACE_NO_HIT = 0xFFFFFFFFu;
static const float TRACE_FAR = 3.0e38;
// PBRT's 1 + 2 gamma(3): rounding must not miss a box a triangle lies flat in.
static const float TRACE_EXIT_SCALE = 1.00000036;

struct TraceRay
{
    float3 origin;
    float tmin;
    float3 direction;
    float tmax;
    uint blends; // which blended surfaces it meets, blend_chance.slang's choice
};

// instance is TRACE_NO_HIT on a miss; barycentrics weigh vertices 1 and 2.
struct TraceHit
{
    float t;
    uint instance;
    uint triangle;
    float2 barycentrics;
};

// kataglyphis_assets::bvh::BvhNode: `count` instances or triangles from `first`; 0 for an inner node's two children.
struct BvhNode
{
    float3 lo;
    uint first;
    float3 hi;
    uint count;
};

// The ray in an instance's own space, not normalized so t stays the world's, and the root of the mesh's tree.
struct BvhEntry
{
    float3 origin;
    float3 direction;
    uint root;
};

struct BvhCorners
{
    float3 p0;
    float3 p1;
    float3 p2;
    // Whether lets_through has a say.
    bool masked;
};

// A triangle of the mesh entered last whose alpha decides whether the ray meets it.
struct BvhCandidate
{
    uint instance;
    uint triangle;
    float2 barycentrics;
    // Whether the ray meets the side that its winding calls the front.
    bool front;
};

// What a renderer gives the walk: OxidANT's over its one node buffer, the C++ engine's over a buffer per mesh.
interface IBvhScene
{
    // The top level's root; TRACE_NO_HIT for a scene without instances.
    uint top_root();
    // A node of the top level, or of the mesh entered last.
    BvhNode node(uint index, bool in_mesh);
    // Turns to an instance's mesh, which node, corners and lets_through then read.
    [mutating] BvhEntry enter(uint instance, TraceRay ray);
    BvhCorners corners(uint triangle);
    // Whether a masked triangle's alpha lets the ray through.
    bool lets_through(BvhCandidate candidate, TraceRay ray);
}

float nudge(float c)
{
    return abs(c) > 1e-30 ? c : (c < 0.0 ? -1e-30 : 1e-30);
}

// A zero component would make the slab test compute 0 * inf.
float3 safe_inverse(float3 d)
{
    return float3(1.0 / nudge(d.x), 1.0 / nudge(d.y), 1.0 / nudge(d.z));
}

// Where the ray enters the node's box, or TRACE_FAR when it misses it within [tmin, tmax].
float box_entry(BvhNode node, float3 origin, float3 inv, float tmin, float tmax)
{
    float3 t0 = (node.lo - origin) * inv;
    float3 t1 = (node.hi - origin) * inv;
    float3 lo = min(t0, t1);
    float3 hi = max(t0, t1);
    float enter = max(max(lo.x, lo.y), max(lo.z, tmin));
    float exit = min(min(hi.x, hi.y), min(hi.z, tmax)) * TRACE_EXIT_SCALE;
    return enter <= exit ? enter : TRACE_FAR;
}

// Möller-Trumbore, two-sided: x the distance (negative on a miss), yz the barycentrics of vertices 1 and 2.
float3 intersect_triangle(float3 o, float3 d, float3 p0, float3 p1, float3 p2)
{
    float3 e1 = p1 - p0;
    float3 e2 = p2 - p0;
    float3 p = cross(d, e2);
    float det = dot(e1, p);
    float3 miss = float3(-1.0, 0.0, 0.0);
    if (det == 0.0)
        return miss;
    float inv = 1.0 / det;
    float3 s = o - p0;
    float u = dot(s, p) * inv;
    if (u < 0.0 || u > 1.0)
        return miss;
    float3 q = cross(s, e1);
    float v = dot(d, q) * inv;
    if (v < 0.0 || u + v > 1.0)
        return miss;
    return float3(dot(e2, q) * inv, u, v);
}

// Ties go to the lower instance, then triangle, so every visiting order commits the same hit.
bool trace_closer(float t, uint instance, uint triangle, TraceHit best)
{
    bool earlier = instance < best.instance || (instance == best.instance && triangle < best.triangle);
    return t < best.t || (t == best.t && earlier);
}

TraceHit trace_miss(float tmax)
{
    TraceHit hit;
    hit.t = tmax;
    hit.instance = TRACE_NO_HIT;
    hit.triangle = 0u;
    hit.barycentrics = float2(0.0, 0.0);
    return hit;
}

// The closest hit in [tmin, tmax], or with `any_hit` the first found; one stack holds both levels.
TraceHit walk_bvh<S : IBvhScene>(inout S scene, TraceRay ray, bool any_hit)
{
    TraceHit best = trace_miss(ray.tmax);
    uint root = scene.top_root();
    if (root == TRACE_NO_HIT)
        return best;
    float3 origin = ray.origin;
    float3 direction = ray.direction;
    float3 inv = safe_inverse(direction);
    uint stack[TRACE_STACK_SIZE];
    uint sp = 0u;
    uint blas_floor = TRACE_NO_HIT;
    uint instance = 0u;
    BvhNode node = scene.node(root, false);
    bool live = box_entry(node, origin, inv, ray.tmin, best.t) < TRACE_FAR;
    while (live)
    {
        if (node.count == 0u)
        {
            BvhNode a = scene.node(node.first, blas_floor != TRACE_NO_HIT);
            BvhNode b = scene.node(node.first + 1u, blas_floor != TRACE_NO_HIT);
            float ta = box_entry(a, origin, inv, ray.tmin, best.t);
            float tb = box_entry(b, origin, inv, ray.tmin, best.t);
            bool flip = tb < ta;
            float t_near = flip ? tb : ta;
            float t_far = flip ? ta : tb;
            if (t_near < TRACE_FAR)
            {
                if (t_far < TRACE_FAR && sp < TRACE_STACK_SIZE)
                {
                    stack[sp] = flip ? node.first : node.first + 1u;
                    sp++;
                }
                node = flip ? b : a;
                continue;
            }
        }
        else if (blas_floor == TRACE_NO_HIT)
        {
            instance = node.first;
            BvhEntry entry = scene.enter(instance, ray);
            origin = entry.origin;
            direction = entry.direction;
            inv = safe_inverse(direction);
            blas_floor = sp;
            node = scene.node(entry.root, true);
            if (box_entry(node, origin, inv, ray.tmin, best.t) < TRACE_FAR)
                continue;
        }
        else
        {
            for (uint i = 0u; i < node.count; i++)
            {
                uint triangle = node.first + i;
                BvhCorners c = scene.corners(triangle);
                float3 hit = intersect_triangle(origin, direction, c.p0, c.p1, c.p2);
                if (hit.x < ray.tmin || !trace_closer(hit.x, instance, triangle, best))
                    continue;
                if (c.masked)
                {
                    BvhCandidate candidate = { instance, triangle, hit.yz, dot(cross(c.p1 - c.p0, c.p2 - c.p0), direction) < 0.0 };
                    if (scene.lets_through(candidate, ray))
                        continue;
                }
                best.t = hit.x;
                best.instance = instance;
                best.triangle = triangle;
                best.barycentrics = hit.yz;
                if (any_hit)
                    return best;
            }
        }
        live = false;
        while (true)
        {
            if (sp == blas_floor)
            {
                blas_floor = TRACE_NO_HIT;
                origin = ray.origin;
                direction = ray.direction;
                inv = safe_inverse(direction);
            }
            if (sp == 0u)
                break;
            sp--;
            node = scene.node(stack[sp], blas_floor != TRACE_NO_HIT);
            if (box_entry(node, origin, inv, ray.tmin, best.t) < TRACE_FAR)
            {
                live = true;
                break;
            }
        }
    }
    return best;
}
