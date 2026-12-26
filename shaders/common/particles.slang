import constants;
import path_estimator;

// A particle's birth, motion, look and place in the drawing order, for both renderers' kernels. No buffer is named here.

// Under this much drag times time the exact step's quotients lose their digits, so their series stand in.
static const float PARTICLE_SERIES_DRAG = 0.1;
// The shares of its life in which a particle fades in and out.
static const float PARTICLE_FADE_IN = 0.1;
static const float PARTICLE_FADE_OUT = 0.3;
// The key of a slot nobody lives in, which sorts after every living one's.
static const uint PARTICLE_DEAD_KEY = 0xffffffffu;

struct ParticleMotion
{
    float3 position;
    float3 velocity;
};

// render_core::particles::ParticleEmitter names these.
struct ParticleSource
{
    float3 position;
    float radius;
    float3 axis;
    float cos_cone;
    float speed;
    float speed_spread;
    float life;
    float life_spread;
};

struct ParticleBirth
{
    ParticleMotion motion;
    float life;
};

// Number `draw` of birth `serial`, in [0, 1): 24 bits, which a float holds exactly.
float particle_random(uint seed, uint serial, uint draw)
{
    return float(mix_bits(seed ^ mix_bits(serial ^ mix_bits(draw))) >> 8u) / 16777216.0;
}

// A unit direction within a cone round `axis`, uniform by solid angle; a cosine of -1 is the whole sphere.
float3 particle_cone_direction(float3 axis, float cos_cone, float2 u)
{
    float3 t;
    float3 b;
    orthonormal_basis(axis, t, b);
    float along = lerp(1.0, cos_cone, u.x);
    float aside = sqrt(max(1.0 - along * along, 0.0));
    float angle = 2.0 * PI * u.y;
    return t * (aside * cos(angle)) + b * (aside * sin(angle)) + axis * along;
}

// Birth `serial` at its first moment: a point of the source's ball, a way within its cone, a speed and a life.
ParticleBirth particle_birth(ParticleSource source, uint seed, uint serial)
{
    float2 around = float2(particle_random(seed, serial, 1u), particle_random(seed, serial, 2u));
    float3 out_of_centre = particle_cone_direction(float3(0.0, 0.0, 1.0), -1.0, around);
    float from_centre = source.radius * pow(particle_random(seed, serial, 0u), 1.0 / 3.0);
    float2 aimed = float2(particle_random(seed, serial, 3u), particle_random(seed, serial, 4u));
    float speed = source.speed * (1.0 + source.speed_spread * (2.0 * particle_random(seed, serial, 5u) - 1.0));
    ParticleBirth birth;
    birth.motion.position = source.position + out_of_centre * from_centre;
    birth.motion.velocity = particle_cone_direction(source.axis, source.cos_cone, aimed) * speed;
    birth.life = source.life * (1.0 + source.life_spread * (2.0 * particle_random(seed, serial, 6u) - 1.0));
    return birth;
}

// `dt` later under gravity and a drag that grows with the speed, solved exactly: two halves of a step are the step.
ParticleMotion particle_step(ParticleMotion motion, float3 gravity, float drag, float dt)
{
    float a = drag * dt;
    // The means of exp(-a s) and of its integral over the step, each 1 without drag but for the second's half.
    float first = 1.0 - a / 2.0 * (1.0 - a / 3.0 * (1.0 - a / 4.0));
    float second = 0.5 * (1.0 - a / 3.0 * (1.0 - a / 4.0 * (1.0 - a / 5.0)));
    if (a >= PARTICLE_SERIES_DRAG)
    {
        first = (1.0 - exp(-a)) / a;
        second = (1.0 - first) / a;
    }
    ParticleMotion moved;
    moved.position = motion.position + (motion.velocity * first + gravity * (second * dt)) * dt;
    moved.velocity = motion.velocity * exp(-a) + gravity * (first * dt);
    return moved;
}

// How far slot `slot` of an emitter's `budget` lies behind `first`, the slot its next birth takes, round the ring.
uint particle_birth_offset(uint slot, uint first, uint budget)
{
    return (slot + budget - first) % budget;
}

// The share of its opacity a particle has at `t` of its life, so none pops in or out.
float particle_envelope(float t)
{
    return saturate(t / PARTICLE_FADE_IN) * saturate((1.0 - t) / PARTICLE_FADE_OUT);
}

// A soft disk's density at `at`, whose rim is a unit away from its middle.
float particle_disk(float2 at)
{
    float inside = saturate(1.0 - dot(at, at));
    return inside * inside;
}

// How deep into the view a stored depth lies; `lens` is the projection's third row, z and w.
float particle_surface_depth(float stored, float2 lens)
{
    return lens.y / (stored + lens.x);
}

// What a surface at `surface` and the near plane leave of a sprite at `depth`, fading over `softness`.
float particle_fade(float depth, float surface, float near, float softness)
{
    float soft = max(softness, 1e-5);
    return saturate((surface - depth) / soft) * saturate((depth - near) / soft);
}

// The radiance a white sprite scatters alike in every direction from the sun's light and the sky's mean radiance.
float3 particle_scattered(float3 sun, float3 sky)
{
    return sun / (4.0 * PI) + sky;
}

// Where a slot stands in the drawing order: the farthest living one first, the dead ones last.
uint particle_sort_key(bool alive, float depth)
{
    return alive ? PARTICLE_DEAD_KEY - 1u - asuint(max(depth, 0.0)) : PARTICLE_DEAD_KEY;
}

// Whether (key, slot) `a` comes before `b`; the slot decides between equal keys, so the order is always the same one.
bool particle_sorts_before(uint2 a, uint2 b)
{
    return a.x < b.x || (a.x == b.x && a.y < b.y);
}

// The two places comparison `index` of a bitonic step looks at, the first to hold the earlier one. Blocks of twice
// `half_block` places: a flip pairs them from both ends inwards, every other step pairs each with the one half on.
uint2 particle_sort_pair(uint index, uint half_block, bool flip)
{
    uint start = index / half_block * half_block * 2u;
    uint inside = index % half_block;
    return uint2(start + inside, flip ? start + 2u * half_block - 1u - inside : start + inside + half_block);
}
