@binding(0) @group(0) var<storage, read> vectorInputs_0 : array<u32>;

@binding(1) @group(0) var<storage, read_write> vectorOutputs_0 : array<u32>;

struct EmitterPoint_0
{
     instance_0 : u32,
     triangle_0 : u32,
     barycentrics_0 : vec2<f32>,
     position_0 : vec3<f32>,
     normal_0 : vec3<f32>,
     density_0 : f32,
};

struct EmitterCorners_0
{
     a_0 : vec3<f32>,
     b_0 : vec3<f32>,
     c_0 : vec3<f32>,
};

struct SteppedEmitters_0
{
     instances_0 : u32,
     parts_0 : u32,
     corners_0 : EmitterCorners_0,
};

fn SteppedEmitters_emitter_instances_0( this_0 : SteppedEmitters_0) -> u32
{
    return this_0.instances_0;
}

fn drawn_index_0( u_0 : f32,  count_0 : u32) -> u32
{
    return min(u32(u_0 * f32(count_0)), count_0 - u32(1));
}

struct EmitterCell_0
{
     keep_0 : f32,
     other_0 : u32,
     chance_0 : f32,
     item_0 : u32,
};

fn EmitterCell_x24init_0( keep_1 : f32,  other_1 : u32,  chance_1 : f32,  item_1 : u32) -> EmitterCell_0
{
    var _S1 : EmitterCell_0;
    _S1.keep_0 = keep_1;
    _S1.other_0 = other_1;
    _S1.chance_0 = chance_1;
    _S1.item_0 = item_1;
    return _S1;
}

fn SteppedEmitters_emitter_instance_0( this_1 : SteppedEmitters_0,  index_0 : u32) -> EmitterCell_0
{
    var _S2 : f32 = 0.25f * f32(index_0 % u32(5));
    var _S3 : u32 = (index_0 + u32(3)) % this_1.instances_0;
    return EmitterCell_x24init_0(_S2, _S3, 0.125f * f32(index_0 % u32(4)), index_0 % u32(2) * (this_1.parts_0 + u32(1)));
}

fn SteppedEmitters_emitter_triangle_0( this_2 : SteppedEmitters_0,  index_1 : u32) -> EmitterCell_0
{
    var second_0 : u32 = this_2.parts_0 + u32(1);
    var _S4 : bool = (index_1 < second_0);
    var head_0 : u32;
    if(_S4)
    {
        head_0 = u32(0);
    }
    else
    {
        head_0 = second_0;
    }
    var count_1 : u32;
    if(_S4)
    {
        count_1 = this_2.parts_0;
    }
    else
    {
        count_1 = u32(1);
    }
    var place_0 : u32 = index_1 - head_0 - u32(1);
    var _S5 : f32 = 0.25f * f32(index_1 % u32(5));
    var _S6 : u32 = (place_0 + u32(2)) % count_1;
    var o_0 : EmitterCell_0 = EmitterCell_x24init_0(_S5, _S6, 0.0625f * f32(u32(1) + index_1 % u32(3)), u32(3) * place_0 + u32(1));
    var counts_0 : EmitterCell_0 = EmitterCell_x24init_0(0.0f, u32(0), 0.0f, count_1);
    var _S7 : EmitterCell_0;
    if(index_1 == head_0)
    {
        _S7 = counts_0;
    }
    else
    {
        _S7 = o_0;
    }
    return _S7;
}

fn triangle_point_0( u_1 : vec2<f32>) -> vec2<f32>
{
    var _S8 : f32 = u_1.y;
    var _S9 : f32 = u_1.x;
    var _S10 : vec2<f32>;
    if((_S8 > _S9))
    {
        var _S11 : f32 = 0.5f * _S9;
        _S10 = vec2<f32>(_S11, _S8 - _S11);
    }
    else
    {
        var _S12 : f32 = 0.5f * _S8;
        _S10 = vec2<f32>(_S9 - _S12, _S12);
    }
    return _S10;
}

