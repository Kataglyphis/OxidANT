import fog;
import kernel_vectors;
import limits;

// Every public fog.slang function, one thread per case of vectors/fog.json; both renderers' runners check it.

// A sun that reaches the fog less and less along x and into the view.
struct SlopedSun : IFogSun
{
    float sunlit(float3 position, float depth)
    {
        return saturate(0.5 + 0.1 * position.x - 0.01 * depth);
    }
};

// A column's first, 21st and last slice.
struct KeptSlices : IFogSlices
{
    float3 kept;

    [mutating] void store(int slice, float sunlit)
    {
        if (slice == 0)
            kept.x = sunlit;
        else if (slice == 20)
            kept.y = sunlit;
        else if (slice == FOG_SLICES - 1)
            kept.z = sunlit;
    }
};

// A volume whose shares tell where it was read.
struct SlopedVolume : IFogVolume
{
    float sunlit(float3 place)
    {
        return dot(place, float3(0.25, 0.25, 0.5));
    }
};

[shader("compute")]
[numthreads(1, 1, 1)]
void fog_test_main(uint3 tid : SV_DispatchThreadID)
{
    VectorInputs inputs = vector_inputs(tid.x);
    FogParams params;
    params.air = inputs.f32x4();
    params.sky = inputs.f32x4();
    params.eye = inputs.f32x4();
    params.axis = float4(inputs.f32x3(), 0.0);
    params.corner = float4(inputs.f32x3(), 0.0);
    params.across = inputs.f32x4();
    params.down = inputs.f32x4();
    params.to_sun = float4(inputs.f32x3(), 0.0);
    params.sun = float4(inputs.f32x3(), 0.0);
    float height = inputs.f32();
    float rise = inputs.f32();
    float distance = inputs.f32();
    float u = inputs.f32();
    float slice = inputs.f32();
    float2 uv = inputs.f32x2();
    float depth = inputs.f32();
    int x = inputs.i32();
    int2 column = int2(x, inputs.i32());
    float3 color = inputs.f32x3();
    float3 position = inputs.f32x3();
    params.far_takes = float4(inputs.f32x3(), 0.0);
    params.far_molecules = float4(inputs.f32x3(), 0.0);
    params.far_haze = float4(inputs.f32x3(), 0.0);
    params.far_glow = float4(inputs.f32x3(), 0.0);

    Fog fog = fog_unpack(params);
    VectorOutputs outputs = vector_outputs(tid.x);
    outputs.put(float4(fog.density, fog.eye_height, fog.inverse_height, fog.reach));
    outputs.put(float4(fog.sky, fog.anisotropy));
    outputs.put(float4(fog.eye, fog.shade));
    outputs.put(fog.axis);
    outputs.put(fog.corner);
    outputs.put(fog.across);
    outputs.put(fog.down);
    outputs.put(fog.to_sun);
    outputs.put(fog.sun);
    outputs.put(fog_air(height));
    outputs.put(fog_air_below(height));
    float optical_depth = fog_optical_depth(fog, rise, distance);
    outputs.put(exp(-optical_depth));
    // An inverse needs fog to invert.
    bool foggy = fog.density > 0.0;
    outputs.put(foggy ? fog_distance(fog, rise, min(0.5 * optical_depth, 2.0)) : 0.0);
    outputs.put(foggy ? fog_drawn_distance(fog, rise, distance, u) : 0.0);
    outputs.put(fog_glow(fog, fog.axis));
    outputs.put(fog_slice_depth(fog, slice));
    outputs.put(fog_point(fog, uv, depth));
    outputs.put(fog_place(fog, position));
    SlopedSun sun;
    KeptSlices slices;
    slices.kept = float3(0.0);
    if (fog.reach > 0.0)
        fog_column(sun, slices, fog, column);
    outputs.put(slices.kept);
    SlopedVolume volume;
    outputs.put(fogged(volume, fog, color, position));
    float3 sky_at = fog.eye + normalize(position - fog.eye) * fog_sky_distance(fog);
    outputs.put(fogged(volume, fog, color, sky_at));
    outputs.put(fog_sky_distance(fog));
    outputs.put(fog.far_takes);
    outputs.put(fog.far_molecules);
    outputs.put(fog.far_haze);
    outputs.put(fog.far_glow);
    outputs.put(far_air_left(fog, distance));
    outputs.put(far_air_light(fog, fog.axis));
    outputs.put(through_far_air(fog, color, position));
    outputs.put(seen_at(volume, fog, color, position));
}
