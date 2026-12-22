import cloud_shadow;
import kernel_vectors;
import volumetric_clouds;

// Every public cloud_shadow.slang function, one thread per case of vectors/cloud_shadow.json; both renderers' runners check it.

// Noise of one value everywhere, so a chord's optical depth is its density times its length.
struct ConstantNoise : ICloudNoise
{
    float4 value;

    float4 sample_noise(float3 uvw)
    {
        return value;
    }
};

// A map whose optical depth rises linearly with the texel, or every texel one broken word's float.
struct RampTexels : ICloudShadowTexels
{
    float3 ramp;
    uint broken;

    float optical_depth(int2 texel)
    {
        return broken != 0u ? asfloat(broken) : ramp.x + ramp.y * float(texel.x) + ramp.z * float(texel.y);
    }
};

[shader("compute")]
[numthreads(1, 1, 1)]
void cloud_shadow_test_main(uint3 tid : SV_DispatchThreadID)
{
    VectorInputs inputs = vector_inputs(tid.x);
    Clouds cloud;
    cloud.radius = inputs.f32x3();
    cloud.offset = inputs.f32x3();
    float3 toLight = inputs.f32x3();
    float3 position = inputs.f32x3();
    uint texelX = inputs.u32();
    uint texelY = inputs.u32();
    ConstantNoise noise;
    noise.value = inputs.f32x4();
    cloud.scale = inputs.f32();
    cloud.threshold = inputs.f32();
    cloud.pillowness = inputs.f32();
    cloud.cirrus_effect = inputs.f32();
    cloud.num_march_steps = inputs.i32();
    cloud.num_march_steps_to_light = 1;
    cloud.powder_effect = false;
    cloud.wind_offset = float3(0.0);
    RampTexels texels;
    texels.ramp = inputs.f32x3();
    texels.broken = inputs.u32();
    float3 dir = inputs.f32x3();

    VectorOutputs outputs = vector_outputs(tid.x);
    CloudShadowSpace space = cloud_shadow_space(cloud, toLight);
    outputs.put(space.u);
    outputs.put(space.v);
    outputs.put(space.centre);
    outputs.put(space.half_extent);
    outputs.put(cloud_shadow_texel_position(space, position));
    outputs.put(cloud_shadow_bake(noise, cloud, toLight, uint2(texelX, texelY)));
    // The ramp alone: a broken texel's lerps are NaN, which no tolerance compares.
    RampTexels ramp = texels;
    ramp.broken = 0u;
    outputs.put(cloud_shadow_bilinear(ramp, cloud_shadow_texel_position(space, position)));
    outputs.put(cloud_sunward_depth(texels, cloud, toLight, position));
    outputs.put(cloud_sun_transmittance(texels, cloud, toLight, position));
    outputs.put(cloud_sky_transmittance(texels, cloud, toLight, position, dir));
    outputs.put(cloud_corner_share(position.xz - cloud.offset.xz, 1.0 + abs(position.y)));
    outputs.put(cloud_ambient_transmittance(texels, cloud, toLight, position, dir));
}