fn SteppedEmitters_emitter_corners_0( this_3 : SteppedEmitters_0,  instance_1 : u32,  triangle_1 : u32) -> EmitterCorners_0
{
    var step_0 : vec3<f32> = vec3<f32>(0.5f * f32(triangle_1), f32(instance_1), 0.0f);
    var o_1 : EmitterCorners_0;
    o_1.a_0 = this_3.corners_0.a_0 + step_0;
    o_1.b_0 = this_3.corners_0.b_0 + step_0;
    o_1.c_0 = this_3.corners_0.c_0 + step_0;
    return o_1;
}

fn emitter_span_0( corners_1 : EmitterCorners_0) -> vec3<f32>
{
    return cross(corners_1.b_0 - corners_1.a_0, corners_1.c_0 - corners_1.a_0);
}

fn density_over_0( chance_2 : f32,  span_0 : vec3<f32>) -> f32
{
    return chance_2 / max(0.5f * length(span_0), 9.99999968265522539e-21f);
}

fn draw_emitter_0( table_0 : SteppedEmitters_0,  which_0 : vec2<f32>,  part_0 : vec2<f32>,  place_1 : vec2<f32>) -> EmitterPoint_0
{
    var o_2 : EmitterPoint_0;
    var _S13 : u32 = drawn_index_0(which_0.x, SteppedEmitters_emitter_instances_0(table_0));
    o_2.instance_0 = _S13;
    var of_instance_0 : EmitterCell_0 = SteppedEmitters_emitter_instance_0(table_0, _S13);
    var of_instance_1 : EmitterCell_0;
    if(((which_0.y) >= (of_instance_0.keep_0)))
    {
        o_2.instance_0 = of_instance_0.other_0;
        var _S14 : EmitterCell_0 = SteppedEmitters_emitter_instance_0(table_0, of_instance_0.other_0);
        of_instance_1 = _S14;
    }
    else
    {
        of_instance_1 = of_instance_0;
    }
    var first_0 : u32 = of_instance_1.item_0 + u32(1);
    var _S15 : f32 = part_0.x;
    var _S16 : EmitterCell_0 = SteppedEmitters_emitter_triangle_0(table_0, of_instance_1.item_0);
    var of_triangle_0 : EmitterCell_0 = SteppedEmitters_emitter_triangle_0(table_0, first_0 + drawn_index_0(_S15, _S16.item_0));
    var of_triangle_1 : EmitterCell_0;
    if(((part_0.y) >= (of_triangle_0.keep_0)))
    {
        var _S17 : EmitterCell_0 = SteppedEmitters_emitter_triangle_0(table_0, first_0 + of_triangle_0.other_0);
        of_triangle_1 = _S17;
    }
    else
    {
        of_triangle_1 = of_triangle_0;
    }
    o_2.triangle_0 = of_triangle_1.item_0;
    var _S18 : vec2<f32> = triangle_point_0(place_1);
    o_2.barycentrics_0 = _S18;
    var corners_2 : EmitterCorners_0 = SteppedEmitters_emitter_corners_0(table_0, o_2.instance_0, of_triangle_1.item_0);
    var _S19 : f32 = _S18.x;
    var _S20 : f32 = _S18.y;
    o_2.position_0 = corners_2.a_0 * vec3<f32>((1.0f - _S19 - _S20)) + corners_2.b_0 * vec3<f32>(_S19) + corners_2.c_0 * vec3<f32>(_S20);
    var span_1 : vec3<f32> = emitter_span_0(corners_2);
    o_2.normal_0 = span_1 / vec3<f32>(max(length(span_1), 9.99999968265522539e-21f));
    o_2.density_0 = density_over_0(of_instance_1.chance_0 * of_triangle_1.chance_0, span_1);
    return o_2;
}

