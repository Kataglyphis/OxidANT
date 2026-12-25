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

fn VectorInputs_f32x4_0( this_3 : ptr<function, VectorInputs_0>) -> vec4<f32>
{
    var xyz_0 : vec3<f32> = VectorInputs_f32x3_0(&((*this_3)));
    var w_0 : f32 = VectorInputs_f32_0(&((*this_3)));
    return vec4<f32>(xyz_0, w_0);
}

fn VectorInputs_f32x2_0( this_4 : ptr<function, VectorInputs_0>) -> vec2<f32>
{
    var x_1 : f32 = VectorInputs_f32_0(&((*this_4)));
    var y_1 : f32 = VectorInputs_f32_0(&((*this_4)));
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

struct RayCone_0
{
     width_0 : f32,
     spread_0 : f32,
};

struct CameraRay_0
{
     origin_0 : vec3<f32>,
     direction_0 : vec3<f32>,
     length_0 : f32,
};

fn camera_cone_0( ray_0 : CameraRay_0,  beside_0 : CameraRay_0,  share_0 : f32) -> RayCone_0
{
    var near_0 : f32 = distance(ray_0.origin_0, beside_0.origin_0);
    var far_0 : f32 = distance(ray_0.origin_0 + ray_0.direction_0 * vec3<f32>(ray_0.length_0), beside_0.origin_0 + beside_0.direction_0 * vec3<f32>(beside_0.length_0));
    var cone_0 : RayCone_0;
    cone_0.width_0 = near_0 * share_0;
    cone_0.spread_0 = (far_0 - near_0) / max(ray_0.length_0, 9.99999997475242708e-07f) * share_0;
    return cone_0;
}

fn VectorOutputs_put_0( this_5 : ptr<function, VectorOutputs_0>,  word_1 : u32)
{
    vectorOutputs_0[(*this_5).at_1] = word_1;
    (*this_5).at_1 = (*this_5).at_1 + u32(1);
    return;
}

fn VectorOutputs_put_1( this_6 : ptr<function, VectorOutputs_0>,  value_0 : f32)
{
    VectorOutputs_put_0(&((*this_6)), (bitcast<u32>((value_0))));
    return;
}

fn bounced_cone_0( cone_1 : RayCone_0,  t_0 : f32,  pdf_0 : f32) -> RayCone_0
{
    var next_0 : RayCone_0;
    next_0.width_0 = cone_1.width_0 + cone_1.spread_0 * t_0;
    next_0.spread_0 = cone_1.spread_0 + 0.25f / sqrt(3.1415927410125732f * max(pdf_0, 9.9999997473787516e-05f));
    return next_0;
}

fn uv_step_0( step_0 : vec3<f32>,  edge1_0 : vec3<f32>,  edge2_0 : vec3<f32>,  uv_edge1_0 : vec4<f32>,  uv_edge2_0 : vec4<f32>) -> vec4<f32>
{
    var normal_0 : vec3<f32> = cross(edge1_0, edge2_0);
    var area_0 : f32 = dot(normal_0, normal_0);
    if((area_0 < 1.00000000317107685e-30f))
    {
        return vec4<f32>(0.0f);
    }
    return uv_edge1_0 * vec4<f32>((dot(normal_0, cross(step_0, edge2_0)) / area_0)) + uv_edge2_0 * vec4<f32>((dot(normal_0, cross(edge1_0, step_0)) / area_0));
}

fn VectorOutputs_put_2( this_7 : ptr<function, VectorOutputs_0>,  value_1 : vec3<f32>)
{
    VectorOutputs_put_1(&((*this_7)), value_1.x);
    VectorOutputs_put_1(&((*this_7)), value_1.y);
    VectorOutputs_put_1(&((*this_7)), value_1.z);
    return;
}

fn VectorOutputs_put_3( this_8 : ptr<function, VectorOutputs_0>,  value_2 : vec4<f32>)
{
    VectorOutputs_put_2(&((*this_8)), value_2.xyz);
    VectorOutputs_put_1(&((*this_8)), value_2.w);
    return;
}

struct UvFootprint_0
{
     across_0 : vec4<f32>,
     along_0 : vec4<f32>,
};

fn cone_footprint_0( cone_2 : RayCone_0,  t_1 : f32,  direction_1 : vec3<f32>,  edge1_1 : vec3<f32>,  edge2_1 : vec3<f32>,  uv_edge1_1 : vec4<f32>,  uv_edge2_1 : vec4<f32>) -> UvFootprint_0
{
    var width_1 : f32 = cone_2.width_0 + cone_2.spread_0 * t_1;
    var normal_1 : vec3<f32> = cross(edge1_1, edge2_1);
    var normal_2 : vec3<f32> = normal_1 * vec3<f32>((1.0f / max(length(normal_1), 9.99999968265522539e-21f)));
    var across_1 : vec3<f32> = cross(normal_2, direction_1);
    var across_2 : vec3<f32>;
    if(((dot(across_1, across_1)) < 9.99999993922529029e-09f))
    {
        across_2 = edge1_1;
    }
    else
    {
        across_2 = across_1;
    }
    var across_3 : vec3<f32> = across_2 * vec3<f32>((width_1 / max(length(across_2), 9.99999968265522539e-21f)));
    var along_1 : vec3<f32> = cross(across_3, normal_2) / vec3<f32>(max(abs(dot(normal_2, direction_1)), 0.0099999997764825821f));
    var o_0 : UvFootprint_0;
    o_0.across_0 = uv_step_0(across_3, edge1_1, edge2_1, uv_edge1_1, uv_edge2_1);
    o_0.along_0 = uv_step_0(along_1, edge1_1, edge2_1, uv_edge1_1, uv_edge2_1);
    return o_0;
}

struct ConeTaps_0
{
     first_0 : vec2<f32>,
     step_1 : vec2<f32>,
     level_0 : f32,
     count_0 : u32,
};

fn cone_taps_0( across_4 : vec2<f32>,  along_2 : vec2<f32>,  texels_0 : vec2<f32>) -> ConeTaps_0
{
    var _S2 : f32 = length(across_4 * texels_0);
    var _S3 : f32 = length(along_2 * texels_0);
    var _S4 : f32 = max(_S2, _S3);
    var _S5 : f32 = max(max(min(_S2, _S3), _S4 / 16.0f), 1.0f);
    var taps_0 : ConeTaps_0;
    taps_0.level_0 = log2(_S5);
    var _S6 : u32 = max(u32(_S4 / _S5 + 0.5f), u32(1));
    taps_0.count_0 = _S6;
    taps_0.step_1 = vec2<f32>(0.0f);
    if((_S6 > u32(1)))
    {
        var _S7 : vec2<f32>;
        if((_S2 > _S3))
        {
            _S7 = across_4;
        }
        else
        {
            _S7 = along_2;
        }
        taps_0.step_1 = _S7 / vec2<f32>(f32(taps_0.count_0));
    }
    taps_0.first_0 = taps_0.step_1 * vec2<f32>((0.5f - 0.5f * f32(taps_0.count_0)));
    return taps_0;
}

fn VectorOutputs_put_4( this_9 : ptr<function, VectorOutputs_0>,  value_3 : vec2<f32>)
{
    VectorOutputs_put_1(&((*this_9)), value_3.x);
    VectorOutputs_put_1(&((*this_9)), value_3.y);
    return;
}

@compute
@workgroup_size(1, 1, 1)
fn ray_cone_test_main(@builtin(global_invocation_id) tid_0 : vec3<u32>)
{
    var _S8 : u32 = tid_0.x;
    var inputs_1 : VectorInputs_0 = vector_inputs_0(_S8);
    var ray_1 : CameraRay_0;
    var _S9 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    ray_1.origin_0 = _S9;
    var _S10 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    ray_1.direction_0 = _S10;
    var _S11 : f32 = VectorInputs_f32_0(&(inputs_1));
    ray_1.length_0 = _S11;
    var beside_1 : CameraRay_0;
    var _S12 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    beside_1.origin_0 = _S12;
    var _S13 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    beside_1.direction_0 = _S13;
    var _S14 : f32 = VectorInputs_f32_0(&(inputs_1));
    beside_1.length_0 = _S14;
    var share_1 : f32 = VectorInputs_f32_0(&(inputs_1));
    var cone_3 : RayCone_0;
    var _S15 : f32 = VectorInputs_f32_0(&(inputs_1));
    cone_3.width_0 = _S15;
    var _S16 : f32 = VectorInputs_f32_0(&(inputs_1));
    cone_3.spread_0 = _S16;
    var t_2 : f32 = VectorInputs_f32_0(&(inputs_1));
    var pdf_1 : f32 = VectorInputs_f32_0(&(inputs_1));
    var direction_2 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var edge1_2 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var edge2_2 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var uv_edge1_2 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_1));
    var uv_edge2_2 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_1));
    var step_2 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var axis1_0 : vec2<f32> = VectorInputs_f32x2_0(&(inputs_1));
    var axis2_0 : vec2<f32> = VectorInputs_f32x2_0(&(inputs_1));
    var texels_1 : vec2<f32> = VectorInputs_f32x2_0(&(inputs_1));
    var outputs_1 : VectorOutputs_0 = vector_outputs_0(_S8);
    var camera_0 : RayCone_0 = camera_cone_0(ray_1, beside_1, share_1);
    VectorOutputs_put_1(&(outputs_1), camera_0.width_0);
    VectorOutputs_put_1(&(outputs_1), camera_0.spread_0);
    var bounced_0 : RayCone_0 = bounced_cone_0(cone_3, t_2, pdf_1);
    VectorOutputs_put_1(&(outputs_1), bounced_0.width_0);
    VectorOutputs_put_1(&(outputs_1), bounced_0.spread_0);
    VectorOutputs_put_3(&(outputs_1), uv_step_0(step_2, edge1_2, edge2_2, uv_edge1_2, uv_edge2_2));
    var footprint_0 : UvFootprint_0 = cone_footprint_0(cone_3, t_2, direction_2, edge1_2, edge2_2, uv_edge1_2, uv_edge2_2);
    VectorOutputs_put_3(&(outputs_1), footprint_0.across_0);
    VectorOutputs_put_3(&(outputs_1), footprint_0.along_0);
    var taps_1 : ConeTaps_0 = cone_taps_0(axis1_0, axis2_0, texels_1);
    VectorOutputs_put_4(&(outputs_1), taps_1.first_0);
    VectorOutputs_put_4(&(outputs_1), taps_1.step_1);
    VectorOutputs_put_1(&(outputs_1), taps_1.level_0);
    VectorOutputs_put_0(&(outputs_1), taps_1.count_0);
    return;
}

