struct _MatrixStorage_float4x4_ColMajorstd140_0
{
    @align(16) data_0 : array<vec4<f32>, i32(4)>,
};

struct DenoiseFrame_std140_0
{
    @align(16) size_0 : vec4<u32>,
    @align(16) clip_to_world_0 : _MatrixStorage_float4x4_ColMajorstd140_0,
    @align(16) last_world_to_clip_0 : _MatrixStorage_float4x4_ColMajorstd140_0,
    @align(16) last_clip_to_world_0 : _MatrixStorage_float4x4_ColMajorstd140_0,
    @align(16) last_0 : vec4<u32>,
};

struct OcclusionFrame_std140_0
{
    @align(16) view_0 : DenoiseFrame_std140_0,
    @align(16) sun_0 : vec4<f32>,
    @align(16) sky_0 : vec4<f32>,
    @align(16) drawn_0 : vec4<u32>,
};

@binding(0) @group(0) var<uniform> occlusionFrame_0 : OcclusionFrame_std140_0;
@binding(2) @group(0) var<storage, read_write> occlusionFound_0 : array<vec2<u32>>;

struct OcclusionCamera_std140_0
{
    @align(16) clip_to_world_1 : _MatrixStorage_float4x4_ColMajorstd140_0,
    @align(16) eye_0 : vec4<f32>,
};

@binding(3) @group(0) var<uniform> occlusionCamera_0 : OcclusionCamera_std140_0;
@binding(1) @group(0) var occlusionDepth_0 : texture_depth_2d;

@binding(0) @group(1) var<storage, read> tracerRecords_0 : array<vec4<f32>>;

@binding(1) @group(1) var<storage, read> tracerTriangles_0 : array<vec4<u32>>;

@binding(2) @group(1) var<storage, read> tracerPositions_0 : array<vec4<f32>>;

@binding(3) @group(1) var<storage, read> tracerVertices_0 : array<vec4<u32>>;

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
@binding(5) @group(1) var tracerSrgbLayers_0 : texture_2d_array<f32>;

@binding(6) @group(1) var tracerLinearLayers_0 : texture_2d_array<f32>;

@binding(7) @group(1) var tracerLinearSampler_0 : sampler;

@binding(8) @group(1) var tracerNearestSampler_0 : sampler;

@binding(9) @group(1) var<storage, read> tracerNodeMax_0 : array<vec4<f32>>;

@binding(10) @group(1) var<storage, read> tracerVertexExtras_0 : array<vec4<u32>>;

fn DrawnDepth_depth_0( texel_0 : vec2<i32>) -> f32
{
    var _S1 : bool;
    if((any(((texel_0 < vec2<i32>(i32(0)))))))
    {
        _S1 = true;
    }
    else
    {
        _S1 = (any(((texel_0 >= vec2<i32>(occlusionFrame_0.view_0.size_0.xy)))));
    }
    if(_S1)
    {
        return 1.0e+06f;
    }
    var _S2 : vec3<i32> = vec3<i32>(texel_0, i32(0));
    return (textureLoad((occlusionDepth_0), ((_S2)).xy, ((_S2)).z));
}

fn gtao_slope_0( before_0 : vec2<f32>,  center_0 : f32,  after_0 : vec2<f32>,  tolerance_0 : f32) -> f32
{
    var _S3 : f32 = before_0.x;
    var behind_0 : f32 = abs(2.0f * _S3 - before_0.y - center_0);
    var _S4 : f32 = after_0.x;
    var ahead_0 : f32 = abs(2.0f * _S4 - after_0.y - center_0);
    if(((min(behind_0, ahead_0)) > tolerance_0))
    {
        return 0.0f;
    }
    var _S5 : f32;
    if((ahead_0 < behind_0))
    {
        _S5 = _S4 - center_0;
    }
    else
    {
        _S5 = center_0 - _S3;
    }
    return _S5;
}

fn gtao_depth_slope_0( texel_1 : vec2<i32>,  step_0 : vec2<i32>,  depth_0 : f32,  tolerance_1 : f32) -> f32
{
    var _S6 : vec2<i32> = vec2<i32>(i32(2)) * step_0;
    return gtao_slope_0(vec2<f32>(DrawnDepth_depth_0(texel_1 - step_0), DrawnDepth_depth_0(texel_1 - _S6)), depth_0, vec2<f32>(DrawnDepth_depth_0(texel_1 + step_0), DrawnDepth_depth_0(texel_1 + _S6)), tolerance_1);
}

fn fullscreen_uv_to_ndc_0( uv_0 : vec2<f32>) -> vec2<f32>
{
    return vec2<f32>(uv_0.x * 2.0f - 1.0f, 1.0f - uv_0.y * 2.0f);
}

