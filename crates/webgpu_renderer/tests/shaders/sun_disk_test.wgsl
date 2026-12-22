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

fn VectorInputs_u32_1( this_1 : ptr<function, VectorInputs_0>) -> u32
{
    var word_1 : u32 = vectorInputs_0[(*this_1).at_0];
    (*this_1).at_0 = (*this_1).at_0 + u32(1);
    return word_1;
}

fn VectorInputs_f32_0( this_2 : ptr<function, VectorInputs_0>) -> f32
{
    var _S1 : u32 = VectorInputs_u32_1(&((*this_2)));
    return (bitcast<f32>((_S1)));
}

fn VectorInputs_f32_1( this_3 : ptr<function, VectorInputs_0>) -> f32
{
    var _S2 : u32 = VectorInputs_u32_1(&((*this_3)));
    return (bitcast<f32>((_S2)));
}

fn VectorInputs_f32x2_0( this_4 : ptr<function, VectorInputs_0>) -> vec2<f32>
{
    var x_0 : f32 = VectorInputs_f32_1(&((*this_4)));
    var y_0 : f32 = VectorInputs_f32_1(&((*this_4)));
    return vec2<f32>(x_0, y_0);
}

fn VectorInputs_f32x3_0( this_5 : ptr<function, VectorInputs_0>) -> vec3<f32>
{
    var x_1 : f32 = VectorInputs_f32_1(&((*this_5)));
    var y_1 : f32 = VectorInputs_f32_1(&((*this_5)));
    var z_0 : f32 = VectorInputs_f32_1(&((*this_5)));
    return vec3<f32>(x_1, y_1, z_0);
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

fn unit_disk_point_0( u_0 : vec2<f32>) -> vec2<f32>
{
    var angle_0 : f32 = 6.28318548202514648f * u_0.y;
    return vec2<f32>(sqrt(u_0.x)) * vec2<f32>(cos(angle_0), sin(angle_0));
}

fn VectorOutputs_put_0( this_6 : ptr<function, VectorOutputs_0>,  word_2 : u32)
{
    vectorOutputs_0[(*this_6).at_1] = word_2;
    (*this_6).at_1 = (*this_6).at_1 + u32(1);
    return;
}

fn VectorOutputs_put_1( this_7 : ptr<function, VectorOutputs_0>,  word_3 : u32)
{
    vectorOutputs_0[(*this_7).at_1] = word_3;
    (*this_7).at_1 = (*this_7).at_1 + u32(1);
    return;
}

fn VectorOutputs_put_2( this_8 : ptr<function, VectorOutputs_0>,  value_0 : f32)
{
    VectorOutputs_put_1(&((*this_8)), (bitcast<u32>((value_0))));
    return;
}

fn VectorOutputs_put_3( this_9 : ptr<function, VectorOutputs_0>,  value_1 : vec2<f32>)
{
    VectorOutputs_put_2(&((*this_9)), value_1.x);
    VectorOutputs_put_2(&((*this_9)), value_1.y);
    return;
}

fn orthonormal_basis_0( n_0 : vec3<f32>,  t_0 : ptr<function, vec3<f32>>,  b_0 : ptr<function, vec3<f32>>)
{
    var _S3 : f32 = n_0.z;
    var s_0 : f32;
    if(_S3 >= 0.0f)
    {
        s_0 = 1.0f;
    }
    else
    {
        s_0 = -1.0f;
    }
    var a_0 : f32 = -1.0f / (s_0 + _S3);
    var _S4 : f32 = n_0.x;
    var _S5 : f32 = n_0.y;
    var c_0 : f32 = _S4 * _S5 * a_0;
    (*t_0) = vec3<f32>(1.0f + s_0 * _S4 * _S4 * a_0, s_0 * c_0, - s_0 * _S4);
    (*b_0) = vec3<f32>(c_0, s_0 + _S5 * _S5 * a_0, - _S5);
    return;
}

fn sun_disk_direction_0( l_0 : vec3<f32>,  tan_radius_0 : f32,  at_2 : vec2<f32>) -> vec3<f32>
{
    var t_1 : vec3<f32>;
    var b_1 : vec3<f32>;
    orthonormal_basis_0(l_0, &(t_1), &(b_1));
    return normalize(l_0 + (t_1 * vec3<f32>(at_2.x) + b_1 * vec3<f32>(at_2.y)) * vec3<f32>(tan_radius_0));
}

fn VectorOutputs_put_4( this_10 : ptr<function, VectorOutputs_0>,  value_2 : vec3<f32>)
{
    VectorOutputs_put_2(&((*this_10)), value_2.x);
    VectorOutputs_put_2(&((*this_10)), value_2.y);
    VectorOutputs_put_2(&((*this_10)), value_2.z);
    return;
}

fn sun_ray_count_0( tan_radius_1 : f32) -> u32
{
    var _S6 : u32;
    if(tan_radius_1 > 0.0f)
    {
        _S6 = u32(16);
    }
    else
    {
        _S6 = u32(1);
    }
    return _S6;
}

fn sun_ray_point_0( index_0 : u32,  turn_0 : f32) -> vec2<f32>
{
    if(index_0 < u32(4))
    {
        return unit_disk_point_0(vec2<f32>(0.875f, (f32(index_0) + turn_0) / 4.0f));
    }
    var inner_0 : f32 = f32(index_0 - u32(4));
    return unit_disk_point_0(vec2<f32>((inner_0 + 0.5f) / 16.0f, fract(inner_0 * 0.6180340051651001f + turn_0)));
}

fn sun_rays_agree_0( traced_0 : u32,  lit_0 : u32) -> bool
{
    var _S7 : bool;
    if(traced_0 == u32(5))
    {
        if(lit_0 == u32(0))
        {
            _S7 = true;
        }
        else
        {
            _S7 = lit_0 == traced_0;
        }
    }
    else
    {
        _S7 = false;
    }
    return _S7;
}

@compute
@workgroup_size(1, 1, 1)
fn sun_disk_test_main(@builtin(global_invocation_id) tid_0 : vec3<u32>)
{
    var _S8 : u32 = tid_0.x;
    var inputs_1 : VectorInputs_0 = vector_inputs_0(_S8);
    var u_1 : vec2<f32> = VectorInputs_f32x2_0(&(inputs_1));
    var l_1 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var tanRadius_0 : f32 = VectorInputs_f32_0(&(inputs_1));
    var at_3 : vec2<f32> = VectorInputs_f32x2_0(&(inputs_1));
    var index_1 : u32 = VectorInputs_u32_0(&(inputs_1));
    var turn_1 : f32 = VectorInputs_f32_0(&(inputs_1));
    var traced_1 : u32 = VectorInputs_u32_0(&(inputs_1));
    var lit_1 : u32 = VectorInputs_u32_0(&(inputs_1));
    var outputs_1 : VectorOutputs_0 = vector_outputs_0(_S8);
    VectorOutputs_put_3(&(outputs_1), unit_disk_point_0(u_1));
    VectorOutputs_put_4(&(outputs_1), sun_disk_direction_0(l_1, tanRadius_0, at_3));
    VectorOutputs_put_0(&(outputs_1), sun_ray_count_0(tanRadius_0));
    VectorOutputs_put_3(&(outputs_1), sun_ray_point_0(index_1, turn_1));
    var _S9 : u32;
    if(sun_rays_agree_0(traced_1, lit_1))
    {
        _S9 = u32(1);
    }
    else
    {
        _S9 = u32(0);
    }
    VectorOutputs_put_0(&(outputs_1), _S9);
    return;
}

