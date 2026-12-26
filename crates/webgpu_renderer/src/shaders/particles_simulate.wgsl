struct _MatrixStorage_float4x4_ColMajorstd140_0
{
    @align(16) data_0 : array<vec4<f32>, i32(4)>,
};

struct ParticleEmitter_std140_0
{
    @align(16) place_0 : vec4<f32>,
    @align(16) aim_0 : vec4<f32>,
    @align(16) pace_0 : vec4<f32>,
    @align(16) pull_0 : vec4<f32>,
    @align(16) color_start_0 : vec4<f32>,
    @align(16) color_end_0 : vec4<f32>,
    @align(16) look_0 : vec4<f32>,
    @align(16) births_age_0 : vec4<f32>,
    @align(16) births_0 : vec4<u32>,
    @align(16) traits_0 : vec4<u32>,
};

struct _Array_std140_ParticleEmitter4_0
{
    @align(16) data_1 : array<ParticleEmitter_std140_0, i32(4)>,
};

struct FogParams_std140_0
{
    @align(16) air_0 : vec4<f32>,
    @align(16) sky_0 : vec4<f32>,
    @align(16) eye_0 : vec4<f32>,
    @align(16) axis_0 : vec4<f32>,
    @align(16) corner_0 : vec4<f32>,
    @align(16) across_0 : vec4<f32>,
    @align(16) down_0 : vec4<f32>,
    @align(16) to_sun_0 : vec4<f32>,
    @align(16) sun_0 : vec4<f32>,
    @align(16) far_takes_0 : vec4<f32>,
    @align(16) far_molecules_0 : vec4<f32>,
    @align(16) far_haze_0 : vec4<f32>,
    @align(16) far_glow_0 : vec4<f32>,
};

struct ParticleFrame_std140_0
{
    @align(16) view_proj_0 : _MatrixStorage_float4x4_ColMajorstd140_0,
    @align(16) right_0 : vec4<f32>,
    @align(16) up_0 : vec4<f32>,
    @align(16) lens_0 : vec4<f32>,
    @align(16) picture_0 : vec4<f32>,
    @align(16) counts_0 : vec4<u32>,
    @align(16) emitters_0 : _Array_std140_ParticleEmitter4_0,
    @align(16) fog_0 : FogParams_std140_0,
};

@binding(0) @group(0) var<uniform> frame_0 : ParticleFrame_std140_0;
struct Particle_std430_0
{
    @align(16) position_0 : vec3<f32>,
    @align(4) age_0 : f32,
    @align(16) velocity_0 : vec3<f32>,
    @align(4) life_0 : f32,
};

@binding(1) @group(0) var<storage, read_write> pool_0 : array<Particle_std430_0>;

@binding(3) @group(0) var<storage, read_write> draw_args_0 : array<atomic<u32>>;

@binding(2) @group(0) var<storage, read_write> order_0 : array<vec2<u32>>;

struct SortStep_std140_0
{
    @align(16) half_block_0 : u32,
    @align(4) flip_0 : u32,
    @align(8) whole_0 : u32,
    @align(4) pad0_0 : u32,
};

@binding(4) @group(0) var<uniform> sort_step_0 : SortStep_std140_0;
fn particle_emitter_of_0( slot_0 : u32) -> u32
{
    var found_0 : u32 = u32(0);
    var i_0 : u32 = u32(1);
    loop
    {
        if((i_0 < u32(4)))
        {
        }
        else
        {
            break;
        }
        var _S1 : bool;
        if((i_0 < (frame_0.counts_0.z)))
        {
            _S1 = (slot_0 >= (frame_0.emitters_0.data_1[i_0].births_0.x));
        }
        else
        {
            _S1 = false;
        }
        if(_S1)
        {
            found_0 = i_0;
        }
        i_0 = i_0 + u32(1);
    }
    return found_0;
}

struct ParticleMotion_0
{
     position_1 : vec3<f32>,
     velocity_1 : vec3<f32>,
};

