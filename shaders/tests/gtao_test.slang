import gtao;
import kernel_vectors;

// Every public gtao.slang function, one thread per case of vectors/gtao.json; both renderers' runners check it.

// A wall at `nearness`, and from column `edge` on one twice as far away.
struct TwoWalls : IGtaoTexels
{
    float nearness;
    int edge;

    float2 occlusion(int2 texel)
    {
        float shade = float((3 * texel.x + 5 * texel.y) & 7) / 8.0;
        return float2(shade, texel.x < edge ? nearness : 0.5 * nearness);
    }
};

// Three values that differ, on the same walls.
struct TwoWallsValues : IGtaoValues
{
    TwoWalls walls;

    float3 value(int2 texel, out float nearness)
    {
        float2 held = walls.occlusion(texel);
        nearness = held.y;
        return float3(held.x, -held.x, held.x * held.x);
    }
};

// The depths of `gtao_slope`'s case along a row through `texel`, and a gentle slope down its column.
struct LinedDepth : IGtaoDepth
{
    int2 texel;
    float2 before;
    float center;
    float2 after;

    float depth(int2 at)
    {
        int2 off = at - texel;
        float shown = off.x == 0 ? center : off.x == -1 ? before.x : off.x == -2 ? before.y : off.x == 1 ? after.x : after.y;
        return shown + 0.002 * float(off.y);
    }
    float3 position(int2 at, float depth)
    {
        return float3(0.02 * float(at.x), -0.02 * float(at.y), -1.0) / depth;
    }
};

// A wall up to `foot` pixels away, then a floor towards the eye, out of reach after `fade`; `girth` pixels are a body.
struct FloorSide : IGtaoSide
{
    float foot;
    float fade;
    float height;
    float2 body;
    float girth;

    float4 rise(float distance)
    {
        float past = max(distance - foot, 0.0);
        float2 met = past > 0.0 && past < girth ? body : float2(-1.0, 0.0);
        return float4(height * past / (past + 0.25 * fade), saturate(1.0 - past / fade), met);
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
void gtao_test_main(uint3 tid : SV_DispatchThreadID)
{
    VectorInputs inputs = vector_inputs(tid.x);
    float3 toEye = inputs.f32x3();
    float3 normal = inputs.f32x3();
    float3 direction = inputs.f32x3();
    float3 offset = inputs.f32x3();
    float radius = inputs.f32();
    float2 rises = inputs.f32x2();
    float2 shares = inputs.f32x2();
    float2 next = inputs.f32x2();
    float2 nextShares = inputs.f32x2();
    float2 fronts = inputs.f32x2();
    float2 unders = inputs.f32x2();
    float2 body = inputs.f32x2();
    float cosine = inputs.f32();
    int2 pixel = pair_input(inputs);
    int2 texel = pair_input(inputs);
    int2 size = pair_input(inputs);
    float2 before = inputs.f32x2();
    float center = inputs.f32();
    float2 after = inputs.f32x2();
    float tolerance = inputs.f32();
    float depth = inputs.f32();
    float infinity = inputs.f32();
    TwoWalls walls;
    walls.nearness = inputs.f32();
    walls.edge = inputs.i32();
    FloorSide floorSide;
    floorSide.foot = inputs.f32();
    floorSide.fade = inputs.f32();
    floorSide.height = inputs.f32();
    floorSide.body = body;
    floorSide.girth = inputs.f32();
    float reach = inputs.f32();
    float shift = inputs.f32();

    GtaoSlice slice = gtao_slice(toEye, normal, direction);
    // Both sides of the slice, x the tangent's.
    float2 other = float2(slice.normal.x, -slice.normal.y);
    float2 raised = float2(gtao_horizon(slice.normal, rises.x), gtao_horizon(other, rises.y));
    float nearness = gtao_nearness(depth, infinity);
    int2 site = gtao_site(pixel / 2, size - 1);
    GtaoWalk start[2] = { gtao_walk(slice.normal), gtao_walk(other) };
    GtaoWalk met[2] = { start[0], start[1] };
    met[0].fronts = fronts;
    met[1].fronts = fronts;
    met[0].unders = unders;
    met[1].unders = unders;
    GtaoWalk first[2] = { gtao_step(met[0], slice.normal, float4(rises.x, shares.x, body)),
        gtao_step(met[1], other, float4(rises.y, shares.y, body)) };
    GtaoWalk second[2] = { gtao_step(first[0], slice.normal, float4(next.x, nextShares.x, body)),
        gtao_step(first[1], other, float4(next.y, nextShares.y, body)) };
    VectorOutputs outputs = vector_outputs(tid.x);
    outputs.put(uint(site.x));
    outputs.put(uint(site.y));
    outputs.put(gtao_slope(before, center, after, tolerance));
    LinedDepth lined;
    lined.texel = pixel;
    lined.before = before;
    lined.center = center;
    lined.after = after;
    outputs.put(float2(gtao_depth_slope(lined, pixel, int2(1, 0), center, tolerance),
        gtao_depth_slope(lined, pixel, int2(0, 1), center, tolerance)));
    outputs.put(gtao_normal(lined, pixel, center, center, lined.position(pixel, center), float3(0.0)));
    outputs.put(slice.tangent);
    outputs.put(slice.normal);
    outputs.put(gtao_falloff(length(offset), radius));
    outputs.put(gtao_rise(offset, normal, toEye, radius));
    outputs.put(raised);
    outputs.put(gtao_arc(cosine));
    outputs.put(float2(gtao_visible(slice.normal, raised.x), gtao_visible(other, raised.y)));
    outputs.put(float2(start[0].left, start[1].left));
    outputs.put(float2(start[0].hidden, start[1].hidden));
    outputs.put(start[0].fronts);
    outputs.put(start[0].unders);
    outputs.put(float2(gtao_left(met[0], slice.normal, body.x), gtao_left(met[1], other, body.x)));
    outputs.put(float2(first[0].left, first[1].left));
    outputs.put(float2(first[0].hidden, first[1].hidden));
    outputs.put(float2(second[0].raised, second[1].raised));
    outputs.put(float2(second[0].share, second[1].share));
    outputs.put(float2(second[0].hidden, second[1].hidden));
    outputs.put(first[0].fronts);
    outputs.put(first[0].unders);
    outputs.put(float2(gtao_end(met[0], slice.normal), gtao_end(first[1], other)));
    outputs.put(uint(gtao_jumps(first[0], float4(next.x, nextShares.x, body))));
    outputs.put(uint(gtao_jumps(first[1], float4(next.y, nextShares.y, body))));
    outputs.put(gtao_side(floorSide, slice.normal, reach, shift));
    outputs.put(gtao_noise(uint2(pixel)));
    outputs.put(gtao_blur_weight(texel));
    outputs.put(nearness);
    outputs.put(gtao_same_surface(nearness, walls.nearness));
    outputs.put(gtao_upsample(walls, pixel, size / 2, nearness));
    outputs.put(gtao_visible_way(slice.normal, raised.x));
    outputs.put(gtao_visible_way(other, raised.y));
    outputs.put(float2(second[0].open, second[1].open));
    outputs.put(second[0].way);
    outputs.put(second[1].way);
    outputs.put(gtao_end_way(met[0], slice.normal));
    outputs.put(gtao_end_way(first[1], other));
    outputs.put(gtao_end_way(gtao_walked(floorSide, slice.normal, reach, shift), slice.normal));
    TwoWallsValues values;
    values.walls = walls;
    outputs.put(gtao_upsample_values(values, pixel, size / 2, nearness, float3(0.0, 0.5, 0.0)));
}