fn emitter_density_0( table_1 : SteppedEmitters_0,  instance_2 : u32,  triangle_2 : u32) -> f32
{
    if((SteppedEmitters_emitter_instances_0(table_1)) == u32(0))
    {
        return 0.0f;
    }
    var of_instance_2 : EmitterCell_0 = SteppedEmitters_emitter_instance_0(table_1, instance_2);
    if(((of_instance_2.chance_0) <= 0.0f))
    {
        return 0.0f;
    }
    var _S21 : u32 = of_instance_2.item_0 + u32(1);
    var _S22 : EmitterCell_0 = SteppedEmitters_emitter_triangle_0(table_1, of_instance_2.item_0);
    var count_2 : u32 = _S22.item_0;
    var low_0 : u32 = _S21;
    loop
    {
        if((count_2 > u32(1)))
        {
        }
        else
        {
            break;
        }
        var ahead_0 : u32 = count_2 / u32(2);
        var _S23 : u32 = low_0 + ahead_0;
        var _S24 : EmitterCell_0 = SteppedEmitters_emitter_triangle_0(table_1, _S23);
        if(((_S24.item_0) <= triangle_2))
        {
            low_0 = _S23;
        }
        count_2 = count_2 - ahead_0;
    }
    var of_triangle_2 : EmitterCell_0 = SteppedEmitters_emitter_triangle_0(table_1, low_0);
    if((of_triangle_2.item_0) != triangle_2)
    {
        return 0.0f;
    }
    return density_over_0(of_instance_2.chance_0 * of_triangle_2.chance_0, emitter_span_0(SteppedEmitters_emitter_corners_0(table_1, instance_2, triangle_2)));
}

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

fn VectorInputs_u32_0( this_4 : ptr<function, VectorInputs_0>) -> u32
{
    var word_0 : u32 = vectorInputs_0[(*this_4).at_0];
    (*this_4).at_0 = (*this_4).at_0 + u32(1);
    return word_0;
}

fn VectorInputs_f32_0( this_5 : ptr<function, VectorInputs_0>) -> f32
{
    var _S25 : u32 = VectorInputs_u32_0(&((*this_5)));
    return (bitcast<f32>((_S25)));
}

fn VectorInputs_f32x3_0( this_6 : ptr<function, VectorInputs_0>) -> vec3<f32>
{
    var x_0 : f32 = VectorInputs_f32_0(&((*this_6)));
    var y_0 : f32 = VectorInputs_f32_0(&((*this_6)));
    var z_0 : f32 = VectorInputs_f32_0(&((*this_6)));
    return vec3<f32>(x_0, y_0, z_0);
}

