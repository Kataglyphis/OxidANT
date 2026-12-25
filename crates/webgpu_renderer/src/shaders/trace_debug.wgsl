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
    m_0.flags_1 = words_0.x;
    m_0.layers_0 = words_0.yzw;
    var _S8 : u32 = base_1 + u32(17);
    m_0.dielectric_0 = tracerRecords_0[_S8 - u32(3)];
    m_0.lobes_0 = tracerRecords_0[_S8 - u32(2)];
    m_0.sheen_0 = tracerRecords_0[_S8 - u32(1)];
    return m_0;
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
    var _S9 : f32 = e_0.x;
    var _S10 : f32 = e_0.y;
    var _S11 : f32 = 1.0f - abs(_S9) - abs(_S10);
    var v_2 : vec3<f32> = vec3<f32>(_S9, _S10, _S11);
    var _S12 : f32 = max(- _S11, 0.0f);
    var _S13 : f32;
    if((_S9 >= 0.0f))
    {
        _S13 = - _S12;
    }
    else
    {
        _S13 = _S12;
    }
    v_2[i32(0)] = v_2[i32(0)] + _S13;
    if(((v_2.y) >= 0.0f))
    {
        _S13 = - _S12;
    }
    else
    {
        _S13 = _S12;
    }
    v_2[i32(1)] = v_2[i32(1)] + _S13;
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
    var _S14 : u32 = a_1.y;
    var handedness_0 : f32;
    if(((_S14 & (u32(65536)))) != u32(0))
    {
        handedness_0 = -1.0f;
    }
    else
    {
        handedness_0 = 1.0f;
    }
    v_3.tangent_0 = vec4<f32>(oct_decode_0(unpack_snorm2_0((_S14 & (u32(4294901759))))), handedness_0);
    v_3.uv0_0 = (bitcast<vec2<f32>>((a_1.zw)));
    v_3.uv1_0 = (bitcast<vec2<f32>>((b_1.xy)));
    v_3.color_0 = vec4<f32>(unpack_unorm2_0(b_1.z), unpack_unorm2_0(b_1.w));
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

fn transform_uv_0( uv_0 : vec2<f32>,  row0_0 : vec3<f32>,  row1_0 : vec3<f32>) -> vec2<f32>
{
    var _S15 : vec3<f32> = vec3<f32>(uv_0, 1.0f);
    return vec2<f32>(dot(_S15, row0_0), dot(_S15, row1_0));
}

fn material_slot_uv_0( material_0 : u32,  m_2 : TraceMaterial_0,  slot_1 : u32,  uv0_1 : vec2<f32>,  uv1_1 : vec2<f32>) -> vec2<f32>
{
    var uv_1 : vec2<f32>;
    if((((((m_2.flags_1) >> ((u32(4) + slot_1)))) & (u32(1)))) != u32(0))
    {
        uv_1 = uv1_1;
    }
    else
    {
        uv_1 = uv0_1;
    }
    var base_2 : u32 = tracerInfo_0.material_base_0 + material_0 * u32(17) + u32(4) + u32(2) * slot_1;
    return transform_uv_0(uv_1, tracerRecords_0[base_2].xyz, tracerRecords_0[base_2 + u32(1)].xyz);
}

fn wrap_coordinate_0( c_2 : f32,  mode_0 : u32,  half_texel_0 : f32) -> f32
{
    var _S16 : bool = mode_0 == u32(1);
    var _S17 : f32;
    if(_S16)
    {
        _S17 = 1.0f - abs(fract(c_2 * 0.5f) * 2.0f - 1.0f);
    }
    else
    {
        _S17 = c_2;
    }
    var _S18 : bool;
    if(_S16)
    {
        _S18 = true;
    }
    else
    {
        _S18 = mode_0 == u32(2);
    }
    if(_S18)
    {
        _S17 = clamp(_S17, half_texel_0, 1.0f - half_texel_0);
    }
    return _S17;
}

