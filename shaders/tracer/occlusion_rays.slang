import blend_chance;
import bvh_traverse;
import fullscreen;
import trace_constants;
import traced_occlusion;

// The rays of traced_occlusion.slang from the G-buffer's depth through the tracer's scene; occlusion_passes.slang follows.

// Where the drawn depth lies, with the frame's own jitter, which occlusionFrame's views leave out.
struct OcclusionCamera
{
    float4x4 clip_to_world;
    float4 eye;
};

[vk::binding(0, 0)] ConstantBuffer<OcclusionFrame> occlusionFrame;
[vk::binding(1, 0)] DepthTexture2D occlusionDepth;
[vk::binding(2, 0)] RWStructuredBuffer<uint2> occlusionFound;
[vk::binding(3, 0)] ConstantBuffer<OcclusionCamera> occlusionCamera;

TraceRay occlusion_ray(float3 origin, float3 direction, float reach)
{
    TraceRay ray;
    ray.origin = origin;
    ray.tmin = TRACE_TMIN;
    ray.direction = direction;
    ray.tmax = reach;
    ray.blends = MEETS_EVERY_BLEND;
    return ray;
}

struct TracerOcclusionScene : IOcclusionScene
{
    bool blocked(float3 origin, float3 direction, float reach)
    {
        return trace_any(occlusion_ray(origin, direction, reach));
    }
    float nearest(float3 origin, float3 direction, float reach)
    {
        TraceHit hit = trace_closest(occlusion_ray(origin, direction, reach));
        return hit.instance == TRACE_NO_HIT ? reach : hit.t;
    }
};

struct DrawnDepth : IGtaoDepth
{
    float depth(int2 texel)
    {
        if (any(texel < 0) || any(texel >= int2(occlusionFrame.view.size.xy)))
            return GTAO_NO_TEXEL;
        return occlusionDepth.Load(int3(texel, 0));
    }
    float3 position(int2 texel, float depth)
    {
        float2 ndc = fullscreen_uv_to_ndc((float2(texel) + 0.5) / float2(occlusionFrame.view.size.xy));
        float4 at = mul(occlusionCamera.clip_to_world, float4(ndc, depth, 1.0));
        return at.xyz / at.w;
    }
};

[shader("compute")]
[numthreads(8, 8, 1)]
void cs_occlusion_rays(uint3 id : SV_DispatchThreadID)
{
    uint2 size = occlusionFrame.view.size.xy;
    uint2 pixel = id.xy + occlusionFrame.drawn.zw;
    if (any(pixel >= size))
        return;
    TracerOcclusionScene scene;
    DrawnDepth depths;
    occlusionFound[pixel.y * size.x + pixel.x] =
        occlusion_found(scene, depths, occlusionFrame, occlusionCamera.eye.xyz, int2(pixel));
}
