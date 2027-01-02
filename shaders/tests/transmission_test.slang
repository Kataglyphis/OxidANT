import kernel_vectors;
import surface_lighting;
import transmission;

// Every public transmission.slang function, one thread per case of vectors/transmission.json, on both renderers.

[shader("compute")]
[numthreads(1, 1, 1)]
void transmission_test_main(uint3 tid : SV_DispatchThreadID)
{
    VectorInputs inputs = vector_inputs(tid.x);
    float3 n = inputs.f32x3();
    float3 v = inputs.f32x3();
    float3 l = inputs.f32x3();
    float4 glass = inputs.f32x4();
    float4 absorption = inputs.f32x4();
    float roughness = inputs.f32();
    bool front = inputs.u32() != 0u;
    float4 dielectric = inputs.f32x4();
    float3 albedo = inputs.f32x3();
    float metallic = inputs.f32();
    float2 energy = inputs.f32x2();
    float alpha = inputs.f32();
    float way = inputs.f32();
    float focal = inputs.f32();
    float beyond = inputs.f32();
    SurfaceLayers layers = no_layers();
    lay_glass(layers, glass, absorption, roughness, front);
    glass_toward(layers, n, v);

    VectorOutputs outputs = vector_outputs(tid.x);
    outputs.put(float4(layers.transmission, layers.through_alpha, layers.thickness, layers.bend));
    outputs.put(layers.absorption);
    outputs.put(layers.through);
    outputs.put(goes_through(layers, n, l) ? 1u : 0u);
    outputs.put(medium_along(layers, n, l, float3(alpha)));
    outputs.put(dielectric_seen(dielectric, layers, n));
    outputs.put(through_share(albedo, metallic, dielectric, energy, layers));
    outputs.put(narrow_mirror_density(n, v, l, alpha));
    outputs.put(through_density(layers, n, l));
    outputs.put(body_left(absorption.rgb, way));
    outputs.put(behind_level(layers, focal, beyond));
    float3 bends = float3(0.0);
    for (uint color = 0u; color < ALL_COLORS; color++)
    {
        SurfaceLayers one = layers;
        take_color(one, color);
        bends += one.bend * only_color(color);
    }
    outputs.put(bends);
    outputs.put(only_color(ALL_COLORS));
    outputs.put(drawn_color(albedo, beyond));
}