fn sample_material_slot_0( material_1 : u32,  m_3 : TraceMaterial_0,  slot_2 : u32,  uv0_2 : vec2<f32>,  uv1_2 : vec2<f32>,  lod_0 : f32) -> vec4<f32>
{
    var layer_0 : u32 = material_layer_0(m_3, slot_2);
    var _S19 : vec4<f32>;
    if(layer_0 == u32(65535))
    {
        if(slot_2 == u32(2))
        {
            _S19 = vec4<f32>(0.5f, 0.5f, 1.0f, 1.0f);
        }
        else
        {
            _S19 = vec4<f32>(1.0f, 1.0f, 1.0f, 1.0f);
        }
        return _S19;
    }
    var srgb_0 : bool;
    if(slot_2 == u32(0))
    {
        srgb_0 = true;
    }
    else
    {
        srgb_0 = slot_2 == u32(3);
    }
    var _S20 : u32;
    if(srgb_0)
    {
        _S20 = tracerInfo_0.srgb_layer_size_0;
    }
    else
    {
        _S20 = tracerInfo_0.linear_layer_size_0;
    }
    var half_texel_1 : f32 = 0.5f * exp2(max(lod_0, 0.0f)) / f32(_S20);
    var wrap_0 : u32 = ((m_3.flags_1) >> ((u32(9) + u32(4) * slot_2)));
    var uv_2 : vec2<f32> = material_slot_uv_0(material_1, m_3, slot_2, uv0_2, uv1_2);
    var coord_0 : vec3<f32> = vec3<f32>(wrap_coordinate_0(uv_2.x, (wrap_0 & (u32(3))), half_texel_1), wrap_coordinate_0(uv_2.y, (((wrap_0 >> (u32(2)))) & (u32(3))), half_texel_1), f32(layer_0));
    var nearest_0 : bool = (((((m_3.layers_0.z) >> ((u32(16) + slot_2)))) & (u32(1)))) != u32(0);
    if(srgb_0)
    {
        if(nearest_0)
        {
            _S19 = (textureSampleLevel((tracerSrgbLayers_0), (tracerNearestSampler_0), ((coord_0)).xy, i32(((coord_0)).z), (lod_0)));
        }
        else
        {
            _S19 = (textureSampleLevel((tracerSrgbLayers_0), (tracerLinearSampler_0), ((coord_0)).xy, i32(((coord_0)).z), (lod_0)));
        }
        return _S19;
    }
    if(nearest_0)
    {
        _S19 = (textureSampleLevel((tracerLinearLayers_0), (tracerNearestSampler_0), ((coord_0)).xy, i32(((coord_0)).z), (lod_0)));
    }
    else
    {
        _S19 = (textureSampleLevel((tracerLinearLayers_0), (tracerLinearSampler_0), ((coord_0)).xy, i32(((coord_0)).z), (lod_0)));
    }
    return _S19;
}

fn alpha_masked_out_0( alpha_mode_0 : i32,  alpha_0 : f32,  cutoff_0 : f32) -> bool
{
    var _S21 : bool;
    if(alpha_mode_0 == i32(1))
    {
        _S21 = (alpha_0 < cutoff_0);
    }
    else
    {
        _S21 = false;
    }
    return _S21;
}

fn hit_masked_out_0( tri_1 : vec4<u32>,  barycentrics_1 : vec2<f32>) -> bool
{
    var material_2 : u32 = ((tri_1.w) & (u32(16777215)));
    var m_4 : TraceMaterial_0 = load_material_0(material_2);
    var mode_1 : i32 = i32(((m_4.flags_1) & (u32(3))));
    if(mode_1 != i32(1))
    {
        return false;
    }
    var _S22 : f32 = barycentrics_1.x;
    var _S23 : f32 = barycentrics_1.y;
    var _S24 : f32 = 1.0f - _S22 - _S23;
    var a_2 : TraceVertex_0 = load_vertex_0(tri_1.x);
    var b_2 : TraceVertex_0 = load_vertex_0(tri_1.y);
    var c_3 : TraceVertex_0 = load_vertex_0(tri_1.z);
    var _S25 : vec2<f32> = vec2<f32>(_S24);
    var _S26 : vec2<f32> = vec2<f32>(_S22);
    var _S27 : vec2<f32> = vec2<f32>(_S23);
    return alpha_masked_out_0(mode_1, m_4.base_color_0.w * (a_2.color_0.w * _S24 + b_2.color_0.w * _S22 + c_3.color_0.w * _S23) * sample_material_slot_0(material_2, m_4, u32(0), a_2.uv0_0 * _S25 + b_2.uv0_0 * _S26 + c_3.uv0_0 * _S27, a_2.uv1_0 * _S25 + b_2.uv1_0 * _S26 + c_3.uv1_0 * _S27, 0.0f).w, m_4.alpha_cutoff_0);
}