fn ParticleMotion_x24init_0( position_2 : vec3<f32>,  velocity_2 : vec3<f32>) -> ParticleMotion_0
{
    var _S2 : ParticleMotion_0;
    _S2.position_1 = position_2;
    _S2.velocity_1 = velocity_2;
    return _S2;
}

fn particle_birth_offset_0( slot_1 : u32,  first_0 : u32,  budget_0 : u32) -> u32
{
    var _S3 : u32 = (slot_1 + budget_0 - first_0) % budget_0;
    return _S3;
}

fn mix_bits_0( x_0 : u32) -> u32
{
    var state_0 : u32 = x_0 * u32(747796405) + u32(2891336453);
    var word_0 : u32 = ((((state_0 >> ((((state_0 >> (u32(28)))) + u32(4))))) ^ (state_0))) * u32(277803737);
    return (((word_0 >> (u32(22)))) ^ (word_0));
}

fn particle_random_0( seed_0 : u32,  serial_0 : u32,  draw_0 : u32) -> f32
{
    return f32(((mix_bits_0((seed_0 ^ ((mix_bits_0((serial_0 ^ ((mix_bits_0(draw_0)))))))))) >> (u32(8)))) / 1.6777216e+07f;
}

fn orthonormal_basis_0( n_0 : vec3<f32>,  t_0 : ptr<function, vec3<f32>>,  b_0 : ptr<function, vec3<f32>>)
{
    var _S4 : f32 = n_0.z;
    var s_0 : f32;
    if((_S4 >= 0.0f))
    {
        s_0 = 1.0f;
    }
    else
    {
        s_0 = -1.0f;
    }
    var a_0 : f32 = -1.0f / (s_0 + _S4);
    var _S5 : f32 = n_0.x;
    var _S6 : f32 = n_0.y;
    var c_0 : f32 = _S5 * _S6 * a_0;
    (*t_0) = vec3<f32>(1.0f + s_0 * _S5 * _S5 * a_0, s_0 * c_0, - s_0 * _S5);
    (*b_0) = vec3<f32>(c_0, s_0 + _S6 * _S6 * a_0, - _S6);
    return;
}

fn particle_cone_direction_0( axis_1 : vec3<f32>,  cos_cone_0 : f32,  u_0 : vec2<f32>) -> vec3<f32>
{
    var t_1 : vec3<f32>;
    var b_1 : vec3<f32>;
    orthonormal_basis_0(axis_1, &(t_1), &(b_1));
    var along_0 : f32 = mix(1.0f, cos_cone_0, u_0.x);
    var aside_0 : f32 = sqrt(max(1.0f - along_0 * along_0, 0.0f));
    var angle_0 : f32 = 6.2831854820251465f * u_0.y;
    return t_1 * vec3<f32>((aside_0 * cos(angle_0))) + b_1 * vec3<f32>((aside_0 * sin(angle_0))) + axis_1 * vec3<f32>(along_0);
}

struct ParticleBirth_0
{
     motion_0 : ParticleMotion_0,
     life_1 : f32,
};

struct ParticleSource_0
{
     position_3 : vec3<f32>,
     radius_0 : f32,
     axis_2 : vec3<f32>,
     cos_cone_1 : f32,
     speed_0 : f32,
     speed_spread_0 : f32,
     life_2 : f32,
     life_spread_0 : f32,
};