fn DrawnDepth_position_0( texel_2 : vec2<i32>,  depth_1 : f32) -> vec3<f32>
{
    var at_0 : vec4<f32> = (((vec4<f32>(fullscreen_uv_to_ndc_0((vec2<f32>(texel_2) + vec2<f32>(0.5f)) / vec2<f32>(occlusionFrame_0.view_0.size_0.xy)), depth_1, 1.0f)) * (mat4x4<f32>(occlusionCamera_0.clip_to_world_1.data_0[i32(0)][i32(0)], occlusionCamera_0.clip_to_world_1.data_0[i32(1)][i32(0)], occlusionCamera_0.clip_to_world_1.data_0[i32(2)][i32(0)], occlusionCamera_0.clip_to_world_1.data_0[i32(3)][i32(0)], occlusionCamera_0.clip_to_world_1.data_0[i32(0)][i32(1)], occlusionCamera_0.clip_to_world_1.data_0[i32(1)][i32(1)], occlusionCamera_0.clip_to_world_1.data_0[i32(2)][i32(1)], occlusionCamera_0.clip_to_world_1.data_0[i32(3)][i32(1)], occlusionCamera_0.clip_to_world_1.data_0[i32(0)][i32(2)], occlusionCamera_0.clip_to_world_1.data_0[i32(1)][i32(2)], occlusionCamera_0.clip_to_world_1.data_0[i32(2)][i32(2)], occlusionCamera_0.clip_to_world_1.data_0[i32(3)][i32(2)], occlusionCamera_0.clip_to_world_1.data_0[i32(0)][i32(3)], occlusionCamera_0.clip_to_world_1.data_0[i32(1)][i32(3)], occlusionCamera_0.clip_to_world_1.data_0[i32(2)][i32(3)], occlusionCamera_0.clip_to_world_1.data_0[i32(3)][i32(3)]))));
    return at_0.xyz / vec3<f32>(at_0.w);
}

fn gtao_normal_0( texel_3 : vec2<i32>,  depth_2 : f32,  nearness_0 : f32,  p_0 : vec3<f32>,  eye_1 : vec3<f32>) -> vec3<f32>
{
    const right_0 : vec2<i32> = vec2<i32>(i32(1), i32(0));
    const down_0 : vec2<i32> = vec2<i32>(i32(0), i32(1));
    var tolerance_2 : f32 = 0.0099999997764825821f * nearness_0;
    var n_0 : vec3<f32> = normalize(cross(DrawnDepth_position_0(texel_3 + right_0, depth_2 + gtao_depth_slope_0(texel_3, right_0, depth_2, tolerance_2)) - p_0, DrawnDepth_position_0(texel_3 + down_0, depth_2 + gtao_depth_slope_0(texel_3, down_0, depth_2, tolerance_2)) - p_0));
    var _S7 : vec3<f32>;
    if(((dot(n_0, p_0 - eye_1)) > 0.0f))
    {
        _S7 = - n_0;
    }
    else
    {
        _S7 = n_0;
    }
    return _S7;
}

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
    var _S8 : u32;
    if((tracerInfo_0.instance_count_0) == u32(0))
    {
        _S8 = u32(4294967295);
    }
    else
    {
        _S8 = tracerInfo_0.tlas_root_0;
    }
    return _S8;
}

fn nudge_0( c_0 : f32) -> f32
{
    var _S9 : f32;
    if(((abs(c_0)) > 1.00000000317107685e-30f))
    {
        _S9 = c_0;
    }
    else
    {
        if((c_0 < 0.0f))
        {
            _S9 = -1.00000000317107685e-30f;
        }
        else
        {
            _S9 = 1.00000000317107685e-30f;
        }
    }
    return _S9;
}

fn safe_inverse_0( d_0 : vec3<f32>) -> vec3<f32>
{
    return vec3<f32>(1.0f / nudge_0(d_0.x), 1.0f / nudge_0(d_0.y), 1.0f / nudge_0(d_0.z));
}

fn longest_axis_0( d_1 : vec3<f32>) -> u32
{
    var a_0 : vec3<f32> = abs(d_1);
    var _S10 : f32 = a_0.z;
    var _S11 : f32 = a_0.x;
    var _S12 : bool;
    if((_S10 >= _S11))
    {
        _S12 = (_S10 >= (a_0.y));
    }
    else
    {
        _S12 = false;
    }
    var _S13 : u32;
    if(_S12)
    {
        _S13 = u32(2);
    }
    else
    {
        if((_S11 >= (a_0.y)))
        {
            _S13 = u32(0);
        }
        else
        {
            _S13 = u32(1);
        }
    }
    return _S13;
}

fn axis_last_0( v_0 : vec3<f32>,  axis_1 : u32) -> vec3<f32>
{
    var _S14 : vec3<f32>;
    if(axis_1 == u32(2))
    {
        _S14 = v_0;
    }
    else
    {
        if(axis_1 == u32(0))
        {
            _S14 = v_0.yzx;
        }
        else
        {
            _S14 = v_0.zxy;
        }
    }
    return _S14;
}

