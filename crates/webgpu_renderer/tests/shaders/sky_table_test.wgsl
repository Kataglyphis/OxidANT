@binding(0) @group(0) var<storage, read> vectorInputs_0 : array<u32>;

@binding(1) @group(0) var<storage, read_write> vectorOutputs_0 : array<u32>;

struct SkyDraw_0
{
     direction_0 : vec3<f32>,
     pdf_0 : f32,
};

struct SteppedTable_0
{
     edge_0 : u32,
     yaw_0 : f32,
};

fn SteppedTable_sky_table_edge_0( this_0 : SteppedTable_0) -> u32
{
    return this_0.edge_0;
}

fn drawn_index_0( u_0 : f32,  count_0 : u32) -> u32
{
    return min(u32(u_0 * f32(count_0)), count_0 - u32(1));
}

fn SteppedTable_share_0( this_1 : SteppedTable_0,  index_0 : u32) -> f32
{
    return 0.25f + 0.5f * f32(index_0 % u32(5));
}

fn SteppedTable_sky_table_cell_0( this_2 : SteppedTable_0,  index_1 : u32) -> vec4<f32>
{
    var other_0 : u32 = (index_1 + u32(7)) % (u32(6) * this_2.edge_0 * this_2.edge_0);
    return vec4<f32>(0.25f * f32(index_1 % u32(5)), f32(other_0), SteppedTable_share_0(this_2, index_1), SteppedTable_share_0(this_2, other_0));
}

fn cube_direction_0( face_0 : u32,  uv_0 : vec2<f32>) -> vec3<f32>
{
    var a_0 : f32 = 2.0f * uv_0.x - 1.0f;
    var b_0 : f32 = 1.0f - 2.0f * uv_0.y;
    var dir_0 : vec3<f32>;
    switch(face_0)
    {
    case u32(0):
        {
            dir_0 = vec3<f32>(1.0f, b_0, - a_0);
        }
    case u32(1):
        {
            dir_0 = vec3<f32>(-1.0f, b_0, a_0);
        }
    case u32(2):
        {
            dir_0 = vec3<f32>(a_0, 1.0f, - b_0);
        }
    case u32(3):
        {
            dir_0 = vec3<f32>(a_0, -1.0f, b_0);
        }
    case u32(4):
        {
            dir_0 = vec3<f32>(a_0, b_0, 1.0f);
        }
    default :
        {
            dir_0 = vec3<f32>(- a_0, b_0, -1.0f);
        }
    }
    return normalize(dir_0);
}

fn SteppedTable_sky_table_yaw_0( this_3 : SteppedTable_0) -> f32
{
    return this_3.yaw_0;
}

fn turn_about_up_0( dir_1 : vec3<f32>,  yaw_1 : f32) -> vec3<f32>
{
    var c_0 : f32 = cos(yaw_1);
    var s_0 : f32 = sin(yaw_1);
    var _S1 : f32 = dir_1.x;
    var _S2 : f32 = dir_1.z;
    return vec3<f32>(c_0 * _S1 + s_0 * _S2, dir_1.y, c_0 * _S2 - s_0 * _S1);
}

fn sky_cell_density_0( share_0 : f32,  uv_1 : vec2<f32>) -> f32
{
    var at_0 : vec2<f32> = vec2<f32>(2.0f) * uv_1 - vec2<f32>(1.0f);
    var squared_0 : f32 = 1.0f + dot(at_0, at_0);
    return share_0 * squared_0 * sqrt(squared_0) / 24.0f;
}

fn draw_sky_0( table_0 : SteppedTable_0,  pick_0 : vec2<f32>,  within_0 : vec2<f32>) -> SkyDraw_0
{
    var edge_1 : u32 = SteppedTable_sky_table_edge_0(table_0);
    var index_2 : u32 = drawn_index_0(pick_0.x, u32(6) * edge_1 * edge_1);
    var cell_0 : vec4<f32> = SteppedTable_sky_table_cell_0(table_0, index_2);
    var kept_0 : bool = ((pick_0.y) < (cell_0.x));
    var index_3 : u32;
    if(!kept_0)
    {
        index_3 = u32(cell_0.y);
    }
    else
    {
        index_3 = index_2;
    }
    var row_0 : u32 = index_3 / edge_1;
    var _S3 : u32 = index_3 % edge_1;
    var _S4 : f32 = f32(_S3);
    var _S5 : u32 = row_0 % edge_1;
    var uv_2 : vec2<f32> = (vec2<f32>(_S4, f32(_S5)) + within_0) / vec2<f32>(f32(edge_1));
    var o_0 : SkyDraw_0;
    var _S6 : u32 = row_0 / edge_1;
    o_0.direction_0 = turn_about_up_0(cube_direction_0(_S6, uv_2), - SteppedTable_sky_table_yaw_0(table_0));
    var _S7 : f32;
    if(kept_0)
    {
        _S7 = cell_0.z;
    }
    else
    {
        _S7 = cell_0.w;
    }
    o_0.pdf_0 = sky_cell_density_0(_S7, uv_2);
    return o_0;
}

