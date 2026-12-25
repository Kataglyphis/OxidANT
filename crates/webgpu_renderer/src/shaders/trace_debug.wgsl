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
    @align(4) flags_0 : u32,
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

struct BvhNode_0
{
     lo_0 : vec3<f32>,
     first_0 : u32,
     hi_0 : vec3<f32>,
     count_0 : u32,
};

fn load_node_0( index_0 : u32) -> BvhNode_0
{
    var a_0 : vec4<f32> = tracerRecords_0[index_0];
    var b_0 : vec4<f32> = tracerNodeMax_0[index_0];
    var node_0 : BvhNode_0;
    node_0.lo_0 = a_0.xyz;
    node_0.first_0 = (bitcast<u32>((a_0.w)));
    node_0.hi_0 = b_0.xyz;
    node_0.count_0 = (bitcast<u32>((b_0.w)));
    return node_0;
}

fn TracerBvh_node_0( index_1 : u32,  in_mesh_0 : bool) -> BvhNode_0
{
    return load_node_0(index_1);
}

fn box_entry_0( node_1 : BvhNode_0,  origin_1 : vec3<f32>,  inv_0 : vec3<f32>,  tmin_1 : f32,  tmax_2 : f32) -> f32
{
    var t0_0 : vec3<f32> = (node_1.lo_0 - origin_1) * inv_0;
    var t1_0 : vec3<f32> = (node_1.hi_0 - origin_1) * inv_0;
    var _S3 : vec3<f32> = min(t0_0, t1_0);
    var _S4 : vec3<f32> = max(t0_0, t1_0);
    var _S5 : f32 = max(max(_S3.x, _S3.y), max(_S3.z, tmin_1));
    var _S6 : f32;
    if((_S5 <= (min(min(_S4.x, _S4.y), min(_S4.z, tmax_2)) * 1.0000003576278687f)))
    {
        _S6 = _S5;
    }
    else
    {
        _S6 = 3.00000000549775576e+38f;
    }
    return _S6;
}

struct BvhEntry_0
{
     origin_2 : vec3<f32>,
     direction_1 : vec3<f32>,
     root_0 : u32,
};

struct TraceInstance_0
{
     world_to_object_0 : array<vec4<f32>, i32(3)>,
     object_to_world_0 : array<vec4<f32>, i32(3)>,
     blas_root_0 : u32,
     flags_1 : u32,
     primitive_0 : u32,
     mesh_0 : u32,
};

fn load_instance_0( index_2 : u32) -> TraceInstance_0
{
    var base_0 : u32 = tracerInfo_0.instance_base_0 + index_2 * u32(7);
    var inst_0 : TraceInstance_0;
    inst_0.world_to_object_0[i32(0)] = tracerRecords_0[base_0];
    inst_0.world_to_object_0[i32(1)] = tracerRecords_0[base_0 + u32(1)];
    inst_0.world_to_object_0[i32(2)] = tracerRecords_0[base_0 + u32(2)];
    inst_0.object_to_world_0[i32(0)] = tracerRecords_0[base_0 + u32(3)];
    inst_0.object_to_world_0[i32(1)] = tracerRecords_0[base_0 + u32(4)];
    inst_0.object_to_world_0[i32(2)] = tracerRecords_0[base_0 + u32(5)];
    var tail_0 : vec4<u32> = (bitcast<vec4<u32>>((tracerRecords_0[base_0 + u32(6)])));
    inst_0.blas_root_0 = tail_0.x;
    inst_0.flags_1 = tail_0.y;
    inst_0.primitive_0 = tail_0.z;
    inst_0.mesh_0 = tail_0.w;
    return inst_0;
}

fn transform_point_0( rows_0 : array<vec4<f32>, i32(3)>,  p_0 : vec3<f32>) -> vec3<f32>
{
    var h_0 : vec4<f32> = vec4<f32>(p_0, 1.0f);
    return vec3<f32>(dot(rows_0[i32(0)], h_0), dot(rows_0[i32(1)], h_0), dot(rows_0[i32(2)], h_0));
}

fn transform_vector_0( rows_1 : array<vec4<f32>, i32(3)>,  v_0 : vec3<f32>) -> vec3<f32>
{
    return vec3<f32>(dot(rows_1[i32(0)].xyz, v_0), dot(rows_1[i32(1)].xyz, v_0), dot(rows_1[i32(2)].xyz, v_0));
}