fn TracerBvh_cut_out_0( triangle_3 : u32,  barycentrics_2 : vec2<f32>) -> bool
{
    return hit_masked_out_0(tracerTriangles_0[triangle_3], barycentrics_2);
}

fn walk_bvh_0( ray_1 : TraceRay_0,  any_hit_0 : bool) -> TraceHit_0
{
    var blas_floor_0 : u32;
    var origin_3 : vec3<f32>;
    var inv_2 : vec3<f32>;
    var direction_2 : vec3<f32>;
    var best_1 : TraceHit_0 = trace_miss_0(ray_1.tmax_0);
    var _S28 : u32 = TracerBvh_top_root_0();
    if(_S28 == u32(4294967295))
    {
        return best_1;
    }
    var inv_3 : vec3<f32> = safe_inverse_0(ray_1.direction_0);
    var stack_0 : array<u32, i32(96)>;
    var _S29 : BvhNode_0 = TracerBvh_node_0(_S28, false);
    var live_0 : bool = ((box_entry_0(_S29, ray_1.origin_0, inv_3, ray_1.tmin_0, best_1.t_0)) < 3.00000000549775576e+38f);
    var node_2 : BvhNode_0 = _S29;
    var blas_floor_1 : u32 = u32(4294967295);
    var origin_4 : vec3<f32> = ray_1.origin_0;
    var inv_4 : vec3<f32> = inv_3;
    var direction_3 : vec3<f32> = ray_1.direction_0;
    var instance_3 : u32 = u32(0);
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
        var _S30 : BvhNode_0 = node_2;
        var _S31 : bool;
        var node_3 : BvhNode_0;
        var blas_floor_2 : u32;
        var blas_floor_3 : u32;
        var origin_5 : vec3<f32>;
        var inv_5 : vec3<f32>;
        var direction_4 : vec3<f32>;
        if((node_2.count_0) == u32(0))
        {
            var _S32 : BvhNode_0 = node_2;
            var _S33 : bool = blas_floor_1 != u32(4294967295);
            var _S34 : BvhNode_0 = TracerBvh_node_0(node_2.first_0, _S33);
            var _S35 : u32 = node_2.first_0 + u32(1);
            var _S36 : BvhNode_0 = TracerBvh_node_0(_S35, _S33);
            var ta_0 : f32 = box_entry_0(_S34, origin_4, inv_4, ray_1.tmin_0, best_1.t_0);
            var tb_0 : f32 = box_entry_0(_S36, origin_4, inv_4, ray_1.tmin_0, best_1.t_0);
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
                    _S31 = (sp_0 < u32(96));
                }
                else
                {
                    _S31 = false;
                }
                if(_S31)
                {
                    var _S37 : u32 = sp_0;
                    if(flip_0)
                    {
                        blas_floor_2 = _S32.first_0;
                    }
                    else
                    {
                        blas_floor_2 = _S35;
                    }
                    stack_0[_S37] = blas_floor_2;
                    sp_0 = sp_0 + u32(1);
                }
                if(flip_0)
                {
                    node_2 = _S36;
                }
                else
                {
                    node_2 = _S34;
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
                var _S38 : BvhNode_0 = node_2;
                var _S39 : BvhEntry_0 = TracerBvh_enter_0(node_2.first_0, ray_1);
                var inv_6 : vec3<f32> = safe_inverse_0(_S39.direction_1);
                var _S40 : BvhNode_0 = TracerBvh_node_0(_S39.root_0, true);
                if(((box_entry_0(_S40, _S39.origin_2, inv_6, ray_1.tmin_0, best_1.t_0)) < 3.00000000549775576e+38f))
                {
                    node_2 = _S40;
                    blas_floor_1 = sp_0;
                    origin_4 = _S39.origin_2;
                    inv_4 = inv_6;
                    direction_3 = _S39.direction_1;
                    instance_3 = _S38.first_0;
                    continue;
                }
                blas_floor_2 = sp_0;
                origin_5 = _S39.origin_2;
                inv_5 = inv_6;
                node_3 = _S40;
                direction_4 = _S39.direction_1;
                blas_floor_3 = _S38.first_0;
            }
            else
            {
                blas_floor_2 = u32(0);
                loop
                {
                    if((blas_floor_2 < (_S30.count_0)))
                    {
                    }
                    else
                    {
                        break;
                    }
                    var triangle_4 : u32 = node_2.first_0 + blas_floor_2;
                    var _S41 : BvhCorners_0 = TracerBvh_corners_0(triangle_4);
                    var hit_1 : vec3<f32> = intersect_triangle_0(origin_4, direction_3, _S41.p0_0, _S41.p1_0, _S41.p2_0);
                    var _S42 : f32 = hit_1.x;
                    if((_S42 < (ray_1.tmin_0)))
                    {
                        _S31 = true;
                    }
                    else
                    {
                        _S31 = !trace_closer_0(_S42, instance_3, triangle_4, best_1);
                    }
                    if(_S31)
                    {
                        blas_floor_2 = blas_floor_2 + u32(1);
                        continue;
                    }
                    var _S43 : bool;
                    if(_S41.masked_0)
                    {
                        _S43 = TracerBvh_cut_out_0(triangle_4, hit_1.yz);
                    }
                    else
                    {
                        _S43 = false;
                    }
                    if(_S43)
                    {
                        blas_floor_2 = blas_floor_2 + u32(1);
                        continue;
                    }
                    best_1.t_0 = _S42;
                    best_1.instance_0 = instance_3;
                    best_1.triangle_0 = triangle_4;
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
                blas_floor_3 = instance_3;
            }
            instance_3 = blas_floor_3;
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
                origin_3 = ray_1.origin_0;
                inv_2 = inv_3;
                direction_2 = ray_1.direction_0;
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
            var _S44 : BvhNode_0 = TracerBvh_node_0(stack_0[sp_2], blas_floor_0 != u32(4294967295));
            if(((box_entry_0(_S44, origin_3, inv_2, ray_1.tmin_0, best_1.t_0)) < 3.00000000549775576e+38f))
            {
                live_0 = true;
                node_2 = _S44;
                sp_0 = sp_2;
                break;
            }
            blas_floor_3 = blas_floor_0;
            origin_6 = origin_3;
            inv_7 = inv_2;
            node_4 = _S44;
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
    var _S45 : u32 = index_5 * u32(2);
    var a_3 : vec4<f32> = debugRays_0[_S45];
    var b_3 : vec4<f32> = debugRays_0[_S45 + u32(1)];
    var ray_2 : TraceRay_0;
    ray_2.origin_0 = a_3.xyz;
    ray_2.tmin_0 = a_3.w;
    ray_2.direction_0 = b_3.xyz;
    ray_2.tmax_0 = b_3.w;
    return ray_2;
}

fn trace_closest_0( ray_3 : TraceRay_0) -> TraceHit_0
{
    return walk_bvh_0(ray_3, false);
}

fn transform_normal_0( world_to_object_1 : array<vec4<f32>, i32(3)>,  n_0 : vec3<f32>) -> vec3<f32>
{
    return world_to_object_1[i32(0)].xyz * vec3<f32>(n_0.x) + world_to_object_1[i32(1)].xyz * vec3<f32>(n_0.y) + world_to_object_1[i32(2)].xyz * vec3<f32>(n_0.z);
}

fn shows_front_0( wound_front_0 : bool,  unsure_0 : bool,  normal_1 : vec3<f32>,  to_viewer_0 : vec3<f32>) -> bool
{
    var _S46 : bool;
    if(unsure_0)
    {
        _S46 = ((dot(normal_1, to_viewer_0)) >= 0.0f);
    }
    else
    {
        _S46 = wound_front_0;
    }
    return _S46;
}

struct TraceSurface_0
{
     position_0 : vec3<f32>,
     geometric_normal_0 : vec3<f32>,
     normal_2 : vec3<f32>,
     tangent_1 : vec4<f32>,
     uv0_3 : vec2<f32>,
     uv1_3 : vec2<f32>,
     color_1 : vec4<f32>,
     material_3 : u32,
     front_face_0 : bool,
};

fn trace_surface_0( ray_4 : TraceRay_0,  hit_2 : TraceHit_0) -> TraceSurface_0
{
    var tri_2 : vec4<u32> = tracerTriangles_0[hit_2.triangle_0];
    var inst_2 : TraceInstance_0 = load_instance_0(hit_2.instance_0);
    var _S47 : f32 = hit_2.barycentrics_0.x;
    var _S48 : f32 = hit_2.barycentrics_0.y;
    var _S49 : f32 = 1.0f - _S47 - _S48;
    var _S50 : u32 = tri_2.x;
    var p0_2 : vec3<f32> = trace_position_0(_S50);
    var _S51 : u32 = tri_2.y;
    var p1_2 : vec3<f32> = trace_position_0(_S51);
    var _S52 : u32 = tri_2.z;
    var p2_2 : vec3<f32> = trace_position_0(_S52);
    var a_4 : TraceVertex_0 = load_vertex_0(_S50);
    var b_4 : TraceVertex_0 = load_vertex_0(_S51);
    var c_4 : TraceVertex_0 = load_vertex_0(_S52);
    var s_1 : TraceSurface_0;
    s_1.position_0 = ray_4.origin_0 + ray_4.direction_0 * vec3<f32>(hit_2.t_0);
    s_1.geometric_normal_0 = normalize(transform_normal_0(inst_2.world_to_object_0, cross(p1_2 - p0_2, p2_2 - p0_2)));
    var n_1 : vec3<f32> = transform_normal_0(inst_2.world_to_object_0, a_4.normal_0 * vec3<f32>(_S49) + b_4.normal_0 * vec3<f32>(_S47) + c_4.normal_0 * vec3<f32>(_S48));
    var _S53 : vec3<f32>;
    if(((dot(n_1, n_1)) > 1.00000000317107685e-30f))
    {
        _S53 = normalize(n_1);
    }
    else
    {
        _S53 = s_1.geometric_normal_0;
    }
    s_1.normal_2 = _S53;
    var _S54 : vec4<f32> = vec4<f32>(_S49);
    var _S55 : vec4<f32> = vec4<f32>(_S47);
    var _S56 : vec4<f32> = vec4<f32>(_S48);
    var t_2 : vec4<f32> = a_4.tangent_0 * _S54 + b_4.tangent_0 * _S55 + c_4.tangent_0 * _S56;
    var tw_0 : vec3<f32> = transform_vector_0(inst_2.object_to_world_0, t_2.xyz);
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
        _S53 = normalize(tw_0);
    }
    else
    {
        _S53 = vec3<f32>(0.0f, 0.0f, 0.0f);
    }
    var _S57 : f32;
    if(((t_2.w) < 0.0f))
    {
        _S57 = -1.0f;
    }
    else
    {
        _S57 = 1.0f;
    }
    s_1.tangent_1 = vec4<f32>(_S53, _S57 * mirror_0);
    var _S58 : vec2<f32> = vec2<f32>(_S49);
    var _S59 : vec2<f32> = vec2<f32>(_S47);
    var _S60 : vec2<f32> = vec2<f32>(_S48);
    s_1.uv0_3 = a_4.uv0_0 * _S58 + b_4.uv0_0 * _S59 + c_4.uv0_0 * _S60;
    s_1.uv1_3 = a_4.uv1_0 * _S58 + b_4.uv1_0 * _S59 + c_4.uv1_0 * _S60;
    s_1.color_1 = a_4.color_0 * _S54 + b_4.color_0 * _S55 + c_4.color_0 * _S56;
    s_1.material_3 = ((tri_2.w) & (u32(16777215)));
    var wound_front_1 : bool = ((dot(s_1.geometric_normal_0, ray_4.direction_0)) < 0.0f);
    var _S61 : bool = shows_front_0(wound_front_1, (((inst_2.flags_0) & (u32(2)))) != u32(0), s_1.normal_2, - ray_4.direction_0);
    s_1.front_face_0 = _S61;
    if(_S61 != wound_front_1)
    {
        s_1.geometric_normal_0 = - s_1.geometric_normal_0;
    }
    return s_1;
}