struct CubePlace_0
{
     face_1 : u32,
     uv_3 : vec2<f32>,
};

fn cube_place_0( dir_2 : vec3<f32>) -> CubePlace_0
{
    var along_0 : vec3<f32> = abs(dir_2);
    var o_1 : CubePlace_0;
    var _S8 : f32 = along_0.x;
    var _S9 : f32 = along_0.y;
    var _S10 : bool;
    if((_S8 >= _S9))
    {
        _S10 = (_S8 >= (along_0.z));
    }
    else
    {
        _S10 = false;
    }
    var _S11 : u32;
    var _S12 : f32;
    var at_1 : vec2<f32>;
    if(_S10)
    {
        var _S13 : bool = ((dir_2.x) > 0.0f);
        if(_S13)
        {
            _S11 = u32(0);
        }
        else
        {
            _S11 = u32(1);
        }
        o_1.face_1 = _S11;
        if(_S13)
        {
            _S12 = - dir_2.z;
        }
        else
        {
            _S12 = dir_2.z;
        }
        at_1 = vec2<f32>(_S12, - dir_2.y) / vec2<f32>(_S8);
    }
    else
    {
        var _S14 : f32 = along_0.z;
        if((_S9 >= _S14))
        {
            var _S15 : bool = ((dir_2.y) > 0.0f);
            if(_S15)
            {
                _S11 = u32(2);
            }
            else
            {
                _S11 = u32(3);
            }
            o_1.face_1 = _S11;
            var _S16 : f32 = dir_2.x;
            if(_S15)
            {
                _S12 = dir_2.z;
            }
            else
            {
                _S12 = - dir_2.z;
            }
            at_1 = vec2<f32>(_S16, _S12) / vec2<f32>(_S9);
        }
        else
        {
            var _S17 : bool = ((dir_2.z) > 0.0f);
            if(_S17)
            {
                _S11 = u32(4);
            }
            else
            {
                _S11 = u32(5);
            }
            o_1.face_1 = _S11;
            if(_S17)
            {
                _S12 = dir_2.x;
            }
            else
            {
                _S12 = - dir_2.x;
            }
            at_1 = vec2<f32>(_S12, - dir_2.y) / vec2<f32>(_S14);
        }
    }
    var _S18 : vec2<f32> = vec2<f32>(0.5f);
    o_1.uv_3 = _S18 * at_1 + _S18;
    return o_1;
}

fn sky_table_pdf_0( table_1 : SteppedTable_0,  dir_3 : vec3<f32>) -> f32
{
    var edge_2 : u32 = SteppedTable_sky_table_edge_0(table_1);
    if(edge_2 == u32(0))
    {
        return 0.0f;
    }
    var place_0 : CubePlace_0 = cube_place_0(turn_about_up_0(dir_3, SteppedTable_sky_table_yaw_0(table_1)));
    var _S19 : vec2<u32> = min(vec2<u32>(place_0.uv_3 * vec2<f32>(f32(edge_2))), vec2<u32>((edge_2 - u32(1))));
    var _S20 : vec4<f32> = SteppedTable_sky_table_cell_0(table_1, (place_0.face_1 * edge_2 + _S19.y) * edge_2 + _S19.x);
    return sky_cell_density_0(_S20.z, place_0.uv_3);
}

struct VectorInputs_0
{
     at_2 : u32,
};

fn vector_inputs_0( case_index_0 : u32) -> VectorInputs_0
{
    var inputs_0 : VectorInputs_0;
    inputs_0.at_2 = u32(2) + case_index_0 * vectorInputs_0[i32(0)];
    return inputs_0;
}

