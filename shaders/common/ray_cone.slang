import camera_ray;
import constants;

// A traced ray as wide as what it stands for, so a hit reads its textures at the level that raster's derivatives give.

// The share of its pixel a path's camera ray stands for: the paths that share the pixel average the rest themselves.
static const float PATH_PIXEL_SHARE = 0.25;
// The same of its lobe for a bounce, PBRT's floor for camera rays: wider ones blur what a surface sees close by.
static const float PATH_LOBE_SHARE = 0.125;
// Closer to edge-on than this a cone's ellipse grows no longer; a sampler's 16 taps end sooner.
static const float CONE_MIN_COSINE = 0.01;

struct RayCone
{
    float width;  // where the ray starts, in world units
    float spread; // what each unit along the ray adds
};

// How far both of a hit's UV sets move along the two axes of the cone's ellipse: xy the first set, zw the second.
struct UvFootprint
{
    float4 across;
    float4 along;
};

// The cone of a camera ray over `share` of the way to `beside`, the ray through the next pixel.
RayCone camera_cone(CameraRay ray, CameraRay beside, float share)
{
    float near = distance(ray.origin, beside.origin);
    float far = distance(ray.origin + ray.direction * ray.length, beside.origin + beside.direction * beside.length);
    RayCone cone;
    cone.width = near * share;
    cone.spread = (far - near) / max(ray.length, 1e-6) * share;
    return cone;
}

// The cone past a surface `t` along the last one, in a direction drawn with `pdf` per steradian.
RayCone bounced_cone(RayCone cone, float t, float pdf)
{
    RayCone next;
    next.width = cone.width + cone.spread * t;
    // One draw stands for 1 / pdf steradians: a disk 2 / sqrt(pi pdf) wide, a unit away.
    next.spread = cone.spread + PATH_LOBE_SHARE * 2.0 / sqrt(PI * max(pdf, 1e-4));
    return next;
}

// How far both UV sets move along `step` on a triangle, from its two edges in the world and in UV.
float4 uv_step(float3 step, float3 edge1, float3 edge2, float4 uv_edge1, float4 uv_edge2)
{
    float3 normal = cross(edge1, edge2);
    float area = dot(normal, normal);
    if (area < 1e-30)
        return float4(0.0);
    return uv_edge1 * (dot(normal, cross(step, edge2)) / area) + uv_edge2 * (dot(normal, cross(edge1, step)) / area);
}

// The ellipse the cone cuts from a triangle `t` along `direction`, in UV: what a sampler takes as its derivatives.
UvFootprint cone_footprint(RayCone cone, float t, float3 direction, float3 edge1, float3 edge2, float4 uv_edge1, float4 uv_edge2)
{
    float width = cone.width + cone.spread * t;
    float3 normal = cross(edge1, edge2);
    normal *= 1.0 / max(length(normal), 1e-20);
    float3 across = cross(normal, direction);
    // Seen straight on the ellipse is a circle, whose axes may lie anywhere: the first edge has one.
    if (dot(across, across) < 1e-8)
        across = edge1;
    across *= width / max(length(across), 1e-20);
    float3 along = cross(across, normal) / max(abs(dot(normal, direction)), CONE_MIN_COSINE);
    UvFootprint o;
    o.across = uv_step(across, edge1, edge2, uv_edge1, uv_edge2);
    o.along = uv_step(along, edge1, edge2, uv_edge1, uv_edge2);
    return o;
}