fn particle_birth_0( source_0 : ParticleSource_0,  seed_1 : u32,  serial_1 : u32) -> ParticleBirth_0
{
    var aimed_0 : vec2<f32> = vec2<f32>(particle_random_0(seed_1, serial_1, u32(3)), particle_random_0(seed_1, serial_1, u32(4)));
    var speed_1 : f32 = source_0.speed_0 * (1.0f + source_0.speed_spread_0 * (2.0f * particle_random_0(seed_1, serial_1, u32(5)) - 1.0f));
    var birth_0 : ParticleBirth_0;
    birth_0.motion_0.position_1 = source_0.position_3 + particle_cone_direction_0(vec3<f32>(0.0f, 0.0f, 1.0f), -1.0f, vec2<f32>(particle_random_0(seed_1, serial_1, u32(1)), particle_random_0(seed_1, serial_1, u32(2)))) * vec3<f32>((source_0.radius_0 * pow(particle_random_0(seed_1, serial_1, u32(0)), 0.3333333432674408f)));
    birth_0.motion_0.velocity_1 = particle_cone_direction_0(source_0.axis_2, source_0.cos_cone_1, aimed_0) * vec3<f32>(speed_1);
    birth_0.life_1 = source_0.life_2 * (1.0f + source_0.life_spread_0 * (2.0f * particle_random_0(seed_1, serial_1, u32(6)) - 1.0f));
    return birth_0;
}

fn particle_step_0( motion_1 : ParticleMotion_0,  gravity_0 : vec3<f32>,  drag_0 : f32,  dt_0 : f32) -> ParticleMotion_0
{
    var a_1 : f32 = drag_0 * dt_0;
    var _S7 : f32 = 1.0f - a_1 / 2.0f * (1.0f - a_1 / 3.0f * (1.0f - a_1 / 4.0f));
    var _S8 : f32 = 0.5f * (1.0f - a_1 / 3.0f * (1.0f - a_1 / 4.0f * (1.0f - a_1 / 5.0f)));
    var first_1 : f32;
    var second_0 : f32;
    if((a_1 >= 0.10000000149011612f))
    {
        var first_2 : f32 = (1.0f - exp(- a_1)) / a_1;
        var _S9 : f32 = (1.0f - first_2) / a_1;
        first_1 = first_2;
        second_0 = _S9;
    }
    else
    {
        first_1 = _S7;
        second_0 = _S8;
    }
    var moved_0 : ParticleMotion_0;
    moved_0.position_1 = motion_1.position_1 + (motion_1.velocity_1 * vec3<f32>(first_1) + gravity_0 * vec3<f32>((second_0 * dt_0))) * vec3<f32>(dt_0);
    moved_0.velocity_1 = motion_1.velocity_1 * vec3<f32>(exp(- a_1)) + gravity_0 * vec3<f32>((first_1 * dt_0));
    return moved_0;
}

struct Particle_0
{
     position_0 : vec3<f32>,
     age_0 : f32,
     velocity_0 : vec3<f32>,
     life_0 : f32,
};

fn source_of_0( _S10 : u32) -> ParticleSource_0
{
    var source_1 : ParticleSource_0;
    source_1.position_3 = frame_0.emitters_0.data_1[_S10].place_0.xyz;
    source_1.radius_0 = frame_0.emitters_0.data_1[_S10].place_0.w;
    source_1.axis_2 = frame_0.emitters_0.data_1[_S10].aim_0.xyz;
    source_1.cos_cone_1 = frame_0.emitters_0.data_1[_S10].aim_0.w;
    source_1.speed_0 = frame_0.emitters_0.data_1[_S10].pace_0.x;
    source_1.speed_spread_0 = frame_0.emitters_0.data_1[_S10].pace_0.y;
    source_1.life_2 = frame_0.emitters_0.data_1[_S10].pace_0.z;
    source_1.life_spread_0 = frame_0.emitters_0.data_1[_S10].pace_0.w;
    return source_1;
}

