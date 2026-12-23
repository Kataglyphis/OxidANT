import kernel_vectors;
import sky_view;

// Every public sky_view.slang function, one thread per case of vectors/sky_view.json.

// A table that slopes along both axes, brighter by a step above the horizon and black outside the texture.
struct SlopedSky : ISkyViewTexels
{
    float3 slope;

    float3 texel(int2 at)
    {
        if (any(at < int2(0)) || any(at >= SKY_VIEW_SIZE))
            return float3(0.0);
        float over = at.y < SKY_VIEW_SIZE.y / 2 ? 0.0 : 100.0;
        return float3(slope.x * float(at.x) + 1.0, slope.y * float(at.y) + over, slope.z * float(at.x * at.y) + over);
    }
};

[shader("compute")]
[numthreads(1, 1, 1)]
void sky_view_test_main(uint3 tid : SV_DispatchThreadID)
{
    VectorInputs inputs = vector_inputs(tid.x);
    float3 dir = inputs.f32x3();
    float3 sun = inputs.f32x3();
    SlopedSky texels;
    texels.slope = inputs.f32x3();
    float3 light = inputs.f32x3();
    float tanRadius = inputs.f32();

    VectorOutputs outputs = vector_outputs(tid.x);
    outputs.put(over_horizon(dir));
    outputs.put(sky_view_place(dir, sun));
    outputs.put(sky_view_radiance(texels, dir, sun));
    outputs.put(sky_view_sun(dir, sun, light, tanRadius));
    outputs.put(computed_sky(texels, dir, sun, light, tanRadius));
}
