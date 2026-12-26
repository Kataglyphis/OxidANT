import clip_y;
import kernel_vectors;
import screen_reflection;

// Every public screen_reflection.slang function, one thread per case of vectors/screen_reflection.json.

// A wall that faces the camera on a floor under it, whose depth is a line over the picture's rows; the sky behind both.
struct WallOnFloor : ISsrDepths
{
    int2 size;
    float2 floorLine;
    int2 low;
    int2 high;
    float wall;

    float nearest(int2 texel, int level)
    {
        int2 count = ssr_level_size(size, level);
        int2 from = texel << level;
        int2 past = int2(texel.x + 1 >= count.x ? size.x : (texel.x + 1) << level,
            texel.y + 1 >= count.y ? size.y : (texel.y + 1) << level);
        float lowest = floorLine.x + floorLine.y * (float(past.y) - 0.5);
        bool meets = all(from < high) && all(past > low);
        return max(max(lowest, meets ? wall : 0.0), 0.0);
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
void screen_reflection_test_main(uint3 tid : SV_DispatchThreadID)
{
    VectorInputs inputs = vector_inputs(tid.x);
    // The file's clip y points down, as Vulkan's does, so both targets walk the same pixels.
    float4 turned = float4(1.0, -top_row_clip_y(), 1.0, 1.0);
    float4 from = inputs.f32x4() * turned;
    float4 way = inputs.f32x4() * turned;
    float4 row0 = inputs.f32x4() * turned;
    float4 row1 = inputs.f32x4() * turned;
    float4 row2 = inputs.f32x4() * turned;
    float4 row3 = inputs.f32x4() * turned;
    float3 position = inputs.f32x3();
    float3 normal = inputs.f32x3();
    float infinity = inputs.f32();
    WallOnFloor depths;
    depths.size = pair_input(inputs);
    depths.floorLine = inputs.f32x2();
    depths.low = pair_input(inputs);
    depths.high = pair_input(inputs);
    depths.wall = inputs.f32();
    int levels = inputs.i32();
    int steps = inputs.i32();
    int level = inputs.i32();
    int2 texel = pair_input(inputs);
    float along = inputs.f32();
    float border = inputs.f32();
    float2 uv = inputs.f32x2();
    float facing = inputs.f32();
    float roughness = inputs.f32();
    float limit = inputs.f32();
    float run = inputs.f32();
    float pixel = inputs.f32();

    VectorOutputs outputs = vector_outputs(tid.x);
    int2 count = ssr_level_size(depths.size, level);
    outputs.put(uint(count.x));
    outputs.put(uint(count.y));
    int2 last = ssr_last_source(texel, count, ssr_level_size(depths.size, max(level - 1, 0)));
    outputs.put(uint(last.x));
    outputs.put(uint(last.y));
    SsrRay ray = ssr_ray(from, way, depths.size);
    outputs.put(ssr_way(border, ray.start.x, ray.step.x));
    outputs.put(ray.start);
    outputs.put(ray.step);
    outputs.put(ray.reach);
    int2 found = ssr_texel(ray, along, depths.size, level);
    outputs.put(uint(found.x));
    outputs.put(uint(found.y));
    outputs.put(ssr_leaves(ray, found, depths.size, level));
    float4 plane = ssr_plane(float4x4(row0, row1, row2, row3), position, normal);
    outputs.put(plane.xyz * turned.xyz);
    outputs.put(plane.w);
    outputs.put(ssr_rise(plane, uv, depths.wall));
    outputs.put(ssr_back(depths.wall, infinity));
    SsrHit hit = ssr_march(depths, depths.size, levels, ray, plane, infinity, steps);
    outputs.put(hit.place);
    outputs.put(hit.share);
    outputs.put(ssr_roughness_share(roughness, limit));
    outputs.put(ssr_hit_share(uv, facing));
    outputs.put(ssr_level(roughness, run, pixel));
}