@compute
@workgroup_size(64, 1, 1)
fn cs_trace_closest(@builtin(global_invocation_id) id_0 : vec3<u32>)
{
    var _S62 : u32 = id_0.x;
    if((_S62 >= (debugParams_0.ray_count_0)))
    {
        return;
    }
    var ray_5 : TraceRay_0 = debug_ray_0(_S62);
    var hit_3 : TraceHit_0 = trace_closest_0(ray_5);
    var out_index_0 : u32 = _S62 * u32(4);
    debugHits_0[out_index_0] = vec4<f32>(hit_3.t_0, (bitcast<f32>((hit_3.instance_0))), (bitcast<f32>((hit_3.triangle_0))), hit_3.barycentrics_0.x);
    if((hit_3.instance_0) == u32(4294967295))
    {
        const _S63 : vec4<f32> = vec4<f32>(0.0f, 0.0f, 0.0f, 0.0f);
        debugHits_0[out_index_0 + u32(1)] = _S63;
        debugHits_0[out_index_0 + u32(2)] = _S63;
        debugHits_0[out_index_0 + u32(3)] = _S63;
        return;
    }
    var s_2 : TraceSurface_0 = trace_surface_0(ray_5, hit_3);
    var base_3 : vec4<f32> = sample_material_slot_0(s_2.material_3, load_material_0(s_2.material_3), u32(0), s_2.uv0_3, s_2.uv1_3, 0.0f);
    var _S64 : u32 = out_index_0 + u32(1);
    var _S65 : f32 = hit_3.barycentrics_0.y;
    var _S66 : f32 = (bitcast<f32>((s_2.material_3)));
    var _S67 : f32;
    if(s_2.front_face_0)
    {
        _S67 = 1.0f;
    }
    else
    {
        _S67 = 0.0f;
    }
    debugHits_0[_S64] = vec4<f32>(_S65, _S66, _S67, s_2.tangent_1.w);
    debugHits_0[out_index_0 + u32(2)] = vec4<f32>(s_2.normal_2, s_2.color_1.w);
    debugHits_0[out_index_0 + u32(3)] = vec4<f32>(s_2.uv0_3, base_3.x, base_3.w);
    return;
}

fn trace_any_0( ray_6 : TraceRay_0) -> bool
{
    return (walk_bvh_0(ray_6, true).instance_0) != u32(4294967295);
}

@compute
@workgroup_size(64, 1, 1)
fn cs_trace_any(@builtin(global_invocation_id) id_1 : vec3<u32>)
{
    var _S68 : u32 = id_1.x;
    if((_S68 >= (debugParams_0.ray_count_0)))
    {
        return;
    }
    var out_index_1 : u32 = _S68 * u32(4);
    var _S69 : f32;
    if(trace_any_0(debug_ray_0(_S68)))
    {
        _S69 = 1.0f;
    }
    else
    {
        _S69 = 0.0f;
    }
    debugHits_0[out_index_1] = vec4<f32>(_S69, 0.0f, 0.0f, 0.0f);
    return;
}

