import denoise;
import fullscreen;
import kernel_vectors;

// Every public denoise.slang function, one thread per case of vectors/denoise.json; both renderers' runners check it.

// Mottled light on two flat pieces, one left of column `edge` and one right of it, under `sky` rows of sky.
struct MottledWall : IDenoiseTexels
{
    int2 extent;
    int edge;
    int sky;
    float3 normal_near;
    float3 normal_far;
    float2 distances;
    float2 wholes;
    DenoiseLight tone;
    float ripple;

    int2 size()
    {
        return extent;
    }

    DenoiseSurface surface(int2 pixel)
    {
        bool near = pixel.x < edge;
        DenoiseSurface o;
        o.normal = near ? normal_near : normal_far;
        o.distance = near ? distances.x : distances.y;
        o.position = float3(0.02 * float(pixel.x), 0.02 * float(pixel.y), -o.distance);
        o.hit = pixel.y >= sky;
        o.whole = near ? wholes.x : wholes.y;
        return o;
    }

    DenoiseLight light(int2 pixel)
    {
        DenoiseLight o;
        o.light = tone.light * (1.0 + ripple * float((5 * pixel.x + 3 * pixel.y) & 7));
        o.variance = tone.variance * (1.0 + 0.25 * float((pixel.x + 2 * pixel.y) & 3));
        o.samples = tone.samples;
        return o;
    }
};

int2 pair_input(inout VectorInputs inputs)
{
    int x = inputs.i32();
    int y = inputs.i32();
    return int2(x, y);
}

DenoiseLight light_input(inout VectorInputs inputs)
{
    DenoiseLight o;
    o.light = inputs.f32x3();
    o.variance = inputs.f32();
    o.samples = inputs.f32();
    return o;
}

float4x4 matrix_input(inout VectorInputs inputs, float4 up)
{
    float4 x = inputs.f32x4();
    float4 y = inputs.f32x4();
    float4 z = inputs.f32x4();
    float4 w = inputs.f32x4();
    return float4x4(x * up.x, y * up.y, z * up.z, w * up.w);
}

void put_light(inout VectorOutputs outputs, DenoiseLight light)
{
    outputs.put(light.light);
    outputs.put(light.variance);
    outputs.put(light.samples);
}

[shader("compute")]
[numthreads(1, 1, 1)]
void denoise_test_main(uint3 tid : SV_DispatchThreadID)
{
    VectorInputs inputs = vector_inputs(tid.x);
    MottledWall now;
    now.extent = pair_input(inputs);
    now.edge = inputs.i32();
    now.sky = inputs.i32();
    now.normal_near = inputs.f32x3();
    now.normal_far = inputs.f32x3();
    now.distances = inputs.f32x2();
    now.wholes = inputs.f32x2();
    now.ripple = inputs.f32();
    now.tone = light_input(inputs);
    MottledWall last = now;
    last.tone = light_input(inputs);
    int2 pixel = pair_input(inputs);
    int2 other = pair_input(inputs);
    float2 place = inputs.f32x2();
    int apart = inputs.i32();
    float2 moments = inputs.f32x2();
    bool has_last = inputs.u32() != 0u;
    float4x4 to_world = matrix_input(inputs, float4(1.0));
    // The cases' NDC has y up; Vulkan's runs along the rows.
    float4x4 to_clip = matrix_input(inputs, float4(1.0, -fullscreen_ndc_uv_y_sign(), 1.0, 1.0));
    float2 ndc = inputs.f32x2();
    float depth = inputs.f32();
    float3 position = inputs.f32x3();
    float3 albedo = inputs.f32x3();
    float metallic = inputs.f32();
    float3 reflectance = inputs.f32x3();
    float3 fog_left = inputs.f32x3();
    uint2 words;
    words.x = inputs.u32();
    words.y = inputs.u32();
    uint packed_normal = inputs.u32();

    VectorOutputs outputs = vector_outputs(tid.x);
    DenoiseSurface seen = denoise_surface(to_world, ndc, depth, now.normal_near);
    outputs.put(seen.position);
    outputs.put(seen.distance);
    outputs.put(seen.hit ? 1u : 0u);
    outputs.put(denoise_place(to_clip, position, float2(now.extent)));
    DenoiseLight held = denoise_unpack_light(denoise_pack_light(now.tone));
    outputs.put(float4(held.light, held.variance));
    DenoiseLight unpacked = denoise_unpack_light(words);
    outputs.put(float4(unpacked.light, unpacked.variance));
    outputs.put(denoise_unpack_normal(denoise_pack_normal(now.normal_near, last.tone.samples)));
    outputs.put(denoise_unpack_normal(packed_normal));
    put_light(outputs, denoise_dark());
    outputs.put(denoise_luma(now.tone.light));
    outputs.put(denoise_albedo(albedo, metallic, reflectance, fog_left));
    outputs.put(denoise_light(now.tone.light, albedo));
    DenoiseGuide guide = denoise_added(denoise_no_guide(), now.tone.light, albedo, now.normal_near);
    outputs.put(guide.albedo);
    outputs.put(guide.normal);
    DenoiseGuide averaged = denoise_averaged(guide, last.tone.samples, denoise_added(guide, last.tone.light, reflectance, now.normal_far), 2.0);
    outputs.put(averaged.albedo);
    outputs.put(averaged.normal);
    DenoiseGuide first = denoise_averaged(guide, 0.0, denoise_no_guide(), 1.0);
    outputs.put(first.albedo + first.normal);
    outputs.put(denoise_shown(float4(last.tone.light, depth), albedo, now.tone.light));
    outputs.put(denoise_mean_variance(moments, now.tone.samples));
    DenoiseSurface here = now.surface(pixel);
    outputs.put(denoise_same_surface(here, now.surface(other)));
    outputs.put(denoise_on_plane(here.position, now.surface(other).position, now.surface(other).normal, here.distance) ? 1u : 0u);
    outputs.put(denoise_whole(now.normal_near * now.wholes.x));
    outputs.put(denoise_same_light(now.tone.light.x, last.tone.light.x, now.tone.variance));
    put_light(outputs, denoise_joined(now.tone, last.tone));
    put_light(outputs, denoise_before(last, place, here));
    outputs.put(denoise_spread(now, pixel));
    outputs.put(denoise_steadied(now, pixel));
    put_light(outputs, denoise_filtered(now, pixel, apart));
    put_light(outputs, denoise_settled(now, last, pixel));
    put_light(outputs, denoise_begun(now, pixel, moments, last, place, has_last));
}
