struct TraceDebugParams_std140_0
{
    @align(16) ray_count_0 : u32,
    @align(4) pad0_0 : u32,
    @align(8) pad1_0 : u32,
    @align(4) pad2_0 : u32,
};

@binding(0) @group(0) var<uniform> debugParams_0 : TraceDebugParams_std140_0;
@binding(1) @group(0) var<storage, read> debugRays_0 : array<vec4<f32>>;

@binding(2) @group(0) var<storage, read_write> debugHits_0 : array<vec4<f32>>;

@binding(1) @group(1) var<storage, read> tracerTriangles_0 : array<vec4<u32>>;

struct TraceSceneInfo_std140_0
{
    @align(16) tlas_root_0 : u32,
    @align(4) instance_base_0 : u32,
    @align(8) material_base_0 : u32,
    @align(4) instance_count_0 : u32,
    @align(16) material_count_0 : u32,
    @align(4) srgb_layer_size_0 : u32,
    @align(8) linear_layer_size_0 : u32,
    @align(4) emitter_base_0 : u32,
};

@binding(4) @group(1) var<uniform> tracerInfo_0 : TraceSceneInfo_std140_0;
@binding(0) @group(1) var<storage, read> tracerRecords_0 : array<vec4<f32>>;

@binding(2) @group(1) var<storage, read> tracerPositions_0 : array<vec4<f32>>;

@binding(3) @group(1) var<storage, read> tracerVertices_0 : array<vec4<u32>>;

@binding(10) @group(1) var<storage, read> tracerVertexExtras_0 : array<vec4<u32>>;

@binding(5) @group(1) var tracerSrgbLayers_0 : texture_2d_array<f32>;

@binding(8) @group(1) var tracerNearestSampler_0 : sampler;

@binding(7) @group(1) var tracerLinearSampler_0 : sampler;

@binding(6) @group(1) var tracerLinearLayers_0 : texture_2d_array<f32>;

@binding(9) @group(1) var<storage, read> tracerNodeMax_0 : array<vec4<f32>>;

