import kernel_vectors;
import particles;

// Every public particles.slang function, one thread per case of vectors/particles.json.

[shader("compute")]
[numthreads(1, 1, 1)]
void particles_test_main(uint3 tid : SV_DispatchThreadID)
{
    VectorInputs inputs = vector_inputs(tid.x);
    uint seed = inputs.u32();
    uint serial = inputs.u32();
    uint draw = inputs.u32();
    ParticleSource source;
    source.position = inputs.f32x3();
    source.radius = inputs.f32();
    source.axis = inputs.f32x3();
    source.cos_cone = inputs.f32();
    source.speed = inputs.f32();
    source.speed_spread = inputs.f32();
    source.life = inputs.f32();
    source.life_spread = inputs.f32();
    float2 u = inputs.f32x2();
    ParticleMotion motion;
    motion.position = inputs.f32x3();
    motion.velocity = inputs.f32x3();
    float3 gravity = inputs.f32x3();
    float drag = inputs.f32();
    float dt = inputs.f32();
    uint slot = inputs.u32();
    uint first = inputs.u32();
    uint budget = inputs.u32();
    float t = inputs.f32();
    float2 at = inputs.f32x2();
    float stored = inputs.f32();
    float2 lens = inputs.f32x2();
    float depth = inputs.f32();
    float surface = inputs.f32();
    float near = inputs.f32();
    float softness = inputs.f32();
    float3 sun = inputs.f32x3();
    float3 sky = inputs.f32x3();
    uint alive = inputs.u32();
    uint key_x = inputs.u32();
    uint key_y = inputs.u32();
    uint index = inputs.u32();
    uint half_block = inputs.u32();
    uint flip = inputs.u32();

    VectorOutputs outputs = vector_outputs(tid.x);
    outputs.put(particle_random(seed, serial, draw));
    outputs.put(particle_cone_direction(source.axis, source.cos_cone, u));
    ParticleBirth birth = particle_birth(source, seed, serial);
    outputs.put(birth.motion.position);
    outputs.put(birth.motion.velocity);
    outputs.put(birth.life);
    ParticleMotion moved = particle_step(motion, gravity, drag, dt);
    outputs.put(moved.position);
    outputs.put(moved.velocity);
    outputs.put(particle_birth_offset(slot, first, budget));
    outputs.put(particle_envelope(t));
    outputs.put(particle_disk(at));
    outputs.put(particle_surface_depth(stored, lens));
    outputs.put(particle_fade(depth, surface, near, softness));
    outputs.put(particle_scattered(sun, sky));
    uint key = particle_sort_key(alive != 0u, depth);
    outputs.put(key);
    outputs.put(particle_sorts_before(uint2(key, slot), uint2(key_x, key_y)) ? 1u : 0u);
    uint2 pair = particle_sort_pair(index, half_block, flip != 0u);
    outputs.put(pair.x);
    outputs.put(pair.y);
}
