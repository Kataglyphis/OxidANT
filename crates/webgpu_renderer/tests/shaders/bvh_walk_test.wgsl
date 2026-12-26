@binding(0) @group(0) var<storage, read> vectorInputs_0 : array<u32>;

@binding(1) @group(0) var<storage, read_write> vectorOutputs_0 : array<u32>;

struct TraceHit_0
{
     t_0 : f32,
     instance_0 : u32,
     triangle_0 : u32,
     barycentrics_0 : vec2<f32>,
};

struct TwoStands_0
{
     empty_0 : bool,
};

struct TraceRay_0
{
     origin_0 : vec3<f32>,
     tmin_0 : f32,
     direction_0 : vec3<f32>,
     tmax_0 : f32,
     blends_0 : u32,
};

struct LevelRay_0
{
     origin_1 : vec3<f32>,
     direction_1 : vec3<f32>,
     inv_0 : vec3<f32>,
     slant_0 : vec3<f32>,
     axis_0 : u32,
};

fn trace_miss_0( tmax_1 : f32) -> TraceHit_0
{
    var hit_0 : TraceHit_0;
    hit_0.t_0 = tmax_1;
    hit_0.instance_0 = u32(4294967295);
    hit_0.triangle_0 = u32(0);
    hit_0.barycentrics_0 = vec2<f32>(0.0f, 0.0f);
    return hit_0;
}

fn TwoStands_top_root_0( this_0 : TwoStands_0) -> u32
{
    var _S1 : u32;
    if(this_0.empty_0)
    {
        _S1 = u32(4294967295);
    }
    else
    {
        _S1 = u32(0);
    }
    return _S1;
}

fn nudge_0( c_0 : f32) -> f32
{
    var _S2 : f32;
    if(((abs(c_0)) > 1.00000000317107685e-30f))
    {
        _S2 = c_0;
    }
    else
    {
        if((c_0 < 0.0f))
        {
            _S2 = -1.00000000317107685e-30f;
        }
        else
        {
            _S2 = 1.00000000317107685e-30f;
        }
    }
    return _S2;
}

fn safe_inverse_0( d_0 : vec3<f32>) -> vec3<f32>
{
    return vec3<f32>(1.0f / nudge_0(d_0.x), 1.0f / nudge_0(d_0.y), 1.0f / nudge_0(d_0.z));
}

fn longest_axis_0( d_1 : vec3<f32>) -> u32
{
    var a_0 : vec3<f32> = abs(d_1);
    var _S3 : f32 = a_0.z;
    var _S4 : f32 = a_0.x;
    var _S5 : bool;
    if((_S3 >= _S4))
    {
        _S5 = (_S3 >= (a_0.y));
    }
    else
    {
        _S5 = false;
    }
    var _S6 : u32;
    if(_S5)
    {
        _S6 = u32(2);
    }
    else
    {
        if((_S4 >= (a_0.y)))
        {
            _S6 = u32(0);
        }
        else
        {
            _S6 = u32(1);
        }
    }
    return _S6;
}

fn axis_last_0( v_0 : vec3<f32>,  axis_1 : u32) -> vec3<f32>
{
    var _S7 : vec3<f32>;
    if(axis_1 == u32(2))
    {
        _S7 = v_0;
    }
    else
    {
        if(axis_1 == u32(0))
        {
            _S7 = v_0.yzx;
        }
        else
        {
            _S7 = v_0.zxy;
        }
    }
    return _S7;
}

fn level_ray_0( origin_2 : vec3<f32>,  direction_2 : vec3<f32>) -> LevelRay_0
{
    var ray_0 : LevelRay_0;
    ray_0.origin_1 = origin_2;
    ray_0.direction_1 = direction_2;
    var _S8 : vec3<f32> = safe_inverse_0(direction_2);
    ray_0.inv_0 = _S8;
    var _S9 : u32 = longest_axis_0(direction_2);
    ray_0.axis_0 = _S9;
    var steep_0 : f32 = axis_last_0(_S8, _S9).z;
    ray_0.slant_0 = vec3<f32>(axis_last_0(direction_2, _S9).xy * vec2<f32>(steep_0), steep_0);
    return ray_0;
}

