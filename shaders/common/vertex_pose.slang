import gltf_material;

// How both renderers pose a vertex: its joints' matrices blended by weight, then its normal and tangent brought along.

// The sum of weights up to which no joint moves a vertex, and its primitive's own matrix does; Rust's skin.rs has it too.
static const float UNWEIGHTED = 1e-4;

bool is_weighted(float4 weights)
{
    return dot(weights, float4(1.0)) > UNWEIGHTED;
}

// A weighted vertex's matrix; a file's weights need not sum to 1.
float4x4 blend_joints(float4x4 joint0, float4x4 joint1, float4x4 joint2, float4x4 joint3, float4 weights)
{
    float4x4 m = joint0 * weights.x;
    m += joint1 * weights.y;
    m += joint2 * weights.z;
    m += joint3 * weights.w;
    return m * (1.0 / dot(weights, float4(1.0)));
}

// Which joints move a vertex and how much; Rust's `SkinVertex`.
struct SkinVertex
{
    float4 joints;
    float4 weights;
};

// A vertex's joints from its mesh's array; a mesh without a skin binds one vertex, and none past an array's end is moved.
SkinVertex skin_of(StructuredBuffer<SkinVertex> skin, uint vertex)
{
    uint count;
    uint stride;
    skin.GetDimensions(count, stride);
    SkinVertex found;
    found.joints = float4(0.0);
    found.weights = float4(0.0);
    if (vertex < count) found = skin[vertex];
    return found;
}

// A collapsed vertex passes zero, which leaves the interpolated direction to its triangle's other vertices.
float3 posed_normal(float3x3 model, float3 normal)
{
    return normalize_or(mul(normal_transform(model), normal), float3(0.0));
}

// Whether a fragment shows its front: by its winding, or by its normal where only some of a skin's joints mirror.
bool shows_front(bool wound_front, bool unsure, float3 normal, float3 to_viewer)
{
    return unsure ? dot(normal, to_viewer) >= 0.0 : wound_front;
}

// A mirroring transform reverses the tangent frame's handedness, so the bitangent sign follows.
float4 posed_tangent(float3x3 model, float4 tangent)
{
    return float4(normalize_or(mul(model, tangent.xyz), float3(0.0)), tangent.w * mirror_sign(model));
}
