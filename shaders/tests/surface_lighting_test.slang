import kernel_vectors;
import surface_lighting;

// Every public surface_lighting.slang function, one thread per case of vectors/surface_lighting.json.

[shader("compute")]
[numthreads(1, 1, 1)]
void surface_lighting_test_main(uint3 tid : SV_DispatchThreadID)
{
    VectorInputs inputs = vector_inputs(tid.x);
    float3 albedo = inputs.f32x3();
    float metallic = inputs.f32();
    float4 dielectric = inputs.f32x4();
    float3 sun = inputs.f32x3();
    float visibility = inputs.f32();
    float strength = inputs.f32();
    float3 punctual = inputs.f32x3();
    float3 ambient = inputs.f32x3();
    float3 emissive = inputs.f32x3();
    float occlusion = inputs.f32();
    float occlusionStrength = inputs.f32();
    uint blended = inputs.u32();
    float4 lobes = inputs.f32x4();
    float4 sheen = inputs.f32x4();
    float3 vertex_normal = inputs.f32x3();
    float4 tangent = inputs.f32x4();
    bool front_face = inputs.u32() != 0u;

    VectorOutputs outputs = vector_outputs(tid.x);
    outputs.put(surface_reflectance(albedo, metallic, dielectric));
    outputs.put(surface_lighting(sun, visibility, strength, punctual, ambient, emissive));
    outputs.put(screen_space_occlusion(occlusion, occlusionStrength, blended != 0u));
    SurfaceLayers none = no_layers();
    outputs.put(float2(none.coat, none.coat_roughness));
    outputs.put(float4(none.sheen, none.sheen_roughness));
    outputs.put(float4(none.stretch, none.anisotropy));
    outputs.put(has_layers(none) ? 1u : 0u);
    SurfaceLayers layers = material_layers(lobes, sheen, vertex_normal, tangent, front_face);
    outputs.put(has_layers(layers) ? 1u : 0u);
    outputs.put(float2(layers.coat, layers.coat_roughness));
    outputs.put(layers.coat_normal);
    outputs.put(has_sheen(layers) ? 1u : 0u);
    outputs.put(float4(layers.sheen, layers.sheen_roughness));
    outputs.put(float4(layers.stretch, layers.anisotropy));
}