struct BvhNode_0
{
     lo_0 : vec3<f32>,
     first_0 : u32,
     hi_0 : vec3<f32>,
     count_0 : u32,
};

fn TwoStands_node_0( this_1 : TwoStands_0,  index_0 : u32,  in_mesh_0 : bool) -> BvhNode_0
{
    var found_0 : BvhNode_0;
    found_0.lo_0 = vec3<f32>(-1.0f, -1.0f, 0.0f);
    found_0.hi_0 = vec3<f32>(1.0f, 1.0f, 1.0f);
    var _S10 : bool = index_0 == u32(0);
    var _S11 : u32;
    if(_S10)
    {
        _S11 = u32(1);
    }
    else
    {
        _S11 = index_0 - u32(1);
    }
    found_0.first_0 = _S11;
    if(_S10)
    {
        _S11 = u32(0);
    }
    else
    {
        if(in_mesh_0)
        {
            _S11 = index_0;
        }
        else
        {
            _S11 = u32(1);
        }
    }
    found_0.count_0 = _S11;
    var _S12 : bool;
    if(in_mesh_0)
    {
        _S12 = index_0 == u32(1);
    }
    else
    {
        _S12 = false;
    }
    if(_S12)
    {
        found_0.hi_0[i32(2)] = 0.0f;
    }
    if(!in_mesh_0)
    {
        _S12 = index_0 != u32(1);
    }
    else
    {
        _S12 = false;
    }
    if(_S12)
    {
        var _S13 : f32;
        if(_S10)
        {
            _S13 = -1.0f;
        }
        else
        {
            _S13 = 1.0f;
        }
        found_0.lo_0 = vec3<f32>(_S13, -2.0f, -2.0f);
        if(_S10)
        {
            _S13 = 1.0f;
        }
        else
        {
            _S13 = 0.0f;
        }
        found_0.hi_0 = vec3<f32>(5.0f, 2.0f, _S13);
    }
    return found_0;
}

fn box_entry_0( node_0 : BvhNode_0,  origin_3 : vec3<f32>,  inv_1 : vec3<f32>,  tmin_1 : f32,  tmax_2 : f32) -> f32
{
    var t0_0 : vec3<f32> = (node_0.lo_0 - origin_3) * inv_1;
    var t1_0 : vec3<f32> = (node_0.hi_0 - origin_3) * inv_1;
    var _S14 : vec3<f32> = min(t0_0, t1_0);
    var _S15 : vec3<f32> = max(t0_0, t1_0);
    var _S16 : f32 = max(max(_S14.x, _S14.y), max(_S14.z, tmin_1));
    var _S17 : f32;
    if((_S16 <= (min(min(_S15.x, _S15.y), min(_S15.z, tmax_2)) * 1.0000009536743164f)))
    {
        _S17 = _S16;
    }
    else
    {
        _S17 = 3.00000000549775576e+38f;
    }
    return _S17;
}

struct BvhEntry_0
{
     origin_4 : vec3<f32>,
     direction_3 : vec3<f32>,
     root_0 : u32,
};

fn TwoStands_enter_0( this_2 : ptr<function, TwoStands_0>,  instance_1 : u32,  ray_1 : TraceRay_0) -> BvhEntry_0
{
    var entry_0 : BvhEntry_0;
    var _S18 : bool = instance_1 == u32(0);
    var _S19 : vec3<f32>;
    if(_S18)
    {
        _S19 = ray_1.origin_0;
    }
    else
    {
        _S19 = (ray_1.origin_0 - vec3<f32>(3.0f, 0.0f, -2.0f)) * vec3<f32>(0.5f);
    }
    entry_0.origin_4 = _S19;
    if(_S18)
    {
        _S19 = ray_1.direction_0;
    }
    else
    {
        _S19 = ray_1.direction_0 * vec3<f32>(0.5f);
    }
    entry_0.direction_3 = _S19;
    entry_0.root_0 = u32(0);
    return entry_0;
}

