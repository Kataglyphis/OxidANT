@binding(0) @group(0) var<storage, read> vectorInputs_0 : array<u32>;

@binding(1) @group(0) var<storage, read_write> vectorOutputs_0 : array<u32>;

struct VectorInputs_0
{
     at_0 : u32,
};

fn vector_inputs_0( case_index_0 : u32) -> VectorInputs_0
{
    var inputs_0 : VectorInputs_0;
    inputs_0.at_0 = u32(2) + case_index_0 * vectorInputs_0[i32(0)];
    return inputs_0;
}

fn VectorInputs_u32_0( this_0 : ptr<function, VectorInputs_0>) -> u32
{
    var word_0 : u32 = vectorInputs_0[(*this_0).at_0];
    (*this_0).at_0 = (*this_0).at_0 + u32(1);
    return word_0;
}

fn VectorInputs_f32_0( this_1 : ptr<function, VectorInputs_0>) -> f32
{
    var _S1 : u32 = VectorInputs_u32_0(&((*this_1)));
    return (bitcast<f32>((_S1)));
}

fn VectorInputs_f32x3_0( this_2 : ptr<function, VectorInputs_0>) -> vec3<f32>
{
    var x_0 : f32 = VectorInputs_f32_0(&((*this_2)));
    var y_0 : f32 = VectorInputs_f32_0(&((*this_2)));
    var z_0 : f32 = VectorInputs_f32_0(&((*this_2)));
    return vec3<f32>(x_0, y_0, z_0);
}

fn VectorInputs_f32x2_0( this_3 : ptr<function, VectorInputs_0>) -> vec2<f32>
{
    var x_1 : f32 = VectorInputs_f32_0(&((*this_3)));
    var y_1 : f32 = VectorInputs_f32_0(&((*this_3)));
    return vec2<f32>(x_1, y_1);
}

struct VectorOutputs_0
{
     at_1 : u32,
};

fn vector_outputs_0( case_index_1 : u32) -> VectorOutputs_0
{
    var outputs_0 : VectorOutputs_0;
    outputs_0.at_1 = case_index_1 * vectorInputs_0[i32(1)];
    return outputs_0;
}

fn mix_bits_0( x_2 : u32) -> u32
{
    var state_0 : u32 = x_2 * u32(747796405) + u32(2891336453);
    var word_1 : u32 = ((((state_0 >> ((((state_0 >> (u32(28)))) + u32(4))))) ^ (state_0))) * u32(277803737);
    return (((word_1 >> (u32(22)))) ^ (word_1));
}

fn particle_random_0( seed_0 : u32,  serial_0 : u32,  draw_0 : u32) -> f32
{
    return f32(((mix_bits_0((seed_0 ^ ((mix_bits_0((serial_0 ^ ((mix_bits_0(draw_0)))))))))) >> (u32(8)))) / 1.6777216e+07f;
}

fn VectorOutputs_put_0( this_4 : ptr<function, VectorOutputs_0>,  word_2 : u32)
{
    vectorOutputs_0[(*this_4).at_1] = word_2;
    (*this_4).at_1 = (*this_4).at_1 + u32(1);
    return;
}

fn VectorOutputs_put_1( this_5 : ptr<function, VectorOutputs_0>,  value_0 : f32)
{
    VectorOutputs_put_0(&((*this_5)), (bitcast<u32>((value_0))));
    return;
}

fn orthonormal_basis_0( n_0 : vec3<f32>,  t_0 : ptr<function, vec3<f32>>,  b_0 : ptr<function, vec3<f32>>)
{
    var _S2 : f32 = n_0.z;
    var s_0 : f32;
    if((_S2 >= 0.0f))
    {
        s_0 = 1.0f;
    }
    else
    {
        s_0 = -1.0f;
    }
    var a_0 : f32 = -1.0f / (s_0 + _S2);
    var _S3 : f32 = n_0.x;
    var _S4 : f32 = n_0.y;
    var c_0 : f32 = _S3 * _S4 * a_0;
    (*t_0) = vec3<f32>(1.0f + s_0 * _S3 * _S3 * a_0, s_0 * c_0, - s_0 * _S3);
    (*b_0) = vec3<f32>(c_0, s_0 + _S4 * _S4 * a_0, - _S4);
    return;
}

