import kernel_vectors;
import surface_lighting;
import thin_film;
import transmission;

// Every public thin_film.slang function, one thread per case of vectors/thin_film.json, on both renderers.

[shader("compute")]
[numthreads(1, 1, 1)]
void thin_film_test_main(uint3 tid : SV_DispatchThreadID)
{
    VectorInputs inputs = vector_inputs(tid.x);
    float3 n = inputs.f32x3();
    float3 v = inputs.f32x3();
    float4 film = inputs.f32x4();
    float4 glass = inputs.f32x4();
    bool front = inputs.u32() != 0u;
    float3 albedo = inputs.f32x3();
    float metallic = inputs.f32();
    float4 dielectric = inputs.f32x4();
    float way = inputs.f32();
    float3 shift = inputs.f32x3();
    float cosine = inputs.f32();
    SurfaceLayers layers = no_layers();
    lay_glass(layers, glass, float4(0.0), 0.0, front);
    glass_toward(layers, n, v);
    lay_film(layers, film);
    float4 bare = surface_reflectance(albedo, metallic, dielectric);

    VectorOutputs outputs = vector_outputs(tid.x);
    outputs.put(float3(layers.film, layers.film_ior, layers.film_thickness));
    outputs.put(film_colour(way, shift));
    outputs.put(film_mirrors(bare.rgb, film.y, film.z, cosine));
    float4 reflectance = reflectance_toward(layers, albedo, metallic, dielectric, n, v);
    outputs.put(layers.film_seen);
    outputs.put(filmed(bare, layers));
    outputs.put(reflectance);
}