fn TracerBvh_enter_0( instance_1 : u32,  ray_0 : TraceRay_0) -> BvhEntry_0
{
    var inst_1 : TraceInstance_0 = load_instance_0(instance_1);
    var entry_0 : BvhEntry_0;
    entry_0.origin_2 = transform_point_0(inst_1.world_to_object_0, ray_0.origin_0);
    entry_0.direction_1 = transform_vector_0(inst_1.world_to_object_0, ray_0.direction_0);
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

fn intersect_triangle_0( o_0 : vec3<f32>,  d_1 : vec3<f32>,  p0_1 : vec3<f32>,  p1_1 : vec3<f32>,  p2_1 : vec3<f32>) -> vec3<f32>
{
    var e1_0 : vec3<f32> = p1_1 - p0_1;
    var e2_0 : vec3<f32> = p2_1 - p0_1;
    var p_1 : vec3<f32> = cross(d_1, e2_0);
    var det_0 : f32 = dot(e1_0, p_1);
    const miss_0 : vec3<f32> = vec3<f32>(-1.0f, 0.0f, 0.0f);
    if(det_0 == 0.0f)
    {
        return miss_0;
    }
    var inv_1 : f32 = 1.0f / det_0;
    var s_0 : vec3<f32> = o_0 - p0_1;
    var u_0 : f32 = dot(s_0, p_1) * inv_1;
    var _S7 : bool;
    if((u_0 < 0.0f))
    {
        _S7 = true;
    }
    else
    {
        _S7 = (u_0 > 1.0f);
    }
    if(_S7)
    {
        return miss_0;
    }
    var q_0 : vec3<f32> = cross(s_0, e1_0);
    var v_1 : f32 = dot(d_1, q_0) * inv_1;
    if((v_1 < 0.0f))
    {
        _S7 = true;
    }
    else
    {
        _S7 = ((u_0 + v_1) > 1.0f);
    }
    if(_S7)
    {
        return miss_0;
    }
    return vec3<f32>(dot(e2_0, q_0) * inv_1, u_0, v_1);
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
    var _S8 : BvhCandidate_0;
    _S8.instance_3 = instance_4;
    _S8.triangle_3 = triangle_4;
    _S8.barycentrics_1 = barycentrics_2;
    _S8.front_0 = front_1;
    return _S8;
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
     flags_2 : u32,
     layers_0 : vec3<u32>,
     dielectric_0 : vec4<f32>,
     lobes_0 : vec4<f32>,
     sheen_0 : vec4<f32>,
};

fn load_material_0( index_3 : u32) -> TraceMaterial_0
{
    var base_1 : u32 = tracerInfo_0.material_base_0 + index_3 * u32(17);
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
    m_0.flags_2 = words_0.x;
    m_0.layers_0 = words_0.yzw;
    var _S9 : u32 = base_1 + u32(17);
    m_0.dielectric_0 = tracerRecords_0[_S9 - u32(3)];
    m_0.lobes_0 = tracerRecords_0[_S9 - u32(2)];
    m_0.sheen_0 = tracerRecords_0[_S9 - u32(1)];
    return m_0;
}

fn blend_faces_away_0( at_0 : BvhCandidate_0,  material_flags_0 : u32) -> bool
{
    var _S10 : bool;
    if(((material_flags_0 & (u32(4)))) == u32(0))
    {
        _S10 = !at_0.front_0;
    }
    else
    {
        _S10 = false;
    }
    if(_S10)
    {
        _S10 = (((load_instance_0(at_0.instance_3).flags_1) & (u32(2)))) == u32(0);
    }
    else
    {
        _S10 = false;
    }
    return _S10;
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
    var _S11 : f32 = e_0.x;
    var _S12 : f32 = e_0.y;
    var _S13 : f32 = 1.0f - abs(_S11) - abs(_S12);
    var v_2 : vec3<f32> = vec3<f32>(_S11, _S12, _S13);
    var _S14 : f32 = max(- _S13, 0.0f);
    var _S15 : f32;
    if((_S11 >= 0.0f))
    {
        _S15 = - _S14;
    }
    else
    {
        _S15 = _S14;
    }
    v_2[i32(0)] = v_2[i32(0)] + _S15;
    if(((v_2.y) >= 0.0f))
    {
        _S15 = - _S14;
    }
    else
    {
        _S15 = _S14;
    }
    v_2[i32(1)] = v_2[i32(1)] + _S15;
    return normalize(v_2);
}

fn unpack_unorm2_0( bits_1 : u32) -> vec2<f32>
{
    return vec2<f32>(f32((bits_1 & (u32(65535)))), f32((bits_1 >> (u32(16))))) / vec2<f32>(65535.0f);
}

fn load_vertex_0( index_4 : u32) -> TraceVertex_0
{
    var a_1 : vec4<u32> = tracerVertices_0[index_4];
    var b_1 : vec4<u32> = tracerVertexExtras_0[index_4];
    var v_3 : TraceVertex_0;
    v_3.normal_0 = oct_decode_0(unpack_snorm2_0(a_1.x));
    var _S16 : u32 = a_1.y;
    var handedness_0 : f32;
    if(((_S16 & (u32(65536)))) != u32(0))
    {
        handedness_0 = -1.0f;
    }
    else
    {
        handedness_0 = 1.0f;
    }
    v_3.tangent_0 = vec4<f32>(oct_decode_0(unpack_snorm2_0((_S16 & (u32(4294901759))))), handedness_0);
    v_3.uv0_0 = (bitcast<vec2<f32>>((a_1.zw)));
    v_3.uv1_0 = (bitcast<vec2<f32>>((b_1.xy)));
    v_3.color_0 = vec4<f32>(unpack_unorm2_0(b_1.z), unpack_unorm2_0(b_1.w));
    return v_3;
}

struct SlotTexel_0
{
     layer_0 : u32,
     srgb_0 : bool,
     nearest_0 : bool,
     coord_0 : vec3<f32>,
};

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

fn transform_uv_0( uv_0 : vec2<f32>,  row0_0 : vec3<f32>,  row1_0 : vec3<f32>) -> vec2<f32>
{
    var _S17 : vec3<f32> = vec3<f32>(uv_0, 1.0f);
    return vec2<f32>(dot(_S17, row0_0), dot(_S17, row1_0));
}

fn material_slot_uv_0( material_0 : u32,  m_2 : TraceMaterial_0,  slot_1 : u32,  uvs_0 : vec4<f32>) -> vec2<f32>
{
    var uv_1 : vec2<f32>;
    if((((((m_2.flags_2) >> ((u32(4) + slot_1)))) & (u32(1)))) != u32(0))
    {
        uv_1 = uvs_0.zw;
    }
    else
    {
        uv_1 = uvs_0.xy;
    }
    var base_2 : u32 = tracerInfo_0.material_base_0 + material_0 * u32(17) + u32(4) + u32(2) * slot_1;
    return transform_uv_0(uv_1, tracerRecords_0[base_2].xyz, tracerRecords_0[base_2 + u32(1)].xyz);
}

fn wrap_coordinate_0( c_2 : f32,  mode_0 : u32,  half_texel_0 : f32) -> f32
{
    var _S18 : bool = mode_0 == u32(1);
    var _S19 : f32;
    if(_S18)
    {
        _S19 = 1.0f - abs(fract(c_2 * 0.5f) * 2.0f - 1.0f);
    }
    else
    {
        _S19 = c_2;
    }
    var _S20 : bool;
    if(_S18)
    {
        _S20 = true;
    }
    else
    {
        _S20 = mode_0 == u32(2);
    }
    if(_S20)
    {
        _S19 = clamp(_S19, half_texel_0, 1.0f - half_texel_0);
    }
    return _S19;
}

fn slot_texel_0( material_1 : u32,  m_3 : TraceMaterial_0,  slot_2 : u32,  uvs_1 : vec4<f32>,  texel_0 : f32) -> SlotTexel_0
{
    var o_1 : SlotTexel_0;
    o_1.layer_0 = material_layer_0(m_3, slot_2);
    var _S21 : bool;
    if(slot_2 == u32(0))
    {
        _S21 = true;
    }
    else
    {
        _S21 = slot_2 == u32(3);
    }
    o_1.srgb_0 = _S21;
    o_1.nearest_0 = (((((m_3.layers_0.z) >> ((u32(16) + slot_2)))) & (u32(1)))) != u32(0);
    var _S22 : u32;
    if(_S21)
    {
        _S22 = tracerInfo_0.srgb_layer_size_0;
    }
    else
    {
        _S22 = tracerInfo_0.linear_layer_size_0;
    }
    var half_texel_1 : f32 = 0.5f * clamp(texel_0, 1.0f / f32(_S22), 1.0f);
    var wrap_0 : u32 = ((m_3.flags_2) >> ((u32(9) + u32(4) * slot_2)));
    var uv_2 : vec2<f32> = material_slot_uv_0(material_1, m_3, slot_2, uvs_1);
    o_1.coord_0 = vec3<f32>(wrap_coordinate_0(uv_2.x, (wrap_0 & (u32(3))), half_texel_1), wrap_coordinate_0(uv_2.y, (((wrap_0 >> (u32(2)))) & (u32(3))), half_texel_1), f32(o_1.layer_0));
    return o_1;
}

fn slot_fallback_0( slot_3 : u32) -> vec4<f32>
{
    var _S23 : vec4<f32>;
    if(slot_3 == u32(2))
    {
        _S23 = vec4<f32>(0.5f, 0.5f, 1.0f, 1.0f);
    }
    else
    {
        _S23 = vec4<f32>(1.0f, 1.0f, 1.0f, 1.0f);
    }
    return _S23;
}

fn sample_material_finest_0( material_2 : u32,  m_4 : TraceMaterial_0,  slot_4 : u32,  uvs_2 : vec4<f32>) -> vec4<f32>
{
    var at_1 : SlotTexel_0 = slot_texel_0(material_2, m_4, slot_4, uvs_2, 0.0f);
    if((at_1.layer_0) == u32(65535))
    {
        return slot_fallback_0(slot_4);
    }
    var _S24 : vec4<f32>;
    if(at_1.srgb_0)
    {
        if(at_1.nearest_0)
        {
            var _S25 : vec3<f32> = at_1.coord_0;
            _S24 = (textureSampleLevel((tracerSrgbLayers_0), (tracerNearestSampler_0), ((_S25)).xy, i32(((_S25)).z), (0.0f)));
        }
        else
        {
            var _S26 : vec3<f32> = at_1.coord_0;
            _S24 = (textureSampleLevel((tracerSrgbLayers_0), (tracerLinearSampler_0), ((_S26)).xy, i32(((_S26)).z), (0.0f)));
        }
        return _S24;
    }
    if(at_1.nearest_0)
    {
        var _S27 : vec3<f32> = at_1.coord_0;
        _S24 = (textureSampleLevel((tracerLinearLayers_0), (tracerNearestSampler_0), ((_S27)).xy, i32(((_S27)).z), (0.0f)));
    }
    else
    {
        var _S28 : vec3<f32> = at_1.coord_0;
        _S24 = (textureSampleLevel((tracerLinearLayers_0), (tracerLinearSampler_0), ((_S28)).xy, i32(((_S28)).z), (0.0f)));
    }
    return _S24;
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
    var _S29 : bool;
    if(alpha_mode_0 == i32(1))
    {
        _S29 = (alpha_1 < cutoff_0);
    }
    else
    {
        _S29 = false;
    }
    return _S29;
}

fn alpha_lets_through_0( at_2 : BvhCandidate_0,  blends_1 : u32) -> bool
{
    var tri_1 : vec4<u32> = tracerTriangles_0[at_2.triangle_3];
    var material_3 : u32 = ((tri_1.w) & (u32(16777215)));
    var m_5 : TraceMaterial_0 = load_material_0(material_3);
    var mode_1 : i32 = i32(((m_5.flags_2) & (u32(3))));
    var blended_0 : bool;
    if(mode_1 == i32(2))
    {
        blended_0 = blends_1 != u32(0);
    }
    else
    {
        blended_0 = false;
    }
    var _S30 : bool;
    if(mode_1 != i32(1))
    {
        _S30 = !blended_0;
    }
    else
    {
        _S30 = false;
    }
    if(_S30)
    {
        return false;
    }
    if(blended_0)
    {
        _S30 = blend_faces_away_0(at_2, m_5.flags_2);
    }
    else
    {
        _S30 = false;
    }
    if(_S30)
    {
        return true;
    }
    var _S31 : f32 = at_2.barycentrics_1.x;
    var _S32 : f32 = at_2.barycentrics_1.y;
    var _S33 : f32 = 1.0f - _S31 - _S32;
    var a_2 : TraceVertex_0 = load_vertex_0(tri_1.x);
    var b_2 : TraceVertex_0 = load_vertex_0(tri_1.y);
    var c_3 : TraceVertex_0 = load_vertex_0(tri_1.z);
    var alpha_2 : f32 = m_5.base_color_0.w * (a_2.color_0.w * _S33 + b_2.color_0.w * _S31 + c_3.color_0.w * _S32) * sample_material_finest_0(material_3, m_5, u32(0), vec4<f32>(a_2.uv0_0, a_2.uv1_0) * vec4<f32>(_S33) + vec4<f32>(b_2.uv0_0, b_2.uv1_0) * vec4<f32>(_S31) + vec4<f32>(c_3.uv0_0, c_3.uv1_0) * vec4<f32>(_S32)).w;
    if(blended_0)
    {
        blended_0 = passes_blend_0(blends_1, at_2.instance_3, at_2.triangle_3, alpha_2);
    }
    else
    {
        blended_0 = alpha_masked_out_0(mode_1, alpha_2, m_5.alpha_cutoff_0);
    }
    return blended_0;
}

fn TracerBvh_lets_through_0( candidate_0 : BvhCandidate_0,  ray_1 : TraceRay_0) -> bool
{
    return alpha_lets_through_0(candidate_0, ray_1.blends_0);
}

fn walk_bvh_0( ray_2 : TraceRay_0,  any_hit_0 : bool) -> TraceHit_0
{
    var blas_floor_0 : u32;
    var origin_3 : vec3<f32>;
    var inv_2 : vec3<f32>;
    var direction_2 : vec3<f32>;
    var best_1 : TraceHit_0 = trace_miss_0(ray_2.tmax_0);
    var _S34 : u32 = TracerBvh_top_root_0();
    if(_S34 == u32(4294967295))
    {
        return best_1;
    }
    var inv_3 : vec3<f32> = safe_inverse_0(ray_2.direction_0);
    var stack_0 : array<u32, i32(96)>;
    var _S35 : BvhNode_0 = TracerBvh_node_0(_S34, false);
    var live_0 : bool = ((box_entry_0(_S35, ray_2.origin_0, inv_3, ray_2.tmin_0, best_1.t_0)) < 3.00000000549775576e+38f);
    var node_2 : BvhNode_0 = _S35;
    var blas_floor_1 : u32 = u32(4294967295);
    var origin_4 : vec3<f32> = ray_2.origin_0;
    var inv_4 : vec3<f32> = inv_3;
    var direction_3 : vec3<f32> = ray_2.direction_0;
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
        var _S36 : BvhNode_0 = node_2;
        var _S37 : bool;
        var node_3 : BvhNode_0;
        var blas_floor_2 : u32;
        var blas_floor_3 : u32;
        var origin_5 : vec3<f32>;
        var inv_5 : vec3<f32>;
        var direction_4 : vec3<f32>;
        if((node_2.count_0) == u32(0))
        {
            var _S38 : BvhNode_0 = node_2;
            var _S39 : bool = blas_floor_1 != u32(4294967295);
            var _S40 : BvhNode_0 = TracerBvh_node_0(node_2.first_0, _S39);
            var _S41 : u32 = node_2.first_0 + u32(1);
            var _S42 : BvhNode_0 = TracerBvh_node_0(_S41, _S39);
            var ta_0 : f32 = box_entry_0(_S40, origin_4, inv_4, ray_2.tmin_0, best_1.t_0);
            var tb_0 : f32 = box_entry_0(_S42, origin_4, inv_4, ray_2.tmin_0, best_1.t_0);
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
                    _S37 = (sp_0 < u32(96));
                }
                else
                {
                    _S37 = false;
                }
                if(_S37)
                {
                    var _S43 : u32 = sp_0;
                    if(flip_0)
                    {
                        blas_floor_2 = _S38.first_0;
                    }
                    else
                    {
                        blas_floor_2 = _S41;
                    }
                    stack_0[_S43] = blas_floor_2;
                    sp_0 = sp_0 + u32(1);
                }
                if(flip_0)
                {
                    node_2 = _S42;
                }
                else
                {
                    node_2 = _S40;
                }
                continue;
            }
            blas_floor_2 = blas_floor_1;
            origin_5 = origin_4;
            inv_5 = inv_4;
            node_3 = node_2;
            direction_4 = direction_3;
        }
        else
        {
            if(blas_floor_1 == u32(4294967295))
            {
                var _S44 : BvhNode_0 = node_2;
                var _S45 : BvhEntry_0 = TracerBvh_enter_0(node_2.first_0, ray_2);
                var inv_6 : vec3<f32> = safe_inverse_0(_S45.direction_1);
                var _S46 : BvhNode_0 = TracerBvh_node_0(_S45.root_0, true);
                if(((box_entry_0(_S46, _S45.origin_2, inv_6, ray_2.tmin_0, best_1.t_0)) < 3.00000000549775576e+38f))
                {
                    node_2 = _S46;
                    blas_floor_1 = sp_0;
                    origin_4 = _S45.origin_2;
                    inv_4 = inv_6;
                    direction_3 = _S45.direction_1;
                    instance_5 = _S44.first_0;
                    continue;
                }
                blas_floor_2 = sp_0;
                origin_5 = _S45.origin_2;
                inv_5 = inv_6;
                node_3 = _S46;
                direction_4 = _S45.direction_1;
                blas_floor_3 = _S44.first_0;
            }
            else
            {
                blas_floor_2 = u32(0);
                loop
                {
                    if((blas_floor_2 < (_S36.count_0)))
                    {
                    }
                    else
                    {
                        break;
                    }
                    var triangle_5 : u32 = node_2.first_0 + blas_floor_2;
                    var _S47 : BvhCorners_0 = TracerBvh_corners_0(triangle_5);
                    var hit_1 : vec3<f32> = intersect_triangle_0(origin_4, direction_3, _S47.p0_0, _S47.p1_0, _S47.p2_0);
                    var _S48 : f32 = hit_1.x;
                    if((_S48 < (ray_2.tmin_0)))
                    {
                        _S37 = true;
                    }
                    else
                    {
                        _S37 = !trace_closer_0(_S48, instance_5, triangle_5, best_1);
                    }
                    if(_S37)
                    {
                        blas_floor_2 = blas_floor_2 + u32(1);
                        continue;
                    }
                    if(_S47.masked_0)
                    {
                        if(TracerBvh_lets_through_0(BvhCandidate_x24init_0(instance_5, triangle_5, hit_1.yz, ((dot(cross(_S47.p1_0 - _S47.p0_0, _S47.p2_0 - _S47.p0_0), direction_3)) < 0.0f)), ray_2))
                        {
                            blas_floor_2 = blas_floor_2 + u32(1);
                            continue;
                        }
                    }
                    best_1.t_0 = _S48;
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
                origin_5 = origin_4;
                inv_5 = inv_4;
                node_3 = node_2;
                direction_4 = direction_3;
                blas_floor_3 = instance_5;
            }
            instance_5 = blas_floor_3;
        }
        blas_floor_3 = blas_floor_2;
        var origin_6 : vec3<f32> = origin_5;
        var inv_7 : vec3<f32> = inv_5;
        var node_4 : BvhNode_0 = node_3;
        var direction_5 : vec3<f32> = direction_4;
        var sp_1 : u32 = sp_0;
        loop
        {
            if(sp_1 == blas_floor_3)
            {
                blas_floor_0 = u32(4294967295);
                origin_3 = ray_2.origin_0;
                inv_2 = inv_3;
                direction_2 = ray_2.direction_0;
            }
            else
            {
                blas_floor_0 = blas_floor_3;
                origin_3 = origin_6;
                inv_2 = inv_7;
                direction_2 = direction_5;
            }
            if(sp_1 == u32(0))
            {
                live_0 = false;
                node_2 = node_4;
                sp_0 = sp_1;
                break;
            }
            var sp_2 : u32 = sp_1 - u32(1);
            var _S49 : BvhNode_0 = TracerBvh_node_0(stack_0[sp_2], blas_floor_0 != u32(4294967295));
            if(((box_entry_0(_S49, origin_3, inv_2, ray_2.tmin_0, best_1.t_0)) < 3.00000000549775576e+38f))
            {
                live_0 = true;
                node_2 = _S49;
                sp_0 = sp_2;
                break;
            }
            blas_floor_3 = blas_floor_0;
            origin_6 = origin_3;
            inv_7 = inv_2;
            node_4 = _S49;
            direction_5 = direction_2;
            sp_1 = sp_2;
        }
        blas_floor_1 = blas_floor_0;
        origin_4 = origin_3;
        inv_4 = inv_2;
        direction_3 = direction_2;
    }
    return best_1;
}