fn particle_cone_direction_0( axis_0 : vec3<f32>,  cos_cone_0 : f32,  u_0 : vec2<f32>) -> vec3<f32>
{
    var t_1 : vec3<f32>;
    var b_1 : vec3<f32>;
    orthonormal_basis_0(axis_0, &(t_1), &(b_1));
    var along_0 : f32 = mix(1.0f, cos_cone_0, u_0.x);
    var aside_0 : f32 = sqrt(max(1.0f - along_0 * along_0, 0.0f));
    var angle_0 : f32 = 6.2831854820251465f * u_0.y;
    return t_1 * vec3<f32>((aside_0 * cos(angle_0))) + b_1 * vec3<f32>((aside_0 * sin(angle_0))) + axis_0 * vec3<f32>(along_0);
}

fn VectorOutputs_put_2( this_6 : ptr<function, VectorOutputs_0>,  value_1 : vec3<f32>)
{
    VectorOutputs_put_1(&((*this_6)), value_1.x);
    VectorOutputs_put_1(&((*this_6)), value_1.y);
    VectorOutputs_put_1(&((*this_6)), value_1.z);
    return;
}

struct ParticleMotion_0
{
     position_0 : vec3<f32>,
     velocity_0 : vec3<f32>,
};

struct ParticleBirth_0
{
     motion_0 : ParticleMotion_0,
     life_0 : f32,
};

struct ParticleSource_0
{
     position_1 : vec3<f32>,
     radius_0 : f32,
     axis_1 : vec3<f32>,
     cos_cone_1 : f32,
     speed_0 : f32,
     speed_spread_0 : f32,
     life_1 : f32,
     life_spread_0 : f32,
};

fn particle_birth_0( source_0 : ParticleSource_0,  seed_1 : u32,  serial_1 : u32) -> ParticleBirth_0
{
    var aimed_0 : vec2<f32> = vec2<f32>(particle_random_0(seed_1, serial_1, u32(3)), particle_random_0(seed_1, serial_1, u32(4)));
    var speed_1 : f32 = source_0.speed_0 * (1.0f + source_0.speed_spread_0 * (2.0f * particle_random_0(seed_1, serial_1, u32(5)) - 1.0f));
    var birth_0 : ParticleBirth_0;
    birth_0.motion_0.position_0 = source_0.position_1 + particle_cone_direction_0(vec3<f32>(0.0f, 0.0f, 1.0f), -1.0f, vec2<f32>(particle_random_0(seed_1, serial_1, u32(1)), particle_random_0(seed_1, serial_1, u32(2)))) * vec3<f32>((source_0.radius_0 * pow(particle_random_0(seed_1, serial_1, u32(0)), 0.3333333432674408f)));
    birth_0.motion_0.velocity_0 = particle_cone_direction_0(source_0.axis_1, source_0.cos_cone_1, aimed_0) * vec3<f32>(speed_1);
    birth_0.life_0 = source_0.life_1 * (1.0f + source_0.life_spread_0 * (2.0f * particle_random_0(seed_1, serial_1, u32(6)) - 1.0f));
    return birth_0;
}

fn particle_step_0( motion_1 : ParticleMotion_0,  gravity_0 : vec3<f32>,  drag_0 : f32,  dt_0 : f32) -> ParticleMotion_0
{
    var a_1 : f32 = drag_0 * dt_0;
    var _S5 : f32 = 1.0f - a_1 / 2.0f * (1.0f - a_1 / 3.0f * (1.0f - a_1 / 4.0f));
    var _S6 : f32 = 0.5f * (1.0f - a_1 / 3.0f * (1.0f - a_1 / 4.0f * (1.0f - a_1 / 5.0f)));
    var first_0 : f32;
    var second_0 : f32;
    if((a_1 >= 0.10000000149011612f))
    {
        var first_1 : f32 = (1.0f - exp(- a_1)) / a_1;
        var _S7 : f32 = (1.0f - first_1) / a_1;
        first_0 = first_1;
        second_0 = _S7;
    }
    else
    {
        first_0 = _S5;
        second_0 = _S6;
    }
    var moved_0 : ParticleMotion_0;
    moved_0.position_0 = motion_1.position_0 + (motion_1.velocity_0 * vec3<f32>(first_0) + gravity_0 * vec3<f32>((second_0 * dt_0))) * vec3<f32>(dt_0);
    moved_0.velocity_0 = motion_1.velocity_0 * vec3<f32>(exp(- a_1)) + gravity_0 * vec3<f32>((first_0 * dt_0));
    return moved_0;
}