fn stepped_0( slot_2 : u32) -> Particle_0
{
    var _S11 : u32 = particle_emitter_of_0(slot_2);
    var particle_0 : Particle_0;
    particle_0.position_0 = pool_0[slot_2].position_0;
    particle_0.age_0 = pool_0[slot_2].age_0;
    particle_0.velocity_0 = pool_0[slot_2].velocity_0;
    particle_0.life_0 = pool_0[slot_2].life_0;
    var _S12 : ParticleMotion_0 = ParticleMotion_x24init_0(particle_0.position_0, particle_0.velocity_0);
    var _S13 : f32 = frame_0.right_0.w;
    var _S14 : vec4<u32> = frame_0.emitters_0.data_1[_S11].births_0;
    var offset_0 : u32 = particle_birth_offset_0(slot_2 - frame_0.emitters_0.data_1[_S11].births_0.x, frame_0.emitters_0.data_1[_S11].births_0.z, frame_0.emitters_0.data_1[_S11].births_0.y);
    var _S15 : u32 = _S14.w;
    var motion_2 : ParticleMotion_0;
    var dt_1 : f32;
    if((offset_0 < _S15))
    {
        var birth_1 : ParticleBirth_0 = particle_birth_0(source_of_0(_S11), frame_0.emitters_0.data_1[_S11].traits_0.y, frame_0.emitters_0.data_1[_S11].traits_0.x + offset_0);
        particle_0.life_0 = birth_1.life_1;
        particle_0.age_0 = 0.0f;
        var _S16 : f32 = frame_0.emitters_0.data_1[_S11].births_age_0.x + f32(_S15 - u32(1) - offset_0) * frame_0.emitters_0.data_1[_S11].births_age_0.y;
        motion_2 = birth_1.motion_0;
        dt_1 = _S16;
    }
    else
    {
        motion_2 = _S12;
        dt_1 = _S13;
    }
    var motion_3 : ParticleMotion_0 = particle_step_0(motion_2, frame_0.emitters_0.data_1[_S11].pull_0.xyz, frame_0.emitters_0.data_1[_S11].pull_0.w, dt_1);
    particle_0.position_0 = motion_3.position_1;
    particle_0.velocity_0 = motion_3.velocity_1;
    particle_0.age_0 = particle_0.age_0 + dt_1;
    return particle_0;
}

fn particle_sort_key_0( alive_0 : bool,  depth_0 : f32) -> u32
{
    var _S17 : u32;
    if(alive_0)
    {
        _S17 = u32(4294967294) - (bitcast<u32>((max(depth_0, 0.0f))));
    }
    else
    {
        _S17 = u32(4294967295);
    }
    return _S17;
}

@compute
@workgroup_size(64, 1, 1)
fn cs_simulate(@builtin(global_invocation_id) id_0 : vec3<u32>)
{
    var slot_3 : u32 = id_0.x;
    if((slot_3 >= (frame_0.counts_0.y)))
    {
        return;
    }
    var key_0 : u32;
    if((slot_3 < (frame_0.counts_0.x)))
    {
        var particle_1 : Particle_0 = stepped_0(slot_3);
        pool_0[slot_3].position_0 = particle_1.position_0;
        pool_0[slot_3].age_0 = particle_1.age_0;
        pool_0[slot_3].velocity_0 = particle_1.velocity_0;
        pool_0[slot_3].life_0 = particle_1.life_0;
        var alive_1 : bool = ((particle_1.age_0) < (particle_1.life_0));
        var _S18 : u32 = particle_sort_key_0(alive_1, dot(particle_1.position_0 - frame_0.fog_0.eye_0.xyz, frame_0.fog_0.axis_0.xyz));
        if(alive_1)
        {
            var _S19 : u32 = atomicAdd(&(draw_args_0[i32(1)]), u32(1));
        }
        key_0 = _S18;
    }
    else
    {
        key_0 = u32(4294967295);
    }
    order_0[slot_3] = vec2<u32>(key_0, slot_3);
    return;
}

fn particle_sort_pair_0( index_0 : u32,  half_block_1 : u32,  flip_1 : bool) -> vec2<u32>
{
    var _S20 : u32 = index_0 / half_block_1;
    var start_0 : u32 = _S20 * half_block_1 * u32(2);
    var inside_0 : u32 = index_0 % half_block_1;
    var _S21 : u32 = start_0 + inside_0;
    var _S22 : u32;
    if(flip_1)
    {
        _S22 = start_0 + u32(2) * half_block_1 - u32(1) - inside_0;
    }
    else
    {
        _S22 = _S21 + half_block_1;
    }
    return vec2<u32>(_S21, _S22);
}