struct BvhCorners_0
{
     p0_0 : vec3<f32>,
     p1_0 : vec3<f32>,
     p2_0 : vec3<f32>,
     masked_0 : bool,
};

fn TwoStands_corners_0( this_3 : TwoStands_0,  triangle_1 : u32) -> BvhCorners_0
{
    var _S20 : bool = triangle_1 == u32(1);
    var z_0 : f32;
    if(_S20)
    {
        z_0 = 1.0f;
    }
    else
    {
        z_0 = 0.0f;
    }
    var c_1 : BvhCorners_0;
    c_1.p0_0 = vec3<f32>(-1.0f, -1.0f, z_0);
    c_1.p1_0 = vec3<f32>(1.0f, -1.0f, z_0);
    c_1.p2_0 = vec3<f32>(-1.0f, 1.0f, z_0);
    c_1.masked_0 = _S20;
    return c_1;
}

fn seen_corner_0( ray_2 : LevelRay_0,  p_0 : vec3<f32>) -> vec3<f32>
{
    var c_2 : vec3<f32> = axis_last_0(p_0 - ray_2.origin_1, ray_2.axis_0);
    var _S21 : f32 = c_2.z;
    return vec3<f32>(c_2.xy - ray_2.slant_0.xy * vec2<f32>(_S21), _S21 * ray_2.slant_0.z);
}

fn edge_side_0( a_1 : vec2<f32>,  b_0 : vec2<f32>) -> f32
{
    var _S22 : f32 = b_0.x;
    var _S23 : f32 = a_1.x;
    var turned_0 : bool;
    if((_S22 < _S23))
    {
        turned_0 = true;
    }
    else
    {
        if(_S22 == _S23)
        {
            turned_0 = ((b_0.y) < (a_1.y));
        }
        else
        {
            turned_0 = false;
        }
    }
    var first_1 : vec2<f32>;
    if(turned_0)
    {
        first_1 = b_0;
    }
    else
    {
        first_1 = a_1;
    }
    var last_0 : vec2<f32>;
    if(turned_0)
    {
        last_0 = a_1;
    }
    else
    {
        last_0 = b_0;
    }
    var area_0 : f32 = first_1.x * last_0.y - first_1.y * last_0.x;
    var area_1 : f32;
    if(area_0 == 0.0f)
    {
        area_1 = 1.00000000317107685e-30f;
    }
    else
    {
        area_1 = area_0;
    }
    if(turned_0)
    {
        area_1 = - area_1;
    }
    return area_1;
}

fn intersect_triangle_0( ray_3 : LevelRay_0,  p0_1 : vec3<f32>,  p1_1 : vec3<f32>,  p2_1 : vec3<f32>) -> vec3<f32>
{
    var a_2 : vec3<f32> = seen_corner_0(ray_3, p0_1);
    var b_1 : vec3<f32> = seen_corner_0(ray_3, p1_1);
    var c_3 : vec3<f32> = seen_corner_0(ray_3, p2_1);
    var _S24 : vec2<f32> = b_1.xy;
    var _S25 : vec2<f32> = c_3.xy;
    var _S26 : f32 = edge_side_0(_S24, _S25);
    var _S27 : vec2<f32> = a_2.xy;
    var _S28 : f32 = edge_side_0(_S25, _S27);
    var _S29 : f32 = edge_side_0(_S27, _S24);
    var w_0 : vec3<f32> = vec3<f32>(_S26, _S28, _S29);
    var inside_0 : bool;
    if(((min(_S26, min(_S28, _S29))) > 0.0f))
    {
        inside_0 = true;
    }
    else
    {
        inside_0 = ((max(_S26, max(_S28, _S29))) < 0.0f);
    }
    if(!inside_0)
    {
        return vec3<f32>(-1.0f, 0.0f, 0.0f);
    }
    var inv_2 : f32 = 1.0f / (_S26 + _S28 + _S29);
    return vec3<f32>(dot(w_0, vec3<f32>(a_2.z, b_1.z, c_3.z)) * inv_2, vec2<f32>(_S28, _S29) * vec2<f32>(inv_2));
}

