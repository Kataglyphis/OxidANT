// The sky both renderers draw into their HDR target: sky.wgsl is generated from this file, the C++ SPIR-V too.

import camera_ray;
import drawn_sky;
import fog;
import photo_sky;
import scene_depth;
import sky_view;

struct SkyUniforms
{
    float4x4 inv_view_proj;
    float4 light_dir_intensity; // xyz: dir towards light, w: intensity
    float4 mode;                // x: drawn_sky's mode; y: the cube map's yaw about up
    float4 sun_disk;            // the computed sky's sun: its light on the scene, w: the tangent of its angular radius
    FogParams fog;
};
[vk::binding(0, 0)] ConstantBuffer<SkyUniforms> sky;
[vk::binding(1, 0)] TextureCube<float4> skyboxTex;
[vk::binding(2, 0)] SamplerState skyboxSampler;
// The computed sky's table; a 1x1 stand-in in every other mode.
[vk::binding(3, 0)] Texture2D<float4> skyView;
// The share of the sun's light that reaches the fog, as the lit passes read it.
[vk::binding(4, 0)] Texture3D<float4> skyFogVolume;

struct SkyViewTexture : ISkyViewTexels
{
    float3 texel(int2 at)
    {
        return skyView.Load(int3(at, 0)).rgb;
    }
};

struct SkyFogVolume : IFogVolume
{
    float sunlit(float3 place)
    {
        return skyFogVolume.SampleLevel(skyboxSampler, place, 0.0).r;
    }
};

struct SkyVsOut
{
    [vk::invariant] float4 svPosition : SV_Position;
    float2 ndc : TEXCOORD0;
};

// A fullscreen triangle on the far plane, so the sky only fills what no surface covered.
SkyVsOut sky_vs(uint vid)
{
    SkyVsOut o;
    float x = float(vid / 2) * 4.0 - 1.0;
    float y = float(vid % 2) * 4.0 - 1.0;
    o.svPosition = float4(x, y, FAR_DEPTH, 1.0);
    o.ndc = float2(x, y);
    return o;
}

[shader("vertex")]
SkyVsOut vs_main(uint vid : SV_VertexID)
{
    return sky_vs(vid);
}

// The C++ renderer's SPIR-V entry: SV_VertexID subtracts BaseVertex, which needs draw parameters a Raspberry Pi 5's v3dv lacks.
[shader("vertex")]
SkyVsOut vs_vulkan_main(uint vid : SV_VulkanVertexID)
{
    return sky_vs(vid);
}

float3 sky_image(float3 dir)
{
    if (!sky_is_computed(sky.mode.x))
        return skyboxTex.SampleLevel(skyboxSampler, turn_about_up(dir, sky.mode.y), 0.0).rgb;
    SkyViewTexture texels;
    return computed_sky(texels, dir, normalize(sky.light_dir_intensity.xyz), sky.sun_disk.rgb, sky.sun_disk.w);
}

[shader("fragment")]
float4 fs_main(SkyVsOut In) : SV_Target
{
    float3 dir = camera_ray(sky.inv_view_proj, In.ndc).direction;
    float3 image = sky_image(dir);
    float3 color = drawn_sky(sky.mode.x, image, dir, sky.light_dir_intensity.xyz, sky.light_dir_intensity.w);
    Fog fog = fog_unpack(sky.fog);
    SkyFogVolume volume;
    return float4(fogged(volume, fog, color, fog.eye + dir * fog_sky_distance(fog)), 1.0);
}
