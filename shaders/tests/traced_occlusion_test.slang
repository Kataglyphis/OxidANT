import fullscreen;
import kernel_vectors;
import traced_occlusion;

// Every public traced_occlusion.slang function, one thread per case of vectors/traced_occlusion.json.

static const int2 PICTURE = int2(16, 12);

// A plane that stops what runs against its normal: xyz and its distance from the origin.
struct WallScene : IOcclusionScene
{
    float4 plane;

    float nearest(float3 origin, float3 direction, float reach)
    {
        float towards = dot(plane.xyz, direction);
        if (towards >= 0.0)
            return reach;
        float along = (plane.w - dot(plane.xyz, origin)) / towards;
        return along > 0.0 && along < reach ? along : reach;
    }
    bool blocked(float3 origin, float3 direction, float reach)
    {
        return nearest(origin, direction, reach) < reach;
    }
};

// The depth of a flat surface, `behind` times as great from column `edge` on; its eye looks along -z.
struct SeenDepth : IGtaoDepth
{
    float3 flat;
    int edge;
    float behind;
    float3 eye;

    float depth(int2 texel)
    {
        if (any(texel < 0) || any(texel >= PICTURE))
            return GTAO_NO_TEXEL;
        float shown = flat.x + flat.y * float(texel.x) + flat.z * float(texel.y);
        return texel.x >= edge ? shown * behind : shown;
    }
    float3 position(int2 texel, float depth)
    {
        return eye + float3(0.05 * float(texel.x - 8), 0.05 * float(8 - texel.y), -1.0) / depth;
    }
};

// denoise_test.slang's wall in one piece, under a grey light.
struct GreyWall : IDenoiseTexels
{
    float light_there;
    float variance;
    float samples;
    float ripple;
    float distance;

    int2 size()
    {
        return PICTURE;
    }
    DenoiseSurface surface(int2 pixel)
    {
        DenoiseSurface o;
        o.position = float3(0.02 * float(pixel.x), 0.02 * float(pixel.y), -distance);
        o.normal = float3(0.0, 0.0, 1.0);
        o.distance = distance;
        o.hit = true;
        o.whole = 1.0;
        return o;
    }
    DenoiseLight light(int2 pixel)
    {
        DenoiseLight o;
        o.light = float3(light_there * (1.0 + ripple * float((5 * pixel.x + 3 * pixel.y) & 7)));
        o.variance = variance * (1.0 + 0.25 * float((pixel.x + 2 * pixel.y) & 3));
        o.samples = samples;
        return o;
    }
};

void put_share(inout VectorOutputs outputs, DenoiseLight share)
{
    outputs.put(float3(share.light.x, share.variance, share.samples));
}

[shader("compute")]
[numthreads(1, 1, 1)]
void traced_occlusion_test_main(uint3 tid : SV_DispatchThreadID)
{
    VectorInputs inputs = vector_inputs(tid.x);
    int2 pixel;
    pixel.x = inputs.i32();
    pixel.y = inputs.i32();
    OcclusionFrame frame;
    frame.view.size = uint4(uint2(PICTURE), inputs.u32(), 0u);
    uint first = inputs.u32();
    frame.drawn = uint4(first, inputs.u32(), 0u, 0u);
    frame.view.last = uint4(inputs.u32(), 0u, 0u, 0u);
    frame.sun = inputs.f32x4();
    float reach = inputs.f32();
    frame.sky = float4(reach, inputs.f32(), 0.0, 0.0);
    SeenDepth seen;
    seen.eye = inputs.f32x3();
    seen.flat = inputs.f32x3();
    seen.edge = inputs.i32();
    seen.behind = inputs.f32();
    WallScene scene;
    scene.plane = inputs.f32x4();
    float3 origin = inputs.f32x3();
    float3 normal = inputs.f32x3();
    uint pixel_index = inputs.u32();
    uint word = inputs.u32();
    GreyWall now;
    now.light_there = inputs.f32();
    now.variance = inputs.f32();
    now.samples = inputs.f32();
    now.ripple = inputs.f32();
    now.distance = inputs.f32();
    GreyWall last = now;
    last.light_there = inputs.f32();
    last.variance = inputs.f32();
    last.samples = inputs.f32();
    float2 place = inputs.f32x2();
    float4 clip_x = inputs.f32x4();
    // The cases' NDC has y up; Vulkan's runs along the rows.
    float4 clip_y = inputs.f32x4() * -fullscreen_ndc_uv_y_sign();
    frame.view.last_world_to_clip = float4x4(clip_x, clip_y, float4(0.0, 0.0, 0.0, 0.5), float4(0.0, 0.0, 0.0, 1.0));
    frame.view.clip_to_world = frame.view.last_world_to_clip;
    frame.view.last_clip_to_world = frame.view.last_world_to_clip;

    VectorOutputs outputs = vector_outputs(tid.x);
    outputs.put(occlusion_noisy(frame, OCCLUSION_SUN) ? 1u : 0u);
    outputs.put(occlusion_noisy(frame, OCCLUSION_SKY) ? 1u : 0u);
    outputs.put(occlusion_sample(scene, origin, normal, frame, pixel_index, first));
    uint2 packed = occlusion_pack(float2(now.light_there, last.light_there), normal);
    outputs.put(float2(occlusion_unpack(packed.x, OCCLUSION_SUN), occlusion_unpack(packed.x, OCCLUSION_SKY)));
    outputs.put(denoise_unpack_normal(packed.y).xyz);
    outputs.put(float2(occlusion_unpack(word, OCCLUSION_SUN), occlusion_unpack(word, OCCLUSION_SKY)));
    uint2 found = occlusion_found(scene, seen, frame, seen.eye, pixel);
    outputs.put(float2(occlusion_unpack(found.x, OCCLUSION_SUN), occlusion_unpack(found.x, OCCLUSION_SKY)));
    outputs.put(denoise_unpack_normal(found.y).xyz);
    DenoiseLight share;
    share.light = float3(last.light_there);
    share.variance = last.variance;
    share.samples = last.samples;
    DenoiseLight held = occlusion_unpack_share(occlusion_pack_share(share), last.samples);
    outputs.put(float2(held.light.x, held.variance));
    put_share(outputs, occlusion_unpack_share(word, now.samples));
    outputs.put(occlusion_kept(pixel, place, frame.drawn.y));
    put_share(outputs, occlusion_joined(now, last, pixel, frame, OCCLUSION_SUN));
    put_share(outputs, occlusion_joined(now, last, pixel, frame, OCCLUSION_SKY));
}
