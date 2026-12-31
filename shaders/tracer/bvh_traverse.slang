__exported import bvh_walk;
import blend_chance;
import emitters;
import gltf_material;
import ray_cone;
import vertex_pose;

// The tracer's scene and bvh_walk's traversal over it for compute kernels; render::tracer documents the layout.

static const uint INSTANCE_STRIDE = 8;
static const uint MATERIAL_STRIDE = 20;
static const uint TRACE_NO_LAYER = 0xFFFFu;
static const uint TRIANGLE_MASKED = 0x80000000u;
static const uint TRIANGLE_MATERIAL = 0x00FFFFFFu;
static const uint INSTANCE_MIRRORED = 1u;
static const uint INSTANCE_WINDING_UNSURE = 2u;

static const uint SLOT_BASE_COLOR = 0u;
static const uint SLOT_METALLIC_ROUGHNESS = 1u;
static const uint SLOT_NORMAL = 2u;
static const uint SLOT_EMISSIVE = 3u;
static const uint SLOT_OCCLUSION = 4u;
// GpuMaterial::flags' bits holding alpha_mode.slang's mode.
static const uint ALPHA_MODE_MASK = 3u;
static const uint MATERIAL_DOUBLE_SIDED = 4u;
static const uint MATERIAL_UNLIT = 8u;
static const uint MATERIAL_UV1_SHIFT = 4u;
static const uint MATERIAL_WRAP_SHIFT = 9u;
static const uint WRAP_MIRROR = 1u;
static const uint WRAP_CLAMP = 2u;

struct TraceSceneInfo
{
    uint tlas_root;
    uint instance_base;
    uint material_base;
    uint instance_count;
    uint material_count;
    uint srgb_layer_size;
    uint linear_layer_size;
    uint emitter_base;
};

// A node's max half and a vertex's UV1 and colour bind apart, so no binding passes WebGPU's 128 MiB on a large scene.
[vk::binding(0, 1)] StructuredBuffer<float4> tracerRecords;
[vk::binding(1, 1)] StructuredBuffer<uint4> tracerTriangles;
[vk::binding(2, 1)] StructuredBuffer<float4> tracerPositions;
[vk::binding(3, 1)] StructuredBuffer<uint4> tracerVertices;
[vk::binding(4, 1)] ConstantBuffer<TraceSceneInfo> tracerInfo;
[vk::binding(5, 1)] Texture2DArray<float4> tracerSrgbLayers;
[vk::binding(6, 1)] Texture2DArray<float4> tracerLinearLayers;
[vk::binding(7, 1)] SamplerState tracerLinearSampler;
[vk::binding(8, 1)] SamplerState tracerNearestSampler;
[vk::binding(9, 1)] StructuredBuffer<float4> tracerNodeMax;
[vk::binding(10, 1)] StructuredBuffer<uint4> tracerVertexExtras;

struct TraceInstance
{
    float4 world_to_object[3];
    float4 object_to_world[3];
    uint blas_root;
    uint flags;
    uint primitive;
    uint mesh;
};

struct TraceMaterial
{
    float4 base_color;
    float3 emissive;
    float alpha_cutoff;
    float metallic;
    float roughness;
    float occlusion_strength;
    float normal_scale;
    uint flags;
    uint3 layers;
    float4 dielectric; // surface_reflectance's third input
    float4 lobes; // material_layers' first row, and its second
    float4 sheen;
    float4 glass; // transmission.slang's lay_glass's first row, and its second
    float4 absorption;
    float4 film; // thin_film.slang's lay_film's row
};

struct TraceVertex
{
    float3 normal;
    float4 tangent;
    float2 uv0;
    float2 uv1;
    float4 color;
};

struct TraceSurface
{
    float3 position;
    // World space, unit length, out of the front; front_face says which side the ray came from.
    float3 geometric_normal;
    float3 normal;
    float4 tangent;
    float4 uvs; // both sets, as the footprint has them
    UvFootprint footprint;
    float4 color;
    uint material;
    bool front_face;
};