fn trace_closer_0( t_1 : f32,  instance_2 : u32,  triangle_2 : u32,  best_0 : TraceHit_0) -> bool
{
    var earlier_0 : bool;
    if((instance_2 < (best_0.instance_0)))
    {
        earlier_0 = true;
    }
    else
    {
        if(instance_2 == (best_0.instance_0))
        {
            earlier_0 = (triangle_2 < (best_0.triangle_0));
        }
        else
        {
            earlier_0 = false;
        }
    }
    if((t_1 < (best_0.t_0)))
    {
        earlier_0 = true;
    }
    else
    {
        if(t_1 == (best_0.t_0))
        {
        }
        else
        {
            earlier_0 = false;
        }
    }
    return earlier_0;
}

struct BvhCandidate_0
{
     instance_3 : u32,
     triangle_3 : u32,
     barycentrics_1 : vec2<f32>,
     front_0 : bool,
};

fn BvhCandidate_x24init_0( instance_4 : u32,  triangle_4 : u32,  barycentrics_2 : vec2<f32>,  front_1 : bool) -> BvhCandidate_0
{
    var _S30 : BvhCandidate_0;
    _S30.instance_3 = instance_4;
    _S30.triangle_3 = triangle_4;
    _S30.barycentrics_1 = barycentrics_2;
    _S30.front_0 = front_1;
    return _S30;
}

fn TwoStands_lets_through_0( this_4 : TwoStands_0,  candidate_0 : BvhCandidate_0,  ray_4 : TraceRay_0) -> bool
{
    var _S31 : bool;
    if(((candidate_0.barycentrics_1.x) > 0.5f))
    {
        _S31 = true;
    }
    else
    {
        if((ray_4.blends_0) != u32(0))
        {
            _S31 = !candidate_0.front_0;
        }
        else
        {
            _S31 = false;
        }
    }
    return _S31;
}

