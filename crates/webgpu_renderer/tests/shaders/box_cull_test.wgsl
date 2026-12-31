@binding(0) @group(0) var<storage, read> vectorInputs_0 : array<u32>;

@binding(1) @group(0) var<storage, read_write> vectorOutputs_0 : array<u32>;

fn firstbithigh_0( value_0 : u32) -> u32
{
    var _S1 : u32 = firstLeadingBit(value_0);
    return _S1;
}

const UNIT_CORNERS_0 : array<vec3<f32>, i32(8)> = array<vec3<f32>, i32(8)>( vec3<f32>(0.0f, 0.0f, 0.0f), vec3<f32>(1.0f, 0.0f, 0.0f), vec3<f32>(0.0f, 1.0f, 0.0f), vec3<f32>(1.0f, 1.0f, 0.0f), vec3<f32>(0.0f, 0.0f, 1.0f), vec3<f32>(1.0f, 0.0f, 1.0f), vec3<f32>(0.0f, 1.0f, 1.0f), vec3<f32>(1.0f, 1.0f, 1.0f) );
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
    var _S2 : u32 = VectorInputs_u32_0(&((*this_1)));
    return (bitcast<f32>((_S2)));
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

fn top_row_clip_y_0() -> f32
{
    return 1.0f;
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

fn box_known_0( lo_0 : vec3<f32>,  hi_0 : vec3<f32>) -> bool
{
    return (all(((lo_0 <= hi_0))));
}

fn VectorOutputs_put_0( this_4 : ptr<function, VectorOutputs_0>,  word_1 : u32)
{
    vectorOutputs_0[(*this_4).at_1] = word_1;
    (*this_4).at_1 = (*this_4).at_1 + u32(1);
    return;
}

fn box_outside_plane_0( plane_0 : vec4<f32>,  lo_1 : vec3<f32>,  hi_1 : vec3<f32>) -> bool
{
    var _S3 : vec3<f32> = plane_0.xyz;
    if(((dot(_S3, _S3)) < 1.00000001686238353e-16f))
    {
        return false;
    }
    var _S4 : f32;
    if(((plane_0.x) >= 0.0f))
    {
        _S4 = hi_1.x;
    }
    else
    {
        _S4 = lo_1.x;
    }
    var _S5 : f32;
    if(((plane_0.y) >= 0.0f))
    {
        _S5 = hi_1.y;
    }
    else
    {
        _S5 = lo_1.y;
    }
    var _S6 : f32;
    if(((plane_0.z) >= 0.0f))
    {
        _S6 = hi_1.z;
    }
    else
    {
        _S6 = lo_1.z;
    }
    return ((dot(_S3, vec3<f32>(_S4, _S5, _S6)) + plane_0.w) < -9.9999997473787516e-05f);
}

fn hi_z_size_0( depth_size_0 : vec2<u32>,  level_0 : u32) -> vec2<u32>
{
    return max((depth_size_0 >> (vec2<u32>((level_0 + u32(1))))), vec2<u32>(u32(1), u32(1)));
}

fn hi_z_texel_0( pixel_0 : vec2<u32>,  depth_size_1 : vec2<u32>,  level_1 : u32) -> vec2<u32>
{
    return min((pixel_0 >> (vec2<u32>((level_1 + u32(1))))), hi_z_size_0(depth_size_1, level_1) - vec2<u32>(u32(1), u32(1)));
}

fn hi_z_last_source_0( texel_0 : vec2<u32>,  size_0 : vec2<u32>,  source_size_0 : vec2<u32>) -> vec2<u32>
{
    const _S7 : vec2<u32> = vec2<u32>(u32(1), u32(1));
    var last_0 : vec2<u32> = source_size_0 - _S7;
    var _S8 : vec2<u32> = min(texel_0 * vec2<u32>(u32(2)) + _S7, last_0);
    var _S9 : u32;
    if(((texel_0.x + u32(1)) >= (size_0.x)))
    {
        _S9 = last_0.x;
    }
    else
    {
        _S9 = _S8.x;
    }
    var _S10 : u32;
    if(((texel_0.y + u32(1)) >= (size_0.y)))
    {
        _S10 = last_0.y;
    }
    else
    {
        _S10 = _S8.y;
    }
    return vec2<u32>(_S9, _S10);
}

fn fullscreen_ndc_to_uv_0( ndc_0 : vec2<f32>) -> vec2<f32>
{
    return vec2<f32>(ndc_0.x * 0.5f + 0.5f, 0.5f - ndc_0.y * 0.5f);
}

struct HiZFootprint_0
{
     lo_2 : vec2<u32>,
     hi_2 : vec2<u32>,
     nearest_0 : f32,
     bounded_0 : bool,
};

fn hi_z_footprint_0( view_proj_0 : mat4x4<f32>,  lo_3 : vec3<f32>,  hi_3 : vec3<f32>,  depth_size_2 : vec2<u32>) -> HiZFootprint_0
{
    const _S11 : vec2<f32> = vec2<f32>(1.0f, 1.0f);
    const _S12 : vec2<f32> = vec2<f32>(0.0f, 0.0f);
    var bounded_1 : bool = box_known_0(lo_3, hi_3);
    var uv_lo_0 : vec2<f32> = _S11;
    var uv_hi_0 : vec2<f32> = _S12;
    var nearest_1 : f32 = 0.0f;
    var i_0 : u32 = u32(0);
    loop
    {
        if((i_0 < u32(8)))
        {
        }
        else
        {
            break;
        }
        var clip_0 : vec4<f32> = (((vec4<f32>(mix(lo_3, hi_3, UNIT_CORNERS_0[i_0]), 1.0f)) * (view_proj_0)));
        if(bounded_1)
        {
            bounded_1 = ((clip_0.w) > 0.0f);
        }
        else
        {
            bounded_1 = false;
        }
        var _S13 : f32 = max(clip_0.w, 9.99999968265522539e-21f);
        var uv_0 : vec2<f32> = clamp(fullscreen_ndc_to_uv_0(clip_0.xy / vec2<f32>(_S13)), _S12, _S11);
        var _S14 : vec2<f32> = min(uv_lo_0, uv_0);
        var _S15 : vec2<f32> = max(uv_hi_0, uv_0);
        var _S16 : f32 = max(nearest_1, clip_0.z / _S13);
        var i_1 : u32 = i_0 + u32(1);
        uv_lo_0 = _S14;
        uv_hi_0 = _S15;
        nearest_1 = _S16;
        i_0 = i_1;
    }
    var last_1 : vec2<u32> = depth_size_2 - vec2<u32>(u32(1), u32(1));
    var _S17 : vec2<f32> = vec2<f32>(depth_size_2);
    var footprint_0 : HiZFootprint_0;
    var _S18 : vec2<u32>;
    if(bounded_1)
    {
        _S18 = min(vec2<u32>(uv_lo_0 * _S17), last_1);
    }
    else
    {
        _S18 = vec2<u32>(u32(0), u32(0));
    }
    footprint_0.lo_2 = _S18;
    if(bounded_1)
    {
        _S18 = min(vec2<u32>(uv_hi_0 * _S17), last_1);
    }
    else
    {
        _S18 = last_1;
    }
    footprint_0.hi_2 = _S18;
    if(bounded_1)
    {
    }
    else
    {
        nearest_1 = 1.0f;
    }
    footprint_0.nearest_0 = nearest_1;
    footprint_0.bounded_0 = bounded_1;
    return footprint_0;
}

fn VectorOutputs_put_1( this_5 : ptr<function, VectorOutputs_0>,  value_1 : f32)
{
    VectorOutputs_put_0(&((*this_5)), (bitcast<u32>((value_1))));
    return;
}

fn hi_z_level_0( footprint_1 : HiZFootprint_0,  levels_0 : u32) -> u32
{
    var span_0 : vec2<u32> = footprint_1.hi_2 - footprint_1.lo_2;
    var _S19 : u32 = max(span_0.x, span_0.y);
    var level_2 : u32;
    if((_S19 < u32(2)))
    {
        level_2 = u32(0);
    }
    else
    {
        level_2 = firstbithigh_0(_S19);
    }
    return min(level_2, levels_0 - u32(1));
}

fn hi_z_hides_0( footprint_2 : HiZFootprint_0,  farthest_0 : vec4<f32>) -> bool
{
    var _S20 : f32 = min(min(farthest_0.x, farthest_0.y), min(farthest_0.z, farthest_0.w));
    var _S21 : bool;
    if(footprint_2.bounded_0)
    {
        _S21 = ((footprint_2.nearest_0 * 1.0000100135803223f) < _S20);
    }
    else
    {
        _S21 = false;
    }
    return _S21;
}

@compute
@workgroup_size(1, 1, 1)
fn box_cull_test_main(@builtin(global_invocation_id) tid_0 : vec3<u32>)
{
    var _S22 : u32 = tid_0.x;
    var inputs_1 : VectorInputs_0 = vector_inputs_0(_S22);
    var row0_0 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_1));
    var _S23 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_1));
    var row1_0 : vec4<f32> = _S23 * vec4<f32>(- top_row_clip_y_0());
    var row2_0 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_1));
    var row3_0 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_1));
    var lo_4 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var hi_4 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var plane_1 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_1));
    var depth_width_0 : u32 = VectorInputs_u32_0(&(inputs_1));
    var depth_height_0 : u32 = VectorInputs_u32_0(&(inputs_1));
    var levels_1 : u32 = VectorInputs_u32_0(&(inputs_1));
    var pixel_x_0 : u32 = VectorInputs_u32_0(&(inputs_1));
    var pixel_y_0 : u32 = VectorInputs_u32_0(&(inputs_1));
    var level_3 : u32 = VectorInputs_u32_0(&(inputs_1));
    var farthest_1 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_1));
    var depth_size_3 : vec2<u32> = vec2<u32>(depth_width_0, depth_height_0);
    var outputs_1 : VectorOutputs_0 = vector_outputs_0(_S22);
    var _S24 : u32;
    if(box_known_0(lo_4, hi_4))
    {
        _S24 = u32(1);
    }
    else
    {
        _S24 = u32(0);
    }
    VectorOutputs_put_0(&(outputs_1), _S24);
    if(box_outside_plane_0(plane_1, lo_4, hi_4))
    {
        _S24 = u32(1);
    }
    else
    {
        _S24 = u32(0);
    }
    VectorOutputs_put_0(&(outputs_1), _S24);
    var size_1 : vec2<u32> = hi_z_size_0(depth_size_3, level_3);
    VectorOutputs_put_0(&(outputs_1), size_1.x);
    VectorOutputs_put_0(&(outputs_1), size_1.y);
    var texel_1 : vec2<u32> = hi_z_texel_0(vec2<u32>(pixel_x_0, pixel_y_0), depth_size_3, level_3);
    VectorOutputs_put_0(&(outputs_1), texel_1.x);
    VectorOutputs_put_0(&(outputs_1), texel_1.y);
    var source_size_1 : vec2<u32>;
    if(level_3 == u32(0))
    {
        source_size_1 = depth_size_3;
    }
    else
    {
        source_size_1 = hi_z_size_0(depth_size_3, level_3 - u32(1));
    }
    var last_source_0 : vec2<u32> = hi_z_last_source_0(texel_1, size_1, source_size_1);
    VectorOutputs_put_0(&(outputs_1), last_source_0.x);
    VectorOutputs_put_0(&(outputs_1), last_source_0.y);
    var footprint_3 : HiZFootprint_0 = hi_z_footprint_0(mat4x4<f32>(row0_0, row1_0, row2_0, row3_0), lo_4, hi_4, depth_size_3);
    VectorOutputs_put_0(&(outputs_1), footprint_3.lo_2.x);
    VectorOutputs_put_0(&(outputs_1), footprint_3.lo_2.y);
    VectorOutputs_put_0(&(outputs_1), footprint_3.hi_2.x);
    VectorOutputs_put_0(&(outputs_1), footprint_3.hi_2.y);
    VectorOutputs_put_1(&(outputs_1), footprint_3.nearest_0);
    if(footprint_3.bounded_0)
    {
        _S24 = u32(1);
    }
    else
    {
        _S24 = u32(0);
    }
    VectorOutputs_put_0(&(outputs_1), _S24);
    VectorOutputs_put_0(&(outputs_1), hi_z_level_0(footprint_3, levels_1));
    if(hi_z_hides_0(footprint_3, farthest_1))
    {
        _S24 = u32(1);
    }
    else
    {
        _S24 = u32(0);
    }
    VectorOutputs_put_0(&(outputs_1), _S24);
    return;
}