fn debug_ray_0( index_5 : u32) -> TraceRay_0
{
    var _S50 : u32 = index_5 * u32(2);
    var a_3 : vec4<f32> = debugRays_0[_S50];
    var b_3 : vec4<f32> = debugRays_0[_S50 + u32(1)];
    var ray_3 : TraceRay_0;
    ray_3.origin_0 = a_3.xyz;
    ray_3.tmin_0 = a_3.w;
    ray_3.direction_0 = b_3.xyz;
    ray_3.tmax_0 = b_3.w;
    ray_3.blends_0 = u32(0);
    return ray_3;
}

fn trace_closest_0( ray_4 : TraceRay_0) -> TraceHit_0
{
    return walk_bvh_0(ray_4, false);
}

struct RayCone_0
{
     width_0 : f32,
     spread_0 : f32,
};

fn RayCone_x24init_0( width_1 : f32,  spread_1 : f32) -> RayCone_0
{
    var _S51 : RayCone_0;
    _S51.width_0 = width_1;
    _S51.spread_0 = spread_1;
    return _S51;
}

fn transform_normal_0( world_to_object_1 : array<vec4<f32>, i32(3)>,  n_0 : vec3<f32>) -> vec3<f32>
{
    return world_to_object_1[i32(0)].xyz * vec3<f32>(n_0.x) + world_to_object_1[i32(1)].xyz * vec3<f32>(n_0.y) + world_to_object_1[i32(2)].xyz * vec3<f32>(n_0.z);
}