fn walk_bvh_0( scene_0 : ptr<function, TwoStands_0>,  ray_5 : TraceRay_0,  any_hit_0 : bool) -> TraceHit_0
{
    var blas_floor_0 : u32;
    var level_0 : LevelRay_0;
    var best_1 : TraceHit_0 = trace_miss_0(ray_5.tmax_0);
    var root_1 : u32 = TwoStands_top_root_0((*scene_0));
    if(root_1 == u32(4294967295))
    {
        return best_1;
    }
    var world_0 : LevelRay_0 = level_ray_0(ray_5.origin_0, ray_5.direction_0);
    var stack_0 : array<u32, i32(96)>;
    var node_1 : BvhNode_0 = TwoStands_node_0((*scene_0), root_1, false);
    var live_0 : bool = ((box_entry_0(node_1, world_0.origin_1, world_0.inv_0, ray_5.tmin_0, best_1.t_0)) < 3.00000000549775576e+38f);
    var node_2 : BvhNode_0 = node_1;
    var blas_floor_1 : u32 = u32(4294967295);
    var level_1 : LevelRay_0 = world_0;
    var instance_5 : u32 = u32(0);
    var sp_0 : u32 = u32(0);
    loop
    {
        if(live_0)
        {
        }
        else
        {
            break;
        }
        var _S32 : BvhNode_0 = node_2;
        var _S33 : bool;
        var node_3 : BvhNode_0;
        var blas_floor_2 : u32;
        var blas_floor_3 : u32;
        var level_2 : LevelRay_0;
        if((node_2.count_0) == u32(0))
        {
            var _S34 : BvhNode_0 = node_2;
            var _S35 : bool = blas_floor_1 != u32(4294967295);
            var a_3 : BvhNode_0 = TwoStands_node_0((*scene_0), node_2.first_0, _S35);
            var _S36 : u32 = node_2.first_0 + u32(1);
            var b_2 : BvhNode_0 = TwoStands_node_0((*scene_0), _S36, _S35);
            var ta_0 : f32 = box_entry_0(a_3, level_1.origin_1, level_1.inv_0, ray_5.tmin_0, best_1.t_0);
            var tb_0 : f32 = box_entry_0(b_2, level_1.origin_1, level_1.inv_0, ray_5.tmin_0, best_1.t_0);
            var flip_0 : bool = (tb_0 < ta_0);
            var t_near_0 : f32;
            if(flip_0)
            {
                t_near_0 = tb_0;
            }
            else
            {
                t_near_0 = ta_0;
            }
            var t_far_0 : f32;
            if(flip_0)
            {
                t_far_0 = ta_0;
            }
            else
            {
                t_far_0 = tb_0;
            }
            if((t_near_0 < 3.00000000549775576e+38f))
            {
                if((t_far_0 < 3.00000000549775576e+38f))
                {
                    _S33 = (sp_0 < u32(96));
                }
                else
                {
                    _S33 = false;
                }
                if(_S33)
                {
                    var _S37 : u32 = sp_0;
                    if(flip_0)
                    {
                        blas_floor_2 = _S34.first_0;
                    }
                    else
                    {
                        blas_floor_2 = _S36;
                    }
                    stack_0[_S37] = blas_floor_2;
                    sp_0 = sp_0 + u32(1);
                }
                if(flip_0)
                {
                    node_2 = b_2;
                }
                else
                {
                    node_2 = a_3;
                }
                continue;
            }
            blas_floor_2 = blas_floor_1;
            level_2 = level_1;
            node_3 = node_2;
        }
        else
        {
            if(blas_floor_1 == u32(4294967295))
            {
                var _S38 : BvhNode_0 = node_2;
                var entry_1 : BvhEntry_0 = TwoStands_enter_0(&((*scene_0)), node_2.first_0, ray_5);
                var level_3 : LevelRay_0 = level_ray_0(entry_1.origin_4, entry_1.direction_3);
                var node_4 : BvhNode_0 = TwoStands_node_0((*scene_0), entry_1.root_0, true);
                if(((box_entry_0(node_4, level_3.origin_1, level_3.inv_0, ray_5.tmin_0, best_1.t_0)) < 3.00000000549775576e+38f))
                {
                    node_2 = node_4;
                    blas_floor_1 = sp_0;
                    level_1 = level_3;
                    instance_5 = _S38.first_0;
                    continue;
                }
                blas_floor_2 = sp_0;
                level_2 = level_3;
                node_3 = node_4;
                blas_floor_3 = _S38.first_0;
            }
            else
            {
                blas_floor_2 = u32(0);
                loop
                {
                    if((blas_floor_2 < (_S32.count_0)))
                    {
                    }
                    else
                    {
                        break;
                    }
                    var triangle_5 : u32 = node_2.first_0 + blas_floor_2;
                    var c_4 : BvhCorners_0 = TwoStands_corners_0((*scene_0), triangle_5);
                    var hit_1 : vec3<f32> = intersect_triangle_0(level_1, c_4.p0_0, c_4.p1_0, c_4.p2_0);
                    var _S39 : f32 = hit_1.x;
                    if((_S39 < (ray_5.tmin_0)))
                    {
                        _S33 = true;
                    }
                    else
                    {
                        _S33 = !trace_closer_0(_S39, instance_5, triangle_5, best_1);
                    }
                    if(_S33)
                    {
                        blas_floor_2 = blas_floor_2 + u32(1);
                        continue;
                    }
                    if(c_4.masked_0)
                    {
                        if(TwoStands_lets_through_0((*scene_0), BvhCandidate_x24init_0(instance_5, triangle_5, hit_1.yz, ((dot(cross(c_4.p1_0 - c_4.p0_0, c_4.p2_0 - c_4.p0_0), level_1.direction_1)) < 0.0f)), ray_5))
                        {
                            blas_floor_2 = blas_floor_2 + u32(1);
                            continue;
                        }
                    }
                    best_1.t_0 = _S39;
                    best_1.instance_0 = instance_5;
                    best_1.triangle_0 = triangle_5;
                    best_1.barycentrics_0 = hit_1.yz;
                    if(any_hit_0)
                    {
                        return best_1;
                    }
                    blas_floor_2 = blas_floor_2 + u32(1);
                }
                blas_floor_2 = blas_floor_1;
                level_2 = level_1;
                node_3 = node_2;
                blas_floor_3 = instance_5;
            }
            instance_5 = blas_floor_3;
        }
        blas_floor_3 = blas_floor_2;
        var level_4 : LevelRay_0 = level_2;
        var node_5 : BvhNode_0 = node_3;
        var sp_1 : u32 = sp_0;
        loop
        {
            if(sp_1 == blas_floor_3)
            {
                blas_floor_0 = u32(4294967295);
                level_0 = world_0;
            }
            else
            {
                blas_floor_0 = blas_floor_3;
                level_0 = level_4;
            }
            if(sp_1 == u32(0))
            {
                live_0 = false;
                node_2 = node_5;
                sp_0 = sp_1;
                break;
            }
            var sp_2 : u32 = sp_1 - u32(1);
            var node_6 : BvhNode_0 = TwoStands_node_0((*scene_0), stack_0[sp_2], blas_floor_0 != u32(4294967295));
            if(((box_entry_0(node_6, level_0.origin_1, level_0.inv_0, ray_5.tmin_0, best_1.t_0)) < 3.00000000549775576e+38f))
            {
                live_0 = true;
                node_2 = node_6;
                sp_0 = sp_2;
                break;
            }
            blas_floor_3 = blas_floor_0;
            level_4 = level_0;
            node_5 = node_6;
            sp_1 = sp_2;
        }
        blas_floor_1 = blas_floor_0;
        level_1 = level_0;
    }
    return best_1;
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

fn VectorInputs_u32_0( this_5 : ptr<function, VectorInputs_0>) -> u32
{
    var word_0 : u32 = vectorInputs_0[(*this_5).at_0];
    (*this_5).at_0 = (*this_5).at_0 + u32(1);
    return word_0;
}

fn VectorInputs_f32_0( this_6 : ptr<function, VectorInputs_0>) -> f32
{
    var _S40 : u32 = VectorInputs_u32_0(&((*this_6)));
    return (bitcast<f32>((_S40)));
}

fn VectorInputs_f32x3_0( this_7 : ptr<function, VectorInputs_0>) -> vec3<f32>
{
    var x_0 : f32 = VectorInputs_f32_0(&((*this_7)));
    var y_0 : f32 = VectorInputs_f32_0(&((*this_7)));
    var z_1 : f32 = VectorInputs_f32_0(&((*this_7)));
    return vec3<f32>(x_0, y_0, z_1);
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

@compute
@workgroup_size(1, 1, 1)
fn bvh_walk_test_main(@builtin(global_invocation_id) tid_0 : vec3<u32>)
{
    var _S41 : u32 = tid_0.x;
    var inputs_1 : VectorInputs_0 = vector_inputs_0(_S41);
    var ray_6 : TraceRay_0;
    var _S42 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    ray_6.origin_0 = _S42;
    var _S43 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    ray_6.direction_0 = _S43;
    var _S44 : f32 = VectorInputs_f32_0(&(inputs_1));
    ray_6.tmin_0 = _S44;
    var _S45 : f32 = VectorInputs_f32_0(&(inputs_1));
    ray_6.tmax_0 = _S45;
    var scene_1 : TwoStands_0;
    var _S46 : u32 = VectorInputs_u32_0(&(inputs_1));
    scene_1.empty_0 = _S46 != u32(0);
    var _S47 : u32 = VectorInputs_u32_0(&(inputs_1));
    ray_6.blends_0 = _S47;
    var box_0 : BvhNode_0;
    var _S48 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    box_0.lo_0 = _S48;
    var _S49 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    box_0.hi_0 = _S49;
    box_0.first_0 = u32(0);
    box_0.count_0 = u32(1);
    var p0_2 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var p1_2 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var p2_2 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var t_2 : f32 = VectorInputs_f32_0(&(inputs_1));
    var instance_6 : u32 = VectorInputs_u32_0(&(inputs_1));
    var triangle_6 : u32 = VectorInputs_u32_0(&(inputs_1));
    var _S50 : f32 = VectorInputs_f32_0(&(inputs_1));
    var best_2 : TraceHit_0 = trace_miss_0(_S50);
    var _S51 : u32 = VectorInputs_u32_0(&(inputs_1));
    best_2.instance_0 = _S51;
    var _S52 : u32 = VectorInputs_u32_0(&(inputs_1));
    best_2.triangle_0 = _S52;
    var outputs_1 : VectorOutputs_0 = vector_outputs_0(_S41);
    var inv_3 : vec3<f32> = safe_inverse_0(_S43);
    VectorOutputs_put_1(&(outputs_1), nudge_0(_S43.x));
    VectorOutputs_put_2(&(outputs_1), inv_3);
    VectorOutputs_put_1(&(outputs_1), box_entry_0(box_0, _S42, inv_3, _S44, _S45));
    var level_5 : LevelRay_0 = level_ray_0(_S42, _S43);
    VectorOutputs_put_0(&(outputs_1), longest_axis_0(_S43));
    VectorOutputs_put_2(&(outputs_1), axis_last_0(_S43, level_5.axis_0));
    VectorOutputs_put_2(&(outputs_1), level_5.slant_0);
    VectorOutputs_put_2(&(outputs_1), seen_corner_0(level_5, p0_2));
    VectorOutputs_put_1(&(outputs_1), edge_side_0(p1_2.xy, p2_2.xy));
    VectorOutputs_put_2(&(outputs_1), intersect_triangle_0(level_5, p0_2, p1_2, p2_2));
    var _S53 : u32;
    if(trace_closer_0(t_2, instance_6, triangle_6, best_2))
    {
        _S53 = u32(1);
    }
    else
    {
        _S53 = u32(0);
    }
    VectorOutputs_put_0(&(outputs_1), _S53);
    var miss_0 : TraceHit_0 = trace_miss_0(ray_6.tmax_0);
    VectorOutputs_put_1(&(outputs_1), miss_0.t_0);
    VectorOutputs_put_0(&(outputs_1), miss_0.instance_0);
    var hit_2 : TraceHit_0 = walk_bvh_0(&(scene_1), ray_6, false);
    VectorOutputs_put_1(&(outputs_1), hit_2.t_0);
    VectorOutputs_put_0(&(outputs_1), hit_2.instance_0);
    VectorOutputs_put_0(&(outputs_1), hit_2.triangle_0);
    VectorOutputs_put_3(&(outputs_1), hit_2.barycentrics_0);
    var _S54 : TraceHit_0 = walk_bvh_0(&(scene_1), ray_6, true);
    if((_S54.instance_0) != u32(4294967295))
    {
        _S53 = u32(1);
    }
    else
    {
        _S53 = u32(0);
    }
    VectorOutputs_put_0(&(outputs_1), _S53);
    return;
}

