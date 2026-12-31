// Lines in the scene, for both renderers; kataglyphis_render_core::debug_lines gives their ends as they are drawn.

struct LineEnd
{
    // In clip space, a little nearer than its place.
    float4 clip : POSITION;
    // As light, the exposure taken back.
    float4 light : COLOR;
};

struct LineVsOut
{
    [vk::invariant] float4 position : SV_Position;
    float3 light : COLOR;
};

// How much of a line shows behind the scene.
static const float LINE_BEHIND = 0.2;

[shader("vertex")]
LineVsOut vs_main(LineEnd In)
{
    LineVsOut o;
    o.position = In.clip;
    o.light = In.light.rgb;
    return o;
}

[shader("fragment")]
float4 fs_main(LineVsOut In) : SV_Target
{
    return float4(In.light, 1.0);
}

// The same line where the scene hides it, drawn with the depth test turned round and blended.
[shader("fragment")]
float4 fs_behind(LineVsOut In) : SV_Target
{
    return float4(In.light, LINE_BEHIND);
}

// The C++ engine's traced modes keep the depth in a storage image, which no depth test reads.
[vk::binding(0, 0)] Texture2D<float> tracedDepth;

[shader("fragment")]
float4 fs_traced(LineVsOut In) : SV_Target
{
    bool before = In.position.z >= tracedDepth.Load(int3(int2(In.position.xy), 0));
    return float4(In.light, before ? 1.0 : LINE_BEHIND);
}
