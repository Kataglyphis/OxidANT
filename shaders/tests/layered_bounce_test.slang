import kernel_vectors;
import layered_bounce;
import layered_brdf;
import path_estimator;
import surface_lighting;
import transmission;

// Every public layered_bounce.slang function, one thread per case of vectors/layered_bounce.json, on both renderers.

[shader("compute")]
[numthreads(1, 1, 1)]
void layered_bounce_test_main(uint3 tid : SV_DispatchThreadID)
{
    VectorInputs inputs = vector_inputs(tid.x);
    float3 n = inputs.f32x3();
    float3 face_normal = inputs.f32x3();
    float3 v = inputs.f32x3();
    float3 l = inputs.f32x3();
    float3 albedo = inputs.f32x3();
    float metallic = inputs.f32();
    float roughness = inputs.f32();
    float4 dielectric = inputs.f32x4();
    float4 lobes = inputs.f32x4();
    float4 sheen = inputs.f32x4();
    float3 vertex_normal = inputs.f32x3();
    float4 tangent = inputs.f32x4();
    float4 glass = inputs.f32x4();
    float4 absorption = inputs.f32x4();
    bool front = inputs.u32() != 0u;
    float2 u = inputs.f32x2();
    uint seed = inputs.u32();
    uint index = inputs.u32();
    PathRng rng = { seed, index, inputs.u32() };
    float share = inputs.f32();
    SurfaceLayers layers = material_layers(lobes, sheen, vertex_normal, tangent, true);
    lay_glass(layers, glass, absorption, roughness, front);
    float2 energy = layers_toward(layers, n, v, roughness);
    float4 reflectance = surface_reflectance(albedo, metallic, dielectric_seen(dielectric, layers, n));

    VectorOutputs outputs = vector_outputs(tid.x);
    outputs.put(lobe_chance(share));
    float4 chances = layered_chances(albedo, metallic, reflectance, energy, layers);
    outputs.put(chances);
    outputs.put(layered_pdf(n, v, l, roughness, layers, chances));
    outputs.put(mirrored_direction(n, v, roughness * roughness, u));
    outputs.put(scattered_direction(n, u));
    outputs.put(even_direction(n, u));
    outputs.put(base_direction(n, v, roughness, layers, u));
    outputs.put(base_pdf(n, v, normalize(v + l), roughness, layers));
    outputs.put(through_chance(chances, layers));
    outputs.put(through_direction(n, layers, u));
    Bounce next = layered_bounce(n, face_normal, v, albedo, metallic, roughness, reflectance, energy, layers, rng);
    outputs.put(next.direction);
    outputs.put(next.weight);
    outputs.put(next.pdf);
    outputs.put(rng.dimension);
    Bounce given = layered_towards(l * 2.0, n, face_normal, v, albedo, metallic, roughness, reflectance, energy, layers);
    outputs.put(given.direction);
    outputs.put(given.weight);
    outputs.put(given.pdf);
}