fn particle_sorts_before_0( a_2 : vec2<u32>,  b_2 : vec2<u32>) -> bool
{
    var _S23 : u32 = a_2.x;
    var _S24 : u32 = b_2.x;
    var _S25 : bool;
    if((_S23 < _S24))
    {
        _S25 = true;
    }
    else
    {
        if(_S23 == _S24)
        {
            _S25 = ((a_2.y) < (b_2.y));
        }
        else
        {
            _S25 = false;
        }
    }
    return _S25;
}

@compute
@workgroup_size(64, 1, 1)
fn cs_sort(@builtin(global_invocation_id) id_1 : vec3<u32>)
{
    var _S26 : u32 = id_1.x;
    if((_S26 >= (frame_0.counts_0.y / u32(2))))
    {
        return;
    }
    var pair_0 : vec2<u32> = particle_sort_pair_0(_S26, sort_step_0.half_block_0, (sort_step_0.flip_0) != u32(0));
    var _S27 : u32 = pair_0.x;
    var a_3 : vec2<u32> = order_0[_S27];
    var _S28 : u32 = pair_0.y;
    var b_3 : vec2<u32> = order_0[_S28];
    if(!particle_sorts_before_0(order_0[_S28], order_0[_S27]))
    {
        return;
    }
    order_0[_S27] = b_3;
    order_0[_S28] = a_3;
    return;
}

var<workgroup> local_order_0 : array<vec2<u32>, i32(256)>;

fn local_step_0( index_1 : u32,  half_block_2 : u32,  flip_2 : bool)
{
    workgroupBarrier();
    var pair_1 : vec2<u32> = particle_sort_pair_0(index_1, half_block_2, flip_2);
    var _S29 : u32 = pair_1.x;
    var a_4 : vec2<u32> = local_order_0[_S29];
    var _S30 : u32 = pair_1.y;
    var b_4 : vec2<u32> = local_order_0[_S30];
    if(particle_sorts_before_0(local_order_0[_S30], local_order_0[_S29]))
    {
        local_order_0[_S29] = b_4;
        local_order_0[_S30] = a_4;
    }
    return;
}

@compute
@workgroup_size(128, 1, 1)
fn cs_sort_local(@builtin(workgroup_id) group_0 : vec3<u32>, @builtin(local_invocation_id) local_0 : vec3<u32>)
{
    var index_2 : u32 = local_0.x;
    var _S31 : u32 = index_2 * u32(2);
    var _S32 : u32 = group_0.x * u32(256) + _S31;
    local_order_0[_S31] = order_0[_S32];
    var _S33 : u32 = _S31 + u32(1);
    var _S34 : u32 = _S32 + u32(1);
    local_order_0[_S33] = order_0[_S34];
    var block_0 : u32;
    if((sort_step_0.whole_0) != u32(0))
    {
        block_0 = u32(2);
    }
    else
    {
        block_0 = u32(256);
    }
    loop
    {
        if((block_0 <= u32(256)))
        {
        }
        else
        {
            break;
        }
        if((sort_step_0.whole_0) != u32(0))
        {
            local_step_0(index_2, block_0 / u32(2), true);
        }
        var _S35 : u32;
        if((sort_step_0.whole_0) != u32(0))
        {
            _S35 = block_0 / u32(4);
        }
        else
        {
            _S35 = block_0 / u32(2);
        }
        var half_block_3 : u32 = _S35;
        loop
        {
            if((half_block_3 > u32(0)))
            {
            }
            else
            {
                break;
            }
            local_step_0(index_2, half_block_3, false);
            half_block_3 = half_block_3 / u32(2);
        }
        block_0 = block_0 * u32(2);
    }
    workgroupBarrier();
    order_0[_S32] = local_order_0[_S31];
    order_0[_S34] = local_order_0[_S33];
    return;
}

