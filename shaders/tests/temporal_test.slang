import fullscreen;
import kernel_vectors;
import temporal;

// Every public temporal.slang function, one thread per case of vectors/temporal.json; both renderers' runners check it.

// Striped shades, near left of column `edge`, far right of it; the last picture's edge was at `was`, far side younger.
struct MovedEdge : ITemporalTexels
{
    float3 near_shade;
    float3 far_shade;
    float2 depths;
    int edge;
    int was;
    int2 size;
    float spanned;
    float2 motion_near;
    int per_pixel;

    float3 shade(int2 texel, int at)
    {
        return (texel.x < at ? near_shade : far_shade) * (1.0 + 0.125 * float((texel.x + 3 * texel.y) & 3));
    }

    float3 color(int2 texel)
    {
        return shade(texel, edge);
    }

    float depth(int2 texel)
    {
        return texel.x < edge ? depths.x : depths.y;
    }

    int samples()
    {
        return per_pixel;
    }

    // In the edge's column each sample is a sixteenth brighter than the last, so that one read at another's place shows.
    float3 sampled(int2 texel, int index)
    {
        return shade(texel, edge) * (texel.x == edge ? 1.0 + 0.0625 * float(index) : 1.0);
    }

    float2 motion(int2 texel)
    {
        return texel.x < edge ? motion_near : float2(TEMPORAL_UNMOVED);
    }

    float4 last(int2 texel)
    {
        return float4(shade(texel, was), texel.x < was ? spanned : 0.5 * spanned);
    }
};

int2 pair_input(inout VectorInputs inputs)
{
    int x = inputs.i32();
    int y = inputs.i32();
    return int2(x, y);
}

[shader("compute")]
[numthreads(1, 1, 1)]
void temporal_test_main(uint3 tid : SV_DispatchThreadID)
{
    VectorInputs inputs = vector_inputs(tid.x);
    float3 radiance = inputs.f32x3();
    float3 shown = inputs.f32x3();
    float3 history = inputs.f32x3();
    float3 mean = inputs.f32x3();
    float3 reach = inputs.f32x3();
    float moved = inputs.f32();
    float2 ndc = inputs.f32x2();
    float depth = inputs.f32();
    float2 at = inputs.f32x2();
    float4 toLastX = inputs.f32x4();
    float4 toLastY = inputs.f32x4();
    float4 toLastW = inputs.f32x4();
    float2 jitter = inputs.f32x2();
    // The cases' NDC has y up; Vulkan's runs along the rows, so there the frame is mirrored.
    float up = -fullscreen_ndc_uv_y_sign();
    float4 mirrored = float4(1.0, up, 1.0, 1.0);
    TemporalFrame frame;
    frame.reprojection = float4x4(toLastX * mirrored, toLastY * mirrored * up, float4(0.0), toLastW * mirrored);
    frame.jitter = float2(jitter.x, jitter.y * up);
    frame.sky_depth = inputs.f32();
    frame.frames = inputs.f32();
    frame.held = inputs.u32() != 0u;
    frame.exposure = inputs.f32();
    int2 texel = pair_input(inputs);
    MovedEdge picture;
    picture.size = pair_input(inputs);
    picture.near_shade = inputs.f32x3();
    picture.far_shade = inputs.f32x3();
    picture.depths = inputs.f32x2();
    picture.edge = inputs.i32();
    picture.was = inputs.i32();
    picture.spanned = inputs.f32();
    frame.moves = inputs.u32() != 0u;
    picture.motion_near = inputs.f32x2() * float2(1.0, up);
    float4 now = inputs.f32x4() * mirrored;
    float4 before = inputs.f32x4() * mirrored;
    float slope = inputs.f32();
    float drawn = inputs.f32();
    int2 larger = pair_input(inputs);
    int2 target = pair_input(inputs);
    picture.per_pixel = inputs.i32();

    VectorOutputs outputs = vector_outputs(tid.x);
    outputs.put(temporal_shown(radiance, frame.exposure));
    outputs.put(temporal_radiance(shown, frame.exposure));
    outputs.put(temporal_stored(radiance));
    outputs.put(temporal_ycocg(radiance));
    outputs.put(temporal_rgb(history));
    outputs.put(temporal_place(frame, float2(ndc.x, ndc.y * up), depth) * float2(1.0, up));
    outputs.put(temporal_clip(history, mean, reach));
    outputs.put(temporal_frames(picture.spanned, moved, 1.0, max(frame.frames, 1.0)));
    outputs.put(temporal_history(picture, at, picture.size, frame.exposure));
    outputs.put(temporal_resolve(picture, texel, picture.size, picture.size, frame));
    outputs.put(temporal_motion(now, before, frame.jitter) * float2(1.0, up));
    outputs.put(temporal_drawn(depth, slope, drawn) ? 1u : 0u);
    // The scene in a larger picture, which holds the edge's last shades at its own columns.
    int2 nearest = temporal_nearest(target, larger, picture.size, frame.jitter);
    outputs.put(uint(nearest.x));
    outputs.put(uint(nearest.y));
    outputs.put(temporal_sample_place(target.x & 3, picture.per_pixel));
    TemporalPixel pixel = temporal_pixel(picture, nearest, picture.per_pixel, frame.exposure);
    outputs.put(pixel.shown[0]);
    outputs.put(pixel.shown[3]);
    outputs.put(pixel.apart ? 1u : 0u);
    outputs.put(temporal_reading(picture, target, larger, picture.size, nearest, frame));
    outputs.put(temporal_resolve(picture, target, larger, picture.size, frame));
}
