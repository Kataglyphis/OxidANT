import particle_frame;
import particles;

// The particles' life on the GPU: one step for every slot, then the sort that puts the living ones in drawing order.

// render_core::particles::SortUniforms: one step of the bitonic sort.
struct SortStep
{
    uint half_block;
    uint flip;
    // The local kernel sorts its blocks from nothing, or only finishes a larger step's.
    uint whole;
    uint pad0;
};

[vk::binding(1, 0)] RWStructuredBuffer<Particle> pool;
// Key and slot, in drawing order after the sort.
[vk::binding(2, 0)] RWStructuredBuffer<uint2> order;
// The sprites' indirect draw: vertices, instances, first vertex, first instance.
[vk::binding(3, 0)] RWStructuredBuffer<Atomic<uint>> draw_args;
[vk::binding(4, 0)] ConstantBuffer<SortStep> sort_step;

static const uint SORT_LOCAL = 256u;
groupshared uint2 local_order[SORT_LOCAL];

ParticleSource source_of(ParticleEmitter emitter)
{
    ParticleSource source;
    source.position = emitter.place.xyz;
    source.radius = emitter.place.w;
    source.axis = emitter.aim.xyz;
    source.cos_cone = emitter.aim.w;
    source.speed = emitter.pace.x;
    source.speed_spread = emitter.pace.y;
    source.life = emitter.pace.z;
    source.life_spread = emitter.pace.w;
    return source;
}

Particle stepped(uint slot)
{
    ParticleEmitter emitter = frame.emitters[particle_emitter_of(slot)];
    Particle particle = pool[slot];
    ParticleMotion motion = { particle.position, particle.velocity };
    float dt = frame.right.w;
    uint offset = particle_birth_offset(slot - emitter.births.x, emitter.births.z, emitter.births.y);
    if (offset < emitter.births.w)
    {
        ParticleBirth birth = particle_birth(source_of(emitter), emitter.traits.y, emitter.traits.x + offset);
        motion = birth.motion;
        particle.life = birth.life;
        particle.age = 0.0;
        dt = emitter.births_age.x + float(emitter.births.w - 1u - offset) * emitter.births_age.y;
    }
    motion = particle_step(motion, emitter.pull.xyz, emitter.pull.w, dt);
    particle.position = motion.position;
    particle.velocity = motion.velocity;
    particle.age += dt;
    return particle;
}

[shader("compute")]
[numthreads(64, 1, 1)]
void cs_simulate(uint3 id : SV_DispatchThreadID)
{
    uint slot = id.x;
    if (slot >= frame.counts.y) return;
    uint key = PARTICLE_DEAD_KEY;
    if (slot < frame.counts.x)
    {
        Particle particle = stepped(slot);
        pool[slot] = particle;
        bool alive = particle.age < particle.life;
        key = particle_sort_key(alive, dot(particle.position - frame.fog.eye.xyz, frame.fog.axis.xyz));
        if (alive) draw_args[1].add(1u);
    }
    order[slot] = uint2(key, slot);
}

// One comparison a thread, for blocks larger than a workgroup's memory.
[shader("compute")]
[numthreads(64, 1, 1)]
void cs_sort(uint3 id : SV_DispatchThreadID)
{
    if (id.x >= frame.counts.y / 2u) return;
    uint2 pair = particle_sort_pair(id.x, sort_step.half_block, sort_step.flip != 0u);
    uint2 a = order[pair.x];
    uint2 b = order[pair.y];
    if (!particle_sorts_before(b, a)) return;
    order[pair.x] = b;
    order[pair.y] = a;
}

void local_step(uint index, uint half_block, bool flip)
{
    GroupMemoryBarrierWithGroupSync();
    uint2 pair = particle_sort_pair(index, half_block, flip);
    uint2 a = local_order[pair.x];
    uint2 b = local_order[pair.y];
    if (particle_sorts_before(b, a))
    {
        local_order[pair.x] = b;
        local_order[pair.y] = a;
    }
}

// Every step whose blocks fit a workgroup's memory at once.
[shader("compute")]
[numthreads(128, 1, 1)]
void cs_sort_local(uint3 group : SV_GroupID, uint3 local : SV_GroupThreadID)
{
    uint base = group.x * SORT_LOCAL;
    uint index = local.x;
    local_order[index * 2u] = order[base + index * 2u];
    local_order[index * 2u + 1u] = order[base + index * 2u + 1u];
    for (uint block = sort_step.whole != 0u ? 2u : SORT_LOCAL; block <= SORT_LOCAL; block *= 2u)
    {
        if (sort_step.whole != 0u) local_step(index, block / 2u, true);
        for (uint half_block = sort_step.whole != 0u ? block / 4u : block / 2u; half_block > 0u; half_block /= 2u)
            local_step(index, half_block, false);
    }
    GroupMemoryBarrierWithGroupSync();
    order[base + index * 2u] = local_order[index * 2u];
    order[base + index * 2u + 1u] = local_order[index * 2u + 1u];
}