BvhNode load_node(uint index)
{
    float4 a = tracerRecords[index];
    float4 b = tracerNodeMax[index];
    BvhNode node;
    node.lo = a.xyz;
    node.first = asuint(a.w);
    node.hi = b.xyz;
    node.count = asuint(b.w);
    return node;
}

TraceInstance load_instance(uint index)
{
    uint base = tracerInfo.instance_base + index * INSTANCE_STRIDE;
    TraceInstance inst;
    // Constant indices: FXC cannot address a struct's array by a loop counter and then fails to unroll naga's bounded loop.
    inst.world_to_object[0] = tracerRecords[base];
    inst.world_to_object[1] = tracerRecords[base + 1u];
    inst.world_to_object[2] = tracerRecords[base + 2u];
    inst.object_to_world[0] = tracerRecords[base + 3u];
    inst.object_to_world[1] = tracerRecords[base + 4u];
    inst.object_to_world[2] = tracerRecords[base + 5u];
    uint4 tail = asuint(tracerRecords[base + 6u]);
    inst.blas_root = tail.x;
    inst.flags = tail.y;
    inst.primitive = tail.z;
    inst.mesh = tail.w;
    return inst;
}

// emitters.slang's cells: an instance's lies behind its other records, the triangles' behind the materials.
EmitterCell load_emitter(uint record)
{
    float4 cell = tracerRecords[record];
    EmitterCell o = { cell.x, asuint(cell.y), cell.z, asuint(cell.w) };
    return o;
}

EmitterCell load_instance_emitter(uint index)
{
    return load_emitter(tracerInfo.instance_base + index * INSTANCE_STRIDE + INSTANCE_STRIDE - 1u);
}

EmitterCell load_triangle_emitter(uint index)
{
    return load_emitter(tracerInfo.emitter_base + index);
}

TraceMaterial load_material(uint index)
{
    uint base = tracerInfo.material_base + index * MATERIAL_STRIDE;
    float4 emissive = tracerRecords[base + 1u];
    float4 factors = tracerRecords[base + 2u];
    uint4 words = asuint(tracerRecords[base + 3u]);
    TraceMaterial m;
    m.base_color = tracerRecords[base];
    m.emissive = emissive.xyz;
    m.alpha_cutoff = emissive.w;
    m.metallic = factors.x;
    m.roughness = factors.y;
    m.occlusion_strength = factors.z;
    m.normal_scale = factors.w;
    m.flags = words.x;
    m.layers = words.yzw;
    m.dielectric = tracerRecords[base + MATERIAL_STRIDE - 6u];
    m.lobes = tracerRecords[base + MATERIAL_STRIDE - 5u];
    m.sheen = tracerRecords[base + MATERIAL_STRIDE - 4u];
    m.glass = tracerRecords[base + MATERIAL_STRIDE - 3u];
    m.absorption = tracerRecords[base + MATERIAL_STRIDE - 2u];
    m.film = tracerRecords[base + MATERIAL_STRIDE - 1u];
    return m;
}

float2 unpack_snorm2(uint bits)
{
    return max(float2(float(int(bits << 16u) >> 16u), float(int(bits) >> 16u)) / 32767.0, float2(-1.0, -1.0));
}

float2 unpack_unorm2(uint bits)
{
    return float2(float(bits & 0xFFFFu), float(bits >> 16u)) / 65535.0;
}

float3 oct_decode(float2 e)
{
    float3 v = float3(e.x, e.y, 1.0 - abs(e.x) - abs(e.y));
    float t = max(-v.z, 0.0);
    v.x += v.x >= 0.0 ? -t : t;
    v.y += v.y >= 0.0 ? -t : t;
    return normalize(v);
}

// geometry::pack_vertex: the bitangent sign rides in bit 16 of the tangent word.
TraceVertex load_vertex(uint index)
{
    uint4 a = tracerVertices[index];
    uint4 b = tracerVertexExtras[index];
    TraceVertex v;
    v.normal = oct_decode(unpack_snorm2(a.x));
    float handedness = (a.y & 0x10000u) != 0u ? -1.0 : 1.0;
    v.tangent = float4(oct_decode(unpack_snorm2(a.y & ~0x10000u)), handedness);
    v.uv0 = asfloat(a.zw);
    v.uv1 = asfloat(b.xy);
    v.color = float4(unpack_unorm2(b.z), unpack_unorm2(b.w));
    return v;
}