fn uv_step_0( step_0 : vec3<f32>,  edge1_0 : vec3<f32>,  edge2_0 : vec3<f32>,  uv_edge1_0 : vec4<f32>,  uv_edge2_0 : vec4<f32>) -> vec4<f32>
{
    var normal_1 : vec3<f32> = cross(edge1_0, edge2_0);
    var area_0 : f32 = dot(normal_1, normal_1);
    if((area_0 < 1.00000000317107685e-30f))
    {
        return vec4<f32>(0.0f);
    }
    return uv_edge1_0 * vec4<f32>((dot(normal_1, cross(step_0, edge2_0)) / area_0)) + uv_edge2_0 * vec4<f32>((dot(normal_1, cross(edge1_0, step_0)) / area_0));
}

struct UvFootprint_0
{
     across_0 : vec4<f32>,
     along_0 : vec4<f32>,
};

fn cone_footprint_0( cone_0 : RayCone_0,  t_2 : f32,  direction_6 : vec3<f32>,  edge1_1 : vec3<f32>,  edge2_1 : vec3<f32>,  uv_edge1_1 : vec4<f32>,  uv_edge2_1 : vec4<f32>) -> UvFootprint_0
{
    var width_2 : f32 = cone_0.width_0 + cone_0.spread_0 * t_2;
    var normal_2 : vec3<f32> = cross(edge1_1, edge2_1);
    var normal_3 : vec3<f32> = normal_2 * vec3<f32>((1.0f / max(length(normal_2), 9.99999968265522539e-21f)));
    var across_1 : vec3<f32> = cross(normal_3, direction_6);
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
    var along_1 : vec3<f32> = cross(across_3, normal_3) / vec3<f32>(max(abs(dot(normal_3, direction_6)), 0.0099999997764825821f));
    var o_2 : UvFootprint_0;
    o_2.across_0 = uv_step_0(across_3, edge1_1, edge2_1, uv_edge1_1, uv_edge2_1);
    o_2.along_0 = uv_step_0(along_1, edge1_1, edge2_1, uv_edge1_1, uv_edge2_1);
    return o_2;
}

