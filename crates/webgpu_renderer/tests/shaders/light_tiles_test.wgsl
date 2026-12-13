@binding(0) @group(0) var<storage, read> vectorInputs_0 : array<u32>;

@binding(1) @group(0) var<storage, read_write> vectorOutputs_0 : array<u32>;

struct PatternGrid_0
{
     count_0 : u32,
};

struct TileLights_0
{
     count_1 : u32,
     offset_0 : u32,
     listed_0 : bool,
};

fn PatternGrid_light_0( this_0 : PatternGrid_0,  at_0 : u32) -> u32
{
    return at_0 * u32(3) + u32(1);
}

fn tile_light_index_0( grid_0 : PatternGrid_0,  lights_0 : TileLights_0,  j_0 : u32) -> u32
{
    var _S1 : u32;
    if(lights_0.listed_0)
    {
        _S1 = PatternGrid_light_0(grid_0, lights_0.offset_0 + j_0);
    }
    else
    {
        _S1 = j_0;
    }
    return _S1;
}

fn TileLights_x24init_0( count_2 : u32,  offset_1 : u32,  listed_1 : bool) -> TileLights_0
{
    var _S2 : TileLights_0;
    _S2.count_1 = count_2;
    _S2.offset_0 = offset_1;
    _S2.listed_0 = listed_1;
    return _S2;
}

fn PatternGrid_entry_0( this_1 : PatternGrid_0,  tile_0 : u32) -> vec2<u32>
{
    return vec2<u32>(this_1.count_0, tile_0 * u32(64) + u32(5));
}

fn tile_lights_0( grid_1 : PatternGrid_0,  fragCoord_0 : vec2<f32>,  tileW_0 : u32,  tileH_0 : u32,  lightCount_0 : u32) -> TileLights_0
{
    var lights_1 : TileLights_0 = TileLights_x24init_0(lightCount_0, u32(0), false);
    var _S3 : bool;
    if(tileW_0 == u32(0))
    {
        _S3 = true;
    }
    else
    {
        _S3 = tileH_0 == u32(0);
    }
    if(_S3)
    {
        return lights_1;
    }
    var entry_0 : vec2<u32> = PatternGrid_entry_0(grid_1, min(u32(fragCoord_0.y) / u32(16), tileH_0 - u32(1)) * tileW_0 + min(u32(fragCoord_0.x) / u32(16), tileW_0 - u32(1)));
    var _S4 : u32 = entry_0.x;
    if(_S4 <= u32(32))
    {
        lights_1.count_1 = _S4;
        lights_1.offset_0 = entry_0.y;
        lights_1.listed_0 = true;
    }
    return lights_1;
}

struct VectorInputs_0
{
     at_1 : u32,
};

fn vector_inputs_0( case_index_0 : u32) -> VectorInputs_0
{
    var inputs_0 : VectorInputs_0;
    inputs_0.at_1 = u32(2) + case_index_0 * vectorInputs_0[i32(0)];
    return inputs_0;
}

fn VectorInputs_u32_0( this_2 : ptr<function, VectorInputs_0>) -> u32
{
    var word_0 : u32 = vectorInputs_0[(*this_2).at_1];
    (*this_2).at_1 = (*this_2).at_1 + u32(1);
    return word_0;
}

fn VectorInputs_u32_1( this_3 : ptr<function, VectorInputs_0>) -> u32
{
    var word_1 : u32 = vectorInputs_0[(*this_3).at_1];
    (*this_3).at_1 = (*this_3).at_1 + u32(1);
    return word_1;
}

fn VectorInputs_f32_0( this_4 : ptr<function, VectorInputs_0>) -> f32
{
    var _S5 : u32 = VectorInputs_u32_1(&((*this_4)));
    return (bitcast<f32>((_S5)));
}

fn VectorInputs_f32x2_0( this_5 : ptr<function, VectorInputs_0>) -> vec2<f32>
{
    var x_0 : f32 = VectorInputs_f32_0(&((*this_5)));
    var y_0 : f32 = VectorInputs_f32_0(&((*this_5)));
    return vec2<f32>(x_0, y_0);
}

fn PatternGrid_x24init_0( count_3 : u32) -> PatternGrid_0
{
    var _S6 : PatternGrid_0;
    _S6.count_0 = count_3;
    return _S6;
}

struct VectorOutputs_0
{
     at_2 : u32,
};

fn vector_outputs_0( case_index_1 : u32) -> VectorOutputs_0
{
    var outputs_0 : VectorOutputs_0;
    outputs_0.at_2 = case_index_1 * vectorInputs_0[i32(1)];
    return outputs_0;
}

fn VectorOutputs_put_0( this_6 : ptr<function, VectorOutputs_0>,  word_2 : u32)
{
    vectorOutputs_0[(*this_6).at_2] = word_2;
    (*this_6).at_2 = (*this_6).at_2 + u32(1);
    return;
}

@compute
@workgroup_size(1, 1, 1)
fn light_tiles_test_main(@builtin(global_invocation_id) tid_0 : vec3<u32>)
{
    var _S7 : u32 = tid_0.x;
    var inputs_1 : VectorInputs_0 = vector_inputs_0(_S7);
    var frag_0 : vec2<f32> = VectorInputs_f32x2_0(&(inputs_1));
    var tileW_1 : u32 = VectorInputs_u32_0(&(inputs_1));
    var tileH_1 : u32 = VectorInputs_u32_0(&(inputs_1));
    var lightCount_1 : u32 = VectorInputs_u32_0(&(inputs_1));
    var entryCount_0 : u32 = VectorInputs_u32_0(&(inputs_1));
    var j_1 : u32 = VectorInputs_u32_0(&(inputs_1));
    var grid_2 : PatternGrid_0 = PatternGrid_x24init_0(entryCount_0);
    var tile_1 : TileLights_0 = tile_lights_0(grid_2, frag_0, tileW_1, tileH_1, lightCount_1);
    var outputs_1 : VectorOutputs_0 = vector_outputs_0(_S7);
    VectorOutputs_put_0(&(outputs_1), tile_1.count_1);
    VectorOutputs_put_0(&(outputs_1), tile_1.offset_0);
    var _S8 : u32;
    if(tile_1.listed_0)
    {
        _S8 = u32(1);
    }
    else
    {
        _S8 = u32(0);
    }
    VectorOutputs_put_0(&(outputs_1), _S8);
    VectorOutputs_put_0(&(outputs_1), tile_light_index_0(grid_2, tile_1, j_1));
    return;
}

