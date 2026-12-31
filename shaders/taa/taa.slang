import exposure;
import fullscreen;
import temporal;

// This frame's HDR picture joins the last ones' mean before exposure, bloom and the tonemap; a: a pixel's frames in it.

[vk::binding(0, 0)] Texture2D<float4> sceneTex;
[vk::binding(1, 0)] DepthTexture2D depthTex;
[vk::binding(2, 0)] Texture2D<float4> lastTex;

struct TemporalUniforms
{
    float4x4 reprojection;
    float4 view; // xy: the jitter in NDC, z: the depth of a point infinitely far away, w: unused
    float4 mean; // x: the most frames it spans, 0 without a history; y: 1 while the picture stands still; z: 1 with a motion picture; w: unused
};
[vk::binding(3, 0)] ConstantBuffer<TemporalUniforms> temporalUniforms;

// [adapted EV, target EV], as the last frame left it: the reduce that adapts it runs after this pass.
[vk::binding(4, 0)] StructuredBuffer<float> exposureState;
// Premultiplied, as the tonemap composites them on a frame without this pass.
[vk::binding(5, 0)] Texture2D<float4> cloudTex;

// motion.slang's, or any texture on a frame where nothing moved by itself.
[vk::binding(6, 0)] Texture2D<float2> motionTex;

// One sample a pixel, or the forward path's four before their mean, which only the pipelines of a smaller scene bind.
[vk::binding(0, 1)] Texture2DMS<float4> samplesTex;

interface ISceneSamples
{
    static int count();
    static float3 radiance(int2 texel, int index);
};

struct OneSample : ISceneSamples
{
    static int count()
    {
        return 1;
    }

    static float3 radiance(int2 texel, int index)
    {
        return sceneTex.Load(int3(texel, 0)).rgb;
    }
};

struct FourSamples : ISceneSamples
{
    static int count()
    {
        return 4;
    }

    static float3 radiance(int2 texel, int index)
    {
        return samplesTex.Load(texel, index).rgb;
    }
};

// What lies over the scene at a pixel.
interface ICover
{
    static float3 over(float3 radiance, int2 texel);
};

struct Uncovered : ICover
{
    static float3 over(float3 radiance, int2 texel)
    {
        return radiance;
    }
};

struct Clouded : ICover
{
    static float3 over(float3 radiance, int2 texel)
    {
        float4 cloud = cloudTex.Load(int3(texel, 0));
        return cloud.rgb + radiance * (1.0 - cloud.a);
    }
};

struct Pictures<Samples : ISceneSamples, Cover : ICover> : ITemporalTexels
{
    float3 color(int2 texel)
    {
        return Cover.over(sceneTex.Load(int3(texel, 0)).rgb, texel);
    }

    float depth(int2 texel)
    {
        return scene_depth_at(texel);
    }

    int samples()
    {
        return Samples.count();
    }

    float3 sampled(int2 texel, int index)
    {
        return Cover.over(Samples.radiance(texel, index), texel);
    }

    float2 motion(int2 texel)
    {
        return motionTex.Load(int3(texel, 0));
    }

    float4 last(int2 texel)
    {
        return last_texel(texel);
    }
};

float scene_depth_at(int2 texel)
{
    return depthTex.Load(int3(texel, 0));
}

float4 last_texel(int2 texel)
{
    return lastTex.Load(int3(texel, 0));
}

float4 resolve<T : ITemporalTexels>(T pictures, float2 position)
{
    uint w, h, wide, high;
    sceneTex.GetDimensions(w, h);
    // The last picture has the size of this one, which may be larger than the scene.
    lastTex.GetDimensions(wide, high);
    TemporalFrame frame;
    frame.reprojection = temporalUniforms.reprojection;
    frame.jitter = temporalUniforms.view.xy;
    frame.sky_depth = temporalUniforms.view.z;
    frame.frames = temporalUniforms.mean.x;
    frame.held = temporalUniforms.mean.y > 0.5;
    frame.moves = temporalUniforms.mean.z > 0.5;
    frame.exposure = exposure_scale(exposureState[0]);
    float4 mean = temporal_resolve(pictures, int2(position), int2(int(wide), int(high)), int2(int(w), int(h)), frame);
    return float4(temporal_stored(mean.rgb), mean.a);
}

[shader("vertex")]
FullscreenVsOut vs_main(uint vid : SV_VertexID)
{
    return fullscreen_vs(vid);
}

[shader("fragment")]
float4 fs_main(FullscreenVsOut In) : SV_Target
{
    Pictures<OneSample, Uncovered> pictures;
    return resolve(pictures, In.svPosition.xy);
}

[shader("fragment")]
float4 fs_clouds(FullscreenVsOut In) : SV_Target
{
    Pictures<OneSample, Clouded> pictures;
    return resolve(pictures, In.svPosition.xy);
}

[shader("fragment")]
float4 fs_samples(FullscreenVsOut In) : SV_Target
{
    Pictures<FourSamples, Uncovered> pictures;
    return resolve(pictures, In.svPosition.xy);
}

[shader("fragment")]
float4 fs_clouds_samples(FullscreenVsOut In) : SV_Target
{
    Pictures<FourSamples, Clouded> pictures;
    return resolve(pictures, In.svPosition.xy);
}