float3 trace_position(uint vertex)
{
    return tracerPositions[vertex].xyz;
}

float3 transform_point(float4 rows[3], float3 p)
{
    float4 h = float4(p, 1.0);
    return float3(dot(rows[0], h), dot(rows[1], h), dot(rows[2], h));
}

float3 transform_vector(float4 rows[3], float3 v)
{
    return float3(dot(rows[0].xyz, v), dot(rows[1].xyz, v), dot(rows[2].xyz, v));
}

// The inverse transpose as the transpose of the world-to-object rows: normals stay perpendicular under any scale.
float3 transform_normal(float4 world_to_object[3], float3 n)
{
    return world_to_object[0].xyz * n.x + world_to_object[1].xyz * n.y + world_to_object[2].xyz * n.z;
}

uint material_layer(TraceMaterial m, uint slot)
{
    uint word = slot < 2u ? m.layers.x : (slot < 4u ? m.layers.y : m.layers.z);
    return (slot & 1u) == 0u ? (word & 0xFFFFu) : (word >> 16u);
}

// The slot's UV set through its KHR_texture_transform rows; `uvs` holds both sets.
float2 material_slot_uv(uint material, TraceMaterial m, uint slot, float4 uvs)
{
    float2 uv = ((m.flags >> (MATERIAL_UV1_SHIFT + slot)) & 1u) != 0u ? uvs.zw : uvs.xy;
    uint base = tracerInfo.material_base + material * MATERIAL_STRIDE + 4u + 2u * slot;
    return transform_uv(uv, tracerRecords[base].xyz, tracerRecords[base + 1u].xyz);
}

// The sampler repeats; clamp and mirror are folded into the coordinate, half a texel of the level from the edge.
float wrap_coordinate(float c, uint mode, float half_texel)
{
    if (mode == WRAP_MIRROR)
        c = 1.0 - abs(frac(c * 0.5) * 2.0 - 1.0);
    if (mode == WRAP_MIRROR || mode == WRAP_CLAMP)
        c = clamp(c, half_texel, 1.0 - half_texel);
    return c;
}

// The forward pass's fallback for a slot without a texture: white, or the flat normal.
float4 slot_fallback(uint slot)
{
    return slot == SLOT_NORMAL ? float4(0.5, 0.5, 1.0, 1.0) : float4(1.0, 1.0, 1.0, 1.0);
}

bool slot_is_srgb(uint slot)
{
    return slot == SLOT_BASE_COLOR || slot == SLOT_EMISSIVE;
}

float slot_layer_size(uint slot)
{
    return float(slot_is_srgb(slot) ? tracerInfo.srgb_layer_size : tracerInfo.linear_layer_size);
}

// A slot's layer at `uv`, wrapped as its texture asks for. The slot must have one.
float4 read_slot_layer(TraceMaterial m, uint slot, float2 uv, float level)
{
    // Between two levels the sampler reads the coarser one too, whose texels are the wider ones.
    float half_texel = 0.5 * min(exp2(ceil(level)) / slot_layer_size(slot), 1.0);
    uint wrap = m.flags >> (MATERIAL_WRAP_SHIFT + 4u * slot);
    float3 at = float3(wrap_coordinate(uv.x, wrap & 3u, half_texel), wrap_coordinate(uv.y, (wrap >> 2u) & 3u, half_texel), float(material_layer(m, slot)));
    bool nearest = ((m.layers.z >> (16u + slot)) & 1u) != 0u;
    if (slot_is_srgb(slot))
        return nearest ? tracerSrgbLayers.SampleLevel(tracerNearestSampler, at, level) : tracerSrgbLayers.SampleLevel(tracerLinearSampler, at, level);
    return nearest ? tracerLinearLayers.SampleLevel(tracerNearestSampler, at, level) : tracerLinearLayers.SampleLevel(tracerLinearSampler, at, level);
}

// A material slot's texture at its finest level.
float4 sample_material_finest(uint material, TraceMaterial m, uint slot, float4 uvs)
{
    if (material_layer(m, slot) == TRACE_NO_LAYER)
        return slot_fallback(slot);
    return read_slot_layer(m, slot, material_slot_uv(material, m, slot, uvs), 0.0);
}

