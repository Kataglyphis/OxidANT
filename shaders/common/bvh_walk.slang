// Both renderers' walk over a two-level BVH: a scene gives its nodes, instances and triangles, walk_bvh a ray's hit.

// kataglyphis_assets::bvh's depth limits: a top-level path (32) and a mesh's path (64) below it.
static const uint TRACE_STACK_SIZE = 96;
static const uint TRACE_NO_HIT = 0xFFFFFFFFu;
static const float TRACE_FAR = 3.0e38;
// 1 + 16 half ulps: a triangle can catch a ray that two of its box's slabs put 9 outside, so 6 were too few.
static const float TRACE_EXIT_SCALE = 1.000001;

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

// The axis a ray runs furthest along.
uint longest_axis(float3 d)
{
    float3 a = abs(d);
    return a.z >= a.x && a.z >= a.y ? 2u : (a.x >= a.y ? 0u : 1u);
}

// The axes turned in a ring until `axis` is z; picked by value, as FXC cannot write a component picked at run time.
float3 axis_last(float3 v, uint axis)
{
    return axis == 2u ? v : (axis == 0u ? v.yzx : v.zxy);
}

// The ray as one level of the hierarchy sees it, with what every box and triangle there needs of its direction.
struct LevelRay
{
    float3 origin;
    float3 direction;
    float3 inv;
    // How far a step along the longest axis moves the ray along the other two, and how much of its length that is.
    float3 slant;
    uint axis;
};

LevelRay level_ray(float3 origin, float3 direction)
{
    LevelRay ray;
    ray.origin = origin;
    ray.direction = direction;
    ray.inv = safe_inverse(direction);
    ray.axis = longest_axis(direction);
    float steep = axis_last(ray.inv, ray.axis).z;
    ray.slant = float3(axis_last(direction, ray.axis).xy * steep, steep);
    return ray;
}

// A corner as the ray sees it, which stands at xy = 0; z is the distance. Every triangle that has it gets the same bits.
float3 seen_corner(LevelRay ray, float3 p)
{
    float3 c = axis_last(p - ray.origin, ray.axis);
    return float3(c.xy - ray.slant.xy * c.z, c.z * ray.slant.z);
}

// The edge's weight, signed by the ray's side: never 0, and both neighbours start at one end, so their signs differ.
float edge_side(float2 a, float2 b)
{
    bool turned = b.x < a.x || (b.x == a.x && b.y < a.y);
    float2 first = turned ? b : a;
    float2 last = turned ? a : b;
    float area = first.x * last.y - first.y * last.x;
    area = area == 0.0 ? 1e-30 : area;
    return turned ? -area : area;
}

// Woop, Benthin and Wald's watertight test, two-sided: x the distance, negative on a miss; yz weigh vertices 1 and 2.
float3 intersect_triangle(LevelRay ray, float3 p0, float3 p1, float3 p2)
{
    float3 a = seen_corner(ray, p0);
    float3 b = seen_corner(ray, p1);
    float3 c = seen_corner(ray, p2);
    float3 w = float3(edge_side(b.xy, c.xy), edge_side(c.xy, a.xy), edge_side(a.xy, b.xy));
    bool inside = min(w.x, min(w.y, w.z)) > 0.0 || max(w.x, max(w.y, w.z)) < 0.0;
    if (!inside)
        return float3(-1.0, 0.0, 0.0);
    float inv = 1.0 / (w.x + w.y + w.z);
    return float3(dot(w, float3(a.z, b.z, c.z)) * inv, w.yz * inv);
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
    LevelRay world = level_ray(ray.origin, ray.direction);
    LevelRay level = world;
    uint stack[TRACE_STACK_SIZE];
    uint sp = 0u;
    uint blas_floor = TRACE_NO_HIT;
    uint instance = 0u;
    BvhNode node = scene.node(root, false);
    bool live = box_entry(node, level.origin, level.inv, ray.tmin, best.t) < TRACE_FAR;
    while (live)
    {
        if (node.count == 0u)
        {
            BvhNode a = scene.node(node.first, blas_floor != TRACE_NO_HIT);
            BvhNode b = scene.node(node.first + 1u, blas_floor != TRACE_NO_HIT);
            float ta = box_entry(a, level.origin, level.inv, ray.tmin, best.t);
            float tb = box_entry(b, level.origin, level.inv, ray.tmin, best.t);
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
            level = level_ray(entry.origin, entry.direction);
            blas_floor = sp;
            node = scene.node(entry.root, true);
            if (box_entry(node, level.origin, level.inv, ray.tmin, best.t) < TRACE_FAR)
                continue;
        }
        else
        {
            for (uint i = 0u; i < node.count; i++)
            {
                uint triangle = node.first + i;
                BvhCorners c = scene.corners(triangle);
                float3 hit = intersect_triangle(level, c.p0, c.p1, c.p2);
                if (hit.x < ray.tmin || !trace_closer(hit.x, instance, triangle, best))
                    continue;
                if (c.masked)
                {
                    bool front = dot(cross(c.p1 - c.p0, c.p2 - c.p0), level.direction) < 0.0;
                    BvhCandidate candidate = { instance, triangle, hit.yz, front };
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
                level = world;
            }
            if (sp == 0u)
                break;
            sp--;
            node = scene.node(stack[sp], blas_floor != TRACE_NO_HIT);
            if (box_entry(node, level.origin, level.inv, ray.tmin, best.t) < TRACE_FAR)
            {
                live = true;
                break;
            }
        }
    }
    return best;
}
