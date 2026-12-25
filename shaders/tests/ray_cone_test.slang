import camera_ray;
import kernel_vectors;
import ray_cone;

// Every public ray_cone.slang function, one thread per case of vectors/ray_cone.json.

[shader("compute")]
[numthreads(1, 1, 1)]
void ray_cone_test_main(uint3 tid : SV_DispatchThreadID)
{
    VectorInputs inputs = vector_inputs(tid.x);
    CameraRay ray;
    ray.origin = inputs.f32x3();
    ray.direction = inputs.f32x3();
    ray.length = inputs.f32();
    CameraRay beside;
    beside.origin = inputs.f32x3();
    beside.direction = inputs.f32x3();
    beside.length = inputs.f32();
    float share = inputs.f32();
    RayCone cone;
    cone.width = inputs.f32();
    cone.spread = inputs.f32();
    float t = inputs.f32();
    float pdf = inputs.f32();
    float3 direction = inputs.f32x3();
    float3 edge1 = inputs.f32x3();
    float3 edge2 = inputs.f32x3();
    float4 uv_edge1 = inputs.f32x4();
    float4 uv_edge2 = inputs.f32x4();
    float3 step = inputs.f32x3();
    float2 axis1 = inputs.f32x2();
    float2 axis2 = inputs.f32x2();
    float2 texels = inputs.f32x2();

    VectorOutputs outputs = vector_outputs(tid.x);
    RayCone camera = camera_cone(ray, beside, share);
    outputs.put(camera.width);
    outputs.put(camera.spread);
    RayCone bounced = bounced_cone(cone, t, pdf);
    outputs.put(bounced.width);
    outputs.put(bounced.spread);
    outputs.put(uv_step(step, edge1, edge2, uv_edge1, uv_edge2));
    UvFootprint footprint = cone_footprint(cone, t, direction, edge1, edge2, uv_edge1, uv_edge2);
    outputs.put(footprint.across);
    outputs.put(footprint.along);
    ConeTaps taps = cone_taps(axis1, axis2, texels);
    outputs.put(taps.first);
    outputs.put(taps.step);
    outputs.put(taps.level);
    outputs.put(taps.count);
}