fn particle_birth_offset_0( slot_0 : u32,  first_2 : u32,  budget_0 : u32) -> u32
{
    var _S8 : u32 = (slot_0 + budget_0 - first_2) % budget_0;
    return _S8;
}

fn particle_envelope_0( t_2 : f32) -> f32
{
    return saturate(t_2 / 0.10000000149011612f) * saturate((1.0f - t_2) / 0.30000001192092896f);
}

fn particle_disk_0( at_2 : vec2<f32>) -> f32
{
    var inside_0 : f32 = saturate(1.0f - dot(at_2, at_2));
    return inside_0 * inside_0;
}

fn particle_surface_depth_0( stored_0 : f32,  lens_0 : vec2<f32>) -> f32
{
    return lens_0.y / (stored_0 + lens_0.x);
}

fn particle_fade_0( depth_0 : f32,  surface_0 : f32,  near_0 : f32,  softness_0 : f32) -> f32
{
    var _S9 : f32 = max(softness_0, 9.9999997473787516e-06f);
    return saturate((surface_0 - depth_0) / _S9) * saturate((depth_0 - near_0) / _S9);
}

fn particle_scattered_0( sun_0 : vec3<f32>,  sky_0 : vec3<f32>) -> vec3<f32>
{
    return sun_0 / vec3<f32>(12.566370964050293f) + sky_0;
}

fn particle_sort_key_0( alive_0 : bool,  depth_1 : f32) -> u32
{
    var _S10 : u32;
    if(alive_0)
    {
        _S10 = u32(4294967294) - (bitcast<u32>((max(depth_1, 0.0f))));
    }
    else
    {
        _S10 = u32(4294967295);
    }
    return _S10;
}

fn particle_sorts_before_0( a_2 : vec2<u32>,  b_2 : vec2<u32>) -> bool
{
    var _S11 : u32 = a_2.x;
    var _S12 : u32 = b_2.x;
    var _S13 : bool;
    if((_S11 < _S12))
    {
        _S13 = true;
    }
    else
    {
        if(_S11 == _S12)
        {
            _S13 = ((a_2.y) < (b_2.y));
        }
        else
        {
            _S13 = false;
        }
    }
    return _S13;
}

fn particle_sort_pair_0( index_0 : u32,  half_block_0 : u32,  flip_0 : bool) -> vec2<u32>
{
    var _S14 : u32 = index_0 / half_block_0;
    var start_0 : u32 = _S14 * half_block_0 * u32(2);
    var inside_1 : u32 = index_0 % half_block_0;
    var _S15 : u32 = start_0 + inside_1;
    var _S16 : u32;
    if(flip_0)
    {
        _S16 = start_0 + u32(2) * half_block_0 - u32(1) - inside_1;
    }
    else
    {
        _S16 = _S15 + half_block_0;
    }
    return vec2<u32>(_S15, _S16);
}