fn shows_front_0( wound_front_0 : bool,  unsure_0 : bool,  normal_4 : vec3<f32>,  to_viewer_0 : vec3<f32>) -> bool
{
    var _S52 : bool;
    if(unsure_0)
    {
        _S52 = ((dot(normal_4, to_viewer_0)) >= 0.0f);
    }
    else
    {
        _S52 = wound_front_0;
    }
    return _S52;
}

struct TraceSurface_0
{
     position_0 : vec3<f32>,
     geometric_normal_0 : vec3<f32>,
     normal_5 : vec3<f32>,
     tangent_1 : vec4<f32>,
     uvs_3 : vec4<f32>,
     footprint_0 : UvFootprint_0,
     color_1 : vec4<f32>,
     material_4 : u32,
     front_face_0 : bool,
};

fn trace_surface_0( ray_5 : TraceRay_0,  hit_2 : TraceHit_0,  cone_1 : RayCone_0) -> TraceSurface_0
{
    var tri_2 : vec4<u32> = tracerTriangles_0[hit_2.triangle_0];
    var inst_2 : TraceInstance_0 = load_instance_0(hit_2.instance_0);
    var _S53 : f32 = hit_2.barycentrics_0.x;
    var _S54 : f32 = hit_2.barycentrics_0.y;
    var _S55 : f32 = 1.0f - _S53 - _S54;
    var _S56 : u32 = tri_2.x;
    var p0_2 : vec3<f32> = trace_position_0(_S56);
    var _S57 : u32 = tri_2.y;
    var p1_2 : vec3<f32> = trace_position_0(_S57);
    var _S58 : u32 = tri_2.z;
    var p2_2 : vec3<f32> = trace_position_0(_S58);
    var a_4 : TraceVertex_0 = load_vertex_0(_S56);
    var b_4 : TraceVertex_0 = load_vertex_0(_S57);
    var c_4 : TraceVertex_0 = load_vertex_0(_S58);
    var s_1 : TraceSurface_0;
    s_1.position_0 = ray_5.origin_0 + ray_5.direction_0 * vec3<f32>(hit_2.t_0);
    var _S59 : vec3<f32> = p1_2 - p0_2;
    var _S60 : vec3<f32> = p2_2 - p0_2;
    s_1.geometric_normal_0 = normalize(transform_normal_0(inst_2.world_to_object_0, cross(_S59, _S60)));
    var n_1 : vec3<f32> = transform_normal_0(inst_2.world_to_object_0, a_4.normal_0 * vec3<f32>(_S55) + b_4.normal_0 * vec3<f32>(_S53) + c_4.normal_0 * vec3<f32>(_S54));
    var _S61 : vec3<f32>;
    if(((dot(n_1, n_1)) > 1.00000000317107685e-30f))
    {
        _S61 = normalize(n_1);
    }
    else
    {
        _S61 = s_1.geometric_normal_0;
    }
    s_1.normal_5 = _S61;
    var _S62 : vec4<f32> = vec4<f32>(_S55);
    var _S63 : vec4<f32> = vec4<f32>(_S53);
    var _S64 : vec4<f32> = vec4<f32>(_S54);
    var t_3 : vec4<f32> = a_4.tangent_0 * _S62 + b_4.tangent_0 * _S63 + c_4.tangent_0 * _S64;
    var tw_0 : vec3<f32> = transform_vector_0(inst_2.object_to_world_0, t_3.xyz);
    var mirror_0 : f32;
    if((((inst_2.flags_1) & (u32(1)))) != u32(0))
    {
        mirror_0 = -1.0f;
    }
    else
    {
        mirror_0 = 1.0f;
    }
    if(((dot(tw_0, tw_0)) > 1.00000000317107685e-30f))
    {
        _S61 = normalize(tw_0);
    }
    else
    {
        _S61 = vec3<f32>(0.0f, 0.0f, 0.0f);
    }
    var _S65 : f32;
    if(((t_3.w) < 0.0f))
    {
        _S65 = -1.0f;
    }
    else
    {
        _S65 = 1.0f;
    }
    s_1.tangent_1 = vec4<f32>(_S61, _S65 * mirror_0);
    var uvs_4 : vec4<f32> = vec4<f32>(a_4.uv0_0, a_4.uv1_0);
    var uv_edge1_2 : vec4<f32> = vec4<f32>(b_4.uv0_0, b_4.uv1_0) - uvs_4;
    var uv_edge2_2 : vec4<f32> = vec4<f32>(c_4.uv0_0, c_4.uv1_0) - uvs_4;
    s_1.uvs_3 = uvs_4 + uv_edge1_2 * _S63 + uv_edge2_2 * _S64;
    s_1.footprint_0 = cone_footprint_0(cone_1, hit_2.t_0, ray_5.direction_0, transform_vector_0(inst_2.object_to_world_0, _S59), transform_vector_0(inst_2.object_to_world_0, _S60), uv_edge1_2, uv_edge2_2);
    s_1.color_1 = a_4.color_0 * _S62 + b_4.color_0 * _S63 + c_4.color_0 * _S64;
    s_1.material_4 = ((tri_2.w) & (u32(16777215)));
    var wound_front_1 : bool = ((dot(s_1.geometric_normal_0, ray_5.direction_0)) < 0.0f);
    var _S66 : bool = shows_front_0(wound_front_1, (((inst_2.flags_1) & (u32(2)))) != u32(0), s_1.normal_5, - ray_5.direction_0);
    s_1.front_face_0 = _S66;
    if(_S66 != wound_front_1)
    {
        s_1.geometric_normal_0 = - s_1.geometric_normal_0;
    }
    return s_1;
}

