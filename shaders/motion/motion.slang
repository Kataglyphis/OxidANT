import motion_picture;
import skin_stream;
import temporal;
import vertex_pose;

// Rust/WebGPU: how far every surface that moved by itself since the last resolved frame moved over the picture.

[vk::binding(0, 0)] ConstantBuffer<MotionFrame> frame;

// Where a primitive's matrices start: its model and then its joints, and its instances, now and at the last frame.
struct MotionDraw
{
    uint pose;
    uint last_pose;
    uint instances;
    uint last_instances;
};
[vk::binding(1, 0)] ConstantBuffer<MotionDraw> draw;
[vk::binding(2, 0)] StructuredBuffer<float4x4> matrices;
[vk::binding(3, 0)] DepthTexture2D depthTex;
[vk::binding(0, 1)] StructuredBuffer<SkinVertex> skinVertices;

struct VsIn
{
    float3 position : ATTRIBUTE0;
    float3 lastPosition : ATTRIBUTE1;
};

float4 placed(uint pose, uint instance, SkinVertex skin, float3 position)
{
    float4x4 model = matrices[pose];
    if (is_weighted(skin.weights))
    {
        uint4 j = uint4(skin.joints) + pose + 1u;
        model = blend_joints(matrices[j.x], matrices[j.y], matrices[j.z], matrices[j.w], skin.weights);
    }
    return mul(matrices[instance], mul(model, float4(position, 1.0)));
}

[shader("vertex")]
MotionVarying vs_main(VsIn In, uint vertex : SV_VertexID, uint instance : SV_InstanceID)
{
    MotionVarying o;
    SkinVertex skin = skin_of(skinVertices, vertex);
    o.svPosition = mul(frame.view_proj, placed(draw.pose, draw.instances + instance, skin, In.position));
    o.now = o.svPosition;
    o.last = mul(frame.last_view_proj, placed(draw.last_pose, draw.last_instances + instance, skin, In.lastPosition));
    return o;
}

[shader("fragment")]
float2 fs_main(MotionVarying In) : SV_Target
{
    float depth = In.svPosition.z;
    float slope = fwidth(depth);
    // Hidden, cut out by its alpha or culled in the frame's own pass.
    if (!temporal_drawn(depth, slope, depthTex.Load(int3(int2(In.svPosition.xy), 0)))) discard;
    return temporal_motion(In.now, In.last, frame.jitter.xy);
}