struct TraceHit_0
{
     t_0 : f32,
     instance_0 : u32,
     triangle_0 : u32,
     barycentrics_0 : vec2<f32>,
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

fn TracerBvh_top_root_0() -> u32
{
    var _S1 : u32;
    if((tracerInfo_0.instance_count_0) == u32(0))
    {
        _S1 = u32(4294967295);
    }
    else
    {
        _S1 = tracerInfo_0.tlas_root_0;
    }
    return _S1;
}

fn CountingBvh_top_root_0() -> u32
{
    return TracerBvh_top_root_0();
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

fn load_node_0( index_0 : u32) -> BvhNode_0
{
    var a_1 : vec4<f32> = tracerRecords_0[index_0];
    var b_0 : vec4<f32> = tracerNodeMax_0[index_0];
    var node_0 : BvhNode_0;
    node_0.lo_0 = a_1.xyz;
    node_0.first_0 = (bitcast<u32>((a_1.w)));
    node_0.hi_0 = b_0.xyz;
    node_0.count_0 = (bitcast<u32>((b_0.w)));
    return node_0;
}

fn TracerBvh_node_0( index_1 : u32,  in_mesh_0 : bool) -> BvhNode_0
{
    return load_node_0(index_1);
}

fn CountingBvh_node_0( index_2 : u32,  in_mesh_1 : bool) -> BvhNode_0
{
    return TracerBvh_node_0(index_2, in_mesh_1);
}

fn box_entry_0( node_1 : BvhNode_0,  origin_3 : vec3<f32>,  inv_1 : vec3<f32>,  tmin_1 : f32,  tmax_2 : f32) -> f32
{
    var t0_0 : vec3<f32> = (node_1.lo_0 - origin_3) * inv_1;
    var t1_0 : vec3<f32> = (node_1.hi_0 - origin_3) * inv_1;
    var _S10 : vec3<f32> = min(t0_0, t1_0);
    var _S11 : vec3<f32> = max(t0_0, t1_0);
    var _S12 : f32 = max(max(_S10.x, _S10.y), max(_S10.z, tmin_1));
    var _S13 : f32;
    if((_S12 <= (min(min(_S11.x, _S11.y), min(_S11.z, tmax_2)) * 1.0000009536743164f)))
    {
        _S13 = _S12;
    }
    else
    {
        _S13 = 3.00000000549775576e+38f;
    }
    return _S13;
}

struct BvhEntry_0
{
     origin_4 : vec3<f32>,
     direction_3 : vec3<f32>,
     root_0 : u32,
};

struct TraceInstance_0
{
     world_to_object_0 : array<vec4<f32>, i32(3)>,
     object_to_world_0 : array<vec4<f32>, i32(3)>,
     blas_root_0 : u32,
     flags_0 : u32,
     primitive_0 : u32,
     mesh_0 : u32,
};

fn load_instance_0( index_3 : u32) -> TraceInstance_0
{
    var base_0 : u32 = tracerInfo_0.instance_base_0 + index_3 * u32(8);
    var inst_0 : TraceInstance_0;
    inst_0.world_to_object_0[i32(0)] = tracerRecords_0[base_0];
    inst_0.world_to_object_0[i32(1)] = tracerRecords_0[base_0 + u32(1)];
    inst_0.world_to_object_0[i32(2)] = tracerRecords_0[base_0 + u32(2)];
    inst_0.object_to_world_0[i32(0)] = tracerRecords_0[base_0 + u32(3)];
    inst_0.object_to_world_0[i32(1)] = tracerRecords_0[base_0 + u32(4)];
    inst_0.object_to_world_0[i32(2)] = tracerRecords_0[base_0 + u32(5)];
    var tail_0 : vec4<u32> = (bitcast<vec4<u32>>((tracerRecords_0[base_0 + u32(6)])));
    inst_0.blas_root_0 = tail_0.x;
    inst_0.flags_0 = tail_0.y;
    inst_0.primitive_0 = tail_0.z;
    inst_0.mesh_0 = tail_0.w;
    return inst_0;
}

fn transform_point_0( rows_0 : array<vec4<f32>, i32(3)>,  p_0 : vec3<f32>) -> vec3<f32>
{
    var h_0 : vec4<f32> = vec4<f32>(p_0, 1.0f);
    return vec3<f32>(dot(rows_0[i32(0)], h_0), dot(rows_0[i32(1)], h_0), dot(rows_0[i32(2)], h_0));
}

fn transform_vector_0( rows_1 : array<vec4<f32>, i32(3)>,  v_1 : vec3<f32>) -> vec3<f32>
{
    return vec3<f32>(dot(rows_1[i32(0)].xyz, v_1), dot(rows_1[i32(1)].xyz, v_1), dot(rows_1[i32(2)].xyz, v_1));
}

fn TracerBvh_enter_0( instance_1 : u32,  ray_1 : TraceRay_0) -> BvhEntry_0
{
    var inst_1 : TraceInstance_0 = load_instance_0(instance_1);
    var entry_0 : BvhEntry_0;
    entry_0.origin_4 = transform_point_0(inst_1.world_to_object_0, ray_1.origin_0);
    entry_0.direction_3 = transform_vector_0(inst_1.world_to_object_0, ray_1.direction_0);
    entry_0.root_0 = inst_1.blas_root_0;
    return entry_0;
}

fn CountingBvh_enter_0( instance_2 : u32,  ray_2 : TraceRay_0) -> BvhEntry_0
{
    return TracerBvh_enter_0(instance_2, ray_2);
}

struct BvhCorners_0
{
     p0_0 : vec3<f32>,
     p1_0 : vec3<f32>,
     p2_0 : vec3<f32>,
     masked_0 : bool,
};

fn trace_position_0( vertex_0 : u32) -> vec3<f32>
{
    return tracerPositions_0[vertex_0].xyz;
}

fn TracerBvh_corners_0( triangle_1 : u32) -> BvhCorners_0
{
    var tri_0 : vec4<u32> = tracerTriangles_0[triangle_1];
    var c_1 : BvhCorners_0;
    c_1.p0_0 = trace_position_0(tri_0.x);
    c_1.p1_0 = trace_position_0(tri_0.y);
    c_1.p2_0 = trace_position_0(tri_0.z);
    c_1.masked_0 = (((tri_0.w) & (u32(2147483648)))) != u32(0);
    return c_1;
}

fn CountingBvh_corners_0( triangle_2 : u32) -> BvhCorners_0
{
    var c_2 : BvhCorners_0 = TracerBvh_corners_0(triangle_2);
    c_2.masked_0 = true;
    return c_2;
}

fn seen_corner_0( ray_3 : LevelRay_0,  p_1 : vec3<f32>) -> vec3<f32>
{
    var c_3 : vec3<f32> = axis_last_0(p_1 - ray_3.origin_1, ray_3.axis_0);
    var _S14 : f32 = c_3.z;
    return vec3<f32>(c_3.xy - ray_3.slant_0.xy * vec2<f32>(_S14), _S14 * ray_3.slant_0.z);
}

fn edge_side_0( a_2 : vec2<f32>,  b_1 : vec2<f32>) -> f32
{
    var _S15 : f32 = b_1.x;
    var _S16 : f32 = a_2.x;
    var turned_0 : bool;
    if((_S15 < _S16))
    {
        turned_0 = true;
    }
    else
    {
        if(_S15 == _S16)
        {
            turned_0 = ((b_1.y) < (a_2.y));
        }
        else
        {
            turned_0 = false;
        }
    }
    var first_1 : vec2<f32>;
    if(turned_0)
    {
        first_1 = b_1;
    }
    else
    {
        first_1 = a_2;
    }
    var last_0 : vec2<f32>;
    if(turned_0)
    {
        last_0 = a_2;
    }
    else
    {
        last_0 = b_1;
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

fn intersect_triangle_0( ray_4 : LevelRay_0,  p0_1 : vec3<f32>,  p1_1 : vec3<f32>,  p2_1 : vec3<f32>) -> vec3<f32>
{
    var a_3 : vec3<f32> = seen_corner_0(ray_4, p0_1);
    var b_2 : vec3<f32> = seen_corner_0(ray_4, p1_1);
    var c_4 : vec3<f32> = seen_corner_0(ray_4, p2_1);
    var _S17 : vec2<f32> = b_2.xy;
    var _S18 : vec2<f32> = c_4.xy;
    var _S19 : f32 = edge_side_0(_S17, _S18);
    var _S20 : vec2<f32> = a_3.xy;
    var _S21 : f32 = edge_side_0(_S18, _S20);
    var _S22 : f32 = edge_side_0(_S20, _S17);
    var w_0 : vec3<f32> = vec3<f32>(_S19, _S21, _S22);
    var inside_0 : bool;
    if(((min(_S19, min(_S21, _S22))) > 0.0f))
    {
        inside_0 = true;
    }
    else
    {
        inside_0 = ((max(_S19, max(_S21, _S22))) < 0.0f);
    }
    if(!inside_0)
    {
        return vec3<f32>(-1.0f, 0.0f, 0.0f);
    }
    var inv_2 : f32 = 1.0f / (_S19 + _S21 + _S22);
    return vec3<f32>(dot(w_0, vec3<f32>(a_3.z, b_2.z, c_4.z)) * inv_2, vec2<f32>(_S21, _S22) * vec2<f32>(inv_2));
}

fn trace_closer_0( t_1 : f32,  instance_3 : u32,  triangle_3 : u32,  best_0 : TraceHit_0) -> bool
{
    var earlier_0 : bool;
    if((instance_3 < (best_0.instance_0)))
    {
        earlier_0 = true;
    }
    else
    {
        if(instance_3 == (best_0.instance_0))
        {
            earlier_0 = (triangle_3 < (best_0.triangle_0));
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
     instance_4 : u32,
     triangle_4 : u32,
     barycentrics_1 : vec2<f32>,
     front_0 : bool,
};

fn BvhCandidate_x24init_0( instance_5 : u32,  triangle_5 : u32,  barycentrics_2 : vec2<f32>,  front_1 : bool) -> BvhCandidate_0
{
    var _S23 : BvhCandidate_0;
    _S23.instance_4 = instance_5;
    _S23.triangle_4 = triangle_5;
    _S23.barycentrics_1 = barycentrics_2;
    _S23.front_0 = front_1;
    return _S23;
}

var<private> surfacesMet_0 : u32;

fn CountingBvh_lets_through_0( candidate_0 : BvhCandidate_0,  ray_5 : TraceRay_0) -> bool
{
    surfacesMet_0 = surfacesMet_0 + u32(1);
    return true;
}

fn walk_bvh_0( ray_6 : TraceRay_0,  any_hit_0 : bool) -> TraceHit_0
{
    var blas_floor_0 : u32;
    var level_0 : LevelRay_0;
    var best_1 : TraceHit_0 = trace_miss_0(ray_6.tmax_0);
    var _S24 : u32 = CountingBvh_top_root_0();
    if(_S24 == u32(4294967295))
    {
        return best_1;
    }
    var world_0 : LevelRay_0 = level_ray_0(ray_6.origin_0, ray_6.direction_0);
    var stack_0 : array<u32, i32(96)>;
    var _S25 : BvhNode_0 = CountingBvh_node_0(_S24, false);
    var live_0 : bool = ((box_entry_0(_S25, world_0.origin_1, world_0.inv_0, ray_6.tmin_0, best_1.t_0)) < 3.00000000549775576e+38f);
    var node_2 : BvhNode_0 = _S25;
    var blas_floor_1 : u32 = u32(4294967295);
    var level_1 : LevelRay_0 = world_0;
    var instance_6 : u32 = u32(0);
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
        var _S26 : BvhNode_0 = node_2;
        var _S27 : bool;
        var node_3 : BvhNode_0;
        var blas_floor_2 : u32;
        var blas_floor_3 : u32;
        var level_2 : LevelRay_0;
        if((node_2.count_0) == u32(0))
        {
            var _S28 : BvhNode_0 = node_2;
            var _S29 : bool = blas_floor_1 != u32(4294967295);
            var _S30 : BvhNode_0 = CountingBvh_node_0(node_2.first_0, _S29);
            var _S31 : u32 = node_2.first_0 + u32(1);
            var _S32 : BvhNode_0 = CountingBvh_node_0(_S31, _S29);
            var ta_0 : f32 = box_entry_0(_S30, level_1.origin_1, level_1.inv_0, ray_6.tmin_0, best_1.t_0);
            var tb_0 : f32 = box_entry_0(_S32, level_1.origin_1, level_1.inv_0, ray_6.tmin_0, best_1.t_0);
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
                    _S27 = (sp_0 < u32(96));
                }
                else
                {
                    _S27 = false;
                }
                if(_S27)
                {
                    var _S33 : u32 = sp_0;
                    if(flip_0)
                    {
                        blas_floor_2 = _S28.first_0;
                    }
                    else
                    {
                        blas_floor_2 = _S31;
                    }
                    stack_0[_S33] = blas_floor_2;
                    sp_0 = sp_0 + u32(1);
                }
                if(flip_0)
                {
                    node_2 = _S32;
                }
                else
                {
                    node_2 = _S30;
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
                var _S34 : BvhNode_0 = node_2;
                var _S35 : BvhEntry_0 = CountingBvh_enter_0(node_2.first_0, ray_6);
                var level_3 : LevelRay_0 = level_ray_0(_S35.origin_4, _S35.direction_3);
                var _S36 : BvhNode_0 = CountingBvh_node_0(_S35.root_0, true);
                if(((box_entry_0(_S36, level_3.origin_1, level_3.inv_0, ray_6.tmin_0, best_1.t_0)) < 3.00000000549775576e+38f))
                {
                    node_2 = _S36;
                    blas_floor_1 = sp_0;
                    level_1 = level_3;
                    instance_6 = _S34.first_0;
                    continue;
                }
                blas_floor_2 = sp_0;
                level_2 = level_3;
                node_3 = _S36;
                blas_floor_3 = _S34.first_0;
            }
            else
            {
                blas_floor_2 = u32(0);
                loop
                {
                    if((blas_floor_2 < (_S26.count_0)))
                    {
                    }
                    else
                    {
                        break;
                    }
                    var triangle_6 : u32 = node_2.first_0 + blas_floor_2;
                    var _S37 : BvhCorners_0 = CountingBvh_corners_0(triangle_6);
                    var hit_1 : vec3<f32> = intersect_triangle_0(level_1, _S37.p0_0, _S37.p1_0, _S37.p2_0);
                    var _S38 : f32 = hit_1.x;
                    if((_S38 < (ray_6.tmin_0)))
                    {
                        _S27 = true;
                    }
                    else
                    {
                        _S27 = !trace_closer_0(_S38, instance_6, triangle_6, best_1);
                    }
                    if(_S27)
                    {
                        blas_floor_2 = blas_floor_2 + u32(1);
                        continue;
                    }
                    if(_S37.masked_0)
                    {
                        var _S39 : bool = CountingBvh_lets_through_0(BvhCandidate_x24init_0(instance_6, triangle_6, hit_1.yz, ((dot(cross(_S37.p1_0 - _S37.p0_0, _S37.p2_0 - _S37.p0_0), level_1.direction_1)) < 0.0f)), ray_6);
                        if(_S39)
                        {
                            blas_floor_2 = blas_floor_2 + u32(1);
                            continue;
                        }
                    }
                    best_1.t_0 = _S38;
                    best_1.instance_0 = instance_6;
                    best_1.triangle_0 = triangle_6;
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
                blas_floor_3 = instance_6;
            }
            instance_6 = blas_floor_3;
        }
        blas_floor_3 = blas_floor_2;
        var level_4 : LevelRay_0 = level_2;
        var node_4 : BvhNode_0 = node_3;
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
                node_2 = node_4;
                sp_0 = sp_1;
                break;
            }
            var sp_2 : u32 = sp_1 - u32(1);
            var _S40 : BvhNode_0 = CountingBvh_node_0(stack_0[sp_2], blas_floor_0 != u32(4294967295));
            if(((box_entry_0(_S40, level_0.origin_1, level_0.inv_0, ray_6.tmin_0, best_1.t_0)) < 3.00000000549775576e+38f))
            {
                live_0 = true;
                node_2 = _S40;
                sp_0 = sp_2;
                break;
            }
            blas_floor_3 = blas_floor_0;
            level_4 = level_0;
            node_4 = _S40;
            sp_1 = sp_2;
        }
        blas_floor_1 = blas_floor_0;
        level_1 = level_0;
    }
    return best_1;
}

struct TraceMaterial_0
{
     base_color_0 : vec4<f32>,
     emissive_0 : vec3<f32>,
     alpha_cutoff_0 : f32,
     metallic_0 : f32,
     roughness_0 : f32,
     occlusion_strength_0 : f32,
     normal_scale_0 : f32,
     flags_1 : u32,
     layers_0 : vec3<u32>,
     dielectric_0 : vec4<f32>,
     lobes_0 : vec4<f32>,
     sheen_0 : vec4<f32>,
     glass_0 : vec4<f32>,
     absorption_0 : vec4<f32>,
     film_0 : vec4<f32>,
};

fn load_material_0( index_4 : u32) -> TraceMaterial_0
{
    var base_1 : u32 = tracerInfo_0.material_base_0 + index_4 * u32(20);
    var emissive_1 : vec4<f32> = tracerRecords_0[base_1 + u32(1)];
    var factors_0 : vec4<f32> = tracerRecords_0[base_1 + u32(2)];
    var words_0 : vec4<u32> = (bitcast<vec4<u32>>((tracerRecords_0[base_1 + u32(3)])));
    var m_0 : TraceMaterial_0;
    m_0.base_color_0 = tracerRecords_0[base_1];
    m_0.emissive_0 = emissive_1.xyz;
    m_0.alpha_cutoff_0 = emissive_1.w;
    m_0.metallic_0 = factors_0.x;
    m_0.roughness_0 = factors_0.y;
    m_0.occlusion_strength_0 = factors_0.z;
    m_0.normal_scale_0 = factors_0.w;
    m_0.flags_1 = words_0.x;
    m_0.layers_0 = words_0.yzw;
    var _S41 : u32 = base_1 + u32(20);
    m_0.dielectric_0 = tracerRecords_0[_S41 - u32(6)];
    m_0.lobes_0 = tracerRecords_0[_S41 - u32(5)];
    m_0.sheen_0 = tracerRecords_0[_S41 - u32(4)];
    m_0.glass_0 = tracerRecords_0[_S41 - u32(3)];
    m_0.absorption_0 = tracerRecords_0[_S41 - u32(2)];
    m_0.film_0 = tracerRecords_0[_S41 - u32(1)];
    return m_0;
}

fn blend_faces_away_0( at_0 : BvhCandidate_0,  material_flags_0 : u32) -> bool
{
    var _S42 : bool;
    if(((material_flags_0 & (u32(4)))) == u32(0))
    {
        _S42 = !at_0.front_0;
    }
    else
    {
        _S42 = false;
    }
    if(_S42)
    {
        _S42 = (((load_instance_0(at_0.instance_4).flags_0) & (u32(2)))) == u32(0);
    }
    else
    {
        _S42 = false;
    }
    return _S42;
}

struct TraceVertex_0
{
     normal_0 : vec3<f32>,
     tangent_0 : vec4<f32>,
     uv0_0 : vec2<f32>,
     uv1_0 : vec2<f32>,
     color_0 : vec4<f32>,
};

fn unpack_snorm2_0( bits_0 : u32) -> vec2<f32>
{
    return max(vec2<f32>(f32((i32((bits_0 << (u32(16)))) >> (u32(16)))), f32((i32(bits_0) >> (u32(16))))) / vec2<f32>(32767.0f), vec2<f32>(-1.0f, -1.0f));
}

fn oct_decode_0( e_0 : vec2<f32>) -> vec3<f32>
{
    var _S43 : f32 = e_0.x;
    var _S44 : f32 = e_0.y;
    var _S45 : f32 = 1.0f - abs(_S43) - abs(_S44);
    var v_2 : vec3<f32> = vec3<f32>(_S43, _S44, _S45);
    var _S46 : f32 = max(- _S45, 0.0f);
    var _S47 : f32;
    if((_S43 >= 0.0f))
    {
        _S47 = - _S46;
    }
    else
    {
        _S47 = _S46;
    }
    v_2[i32(0)] = v_2[i32(0)] + _S47;
    if(((v_2.y) >= 0.0f))
    {
        _S47 = - _S46;
    }
    else
    {
        _S47 = _S46;
    }
    v_2[i32(1)] = v_2[i32(1)] + _S47;
    return normalize(v_2);
}

fn unpack_unorm2_0( bits_1 : u32) -> vec2<f32>
{
    return vec2<f32>(f32((bits_1 & (u32(65535)))), f32((bits_1 >> (u32(16))))) / vec2<f32>(65535.0f);
}

fn load_vertex_0( index_5 : u32) -> TraceVertex_0
{
    var a_4 : vec4<u32> = tracerVertices_0[index_5];
    var b_3 : vec4<u32> = tracerVertexExtras_0[index_5];
    var v_3 : TraceVertex_0;
    v_3.normal_0 = oct_decode_0(unpack_snorm2_0(a_4.x));
    var _S48 : u32 = a_4.y;
    var handedness_0 : f32;
    if(((_S48 & (u32(65536)))) != u32(0))
    {
        handedness_0 = -1.0f;
    }
    else
    {
        handedness_0 = 1.0f;
    }
    v_3.tangent_0 = vec4<f32>(oct_decode_0(unpack_snorm2_0((_S48 & (u32(4294901759))))), handedness_0);
    v_3.uv0_0 = (bitcast<vec2<f32>>((a_4.zw)));
    v_3.uv1_0 = (bitcast<vec2<f32>>((b_3.xy)));
    v_3.color_0 = vec4<f32>(unpack_unorm2_0(b_3.z), unpack_unorm2_0(b_3.w));
    return v_3;
}

fn material_layer_0( m_1 : TraceMaterial_0,  slot_0 : u32) -> u32
{
    var word_0 : u32;
    if((slot_0 < u32(2)))
    {
        word_0 = m_1.layers_0.x;
    }
    else
    {
        if((slot_0 < u32(4)))
        {
            word_0 = m_1.layers_0.y;
        }
        else
        {
            word_0 = m_1.layers_0.z;
        }
    }
    if(((slot_0 & (u32(1)))) == u32(0))
    {
        word_0 = (word_0 & (u32(65535)));
    }
    else
    {
        word_0 = (word_0 >> (u32(16)));
    }
    return word_0;
}

fn slot_fallback_0( slot_1 : u32) -> vec4<f32>
{
    var _S49 : vec4<f32>;
    if(slot_1 == u32(2))
    {
        _S49 = vec4<f32>(0.5f, 0.5f, 1.0f, 1.0f);
    }
    else
    {
        _S49 = vec4<f32>(1.0f, 1.0f, 1.0f, 1.0f);
    }
    return _S49;
}

fn transform_uv_0( uv_0 : vec2<f32>,  row0_0 : vec3<f32>,  row1_0 : vec3<f32>) -> vec2<f32>
{
    var _S50 : vec3<f32> = vec3<f32>(uv_0, 1.0f);
    return vec2<f32>(dot(_S50, row0_0), dot(_S50, row1_0));
}

fn material_slot_uv_0( material_0 : u32,  m_2 : TraceMaterial_0,  slot_2 : u32,  uvs_0 : vec4<f32>) -> vec2<f32>
{
    var uv_1 : vec2<f32>;
    if((((((m_2.flags_1) >> ((u32(4) + slot_2)))) & (u32(1)))) != u32(0))
    {
        uv_1 = uvs_0.zw;
    }
    else
    {
        uv_1 = uvs_0.xy;
    }
    var base_2 : u32 = tracerInfo_0.material_base_0 + material_0 * u32(20) + u32(4) + u32(2) * slot_2;
    return transform_uv_0(uv_1, tracerRecords_0[base_2].xyz, tracerRecords_0[base_2 + u32(1)].xyz);
}

fn slot_is_srgb_0( slot_3 : u32) -> bool
{
    var _S51 : bool;
    if(slot_3 == u32(0))
    {
        _S51 = true;
    }
    else
    {
        _S51 = slot_3 == u32(3);
    }
    return _S51;
}

fn slot_layer_size_0( slot_4 : u32) -> f32
{
    var _S52 : u32;
    if(slot_is_srgb_0(slot_4))
    {
        _S52 = tracerInfo_0.srgb_layer_size_0;
    }
    else
    {
        _S52 = tracerInfo_0.linear_layer_size_0;
    }
    return f32(_S52);
}

fn wrap_coordinate_0( c_5 : f32,  mode_0 : u32,  half_texel_0 : f32) -> f32
{
    var _S53 : bool = mode_0 == u32(1);
    var _S54 : f32;
    if(_S53)
    {
        _S54 = 1.0f - abs(fract(c_5 * 0.5f) * 2.0f - 1.0f);
    }
    else
    {
        _S54 = c_5;
    }
    var _S55 : bool;
    if(_S53)
    {
        _S55 = true;
    }
    else
    {
        _S55 = mode_0 == u32(2);
    }
    if(_S55)
    {
        _S54 = clamp(_S54, half_texel_0, 1.0f - half_texel_0);
    }
    return _S54;
}

fn read_slot_layer_0( m_3 : TraceMaterial_0,  slot_5 : u32,  uv_2 : vec2<f32>,  level_5 : f32) -> vec4<f32>
{
    var half_texel_1 : f32 = 0.5f * min(exp2(ceil(level_5)) / slot_layer_size_0(slot_5), 1.0f);
    var wrap_0 : u32 = ((m_3.flags_1) >> ((u32(9) + u32(4) * slot_5)));
    var at_1 : vec3<f32> = vec3<f32>(wrap_coordinate_0(uv_2.x, (wrap_0 & (u32(3))), half_texel_1), wrap_coordinate_0(uv_2.y, (((wrap_0 >> (u32(2)))) & (u32(3))), half_texel_1), f32(material_layer_0(m_3, slot_5)));
    var nearest_0 : bool = (((((m_3.layers_0.z) >> ((u32(16) + slot_5)))) & (u32(1)))) != u32(0);
    var _S56 : vec4<f32>;
    if(slot_is_srgb_0(slot_5))
    {
        if(nearest_0)
        {
            _S56 = (textureSampleLevel((tracerSrgbLayers_0), (tracerNearestSampler_0), ((at_1)).xy, i32(((at_1)).z), (level_5)));
        }
        else
        {
            _S56 = (textureSampleLevel((tracerSrgbLayers_0), (tracerLinearSampler_0), ((at_1)).xy, i32(((at_1)).z), (level_5)));
        }
        return _S56;
    }
    if(nearest_0)
    {
        _S56 = (textureSampleLevel((tracerLinearLayers_0), (tracerNearestSampler_0), ((at_1)).xy, i32(((at_1)).z), (level_5)));
    }
    else
    {
        _S56 = (textureSampleLevel((tracerLinearLayers_0), (tracerLinearSampler_0), ((at_1)).xy, i32(((at_1)).z), (level_5)));
    }
    return _S56;
}

fn sample_material_finest_0( material_1 : u32,  m_4 : TraceMaterial_0,  slot_6 : u32,  uvs_1 : vec4<f32>) -> vec4<f32>
{
    if((material_layer_0(m_4, slot_6)) == u32(65535))
    {
        return slot_fallback_0(slot_6);
    }
    return read_slot_layer_0(m_4, slot_6, material_slot_uv_0(material_1, m_4, slot_6, uvs_1), 0.0f);
}

fn mix_bits_0( x_0 : u32) -> u32
{
    var state_0 : u32 = x_0 * u32(747796405) + u32(2891336453);
    var word_1 : u32 = ((((state_0 >> ((((state_0 >> (u32(28)))) + u32(4))))) ^ (state_0))) * u32(277803737);
    return (((word_1 >> (u32(22)))) ^ (word_1));
}

fn passes_blend_0( choice_0 : u32,  mesh_1 : u32,  primitive_1 : u32,  alpha_0 : f32) -> bool
{
    if(choice_0 == u32(0))
    {
        return false;
    }
    var drawn_0 : f32 = f32(((mix_bits_0((choice_0 ^ ((mix_bits_0((primitive_1 ^ ((mix_bits_0(mesh_1)))))))))) >> (u32(8)))) / 1.6777216e+07f;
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

fn alpha_masked_out_0( alpha_mode_0 : i32,  alpha_1 : f32,  cutoff_0 : f32) -> bool
{
    var _S57 : bool;
    if(alpha_mode_0 == i32(1))
    {
        _S57 = (alpha_1 < cutoff_0);
    }
    else
    {
        _S57 = false;
    }
    return _S57;
}

fn alpha_lets_through_0( at_2 : BvhCandidate_0,  blends_1 : u32) -> bool
{
    var tri_1 : vec4<u32> = tracerTriangles_0[at_2.triangle_4];
    var material_2 : u32 = ((tri_1.w) & (u32(16777215)));
    var m_5 : TraceMaterial_0 = load_material_0(material_2);
    var mode_1 : i32 = i32(((m_5.flags_1) & (u32(3))));
    var blended_0 : bool;
    if(mode_1 == i32(2))
    {
        blended_0 = blends_1 != u32(0);
    }
    else
    {
        blended_0 = false;
    }
    var _S58 : bool;
    if(mode_1 != i32(1))
    {
        _S58 = !blended_0;
    }
    else
    {
        _S58 = false;
    }
    if(_S58)
    {
        return false;
    }
    if(blended_0)
    {
        _S58 = blend_faces_away_0(at_2, m_5.flags_1);
    }
    else
    {
        _S58 = false;
    }
    if(_S58)
    {
        return true;
    }
    var _S59 : f32 = at_2.barycentrics_1.x;
    var _S60 : f32 = at_2.barycentrics_1.y;
    var _S61 : f32 = 1.0f - _S59 - _S60;
    var a_5 : TraceVertex_0 = load_vertex_0(tri_1.x);
    var b_4 : TraceVertex_0 = load_vertex_0(tri_1.y);
    var c_6 : TraceVertex_0 = load_vertex_0(tri_1.z);
    var alpha_2 : f32 = m_5.base_color_0.w * (a_5.color_0.w * _S61 + b_4.color_0.w * _S59 + c_6.color_0.w * _S60) * sample_material_finest_0(material_2, m_5, u32(0), vec4<f32>(a_5.uv0_0, a_5.uv1_0) * vec4<f32>(_S61) + vec4<f32>(b_4.uv0_0, b_4.uv1_0) * vec4<f32>(_S59) + vec4<f32>(c_6.uv0_0, c_6.uv1_0) * vec4<f32>(_S60)).w;
    if(blended_0)
    {
        blended_0 = passes_blend_0(blends_1, at_2.instance_4, at_2.triangle_4, alpha_2);
    }
    else
    {
        blended_0 = alpha_masked_out_0(mode_1, alpha_2, m_5.alpha_cutoff_0);
    }
    return blended_0;
}

fn TracerBvh_lets_through_0( candidate_1 : BvhCandidate_0,  ray_7 : TraceRay_0) -> bool
{
    return alpha_lets_through_0(candidate_1, ray_7.blends_0);
}

fn walk_bvh_1( ray_8 : TraceRay_0,  any_hit_1 : bool) -> TraceHit_0
{
    var blas_floor_4 : u32;
    var level_6 : LevelRay_0;
    var best_2 : TraceHit_0 = trace_miss_0(ray_8.tmax_0);
    var _S62 : u32 = TracerBvh_top_root_0();
    if(_S62 == u32(4294967295))
    {
        return best_2;
    }
    var world_1 : LevelRay_0 = level_ray_0(ray_8.origin_0, ray_8.direction_0);
    var stack_1 : array<u32, i32(96)>;
    var _S63 : BvhNode_0 = TracerBvh_node_0(_S62, false);
    var live_1 : bool = ((box_entry_0(_S63, world_1.origin_1, world_1.inv_0, ray_8.tmin_0, best_2.t_0)) < 3.00000000549775576e+38f);
    var node_5 : BvhNode_0 = _S63;
    var blas_floor_5 : u32 = u32(4294967295);
    var level_7 : LevelRay_0 = world_1;
    var instance_7 : u32 = u32(0);
    var sp_3 : u32 = u32(0);
    loop
    {
        if(live_1)
        {
        }
        else
        {
            break;
        }
        var _S64 : BvhNode_0 = node_5;
        var _S65 : bool;
        var node_6 : BvhNode_0;
        var blas_floor_6 : u32;
        var blas_floor_7 : u32;
        var level_8 : LevelRay_0;
        if((node_5.count_0) == u32(0))
        {
            var _S66 : BvhNode_0 = node_5;
            var _S67 : bool = blas_floor_5 != u32(4294967295);
            var _S68 : BvhNode_0 = TracerBvh_node_0(node_5.first_0, _S67);
            var _S69 : u32 = node_5.first_0 + u32(1);
            var _S70 : BvhNode_0 = TracerBvh_node_0(_S69, _S67);
            var ta_1 : f32 = box_entry_0(_S68, level_7.origin_1, level_7.inv_0, ray_8.tmin_0, best_2.t_0);
            var tb_1 : f32 = box_entry_0(_S70, level_7.origin_1, level_7.inv_0, ray_8.tmin_0, best_2.t_0);
            var flip_1 : bool = (tb_1 < ta_1);
            var t_near_1 : f32;
            if(flip_1)
            {
                t_near_1 = tb_1;
            }
            else
            {
                t_near_1 = ta_1;
            }
            var t_far_1 : f32;
            if(flip_1)
            {
                t_far_1 = ta_1;
            }
            else
            {
                t_far_1 = tb_1;
            }
            if((t_near_1 < 3.00000000549775576e+38f))
            {
                if((t_far_1 < 3.00000000549775576e+38f))
                {
                    _S65 = (sp_3 < u32(96));
                }
                else
                {
                    _S65 = false;
                }
                if(_S65)
                {
                    var _S71 : u32 = sp_3;
                    if(flip_1)
                    {
                        blas_floor_6 = _S66.first_0;
                    }
                    else
                    {
                        blas_floor_6 = _S69;
                    }
                    stack_1[_S71] = blas_floor_6;
                    sp_3 = sp_3 + u32(1);
                }
                if(flip_1)
                {
                    node_5 = _S70;
                }
                else
                {
                    node_5 = _S68;
                }
                continue;
            }
            blas_floor_6 = blas_floor_5;
            level_8 = level_7;
            node_6 = node_5;
        }
        else
        {
            if(blas_floor_5 == u32(4294967295))
            {
                var _S72 : BvhNode_0 = node_5;
                var _S73 : BvhEntry_0 = TracerBvh_enter_0(node_5.first_0, ray_8);
                var level_9 : LevelRay_0 = level_ray_0(_S73.origin_4, _S73.direction_3);
                var _S74 : BvhNode_0 = TracerBvh_node_0(_S73.root_0, true);
                if(((box_entry_0(_S74, level_9.origin_1, level_9.inv_0, ray_8.tmin_0, best_2.t_0)) < 3.00000000549775576e+38f))
                {
                    node_5 = _S74;
                    blas_floor_5 = sp_3;
                    level_7 = level_9;
                    instance_7 = _S72.first_0;
                    continue;
                }
                blas_floor_6 = sp_3;
                level_8 = level_9;
                node_6 = _S74;
                blas_floor_7 = _S72.first_0;
            }
            else
            {
                blas_floor_6 = u32(0);
                loop
                {
                    if((blas_floor_6 < (_S64.count_0)))
                    {
                    }
                    else
                    {
                        break;
                    }
                    var triangle_7 : u32 = node_5.first_0 + blas_floor_6;
                    var _S75 : BvhCorners_0 = TracerBvh_corners_0(triangle_7);
                    var hit_2 : vec3<f32> = intersect_triangle_0(level_7, _S75.p0_0, _S75.p1_0, _S75.p2_0);
                    var _S76 : f32 = hit_2.x;
                    if((_S76 < (ray_8.tmin_0)))
                    {
                        _S65 = true;
                    }
                    else
                    {
                        _S65 = !trace_closer_0(_S76, instance_7, triangle_7, best_2);
                    }
                    if(_S65)
                    {
                        blas_floor_6 = blas_floor_6 + u32(1);
                        continue;
                    }
                    if(_S75.masked_0)
                    {
                        if(TracerBvh_lets_through_0(BvhCandidate_x24init_0(instance_7, triangle_7, hit_2.yz, ((dot(cross(_S75.p1_0 - _S75.p0_0, _S75.p2_0 - _S75.p0_0), level_7.direction_1)) < 0.0f)), ray_8))
                        {
                            blas_floor_6 = blas_floor_6 + u32(1);
                            continue;
                        }
                    }
                    best_2.t_0 = _S76;
                    best_2.instance_0 = instance_7;
                    best_2.triangle_0 = triangle_7;
                    best_2.barycentrics_0 = hit_2.yz;
                    if(any_hit_1)
                    {
                        return best_2;
                    }
                    blas_floor_6 = blas_floor_6 + u32(1);
                }
                blas_floor_6 = blas_floor_5;
                level_8 = level_7;
                node_6 = node_5;
                blas_floor_7 = instance_7;
            }
            instance_7 = blas_floor_7;
        }
        blas_floor_7 = blas_floor_6;
        var level_10 : LevelRay_0 = level_8;
        var node_7 : BvhNode_0 = node_6;
        var sp_4 : u32 = sp_3;
        loop
        {
            if(sp_4 == blas_floor_7)
            {
                blas_floor_4 = u32(4294967295);
                level_6 = world_1;
            }
            else
            {
                blas_floor_4 = blas_floor_7;
                level_6 = level_10;
            }
            if(sp_4 == u32(0))
            {
                live_1 = false;
                node_5 = node_7;
                sp_3 = sp_4;
                break;
            }
            var sp_5 : u32 = sp_4 - u32(1);
            var _S77 : BvhNode_0 = TracerBvh_node_0(stack_1[sp_5], blas_floor_4 != u32(4294967295));
            if(((box_entry_0(_S77, level_6.origin_1, level_6.inv_0, ray_8.tmin_0, best_2.t_0)) < 3.00000000549775576e+38f))
            {
                live_1 = true;
                node_5 = _S77;
                sp_3 = sp_5;
                break;
            }
            blas_floor_7 = blas_floor_4;
            level_10 = level_6;
            node_7 = _S77;
            sp_4 = sp_5;
        }
        blas_floor_5 = blas_floor_4;
        level_7 = level_6;
    }
    return best_2;
}

fn debug_ray_0( index_6 : u32) -> TraceRay_0
{
    var _S78 : u32 = index_6 * u32(2);
    var a_6 : vec4<f32> = debugRays_0[_S78];
    var b_5 : vec4<f32> = debugRays_0[_S78 + u32(1)];
    var ray_9 : TraceRay_0;
    ray_9.origin_0 = a_6.xyz;
    ray_9.tmin_0 = a_6.w;
    ray_9.direction_0 = b_5.xyz;
    ray_9.tmax_0 = b_5.w;
    ray_9.blends_0 = u32(0);
    return ray_9;
}

fn trace_closest_0( ray_10 : TraceRay_0) -> TraceHit_0
{
    return walk_bvh_1(ray_10, false);
}

struct RayCone_0
{
     width_0 : f32,
     spread_0 : f32,
};

fn RayCone_x24init_0( width_1 : f32,  spread_1 : f32) -> RayCone_0
{
    var _S79 : RayCone_0;
    _S79.width_0 = width_1;
    _S79.spread_0 = spread_1;
    return _S79;
}

fn transform_normal_0( world_to_object_1 : array<vec4<f32>, i32(3)>,  n_0 : vec3<f32>) -> vec3<f32>
{
    return world_to_object_1[i32(0)].xyz * vec3<f32>(n_0.x) + world_to_object_1[i32(1)].xyz * vec3<f32>(n_0.y) + world_to_object_1[i32(2)].xyz * vec3<f32>(n_0.z);
}

fn uv_step_0( step_0 : vec3<f32>,  edge1_0 : vec3<f32>,  edge2_0 : vec3<f32>,  uv_edge1_0 : vec4<f32>,  uv_edge2_0 : vec4<f32>) -> vec4<f32>
{
    var normal_1 : vec3<f32> = cross(edge1_0, edge2_0);
    var area_2 : f32 = dot(normal_1, normal_1);
    if((area_2 < 1.00000000317107685e-30f))
    {
        return vec4<f32>(0.0f);
    }
    return uv_edge1_0 * vec4<f32>((dot(normal_1, cross(step_0, edge2_0)) / area_2)) + uv_edge2_0 * vec4<f32>((dot(normal_1, cross(edge1_0, step_0)) / area_2));
}

struct UvFootprint_0
{
     across_0 : vec4<f32>,
     along_0 : vec4<f32>,
};

fn cone_footprint_0( cone_0 : RayCone_0,  t_2 : f32,  direction_4 : vec3<f32>,  edge1_1 : vec3<f32>,  edge2_1 : vec3<f32>,  uv_edge1_1 : vec4<f32>,  uv_edge2_1 : vec4<f32>) -> UvFootprint_0
{
    var width_2 : f32 = cone_0.width_0 + cone_0.spread_0 * t_2;
    var normal_2 : vec3<f32> = cross(edge1_1, edge2_1);
    var normal_3 : vec3<f32> = normal_2 * vec3<f32>((1.0f / max(length(normal_2), 9.99999968265522539e-21f)));
    var across_1 : vec3<f32> = cross(normal_3, direction_4);
    var across_2 : vec3<f32>;
    if(((dot(across_1, across_1)) < 9.99999993922529029e-09f))
    {
        across_2 = edge1_1;
    }
    else
    {
        across_2 = across_1;
    }
    var across_3 : vec3<f32> = across_2 * vec3<f32>((width_2 / max(length(across_2), 9.99999968265522539e-21f)));
    var along_1 : vec3<f32> = cross(across_3, normal_3) / vec3<f32>(max(abs(dot(normal_3, direction_4)), 0.0099999997764825821f));
    var o_0 : UvFootprint_0;
    o_0.across_0 = uv_step_0(across_3, edge1_1, edge2_1, uv_edge1_1, uv_edge2_1);
    o_0.along_0 = uv_step_0(along_1, edge1_1, edge2_1, uv_edge1_1, uv_edge2_1);
    return o_0;
}

fn shows_front_0( wound_front_0 : bool,  unsure_0 : bool,  normal_4 : vec3<f32>,  to_viewer_0 : vec3<f32>) -> bool
{
    var _S80 : bool;
    if(unsure_0)
    {
        _S80 = ((dot(normal_4, to_viewer_0)) >= 0.0f);
    }
    else
    {
        _S80 = wound_front_0;
    }
    return _S80;
}

struct TraceSurface_0
{
     position_0 : vec3<f32>,
     geometric_normal_0 : vec3<f32>,
     normal_5 : vec3<f32>,
     tangent_1 : vec4<f32>,
     uvs_2 : vec4<f32>,
     footprint_0 : UvFootprint_0,
     color_1 : vec4<f32>,
     material_3 : u32,
     front_face_0 : bool,
};

fn trace_surface_0( ray_11 : TraceRay_0,  hit_3 : TraceHit_0,  cone_1 : RayCone_0) -> TraceSurface_0
{
    var tri_2 : vec4<u32> = tracerTriangles_0[hit_3.triangle_0];
    var inst_2 : TraceInstance_0 = load_instance_0(hit_3.instance_0);
    var _S81 : f32 = hit_3.barycentrics_0.x;
    var _S82 : f32 = hit_3.barycentrics_0.y;
    var _S83 : f32 = 1.0f - _S81 - _S82;
    var _S84 : u32 = tri_2.x;
    var p0_2 : vec3<f32> = trace_position_0(_S84);
    var _S85 : u32 = tri_2.y;
    var p1_2 : vec3<f32> = trace_position_0(_S85);
    var _S86 : u32 = tri_2.z;
    var p2_2 : vec3<f32> = trace_position_0(_S86);
    var a_7 : TraceVertex_0 = load_vertex_0(_S84);
    var b_6 : TraceVertex_0 = load_vertex_0(_S85);
    var c_7 : TraceVertex_0 = load_vertex_0(_S86);
    var s_0 : TraceSurface_0;
    s_0.position_0 = ray_11.origin_0 + ray_11.direction_0 * vec3<f32>(hit_3.t_0);
    var _S87 : vec3<f32> = p1_2 - p0_2;
    var _S88 : vec3<f32> = p2_2 - p0_2;
    s_0.geometric_normal_0 = normalize(transform_normal_0(inst_2.world_to_object_0, cross(_S87, _S88)));
    var n_1 : vec3<f32> = transform_normal_0(inst_2.world_to_object_0, a_7.normal_0 * vec3<f32>(_S83) + b_6.normal_0 * vec3<f32>(_S81) + c_7.normal_0 * vec3<f32>(_S82));
    var _S89 : vec3<f32>;
    if(((dot(n_1, n_1)) > 1.00000000317107685e-30f))
    {
        _S89 = normalize(n_1);
    }
    else
    {
        _S89 = s_0.geometric_normal_0;
    }
    s_0.normal_5 = _S89;
    var _S90 : vec4<f32> = vec4<f32>(_S83);
    var _S91 : vec4<f32> = vec4<f32>(_S81);
    var _S92 : vec4<f32> = vec4<f32>(_S82);
    var t_3 : vec4<f32> = a_7.tangent_0 * _S90 + b_6.tangent_0 * _S91 + c_7.tangent_0 * _S92;
    var tw_0 : vec3<f32> = transform_vector_0(inst_2.object_to_world_0, t_3.xyz);
    var mirror_0 : f32;
    if((((inst_2.flags_0) & (u32(1)))) != u32(0))
    {
        mirror_0 = -1.0f;
    }
    else
    {
        mirror_0 = 1.0f;
    }
    if(((dot(tw_0, tw_0)) > 1.00000000317107685e-30f))
    {
        _S89 = normalize(tw_0);
    }
    else
    {
        _S89 = vec3<f32>(0.0f, 0.0f, 0.0f);
    }
    var _S93 : f32;
    if(((t_3.w) < 0.0f))
    {
        _S93 = -1.0f;
    }
    else
    {
        _S93 = 1.0f;
    }
    s_0.tangent_1 = vec4<f32>(_S89, _S93 * mirror_0);
    var uvs_3 : vec4<f32> = vec4<f32>(a_7.uv0_0, a_7.uv1_0);
    var uv_edge1_2 : vec4<f32> = vec4<f32>(b_6.uv0_0, b_6.uv1_0) - uvs_3;
    var uv_edge2_2 : vec4<f32> = vec4<f32>(c_7.uv0_0, c_7.uv1_0) - uvs_3;
    s_0.uvs_2 = uvs_3 + uv_edge1_2 * _S91 + uv_edge2_2 * _S92;
    s_0.footprint_0 = cone_footprint_0(cone_1, hit_3.t_0, ray_11.direction_0, transform_vector_0(inst_2.object_to_world_0, _S87), transform_vector_0(inst_2.object_to_world_0, _S88), uv_edge1_2, uv_edge2_2);
    s_0.color_1 = a_7.color_0 * _S90 + b_6.color_0 * _S91 + c_7.color_0 * _S92;
    s_0.material_3 = ((tri_2.w) & (u32(16777215)));
    var wound_front_1 : bool = ((dot(s_0.geometric_normal_0, ray_11.direction_0)) < 0.0f);
    var _S94 : bool = shows_front_0(wound_front_1, (((inst_2.flags_0) & (u32(2)))) != u32(0), s_0.normal_5, - ray_11.direction_0);
    s_0.front_face_0 = _S94;
    if(_S94 != wound_front_1)
    {
        s_0.geometric_normal_0 = - s_0.geometric_normal_0;
    }
    return s_0;
}

@compute
@workgroup_size(64, 1, 1)
fn cs_trace_closest(@builtin(global_invocation_id) id_0 : vec3<u32>)
{
    surfacesMet_0 = u32(0);
    var _S95 : u32 = id_0.x;
    if((_S95 >= (debugParams_0.ray_count_0)))
    {
        return;
    }
    var ray_12 : TraceRay_0 = debug_ray_0(_S95);
    var hit_4 : TraceHit_0 = trace_closest_0(ray_12);
    var out_index_0 : u32 = _S95 * u32(4);
    debugHits_0[out_index_0] = vec4<f32>(hit_4.t_0, (bitcast<f32>((hit_4.instance_0))), (bitcast<f32>((hit_4.triangle_0))), hit_4.barycentrics_0.x);
    if((hit_4.instance_0) == u32(4294967295))
    {
        const _S96 : vec4<f32> = vec4<f32>(0.0f, 0.0f, 0.0f, 0.0f);
        debugHits_0[out_index_0 + u32(1)] = _S96;
        debugHits_0[out_index_0 + u32(2)] = _S96;
        debugHits_0[out_index_0 + u32(3)] = _S96;
        return;
    }
    var s_1 : TraceSurface_0 = trace_surface_0(ray_12, hit_4, RayCone_x24init_0(0.0f, 0.0f));
    var base_3 : vec4<f32> = sample_material_finest_0(s_1.material_3, load_material_0(s_1.material_3), u32(0), s_1.uvs_2);
    var _S97 : u32 = out_index_0 + u32(1);
    var _S98 : f32 = hit_4.barycentrics_0.y;
    var _S99 : f32 = (bitcast<f32>((s_1.material_3)));
    var _S100 : f32;
    if(s_1.front_face_0)
    {
        _S100 = 1.0f;
    }
    else
    {
        _S100 = 0.0f;
    }
    debugHits_0[_S97] = vec4<f32>(_S98, _S99, _S100, s_1.tangent_1.w);
    debugHits_0[out_index_0 + u32(2)] = vec4<f32>(s_1.normal_5, s_1.color_1.w);
    debugHits_0[out_index_0 + u32(3)] = vec4<f32>(s_1.uvs_2.xy, base_3.x, base_3.w);
    return;
}

fn trace_any_0( ray_13 : TraceRay_0) -> bool
{
    return (walk_bvh_1(ray_13, true).instance_0) != u32(4294967295);
}

@compute
@workgroup_size(64, 1, 1)
fn cs_trace_any(@builtin(global_invocation_id) id_1 : vec3<u32>)
{
    surfacesMet_0 = u32(0);
    var _S101 : u32 = id_1.x;
    if((_S101 >= (debugParams_0.ray_count_0)))
    {
        return;
    }
    var out_index_1 : u32 = _S101 * u32(4);
    var _S102 : f32;
    if(trace_any_0(debug_ray_0(_S101)))
    {
        _S102 = 1.0f;
    }
    else
    {
        _S102 = 0.0f;
    }
    debugHits_0[out_index_1] = vec4<f32>(_S102, 0.0f, 0.0f, 0.0f);
    return;
}

@compute
@workgroup_size(64, 1, 1)
fn cs_count_surfaces(@builtin(global_invocation_id) id_2 : vec3<u32>)
{
    surfacesMet_0 = u32(0);
    var _S103 : u32 = id_2.x;
    if((_S103 >= (debugParams_0.ray_count_0)))
    {
        return;
    }
    var _S104 : TraceHit_0 = walk_bvh_0(debug_ray_0(_S103), false);
    debugHits_0[_S103 * u32(4)] = vec4<f32>(f32(surfacesMet_0), 0.0f, 0.0f, 0.0f);
    return;
}