@compute
@workgroup_size(64, 1, 1)
fn cs_trace_closest(@builtin(global_invocation_id) id_0 : vec3<u32>)
{
    var _S67 : u32 = id_0.x;
    if((_S67 >= (debugParams_0.ray_count_0)))
    {
        return;
    }
    var ray_6 : TraceRay_0 = debug_ray_0(_S67);
    var hit_3 : TraceHit_0 = trace_closest_0(ray_6);
    var out_index_0 : u32 = _S67 * u32(4);
    debugHits_0[out_index_0] = vec4<f32>(hit_3.t_0, (bitcast<f32>((hit_3.instance_0))), (bitcast<f32>((hit_3.triangle_0))), hit_3.barycentrics_0.x);
    if((hit_3.instance_0) == u32(4294967295))
    {
        const _S68 : vec4<f32> = vec4<f32>(0.0f, 0.0f, 0.0f, 0.0f);
        debugHits_0[out_index_0 + u32(1)] = _S68;
        debugHits_0[out_index_0 + u32(2)] = _S68;
        debugHits_0[out_index_0 + u32(3)] = _S68;
        return;
    }
    var s_2 : TraceSurface_0 = trace_surface_0(ray_6, hit_3, RayCone_x24init_0(0.0f, 0.0f));
    var base_3 : vec4<f32> = sample_material_finest_0(s_2.material_4, load_material_0(s_2.material_4), u32(0), s_2.uvs_3);
    var _S69 : u32 = out_index_0 + u32(1);
    var _S70 : f32 = hit_3.barycentrics_0.y;
    var _S71 : f32 = (bitcast<f32>((s_2.material_4)));
    var _S72 : f32;
    if(s_2.front_face_0)
    {
        _S72 = 1.0f;
    }
    else
    {
        _S72 = 0.0f;
    }
    debugHits_0[_S69] = vec4<f32>(_S70, _S71, _S72, s_2.tangent_1.w);
    debugHits_0[out_index_0 + u32(2)] = vec4<f32>(s_2.normal_5, s_2.color_1.w);
    debugHits_0[out_index_0 + u32(3)] = vec4<f32>(s_2.uvs_3.xy, base_3.x, base_3.w);
    return;
}

fn trace_any_0( ray_7 : TraceRay_0) -> bool
{
    return (walk_bvh_0(ray_7, true).instance_0) != u32(4294967295);
}

@compute
@workgroup_size(64, 1, 1)
fn cs_trace_any(@builtin(global_invocation_id) id_1 : vec3<u32>)
{
    var _S73 : u32 = id_1.x;
    if((_S73 >= (debugParams_0.ray_count_0)))
    {
        return;
    }
    var out_index_1 : u32 = _S73 * u32(4);
    var _S74 : f32;
    if(trace_any_0(debug_ray_0(_S73)))
    {
        _S74 = 1.0f;
    }
    else
    {
        _S74 = 0.0f;
    }
    debugHits_0[out_index_1] = vec4<f32>(_S74, 0.0f, 0.0f, 0.0f);
    return;
}