fn VectorInputs_u32_0( this_4 : ptr<function, VectorInputs_0>) -> u32
{
    var word_0 : u32 = vectorInputs_0[(*this_4).at_2];
    (*this_4).at_2 = (*this_4).at_2 + u32(1);
    return word_0;
}

fn VectorInputs_f32_0( this_5 : ptr<function, VectorInputs_0>) -> f32
{
    var _S21 : u32 = VectorInputs_u32_0(&((*this_5)));
    return (bitcast<f32>((_S21)));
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
     at_3 : u32,
};

fn vector_outputs_0( case_index_1 : u32) -> VectorOutputs_0
{
    var outputs_0 : VectorOutputs_0;
    outputs_0.at_3 = case_index_1 * vectorInputs_0[i32(1)];
    return outputs_0;
}

fn VectorOutputs_put_0( this_8 : ptr<function, VectorOutputs_0>,  word_1 : u32)
{
    vectorOutputs_0[(*this_8).at_3] = word_1;
    (*this_8).at_3 = (*this_8).at_3 + u32(1);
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

fn SkyDraw_x24init_0( direction_1 : vec3<f32>,  pdf_1 : f32) -> SkyDraw_0
{
    var _S22 : SkyDraw_0;
    _S22.direction_0 = direction_1;
    _S22.pdf_0 = pdf_1;
    return _S22;
}

@compute
@workgroup_size(1, 1, 1)
fn sky_table_test_main(@builtin(global_invocation_id) tid_0 : vec3<u32>)
{
    var _S23 : u32 = tid_0.x;
    var inputs_1 : VectorInputs_0 = vector_inputs_0(_S23);
    var table_2 : SteppedTable_0;
    var _S24 : u32 = VectorInputs_u32_0(&(inputs_1));
    table_2.edge_0 = _S24;
    var _S25 : f32 = VectorInputs_f32_0(&(inputs_1));
    table_2.yaw_0 = _S25;
    var dir_4 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var face_2 : u32 = VectorInputs_u32_0(&(inputs_1));
    var uv_4 : vec2<f32> = VectorInputs_f32x2_0(&(inputs_1));
    var share_1 : f32 = VectorInputs_f32_0(&(inputs_1));
    var pick_1 : vec2<f32> = VectorInputs_f32x2_0(&(inputs_1));
    var within_1 : vec2<f32> = VectorInputs_f32x2_0(&(inputs_1));
    var outputs_1 : VectorOutputs_0 = vector_outputs_0(_S23);
    var looked_0 : vec3<f32> = cube_direction_0(face_2, uv_4);
    VectorOutputs_put_2(&(outputs_1), looked_0);
    var back_0 : CubePlace_0 = cube_place_0(looked_0);
    VectorOutputs_put_0(&(outputs_1), back_0.face_1);
    VectorOutputs_put_3(&(outputs_1), back_0.uv_3);
    var place_1 : CubePlace_0 = cube_place_0(dir_4);
    VectorOutputs_put_0(&(outputs_1), place_1.face_1);
    VectorOutputs_put_3(&(outputs_1), place_1.uv_3);
    VectorOutputs_put_1(&(outputs_1), sky_cell_density_0(share_1, uv_4));
    var _S26 : f32 = sky_table_pdf_0(table_2, dir_4);
    VectorOutputs_put_1(&(outputs_1), _S26);
    var _S27 : SkyDraw_0 = SkyDraw_x24init_0(vec3<f32>(0.0f), 0.0f);
    var drawn_0 : SkyDraw_0;
    if((_S24 > u32(0)))
    {
        var _S28 : SkyDraw_0 = draw_sky_0(table_2, pick_1, within_1);
        drawn_0 = _S28;
    }
    else
    {
        drawn_0 = _S27;
    }
    var _S29 : SkyDraw_0 = drawn_0;
    VectorOutputs_put_2(&(outputs_1), drawn_0.direction_0);
    VectorOutputs_put_1(&(outputs_1), drawn_0.pdf_0);
    var _S30 : f32;
    if(((table_2.edge_0) > u32(0)))
    {
        var _S31 : f32 = sky_table_pdf_0(table_2, _S29.direction_0);
        _S30 = _S31;
    }
    else
    {
        _S30 = 0.0f;
    }
    VectorOutputs_put_1(&(outputs_1), _S30);
    return;
}