@compute
@workgroup_size(1, 1, 1)
fn particles_test_main(@builtin(global_invocation_id) tid_0 : vec3<u32>)
{
    var _S17 : u32 = tid_0.x;
    var inputs_1 : VectorInputs_0 = vector_inputs_0(_S17);
    var seed_2 : u32 = VectorInputs_u32_0(&(inputs_1));
    var serial_2 : u32 = VectorInputs_u32_0(&(inputs_1));
    var draw_1 : u32 = VectorInputs_u32_0(&(inputs_1));
    var source_1 : ParticleSource_0;
    var _S18 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    source_1.position_1 = _S18;
    var _S19 : f32 = VectorInputs_f32_0(&(inputs_1));
    source_1.radius_0 = _S19;
    var _S20 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    source_1.axis_1 = _S20;
    var _S21 : f32 = VectorInputs_f32_0(&(inputs_1));
    source_1.cos_cone_1 = _S21;
    var _S22 : f32 = VectorInputs_f32_0(&(inputs_1));
    source_1.speed_0 = _S22;
    var _S23 : f32 = VectorInputs_f32_0(&(inputs_1));
    source_1.speed_spread_0 = _S23;
    var _S24 : f32 = VectorInputs_f32_0(&(inputs_1));
    source_1.life_1 = _S24;
    var _S25 : f32 = VectorInputs_f32_0(&(inputs_1));
    source_1.life_spread_0 = _S25;
    var u_1 : vec2<f32> = VectorInputs_f32x2_0(&(inputs_1));
    var motion_2 : ParticleMotion_0;
    var _S26 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    motion_2.position_0 = _S26;
    var _S27 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    motion_2.velocity_0 = _S27;
    var gravity_1 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var drag_1 : f32 = VectorInputs_f32_0(&(inputs_1));
    var dt_1 : f32 = VectorInputs_f32_0(&(inputs_1));
    var slot_1 : u32 = VectorInputs_u32_0(&(inputs_1));
    var first_3 : u32 = VectorInputs_u32_0(&(inputs_1));
    var budget_1 : u32 = VectorInputs_u32_0(&(inputs_1));
    var t_3 : f32 = VectorInputs_f32_0(&(inputs_1));
    var at_3 : vec2<f32> = VectorInputs_f32x2_0(&(inputs_1));
    var stored_1 : f32 = VectorInputs_f32_0(&(inputs_1));
    var lens_1 : vec2<f32> = VectorInputs_f32x2_0(&(inputs_1));
    var depth_2 : f32 = VectorInputs_f32_0(&(inputs_1));
    var surface_1 : f32 = VectorInputs_f32_0(&(inputs_1));
    var near_1 : f32 = VectorInputs_f32_0(&(inputs_1));
    var softness_1 : f32 = VectorInputs_f32_0(&(inputs_1));
    var sun_1 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var sky_1 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var alive_1 : u32 = VectorInputs_u32_0(&(inputs_1));
    var key_x_0 : u32 = VectorInputs_u32_0(&(inputs_1));
    var key_y_0 : u32 = VectorInputs_u32_0(&(inputs_1));
    var index_1 : u32 = VectorInputs_u32_0(&(inputs_1));
    var half_block_1 : u32 = VectorInputs_u32_0(&(inputs_1));
    var flip_1 : u32 = VectorInputs_u32_0(&(inputs_1));
    var outputs_1 : VectorOutputs_0 = vector_outputs_0(_S17);
    VectorOutputs_put_1(&(outputs_1), particle_random_0(seed_2, serial_2, draw_1));
    VectorOutputs_put_2(&(outputs_1), particle_cone_direction_0(_S20, _S21, u_1));
    var birth_1 : ParticleBirth_0 = particle_birth_0(source_1, seed_2, serial_2);
    VectorOutputs_put_2(&(outputs_1), birth_1.motion_0.position_0);
    VectorOutputs_put_2(&(outputs_1), birth_1.motion_0.velocity_0);
    VectorOutputs_put_1(&(outputs_1), birth_1.life_0);
    var moved_1 : ParticleMotion_0 = particle_step_0(motion_2, gravity_1, drag_1, dt_1);
    VectorOutputs_put_2(&(outputs_1), moved_1.position_0);
    VectorOutputs_put_2(&(outputs_1), moved_1.velocity_0);
    var _S28 : u32 = particle_birth_offset_0(slot_1, first_3, budget_1);
    VectorOutputs_put_0(&(outputs_1), _S28);
    VectorOutputs_put_1(&(outputs_1), particle_envelope_0(t_3));
    VectorOutputs_put_1(&(outputs_1), particle_disk_0(at_3));
    VectorOutputs_put_1(&(outputs_1), particle_surface_depth_0(stored_1, lens_1));
    VectorOutputs_put_1(&(outputs_1), particle_fade_0(depth_2, surface_1, near_1, softness_1));
    VectorOutputs_put_2(&(outputs_1), particle_scattered_0(sun_1, sky_1));
    var key_0 : u32 = particle_sort_key_0(alive_1 != u32(0), depth_2);
    VectorOutputs_put_0(&(outputs_1), key_0);
    var _S29 : u32;
    if(particle_sorts_before_0(vec2<u32>(key_0, slot_1), vec2<u32>(key_x_0, key_y_0)))
    {
        _S29 = u32(1);
    }
    else
    {
        _S29 = u32(0);
    }
    VectorOutputs_put_0(&(outputs_1), _S29);
    var pair_0 : vec2<u32> = particle_sort_pair_0(index_1, half_block_1, flip_1 != u32(0));
    VectorOutputs_put_0(&(outputs_1), pair_0.x);
    VectorOutputs_put_0(&(outputs_1), pair_0.y);
    return;
}