fn level_ray_0( origin_2 : vec3<f32>,  direction_2 : vec3<f32>) -> LevelRay_0
{
    var ray_0 : LevelRay_0;
    ray_0.origin_1 = origin_2;
    ray_0.direction_1 = direction_2;
    var _S15 : vec3<f32> = safe_inverse_0(direction_2);
    ray_0.inv_0 = _S15;
    var _S16 : u32 = longest_axis_0(direction_2);
    ray_0.axis_0 = _S16;
    var steep_0 : f32 = axis_last_0(_S15, _S16).z;
    ray_0.slant_0 = vec3<f32>(axis_last_0(direction_2, _S16).xy * vec2<f32>(steep_0), steep_0);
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

fn box_entry_0( node_1 : BvhNode_0,  origin_3 : vec3<f32>,  inv_1 : vec3<f32>,  tmin_1 : f32,  tmax_2 : f32) -> f32
{
    var t0_0 : vec3<f32> = (node_1.lo_0 - origin_3) * inv_1;
    var t1_0 : vec3<f32> = (node_1.hi_0 - origin_3) * inv_1;
    var _S17 : vec3<f32> = min(t0_0, t1_0);
    var _S18 : vec3<f32> = max(t0_0, t1_0);
    var _S19 : f32 = max(max(_S17.x, _S17.y), max(_S17.z, tmin_1));
    var _S20 : f32;
    if((_S19 <= (min(min(_S18.x, _S18.y), min(_S18.z, tmax_2)) * 1.0000009536743164f)))
    {
        _S20 = _S19;
    }
    else
    {
        _S20 = 3.00000000549775576e+38f;
    }
    return _S20;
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

fn load_instance_0( index_2 : u32) -> TraceInstance_0
{
    var base_0 : u32 = tracerInfo_0.instance_base_0 + index_2 * u32(8);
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

fn transform_point_0( rows_0 : array<vec4<f32>, i32(3)>,  p_1 : vec3<f32>) -> vec3<f32>
{
    var h_0 : vec4<f32> = vec4<f32>(p_1, 1.0f);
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

fn seen_corner_0( ray_2 : LevelRay_0,  p_2 : vec3<f32>) -> vec3<f32>
{
    var c_2 : vec3<f32> = axis_last_0(p_2 - ray_2.origin_1, ray_2.axis_0);
    var _S21 : f32 = c_2.z;
    return vec3<f32>(c_2.xy - ray_2.slant_0.xy * vec2<f32>(_S21), _S21 * ray_2.slant_0.z);
}

fn edge_side_0( a_2 : vec2<f32>,  b_1 : vec2<f32>) -> f32
{
    var _S22 : f32 = b_1.x;
    var _S23 : f32 = a_2.x;
    var turned_0 : bool;
    if((_S22 < _S23))
    {
        turned_0 = true;
    }
    else
    {
        if(_S22 == _S23)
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
    var last_1 : vec2<f32>;
    if(turned_0)
    {
        last_1 = a_2;
    }
    else
    {
        last_1 = b_1;
    }
    var area_0 : f32 = first_1.x * last_1.y - first_1.y * last_1.x;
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
    var a_3 : vec3<f32> = seen_corner_0(ray_3, p0_1);
    var b_2 : vec3<f32> = seen_corner_0(ray_3, p1_1);
    var c_3 : vec3<f32> = seen_corner_0(ray_3, p2_1);
    var _S24 : vec2<f32> = b_2.xy;
    var _S25 : vec2<f32> = c_3.xy;
    var _S26 : f32 = edge_side_0(_S24, _S25);
    var _S27 : vec2<f32> = a_3.xy;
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
    return vec3<f32>(dot(w_0, vec3<f32>(a_3.z, b_2.z, c_3.z)) * inv_2, vec2<f32>(_S28, _S29) * vec2<f32>(inv_2));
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

fn load_material_0( index_3 : u32) -> TraceMaterial_0
{
    var base_1 : u32 = tracerInfo_0.material_base_0 + index_3 * u32(20);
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
    var _S31 : u32 = base_1 + u32(20);
    m_0.dielectric_0 = tracerRecords_0[_S31 - u32(6)];
    m_0.lobes_0 = tracerRecords_0[_S31 - u32(5)];
    m_0.sheen_0 = tracerRecords_0[_S31 - u32(4)];
    m_0.glass_0 = tracerRecords_0[_S31 - u32(3)];
    m_0.absorption_0 = tracerRecords_0[_S31 - u32(2)];
    m_0.film_0 = tracerRecords_0[_S31 - u32(1)];
    return m_0;
}

fn blend_faces_away_0( at_1 : BvhCandidate_0,  material_flags_0 : u32) -> bool
{
    var _S32 : bool;
    if(((material_flags_0 & (u32(4)))) == u32(0))
    {
        _S32 = !at_1.front_0;
    }
    else
    {
        _S32 = false;
    }
    if(_S32)
    {
        _S32 = (((load_instance_0(at_1.instance_3).flags_0) & (u32(2)))) == u32(0);
    }
    else
    {
        _S32 = false;
    }
    return _S32;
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
    var _S33 : f32 = e_0.x;
    var _S34 : f32 = e_0.y;
    var _S35 : f32 = 1.0f - abs(_S33) - abs(_S34);
    var v_2 : vec3<f32> = vec3<f32>(_S33, _S34, _S35);
    var _S36 : f32 = max(- _S35, 0.0f);
    var _S37 : f32;
    if((_S33 >= 0.0f))
    {
        _S37 = - _S36;
    }
    else
    {
        _S37 = _S36;
    }
    v_2[i32(0)] = v_2[i32(0)] + _S37;
    if(((v_2.y) >= 0.0f))
    {
        _S37 = - _S36;
    }
    else
    {
        _S37 = _S36;
    }
    v_2[i32(1)] = v_2[i32(1)] + _S37;
    return normalize(v_2);
}

fn unpack_unorm2_0( bits_1 : u32) -> vec2<f32>
{
    return vec2<f32>(f32((bits_1 & (u32(65535)))), f32((bits_1 >> (u32(16))))) / vec2<f32>(65535.0f);
}

fn load_vertex_0( index_4 : u32) -> TraceVertex_0
{
    var a_4 : vec4<u32> = tracerVertices_0[index_4];
    var b_3 : vec4<u32> = tracerVertexExtras_0[index_4];
    var v_3 : TraceVertex_0;
    v_3.normal_0 = oct_decode_0(unpack_snorm2_0(a_4.x));
    var _S38 : u32 = a_4.y;
    var handedness_0 : f32;
    if(((_S38 & (u32(65536)))) != u32(0))
    {
        handedness_0 = -1.0f;
    }
    else
    {
        handedness_0 = 1.0f;
    }
    v_3.tangent_0 = vec4<f32>(oct_decode_0(unpack_snorm2_0((_S38 & (u32(4294901759))))), handedness_0);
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
    var _S39 : vec4<f32>;
    if(slot_1 == u32(2))
    {
        _S39 = vec4<f32>(0.5f, 0.5f, 1.0f, 1.0f);
    }
    else
    {
        _S39 = vec4<f32>(1.0f, 1.0f, 1.0f, 1.0f);
    }
    return _S39;
}

fn transform_uv_0( uv_1 : vec2<f32>,  row0_0 : vec3<f32>,  row1_0 : vec3<f32>) -> vec2<f32>
{
    var _S40 : vec3<f32> = vec3<f32>(uv_1, 1.0f);
    return vec2<f32>(dot(_S40, row0_0), dot(_S40, row1_0));
}

fn material_slot_uv_0( material_0 : u32,  m_2 : TraceMaterial_0,  slot_2 : u32,  uvs_0 : vec4<f32>) -> vec2<f32>
{
    var uv_2 : vec2<f32>;
    if((((((m_2.flags_1) >> ((u32(4) + slot_2)))) & (u32(1)))) != u32(0))
    {
        uv_2 = uvs_0.zw;
    }
    else
    {
        uv_2 = uvs_0.xy;
    }
    var base_2 : u32 = tracerInfo_0.material_base_0 + material_0 * u32(20) + u32(4) + u32(2) * slot_2;
    return transform_uv_0(uv_2, tracerRecords_0[base_2].xyz, tracerRecords_0[base_2 + u32(1)].xyz);
}

fn slot_is_srgb_0( slot_3 : u32) -> bool
{
    var _S41 : bool;
    if(slot_3 == u32(0))
    {
        _S41 = true;
    }
    else
    {
        _S41 = slot_3 == u32(3);
    }
    return _S41;
}

fn slot_layer_size_0( slot_4 : u32) -> f32
{
    var _S42 : u32;
    if(slot_is_srgb_0(slot_4))
    {
        _S42 = tracerInfo_0.srgb_layer_size_0;
    }
    else
    {
        _S42 = tracerInfo_0.linear_layer_size_0;
    }
    return f32(_S42);
}

fn wrap_coordinate_0( c_4 : f32,  mode_0 : u32,  half_texel_0 : f32) -> f32
{
    var _S43 : bool = mode_0 == u32(1);
    var _S44 : f32;
    if(_S43)
    {
        _S44 = 1.0f - abs(fract(c_4 * 0.5f) * 2.0f - 1.0f);
    }
    else
    {
        _S44 = c_4;
    }
    var _S45 : bool;
    if(_S43)
    {
        _S45 = true;
    }
    else
    {
        _S45 = mode_0 == u32(2);
    }
    if(_S45)
    {
        _S44 = clamp(_S44, half_texel_0, 1.0f - half_texel_0);
    }
    return _S44;
}

fn read_slot_layer_0( m_3 : TraceMaterial_0,  slot_5 : u32,  uv_3 : vec2<f32>,  level_0 : f32) -> vec4<f32>
{
    var half_texel_1 : f32 = 0.5f * min(exp2(ceil(level_0)) / slot_layer_size_0(slot_5), 1.0f);
    var wrap_0 : u32 = ((m_3.flags_1) >> ((u32(9) + u32(4) * slot_5)));
    var at_2 : vec3<f32> = vec3<f32>(wrap_coordinate_0(uv_3.x, (wrap_0 & (u32(3))), half_texel_1), wrap_coordinate_0(uv_3.y, (((wrap_0 >> (u32(2)))) & (u32(3))), half_texel_1), f32(material_layer_0(m_3, slot_5)));
    var nearest_0 : bool = (((((m_3.layers_0.z) >> ((u32(16) + slot_5)))) & (u32(1)))) != u32(0);
    var _S46 : vec4<f32>;
    if(slot_is_srgb_0(slot_5))
    {
        if(nearest_0)
        {
            _S46 = (textureSampleLevel((tracerSrgbLayers_0), (tracerNearestSampler_0), ((at_2)).xy, i32(((at_2)).z), (level_0)));
        }
        else
        {
            _S46 = (textureSampleLevel((tracerSrgbLayers_0), (tracerLinearSampler_0), ((at_2)).xy, i32(((at_2)).z), (level_0)));
        }
        return _S46;
    }
    if(nearest_0)
    {
        _S46 = (textureSampleLevel((tracerLinearLayers_0), (tracerNearestSampler_0), ((at_2)).xy, i32(((at_2)).z), (level_0)));
    }
    else
    {
        _S46 = (textureSampleLevel((tracerLinearLayers_0), (tracerLinearSampler_0), ((at_2)).xy, i32(((at_2)).z), (level_0)));
    }
    return _S46;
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
    var drawn_1 : f32 = f32(((mix_bits_0((choice_0 ^ ((mix_bits_0((primitive_1 ^ ((mix_bits_0(mesh_1)))))))))) >> (u32(8)))) / 1.6777216e+07f;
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
        fixed_chance_0 = drawn_1;
    }
    return (fixed_chance_0 >= alpha_0);
}

fn alpha_masked_out_0( alpha_mode_0 : i32,  alpha_1 : f32,  cutoff_0 : f32) -> bool
{
    var _S47 : bool;
    if(alpha_mode_0 == i32(1))
    {
        _S47 = (alpha_1 < cutoff_0);
    }
    else
    {
        _S47 = false;
    }
    return _S47;
}

fn alpha_lets_through_0( at_3 : BvhCandidate_0,  blends_1 : u32) -> bool
{
    var tri_1 : vec4<u32> = tracerTriangles_0[at_3.triangle_3];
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
    var _S48 : bool;
    if(mode_1 != i32(1))
    {
        _S48 = !blended_0;
    }
    else
    {
        _S48 = false;
    }
    if(_S48)
    {
        return false;
    }
    if(blended_0)
    {
        _S48 = blend_faces_away_0(at_3, m_5.flags_1);
    }
    else
    {
        _S48 = false;
    }
    if(_S48)
    {
        return true;
    }
    var _S49 : f32 = at_3.barycentrics_1.x;
    var _S50 : f32 = at_3.barycentrics_1.y;
    var _S51 : f32 = 1.0f - _S49 - _S50;
    var a_5 : TraceVertex_0 = load_vertex_0(tri_1.x);
    var b_4 : TraceVertex_0 = load_vertex_0(tri_1.y);
    var c_5 : TraceVertex_0 = load_vertex_0(tri_1.z);
    var alpha_2 : f32 = m_5.base_color_0.w * (a_5.color_0.w * _S51 + b_4.color_0.w * _S49 + c_5.color_0.w * _S50) * sample_material_finest_0(material_2, m_5, u32(0), vec4<f32>(a_5.uv0_0, a_5.uv1_0) * vec4<f32>(_S51) + vec4<f32>(b_4.uv0_0, b_4.uv1_0) * vec4<f32>(_S49) + vec4<f32>(c_5.uv0_0, c_5.uv1_0) * vec4<f32>(_S50)).w;
    if(blended_0)
    {
        blended_0 = passes_blend_0(blends_1, at_3.instance_3, at_3.triangle_3, alpha_2);
    }
    else
    {
        blended_0 = alpha_masked_out_0(mode_1, alpha_2, m_5.alpha_cutoff_0);
    }
    return blended_0;
}

fn TracerBvh_lets_through_0( candidate_0 : BvhCandidate_0,  ray_4 : TraceRay_0) -> bool
{
    return alpha_lets_through_0(candidate_0, ray_4.blends_0);
}

fn walk_bvh_0( ray_5 : TraceRay_0,  any_hit_0 : bool) -> TraceHit_0
{
    var blas_floor_0 : u32;
    var level_1 : LevelRay_0;
    var best_1 : TraceHit_0 = trace_miss_0(ray_5.tmax_0);
    var _S52 : u32 = TracerBvh_top_root_0();
    if(_S52 == u32(4294967295))
    {
        return best_1;
    }
    var world_0 : LevelRay_0 = level_ray_0(ray_5.origin_0, ray_5.direction_0);
    var stack_0 : array<u32, i32(96)>;
    var _S53 : BvhNode_0 = TracerBvh_node_0(_S52, false);
    var live_0 : bool = ((box_entry_0(_S53, world_0.origin_1, world_0.inv_0, ray_5.tmin_0, best_1.t_0)) < 3.00000000549775576e+38f);
    var node_2 : BvhNode_0 = _S53;
    var blas_floor_1 : u32 = u32(4294967295);
    var level_2 : LevelRay_0 = world_0;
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
        var _S54 : BvhNode_0 = node_2;
        var _S55 : bool;
        var node_3 : BvhNode_0;
        var blas_floor_2 : u32;
        var blas_floor_3 : u32;
        var level_3 : LevelRay_0;
        if((node_2.count_0) == u32(0))
        {
            var _S56 : BvhNode_0 = node_2;
            var _S57 : bool = blas_floor_1 != u32(4294967295);
            var _S58 : BvhNode_0 = TracerBvh_node_0(node_2.first_0, _S57);
            var _S59 : u32 = node_2.first_0 + u32(1);
            var _S60 : BvhNode_0 = TracerBvh_node_0(_S59, _S57);
            var ta_0 : f32 = box_entry_0(_S58, level_2.origin_1, level_2.inv_0, ray_5.tmin_0, best_1.t_0);
            var tb_0 : f32 = box_entry_0(_S60, level_2.origin_1, level_2.inv_0, ray_5.tmin_0, best_1.t_0);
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
                    _S55 = (sp_0 < u32(96));
                }
                else
                {
                    _S55 = false;
                }
                if(_S55)
                {
                    var _S61 : u32 = sp_0;
                    if(flip_0)
                    {
                        blas_floor_2 = _S56.first_0;
                    }
                    else
                    {
                        blas_floor_2 = _S59;
                    }
                    stack_0[_S61] = blas_floor_2;
                    sp_0 = sp_0 + u32(1);
                }
                if(flip_0)
                {
                    node_2 = _S60;
                }
                else
                {
                    node_2 = _S58;
                }
                continue;
            }
            blas_floor_2 = blas_floor_1;
            level_3 = level_2;
            node_3 = node_2;
        }
        else
        {
            if(blas_floor_1 == u32(4294967295))
            {
                var _S62 : BvhNode_0 = node_2;
                var _S63 : BvhEntry_0 = TracerBvh_enter_0(node_2.first_0, ray_5);
                var level_4 : LevelRay_0 = level_ray_0(_S63.origin_4, _S63.direction_3);
                var _S64 : BvhNode_0 = TracerBvh_node_0(_S63.root_0, true);
                if(((box_entry_0(_S64, level_4.origin_1, level_4.inv_0, ray_5.tmin_0, best_1.t_0)) < 3.00000000549775576e+38f))
                {
                    node_2 = _S64;
                    blas_floor_1 = sp_0;
                    level_2 = level_4;
                    instance_5 = _S62.first_0;
                    continue;
                }
                blas_floor_2 = sp_0;
                level_3 = level_4;
                node_3 = _S64;
                blas_floor_3 = _S62.first_0;
            }
            else
            {
                blas_floor_2 = u32(0);
                loop
                {
                    if((blas_floor_2 < (_S54.count_0)))
                    {
                    }
                    else
                    {
                        break;
                    }
                    var triangle_5 : u32 = node_2.first_0 + blas_floor_2;
                    var _S65 : BvhCorners_0 = TracerBvh_corners_0(triangle_5);
                    var hit_1 : vec3<f32> = intersect_triangle_0(level_2, _S65.p0_0, _S65.p1_0, _S65.p2_0);
                    var _S66 : f32 = hit_1.x;
                    if((_S66 < (ray_5.tmin_0)))
                    {
                        _S55 = true;
                    }
                    else
                    {
                        _S55 = !trace_closer_0(_S66, instance_5, triangle_5, best_1);
                    }
                    if(_S55)
                    {
                        blas_floor_2 = blas_floor_2 + u32(1);
                        continue;
                    }
                    if(_S65.masked_0)
                    {
                        if(TracerBvh_lets_through_0(BvhCandidate_x24init_0(instance_5, triangle_5, hit_1.yz, ((dot(cross(_S65.p1_0 - _S65.p0_0, _S65.p2_0 - _S65.p0_0), level_2.direction_1)) < 0.0f)), ray_5))
                        {
                            blas_floor_2 = blas_floor_2 + u32(1);
                            continue;
                        }
                    }
                    best_1.t_0 = _S66;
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
                level_3 = level_2;
                node_3 = node_2;
                blas_floor_3 = instance_5;
            }
            instance_5 = blas_floor_3;
        }
        blas_floor_3 = blas_floor_2;
        var level_5 : LevelRay_0 = level_3;
        var node_4 : BvhNode_0 = node_3;
        var sp_1 : u32 = sp_0;
        loop
        {
            if(sp_1 == blas_floor_3)
            {
                blas_floor_0 = u32(4294967295);
                level_1 = world_0;
            }
            else
            {
                blas_floor_0 = blas_floor_3;
                level_1 = level_5;
            }
            if(sp_1 == u32(0))
            {
                live_0 = false;
                node_2 = node_4;
                sp_0 = sp_1;
                break;
            }
            var sp_2 : u32 = sp_1 - u32(1);
            var _S67 : BvhNode_0 = TracerBvh_node_0(stack_0[sp_2], blas_floor_0 != u32(4294967295));
            if(((box_entry_0(_S67, level_1.origin_1, level_1.inv_0, ray_5.tmin_0, best_1.t_0)) < 3.00000000549775576e+38f))
            {
                live_0 = true;
                node_2 = _S67;
                sp_0 = sp_2;
                break;
            }
            blas_floor_3 = blas_floor_0;
            level_5 = level_1;
            node_4 = _S67;
            sp_1 = sp_2;
        }
        blas_floor_1 = blas_floor_0;
        level_2 = level_1;
    }
    return best_1;
}

struct PathRng_0
{
     seed_0 : u32,
     index_5 : u32,
     dimension_0 : u32,
};

fn PathRng_x24init_0( seed_1 : u32,  index_6 : u32,  dimension_1 : u32) -> PathRng_0
{
    var _S68 : PathRng_0;
    _S68.seed_0 = seed_1;
    _S68.index_5 = index_6;
    _S68.dimension_0 = dimension_1;
    return _S68;
}

fn path_rng_seed_0( pixel_index_0 : u32,  stream_0 : u32) -> PathRng_0
{
    return PathRng_x24init_0(mix_bits_0(pixel_index_0), stream_0, u32(0));
}

fn owen_scramble_0( x_1 : u32,  seed_2 : u32) -> u32
{
    var _S69 : u32 = reverseBits(x_1);
    var _S70 : u32 = (((_S69 ^ ((_S69 * u32(1025551850))))) + seed_2) * ((((seed_2 >> (u32(16)))) | (u32(1))));
    var _S71 : u32 = (_S70 ^ ((_S70 * u32(89287766))));
    return reverseBits((_S71 ^ ((_S71 * u32(1403136100)))));
}

fn sobol_second_0( index_7 : u32) -> u32
{
    var x_2 : u32 = reverseBits(index_7);
    var x_3 : u32 = (x_2 ^ (((x_2 << (u32(16))))));
    var x_4 : u32 = (x_3 ^ (((((x_3 & (u32(16711935)))) << (u32(8))))));
    var x_5 : u32 = (x_4 ^ (((((x_4 & (u32(252645135)))) << (u32(4))))));
    var x_6 : u32 = (x_5 ^ (((((x_5 & (u32(858993459)))) << (u32(2))))));
    return (x_6 ^ (((((x_6 & (u32(1431655765)))) << (u32(1))))));
}

fn rng_next_0( rng_0 : ptr<function, PathRng_0>) -> f32
{
    var pair_0 : u32 = mix_bits_0((((*rng_0).seed_0) ^ ((mix_bits_0((((*rng_0).dimension_0) >> (u32(1))))))));
    var index_8 : u32 = owen_scramble_0((*rng_0).index_5, pair_0);
    var second_0 : bool = ((((*rng_0).dimension_0) & (u32(1)))) != u32(0);
    var bits_2 : u32;
    if(second_0)
    {
        bits_2 = sobol_second_0(index_8);
    }
    else
    {
        bits_2 = reverseBits(index_8);
    }
    (*rng_0).dimension_0 = (*rng_0).dimension_0 + u32(1);
    var _S72 : u32;
    if(second_0)
    {
        _S72 = u32(2);
    }
    else
    {
        _S72 = u32(1);
    }
    return f32(owen_scramble_0(bits_2, mix_bits_0((pair_0 ^ (_S72))))) / 4.294967296e+09f;
}

fn rng_next_pair_0( rng_1 : ptr<function, PathRng_0>) -> vec2<f32>
{
    (*rng_1).dimension_0 = (*rng_1).dimension_0 + ((((*rng_1).dimension_0) & (u32(1))));
    var x_7 : f32 = rng_next_0(&((*rng_1)));
    var _S73 : f32 = rng_next_0(&((*rng_1)));
    return vec2<f32>(x_7, _S73);
}

fn unit_disk_point_0( u_0 : vec2<f32>) -> vec2<f32>
{
    var angle_0 : f32 = 6.2831854820251465f * u_0.y;
    return vec2<f32>(sqrt(u_0.x)) * vec2<f32>(cos(angle_0), sin(angle_0));
}

fn orthonormal_basis_0( n_1 : vec3<f32>,  t_2 : ptr<function, vec3<f32>>,  b_5 : ptr<function, vec3<f32>>)
{
    var _S74 : f32 = n_1.z;
    var s_0 : f32;
    if((_S74 >= 0.0f))
    {
        s_0 = 1.0f;
    }
    else
    {
        s_0 = -1.0f;
    }
    var a_6 : f32 = -1.0f / (s_0 + _S74);
    var _S75 : f32 = n_1.x;
    var _S76 : f32 = n_1.y;
    var c_6 : f32 = _S75 * _S76 * a_6;
    (*t_2) = vec3<f32>(1.0f + s_0 * _S75 * _S75 * a_6, s_0 * c_6, - s_0 * _S75);
    (*b_5) = vec3<f32>(c_6, s_0 + _S76 * _S76 * a_6, - _S76);
    return;
}

fn sun_disk_direction_0( l_0 : vec3<f32>,  tan_radius_0 : f32,  at_4 : vec2<f32>) -> vec3<f32>
{
    var t_3 : vec3<f32>;
    var b_6 : vec3<f32>;
    orthonormal_basis_0(l_0, &(t_3), &(b_6));
    return normalize(l_0 + (t_3 * vec3<f32>(at_4.x) + b_6 * vec3<f32>(at_4.y)) * vec3<f32>(tan_radius_0));
}

fn cosine_direction_0( n_2 : vec3<f32>,  u_1 : vec2<f32>) -> vec3<f32>
{
    var theta_0 : f32 = 6.2831854820251465f * u_1.x;
    var z_0 : f32 = 2.0f * u_1.y - 1.0f;
    var r_0 : f32 = sqrt(max(1.0f - z_0 * z_0, 0.0f));
    var direction_4 : vec3<f32> = n_2 + vec3<f32>(r_0 * cos(theta_0), r_0 * sin(theta_0), z_0);
    var _S77 : vec3<f32>;
    if(((dot(direction_4, direction_4)) < 9.99999993922529029e-09f))
    {
        _S77 = n_2;
    }
    else
    {
        _S77 = direction_4;
    }
    return _S77;
}

fn gtao_falloff_0( distance_0 : f32,  radius_0 : f32) -> f32
{
    return saturate((radius_0 - distance_0) / (radius_0 * 0.61500000953674316f));
}

fn denoise_pack_normal_0( normal_1 : vec3<f32>,  samples_0 : f32) -> u32
{
    var n_3 : vec3<f32> = normal_1 / vec3<f32>(max(abs(normal_1.x) + abs(normal_1.y) + abs(normal_1.z), 9.99999997475242708e-07f));
    var _S78 : vec2<f32> = vec2<f32>(1.0f) - abs(n_3.yx);
    var _S79 : f32;
    if(((n_3.x) < 0.0f))
    {
        _S79 = -1.0f;
    }
    else
    {
        _S79 = 1.0f;
    }
    var _S80 : f32;
    if(((n_3.y) < 0.0f))
    {
        _S80 = -1.0f;
    }
    else
    {
        _S80 = 1.0f;
    }
    var folded_0 : vec2<f32> = _S78 * vec2<f32>(_S79, _S80);
    var _S81 : vec2<f32>;
    if(((n_3.z) < 0.0f))
    {
        _S81 = folded_0;
    }
    else
    {
        _S81 = n_3.xy;
    }
    var _S82 : vec2<f32> = vec2<f32>(2047.0f);
    var _S83 : vec2<u32> = vec2<u32>(round(_S81 * _S82 + _S82));
    return ((((_S83.x) | ((((_S83.y) << (u32(12))))))) | (((u32(min(samples_0, 255.0f)) << (u32(24))))));
}

fn occlusion_pack_0( open_0 : vec2<f32>,  normal_2 : vec3<f32>) -> vec2<u32>
{
    return vec2<u32>(pack2x16float(open_0), denoise_pack_normal_0(normal_2, 0.0f));
}

fn gtao_nearness_0( depth_3 : f32,  infinity_0 : f32) -> f32
{
    return max(depth_3 - infinity_0, 1.00000001168609742e-07f);
}

fn occlusion_ray_0( origin_5 : vec3<f32>,  direction_5 : vec3<f32>,  reach_0 : f32) -> TraceRay_0
{
    var ray_6 : TraceRay_0;
    ray_6.origin_0 = origin_5;
    ray_6.tmin_0 = 0.0010000000474974513f;
    ray_6.direction_0 = direction_5;
    ray_6.tmax_0 = reach_0;
    ray_6.blends_0 = u32(0);
    return ray_6;
}

fn trace_any_0( ray_7 : TraceRay_0) -> bool
{
    return (walk_bvh_0(ray_7, true).instance_0) != u32(4294967295);
}

fn TracerOcclusionScene_blocked_0( origin_6 : vec3<f32>,  direction_6 : vec3<f32>,  reach_1 : f32) -> bool
{
    return trace_any_0(occlusion_ray_0(origin_6, direction_6, reach_1));
}

fn trace_closest_0( ray_8 : TraceRay_0) -> TraceHit_0
{
    return walk_bvh_0(ray_8, false);
}

fn TracerOcclusionScene_nearest_0( origin_7 : vec3<f32>,  direction_7 : vec3<f32>,  reach_2 : f32) -> f32
{
    var hit_2 : TraceHit_0 = trace_closest_0(occlusion_ray_0(origin_7, direction_7, reach_2));
    var _S84 : f32;
    if((hit_2.instance_0) == u32(4294967295))
    {
        _S84 = reach_2;
    }
    else
    {
        _S84 = hit_2.t_0;
    }
    return _S84;
}

fn occlusion_sample_0( _S85 : vec3<f32>,  _S86 : vec3<f32>,  _S87 : u32,  _S88 : u32) -> vec2<f32>
{
    var rng_2 : PathRng_0 = path_rng_seed_0(_S87, _S88);
    var at_sun_0 : vec2<f32> = rng_next_pair_0(&(rng_2));
    var at_sky_0 : vec2<f32> = rng_next_pair_0(&(rng_2));
    var open_1 : vec2<f32> = vec2<f32>(1.0f);
    var _S89 : vec4<f32> = occlusionFrame_0.sun_0;
    var _S90 : f32 = occlusionFrame_0.sun_0.w;
    if((_S90 >= 0.0f))
    {
        var l_1 : vec3<f32> = sun_disk_direction_0(_S89.xyz, _S90, unit_disk_point_0(at_sun_0));
        var lit_0 : bool = ((dot(_S86, l_1)) > 0.0f);
        var lit_1 : bool;
        if(lit_0)
        {
            lit_1 = !TracerOcclusionScene_blocked_0(_S85, l_1, 10000.0f);
        }
        else
        {
            lit_1 = lit_0;
        }
        var _S91 : f32;
        if(lit_1)
        {
            _S91 = 1.0f;
        }
        else
        {
            _S91 = 0.0f;
        }
        open_1[i32(0)] = _S91;
    }
    var _S92 : f32 = occlusionFrame_0.sky_0.x;
    if((_S92 > 0.0f))
    {
        open_1[i32(1)] = 1.0f - gtao_falloff_0(TracerOcclusionScene_nearest_0(_S85, normalize(cosine_direction_0(_S86, at_sky_0)), _S92), _S92);
    }
    return open_1;
}

fn occlusion_found_0( _S93 : vec3<f32>,  _S94 : vec2<i32>) -> vec2<u32>
{
    var _S95 : f32 = DrawnDepth_depth_0(_S94);
    if((_S95 <= 0.0f))
    {
        return occlusion_pack_0(vec2<f32>(1.0f), vec3<f32>(0.0f, 0.0f, 1.0f));
    }
    var _S96 : vec3<f32> = DrawnDepth_position_0(_S94, _S95);
    var _S97 : vec3<f32> = gtao_normal_0(_S94, _S95, gtao_nearness_0(_S95, occlusionFrame_0.sky_0.y), _S96, _S93);
    var _S98 : vec3<f32> = _S96 + _S97 * vec3<f32>((9.9999997473787516e-05f + 0.00019999999494757503f * length(_S96 - _S93)));
    var _S99 : u32 = u32(_S94.y) * occlusionFrame_0.view_0.size_0.x + u32(_S94.x);
    var _S100 : u32 = max(occlusionFrame_0.view_0.size_0.z, u32(1));
    var _S101 : vec2<f32> = vec2<f32>(0.0f);
    var i_0 : u32 = u32(0);
    var open_2 : vec2<f32> = _S101;
    loop
    {
        if((i_0 < _S100))
        {
        }
        else
        {
            break;
        }
        var open_3 : vec2<f32> = open_2 + occlusion_sample_0(_S98, _S97, _S99, occlusionFrame_0.drawn_0.x + i_0);
        i_0 = i_0 + u32(1);
        open_2 = open_3;
    }
    return occlusion_pack_0(open_2 / vec2<f32>(f32(_S100)), _S97);
}

@compute
@workgroup_size(8, 8, 1)
fn cs_occlusion_rays(@builtin(global_invocation_id) id_0 : vec3<u32>)
{
    var size_1 : vec2<u32> = occlusionFrame_0.view_0.size_0.xy;
    var pixel_0 : vec2<u32> = id_0.xy + occlusionFrame_0.drawn_0.zw;
    if((any(((pixel_0 >= size_1)))))
    {
        return;
    }
    occlusionFound_0[pixel_0.y * size_1.x + pixel_0.x] = occlusion_found_0(occlusionCamera_0.eye_0.xyz, vec2<i32>(pixel_0));
    return;
}

