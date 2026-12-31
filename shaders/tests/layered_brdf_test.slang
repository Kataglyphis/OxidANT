import kernel_vectors;
import layered_brdf;
import surface_lighting;
import transmission;

// Every public layered_brdf.slang function, one thread per case of vectors/layered_brdf.json, on both renderers.

[shader("compute")]
[numthreads(1, 1, 1)]
void layered_brdf_test_main(uint3 tid : SV_DispatchThreadID)
{
    VectorInputs inputs = vector_inputs(tid.x);
    float3 n = inputs.f32x3();
    float3 v = inputs.f32x3();
    float3 l = inputs.f32x3();
    float3 albedo = inputs.f32x3();
    float metallic = inputs.f32();
    float roughness = inputs.f32();
    float4 dielectric = inputs.f32x4();
    float3 radiance = inputs.f32x3();
    float4 lobes = inputs.f32x4();
    float4 sheen = inputs.f32x4();
    float3 vertex_normal = inputs.f32x3();
    float4 tangent = inputs.f32x4();
    float4 glass = inputs.f32x4();
    float4 absorption = inputs.f32x4();
    bool front = inputs.u32() != 0u;
    SurfaceLayers layers = material_layers(lobes, sheen, vertex_normal, tangent, true);
    SurfaceLayers coat_only = layers;
    coat_toward(coat_only, n, v);
    lay_glass(layers, glass, absorption, roughness, front);
    float2 energy = layers_toward(layers, n, v, roughness);
    float4 reflectance = surface_reflectance(albedo, metallic, dielectric_seen(dielectric, layers, n));

    VectorOutputs outputs = vector_outputs(tid.x);
    outputs.put(energy);
    outputs.put(layers.coat_normal);
    outputs.put(layers.coat_energy);
    outputs.put(coat_albedo(layers));
    outputs.put(coat_transmission(layers));
    outputs.put(layers.sheen_seen);
    outputs.put(sheen_albedo(layers));
    outputs.put(sheen_transmission(layers));
    outputs.put(layers_transmission(layers));
    outputs.put(layered_albedo(albedo, layers));
    outputs.put(float4(layers.stretch, layers.anisotropy));
    outputs.put(layers.stretch_alpha);
    outputs.put(base_brdf(n, v, l, albedo, metallic, roughness, reflectance, radiance, energy, layers, true));
    outputs.put(layers_face(layers, n, l) ? 1u : 0u);
    outputs.put(layered_brdf(n, v, l, albedo, metallic, roughness, reflectance, radiance, energy, layers, true));
    outputs.put(layered_direct(n, v, l, albedo, metallic, roughness, reflectance, radiance, energy, layers));
    outputs.put(layered_sampled(n, v, l, albedo, metallic, roughness, reflectance, energy, layers));
    outputs.put(coat_only.coat_normal);
    outputs.put(coat_only.coat_energy);
    outputs.put(layered_view_through(albedo, metallic, reflectance, energy, layers));
}
