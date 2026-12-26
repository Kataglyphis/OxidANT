import anisotropy;
import kernel_vectors;

// Every public anisotropy.slang function, one thread per case of vectors/anisotropy.json, on both renderers.

[shader("compute")]
[numthreads(1, 1, 1)]
void anisotropy_test_main(uint3 tid : SV_DispatchThreadID)
{
    VectorInputs inputs = vector_inputs(tid.x);
    float3 n = inputs.f32x3();
    float3 stretch = inputs.f32x3();
    float3 world_v = inputs.f32x3();
    float3 world_l = inputs.f32x3();
    float3 albedo = inputs.f32x3();
    float metallic = inputs.f32();
    float roughness = inputs.f32();
    float strength = inputs.f32();
    float4 reflectance = inputs.f32x4();
    float3 radiance = inputs.f32x3();
    float2 u = inputs.f32x2();

    VectorOutputs outputs = vector_outputs(tid.x);
    float2 alpha = stretched_alpha(roughness, strength);
    float3 v = stretched_frame(n, stretch, world_v);
    float3 l = stretched_frame(n, stretch, world_l);
    float3 h = normalize(v + l);
    outputs.put(alpha);
    outputs.put(l);
    outputs.put(stretched_distribution(h, alpha));
    outputs.put(stretched_roughness(l, alpha));
    outputs.put(stretched_masking(l, alpha, true));
    outputs.put(stretched_masking(l, alpha, false));
    outputs.put(stretched_normal(v, alpha, u));
    outputs.put(stretched_pdf(v, h, alpha));
    float2 energy = stretched_energy(v, alpha);
    outputs.put(energy);
    outputs.put(energy);
    outputs.put(stretched_brdf(v, l, albedo, metallic, alpha, reflectance, radiance, energy, true));
    outputs.put(stretched_brdf(v, l, albedo, metallic, alpha, reflectance, radiance, energy, false));
    outputs.put(stretched_mirror_normal(n, world_v, stretch, roughness, strength));
}