fn VectorInputs_f32x2_0( this_7 : ptr<function, VectorInputs_0>) -> vec2<f32>
{
    var x_1 : f32 = VectorInputs_f32_0(&((*this_7)));
    var y_1 : f32 = VectorInputs_f32_0(&((*this_7)));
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

fn VectorOutputs_put_0( this_8 : ptr<function, VectorOutputs_0>,  word_1 : u32)
{
    vectorOutputs_0[(*this_8).at_1] = word_1;
    (*this_8).at_1 = (*this_8).at_1 + u32(1);
    return;
}

fn VectorOutputs_put_1( this_9 : ptr<function, VectorOutputs_0>,  value_0 : f32)
{
    VectorOutputs_put_0(&((*this_9)), (bitcast<u32>((value_0))));
    return;
}

fn VectorOutputs_put_2( this_10 : ptr<function, VectorOutputs_0>,  value_1 : vec3<f32>)
{
    VectorOutputs_put_1(&((*this_10)), value_1.x);
    VectorOutputs_put_1(&((*this_10)), value_1.y);
    VectorOutputs_put_1(&((*this_10)), value_1.z);
    return;
}

fn VectorOutputs_put_3( this_11 : ptr<function, VectorOutputs_0>,  value_2 : vec2<f32>)
{
    VectorOutputs_put_1(&((*this_11)), value_2.x);
    VectorOutputs_put_1(&((*this_11)), value_2.y);
    return;
}

fn EmitterPoint_x24init_0( instance_3 : u32,  triangle_3 : u32,  barycentrics_1 : vec2<f32>,  position_1 : vec3<f32>,  normal_1 : vec3<f32>,  density_1 : f32) -> EmitterPoint_0
{
    var _S26 : EmitterPoint_0;
    _S26.instance_0 = instance_3;
    _S26.triangle_0 = triangle_3;
    _S26.barycentrics_0 = barycentrics_1;
    _S26.position_0 = position_1;
    _S26.normal_0 = normal_1;
    _S26.density_0 = density_1;
    return _S26;
}

fn emitter_pdf_0( density_2 : f32,  normal_2 : vec3<f32>,  l_0 : vec3<f32>,  distance_0 : f32) -> f32
{
    return density_2 * distance_0 * distance_0 / max(abs(dot(normal_2, l_0)), 9.99999997475242708e-07f);
}

@compute
@workgroup_size(1, 1, 1)
fn emitters_test_main(@builtin(global_invocation_id) tid_0 : vec3<u32>)
{
    var _S27 : u32 = tid_0.x;
    var inputs_1 : VectorInputs_0 = vector_inputs_0(_S27);
    var table_2 : SteppedEmitters_0;
    var _S28 : u32 = VectorInputs_u32_0(&(inputs_1));
    table_2.instances_0 = _S28;
    var _S29 : u32 = VectorInputs_u32_0(&(inputs_1));
    table_2.parts_0 = _S29;
    var _S30 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    table_2.corners_0.a_0 = _S30;
    var _S31 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    table_2.corners_0.b_0 = _S31;
    var _S32 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    table_2.corners_0.c_0 = _S32;
    var which_1 : vec2<f32> = VectorInputs_f32x2_0(&(inputs_1));
    var part_1 : vec2<f32> = VectorInputs_f32x2_0(&(inputs_1));
    var place_2 : vec2<f32> = VectorInputs_f32x2_0(&(inputs_1));
    var instance_4 : u32 = VectorInputs_u32_0(&(inputs_1));
    var triangle_4 : u32 = VectorInputs_u32_0(&(inputs_1));
    var chance_3 : f32 = VectorInputs_f32_0(&(inputs_1));
    var l_1 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var distance_1 : f32 = VectorInputs_f32_0(&(inputs_1));
    var outputs_1 : VectorOutputs_0 = vector_outputs_0(_S27);
    var span_2 : vec3<f32> = emitter_span_0(table_2.corners_0);
    VectorOutputs_put_2(&(outputs_1), span_2);
    VectorOutputs_put_1(&(outputs_1), density_over_0(chance_3, span_2));
    VectorOutputs_put_3(&(outputs_1), triangle_point_0(place_2));
    var _S33 : f32 = emitter_density_0(table_2, instance_4, triangle_4);
    VectorOutputs_put_1(&(outputs_1), _S33);
    var _S34 : vec3<f32> = vec3<f32>(0.0f);
    var _S35 : EmitterPoint_0 = EmitterPoint_x24init_0(u32(0), u32(0), vec2<f32>(0.0f), _S34, _S34, 0.0f);
    var drawn_0 : EmitterPoint_0;
    if((_S28 > u32(0)))
    {
        var _S36 : EmitterPoint_0 = draw_emitter_0(table_2, which_1, part_1, place_2);
        drawn_0 = _S36;
    }
    else
    {
        drawn_0 = _S35;
    }
    VectorOutputs_put_0(&(outputs_1), drawn_0.instance_0);
    VectorOutputs_put_0(&(outputs_1), drawn_0.triangle_0);
    VectorOutputs_put_3(&(outputs_1), drawn_0.barycentrics_0);
    VectorOutputs_put_2(&(outputs_1), drawn_0.position_0);
    VectorOutputs_put_2(&(outputs_1), drawn_0.normal_0);
    VectorOutputs_put_1(&(outputs_1), drawn_0.density_0);
    var _S37 : f32 = emitter_density_0(table_2, drawn_0.instance_0, drawn_0.triangle_0);
    VectorOutputs_put_1(&(outputs_1), _S37);
    VectorOutputs_put_1(&(outputs_1), emitter_pdf_0(drawn_0.density_0, drawn_0.normal_0, l_1, distance_1));
    return;
}

