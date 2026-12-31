import cascade_visibility;
import cloud_shadow;
import fog;
import volumetric_clouds;

// What the lit passes and the fog's volume share: the frame's uniforms and the sun its cascades and clouds let through.

struct FrameUniforms
{
    float4x4 view_proj;
    float4x4 light_space;
    float4x4 light_space_1;
    float4x4 light_space_2;
    float4 light_dir_ambient;  // xyz: dir towards light, w: ambient
    float4 light_color_intensity; // rgb: color, w: intensity
    float4 camera_position;    // xyz: pos, w: punctual light count
    float4 cascade_splits;     // x,y: splits, z: tile_w, w: tile_h
    float4 shadow_params;      // x: cascades (0 = off), y: PCF radius, z: strength, w: punctual cubes drawn
    float4 shadow_view_dir;    // xyz: camera forward, the axis the splits are measured on
    float4 shadow_bias_scale;  // xyz: per cascade, the C++ box's depth range over this one's; w: the sun's angular radius as a tangent
    float4 ambient_occlusion;  // x: SSAO strength (0 off), y: the depth of infinity, z: 1 with contact shadows, w: the textures' level bias
    float4 cloud_shadow_gate;  // x: 1 while the clouds shadow the sun, so cloudShadowMap holds this frame's bake
    CloudParams cloud_params;  // the clouds as the cloud march's CloudFrame packs them
    FogParams fog;
    // x: debug_view.slang's DEBUG_VIEW_*, y: how far the depth view reaches.
    float4 debug_view;
    float4 traced_shares; // x: 1 while rays find the sun's shadow, y: 1 while they find the ambient occlusion, z: the picture's width
    // The view's axes in the world, which turn ssao.slang's hidden way into it; w of the first: 1 with bent normals.
    float4 view_right;
    float4 view_up;
    float4 view_back;
};

// Group 0 of each pass, beside the bindings of its own there.
[vk::binding(1, 0)] DepthTexture2DArray shadowMap;
[vk::binding(2, 0)] SamplerComparisonState shadowSampler;

[vk::binding(0, 2)] ConstantBuffer<FrameUniforms> frame;
// cloud_shadow.slang's optical depth towards the sun, unfilterable; a 1x1 stand-in while the gate is off.
[vk::binding(2, 2)] Texture2D<float> cloudShadowMap;

float4x4 light_space_for(int cascade)
{
    if (cascade == 1) return frame.light_space_1;
    if (cascade == 2) return frame.light_space_2;
    return frame.light_space;
}

float bias_scale_for(int cascade)
{
    if (cascade == 1) return frame.shadow_bias_scale.y;
    if (cascade == 2) return frame.shadow_bias_scale.z;
    return frame.shadow_bias_scale.x;
}

// This frame's light matrices, map and comparison sampler.
struct FrameCascadeMap : ICascadeMap
{
    float4x4 light_space(int cascade)
    {
        return light_space_for(cascade);
    }

    // Out-of-map taps count as lit here: the web target has no ClampToBorder, and ClampToEdge would shadow them.
    float lit(int cascade, float2 uv, float reference)
    {
        return (uv.x >= 0.0 && uv.x <= 1.0 && uv.y >= 0.0 && uv.y <= 1.0)
          ? shadowMap.SampleCmpLevelZero(shadowSampler, float3(uv, float(cascade)), reference)
          : 1.0;
    }

    float depth(int cascade, float2 uv)
    {
        if (uv.x < 0.0 || uv.x >= 1.0 || uv.y < 0.0 || uv.y >= 1.0)
            return 1.0;
        uint width, height, layers;
        shadowMap.GetDimensions(width, height, layers);
        return shadowMap.Load(int4(int2(uv * float2(float(width), float(height))), cascade, 0));
    }

    float bias_scale(int cascade)
    {
        return bias_scale_for(cascade);
    }

    float2 texel()
    {
        uint width, height, layers;
        shadowMap.GetDimensions(width, height, layers);
        return 1.0 / float2(float(width), float(height));
    }
};

// This frame's cloud-shadow map, read texel by texel.
struct FrameCloudShadowTexels : ICloudShadowTexels
{
    float optical_depth(int2 texel)
    {
        return cloudShadowMap.Load(int3(texel, 0));
    }
}

// The sun's share the clouds let through, exactly 1 without them; it scales the cascades', so the strength mixes both.
float frame_cloud_transmittance(float3 worldPos, float3 toLight)
{
    if (frame.cloud_shadow_gate.x < 0.5)
        return 1.0;
    FrameCloudShadowTexels texels;
    return cloud_sun_transmittance(texels, cloud_unpack(frame.cloud_params), toLight, worldPos);
}
