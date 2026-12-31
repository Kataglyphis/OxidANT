import fog;
import particle_frame;
import particles;

// The living particles as soft disks that face the camera, one indirect draw in the simulation's order.

[vk::binding(1, 0)] StructuredBuffer<Particle> pool;
[vk::binding(2, 0)] StructuredBuffer<uint2> order;
[vk::binding(3, 0)] Texture2D<float> scene_depth_tex;
[vk::binding(4, 0)] Texture3D<float4> sprite_fog_volume;
[vk::binding(5, 0)] SamplerState sprite_sampler;

struct SpriteFogVolume : IFogVolume
{
    float sunlit(float3 place)
    {
        return sprite_fog_volume.SampleLevel(sprite_sampler, place, 0.0).r;
    }
};

struct SpriteVsOut
{
    [vk::invariant] float4 svPosition : SV_Position;
    float2 at : TEXCOORD0;
    // Premultiplied; an additive sprite covers nothing.
    nointerpolation float4 color : TEXCOORD1;
    // How deep it lies in the view, and its softness.
    nointerpolation float2 reach : TEXCOORD2;
};

// Its light as the eye sees it: through the air, which itself shines only in front of what covers something.
float4 seen_color(ParticleEmitter emitter, float4 color, float3 position)
{
    Fog fog = fog_unpack(frame.fog);
    SpriteFogVolume volume;
    bool lit = (emitter.traits.z & PARTICLE_LIT) != 0u;
    float3 light = lit ? color.rgb * particle_scattered(fog.sun, fog.sky) : color.rgb;
    float3 seen = seen_at(volume, fog, light, position);
    if ((emitter.traits.z & PARTICLE_ADDITIVE) == 0u) return float4(seen, 1.0) * color.a;
    float3 air = seen_at(volume, fog, float3(0.0, 0.0, 0.0), position);
    return float4(max(seen - air, 0.0) * color.a, 0.0);
}

SpriteVsOut sprite_vs(uint vid, uint instance)
{
    uint slot = order[instance].y;
    Particle particle = pool[slot];
    ParticleEmitter emitter = frame.emitters[particle_emitter_of(slot)];
    float t = saturate(particle.age / max(particle.life, 1e-6));
    float2 corner = float2(float(vid & 1u), float(vid >> 1u)) * 2.0 - 1.0;
    float size = lerp(emitter.look.x, emitter.look.y, t);
    float3 aside = (frame.right.xyz * corner.x + frame.up.xyz * corner.y) * size;
    float4 color = lerp(emitter.color_start, emitter.color_end, t);
    color.a *= particle_envelope(t);
    SpriteVsOut o;
    o.svPosition = mul(frame.view_proj, float4(particle.position + aside, 1.0));
    o.at = corner;
    o.color = seen_color(emitter, color, particle.position);
    o.reach = float2(dot(particle.position - frame.fog.eye.xyz, frame.fog.axis.xyz), emitter.look.z);
    return o;
}

[shader("vertex")]
SpriteVsOut vs_main(uint vid : SV_VertexID, uint instance : SV_InstanceID)
{
    return sprite_vs(vid, instance);
}

// The C++ renderer's SPIR-V entry, free of draw parameters as sky.slang's.
[shader("vertex")]
SpriteVsOut vs_vulkan_main(uint vid : SV_VulkanVertexID, uint instance : SV_VulkanInstanceID)
{
    return sprite_vs(vid, instance);
}

float left_at(int2 texel, float2 reach)
{
    int2 last = int2(frame.picture.zw) - 1;
    float stored = scene_depth_tex.Load(int3(clamp(texel, int2(0, 0), last), 0));
    return particle_fade(reach.x, particle_surface_depth(stored, frame.lens.xy), frame.up.w, reach.y);
}

// What the scene leaves of the sprite here, between the four nearest texels of its depth: that may be smaller, and jittered.
float left_of_sprite(float2 pixel, float2 reach)
{
    float2 at = (pixel * frame.picture.xy + frame.lens.zw) * frame.picture.zw - 0.5;
    int2 base = int2(floor(at));
    float2 f = at - floor(at);
    float top = lerp(left_at(base, reach), left_at(base + int2(1, 0), reach), f.x);
    float bottom = lerp(left_at(base + int2(0, 1), reach), left_at(base + int2(1, 1), reach), f.x);
    return lerp(top, bottom, f.y);
}

[shader("fragment")]
float4 fs_main(SpriteVsOut In) : SV_Target
{
    return In.color * (particle_disk(In.at) * left_of_sprite(In.svPosition.xy, In.reach));
}
