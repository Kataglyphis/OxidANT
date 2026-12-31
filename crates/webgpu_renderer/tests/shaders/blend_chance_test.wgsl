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

fn mix_bits_0( x_0 : u32) -> u32
{
    var state_0 : u32 = x_0 * u32(747796405) + u32(2891336453);
    var word_1 : u32 = ((((state_0 >> ((((state_0 >> (u32(28)))) + u32(4))))) ^ (state_0))) * u32(277803737);
    return (((word_1 >> (u32(22)))) ^ (word_1));
}

struct PathRng_0
{
     seed_0 : u32,
     index_0 : u32,
     dimension_0 : u32,
};

fn blend_choice_0( rng_0 : PathRng_0,  ray_0 : u32) -> u32
{
    return ((mix_bits_0(((rng_0.seed_0) ^ ((mix_bits_0(((rng_0.index_0) ^ ((mix_bits_0(rng_0.dimension_0 * u32(4) + ray_0)))))))))) | (u32(4)));
}

fn VectorOutputs_put_0( this_2 : ptr<function, VectorOutputs_0>,  word_2 : u32)
{
    vectorOutputs_0[(*this_2).at_1] = word_2;
    (*this_2).at_1 = (*this_2).at_1 + u32(1);
    return;
}

fn passes_blend_0( choice_0 : u32,  mesh_0 : u32,  primitive_0 : u32,  alpha_0 : f32) -> bool
{
    if(choice_0 == u32(0))
    {
        return false;
    }
    var drawn_0 : f32 = f32(((mix_bits_0((choice_0 ^ ((mix_bits_0((primitive_0 ^ ((mix_bits_0(mesh_0)))))))))) >> (u32(8)))) / 1.6777216e+07f;
    var fixed_chance_0 : f32;
    if(choice_0 == u32(1))
    {
        fixed_chance_0 = 0.5f;
    }
    else
    {
        fixed_chance_0 = 0.0f;
    }
    if((choice_0 <= u32(2)))
    {
    }
    else
    {
        fixed_chance_0 = drawn_0;
    }
    return (fixed_chance_0 >= alpha_0);
}

fn behind_blend_0( t_0 : f32) -> f32
{
    return t_0 * 1.0000100135803223f + 9.99999997475242708e-07f;
}

fn VectorOutputs_put_1( this_3 : ptr<function, VectorOutputs_0>,  value_0 : f32)
{
    VectorOutputs_put_0(&((*this_3)), (bitcast<u32>((value_0))));
    return;
}

@compute
@workgroup_size(1, 1, 1)
fn blend_chance_test_main(@builtin(global_invocation_id) tid_0 : vec3<u32>)
{
    var _S2 : u32 = tid_0.x;
    var inputs_1 : VectorInputs_0 = vector_inputs_0(_S2);
    var rng_1 : PathRng_0;
    var _S3 : u32 = VectorInputs_u32_0(&(inputs_1));
    rng_1.seed_0 = _S3;
    var _S4 : u32 = VectorInputs_u32_0(&(inputs_1));
    rng_1.index_0 = _S4;
    var _S5 : u32 = VectorInputs_u32_0(&(inputs_1));
    rng_1.dimension_0 = _S5;
    var ray_1 : u32 = VectorInputs_u32_0(&(inputs_1));
    var choice_1 : u32 = VectorInputs_u32_0(&(inputs_1));
    var mesh_1 : u32 = VectorInputs_u32_0(&(inputs_1));
    var primitive_1 : u32 = VectorInputs_u32_0(&(inputs_1));
    var alpha_1 : f32 = VectorInputs_f32_0(&(inputs_1));
    var t_1 : f32 = VectorInputs_f32_0(&(inputs_1));
    var outputs_1 : VectorOutputs_0 = vector_outputs_0(_S2);
    var chosen_0 : u32 = blend_choice_0(rng_1, ray_1);
    VectorOutputs_put_0(&(outputs_1), chosen_0);
    var _S6 : u32;
    if(passes_blend_0(choice_1, mesh_1, primitive_1, alpha_1))
    {
        _S6 = u32(1);
    }
    else
    {
        _S6 = u32(0);
    }
    VectorOutputs_put_0(&(outputs_1), _S6);
    if(passes_blend_0(chosen_0, mesh_1, primitive_1, alpha_1))
    {
        _S6 = u32(1);
    }
    else
    {
        _S6 = u32(0);
    }
    VectorOutputs_put_0(&(outputs_1), _S6);
    VectorOutputs_put_1(&(outputs_1), behind_blend_0(t_1));
    return;
}

