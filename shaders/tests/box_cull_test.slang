import box_cull;
import clip_y;
import kernel_vectors;

// Every public box_cull.slang function, one thread per case of vectors/box_cull.json.

[shader("compute")]
[numthreads(1, 1, 1)]
void box_cull_test_main(uint3 tid : SV_DispatchThreadID)
{
    VectorInputs inputs = vector_inputs(tid.x);
    float4 row0 = inputs.f32x4();
    // The file's clip y points down, as Vulkan's does, so both targets find the same pixels.
    float4 row1 = inputs.f32x4() * -top_row_clip_y();
    float4 row2 = inputs.f32x4();
    float4 row3 = inputs.f32x4();
    float3 lo = inputs.f32x3();
    float3 hi = inputs.f32x3();
    float4 plane = inputs.f32x4();
    uint depth_width = inputs.u32();
    uint depth_height = inputs.u32();
    uint levels = inputs.u32();
    uint pixel_x = inputs.u32();
    uint pixel_y = inputs.u32();
    uint level = inputs.u32();
    float4 farthest = inputs.f32x4();
    uint2 depth_size = uint2(depth_width, depth_height);

    VectorOutputs outputs = vector_outputs(tid.x);
    outputs.put(box_known(lo, hi) ? 1u : 0u);
    outputs.put(box_outside_plane(plane, lo, hi) ? 1u : 0u);
    uint2 size = hi_z_size(depth_size, level);
    outputs.put(size.x);
    outputs.put(size.y);
    uint2 texel = hi_z_texel(uint2(pixel_x, pixel_y), depth_size, level);
    outputs.put(texel.x);
    outputs.put(texel.y);
    uint2 source_size = level == 0u ? depth_size : hi_z_size(depth_size, level - 1u);
    uint2 last_source = hi_z_last_source(texel, size, source_size);
    outputs.put(last_source.x);
    outputs.put(last_source.y);
    HiZFootprint footprint = hi_z_footprint(float4x4(row0, row1, row2, row3), lo, hi, depth_size);
    outputs.put(footprint.lo.x);
    outputs.put(footprint.lo.y);
    outputs.put(footprint.hi.x);
    outputs.put(footprint.hi.y);
    outputs.put(footprint.nearest);
    outputs.put(footprint.bounded ? 1u : 0u);
    outputs.put(hi_z_level(footprint, levels));
    outputs.put(hi_z_hides(footprint, farthest) ? 1u : 0u);
}
