// What both renderers' motion passes hand from the vertex stage to motion.slang's fragment.

struct MotionFrame
{
    float4x4 view_proj;      // this frame's, with its jitter
    float4x4 last_view_proj; // the last one's, without
    float4 jitter;           // xy: this frame's, in NDC; zw: unused
};

// `now` and `last` are the vertex's places in clip space.
struct MotionVarying
{
    [vk::invariant] float4 svPosition : SV_Position;
    float4 now : TEXCOORD0;
    float4 last : TEXCOORD1;
};