// A material slot's texture over the footprint of the ray that hit it, as raster reads it over a pixel's.
float4 sample_material_slot(uint material, TraceMaterial m, uint slot, float4 uvs, UvFootprint footprint)
{
    if (material_layer(m, slot) == TRACE_NO_LAYER)
        return slot_fallback(slot);
    // The transform is affine: without its offset it moves a step as it moves the coordinate.
    float2 offset = material_slot_uv(material, m, slot, float4(0.0));
    ConeTaps taps = cone_taps(material_slot_uv(material, m, slot, footprint.across) - offset,
        material_slot_uv(material, m, slot, footprint.along) - offset, float2(slot_layer_size(slot)));
    float2 uv = material_slot_uv(material, m, slot, uvs) + taps.first;
    float4 sum = float4(0.0);
    for (uint i = 0u; i < taps.count; i++)
        sum += read_slot_layer(m, slot, uv + taps.step * float(i), taps.level);
    return sum / float(taps.count);
}

// Whether raster culls the blended triangle, which shows the ray a back that its material does not have.
bool blend_faces_away(BvhCandidate at, uint material_flags)
{
    return (material_flags & MATERIAL_DOUBLE_SIDED) == 0u && !at.front && (load_instance(at.instance).flags & INSTANCE_WINDING_UNSURE) == 0u;
}

// The forward pass's MASK test at level 0, base colour alpha, texture alpha and vertex alpha against the cutoff, and BLEND by chance.
bool alpha_lets_through(BvhCandidate at, uint blends)
{
    uint4 tri = tracerTriangles[at.triangle];
    float2 barycentrics = at.barycentrics;
    uint material = tri.w & TRIANGLE_MATERIAL;
    TraceMaterial m = load_material(material);
    int mode = int(m.flags & ALPHA_MODE_MASK);
    // Only a triangle whose alpha has a say pays for the texel.
    bool blended = mode == ALPHA_BLEND && blends != MEETS_EVERY_BLEND;
    if (mode != ALPHA_MASK && !blended)
        return false;
    // Raster culls the back of glass that has one side, and a closed one would cover twice.
    if (blended && blend_faces_away(at, m.flags))
        return true;
    float3 w = float3(1.0 - barycentrics.x - barycentrics.y, barycentrics.x, barycentrics.y);
    TraceVertex a = load_vertex(tri.x);
    TraceVertex b = load_vertex(tri.y);
    TraceVertex c = load_vertex(tri.z);
    float4 uvs = float4(a.uv0, a.uv1) * w.x + float4(b.uv0, b.uv1) * w.y + float4(c.uv0, c.uv1) * w.z;
    float alpha = m.base_color.a * (a.color.a * w.x + b.color.a * w.y + c.color.a * w.z);
    alpha *= sample_material_finest(material, m, SLOT_BASE_COLOR, uvs).a;
    return blended ? passes_blend(blends, at.instance, at.triangle, alpha) : alpha_masked_out(mode, alpha, m.alpha_cutoff);
}

// The one node buffer holds every mesh's tree and the top level behind them.
struct TracerBvh : IBvhScene
{
    uint top_root()
    {
        return tracerInfo.instance_count == 0u ? TRACE_NO_HIT : tracerInfo.tlas_root;
    }
    BvhNode node(uint index, bool in_mesh)
    {
        return load_node(index);
    }
    [mutating] BvhEntry enter(uint instance, TraceRay ray)
    {
        TraceInstance inst = load_instance(instance);
        BvhEntry entry;
        entry.origin = transform_point(inst.world_to_object, ray.origin);
        entry.direction = transform_vector(inst.world_to_object, ray.direction);
        entry.root = inst.blas_root;
        return entry;
    }
    BvhCorners corners(uint triangle)
    {
        uint4 tri = tracerTriangles[triangle];
        BvhCorners c;
        c.p0 = trace_position(tri.x);
        c.p1 = trace_position(tri.y);
        c.p2 = trace_position(tri.z);
        c.masked = (tri.w & TRIANGLE_MASKED) != 0u;
        return c;
    }
    bool lets_through(BvhCandidate candidate, TraceRay ray)
    {
        return alpha_lets_through(candidate, ray.blends);
    }
};

