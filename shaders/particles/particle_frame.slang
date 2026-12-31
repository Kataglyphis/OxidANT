import fog;

// What both particle shaders read of a frame, render_core::particles' structs of these names.

static const uint PARTICLE_EMITTERS = 4u;
static const uint PARTICLE_ADDITIVE = 1u;
static const uint PARTICLE_LIT = 2u;

struct ParticleEmitter
{
    float4 place;       // xyz: the middle of the ball births come from, w: its radius
    float4 aim;         // xyz: the axis of the cone they leave in, w: the cosine of its half angle
    float4 pace;        // the speed, its spread, the life, its spread
    float4 pull;        // xyz: the gravity, w: the drag
    float4 color_start; // rgb, a: the opacity
    float4 color_end;
    float4 look;        // half the size at the start and at the end, the softness
    float4 births_age;  // the age of the step's newest birth, the time between two
    uint4 births;       // the first slot, the budget, the next birth's place in it, how many are born
    uint4 traits;       // the next birth's number, the seed, PARTICLE_ADDITIVE and PARTICLE_LIT
};

struct ParticleFrame
{
    float4x4 view_proj; // without the jitter, as the picture it draws into
    float4 right;       // w: the step in seconds
    float4 up;          // w: the near plane's depth
    float4 lens;        // the projection's third row z and w; how far the depth buffer's picture lies off, in uv
    float4 picture;     // one over the picture's size, then the depth buffer's size
    uint4 counts;       // the slots, the places to sort, the emitters
    ParticleEmitter emitters[PARTICLE_EMITTERS];
    FogParams fog;
};

struct Particle
{
    float3 position;
    float age;
    float3 velocity;
    float life; // 0 where nobody was born yet
};

[vk::binding(0, 0)] ConstantBuffer<ParticleFrame> frame;

// The emitter whose range holds `slot`.
uint particle_emitter_of(uint slot)
{
    uint found = 0u;
    for (uint i = 1u; i < PARTICLE_EMITTERS; ++i)
    {
        if (i < frame.counts.z && slot >= frame.emitters[i].births.x) found = i;
    }
    return found;
}
