import aces;
import kernel_vectors;
import tonemappers;

// Every public tonemappers.slang function, one thread per case of vectors/tonemappers.json; both renderers' runners check it.

[shader("compute")]
[numthreads(1, 1, 1)]
void tonemappers_test_main(uint3 tid : SV_DispatchThreadID)
{
    VectorInputs inputs = vector_inputs(tid.x);
    float3 radiance = inputs.f32x3();
    uint tonemapper = inputs.u32();
    float3 photo = inputs.f32x3();
    float3 display = inputs.f32x3();
    uint2 pixel = uint2(inputs.u32(), inputs.u32());
    uint dither = inputs.u32();

    VectorOutputs outputs = vector_outputs(tid.x);
    outputs.put(pbr_neutral_tonemap(radiance));
    outputs.put(agx_tonemap(radiance));
    outputs.put(apply_tonemapper(tonemapper, radiance));
    // The photo skybox enters as ACES's inverse whatever the pick, so this is how each tonemapper shows it.
    outputs.put(apply_tonemapper(tonemapper, aces_tonemap_inverse(photo)));
    outputs.put(dither_offset(pixel));
    float tile_sum = 0.0;
    for (uint k = 0u; k < 64u; k++)
        tile_sum += dither_offset((pixel & uint2(~7u)) + uint2(k & 7u, k >> 3));
    outputs.put(tile_sum);
    outputs.put(encode_display(display, pixel, dither != 0u));
    outputs.put(srgb_to_linear(display));
    outputs.put(srgb_to_linear(linear_to_srgb(display)));
}