EmitterCorners world_corners(uint instance, uint triangle)
{
    TraceInstance inst = load_instance(instance);
    uint4 tri = tracerTriangles[triangle];
    EmitterCorners o;
    o.a = transform_point(inst.object_to_world, trace_position(tri.x));
    o.b = transform_point(inst.object_to_world, trace_position(tri.y));
    o.c = transform_point(inst.object_to_world, trace_position(tri.z));
    return o;
}

// The closest hit in [tmin, tmax], MASK materials alpha-tested, of the blended ones those that `ray.blends` meets.
TraceHit trace_closest(TraceRay ray)
{
    TracerBvh scene;
    return walk_bvh(scene, ray, false);
}

// What a shadow ray meets in [tmin, tmax]: with `any_hit` whatever comes first to hand, else the closest.
TraceHit trace_shadow(TraceRay ray, bool any_hit)
{
    TracerBvh scene;
    return walk_bvh(scene, ray, any_hit);
}

// Whether anything blocks [tmin, tmax]: the first accepted hit ends the search.
bool trace_any(TraceRay ray)
{
    TracerBvh scene;
    return walk_bvh(scene, ray, true).instance != TRACE_NO_HIT;
}

// The hit's position, normals, tangent frame, UVs with `cone`'s footprint, colour and material; `hit` must not be a miss.
TraceSurface trace_surface(TraceRay ray, TraceHit hit, RayCone cone)
{
    uint4 tri = tracerTriangles[hit.triangle];
    TraceInstance inst = load_instance(hit.instance);
    float3 w = float3(1.0 - hit.barycentrics.x - hit.barycentrics.y, hit.barycentrics.x, hit.barycentrics.y);
    float3 p0 = trace_position(tri.x);
    float3 p1 = trace_position(tri.y);
    float3 p2 = trace_position(tri.z);
    TraceVertex a = load_vertex(tri.x);
    TraceVertex b = load_vertex(tri.y);
    TraceVertex c = load_vertex(tri.z);
    TraceSurface s;
    s.position = ray.origin + ray.direction * hit.t;
    s.geometric_normal = normalize(transform_normal(inst.world_to_object, cross(p1 - p0, p2 - p0)));
    float3 n = transform_normal(inst.world_to_object, a.normal * w.x + b.normal * w.y + c.normal * w.z);
    s.normal = dot(n, n) > 1e-30 ? normalize(n) : s.geometric_normal;
    float4 t = a.tangent * w.x + b.tangent * w.y + c.tangent * w.z;
    float3 tw = transform_vector(inst.object_to_world, t.xyz);
    float mirror = (inst.flags & INSTANCE_MIRRORED) != 0u ? -1.0 : 1.0;
    s.tangent = float4(dot(tw, tw) > 1e-30 ? normalize(tw) : float3(0.0, 0.0, 0.0), (t.w < 0.0 ? -1.0 : 1.0) * mirror);
    float4 uvs = float4(a.uv0, a.uv1);
    float4 uv_edge1 = float4(b.uv0, b.uv1) - uvs;
    float4 uv_edge2 = float4(c.uv0, c.uv1) - uvs;
    s.uvs = uvs + uv_edge1 * w.y + uv_edge2 * w.z;
    s.footprint = cone_footprint(cone, hit.t, ray.direction, transform_vector(inst.object_to_world, p1 - p0),
        transform_vector(inst.object_to_world, p2 - p0), uv_edge1, uv_edge2);
    s.color = a.color * w.x + b.color * w.y + c.color * w.z;
    s.material = tri.w & TRIANGLE_MATERIAL;
    bool wound_front = dot(s.geometric_normal, ray.direction) < 0.0;
    s.front_face = shows_front(wound_front, (inst.flags & INSTANCE_WINDING_UNSURE) != 0u, s.normal, -ray.direction);
    if (s.front_face != wound_front) s.geometric_normal = -s.geometric_normal;
    return s;
}
