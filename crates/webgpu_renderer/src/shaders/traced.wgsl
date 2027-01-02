struct TraceTile_std140_0
{
    @align(16) rect_0 : vec4<u32>,
    @align(16) samples_0 : vec4<u32>,
};

@binding(2) @group(0) var<uniform> traceTile_0 : TraceTile_std140_0;
struct _MatrixStorage_float4x4_ColMajorstd140_0
{
    @align(16) data_0 : array<vec4<f32>, i32(4)>,
};

struct CloudParams_std140_0
{
    @align(16) cloudMeshScale_0 : vec4<f32>,
    @align(16) cloudMeshOffset_0 : vec4<f32>,
    @align(16) cloudParameters_0 : vec4<f32>,
    @align(16) cloudLightMarch_0 : vec4<f32>,
};

struct FogParams_std140_0
{
    @align(16) air_0 : vec4<f32>,
    @align(16) sky_0 : vec4<f32>,
    @align(16) eye_0 : vec4<f32>,
    @align(16) axis_0 : vec4<f32>,
    @align(16) corner_0 : vec4<f32>,
    @align(16) across_0 : vec4<f32>,
    @align(16) down_0 : vec4<f32>,
    @align(16) to_sun_0 : vec4<f32>,
    @align(16) sun_0 : vec4<f32>,
    @align(16) far_takes_0 : vec4<f32>,
    @align(16) far_molecules_0 : vec4<f32>,
    @align(16) far_haze_0 : vec4<f32>,
    @align(16) far_glow_0 : vec4<f32>,
};

struct SkyVisibilityGrid_std140_0
{
    @align(16) across_1 : vec4<f32>,
    @align(16) up_0 : vec4<f32>,
    @align(16) along_0 : vec4<f32>,
    @align(16) extent_cell_0 : vec4<f32>,
};

struct TraceFrame_std140_0
{
    @align(16) size_0 : vec4<u32>,
    @align(16) inv_view_proj_0 : _MatrixStorage_float4x4_ColMajorstd140_0,
    @align(16) light_dir_0 : vec4<f32>,
    @align(16) light_radiance_0 : vec4<f32>,
    @align(16) furnace_0 : vec4<f32>,
    @align(16) view_proj_0 : _MatrixStorage_float4x4_ColMajorstd140_0,
    @align(16) lights_0 : vec4<u32>,
    @align(16) sky_turn_0 : vec4<f32>,
    @align(16) sky_ground_0 : vec4<f32>,
    @align(16) cloud_shadow_gate_0 : vec4<f32>,
    @align(16) cloud_params_0 : CloudParams_std140_0,
    @align(16) fog_0 : FogParams_std140_0,
    @align(16) seen_0 : SkyVisibilityGrid_std140_0,
};

@binding(0) @group(0) var<uniform> traceFrame_0 : TraceFrame_std140_0;
@binding(1) @group(2) var tracerSkybox_0 : texture_cube<f32>;

@binding(5) @group(2) var tracerIblSampler_0 : sampler;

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

@binding(5) @group(1) var tracerSrgbLayers_0 : texture_2d_array<f32>;

@binding(8) @group(1) var tracerNearestSampler_0 : sampler;

@binding(7) @group(1) var tracerLinearSampler_0 : sampler;

@binding(6) @group(1) var tracerLinearLayers_0 : texture_2d_array<f32>;

@binding(1) @group(1) var<storage, read> tracerTriangles_0 : array<vec4<u32>>;

@binding(2) @group(1) var<storage, read> tracerPositions_0 : array<vec4<f32>>;

@binding(3) @group(1) var<storage, read> tracerVertices_0 : array<vec4<u32>>;

@binding(10) @group(1) var<storage, read> tracerVertexExtras_0 : array<vec4<u32>>;

@binding(0) @group(2) var<storage, read> tracerLights_0 : array<vec4<f32>>;

@binding(3) @group(2) var tracerPrefiltered_0 : texture_cube<f32>;

@binding(10) @group(2) var tracerSkyTable_0 : texture_2d<f32>;

@binding(1) @group(0) var<storage, read_write> traceAccumulation_0 : array<vec4<f32>>;

@binding(9) @group(1) var<storage, read> tracerNodeMax_0 : array<vec4<f32>>;

@binding(2) @group(2) var tracerIrradiance_0 : texture_cube<f32>;

@binding(4) @group(2) var tracerBrdfLut_0 : texture_2d<f32>;

@binding(6) @group(2) var tracerCloudShadow_0 : texture_2d<f32>;

@binding(7) @group(2) var tracerSkyView_0 : texture_2d<f32>;

@binding(8) @group(2) var tracerFogVolume_0 : texture_3d<f32>;

@binding(9) @group(2) var tracerSkyVisibility_0 : texture_3d<f32>;

struct SurfaceLayers_0
{
     coat_0 : f32,
     coat_roughness_0 : f32,
     coat_normal_0 : vec3<f32>,
     coat_energy_0 : vec2<f32>,
     sheen_0 : vec3<f32>,
     sheen_roughness_0 : f32,
     sheen_seen_0 : f32,
     anisotropy_0 : f32,
     stretch_0 : vec3<f32>,
     stretch_alpha_0 : vec2<f32>,
     transmission_0 : f32,
     through_alpha_0 : f32,
     thickness_0 : f32,
     bend_0 : f32,
     dispersion_0 : f32,
     absorption_0 : vec3<f32>,
     through_0 : vec3<f32>,
     film_0 : f32,
     film_ior_0 : f32,
     film_thickness_0 : f32,
     film_seen_0 : vec4<f32>,
};

struct TracedSurface_0
{
     position_0 : vec3<f32>,
     face_normal_0 : vec3<f32>,
     normal_0 : vec3<f32>,
     albedo_0 : vec3<f32>,
     emissive_0 : vec3<f32>,
     metallic_0 : f32,
     dielectric_0 : vec4<f32>,
     roughness_0 : f32,
     occlusion_0 : f32,
     coverage_0 : f32,
     unlit_0 : bool,
     layers_0 : SurfaceLayers_0,
     emitter_density_0 : f32,
};

struct LightSample_0
{
     radiance_0 : vec3<f32>,
     l_0 : vec3<f32>,
     distance_0 : f32,
     blends_0 : u32,
     glass_0 : u32,
     panes_0 : u32,
};

struct RayCone_0
{
     width_0 : f32,
     spread_0 : f32,
};

struct TracedSegment_0
{
     origin_0 : vec3<f32>,
     tmin_0 : f32,
     direction_0 : vec3<f32>,
     tmax_0 : f32,
     cone_0 : RayCone_0,
     blends_1 : u32,
};

fn goes_through_0( layers_1 : SurfaceLayers_0,  n_0 : vec3<f32>,  l_1 : vec3<f32>) -> bool
{
    var _S1 : bool;
    if(((layers_1.transmission_0) > 0.0f))
    {
        _S1 = ((dot(n_0, l_1)) < 0.0f);
    }
    else
    {
        _S1 = false;
    }
    return _S1;
}

fn ray_start_0( s_0 : TracedSurface_0,  l_2 : vec3<f32>) -> vec3<f32>
{
    var side_0 : f32;
    if(goes_through_0(s_0.layers_0, s_0.normal_0, l_2))
    {
        side_0 = -1.0f;
    }
    else
    {
        side_0 = 1.0f;
    }
    return s_0.position_0 + s_0.face_normal_0 * vec3<f32>((9.9999997473787516e-05f * side_0));
}

fn medium_along_0( layers_2 : SurfaceLayers_0,  n_1 : vec3<f32>,  l_3 : vec3<f32>,  medium_0 : vec3<f32>) -> vec3<f32>
{
    var _S2 : bool;
    if(goes_through_0(layers_2, n_1, l_3))
    {
        _S2 = ((layers_2.thickness_0) > 0.0f);
    }
    else
    {
        _S2 = false;
    }
    var _S3 : vec3<f32>;
    if(_S2)
    {
        _S3 = layers_2.absorption_0;
    }
    else
    {
        _S3 = medium_0;
    }
    return _S3;
}

struct TraceRay_0
{
     origin_1 : vec3<f32>,
     tmin_1 : f32,
     direction_1 : vec3<f32>,
     tmax_1 : f32,
     blends_2 : u32,
};

struct TraceHit_0
{
     t_0 : f32,
     instance_0 : u32,
     triangle_0 : u32,
     barycentrics_0 : vec2<f32>,
};

struct LevelRay_0
{
     origin_2 : vec3<f32>,
     direction_2 : vec3<f32>,
     inv_0 : vec3<f32>,
     slant_0 : vec3<f32>,
     axis_1 : u32,
};

fn trace_miss_0( tmax_2 : f32) -> TraceHit_0
{
    var hit_0 : TraceHit_0;
    hit_0.t_0 = tmax_2;
    hit_0.instance_0 = u32(4294967295);
    hit_0.triangle_0 = u32(0);
    hit_0.barycentrics_0 = vec2<f32>(0.0f, 0.0f);
    return hit_0;
}

fn TracerBvh_top_root_0() -> u32
{
    var _S4 : u32;
    if((tracerInfo_0.instance_count_0) == u32(0))
    {
        _S4 = u32(4294967295);
    }
    else
    {
        _S4 = tracerInfo_0.tlas_root_0;
    }
    return _S4;
}

fn nudge_0( c_0 : f32) -> f32
{
    var _S5 : f32;
    if(((abs(c_0)) > 1.00000000317107685e-30f))
    {
        _S5 = c_0;
    }
    else
    {
        if((c_0 < 0.0f))
        {
            _S5 = -1.00000000317107685e-30f;
        }
        else
        {
            _S5 = 1.00000000317107685e-30f;
        }
    }
    return _S5;
}

fn safe_inverse_0( d_0 : vec3<f32>) -> vec3<f32>
{
    return vec3<f32>(1.0f / nudge_0(d_0.x), 1.0f / nudge_0(d_0.y), 1.0f / nudge_0(d_0.z));
}

fn longest_axis_0( d_1 : vec3<f32>) -> u32
{
    var a_0 : vec3<f32> = abs(d_1);
    var _S6 : f32 = a_0.z;
    var _S7 : f32 = a_0.x;
    var _S8 : bool;
    if((_S6 >= _S7))
    {
        _S8 = (_S6 >= (a_0.y));
    }
    else
    {
        _S8 = false;
    }
    var _S9 : u32;
    if(_S8)
    {
        _S9 = u32(2);
    }
    else
    {
        if((_S7 >= (a_0.y)))
        {
            _S9 = u32(0);
        }
        else
        {
            _S9 = u32(1);
        }
    }
    return _S9;
}

fn axis_last_0( v_0 : vec3<f32>,  axis_2 : u32) -> vec3<f32>
{
    var _S10 : vec3<f32>;
    if(axis_2 == u32(2))
    {
        _S10 = v_0;
    }
    else
    {
        if(axis_2 == u32(0))
        {
            _S10 = v_0.yzx;
        }
        else
        {
            _S10 = v_0.zxy;
        }
    }
    return _S10;
}

fn level_ray_0( origin_3 : vec3<f32>,  direction_3 : vec3<f32>) -> LevelRay_0
{
    var ray_0 : LevelRay_0;
    ray_0.origin_2 = origin_3;
    ray_0.direction_2 = direction_3;
    var _S11 : vec3<f32> = safe_inverse_0(direction_3);
    ray_0.inv_0 = _S11;
    var _S12 : u32 = longest_axis_0(direction_3);
    ray_0.axis_1 = _S12;
    var steep_0 : f32 = axis_last_0(_S11, _S12).z;
    ray_0.slant_0 = vec3<f32>(axis_last_0(direction_3, _S12).xy * vec2<f32>(steep_0), steep_0);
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

fn box_entry_0( node_1 : BvhNode_0,  origin_4 : vec3<f32>,  inv_1 : vec3<f32>,  tmin_2 : f32,  tmax_3 : f32) -> f32
{
    var t0_0 : vec3<f32> = (node_1.lo_0 - origin_4) * inv_1;
    var t1_0 : vec3<f32> = (node_1.hi_0 - origin_4) * inv_1;
    var _S13 : vec3<f32> = min(t0_0, t1_0);
    var _S14 : vec3<f32> = max(t0_0, t1_0);
    var _S15 : f32 = max(max(_S13.x, _S13.y), max(_S13.z, tmin_2));
    var _S16 : f32;
    if((_S15 <= (min(min(_S14.x, _S14.y), min(_S14.z, tmax_3)) * 1.0000009536743164f)))
    {
        _S16 = _S15;
    }
    else
    {
        _S16 = 3.00000000549775576e+38f;
    }
    return _S16;
}

struct BvhEntry_0
{
     origin_5 : vec3<f32>,
     direction_4 : vec3<f32>,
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

fn transform_vector_0( rows_1 : array<vec4<f32>, i32(3)>,  v_1 : vec3<f32>) -> vec3<f32>
{
    return vec3<f32>(dot(rows_1[i32(0)].xyz, v_1), dot(rows_1[i32(1)].xyz, v_1), dot(rows_1[i32(2)].xyz, v_1));
}

fn TracerBvh_enter_0( instance_1 : u32,  ray_1 : TraceRay_0) -> BvhEntry_0
{
    var inst_1 : TraceInstance_0 = load_instance_0(instance_1);
    var entry_0 : BvhEntry_0;
    entry_0.origin_5 = transform_point_0(inst_1.world_to_object_0, ray_1.origin_1);
    entry_0.direction_4 = transform_vector_0(inst_1.world_to_object_0, ray_1.direction_1);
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

fn seen_corner_0( ray_2 : LevelRay_0,  p_1 : vec3<f32>) -> vec3<f32>
{
    var c_2 : vec3<f32> = axis_last_0(p_1 - ray_2.origin_2, ray_2.axis_1);
    var _S17 : f32 = c_2.z;
    return vec3<f32>(c_2.xy - ray_2.slant_0.xy * vec2<f32>(_S17), _S17 * ray_2.slant_0.z);
}

fn edge_side_0( a_2 : vec2<f32>,  b_1 : vec2<f32>) -> f32
{
    var _S18 : f32 = b_1.x;
    var _S19 : f32 = a_2.x;
    var turned_0 : bool;
    if((_S18 < _S19))
    {
        turned_0 = true;
    }
    else
    {
        if(_S18 == _S19)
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

fn intersect_triangle_0( ray_3 : LevelRay_0,  p0_1 : vec3<f32>,  p1_1 : vec3<f32>,  p2_1 : vec3<f32>) -> vec3<f32>
{
    var a_3 : vec3<f32> = seen_corner_0(ray_3, p0_1);
    var b_2 : vec3<f32> = seen_corner_0(ray_3, p1_1);
    var c_3 : vec3<f32> = seen_corner_0(ray_3, p2_1);
    var _S20 : vec2<f32> = b_2.xy;
    var _S21 : vec2<f32> = c_3.xy;
    var _S22 : f32 = edge_side_0(_S20, _S21);
    var _S23 : vec2<f32> = a_3.xy;
    var _S24 : f32 = edge_side_0(_S21, _S23);
    var _S25 : f32 = edge_side_0(_S23, _S20);
    var w_0 : vec3<f32> = vec3<f32>(_S22, _S24, _S25);
    var inside_0 : bool;
    if(((min(_S22, min(_S24, _S25))) > 0.0f))
    {
        inside_0 = true;
    }
    else
    {
        inside_0 = ((max(_S22, max(_S24, _S25))) < 0.0f);
    }
    if(!inside_0)
    {
        return vec3<f32>(-1.0f, 0.0f, 0.0f);
    }
    var inv_2 : f32 = 1.0f / (_S22 + _S24 + _S25);
    return vec3<f32>(dot(w_0, vec3<f32>(a_3.z, b_2.z, c_3.z)) * inv_2, vec2<f32>(_S24, _S25) * vec2<f32>(inv_2));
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
    var _S26 : BvhCandidate_0;
    _S26.instance_3 = instance_4;
    _S26.triangle_3 = triangle_4;
    _S26.barycentrics_1 = barycentrics_2;
    _S26.front_0 = front_1;
    return _S26;
}

struct TraceMaterial_0
{
     base_color_0 : vec4<f32>,
     emissive_1 : vec3<f32>,
     alpha_cutoff_0 : f32,
     metallic_1 : f32,
     roughness_1 : f32,
     occlusion_strength_0 : f32,
     normal_scale_0 : f32,
     flags_1 : u32,
     layers_3 : vec3<u32>,
     dielectric_1 : vec4<f32>,
     lobes_0 : vec4<f32>,
     sheen_1 : vec4<f32>,
     glass_1 : vec4<f32>,
     absorption_1 : vec4<f32>,
     film_1 : vec4<f32>,
};

fn load_material_0( index_3 : u32) -> TraceMaterial_0
{
    var base_1 : u32 = tracerInfo_0.material_base_0 + index_3 * u32(20);
    var emissive_2 : vec4<f32> = tracerRecords_0[base_1 + u32(1)];
    var factors_0 : vec4<f32> = tracerRecords_0[base_1 + u32(2)];
    var words_0 : vec4<u32> = (bitcast<vec4<u32>>((tracerRecords_0[base_1 + u32(3)])));
    var m_0 : TraceMaterial_0;
    m_0.base_color_0 = tracerRecords_0[base_1];
    m_0.emissive_1 = emissive_2.xyz;
    m_0.alpha_cutoff_0 = emissive_2.w;
    m_0.metallic_1 = factors_0.x;
    m_0.roughness_1 = factors_0.y;
    m_0.occlusion_strength_0 = factors_0.z;
    m_0.normal_scale_0 = factors_0.w;
    m_0.flags_1 = words_0.x;
    m_0.layers_3 = words_0.yzw;
    var _S27 : u32 = base_1 + u32(20);
    m_0.dielectric_1 = tracerRecords_0[_S27 - u32(6)];
    m_0.lobes_0 = tracerRecords_0[_S27 - u32(5)];
    m_0.sheen_1 = tracerRecords_0[_S27 - u32(4)];
    m_0.glass_1 = tracerRecords_0[_S27 - u32(3)];
    m_0.absorption_1 = tracerRecords_0[_S27 - u32(2)];
    m_0.film_1 = tracerRecords_0[_S27 - u32(1)];
    return m_0;
}

fn blend_faces_away_0( at_0 : BvhCandidate_0,  material_flags_0 : u32) -> bool
{
    var _S28 : bool;
    if(((material_flags_0 & (u32(4)))) == u32(0))
    {
        _S28 = !at_0.front_0;
    }
    else
    {
        _S28 = false;
    }
    if(_S28)
    {
        _S28 = (((load_instance_0(at_0.instance_3).flags_0) & (u32(2)))) == u32(0);
    }
    else
    {
        _S28 = false;
    }
    return _S28;
}

struct TraceVertex_0
{
     normal_1 : vec3<f32>,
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
    var _S29 : f32 = e_0.x;
    var _S30 : f32 = e_0.y;
    var _S31 : f32 = 1.0f - abs(_S29) - abs(_S30);
    var v_2 : vec3<f32> = vec3<f32>(_S29, _S30, _S31);
    var _S32 : f32 = max(- _S31, 0.0f);
    var _S33 : f32;
    if((_S29 >= 0.0f))
    {
        _S33 = - _S32;
    }
    else
    {
        _S33 = _S32;
    }
    v_2[i32(0)] = v_2[i32(0)] + _S33;
    if(((v_2.y) >= 0.0f))
    {
        _S33 = - _S32;
    }
    else
    {
        _S33 = _S32;
    }
    v_2[i32(1)] = v_2[i32(1)] + _S33;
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
    v_3.normal_1 = oct_decode_0(unpack_snorm2_0(a_4.x));
    var _S34 : u32 = a_4.y;
    var handedness_0 : f32;
    if(((_S34 & (u32(65536)))) != u32(0))
    {
        handedness_0 = -1.0f;
    }
    else
    {
        handedness_0 = 1.0f;
    }
    v_3.tangent_0 = vec4<f32>(oct_decode_0(unpack_snorm2_0((_S34 & (u32(4294901759))))), handedness_0);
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
        word_0 = m_1.layers_3.x;
    }
    else
    {
        if((slot_0 < u32(4)))
        {
            word_0 = m_1.layers_3.y;
        }
        else
        {
            word_0 = m_1.layers_3.z;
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
    var _S35 : vec4<f32>;
    if(slot_1 == u32(2))
    {
        _S35 = vec4<f32>(0.5f, 0.5f, 1.0f, 1.0f);
    }
    else
    {
        _S35 = vec4<f32>(1.0f, 1.0f, 1.0f, 1.0f);
    }
    return _S35;
}

fn transform_uv_0( uv_0 : vec2<f32>,  row0_0 : vec3<f32>,  row1_0 : vec3<f32>) -> vec2<f32>
{
    var _S36 : vec3<f32> = vec3<f32>(uv_0, 1.0f);
    return vec2<f32>(dot(_S36, row0_0), dot(_S36, row1_0));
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
    var _S37 : bool;
    if(slot_3 == u32(0))
    {
        _S37 = true;
    }
    else
    {
        _S37 = slot_3 == u32(3);
    }
    return _S37;
}

fn slot_layer_size_0( slot_4 : u32) -> f32
{
    var _S38 : u32;
    if(slot_is_srgb_0(slot_4))
    {
        _S38 = tracerInfo_0.srgb_layer_size_0;
    }
    else
    {
        _S38 = tracerInfo_0.linear_layer_size_0;
    }
    return f32(_S38);
}

fn wrap_coordinate_0( c_4 : f32,  mode_0 : u32,  half_texel_0 : f32) -> f32
{
    var _S39 : bool = mode_0 == u32(1);
    var _S40 : f32;
    if(_S39)
    {
        _S40 = 1.0f - abs(fract(c_4 * 0.5f) * 2.0f - 1.0f);
    }
    else
    {
        _S40 = c_4;
    }
    var _S41 : bool;
    if(_S39)
    {
        _S41 = true;
    }
    else
    {
        _S41 = mode_0 == u32(2);
    }
    if(_S41)
    {
        _S40 = clamp(_S40, half_texel_0, 1.0f - half_texel_0);
    }
    return _S40;
}

fn read_slot_layer_0( m_3 : TraceMaterial_0,  slot_5 : u32,  uv_2 : vec2<f32>,  level_0 : f32) -> vec4<f32>
{
    var half_texel_1 : f32 = 0.5f * min(exp2(ceil(level_0)) / slot_layer_size_0(slot_5), 1.0f);
    var wrap_0 : u32 = ((m_3.flags_1) >> ((u32(9) + u32(4) * slot_5)));
    var at_1 : vec3<f32> = vec3<f32>(wrap_coordinate_0(uv_2.x, (wrap_0 & (u32(3))), half_texel_1), wrap_coordinate_0(uv_2.y, (((wrap_0 >> (u32(2)))) & (u32(3))), half_texel_1), f32(material_layer_0(m_3, slot_5)));
    var nearest_0 : bool = (((((m_3.layers_3.z) >> ((u32(16) + slot_5)))) & (u32(1)))) != u32(0);
    var _S42 : vec4<f32>;
    if(slot_is_srgb_0(slot_5))
    {
        if(nearest_0)
        {
            _S42 = (textureSampleLevel((tracerSrgbLayers_0), (tracerNearestSampler_0), ((at_1)).xy, i32(((at_1)).z), (level_0)));
        }
        else
        {
            _S42 = (textureSampleLevel((tracerSrgbLayers_0), (tracerLinearSampler_0), ((at_1)).xy, i32(((at_1)).z), (level_0)));
        }
        return _S42;
    }
    if(nearest_0)
    {
        _S42 = (textureSampleLevel((tracerLinearLayers_0), (tracerNearestSampler_0), ((at_1)).xy, i32(((at_1)).z), (level_0)));
    }
    else
    {
        _S42 = (textureSampleLevel((tracerLinearLayers_0), (tracerLinearSampler_0), ((at_1)).xy, i32(((at_1)).z), (level_0)));
    }
    return _S42;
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
    var _S43 : bool;
    if(alpha_mode_0 == i32(1))
    {
        _S43 = (alpha_1 < cutoff_0);
    }
    else
    {
        _S43 = false;
    }
    return _S43;
}

fn alpha_lets_through_0( at_2 : BvhCandidate_0,  blends_3 : u32) -> bool
{
    var tri_1 : vec4<u32> = tracerTriangles_0[at_2.triangle_3];
    var material_2 : u32 = ((tri_1.w) & (u32(16777215)));
    var m_5 : TraceMaterial_0 = load_material_0(material_2);
    var mode_1 : i32 = i32(((m_5.flags_1) & (u32(3))));
    var blended_0 : bool;
    if(mode_1 == i32(2))
    {
        blended_0 = blends_3 != u32(0);
    }
    else
    {
        blended_0 = false;
    }
    var _S44 : bool;
    if(mode_1 != i32(1))
    {
        _S44 = !blended_0;
    }
    else
    {
        _S44 = false;
    }
    if(_S44)
    {
        return false;
    }
    if(blended_0)
    {
        _S44 = blend_faces_away_0(at_2, m_5.flags_1);
    }
    else
    {
        _S44 = false;
    }
    if(_S44)
    {
        return true;
    }
    var _S45 : f32 = at_2.barycentrics_1.x;
    var _S46 : f32 = at_2.barycentrics_1.y;
    var _S47 : f32 = 1.0f - _S45 - _S46;
    var a_5 : TraceVertex_0 = load_vertex_0(tri_1.x);
    var b_4 : TraceVertex_0 = load_vertex_0(tri_1.y);
    var c_5 : TraceVertex_0 = load_vertex_0(tri_1.z);
    var alpha_2 : f32 = m_5.base_color_0.w * (a_5.color_0.w * _S47 + b_4.color_0.w * _S45 + c_5.color_0.w * _S46) * sample_material_finest_0(material_2, m_5, u32(0), vec4<f32>(a_5.uv0_0, a_5.uv1_0) * vec4<f32>(_S47) + vec4<f32>(b_4.uv0_0, b_4.uv1_0) * vec4<f32>(_S45) + vec4<f32>(c_5.uv0_0, c_5.uv1_0) * vec4<f32>(_S46)).w;
    if(blended_0)
    {
        blended_0 = passes_blend_0(blends_3, at_2.instance_3, at_2.triangle_3, alpha_2);
    }
    else
    {
        blended_0 = alpha_masked_out_0(mode_1, alpha_2, m_5.alpha_cutoff_0);
    }
    return blended_0;
}

fn TracerBvh_lets_through_0( candidate_0 : BvhCandidate_0,  ray_4 : TraceRay_0) -> bool
{
    return alpha_lets_through_0(candidate_0, ray_4.blends_2);
}

fn walk_bvh_0( ray_5 : TraceRay_0,  any_hit_0 : bool) -> TraceHit_0
{
    var blas_floor_0 : u32;
    var level_1 : LevelRay_0;
    var best_1 : TraceHit_0 = trace_miss_0(ray_5.tmax_1);
    var _S48 : u32 = TracerBvh_top_root_0();
    if(_S48 == u32(4294967295))
    {
        return best_1;
    }
    var world_0 : LevelRay_0 = level_ray_0(ray_5.origin_1, ray_5.direction_1);
    var stack_0 : array<u32, i32(96)>;
    var _S49 : BvhNode_0 = TracerBvh_node_0(_S48, false);
    var live_0 : bool = ((box_entry_0(_S49, world_0.origin_2, world_0.inv_0, ray_5.tmin_1, best_1.t_0)) < 3.00000000549775576e+38f);
    var node_2 : BvhNode_0 = _S49;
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
        var _S50 : BvhNode_0 = node_2;
        var _S51 : bool;
        var node_3 : BvhNode_0;
        var blas_floor_2 : u32;
        var blas_floor_3 : u32;
        var level_3 : LevelRay_0;
        if((node_2.count_0) == u32(0))
        {
            var _S52 : BvhNode_0 = node_2;
            var _S53 : bool = blas_floor_1 != u32(4294967295);
            var _S54 : BvhNode_0 = TracerBvh_node_0(node_2.first_0, _S53);
            var _S55 : u32 = node_2.first_0 + u32(1);
            var _S56 : BvhNode_0 = TracerBvh_node_0(_S55, _S53);
            var ta_0 : f32 = box_entry_0(_S54, level_2.origin_2, level_2.inv_0, ray_5.tmin_1, best_1.t_0);
            var tb_0 : f32 = box_entry_0(_S56, level_2.origin_2, level_2.inv_0, ray_5.tmin_1, best_1.t_0);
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
                    _S51 = (sp_0 < u32(96));
                }
                else
                {
                    _S51 = false;
                }
                if(_S51)
                {
                    var _S57 : u32 = sp_0;
                    if(flip_0)
                    {
                        blas_floor_2 = _S52.first_0;
                    }
                    else
                    {
                        blas_floor_2 = _S55;
                    }
                    stack_0[_S57] = blas_floor_2;
                    sp_0 = sp_0 + u32(1);
                }
                if(flip_0)
                {
                    node_2 = _S56;
                }
                else
                {
                    node_2 = _S54;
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
                var _S58 : BvhNode_0 = node_2;
                var _S59 : BvhEntry_0 = TracerBvh_enter_0(node_2.first_0, ray_5);
                var level_4 : LevelRay_0 = level_ray_0(_S59.origin_5, _S59.direction_4);
                var _S60 : BvhNode_0 = TracerBvh_node_0(_S59.root_0, true);
                if(((box_entry_0(_S60, level_4.origin_2, level_4.inv_0, ray_5.tmin_1, best_1.t_0)) < 3.00000000549775576e+38f))
                {
                    node_2 = _S60;
                    blas_floor_1 = sp_0;
                    level_2 = level_4;
                    instance_5 = _S58.first_0;
                    continue;
                }
                blas_floor_2 = sp_0;
                level_3 = level_4;
                node_3 = _S60;
                blas_floor_3 = _S58.first_0;
            }
            else
            {
                blas_floor_2 = u32(0);
                loop
                {
                    if((blas_floor_2 < (_S50.count_0)))
                    {
                    }
                    else
                    {
                        break;
                    }
                    var triangle_5 : u32 = node_2.first_0 + blas_floor_2;
                    var _S61 : BvhCorners_0 = TracerBvh_corners_0(triangle_5);
                    var hit_1 : vec3<f32> = intersect_triangle_0(level_2, _S61.p0_0, _S61.p1_0, _S61.p2_0);
                    var _S62 : f32 = hit_1.x;
                    if((_S62 < (ray_5.tmin_1)))
                    {
                        _S51 = true;
                    }
                    else
                    {
                        _S51 = !trace_closer_0(_S62, instance_5, triangle_5, best_1);
                    }
                    if(_S51)
                    {
                        blas_floor_2 = blas_floor_2 + u32(1);
                        continue;
                    }
                    if(_S61.masked_0)
                    {
                        if(TracerBvh_lets_through_0(BvhCandidate_x24init_0(instance_5, triangle_5, hit_1.yz, ((dot(cross(_S61.p1_0 - _S61.p0_0, _S61.p2_0 - _S61.p0_0), level_2.direction_2)) < 0.0f)), ray_5))
                        {
                            blas_floor_2 = blas_floor_2 + u32(1);
                            continue;
                        }
                    }
                    best_1.t_0 = _S62;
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
            var _S63 : BvhNode_0 = TracerBvh_node_0(stack_0[sp_2], blas_floor_0 != u32(4294967295));
            if(((box_entry_0(_S63, level_1.origin_2, level_1.inv_0, ray_5.tmin_1, best_1.t_0)) < 3.00000000549775576e+38f))
            {
                live_0 = true;
                node_2 = _S63;
                sp_0 = sp_2;
                break;
            }
            blas_floor_3 = blas_floor_0;
            level_5 = level_1;
            node_4 = _S63;
            sp_1 = sp_2;
        }
        blas_floor_1 = blas_floor_0;
        level_2 = level_1;
    }
    return best_1;
}

fn trace_shadow_0( ray_6 : TraceRay_0,  any_hit_1 : bool) -> TraceHit_0
{
    return walk_bvh_0(ray_6, any_hit_1);
}

fn SurfaceLayers_x24init_0( coat_1 : f32,  coat_roughness_1 : f32,  coat_normal_1 : vec3<f32>,  coat_energy_1 : vec2<f32>,  sheen_2 : vec3<f32>,  sheen_roughness_1 : f32,  sheen_seen_1 : f32,  anisotropy_1 : f32,  stretch_1 : vec3<f32>,  stretch_alpha_1 : vec2<f32>,  transmission_1 : f32,  through_alpha_1 : f32,  thickness_1 : f32,  bend_1 : f32,  dispersion_1 : f32,  absorption_2 : vec3<f32>,  through_1 : vec3<f32>,  film_2 : f32,  film_ior_1 : f32,  film_thickness_1 : f32,  film_seen_1 : vec4<f32>) -> SurfaceLayers_0
{
    var _S64 : SurfaceLayers_0;
    _S64.coat_0 = coat_1;
    _S64.coat_roughness_0 = coat_roughness_1;
    _S64.coat_normal_0 = coat_normal_1;
    _S64.coat_energy_0 = coat_energy_1;
    _S64.sheen_0 = sheen_2;
    _S64.sheen_roughness_0 = sheen_roughness_1;
    _S64.sheen_seen_0 = sheen_seen_1;
    _S64.anisotropy_0 = anisotropy_1;
    _S64.stretch_0 = stretch_1;
    _S64.stretch_alpha_0 = stretch_alpha_1;
    _S64.transmission_0 = transmission_1;
    _S64.through_alpha_0 = through_alpha_1;
    _S64.thickness_0 = thickness_1;
    _S64.bend_0 = bend_1;
    _S64.dispersion_0 = dispersion_1;
    _S64.absorption_0 = absorption_2;
    _S64.through_0 = through_1;
    _S64.film_0 = film_2;
    _S64.film_ior_0 = film_ior_1;
    _S64.film_thickness_0 = film_thickness_1;
    _S64.film_seen_0 = film_seen_1;
    return _S64;
}

fn TracedSurface_x24init_0( position_1 : vec3<f32>,  face_normal_1 : vec3<f32>,  normal_2 : vec3<f32>,  albedo_1 : vec3<f32>,  emissive_3 : vec3<f32>,  metallic_2 : f32,  dielectric_2 : vec4<f32>,  roughness_2 : f32,  occlusion_1 : f32,  coverage_1 : f32,  unlit_1 : bool,  layers_4 : SurfaceLayers_0,  emitter_density_1 : f32) -> TracedSurface_0
{
    var _S65 : TracedSurface_0;
    _S65.position_0 = position_1;
    _S65.face_normal_0 = face_normal_1;
    _S65.normal_0 = normal_2;
    _S65.albedo_0 = albedo_1;
    _S65.emissive_0 = emissive_3;
    _S65.metallic_0 = metallic_2;
    _S65.dielectric_0 = dielectric_2;
    _S65.roughness_0 = roughness_2;
    _S65.occlusion_0 = occlusion_1;
    _S65.coverage_0 = coverage_1;
    _S65.unlit_0 = unlit_1;
    _S65.layers_0 = layers_4;
    _S65.emitter_density_0 = emitter_density_1;
    return _S65;
}

fn passes_glass_0( layers_5 : SurfaceLayers_0,  glass_2 : u32) -> bool
{
    var _S66 : bool;
    if(glass_2 == u32(2))
    {
        _S66 = true;
    }
    else
    {
        if(((layers_5.through_alpha_0) <= 0.0f))
        {
            if(glass_2 == u32(1))
            {
                _S66 = true;
            }
            else
            {
                _S66 = (layers_5.bend_0) == 1.0f;
            }
        }
        else
        {
            _S66 = false;
        }
    }
    return _S66;
}

fn facing_normal_0( s_1 : TracedSurface_0,  v_4 : vec3<f32>) -> vec3<f32>
{
    var _S67 : vec3<f32>;
    if(((dot(s_1.normal_0, v_4)) < 9.9999997473787516e-05f))
    {
        _S67 = s_1.face_normal_0;
    }
    else
    {
        _S67 = s_1.normal_0;
    }
    return _S67;
}

fn ggx_energy_coordinates_0( n_dot_v_0 : f32,  roughness_3 : f32) -> vec2<f32>
{
    var low_0 : vec2<f32> = vec2<f32>(pow(9.9999997473787516e-05f, 0.3333333432674408f), sqrt(0.045000001788139343f));
    return (vec2<f32>(pow(clamp(n_dot_v_0, 9.9999997473787516e-05f, 1.0f), 0.3333333432674408f), sqrt(clamp(roughness_3, 0.045000001788139343f, 1.0f))) - low_0) / (vec2<f32>(1.0f) - low_0);
}

fn ggx_energy_weights_0( f_0 : f32) -> vec4<f32>
{
    var g_0 : f32 = 1.0f - f_0;
    return vec4<f32>(g_0 * g_0 * g_0, 4.0f - 6.0f * f_0 * f_0 + 3.0f * f_0 * f_0 * f_0, 4.0f - 6.0f * g_0 * g_0 + 3.0f * g_0 * g_0 * g_0, f_0 * f_0 * f_0) / vec4<f32>(6.0f);
}

const GGX_ENERGY_COEFFICIENTS_0 : array<vec2<f32>, i32(196)> = array<vec2<f32>, i32(196)>( vec2<f32>(0.037553600966930389f, 3.0516560077667236f), vec2<f32>(0.039639599621295929f, 0.65487277507781982f), vec2<f32>(0.072967797517776489f, 0.51261270046234131f), vec2<f32>(0.17118540406227112f, 0.62788808345794678f), vec2<f32>(0.30981320142745972f, 0.50604218244552612f), vec2<f32>(0.44191190600395203f, 0.40881091356277466f), vec2<f32>(0.55946820974349976f, 0.28783369064331055f), vec2<f32>(0.65159928798675537f, 0.20042069256305695f), vec2<f32>(0.70950692892074585f, 0.12844389677047729f), vec2<f32>(0.73192507028579712f, 0.082023896276950836f), vec2<f32>(0.7161983847618103f, 0.050054199993610382f), vec2<f32>(0.66943138837814331f, 0.031127000227570534f), vec2<f32>(0.59648841619491577f, 0.01862730085849762f), vec2<f32>(0.50741302967071533f, 0.012810300104320049f), vec2<f32>(-0.0093083996325731277f, -0.050965100526809692f), vec2<f32>(0.032676901668310165f, 0.88316977024078369f), vec2<f32>(0.11045809835195541f, 0.81648111343383789f), vec2<f32>(0.20676289498806f, 0.65160852670669556f), vec2<f32>(0.32054820656776428f, 0.53221142292022705f), vec2<f32>(0.4455254077911377f, 0.40326109528541565f), vec2<f32>(0.56171208620071411f, 0.2928445041179657f), vec2<f32>(0.65319478511810303f, 0.19869279861450195f), vec2<f32>(0.71095079183578491f, 0.12985430657863617f), vec2<f32>(0.7316511869430542f, 0.081501200795173645f), vec2<f32>(0.71713531017303467f, 0.050520800054073334f), vec2<f32>(0.66998302936553955f, 0.030874399468302727f), vec2<f32>(0.59695768356323242f, 0.01905369944870472f), vec2<f32>(0.50688481330871582f, 0.011363600380718708f), vec2<f32>(0.010585299693048f, 0.99188041687011719f), vec2<f32>(0.0020731999538838863f, 0.40556570887565613f), vec2<f32>(0.058628499507904053f, 0.55259382724761963f), vec2<f32>(0.16572730243206024f, 0.58792608976364136f), vec2<f32>(0.29784908890724182f, 0.50322818756103516f), vec2<f32>(0.4318917989730835f, 0.39728268980979919f), vec2<f32>(0.55288940668106079f, 0.2878929078578949f), vec2<f32>(0.64753270149230957f, 0.19779230654239655f), vec2<f32>(0.70724570751190186f, 0.12865540385246277f), vec2<f32>(0.72979277372360229f, 0.081281803548336029f), vec2<f32>(0.71553927659988403f, 0.050132200121879578f), vec2<f32>(0.66890257596969604f, 0.030810099095106125f), vec2<f32>(0.59605568647384644f, 0.018810199573636055f), vec2<f32>(0.50637918710708618f, 0.011774799786508083f), vec2<f32>(0.045746300369501114f, 1.025954008102417f), vec2<f32>(0.037434399127960205f, 0.88119810819625854f), vec2<f32>(0.044262498617172241f, 0.52496278285980225f), vec2<f32>(0.11310549825429916f, 0.46600010991096497f), vec2<f32>(0.23485749959945679f, 0.4375700056552887f), vec2<f32>(0.37963598966598511f, 0.36149460077285767f), vec2<f32>(0.51556599140167236f, 0.27323558926582336f), vec2<f32>(0.622580885887146f, 0.18986819684505463f), vec2<f32>(0.69136160612106323f, 0.12518900632858276f), vec2<f32>(0.71929609775543213f, 0.079071700572967529f), vec2<f32>(0.70917361974716187f, 0.049000799655914307f), vec2<f32>(0.66434282064437866f, 0.029954699799418449f), vec2<f32>(0.59224581718444824f, 0.018370399251580238f), vec2<f32>(0.5022997260093689f, 0.0110470000654459f), vec2<f32>(0.1206125020980835f, 0.77379542589187622f), vec2<f32>(0.12222660332918167f, 0.83616697788238525f), vec2<f32>(0.11106769740581512f, 0.74211102724075317f), vec2<f32>(0.12635010480880737f, 0.50614690780639648f), vec2<f32>(0.20402370393276215f, 0.39524701237678528f), vec2<f32>(0.32609659433364868f, 0.32315808534622192f), vec2<f32>(0.46191799640655518f, 0.24740250408649445f), vec2<f32>(0.57957160472869873f, 0.17592360079288483f), vec2<f32>(0.66025441884994507f, 0.11711639910936356f), vec2<f32>(0.69881141185760498f, 0.074622303247451782f), vec2<f32>(0.69453942775726318f, 0.046205401420593262f), vec2<f32>(0.65352827310562134f, 0.028243200853466988f), vec2<f32>(0.582955002784729f, 0.017136299982666969f), vec2<f32>(0.49382159113883972f, 0.010423099622130394f), vec2<f32>(0.26457729935646057f, 0.79617220163345337f), vec2<f32>(0.25447279214859009f, 0.71848297119140625f), vec2<f32>(0.24372699856758118f, 0.67536389827728271f), vec2<f32>(0.22911170125007629f, 0.58072292804718018f), vec2<f32>(0.24631629884243011f, 0.4128555953502655f), vec2<f32>(0.32152768969535828f, 0.3022313117980957f), vec2<f32>(0.42885839939117432f, 0.22238540649414062f), vec2<f32>(0.53810352087020874f, 0.157231405377388f), vec2<f32>(0.6227080225944519f, 0.10510919988155365f), vec2<f32>(0.66763401031494141f, 0.067231200635433197f), vec2<f32>(0.67200499773025513f, 0.041613798588514328f), vec2<f32>(0.63588422536849976f, 0.025304500013589859f), vec2<f32>(0.56762188673019409f, 0.015184500254690647f), vec2<f32>(0.47794249653816223f, 0.0090939002111554146f), vec2<f32>(0.43767940998077393f, 0.52778768539428711f), vec2<f32>(0.43497830629348755f, 0.55565857887268066f), vec2<f32>(0.42141589522361755f, 0.53836488723754883f), vec2<f32>(0.4008432924747467f, 0.49193951487541199f), vec2<f32>(0.37870550155639648f, 0.40763860940933228f), vec2<f32>(0.38813981413841248f, 0.28910300135612488f), vec2<f32>(0.44539439678192139f, 0.20043960213661194f), vec2<f32>(0.52257758378982544f, 0.13623130321502686f), vec2<f32>(0.59163397550582886f, 0.08995489776134491f), vec2<f32>(0.63798898458480835f, 0.057067699730396271f), vec2<f32>(0.64467430114746094f, 0.035208698362112045f), vec2<f32>(0.61179417371749878f, 0.021161999553442001f), vec2<f32>(0.5443912148475647f, 0.01255400013178587f), vec2<f32>(0.45556539297103882f, 0.0071943001821637154f), vec2<f32>(0.63681560754776001f, 0.37943580746650696f), vec2<f32>(0.63195270299911499f, 0.36018449068069458f), vec2<f32>(0.62122827768325806f, 0.35363009572029114f), vec2<f32>(0.59902858734130859f, 0.34027791023254395f), vec2<f32>(0.56643378734588623f, 0.30496558547019958f), vec2<f32>(0.5314096212387085f, 0.24438419938087463f), vec2<f32>(0.52357661724090576f, 0.16980840265750885f), vec2<f32>(0.5474010705947876f, 0.11221110075712204f), vec2<f32>(0.58856910467147827f, 0.071839697659015656f), vec2<f32>(0.61636549234390259f, 0.044951301068067551f), vec2<f32>(0.61752068996429443f, 0.027303200215101242f), vec2<f32>(0.58241552114486694f, 0.016233699396252632f), vec2<f32>(0.51425069570541382f, 0.0093830004334449768f), vec2<f32>(0.42317068576812744f, 0.0054049999453127384f), vec2<f32>(0.81267541646957397f, 0.17737489938735962f), vec2<f32>(0.81089460849761963f, 0.18592619895935059f), vec2<f32>(0.80203372240066528f, 0.18450069427490234f), vec2<f32>(0.78451091051101685f, 0.17923450469970703f), vec2<f32>(0.75236481428146362f, 0.17097190022468567f), vec2<f32>(0.70702672004699707f, 0.15113990008831024f), vec2<f32>(0.65327489376068115f, 0.11831910163164139f), vec2<f32>(0.62291878461837769f, 0.080542996525764465f), vec2<f32>(0.61463671922683716f, 0.051355399191379547f), vec2<f32>(0.61291992664337158f, 0.031513098627328873f), vec2<f32>(0.59584552049636841f, 0.018898999318480492f), vec2<f32>(0.5510483980178833f, 0.011001300066709518f), vec2<f32>(0.4772191047668457f, 0.0062648002058267593f), vec2<f32>(0.38401719927787781f, 0.0033825000282377005f), vec2<f32>(0.93769299983978271f, 0.067987002432346344f), vec2<f32>(0.93442130088806152f, 0.062844499945640564f), vec2<f32>(0.92932981252670288f, 0.062490198761224747f), vec2<f32>(0.91649138927459717f, 0.062854699790477753f), vec2<f32>(0.89388298988342285f, 0.061788100749254227f), vec2<f32>(0.85349130630493164f, 0.060242399573326111f), vec2<f32>(0.79553717374801636f, 0.054342899471521378f), vec2<f32>(0.72840338945388794f, 0.042959801852703094f), vec2<f32>(0.67323261499404907f, 0.029264500364661217f), vec2<f32>(0.63030177354812622f, 0.01836870051920414f), vec2<f32>(0.58399122953414917f, 0.010949400253593922f), vec2<f32>(0.5202292799949646f, 0.0063193999230861664f), vec2<f32>(0.43539279699325562f, 0.0035077000502496958f), vec2<f32>(0.33793559670448303f, 0.0019296000245958567f), vec2<f32>(0.99163192510604858f, 0.0048468997702002525f), vec2<f32>(0.99116522073745728f, 0.0079667996615171432f), vec2<f32>(0.98792862892150879f, 0.0080693000927567482f), vec2<f32>(0.98114508390426636f, 0.0078320000320672989f), vec2<f32>(0.96755552291870117f, 0.0086650997400283813f), vec2<f32>(0.94221091270446777f, 0.0096126003190875053f), vec2<f32>(0.89904522895812988f, 0.011190500110387802f), vec2<f32>(0.83300900459289551f, 0.011757499538362026f), vec2<f32>(0.75132989883422852f, 0.010313199833035469f), vec2<f32>(0.66817468404769897f, 0.0073938998393714428f), vec2<f32>(0.58449500799179077f, 0.0046966997906565666f), vec2<f32>(0.49239379167556763f, 0.0027479999698698521f), vec2<f32>(0.39069679379463196f, 0.0015397999668493867f), vec2<f32>(0.28739228844642639f, 0.00080069998512044549f), vec2<f32>(1.0003083944320679f, 0.001324899960309267f), vec2<f32>(1.0005995035171509f, -0.0010415000142529607f), vec2<f32>(0.99918842315673828f, -0.001095099956728518f), vec2<f32>(0.99662727117538452f, -0.00078689999645575881f), vec2<f32>(0.99067902565002441f, -0.00099460000637918711f), vec2<f32>(0.9789891242980957f, -0.00078649999340996146f), vec2<f32>(0.95506691932678223f, -0.00063089997274801135f), vec2<f32>(0.90853261947631836f, -4.8499998229090124e-05f), vec2<f32>(0.83005660772323608f, 0.00064739998197183013f), vec2<f32>(0.72199207544326782f, 0.0010636999504640698f), vec2<f32>(0.59814202785491943f, 0.00094429997261613607f), vec2<f32>(0.46943360567092896f, 0.00065719999838620424f), vec2<f32>(0.34491020441055298f, 0.00038939999649301171f), vec2<f32>(0.23603999614715576f, 0.00023839999630581588f), vec2<f32>(0.99982082843780518f, -0.0022625999990850687f), vec2<f32>(0.99921691417694092f, 0.00083259999519214034f), vec2<f32>(0.99951702356338501f, 0.00091000000247731805f), vec2<f32>(0.99938511848449707f, 0.00050560000818222761f), vec2<f32>(0.9986388087272644f, 0.00080109998816624284f), vec2<f32>(0.99591022729873657f, 0.00060789997223764658f), vec2<f32>(0.98590642213821411f, 0.00062870001420378685f), vec2<f32>(0.95896798372268677f, 0.00030819998937658966f), vec2<f32>(0.89731162786483765f, -5.1099999836878851e-05f), vec2<f32>(0.78470510244369507f, -0.00027940000290982425f), vec2<f32>(0.62571001052856445f, -0.00019700000120792538f), vec2<f32>(0.45251798629760742f, -0.00010209999891230837f), vec2<f32>(0.29973480105400085f, -3.3299998904112726e-05f), vec2<f32>(0.18639770150184631f, -3.4600001526996493e-05f), vec2<f32>(1.0049622058868408f, 0.0091308001428842545f), vec2<f32>(1.0013868808746338f, -0.0024170998949557543f), vec2<f32>(1.0036776065826416f, -0.0027135000564157963f), vec2<f32>(1.0048162937164307f, -0.0012006999459117651f), vec2<f32>(1.008644700050354f, -0.0023252000100910664f), vec2<f32>(1.0113898515701294f, -0.0016758999554440379f), vec2<f32>(1.0123437643051147f, -0.0019672000780701637f), vec2<f32>(0.99929207563400269f, -0.0011944000143557787f), vec2<f32>(0.95524948835372925f, -0.00035449999268166721f), vec2<f32>(0.85058838129043579f, 0.00027970000519417226f), vec2<f32>(0.6671786904335022f, 0.00011629999789875001f), vec2<f32>(0.44304949045181274f, 1.5300000086426735e-05f), vec2<f32>(0.25579911470413208f, -5.6400000175926834e-05f), vec2<f32>(0.14276920258998871f, 4.659999831346795e-05f) );
fn ggx_energy_fit_0( t_2 : vec2<f32>) -> vec2<f32>
{
    var x_1 : vec2<f32> = t_2 * vec2<f32>(11.0f) + vec2<f32>(1.0f);
    var cell_0 : vec2<f32> = clamp(floor(x_1), vec2<f32>(1.0f), vec2<f32>(11.0f));
    var _S68 : f32 = cell_0.x;
    var _S69 : vec4<f32> = ggx_energy_weights_0(x_1.x - _S68);
    var _S70 : f32 = cell_0.y;
    var _S71 : vec4<f32> = ggx_energy_weights_0(x_1.y - _S70);
    var _S72 : i32 = i32(_S68 - 1.0f) * i32(14) + i32(_S70 - 1.0f);
    var _S73 : vec2<f32> = vec2<f32>(0.0f);
    var i_0 : i32 = i32(0);
    var e_1 : vec2<f32> = _S73;
    loop
    {
        if((i_0 < i32(4)))
        {
        }
        else
        {
            break;
        }
        var j_0 : i32 = i32(0);
        var row_0 : vec2<f32> = _S73;
        loop
        {
            if((j_0 < i32(4)))
            {
            }
            else
            {
                break;
            }
            var row_1 : vec2<f32> = row_0 + GGX_ENERGY_COEFFICIENTS_0[_S72 + i_0 * i32(14) + j_0] * vec2<f32>(_S71[j_0]);
            j_0 = j_0 + i32(1);
            row_0 = row_1;
        }
        var e_2 : vec2<f32> = e_1 + row_0 * vec2<f32>(_S69[i_0]);
        i_0 = i_0 + i32(1);
        e_1 = e_2;
    }
    return e_1;
}

fn ggx_energy_0( n_dot_v_1 : f32,  roughness_4 : f32) -> vec2<f32>
{
    return ggx_energy_fit_0(ggx_energy_coordinates_0(n_dot_v_1, roughness_4));
}

fn coat_toward_0( layers_6 : ptr<function, SurfaceLayers_0>,  n_2 : vec3<f32>,  v_5 : vec3<f32>)
{
    if((((*layers_6).coat_0) <= 0.0f))
    {
        return;
    }
    if(((dot((*layers_6).coat_normal_0, v_5)) < 9.9999997473787516e-05f))
    {
        (*layers_6).coat_normal_0 = n_2;
    }
    (*layers_6).coat_energy_0 = ggx_energy_0(dot((*layers_6).coat_normal_0, v_5), (*layers_6).coat_roughness_0);
    return;
}

fn has_sheen_0( layers_7 : SurfaceLayers_0) -> bool
{
    return ((max(layers_7.sheen_0.x, max(layers_7.sheen_0.y, layers_7.sheen_0.z))) > 0.0f);
}

fn sheen_energy_0( n_dot_v_2 : f32,  roughness_5 : f32) -> f32
{
    var u_0 : f32 = 2.0f * sqrt(clamp(n_dot_v_2, 9.9999997473787516e-05f, 1.0f)) - 1.0f;
    var _S74 : vec4<f32> = vec4<f32>((2.7000000476837158f * sqrt(clamp(roughness_5, 0.070000000298023224f, 1.0f)) - 1.7000000476837158f));
    var _S75 : f32 = u_0 * u_0;
    return exp(dot(((((vec4<f32>(0.62050002813339233f, 1.2259500026702881f, 0.1979299932718277f, -0.2125999927520752f) * _S74 + vec4<f32>(-1.1440900564193726f, -2.0266199111938477f, -1.0843700170516968f, -0.11653999984264374f)) * _S74 + vec4<f32>(0.33842000365257263f, 1.5206600427627563f, 1.5649000406265259f, 0.45194000005722046f)) * _S74 + vec4<f32>(0.027739999815821648f, -1.8876199722290039f, -1.3797199726104736f, -0.24627000093460083f)) * _S74 + vec4<f32>(0.67765998840332031f, 2.0054600238800049f, 1.4270700216293335f, 0.49434998631477356f)) * _S74 + vec4<f32>(-1.1346999406814575f, -1.7041300535202026f, -0.94463998079299927f, -0.4380899965763092f), vec4<f32>(1.0f, u_0, _S75, _S75 * u_0)));
}

fn glass_toward_0( layers_8 : ptr<function, SurfaceLayers_0>,  n_3 : vec3<f32>,  v_6 : vec3<f32>)
{
    var _S76 : f32 = max(dot(n_3, v_6), 9.9999997473787516e-05f);
    var eta_0 : f32 = 1.0f / (*layers_8).bend_0;
    var _S77 : f32 = eta_0 * eta_0;
    var beyond_0 : f32 = 1.0f - _S77 + _S77 * _S76 * _S76;
    var _S78 : vec3<f32>;
    if((beyond_0 > 0.0f))
    {
        _S78 = normalize(v_6 * vec3<f32>(eta_0) + n_3 * vec3<f32>((sqrt(beyond_0) - eta_0 * _S76)));
    }
    else
    {
        _S78 = vec3<f32>(0.0f);
    }
    (*layers_8).through_0 = _S78;
    return;
}

fn stretched_alpha_0( roughness_6 : f32,  strength_0 : f32) -> vec2<f32>
{
    var _S79 : f32 = max(roughness_6, 0.045000001788139343f);
    var across_2 : f32 = _S79 * _S79;
    return vec2<f32>(mix(across_2, 1.0f, strength_0 * strength_0), across_2);
}

fn stretched_frame_0( n_4 : vec3<f32>,  stretch_2 : vec3<f32>,  direction_5 : vec3<f32>) -> vec3<f32>
{
    return vec3<f32>(dot(direction_5, stretch_2), dot(direction_5, cross(n_4, stretch_2)), dot(direction_5, n_4));
}

fn sample_ggx_visible_normal_0( v_7 : vec3<f32>,  alpha_3 : f32,  u_1 : vec2<f32>) -> vec3<f32>
{
    var vh_0 : vec3<f32> = normalize(vec3<f32>(alpha_3 * v_7.x, alpha_3 * v_7.y, v_7.z));
    var _S80 : f32 = vh_0.x;
    var _S81 : f32 = vh_0.y;
    var length_squared_0 : f32 = _S80 * _S80 + _S81 * _S81;
    var t1_1 : vec3<f32>;
    if((length_squared_0 > 0.0f))
    {
        t1_1 = vec3<f32>(- _S81, _S80, 0.0f) / vec3<f32>(sqrt(length_squared_0));
    }
    else
    {
        t1_1 = vec3<f32>(1.0f, 0.0f, 0.0f);
    }
    var r_0 : f32 = sqrt(u_1.x);
    var phi_0 : f32 = 6.2831854820251465f * u_1.y;
    var p1_2 : f32 = r_0 * cos(phi_0);
    var s_2 : f32 = 0.5f * (1.0f + vh_0.z);
    var _S82 : f32 = 1.0f - p1_2 * p1_2;
    var p2_2 : f32 = (1.0f - s_2) * sqrt(max(_S82, 0.0f)) + s_2 * (r_0 * sin(phi_0));
    var nh_0 : vec3<f32> = vec3<f32>(p1_2) * t1_1 + vec3<f32>(p2_2) * cross(vh_0, t1_1) + vec3<f32>(sqrt(max(_S82 - p2_2 * p2_2, 0.0f))) * vh_0;
    return normalize(vec3<f32>(alpha_3 * nh_0.x, alpha_3 * nh_0.y, max(nh_0.z, 9.99999997475242708e-07f)));
}

fn stretched_normal_0( v_8 : vec3<f32>,  alpha_4 : vec2<f32>,  u_2 : vec2<f32>) -> vec3<f32>
{
    var h_1 : vec3<f32> = sample_ggx_visible_normal_0(normalize(vec3<f32>(alpha_4 * v_8.xy, v_8.z)), 1.0f, u_2);
    return normalize(vec3<f32>(alpha_4 * h_1.xy, h_1.z));
}

fn stretched_roughness_0( direction_6 : vec3<f32>,  alpha_5 : vec2<f32>) -> f32
{
    var _S83 : vec2<f32> = direction_6.xy;
    var squares_0 : vec2<f32> = _S83 * _S83;
    var aside_0 : f32 = squares_0.x + squares_0.y;
    var wide_0 : f32;
    if((aside_0 > 9.999999960041972e-13f))
    {
        wide_0 = dot(alpha_5 * alpha_5, squares_0) / aside_0;
    }
    else
    {
        wide_0 = alpha_5.x * alpha_5.y;
    }
    return sqrt(sqrt(wide_0));
}

fn smith_k_sampled_0( roughness_7 : f32) -> f32
{
    var _S84 : f32 = max(roughness_7, 0.045000001788139343f);
    return _S84 * _S84 / 2.0f;
}

fn smith_k_analytic_0( roughness_8 : f32) -> f32
{
    var r_1 : f32 = max(roughness_8, 0.045000001788139343f) + 1.0f;
    return r_1 * r_1 / 8.0f;
}

fn stretched_masking_0( direction_7 : vec3<f32>,  alpha_6 : vec2<f32>,  sampled_0 : bool) -> f32
{
    var roughness_9 : f32 = stretched_roughness_0(direction_7, alpha_6);
    var k_0 : f32;
    if(sampled_0)
    {
        k_0 = smith_k_sampled_0(roughness_9);
    }
    else
    {
        k_0 = smith_k_analytic_0(roughness_9);
    }
    var _S85 : f32 = max(direction_7.z, 9.9999997473787516e-05f);
    return _S85 / (_S85 * (1.0f - k_0) + k_0);
}

fn stretched_energy_0( v_9 : vec3<f32>,  alpha_7 : vec2<f32>) -> vec2<f32>
{
    var view_0 : vec3<f32> = vec3<f32>(v_9.xy, max(v_9.z, 9.9999997473787516e-05f));
    var _S86 : vec2<f32> = vec2<f32>(0.0f);
    var i_1 : u32 = u32(0);
    var kept_0 : vec2<f32> = _S86;
    loop
    {
        if((i_1 < u32(32)))
        {
        }
        else
        {
            break;
        }
        var _S87 : f32 = f32(i_1);
        var h_2 : vec3<f32> = stretched_normal_0(view_0, alpha_7, vec2<f32>((_S87 + 0.5f) / 32.0f, fract(_S87 * 0.6180340051651001f + 0.90625f)));
        var v_dot_h_0 : f32 = dot(view_0, h_2);
        var l_4 : vec3<f32> = vec3<f32>((2.0f * v_dot_h_0)) * h_2 - view_0;
        if(((l_4.z) <= 0.0f))
        {
            i_1 = i_1 + u32(1);
            continue;
        }
        var grazing_0 : f32 = pow(clamp(1.0f - v_dot_h_0, 0.0f, 1.0f), 5.0f);
        kept_0 = kept_0 + vec2<f32>(stretched_masking_0(l_4, alpha_7, true)) * vec2<f32>(1.0f - grazing_0, grazing_0);
        i_1 = i_1 + u32(1);
    }
    var aside_1 : vec2<f32> = alpha_7 * view_0.xy;
    var _S88 : f32 = view_0.z;
    return kept_0 * vec2<f32>((stretched_masking_0(view_0, alpha_7, true) / (2.0f * _S88 / (_S88 + sqrt(dot(aside_1, aside_1) + _S88 * _S88)) * 32.0f)));
}

fn layers_toward_0( layers_9 : ptr<function, SurfaceLayers_0>,  n_5 : vec3<f32>,  v_10 : vec3<f32>,  roughness_10 : f32) -> vec2<f32>
{
    coat_toward_0(&((*layers_9)), n_5, v_10);
    if(has_sheen_0((*layers_9)))
    {
        (*layers_9).sheen_seen_0 = sheen_energy_0(dot(n_5, v_10), (*layers_9).sheen_roughness_0);
    }
    if((((*layers_9).transmission_0) > 0.0f))
    {
        glass_toward_0(&((*layers_9)), n_5, v_10);
    }
    if((((*layers_9).anisotropy_0) > 0.0f))
    {
        var stretch_3 : vec3<f32> = (*layers_9).stretch_0 - n_5 * vec3<f32>(dot(n_5, (*layers_9).stretch_0));
        if(((dot(stretch_3, stretch_3)) < 9.9999997473787516e-05f))
        {
            (*layers_9).anisotropy_0 = 0.0f;
        }
        else
        {
            var _S89 : vec3<f32> = normalize(stretch_3);
            (*layers_9).stretch_0 = _S89;
            var _S90 : vec2<f32> = stretched_alpha_0(roughness_10, (*layers_9).anisotropy_0);
            (*layers_9).stretch_alpha_0 = _S90;
            return stretched_energy_0(stretched_frame_0(n_5, _S89, v_10), _S90);
        }
    }
    return ggx_energy_0(dot(n_5, v_10), roughness_10);
}

fn surface_reflectance_0( albedo_2 : vec3<f32>,  metallic_3 : f32,  dielectric_3 : vec4<f32>) -> vec4<f32>
{
    return mix(dielectric_3, vec4<f32>(albedo_2, 1.0f), vec4<f32>(metallic_3));
}

fn fresnel_schlick_0( cos_theta_0 : f32,  reflectance_0 : vec4<f32>) -> vec3<f32>
{
    var _S91 : vec3<f32> = reflectance_0.xyz;
    return _S91 + (vec3<f32>(reflectance_0.w) - _S91) * vec3<f32>(pow(clamp(1.0f - cos_theta_0, 0.0f, 1.0f), 5.0f));
}

fn film_colour_0( way_0 : f32,  shift_0 : vec3<f32>) -> vec3<f32>
{
    var turn_0 : f32 = 6.28318508333336467e-09f * way_0;
    var squared_0 : f32 = turn_0 * turn_0;
    var _S92 : vec3<f32> = cos(vec3<f32>(1.681e+06f, 1.7953e+06f, 2.2084e+06f) * vec3<f32>(turn_0) + shift_0) * exp(vec3<f32>(-4.327799808e+09f, -9.304599552e+09f, -6.612100096e+09f) * vec3<f32>(squared_0));
    var xyz_0 : vec3<f32> = _S92;
    xyz_0[i32(0)] = 0.84620201587677002f * _S92.x + 0.15379799902439117f * cos(2.2399e+06f * turn_0 + shift_0.x) * exp(-4.528200192e+09f * squared_0);
    return vec3<f32>(dot(vec3<f32>(2.689655065536499f, -1.2758619785308838f, -0.41379299759864807f), xyz_0), dot(vec3<f32>(-1.0221079587936401f, 1.9782869815826416f, 0.043820999562740326f), xyz_0), dot(vec3<f32>(0.061223998665809631f, -0.22449000179767609f, 1.1632659435272217f), xyz_0));
}

fn film_mirrors_0( base_3 : vec3<f32>,  ior_0 : f32,  thickness_2 : f32,  cosine_0 : f32) -> vec3<f32>
{
    var index_5 : f32 = mix(1.0f, ior_0, smoothstep(0.0f, 0.029999999329447746f, thickness_2));
    var inside_1 : f32 = sqrt(1.0f - (1.0f - cosine_0 * cosine_0) / (index_5 * index_5));
    var face_0 : f32 = (index_5 - 1.0f) / (index_5 + 1.0f);
    var front_2 : f32 = fresnel_schlick_0(cosine_0, vec4<f32>(vec3<f32>((face_0 * face_0)), 1.0f)).x;
    var _S93 : vec3<f32> = vec3<f32>(0.99989998340606689f);
    var root_1 : vec3<f32> = sqrt(clamp(base_3, vec3<f32>(0.0f), _S93));
    var _S94 : vec3<f32> = vec3<f32>(1.0f);
    var below_0 : vec3<f32> = (_S94 + root_1) / (_S94 - root_1);
    var _S95 : vec3<f32> = vec3<f32>(index_5);
    var step_0 : vec3<f32> = (below_0 - _S95) / (below_0 + _S95);
    var back_0 : vec3<f32> = fresnel_schlick_0(inside_1, vec4<f32>(step_0 * step_0, 1.0f));
    var shift_1 : vec3<f32> = vec3<f32>(3.1415927410125732f) * (_S94 + vec3<f32>((below_0 < _S95)));
    var _S96 : vec3<f32> = vec3<f32>(front_2);
    var _S97 : vec3<f32> = min(_S96 * back_0, _S93);
    var _S98 : f32 = 1.0f - front_2;
    var again_0 : vec3<f32> = vec3<f32>((_S98 * _S98)) * back_0 / (_S94 - _S97);
    var way_1 : f32 = 2.0f * index_5 * thickness_2 * inside_1;
    var _S99 : vec3<f32> = vec3<f32>(2.0f);
    var _S100 : vec3<f32> = sqrt(_S97);
    var swing_0 : vec3<f32> = _S99 * (again_0 - vec3<f32>(_S98)) * _S100;
    return saturate(_S96 + again_0 + swing_0 * film_colour_0(way_1, shift_1) + swing_0 * _S100 * film_colour_0(2.0f * way_1, _S99 * shift_1));
}

fn film_toward_0( layers_10 : ptr<function, SurfaceLayers_0>,  reflectance_1 : vec4<f32>,  n_6 : vec3<f32>,  v_11 : vec3<f32>)
{
    if((((*layers_10).film_0) <= 0.0f))
    {
        return;
    }
    var inside_2 : bool;
    if((((*layers_10).transmission_0) > 0.0f))
    {
        inside_2 = (((*layers_10).bend_0) < 1.0f);
    }
    else
    {
        inside_2 = false;
    }
    var cosine_1 : f32;
    if(inside_2)
    {
        cosine_1 = dot(n_6, (*layers_10).through_0);
    }
    else
    {
        cosine_1 = clamp(dot(n_6, v_11), 0.0099999997764825821f, 1.0f);
    }
    var mirrored_0 : vec3<f32>;
    if((cosine_1 > 0.0f))
    {
        mirrored_0 = film_mirrors_0(reflectance_1.xyz, (*layers_10).film_ior_0, (*layers_10).film_thickness_0, cosine_1);
    }
    else
    {
        mirrored_0 = vec3<f32>(1.0f);
    }
    var grazing_1 : f32;
    if(inside_2)
    {
        grazing_1 = 0.0f;
    }
    else
    {
        grazing_1 = pow(1.0f - cosine_1, 5.0f);
    }
    var facing_0 : vec3<f32> = saturate((mirrored_0 - vec3<f32>(grazing_1)) / vec3<f32>((1.0f - grazing_1)));
    if(inside_2)
    {
        cosine_1 = max(facing_0.x, max(facing_0.y, facing_0.z));
    }
    else
    {
        cosine_1 = 1.0f;
    }
    (*layers_10).film_seen_0 = vec4<f32>(facing_0, cosine_1);
    return;
}

fn filmed_0( reflectance_2 : vec4<f32>,  layers_11 : SurfaceLayers_0) -> vec4<f32>
{
    return mix(reflectance_2, layers_11.film_seen_0, vec4<f32>(layers_11.film_0));
}

fn hit_reflectance_0( s_3 : TracedSurface_0) -> vec4<f32>
{
    return filmed_0(surface_reflectance_0(s_3.albedo_0, s_3.metallic_0, s_3.dielectric_0), s_3.layers_0);
}

fn multiscatter_gain_0( energy_0 : vec2<f32>,  reflectance_3 : vec4<f32>) -> vec3<f32>
{
    return vec3<f32>(1.0f) + reflectance_3.xyz * vec3<f32>((1.0f / max(energy_0.x + energy_0.y, 0.0010000000474974513f) - 1.0f));
}

fn specular_albedo_0( energy_1 : vec2<f32>,  reflectance_4 : vec4<f32>) -> vec3<f32>
{
    return multiscatter_gain_0(energy_1, reflectance_4) * (reflectance_4.xyz * vec3<f32>(energy_1.x) + vec3<f32>((reflectance_4.w * energy_1.y)));
}

fn through_share_0( albedo_3 : vec3<f32>,  metallic_4 : f32,  reflectance_5 : vec4<f32>,  energy_2 : vec2<f32>,  layers_12 : SurfaceLayers_0) -> vec3<f32>
{
    return saturate(vec3<f32>(1.0f) - specular_albedo_0(energy_2, reflectance_5)) * vec3<f32>(((1.0f - metallic_4) * layers_12.transmission_0)) * albedo_3;
}

fn coat_albedo_0( layers_13 : SurfaceLayers_0) -> f32
{
    return layers_13.coat_0 * specular_albedo_0(layers_13.coat_energy_0, vec4<f32>(0.039999999105930328f, 0.039999999105930328f, 0.039999999105930328f, 1.0f)).x;
}

fn coat_transmission_0( layers_14 : SurfaceLayers_0) -> f32
{
    return 1.0f - coat_albedo_0(layers_14);
}

fn sheen_albedo_0( layers_15 : SurfaceLayers_0) -> vec3<f32>
{
    return layers_15.sheen_0 * vec3<f32>(min(layers_15.sheen_seen_0, 1.0f));
}

fn sheen_transmission_0( layers_16 : SurfaceLayers_0) -> f32
{
    var kept_1 : vec3<f32> = sheen_albedo_0(layers_16);
    return 1.0f - max(kept_1.x, max(kept_1.y, kept_1.z));
}

fn layers_transmission_0( layers_17 : SurfaceLayers_0) -> f32
{
    return coat_transmission_0(layers_17) * sheen_transmission_0(layers_17);
}

fn straight_share_0( s_4 : TracedSurface_0,  l_5 : vec3<f32>) -> vec3<f32>
{
    var _S101 : TracedSurface_0 = s_4;
    var _S102 : vec3<f32> = - l_5;
    var _S103 : vec3<f32> = facing_normal_0(s_4, _S102);
    _S101.normal_0 = _S103;
    var layers_18 : SurfaceLayers_0 = _S101.layers_0;
    layers_18.bend_0 = max(layers_18.bend_0, 1.0f / layers_18.bend_0);
    var energy_3 : vec2<f32> = layers_toward_0(&(layers_18), _S103, _S102, _S101.roughness_0);
    film_toward_0(&(layers_18), surface_reflectance_0(_S101.albedo_0, _S101.metallic_0, _S101.dielectric_0), _S103, _S102);
    _S101.layers_0 = layers_18;
    return through_share_0(_S101.albedo_0, _S101.metallic_0, hit_reflectance_0(_S101), energy_3, layers_18) * vec3<f32>(layers_transmission_0(layers_18));
}

fn body_left_0( absorption_3 : vec3<f32>,  length_0 : f32) -> vec3<f32>
{
    return exp(- absorption_3 * vec3<f32>(length_0));
}

fn behind_blend_0( t_3 : f32) -> f32
{
    return t_3 * 1.0000100135803223f + 9.99999997475242708e-07f;
}

fn light_left_0( s_5 : TracedSurface_0,  light_0 : LightSample_0,  medium_1 : vec3<f32>) -> vec3<f32>
{
    var _S104 : vec3<f32>;
    var _S105 : TracedSurface_0;
    var _S106 : u32;
    var ray_7 : TracedSegment_0;
    ray_7.origin_0 = ray_start_0(s_5, light_0.l_0);
    ray_7.tmin_0 = 0.0010000000474974513f;
    ray_7.direction_0 = light_0.l_0;
    ray_7.tmax_0 = min(light_0.distance_0, 10000.0f);
    ray_7.cone_0.width_0 = 0.0f;
    ray_7.cone_0.spread_0 = 0.0f;
    ray_7.blends_1 = light_0.blends_0;
    var _S107 : vec3<f32> = medium_along_0(s_5.layers_0, s_5.normal_0, light_0.l_0, medium_1);
    var _S108 : vec3<f32> = vec3<f32>(1.0f);
    var any_hit_2 : bool = true;
    var _S109 : vec3<f32> = _S107;
    var walked_0 : f32 = 0.0f;
    var crossed_0 : u32 = u32(0);
    var left_0 : vec3<f32> = _S108;
    loop
    {
        var _S110 : TracedSegment_0 = ray_7;
        loop
        {
            var ray_8 : TraceRay_0;
            ray_8.origin_1 = _S110.origin_0;
            ray_8.tmin_1 = _S110.tmin_0;
            ray_8.direction_1 = _S110.direction_0;
            ray_8.tmax_1 = _S110.tmax_0;
            ray_8.blends_2 = _S110.blends_1;
            var hit_2 : TraceHit_0 = trace_shadow_0(ray_8, any_hit_2);
            var _S111 : vec3<f32> = vec3<f32>(0.0f);
            _S104 = _S111;
            var _S112 : vec4<f32> = vec4<f32>(0.0f);
            var _S113 : vec2<f32> = vec2<f32>(0.0f);
            _S105 = TracedSurface_x24init_0(_S111, _S111, _S111, _S111, _S111, 0.0f, _S112, 0.0f, 0.0f, 0.0f, false, SurfaceLayers_x24init_0(0.0f, 0.0f, _S111, _S113, _S111, 0.0f, 0.0f, 0.0f, _S111, _S113, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, _S111, _S111, 0.0f, 0.0f, 0.0f, _S112), 0.0f);
            if((hit_2.instance_0) == u32(4294967295))
            {
                _S106 = u32(0);
                break;
            }
            _S106 = u32(1);
            break;
        }
        if(_S106 == u32(0))
        {
            break;
        }
        var _S114 : bool;
        if(_S106 == u32(1))
        {
            _S114 = true;
        }
        else
        {
            _S114 = (light_0.panes_0) == u32(0);
        }
        if(_S114)
        {
            return _S104;
        }
        if(any_hit_2)
        {
            any_hit_2 = false;
            continue;
        }
        var _S115 : bool;
        if(crossed_0 == (light_0.panes_0))
        {
            _S115 = true;
        }
        else
        {
            _S115 = !passes_glass_0(_S105.layers_0, light_0.glass_0);
        }
        if(_S115)
        {
            return _S104;
        }
        var t_4 : f32 = distance(ray_7.origin_0, _S105.position_0);
        var left_1 : vec3<f32> = left_0 * (straight_share_0(_S105, light_0.l_0) * body_left_0(_S109, t_4 - walked_0));
        var _S116 : vec3<f32> = medium_along_0(_S105.layers_0, _S105.face_normal_0, light_0.l_0, _S109);
        ray_7.tmin_0 = behind_blend_0(t_4);
        var _S117 : u32 = crossed_0 + u32(1);
        _S109 = _S116;
        walked_0 = t_4;
        crossed_0 = _S117;
        left_0 = left_1;
    }
    if(((light_0.distance_0) < 10000.0f))
    {
        _S109 = left_0 * body_left_0(_S109, light_0.distance_0 - walked_0);
    }
    else
    {
        _S109 = left_0;
    }
    return _S109;
}

struct EmitterPoint_0
{
     instance_6 : u32,
     triangle_6 : u32,
     barycentrics_3 : vec2<f32>,
     position_2 : vec3<f32>,
     normal_3 : vec3<f32>,
     density_0 : f32,
};

fn TracerScene_emitter_instances_0() -> u32
{
    var _S118 : u32;
    if(((traceFrame_0.sky_turn_0.w) > 0.5f))
    {
        _S118 = tracerInfo_0.instance_count_0;
    }
    else
    {
        _S118 = u32(0);
    }
    return _S118;
}

fn drawn_index_0( u_3 : f32,  count_1 : u32) -> u32
{
    return min(u32(u_3 * f32(count_1)), count_1 - u32(1));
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
    var _S119 : EmitterCell_0;
    _S119.keep_0 = keep_1;
    _S119.other_0 = other_1;
    _S119.chance_0 = chance_1;
    _S119.item_0 = item_1;
    return _S119;
}

fn load_emitter_0( record_0 : u32) -> EmitterCell_0
{
    var cell_1 : vec4<f32> = tracerRecords_0[record_0];
    return EmitterCell_x24init_0(cell_1.x, (bitcast<u32>((cell_1.y))), cell_1.z, (bitcast<u32>((cell_1.w))));
}

fn load_instance_emitter_0( index_6 : u32) -> EmitterCell_0
{
    return load_emitter_0(tracerInfo_0.instance_base_0 + index_6 * u32(8) + u32(8) - u32(1));
}

fn TracerScene_emitter_instance_0( index_7 : u32) -> EmitterCell_0
{
    return load_instance_emitter_0(index_7);
}

fn load_triangle_emitter_0( index_8 : u32) -> EmitterCell_0
{
    return load_emitter_0(tracerInfo_0.emitter_base_0 + index_8);
}

fn TracerScene_emitter_triangle_0( index_9 : u32) -> EmitterCell_0
{
    return load_triangle_emitter_0(index_9);
}

fn triangle_point_0( u_4 : vec2<f32>) -> vec2<f32>
{
    var _S120 : f32 = u_4.y;
    var _S121 : f32 = u_4.x;
    var _S122 : vec2<f32>;
    if((_S120 > _S121))
    {
        var _S123 : f32 = 0.5f * _S121;
        _S122 = vec2<f32>(_S123, _S120 - _S123);
    }
    else
    {
        var _S124 : f32 = 0.5f * _S120;
        _S122 = vec2<f32>(_S121 - _S124, _S124);
    }
    return _S122;
}

struct EmitterCorners_0
{
     a_6 : vec3<f32>,
     b_5 : vec3<f32>,
     c_6 : vec3<f32>,
};

fn world_corners_0( instance_7 : u32,  triangle_7 : u32) -> EmitterCorners_0
{
    var inst_2 : TraceInstance_0 = load_instance_0(instance_7);
    var tri_2 : vec4<u32> = tracerTriangles_0[triangle_7];
    var o_0 : EmitterCorners_0;
    o_0.a_6 = transform_point_0(inst_2.object_to_world_0, trace_position_0(tri_2.x));
    o_0.b_5 = transform_point_0(inst_2.object_to_world_0, trace_position_0(tri_2.y));
    o_0.c_6 = transform_point_0(inst_2.object_to_world_0, trace_position_0(tri_2.z));
    return o_0;
}

fn TracerScene_emitter_corners_0( instance_8 : u32,  triangle_8 : u32) -> EmitterCorners_0
{
    return world_corners_0(instance_8, triangle_8);
}

fn emitter_span_0( corners_0 : EmitterCorners_0) -> vec3<f32>
{
    return cross(corners_0.b_5 - corners_0.a_6, corners_0.c_6 - corners_0.a_6);
}

fn density_over_0( chance_2 : f32,  span_0 : vec3<f32>) -> f32
{
    return chance_2 / max(0.5f * length(span_0), 9.99999968265522539e-21f);
}

fn draw_emitter_0( which_0 : vec2<f32>,  part_0 : vec2<f32>,  place_0 : vec2<f32>) -> EmitterPoint_0
{
    var o_1 : EmitterPoint_0;
    var _S125 : u32 = drawn_index_0(which_0.x, TracerScene_emitter_instances_0());
    o_1.instance_6 = _S125;
    var _S126 : EmitterCell_0 = TracerScene_emitter_instance_0(_S125);
    var of_instance_0 : EmitterCell_0;
    if(((which_0.y) >= (_S126.keep_0)))
    {
        o_1.instance_6 = _S126.other_0;
        of_instance_0 = TracerScene_emitter_instance_0(_S126.other_0);
    }
    else
    {
        of_instance_0 = _S126;
    }
    var first_2 : u32 = of_instance_0.item_0 + u32(1);
    var _S127 : EmitterCell_0 = TracerScene_emitter_triangle_0(first_2 + drawn_index_0(part_0.x, TracerScene_emitter_triangle_0(of_instance_0.item_0).item_0));
    var of_triangle_0 : EmitterCell_0;
    if(((part_0.y) >= (_S127.keep_0)))
    {
        of_triangle_0 = TracerScene_emitter_triangle_0(first_2 + _S127.other_0);
    }
    else
    {
        of_triangle_0 = _S127;
    }
    o_1.triangle_6 = of_triangle_0.item_0;
    var _S128 : vec2<f32> = triangle_point_0(place_0);
    o_1.barycentrics_3 = _S128;
    var _S129 : EmitterCorners_0 = TracerScene_emitter_corners_0(o_1.instance_6, of_triangle_0.item_0);
    var _S130 : f32 = _S128.x;
    var _S131 : f32 = _S128.y;
    o_1.position_2 = _S129.a_6 * vec3<f32>((1.0f - _S130 - _S131)) + _S129.b_5 * vec3<f32>(_S130) + _S129.c_6 * vec3<f32>(_S131);
    var span_1 : vec3<f32> = emitter_span_0(_S129);
    o_1.normal_3 = span_1 / vec3<f32>(max(length(span_1), 9.99999968265522539e-21f));
    o_1.density_0 = density_over_0(of_instance_0.chance_0 * of_triangle_0.chance_0, span_1);
    return o_1;
}

struct SkyDraw_0
{
     direction_8 : vec3<f32>,
     pdf_0 : f32,
};

fn cube_direction_0( face_1 : u32,  uv_3 : vec2<f32>) -> vec3<f32>
{
    var a_7 : f32 = 2.0f * uv_3.x - 1.0f;
    var b_6 : f32 = 1.0f - 2.0f * uv_3.y;
    var dir_0 : vec3<f32>;
    switch(face_1)
    {
    case u32(0):
        {
            dir_0 = vec3<f32>(1.0f, b_6, - a_7);
        }
    case u32(1):
        {
            dir_0 = vec3<f32>(-1.0f, b_6, a_7);
        }
    case u32(2):
        {
            dir_0 = vec3<f32>(a_7, 1.0f, - b_6);
        }
    case u32(3):
        {
            dir_0 = vec3<f32>(a_7, -1.0f, b_6);
        }
    case u32(4):
        {
            dir_0 = vec3<f32>(a_7, b_6, 1.0f);
        }
    default :
        {
            dir_0 = vec3<f32>(- a_7, b_6, -1.0f);
        }
    }
    return normalize(dir_0);
}

fn turn_about_up_0( dir_1 : vec3<f32>,  yaw_0 : f32) -> vec3<f32>
{
    var c_7 : f32 = cos(yaw_0);
    var s_6 : f32 = sin(yaw_0);
    var _S132 : f32 = dir_1.x;
    var _S133 : f32 = dir_1.z;
    return vec3<f32>(c_7 * _S132 + s_6 * _S133, dir_1.y, c_7 * _S133 - s_6 * _S132);
}

fn sky_cell_density_0( share_0 : f32,  uv_4 : vec2<f32>) -> f32
{
    var at_3 : vec2<f32> = vec2<f32>(2.0f) * uv_4 - vec2<f32>(1.0f);
    var squared_1 : f32 = 1.0f + dot(at_3, at_3);
    return share_0 * squared_1 * sqrt(squared_1) / 24.0f;
}

fn draw_sky_0( pick_0 : vec2<f32>,  within_0 : vec2<f32>) -> SkyDraw_0
{
    var _S134 : u32 = u32(traceFrame_0.sky_turn_0.z);
    var index_10 : u32 = drawn_index_0(pick_0.x, u32(6) * _S134 * _S134);
    var _S135 : u32 = u32(traceFrame_0.sky_turn_0.z);
    var _S136 : u32 = index_10 % _S135;
    var _S137 : i32 = i32(_S136);
    var _S138 : u32 = index_10 / _S135;
    var _S139 : vec3<i32> = vec3<i32>(_S137, i32(_S138), i32(0));
    var _S140 : vec4<f32> = (textureLoad((tracerSkyTable_0), ((_S139)).xy, ((_S139)).z));
    var kept_2 : bool = ((pick_0.y) < (_S140.x));
    var index_11 : u32;
    if(!kept_2)
    {
        index_11 = u32(_S140.y);
    }
    else
    {
        index_11 = index_10;
    }
    var row_2 : u32 = index_11 / _S134;
    var _S141 : u32 = index_11 % _S134;
    var _S142 : f32 = f32(_S141);
    var _S143 : u32 = row_2 % _S134;
    var uv_5 : vec2<f32> = (vec2<f32>(_S142, f32(_S143)) + within_0) / vec2<f32>(f32(_S134));
    var o_2 : SkyDraw_0;
    var _S144 : u32 = row_2 / _S134;
    o_2.direction_8 = turn_about_up_0(cube_direction_0(_S144, uv_5), - traceFrame_0.sky_turn_0.x);
    var _S145 : f32;
    if(kept_2)
    {
        _S145 = _S140.z;
    }
    else
    {
        _S145 = _S140.w;
    }
    o_2.pdf_0 = sky_cell_density_0(_S145, uv_5);
    return o_2;
}

fn shadowed_0( s_7 : TracedSurface_0,  light_1 : LightSample_0,  medium_2 : vec3<f32>) -> vec3<f32>
{
    var _S146 : vec3<f32>;
    if((any((((light_1.radiance_0) > vec3<f32>(0.0f))))))
    {
        _S146 = light_1.radiance_0 * light_left_0(s_7, light_1, medium_2);
    }
    else
    {
        _S146 = vec3<f32>(0.0f);
    }
    return _S146;
}

struct PathRng_0
{
     seed_0 : u32,
     index_12 : u32,
     dimension_0 : u32,
};

fn owen_scramble_0( x_2 : u32,  seed_1 : u32) -> u32
{
    var _S147 : u32 = reverseBits(x_2);
    var _S148 : u32 = (((_S147 ^ ((_S147 * u32(1025551850))))) + seed_1) * ((((seed_1 >> (u32(16)))) | (u32(1))));
    var _S149 : u32 = (_S148 ^ ((_S148 * u32(89287766))));
    return reverseBits((_S149 ^ ((_S149 * u32(1403136100)))));
}

fn sobol_second_0( index_13 : u32) -> u32
{
    var x_3 : u32 = reverseBits(index_13);
    var x_4 : u32 = (x_3 ^ (((x_3 << (u32(16))))));
    var x_5 : u32 = (x_4 ^ (((((x_4 & (u32(16711935)))) << (u32(8))))));
    var x_6 : u32 = (x_5 ^ (((((x_5 & (u32(252645135)))) << (u32(4))))));
    var x_7 : u32 = (x_6 ^ (((((x_6 & (u32(858993459)))) << (u32(2))))));
    return (x_7 ^ (((((x_7 & (u32(1431655765)))) << (u32(1))))));
}

fn rng_next_0( rng_0 : ptr<function, PathRng_0>) -> f32
{
    var pair_0 : u32 = mix_bits_0((((*rng_0).seed_0) ^ ((mix_bits_0((((*rng_0).dimension_0) >> (u32(1))))))));
    var index_14 : u32 = owen_scramble_0((*rng_0).index_12, pair_0);
    var second_0 : bool = ((((*rng_0).dimension_0) & (u32(1)))) != u32(0);
    var bits_2 : u32;
    if(second_0)
    {
        bits_2 = sobol_second_0(index_14);
    }
    else
    {
        bits_2 = reverseBits(index_14);
    }
    (*rng_0).dimension_0 = (*rng_0).dimension_0 + u32(1);
    var _S150 : u32;
    if(second_0)
    {
        _S150 = u32(2);
    }
    else
    {
        _S150 = u32(1);
    }
    return f32(owen_scramble_0(bits_2, mix_bits_0((pair_0 ^ (_S150))))) / 4.294967296e+09f;
}

fn rng_next_pair_0( rng_1 : ptr<function, PathRng_0>) -> vec2<f32>
{
    (*rng_1).dimension_0 = (*rng_1).dimension_0 + ((((*rng_1).dimension_0) & (u32(1))));
    var x_8 : f32 = rng_next_0(&((*rng_1)));
    var _S151 : f32 = rng_next_0(&((*rng_1)));
    return vec2<f32>(x_8, _S151);
}

struct Bounce_0
{
     direction_9 : vec3<f32>,
     weight_0 : vec3<f32>,
     pdf_1 : f32,
};

fn has_layers_0( layers_19 : SurfaceLayers_0) -> bool
{
    var _S152 : bool;
    if(((layers_19.coat_0) > 0.0f))
    {
        _S152 = true;
    }
    else
    {
        _S152 = has_sheen_0(layers_19);
    }
    if(_S152)
    {
        _S152 = true;
    }
    else
    {
        _S152 = ((layers_19.anisotropy_0) > 0.0f);
    }
    if(_S152)
    {
        _S152 = true;
    }
    else
    {
        _S152 = ((layers_19.transmission_0) > 0.0f);
    }
    if(_S152)
    {
        _S152 = true;
    }
    else
    {
        _S152 = ((layers_19.film_0) > 0.0f);
    }
    return _S152;
}

fn specular_lobe_probability_0( albedo_4 : vec3<f32>,  metallic_5 : f32,  reflectance_6 : vec4<f32>,  n_dot_v_3 : f32) -> f32
{
    const LUMA_0 : vec3<f32> = vec3<f32>(0.2125999927520752f, 0.71520000696182251f, 0.072200000286102295f);
    var fresnel_0 : vec3<f32> = fresnel_schlick_0(n_dot_v_3, reflectance_6);
    var specular_0 : f32 = dot(fresnel_0, LUMA_0);
    return clamp(specular_0 / max(specular_0 + dot((vec3<f32>(1.0f) - fresnel_0) * vec3<f32>((1.0f - metallic_5)) * albedo_4, LUMA_0), 9.99999997475242708e-07f), 0.10000000149011612f, 1.0f);
}

fn ggx_visible_normal_pdf_0( n_dot_v_4 : f32,  n_dot_h_0 : f32,  alpha_8 : f32) -> f32
{
    var a2_0 : f32 = alpha_8 * alpha_8;
    var d_2 : f32 = n_dot_h_0 * n_dot_h_0 * (a2_0 - 1.0f) + 1.0f;
    return a2_0 / (3.1415927410125732f * d_2 * d_2) * (2.0f * n_dot_v_4 / (n_dot_v_4 + sqrt(a2_0 + (1.0f - a2_0) * n_dot_v_4 * n_dot_v_4))) / (4.0f * n_dot_v_4);
}

fn distribution_ggx_0( n_dot_h_1 : f32,  roughness_11 : f32) -> f32
{
    var _S153 : f32 = max(roughness_11, 0.045000001788139343f);
    var a_8 : f32 = _S153 * _S153;
    var a2_1 : f32 = a_8 * a_8;
    var denom_0 : f32 = n_dot_h_1 * n_dot_h_1 * (a2_1 - 1.0f) + 1.0f;
    return a2_1 / (3.1415927410125732f * max(denom_0 * denom_0, 9.99999968265522539e-21f));
}

fn geometry_smith_k_0( n_dot_v_5 : f32,  n_dot_l_0 : f32,  k_1 : f32) -> f32
{
    var _S154 : f32 = 1.0f - k_1;
    return n_dot_v_5 / max(n_dot_v_5 * _S154 + k_1, 9.99999997475242708e-07f) * (n_dot_l_0 / max(n_dot_l_0 * _S154 + k_1, 9.99999997475242708e-07f));
}

fn ggx_single_scatter_0( n_dot_v_6 : f32,  n_dot_l_1 : f32,  n_dot_h_2 : f32,  h_dot_v_0 : f32,  roughness_12 : f32,  reflectance_7 : vec4<f32>,  k_2 : f32) -> vec3<f32>
{
    return vec3<f32>((distribution_ggx_0(n_dot_h_2, roughness_12) * geometry_smith_k_0(n_dot_v_6, n_dot_l_1, k_2))) * fresnel_schlick_0(h_dot_v_0, reflectance_7) / vec3<f32>(max(4.0f * n_dot_v_6 * n_dot_l_1, 9.99999997475242708e-07f));
}

fn lambert_diffuse_0( albedo_5 : vec3<f32>) -> vec3<f32>
{
    return albedo_5 / vec3<f32>(3.1415927410125732f);
}

fn brdf_smith_k_0( n_7 : vec3<f32>,  v_12 : vec3<f32>,  l_6 : vec3<f32>,  albedo_6 : vec3<f32>,  metallic_6 : f32,  roughness_13 : f32,  reflectance_8 : vec4<f32>,  radiance_1 : vec3<f32>,  k_3 : f32,  energy_4 : vec2<f32>) -> vec3<f32>
{
    var h_3 : vec3<f32> = normalize(l_6 + v_12);
    var _S155 : f32 = max(dot(n_7, l_6), 0.0f);
    return (saturate(vec3<f32>(1.0f) - specular_albedo_0(energy_4, reflectance_8)) * vec3<f32>((1.0f - metallic_6)) * lambert_diffuse_0(albedo_6) + multiscatter_gain_0(energy_4, reflectance_8) * ggx_single_scatter_0(max(dot(n_7, v_12), 9.9999997473787516e-05f), _S155, max(dot(n_7, h_3), 0.0f), max(dot(h_3, v_12), 0.0f), max(roughness_13, 0.045000001788139343f), reflectance_8, k_3)) * radiance_1 * vec3<f32>(_S155);
}

fn brdf_sampled_0( n_8 : vec3<f32>,  v_13 : vec3<f32>,  l_7 : vec3<f32>,  albedo_7 : vec3<f32>,  metallic_7 : f32,  roughness_14 : f32,  reflectance_9 : vec4<f32>,  energy_5 : vec2<f32>) -> vec3<f32>
{
    return brdf_smith_k_0(n_8, v_13, l_7, albedo_7, metallic_7, roughness_14, reflectance_9, vec3<f32>(1.0f), smith_k_sampled_0(roughness_14), energy_5);
}

fn bounce_towards_0( direction_10 : vec3<f32>,  n_9 : vec3<f32>,  face_normal_2 : vec3<f32>,  v_14 : vec3<f32>,  albedo_8 : vec3<f32>,  metallic_8 : f32,  roughness_15 : f32,  reflectance_10 : vec4<f32>,  energy_6 : vec2<f32>) -> Bounce_0
{
    var o_3 : Bounce_0;
    var _S156 : vec3<f32> = normalize(direction_10);
    o_3.direction_9 = _S156;
    o_3.weight_0 = vec3<f32>(0.0f);
    o_3.pdf_1 = 0.0f;
    var n_dot_l_2 : f32 = dot(n_9, _S156);
    var _S157 : bool;
    if((n_dot_l_2 <= 0.0f))
    {
        _S157 = true;
    }
    else
    {
        _S157 = ((dot(face_normal_2, o_3.direction_9)) <= 0.0f);
    }
    if(_S157)
    {
        return o_3;
    }
    var _S158 : f32 = max(dot(n_9, v_14), 9.9999997473787516e-05f);
    var specular_1 : f32 = specular_lobe_probability_0(albedo_8, metallic_8, reflectance_10, _S158);
    var _S159 : f32 = specular_1 * ggx_visible_normal_pdf_0(_S158, max(dot(n_9, normalize(v_14 + o_3.direction_9)), 0.0f), roughness_15 * roughness_15) + (1.0f - specular_1) * n_dot_l_2 / 3.1415927410125732f;
    o_3.pdf_1 = _S159;
    o_3.weight_0 = brdf_sampled_0(n_9, v_14, o_3.direction_9, albedo_8, metallic_8, roughness_15, reflectance_10, energy_6) / vec3<f32>(max(_S159, 9.99999997475242708e-07f));
    return o_3;
}

fn layers_face_0( layers_20 : SurfaceLayers_0,  n_10 : vec3<f32>,  l_8 : vec3<f32>) -> bool
{
    var _S160 : bool;
    if(((dot(n_10, l_8)) > 0.0f))
    {
        _S160 = true;
    }
    else
    {
        _S160 = goes_through_0(layers_20, n_10, l_8);
    }
    if(_S160)
    {
        _S160 = true;
    }
    else
    {
        if(((layers_20.coat_0) > 0.0f))
        {
            _S160 = ((dot(layers_20.coat_normal_0, l_8)) > 0.0f);
        }
        else
        {
            _S160 = false;
        }
    }
    return _S160;
}

fn lobe_chance_0( share_1 : f32) -> f32
{
    var _S161 : f32;
    if((share_1 > 9.99999997475242708e-07f))
    {
        _S161 = max(share_1, 0.10000000149011612f);
    }
    else
    {
        _S161 = 0.0f;
    }
    return _S161;
}

fn layered_chances_0( albedo_9 : vec3<f32>,  metallic_9 : f32,  reflectance_11 : vec4<f32>,  energy_7 : vec2<f32>,  layers_21 : SurfaceLayers_0) -> vec4<f32>
{
    const LUMA_1 : vec3<f32> = vec3<f32>(0.2125999927520752f, 0.71520000696182251f, 0.072200000286102295f);
    var mirrored_1 : vec3<f32> = specular_albedo_0(energy_7, reflectance_11);
    var under_all_0 : f32 = layers_transmission_0(layers_21);
    var _S162 : f32 = lobe_chance_0(coat_albedo_0(layers_21));
    var _S163 : f32 = lobe_chance_0(under_all_0 * dot(mirrored_1, LUMA_1));
    var _S164 : f32 = lobe_chance_0(under_all_0 * dot(saturate(vec3<f32>(1.0f) - mirrored_1) * vec3<f32>((1.0f - metallic_9)) * albedo_9 * vec3<f32>((1.0f - layers_21.transmission_0)), LUMA_1));
    var _S165 : f32 = lobe_chance_0(coat_transmission_0(layers_21) * dot(sheen_albedo_0(layers_21), LUMA_1));
    return vec4<f32>(_S162, _S163, _S164, _S165) / vec4<f32>((_S162 + _S163 + _S164 + _S165 + lobe_chance_0(under_all_0 * dot(through_share_0(albedo_9, metallic_9, reflectance_11, energy_7, layers_21), LUMA_1))));
}

fn stretched_distribution_0( h_4 : vec3<f32>,  alpha_9 : vec2<f32>) -> f32
{
    var slope_0 : vec2<f32> = h_4.xy / alpha_9;
    var _S166 : f32 = h_4.z;
    var d_3 : f32 = dot(slope_0, slope_0) + _S166 * _S166;
    return 1.0f / (3.1415927410125732f * alpha_9.x * alpha_9.y * d_3 * d_3);
}

fn stretched_pdf_0( v_15 : vec3<f32>,  h_5 : vec3<f32>,  alpha_10 : vec2<f32>) -> f32
{
    var aside_2 : vec2<f32> = alpha_10 * v_15.xy;
    var _S167 : f32 = max(v_15.z, 9.9999997473787516e-05f);
    return stretched_distribution_0(h_5, alpha_10) / (2.0f * (_S167 + sqrt(dot(aside_2, aside_2) + _S167 * _S167)));
}

fn base_pdf_0( n_11 : vec3<f32>,  v_16 : vec3<f32>,  h_6 : vec3<f32>,  roughness_16 : f32,  layers_22 : SurfaceLayers_0) -> f32
{
    if(((layers_22.anisotropy_0) > 0.0f))
    {
        return stretched_pdf_0(stretched_frame_0(n_11, layers_22.stretch_0, v_16), stretched_frame_0(n_11, layers_22.stretch_0, h_6), layers_22.stretch_alpha_0);
    }
    return ggx_visible_normal_pdf_0(max(dot(n_11, v_16), 9.9999997473787516e-05f), max(dot(n_11, h_6), 0.0f), roughness_16 * roughness_16);
}

fn through_chance_0( chances_0 : vec4<f32>,  layers_23 : SurfaceLayers_0) -> f32
{
    var _S168 : bool;
    if(((layers_23.transmission_0) <= 0.0f))
    {
        _S168 = true;
    }
    else
    {
        var _S169 : vec3<f32> = layers_23.through_0;
        _S168 = ((dot(_S169, _S169)) <= 0.0f);
    }
    if(_S168)
    {
        return 0.0f;
    }
    return saturate(1.0f - (chances_0.x + chances_0.y + chances_0.z + chances_0.w));
}

fn narrow_mirror_density_0( n_12 : vec3<f32>,  u_5 : vec3<f32>,  l_9 : vec3<f32>,  alpha_11 : f32) -> f32
{
    var h_7 : vec3<f32> = u_5 + l_9;
    var size_1 : f32 = dot(h_7, h_7);
    var _S170 : bool;
    if((size_1 < 9.999999960041972e-13f))
    {
        _S170 = true;
    }
    else
    {
        _S170 = ((dot(n_12, h_7)) <= 0.0f);
    }
    if(_S170)
    {
        return 0.0f;
    }
    var h_8 : vec3<f32> = h_7 / vec3<f32>(sqrt(size_1));
    var aside_3 : vec3<f32> = cross(n_12, h_8);
    var n_dot_h_3 : f32 = dot(n_12, h_8);
    var _S171 : f32 = max(dot(n_12, u_5), 9.9999997473787516e-05f);
    var a2_2 : f32 = alpha_11 * alpha_11;
    var d_4 : f32 = n_dot_h_3 * n_dot_h_3 * a2_2 + dot(aside_3, aside_3);
    return a2_2 * (2.0f / (_S171 + sqrt(a2_2 + (1.0f - a2_2) * _S171 * _S171))) / (12.566370964050293f * d_4 * d_4);
}

fn through_density_0( layers_24 : SurfaceLayers_0,  n_13 : vec3<f32>,  l_10 : vec3<f32>) -> f32
{
    var down_1 : f32 = - dot(n_13, l_10);
    var _S172 : bool;
    if((down_1 <= 0.0f))
    {
        _S172 = true;
    }
    else
    {
        _S172 = ((layers_24.through_alpha_0) <= 0.0f);
    }
    if(_S172)
    {
        _S172 = true;
    }
    else
    {
        _S172 = ((dot(n_13, layers_24.through_0)) <= 0.0f);
    }
    if(_S172)
    {
        return 0.0f;
    }
    return narrow_mirror_density_0(n_13, layers_24.through_0, l_10 + vec3<f32>((2.0f * down_1)) * n_13, layers_24.through_alpha_0) + narrow_mirror_density_0(n_13, layers_24.through_0, l_10, layers_24.through_alpha_0);
}

fn layered_pdf_0( n_14 : vec3<f32>,  v_17 : vec3<f32>,  l_11 : vec3<f32>,  roughness_17 : f32,  layers_25 : SurfaceLayers_0,  chances_1 : vec4<f32>) -> f32
{
    var h_9 : vec3<f32> = normalize(v_17 + l_11);
    var mirrored_2 : f32;
    if(((dot(n_14, h_9)) > 0.0f))
    {
        mirrored_2 = chances_1.y * base_pdf_0(n_14, v_17, h_9, roughness_17, layers_25);
    }
    else
    {
        mirrored_2 = 0.0f;
    }
    var _S173 : f32 = dot(n_14, l_11);
    var pdf_2 : f32 = mirrored_2 + chances_1.z * max(_S173, 0.0f) / 3.1415927410125732f;
    var pdf_3 : f32;
    if((_S173 > 0.0f))
    {
        pdf_3 = pdf_2 + chances_1.w / 6.2831854820251465f;
    }
    else
    {
        pdf_3 = pdf_2;
    }
    var _S174 : f32 = chances_1.x;
    var _S175 : bool;
    if((_S174 > 0.0f))
    {
        _S175 = ((dot(layers_25.coat_normal_0, h_9)) > 0.0f);
    }
    else
    {
        _S175 = false;
    }
    if(_S175)
    {
        var _S176 : f32 = layers_25.coat_roughness_0;
        pdf_3 = pdf_3 + _S174 * ggx_visible_normal_pdf_0(max(dot(layers_25.coat_normal_0, v_17), 9.9999997473787516e-05f), max(dot(layers_25.coat_normal_0, h_9), 0.0f), _S176 * _S176);
    }
    return pdf_3 + through_chance_0(chances_1, layers_25) * through_density_0(layers_25, n_14, l_11);
}

fn stretched_brdf_0( v_18 : vec3<f32>,  l_12 : vec3<f32>,  albedo_10 : vec3<f32>,  metallic_10 : f32,  alpha_12 : vec2<f32>,  reflectance_12 : vec4<f32>,  radiance_2 : vec3<f32>,  energy_8 : vec2<f32>,  sampled_1 : bool) -> vec3<f32>
{
    var _S177 : f32 = l_12.z;
    if((_S177 <= 0.0f))
    {
        return vec3<f32>(0.0f);
    }
    var h_10 : vec3<f32> = normalize(v_18 + l_12);
    return (saturate(vec3<f32>(1.0f) - specular_albedo_0(energy_8, reflectance_12)) * vec3<f32>((1.0f - metallic_10)) * lambert_diffuse_0(albedo_10) + multiscatter_gain_0(energy_8, reflectance_12) * fresnel_schlick_0(max(dot(h_10, v_18), 0.0f), reflectance_12) * vec3<f32>((stretched_distribution_0(h_10, alpha_12) * (stretched_masking_0(v_18, alpha_12, sampled_1) * stretched_masking_0(l_12, alpha_12, sampled_1)) / max(4.0f * max(v_18.z, 9.9999997473787516e-05f) * _S177, 9.99999997475242708e-07f)))) * radiance_2 * vec3<f32>(_S177);
}

fn base_brdf_0( n_15 : vec3<f32>,  v_19 : vec3<f32>,  l_13 : vec3<f32>,  albedo_11 : vec3<f32>,  metallic_11 : f32,  roughness_18 : f32,  reflectance_13 : vec4<f32>,  radiance_3 : vec3<f32>,  energy_9 : vec2<f32>,  layers_26 : SurfaceLayers_0,  sampled_2 : bool) -> vec3<f32>
{
    if(((layers_26.anisotropy_0) > 0.0f))
    {
        return stretched_brdf_0(stretched_frame_0(n_15, layers_26.stretch_0, v_19), stretched_frame_0(n_15, layers_26.stretch_0, l_13), albedo_11, metallic_11, layers_26.stretch_alpha_0, reflectance_13, radiance_3, energy_9, sampled_2);
    }
    var k_4 : f32;
    if(sampled_2)
    {
        k_4 = smith_k_sampled_0(roughness_18);
    }
    else
    {
        k_4 = smith_k_analytic_0(roughness_18);
    }
    return brdf_smith_k_0(n_15, v_19, l_13, albedo_11, metallic_11, roughness_18, reflectance_13, radiance_3, k_4, energy_9);
}

fn sheen_hiding_0( cosine_2 : f32,  roughness_19 : f32) -> f32
{
    var smoothness_0 : f32 = 1.0f - roughness_19 * roughness_19;
    var t_5 : f32 = smoothness_0 * smoothness_0;
    var a_9 : f32 = mix(21.547300338745117f, 25.324499130249023f, t_5);
    var b_7 : f32 = mix(3.8298699855804443f, 3.324350118637085f, t_5);
    var c_8 : f32 = mix(0.19822999835014343f, 0.16800999641418457f, t_5);
    var d_5 : f32 = mix(-1.9775999784469604f, -1.2739299535751343f, t_5);
    var e_3 : f32 = mix(-4.3205399513244629f, -4.8596701622009277f, t_5);
    var x_9 : f32 = clamp(cosine_2, 9.9999997473787516e-05f, 1.0f);
    var _S178 : bool = (x_9 < 0.5f);
    var near_0 : f32;
    if(_S178)
    {
        near_0 = x_9;
    }
    else
    {
        near_0 = 1.0f - x_9;
    }
    var curve_0 : f32 = a_9 / (1.0f + b_7 * pow(max(near_0, 1.00000001168609742e-07f), c_8)) + d_5 * near_0 + e_3;
    if(_S178)
    {
        return exp(curve_0);
    }
    return exp(2.0f * (a_9 / (1.0f + b_7 * pow(0.5f, c_8)) + d_5 * 0.5f + e_3) - curve_0);
}

fn sheen_distribution_0( n_dot_h_4 : f32,  roughness_20 : f32) -> f32
{
    var power_0 : f32 = 1.0f / (roughness_20 * roughness_20);
    return (2.0f + power_0) * pow(max(1.0f - n_dot_h_4 * n_dot_h_4, 1.00000001168609742e-07f), 0.5f * power_0) / 6.2831854820251465f;
}

fn sheen_lobe_0( n_16 : vec3<f32>,  v_20 : vec3<f32>,  l_14 : vec3<f32>,  roughness_21 : f32) -> f32
{
    var n_dot_l_3 : f32 = dot(n_16, l_14);
    if((n_dot_l_3 <= 0.0f))
    {
        return 0.0f;
    }
    var _S179 : f32 = max(dot(n_16, v_20), 9.9999997473787516e-05f);
    return sheen_distribution_0(saturate(dot(n_16, normalize(v_20 + l_14))), roughness_21) / ((1.0f + sheen_hiding_0(_S179, roughness_21) + sheen_hiding_0(n_dot_l_3, roughness_21)) * 4.0f * _S179);
}

fn layered_brdf_0( n_17 : vec3<f32>,  v_21 : vec3<f32>,  l_15 : vec3<f32>,  albedo_12 : vec3<f32>,  metallic_12 : f32,  roughness_22 : f32,  reflectance_14 : vec4<f32>,  radiance_4 : vec3<f32>,  energy_10 : vec2<f32>,  layers_27 : SurfaceLayers_0,  sampled_3 : bool) -> vec3<f32>
{
    var below_1 : vec3<f32>;
    if(goes_through_0(layers_27, n_17, l_15))
    {
        below_1 = through_share_0(albedo_12, metallic_12, reflectance_14, energy_10, layers_27) * radiance_4 * vec3<f32>(through_density_0(layers_27, n_17, l_15));
    }
    else
    {
        below_1 = base_brdf_0(n_17, v_21, l_15, albedo_12 * vec3<f32>((1.0f - layers_27.transmission_0)), metallic_12, roughness_22, reflectance_14, radiance_4, energy_10, layers_27, sampled_3);
    }
    if(has_sheen_0(layers_27))
    {
        below_1 = below_1 * vec3<f32>(sheen_transmission_0(layers_27)) + layers_27.sheen_0 * radiance_4 * vec3<f32>((sheen_lobe_0(n_17, v_21, l_15, layers_27.sheen_roughness_0) / max(layers_27.sheen_seen_0, 1.0f)));
    }
    if(((layers_27.coat_0) <= 0.0f))
    {
        return below_1;
    }
    if(((dot(layers_27.coat_normal_0, l_15)) <= 0.0f))
    {
        return below_1 * vec3<f32>(coat_transmission_0(layers_27));
    }
    var coat_k_0 : f32;
    if(sampled_3)
    {
        coat_k_0 = smith_k_sampled_0(layers_27.coat_roughness_0);
    }
    else
    {
        coat_k_0 = smith_k_analytic_0(layers_27.coat_roughness_0);
    }
    return below_1 * vec3<f32>(coat_transmission_0(layers_27)) + brdf_smith_k_0(layers_27.coat_normal_0, v_21, l_15, vec3<f32>(0.0f), 0.0f, layers_27.coat_roughness_0, vec4<f32>(0.039999999105930328f, 0.039999999105930328f, 0.039999999105930328f, 1.0f), radiance_4, coat_k_0, layers_27.coat_energy_0) * vec3<f32>(layers_27.coat_0);
}

fn layered_sampled_0( n_18 : vec3<f32>,  v_22 : vec3<f32>,  l_16 : vec3<f32>,  albedo_13 : vec3<f32>,  metallic_13 : f32,  roughness_23 : f32,  reflectance_15 : vec4<f32>,  energy_11 : vec2<f32>,  layers_28 : SurfaceLayers_0) -> vec3<f32>
{
    return layered_brdf_0(n_18, v_22, l_16, albedo_13, metallic_13, roughness_23, reflectance_15, vec3<f32>(1.0f), energy_11, layers_28, true);
}

fn layered_towards_0( direction_11 : vec3<f32>,  n_19 : vec3<f32>,  face_normal_3 : vec3<f32>,  v_23 : vec3<f32>,  albedo_14 : vec3<f32>,  metallic_14 : f32,  roughness_24 : f32,  reflectance_16 : vec4<f32>,  energy_12 : vec2<f32>,  layers_29 : SurfaceLayers_0) -> Bounce_0
{
    if(!has_layers_0(layers_29))
    {
        return bounce_towards_0(direction_11, n_19, face_normal_3, v_23, albedo_14, metallic_14, roughness_24, reflectance_16, energy_12);
    }
    var o_4 : Bounce_0;
    var _S180 : vec3<f32> = normalize(direction_11);
    o_4.direction_9 = _S180;
    o_4.weight_0 = vec3<f32>(0.0f);
    o_4.pdf_1 = 0.0f;
    var side_1 : f32;
    if(goes_through_0(layers_29, n_19, _S180))
    {
        side_1 = -1.0f;
    }
    else
    {
        side_1 = 1.0f;
    }
    var _S181 : bool;
    if(((dot(face_normal_3, o_4.direction_9) * side_1) <= 0.0f))
    {
        _S181 = true;
    }
    else
    {
        _S181 = !layers_face_0(layers_29, n_19, o_4.direction_9);
    }
    if(_S181)
    {
        return o_4;
    }
    var _S182 : f32 = layered_pdf_0(n_19, v_23, o_4.direction_9, roughness_24, layers_29, layered_chances_0(albedo_14, metallic_14, reflectance_16, energy_12, layers_29));
    o_4.pdf_1 = _S182;
    o_4.weight_0 = layered_sampled_0(n_19, v_23, o_4.direction_9, albedo_14, metallic_14, roughness_24, reflectance_16, energy_12, layers_29) / vec3<f32>(max(_S182, 9.99999997475242708e-07f));
    return o_4;
}

fn bounced_cone_0( cone_1 : RayCone_0,  t_6 : f32,  pdf_4 : f32) -> RayCone_0
{
    var next_0 : RayCone_0;
    next_0.width_0 = cone_1.width_0 + cone_1.spread_0 * t_6;
    next_0.spread_0 = cone_1.spread_0 + 0.25f / sqrt(3.1415927410125732f * max(pdf_4, 9.9999997473787516e-05f));
    return next_0;
}

fn blend_choice_0( rng_2 : PathRng_0,  ray_9 : u32) -> u32
{
    return ((mix_bits_0(((rng_2.seed_0) ^ ((mix_bits_0(((rng_2.index_12) ^ ((mix_bits_0(rng_2.dimension_0 * u32(4) + ray_9)))))))))) | (u32(4)));
}

fn emitter_pdf_0( density_1 : f32,  normal_4 : vec3<f32>,  l_17 : vec3<f32>,  distance_1 : f32) -> f32
{
    return density_1 * distance_1 * distance_1 / max(abs(dot(normal_4, l_17)), 9.99999997475242708e-07f);
}

fn power_heuristic_0( pdf_5 : f32,  other_2 : f32) -> f32
{
    if((other_2 <= 0.0f))
    {
        return 1.0f;
    }
    var _S183 : f32 = max(pdf_5, other_2);
    var a_10 : f32 = pdf_5 / _S183;
    var b_8 : f32 = other_2 / _S183;
    var _S184 : f32 = a_10 * a_10;
    return _S184 / (_S184 + b_8 * b_8);
}

struct UvFootprint_0
{
     across_3 : vec4<f32>,
     along_1 : vec4<f32>,
};

struct TraceSurface_0
{
     position_3 : vec3<f32>,
     geometric_normal_0 : vec3<f32>,
     normal_5 : vec3<f32>,
     tangent_1 : vec4<f32>,
     uvs_2 : vec4<f32>,
     footprint_0 : UvFootprint_0,
     color_1 : vec4<f32>,
     material_3 : u32,
     front_face_0 : bool,
};

fn transform_normal_0( world_to_object_1 : array<vec4<f32>, i32(3)>,  n_20 : vec3<f32>) -> vec3<f32>
{
    return world_to_object_1[i32(0)].xyz * vec3<f32>(n_20.x) + world_to_object_1[i32(1)].xyz * vec3<f32>(n_20.y) + world_to_object_1[i32(2)].xyz * vec3<f32>(n_20.z);
}

fn uv_step_0( step_1 : vec3<f32>,  edge1_0 : vec3<f32>,  edge2_0 : vec3<f32>,  uv_edge1_0 : vec4<f32>,  uv_edge2_0 : vec4<f32>) -> vec4<f32>
{
    var normal_6 : vec3<f32> = cross(edge1_0, edge2_0);
    var area_2 : f32 = dot(normal_6, normal_6);
    if((area_2 < 1.00000000317107685e-30f))
    {
        return vec4<f32>(0.0f);
    }
    return uv_edge1_0 * vec4<f32>((dot(normal_6, cross(step_1, edge2_0)) / area_2)) + uv_edge2_0 * vec4<f32>((dot(normal_6, cross(edge1_0, step_1)) / area_2));
}

fn cone_footprint_0( cone_2 : RayCone_0,  t_7 : f32,  direction_12 : vec3<f32>,  edge1_1 : vec3<f32>,  edge2_1 : vec3<f32>,  uv_edge1_1 : vec4<f32>,  uv_edge2_1 : vec4<f32>) -> UvFootprint_0
{
    var width_1 : f32 = cone_2.width_0 + cone_2.spread_0 * t_7;
    var normal_7 : vec3<f32> = cross(edge1_1, edge2_1);
    var normal_8 : vec3<f32> = normal_7 * vec3<f32>((1.0f / max(length(normal_7), 9.99999968265522539e-21f)));
    var across_4 : vec3<f32> = cross(normal_8, direction_12);
    var across_5 : vec3<f32>;
    if(((dot(across_4, across_4)) < 9.99999993922529029e-09f))
    {
        across_5 = edge1_1;
    }
    else
    {
        across_5 = across_4;
    }
    var across_6 : vec3<f32> = across_5 * vec3<f32>((width_1 / max(length(across_5), 9.99999968265522539e-21f)));
    var along_2 : vec3<f32> = cross(across_6, normal_8) / vec3<f32>(max(abs(dot(normal_8, direction_12)), 0.0099999997764825821f));
    var o_5 : UvFootprint_0;
    o_5.across_3 = uv_step_0(across_6, edge1_1, edge2_1, uv_edge1_1, uv_edge2_1);
    o_5.along_1 = uv_step_0(along_2, edge1_1, edge2_1, uv_edge1_1, uv_edge2_1);
    return o_5;
}

fn shows_front_0( wound_front_0 : bool,  unsure_0 : bool,  normal_9 : vec3<f32>,  to_viewer_0 : vec3<f32>) -> bool
{
    var _S185 : bool;
    if(unsure_0)
    {
        _S185 = ((dot(normal_9, to_viewer_0)) >= 0.0f);
    }
    else
    {
        _S185 = wound_front_0;
    }
    return _S185;
}

fn trace_surface_0( ray_10 : TraceRay_0,  hit_3 : TraceHit_0,  cone_3 : RayCone_0) -> TraceSurface_0
{
    var tri_3 : vec4<u32> = tracerTriangles_0[hit_3.triangle_0];
    var inst_3 : TraceInstance_0 = load_instance_0(hit_3.instance_0);
    var _S186 : f32 = hit_3.barycentrics_0.x;
    var _S187 : f32 = hit_3.barycentrics_0.y;
    var _S188 : f32 = 1.0f - _S186 - _S187;
    var _S189 : u32 = tri_3.x;
    var p0_2 : vec3<f32> = trace_position_0(_S189);
    var _S190 : u32 = tri_3.y;
    var p1_3 : vec3<f32> = trace_position_0(_S190);
    var _S191 : u32 = tri_3.z;
    var p2_3 : vec3<f32> = trace_position_0(_S191);
    var a_11 : TraceVertex_0 = load_vertex_0(_S189);
    var b_9 : TraceVertex_0 = load_vertex_0(_S190);
    var c_9 : TraceVertex_0 = load_vertex_0(_S191);
    var s_8 : TraceSurface_0;
    s_8.position_3 = ray_10.origin_1 + ray_10.direction_1 * vec3<f32>(hit_3.t_0);
    var _S192 : vec3<f32> = p1_3 - p0_2;
    var _S193 : vec3<f32> = p2_3 - p0_2;
    s_8.geometric_normal_0 = normalize(transform_normal_0(inst_3.world_to_object_0, cross(_S192, _S193)));
    var n_21 : vec3<f32> = transform_normal_0(inst_3.world_to_object_0, a_11.normal_1 * vec3<f32>(_S188) + b_9.normal_1 * vec3<f32>(_S186) + c_9.normal_1 * vec3<f32>(_S187));
    var _S194 : vec3<f32>;
    if(((dot(n_21, n_21)) > 1.00000000317107685e-30f))
    {
        _S194 = normalize(n_21);
    }
    else
    {
        _S194 = s_8.geometric_normal_0;
    }
    s_8.normal_5 = _S194;
    var _S195 : vec4<f32> = vec4<f32>(_S188);
    var _S196 : vec4<f32> = vec4<f32>(_S186);
    var _S197 : vec4<f32> = vec4<f32>(_S187);
    var t_8 : vec4<f32> = a_11.tangent_0 * _S195 + b_9.tangent_0 * _S196 + c_9.tangent_0 * _S197;
    var tw_0 : vec3<f32> = transform_vector_0(inst_3.object_to_world_0, t_8.xyz);
    var mirror_0 : f32;
    if((((inst_3.flags_0) & (u32(1)))) != u32(0))
    {
        mirror_0 = -1.0f;
    }
    else
    {
        mirror_0 = 1.0f;
    }
    if(((dot(tw_0, tw_0)) > 1.00000000317107685e-30f))
    {
        _S194 = normalize(tw_0);
    }
    else
    {
        _S194 = vec3<f32>(0.0f, 0.0f, 0.0f);
    }
    var _S198 : f32;
    if(((t_8.w) < 0.0f))
    {
        _S198 = -1.0f;
    }
    else
    {
        _S198 = 1.0f;
    }
    s_8.tangent_1 = vec4<f32>(_S194, _S198 * mirror_0);
    var uvs_3 : vec4<f32> = vec4<f32>(a_11.uv0_0, a_11.uv1_0);
    var uv_edge1_2 : vec4<f32> = vec4<f32>(b_9.uv0_0, b_9.uv1_0) - uvs_3;
    var uv_edge2_2 : vec4<f32> = vec4<f32>(c_9.uv0_0, c_9.uv1_0) - uvs_3;
    s_8.uvs_2 = uvs_3 + uv_edge1_2 * _S196 + uv_edge2_2 * _S197;
    s_8.footprint_0 = cone_footprint_0(cone_3, hit_3.t_0, ray_10.direction_1, transform_vector_0(inst_3.object_to_world_0, _S192), transform_vector_0(inst_3.object_to_world_0, _S193), uv_edge1_2, uv_edge2_2);
    s_8.color_1 = a_11.color_0 * _S195 + b_9.color_0 * _S196 + c_9.color_0 * _S197;
    s_8.material_3 = ((tri_3.w) & (u32(16777215)));
    var wound_front_1 : bool = ((dot(s_8.geometric_normal_0, ray_10.direction_1)) < 0.0f);
    var _S199 : bool = shows_front_0(wound_front_1, (((inst_3.flags_0) & (u32(2)))) != u32(0), s_8.normal_5, - ray_10.direction_1);
    s_8.front_face_0 = _S199;
    if(_S199 != wound_front_1)
    {
        s_8.geometric_normal_0 = - s_8.geometric_normal_0;
    }
    return s_8;
}

fn hit_texel_0( s_9 : TraceSurface_0,  m_6 : TraceMaterial_0,  slot_7 : u32) -> vec4<f32>
{
    return slot_fallback_0(slot_7);
}

fn tangent_space_normal_0( texel_0 : vec3<f32>,  scale_0 : f32) -> vec3<f32>
{
    var n_22 : vec3<f32> = texel_0 * vec3<f32>(2.0f) - vec3<f32>(1.0f);
    if((texel_0.z) == 0.0f)
    {
        n_22[i32(2)] = sqrt(saturate(1.0f - dot(n_22.xy, n_22.xy)));
    }
    return vec3<f32>(n_22.xy * vec2<f32>(scale_0), n_22.z);
}

fn normalize_or_0( v_24 : vec3<f32>,  fallback_0 : vec3<f32>) -> vec3<f32>
{
    var _S200 : vec3<f32>;
    if(((dot(v_24, v_24)) > 1.00000000317107685e-30f))
    {
        _S200 = normalize(v_24);
    }
    else
    {
        _S200 = fallback_0;
    }
    return _S200;
}

fn apply_normal_map_0( normal_10 : vec3<f32>,  tangent_2 : vec4<f32>,  tangent_normal_0 : vec3<f32>,  front_face_1 : bool) -> vec3<f32>
{
    var _S201 : vec3<f32> = tangent_2.xyz;
    var t_9 : vec3<f32> = normalize_or_0(_S201 - normal_10 * vec3<f32>(dot(normal_10, _S201)), vec3<f32>(0.0f));
    var mapped_0 : vec3<f32> = normalize_or_0((((mat3x3<f32>(t_9, cross(normal_10, t_9) * vec3<f32>(tangent_2.w), normal_10)) * (tangent_normal_0))), normal_10);
    var _S202 : vec3<f32>;
    if(front_face_1)
    {
        _S202 = mapped_0;
    }
    else
    {
        _S202 = - mapped_0;
    }
    return _S202;
}

fn material_metallic_0( factor_0 : f32,  sampled_4 : f32) -> f32
{
    return clamp(factor_0 * sampled_4, 0.0f, 1.0f);
}

fn material_roughness_0( factor_1 : f32,  sampled_5 : f32) -> f32
{
    return clamp(factor_1 * sampled_5, 0.045000001788139343f, 1.0f);
}

fn material_occlusion_0( strength_1 : f32,  sampled_6 : f32) -> f32
{
    return mix(1.0f, sampled_6, strength_1);
}

fn no_layers_0() -> SurfaceLayers_0
{
    var layers_30 : SurfaceLayers_0;
    layers_30.coat_0 = 0.0f;
    layers_30.coat_roughness_0 = 0.0f;
    var _S203 : vec3<f32> = vec3<f32>(0.0f);
    layers_30.coat_normal_0 = _S203;
    var _S204 : vec2<f32> = vec2<f32>(0.0f);
    layers_30.coat_energy_0 = _S204;
    layers_30.sheen_0 = _S203;
    layers_30.sheen_roughness_0 = 0.0f;
    layers_30.sheen_seen_0 = 0.0f;
    layers_30.anisotropy_0 = 0.0f;
    layers_30.stretch_0 = _S203;
    layers_30.stretch_alpha_0 = _S204;
    layers_30.transmission_0 = 0.0f;
    layers_30.through_alpha_0 = 0.0f;
    layers_30.thickness_0 = 0.0f;
    layers_30.dispersion_0 = 0.0f;
    layers_30.bend_0 = 1.0f;
    layers_30.absorption_0 = _S203;
    layers_30.through_0 = _S203;
    layers_30.film_0 = 0.0f;
    layers_30.film_ior_0 = 1.0f;
    layers_30.film_thickness_0 = 0.0f;
    layers_30.film_seen_0 = vec4<f32>(0.0f);
    return layers_30;
}

fn shade_hit_0( ray_11 : TraceRay_0,  hit_4 : TraceHit_0,  cone_4 : RayCone_0) -> TracedSurface_0
{
    var s_10 : TraceSurface_0 = trace_surface_0(ray_11, hit_4, cone_4);
    var m_7 : TraceMaterial_0 = load_material_0(s_10.material_3);
    var base_4 : vec4<f32> = hit_texel_0(s_10, m_7, u32(0));
    var mr_0 : vec4<f32> = hit_texel_0(s_10, m_7, u32(1));
    var normal_11 : vec4<f32> = hit_texel_0(s_10, m_7, u32(2));
    var emission_0 : vec4<f32> = hit_texel_0(s_10, m_7, u32(3));
    var occlusion_2 : vec4<f32> = hit_texel_0(s_10, m_7, u32(4));
    var o_6 : TracedSurface_0;
    o_6.position_0 = s_10.position_3;
    var _S205 : vec3<f32>;
    if(s_10.front_face_0)
    {
        _S205 = s_10.geometric_normal_0;
    }
    else
    {
        _S205 = - s_10.geometric_normal_0;
    }
    o_6.face_normal_0 = _S205;
    o_6.normal_0 = apply_normal_map_0(s_10.normal_5, s_10.tangent_1, tangent_space_normal_0(normal_11.xyz, m_7.normal_scale_0), s_10.front_face_0);
    o_6.albedo_0 = m_7.base_color_0.xyz * base_4.xyz * s_10.color_1.xyz;
    o_6.emissive_0 = m_7.emissive_1 * emission_0.xyz;
    o_6.metallic_0 = material_metallic_0(m_7.metallic_1, mr_0.z);
    o_6.dielectric_0 = m_7.dielectric_1;
    o_6.roughness_0 = material_roughness_0(m_7.roughness_1, mr_0.y);
    o_6.occlusion_0 = material_occlusion_0(m_7.occlusion_strength_0, occlusion_2.x);
    var _S206 : f32;
    if(i32(((m_7.flags_1) & (u32(3)))) == i32(2))
    {
        _S206 = saturate(m_7.base_color_0.w * base_4.w * s_10.color_1.w);
    }
    else
    {
        _S206 = 1.0f;
    }
    o_6.coverage_0 = _S206;
    o_6.unlit_0 = (((m_7.flags_1) & (u32(8)))) != u32(0);
    o_6.layers_0 = no_layers_0();
    o_6.emitter_density_0 = 0.0f;
    return o_6;
}

fn TracerScene_emitter_surface_0( segment_0 : TracedSegment_0,  drawn_1 : EmitterPoint_0) -> TracedSurface_0
{
    var hit_5 : TraceHit_0;
    hit_5.t_0 = segment_0.tmax_0;
    hit_5.instance_0 = drawn_1.instance_6;
    hit_5.triangle_0 = drawn_1.triangle_6;
    hit_5.barycentrics_0 = drawn_1.barycentrics_3;
    var ray_12 : TraceRay_0;
    ray_12.origin_1 = segment_0.origin_0;
    ray_12.tmin_1 = segment_0.tmin_0;
    ray_12.direction_1 = segment_0.direction_0;
    ray_12.tmax_1 = segment_0.tmax_0;
    ray_12.blends_2 = segment_0.blends_1;
    var s_11 : TracedSurface_0 = shade_hit_0(ray_12, hit_5, segment_0.cone_0);
    if(alpha_lets_through_0(BvhCandidate_x24init_0(drawn_1.instance_6, drawn_1.triangle_6, drawn_1.barycentrics_3, ((dot(drawn_1.normal_3, segment_0.direction_0)) < 0.0f) != ((((load_instance_0(drawn_1.instance_6).flags_0) & (u32(1)))) != u32(0))), segment_0.blends_1))
    {
        s_11.emissive_0 = vec3<f32>(0.0f);
    }
    return s_11;
}

fn emission_towards_0( s_12 : TracedSurface_0,  v_25 : vec3<f32>) -> vec3<f32>
{
    var layers_31 : SurfaceLayers_0 = s_12.layers_0;
    coat_toward_0(&(layers_31), facing_normal_0(s_12, v_25), v_25);
    return s_12.emissive_0 * vec3<f32>(coat_transmission_0(layers_31));
}

fn emitter_light_sample_0( s_13 : TracedSurface_0,  arrived_0 : TracedSegment_0,  energy_13 : vec2<f32>,  rng_3 : ptr<function, PathRng_0>) -> LightSample_0
{
    var o_7 : LightSample_0;
    o_7.radiance_0 = vec3<f32>(0.0f);
    o_7.l_0 = vec3<f32>(0.0f, 1.0f, 0.0f);
    o_7.distance_0 = 0.0f;
    o_7.blends_0 = u32(0);
    o_7.glass_0 = u32(1);
    o_7.panes_0 = u32(8);
    var o_8 : LightSample_0 = o_7;
    if((TracerScene_emitter_instances_0()) == u32(0))
    {
        return o_8;
    }
    var which_1 : vec2<f32> = rng_next_pair_0(&((*rng_3)));
    var part_1 : vec2<f32> = rng_next_pair_0(&((*rng_3)));
    var _S207 : vec2<f32> = rng_next_pair_0(&((*rng_3)));
    var _S208 : EmitterPoint_0 = draw_emitter_0(which_1, part_1, _S207);
    var ray_13 : TracedSegment_0;
    var _S209 : vec3<f32> = ray_start_0(s_13, _S208.position_2 - s_13.position_0);
    ray_13.origin_0 = _S209;
    ray_13.tmin_0 = 0.0010000000474974513f;
    var _S210 : f32 = distance(_S208.position_2, _S209);
    ray_13.tmax_0 = _S210;
    var _S211 : bool;
    if((_S210 <= 0.0010000000474974513f))
    {
        _S211 = true;
    }
    else
    {
        _S211 = ((ray_13.tmax_0) >= 10000.0f);
    }
    if(_S211)
    {
        return o_8;
    }
    var bounce_0 : Bounce_0 = layered_towards_0(_S208.position_2 - ray_13.origin_0, s_13.normal_0, s_13.face_normal_0, - arrived_0.direction_0, s_13.albedo_0, s_13.metallic_0, s_13.roughness_0, hit_reflectance_0(s_13), energy_13, s_13.layers_0);
    ray_13.direction_0 = bounce_0.direction_9;
    ray_13.cone_0 = bounced_cone_0(arrived_0.cone_0, distance(arrived_0.origin_0, s_13.position_0), bounce_0.pdf_1);
    var _S212 : u32 = blend_choice_0((*rng_3), u32(2));
    ray_13.blends_1 = _S212;
    o_8.blends_0 = _S212;
    o_8.glass_0 = u32(0);
    o_8.l_0 = bounce_0.direction_9;
    o_8.distance_0 = ray_13.tmax_0 * 0.99989998340606689f;
    var pdf_6 : f32 = emitter_pdf_0(_S208.density_0, _S208.normal_3, bounce_0.direction_9, ray_13.tmax_0);
    if(((bounce_0.pdf_1) <= 0.0f))
    {
        _S211 = true;
    }
    else
    {
        _S211 = (pdf_6 <= 0.0f);
    }
    if(_S211)
    {
        return o_8;
    }
    o_8.radiance_0 = bounce_0.weight_0 * vec3<f32>((bounce_0.pdf_1 / pdf_6 * power_heuristic_0(pdf_6, bounce_0.pdf_1))) * emission_towards_0(TracerScene_emitter_surface_0(ray_13, _S208), - o_8.l_0);
    return o_8;
}

fn share_below_horizon_0( height_0 : f32,  roughness_25 : f32) -> f32
{
    var sharpness_0 : f32 = 0.5f * (1.0f / max(roughness_25 * roughness_25, 9.9999997473787516e-05f) + sqrt(roughness_25));
    return 0.5f - 0.5f * sharpness_0 * height_0 / sqrt(1.0f + (sharpness_0 * sharpness_0 - 1.0f) * height_0 * height_0);
}

fn sky_gradient_0( dir_2 : vec3<f32>) -> vec3<f32>
{
    var _S213 : f32 = dir_2.y;
    if((_S213 >= 0.0f))
    {
        return mix(vec3<f32>(0.55000001192092896f, 0.62000000476837158f, 0.72000002861022949f), vec3<f32>(0.090000003576278687f, 0.15999999642372131f, 0.34999999403953552f), vec3<f32>(pow(clamp(_S213, 0.0f, 1.0f), 0.69999998807907104f)));
    }
    else
    {
        return mix(vec3<f32>(0.55000001192092896f, 0.62000000476837158f, 0.72000002861022949f), vec3<f32>(0.18000000715255737f, 0.15999999642372131f, 0.15000000596046448f), vec3<f32>(clamp(- _S213 * 3.0f, 0.0f, 1.0f)));
    }
}

struct CloudParams_0
{
     cloudMeshScale_0 : vec4<f32>,
     cloudMeshOffset_0 : vec4<f32>,
     cloudParameters_0 : vec4<f32>,
     cloudLightMarch_0 : vec4<f32>,
};

struct Clouds_0
{
     num_march_steps_0 : i32,
     num_march_steps_to_light_0 : i32,
     radius_0 : vec3<f32>,
     offset_0 : vec3<f32>,
     threshold_0 : f32,
     scale_1 : f32,
     pillowness_0 : f32,
     cirrus_effect_0 : f32,
     powder_effect_0 : bool,
     wind_offset_0 : vec3<f32>,
};

fn clouds_from_0( scene_0 : CloudParams_0) -> Clouds_0
{
    var cloud_0 : Clouds_0;
    cloud_0.num_march_steps_0 = i32(clamp(scene_0.cloudParameters_0.w, 4.0f, 128.0f));
    cloud_0.num_march_steps_to_light_0 = i32(clamp(scene_0.cloudLightMarch_0.x, 1.0f, 128.0f));
    cloud_0.scale_1 = scene_0.cloudMeshScale_0.w;
    cloud_0.threshold_0 = scene_0.cloudMeshOffset_0.w;
    cloud_0.pillowness_0 = scene_0.cloudParameters_0.x;
    cloud_0.cirrus_effect_0 = scene_0.cloudParameters_0.y;
    cloud_0.powder_effect_0 = ((scene_0.cloudParameters_0.z) > 0.5f);
    cloud_0.radius_0 = scene_0.cloudMeshScale_0.xyz * vec3<f32>(10.0f);
    cloud_0.offset_0 = scene_0.cloudMeshOffset_0.xyz;
    cloud_0.wind_offset_0 = scene_0.cloudLightMarch_0.yzw;
    return cloud_0;
}

fn box_intersect_0( ro_0 : vec3<f32>,  rd_0 : vec3<f32>,  cloud_1 : Clouds_0,  oT_0 : ptr<function, vec2<f32>>) -> bool
{
    (*oT_0) = vec2<f32>(0.0f, 0.0f);
    var m_8 : vec3<f32> = vec3<f32>(1.0f) / select(rd_0, vec3<f32>(1.00000000317107685e-30f), rd_0 == vec3<f32>(0.0f));
    var k_5 : vec3<f32> = abs(m_8) * cloud_1.radius_0;
    var _S214 : vec3<f32> = - (m_8 * (ro_0 - cloud_1.offset_0));
    var t1_2 : vec3<f32> = _S214 - k_5;
    var t2_0 : vec3<f32> = _S214 + k_5;
    var _S215 : f32 = max(max(t1_2.x, t1_2.y), t1_2.z);
    var _S216 : f32 = min(min(t2_0.x, t2_0.y), t2_0.z);
    var _S217 : bool;
    if((_S215 > _S216))
    {
        _S217 = true;
    }
    else
    {
        _S217 = (_S216 < 0.0f);
    }
    if(_S217)
    {
        return false;
    }
    (*oT_0) = vec2<f32>(_S215, _S216);
    return true;
}

struct CloudShadowSpace_0
{
     u_6 : vec3<f32>,
     v_26 : vec3<f32>,
     centre_0 : vec2<f32>,
     half_extent_0 : vec2<f32>,
};

fn cloud_shadow_space_0( cloud_2 : Clouds_0,  toLight_0 : vec3<f32>) -> CloudShadowSpace_0
{
    var reference_0 : vec3<f32>;
    if(((abs(toLight_0.y)) > 0.99900001287460327f))
    {
        reference_0 = vec3<f32>(1.0f, 0.0f, 0.0f);
    }
    else
    {
        reference_0 = vec3<f32>(0.0f, 1.0f, 0.0f);
    }
    var space_0 : CloudShadowSpace_0;
    var _S218 : vec3<f32> = normalize(cross(reference_0, toLight_0));
    space_0.u_6 = _S218;
    var _S219 : vec3<f32> = cross(toLight_0, _S218);
    space_0.v_26 = _S219;
    space_0.centre_0 = vec2<f32>(dot(_S218, cloud_2.offset_0), dot(_S219, cloud_2.offset_0));
    space_0.half_extent_0 = vec2<f32>(dot(abs(_S218), cloud_2.radius_0), dot(abs(_S219), cloud_2.radius_0));
    return space_0;
}

fn cloud_shadow_texel_position_0( space_1 : CloudShadowSpace_0,  position_4 : vec3<f32>) -> vec2<f32>
{
    var _S220 : vec2<f32> = vec2<f32>(0.5f);
    return ((vec2<f32>(dot(space_1.u_6, position_4), dot(space_1.v_26, position_4)) - space_1.centre_0) / space_1.half_extent_0 * _S220 + _S220) * vec2<f32>(512.0f) - _S220;
}

fn TracerCloudShadowTexels_optical_depth_0( texel_1 : vec2<i32>) -> f32
{
    var _S221 : vec3<i32> = vec3<i32>(texel_1, i32(0));
    return (textureLoad((tracerCloudShadow_0), ((_S221)).xy, ((_S221)).z).x);
}

fn cloud_shadow_bilinear_0( position_5 : vec2<f32>) -> f32
{
    var base_5 : vec2<f32> = floor(position_5);
    var f_1 : vec2<f32> = position_5 - base_5;
    var _S222 : vec2<i32> = vec2<i32>(base_5);
    var _S223 : vec2<i32> = vec2<i32>(i32(0));
    var _S224 : vec2<i32> = vec2<i32>(i32(511));
    var lo_1 : vec2<i32> = clamp(_S222, _S223, _S224);
    var hi_1 : vec2<i32> = clamp(_S222 + vec2<i32>(i32(1)), _S223, _S224);
    var _S225 : f32 = f_1.x;
    return mix(mix(TracerCloudShadowTexels_optical_depth_0(lo_1), TracerCloudShadowTexels_optical_depth_0(vec2<i32>(hi_1.x, lo_1.y)), _S225), mix(TracerCloudShadowTexels_optical_depth_0(vec2<i32>(lo_1.x, hi_1.y)), TracerCloudShadowTexels_optical_depth_0(hi_1), _S225), f_1.y);
}

fn is_finite_0( x_10 : f32) -> bool
{
    return (((bitcast<u32>((x_10))) & (u32(2139095040)))) != u32(2139095040);
}

fn cloud_sunward_depth_0( cloud_3 : Clouds_0,  toLight_1 : vec3<f32>,  position_6 : vec3<f32>) -> f32
{
    var _S226 : f32 = cloud_shadow_bilinear_0(cloud_shadow_texel_position_0(cloud_shadow_space_0(cloud_3, toLight_1), position_6));
    var _S227 : bool;
    if(is_finite_0(_S226))
    {
        _S227 = (_S226 > 0.0f);
    }
    else
    {
        _S227 = false;
    }
    var _S228 : f32;
    if(_S227)
    {
        _S228 = _S226;
    }
    else
    {
        _S228 = 0.0f;
    }
    return _S228;
}

fn cloud_sky_transmittance_0( cloud_4 : Clouds_0,  toLight_2 : vec3<f32>,  position_7 : vec3<f32>,  dir_3 : vec3<f32>) -> f32
{
    var oT_1 : vec2<f32>;
    var _S229 : bool = box_intersect_0(position_7, dir_3, cloud_4, &(oT_1));
    if(!_S229)
    {
        return 1.0f;
    }
    var _S230 : f32 = max(oT_1.x, 0.0f);
    var ahead_0 : f32 = oT_1.y - _S230;
    var middle_0 : vec3<f32> = position_7 + dir_3 * vec3<f32>((_S230 + 0.5f * ahead_0));
    var sunward_0 : vec2<f32>;
    var _S231 : bool = box_intersect_0(middle_0, toLight_2, cloud_4, &(sunward_0));
    if(!_S231)
    {
        return 1.0f;
    }
    return 1.0f / (1.0f + 0.375f * (cloud_sunward_depth_0(cloud_4, toLight_2, middle_0) * ahead_0 / max(sunward_0.y - sunward_0.x, 9.99999997475242708e-07f)));
}

fn sky_light_sample_0( s_14 : TracedSurface_0,  v_27 : vec3<f32>,  energy_14 : vec2<f32>,  rng_4 : ptr<function, PathRng_0>) -> LightSample_0
{
    var o_9 : LightSample_0;
    o_9.radiance_0 = vec3<f32>(0.0f);
    o_9.l_0 = vec3<f32>(0.0f, 1.0f, 0.0f);
    o_9.distance_0 = 0.0f;
    o_9.blends_0 = u32(0);
    o_9.glass_0 = u32(1);
    o_9.panes_0 = u32(8);
    var o_10 : LightSample_0 = o_9;
    if(u32(traceFrame_0.sky_turn_0.z) == u32(0))
    {
        return o_10;
    }
    var pick_1 : vec2<f32> = rng_next_pair_0(&((*rng_4)));
    var _S232 : vec2<f32> = rng_next_pair_0(&((*rng_4)));
    var _S233 : SkyDraw_0 = draw_sky_0(pick_1, _S232);
    var bounce_1 : Bounce_0 = layered_towards_0(_S233.direction_8, s_14.normal_0, s_14.face_normal_0, v_27, s_14.albedo_0, s_14.metallic_0, s_14.roughness_0, hit_reflectance_0(s_14), energy_14, s_14.layers_0);
    o_10.l_0 = bounce_1.direction_9;
    o_10.distance_0 = 10000.0f;
    o_10.blends_0 = blend_choice_0((*rng_4), u32(1));
    o_10.glass_0 = u32(0);
    var _S234 : bool;
    if(((bounce_1.pdf_1) <= 0.0f))
    {
        _S234 = true;
    }
    else
    {
        _S234 = ((_S233.pdf_0) <= 0.0f);
    }
    if(_S234)
    {
        return o_10;
    }
    var _S235 : vec3<f32> = bounce_1.weight_0 * vec3<f32>((bounce_1.pdf_1 / _S233.pdf_0 * power_heuristic_0(_S233.pdf_0, bounce_1.pdf_1)));
    var _S236 : vec3<f32> = o_10.l_0;
    var baked_0 : vec3<f32> = (textureSampleLevel((tracerPrefiltered_0), (tracerIblSampler_0), (turn_about_up_0(_S236, traceFrame_0.sky_turn_0.x)), (0.0f))).xyz + traceFrame_0.sky_ground_0.xyz * vec3<f32>(share_below_horizon_0(_S236.y, 0.0f));
    var sky_1 : vec3<f32>;
    if((traceFrame_0.lights_0.y) != u32(0))
    {
        sky_1 = baked_0;
    }
    else
    {
        sky_1 = sky_gradient_0(_S236);
    }
    if(((traceFrame_0.cloud_shadow_gate_0.x) >= 0.5f))
    {
        var scene_1 : CloudParams_0;
        scene_1.cloudMeshScale_0 = traceFrame_0.cloud_params_0.cloudMeshScale_0;
        scene_1.cloudMeshOffset_0 = traceFrame_0.cloud_params_0.cloudMeshOffset_0;
        scene_1.cloudParameters_0 = traceFrame_0.cloud_params_0.cloudParameters_0;
        scene_1.cloudLightMarch_0 = traceFrame_0.cloud_params_0.cloudLightMarch_0;
        sky_1 = sky_1 * vec3<f32>(cloud_sky_transmittance_0(clouds_from_0(scene_1), traceFrame_0.light_dir_0.xyz, s_14.position_0, _S236));
    }
    var _S237 : vec3<f32> = sky_1 * vec3<f32>(traceFrame_0.light_radiance_0.w);
    o_10.radiance_0 = _S235 * _S237;
    return o_10;
}

struct PunctualLight_0
{
     position_8 : vec3<f32>,
     kind_0 : f32,
     radiance_5 : vec3<f32>,
     range_0 : f32,
     direction_13 : vec3<f32>,
     cos_inner_0 : f32,
     cos_outer_0 : f32,
};

fn unpack_punctual_light_0( a_12 : vec4<f32>,  b_10 : vec4<f32>,  c_10 : vec4<f32>,  d_6 : vec4<f32>) -> PunctualLight_0
{
    var light_2 : PunctualLight_0;
    light_2.position_8 = a_12.xyz;
    light_2.kind_0 = a_12.w;
    light_2.radiance_5 = b_10.xyz;
    light_2.range_0 = b_10.w;
    light_2.direction_13 = c_10.xyz;
    light_2.cos_inner_0 = c_10.w;
    light_2.cos_outer_0 = d_6.x;
    return light_2;
}

struct PunctualIncidence_0
{
     l_18 : vec3<f32>,
     distance_2 : f32,
     attenuation_0 : f32,
};

fn punctual_incidence_0( light_3 : PunctualLight_0,  position_9 : vec3<f32>) -> PunctualIncidence_0
{
    var o_11 : PunctualIncidence_0;
    o_11.attenuation_0 = 1.0f;
    if(((light_3.kind_0) > 2.5f))
    {
        o_11.l_18 = normalize(- light_3.direction_13);
        o_11.distance_2 = 3.00000000549775576e+38f;
        return o_11;
    }
    var toLight_3 : vec3<f32> = light_3.position_8 - position_9;
    var _S238 : f32 = max(length(toLight_3), 9.9999997473787516e-05f);
    o_11.distance_2 = _S238;
    o_11.l_18 = toLight_3 / vec3<f32>(_S238);
    o_11.attenuation_0 = 1.0f / (_S238 * _S238);
    if(((light_3.range_0) > 0.0f))
    {
        var k_6 : f32 = clamp(1.0f - pow(o_11.distance_2 / light_3.range_0, 4.0f), 0.0f, 1.0f);
        o_11.attenuation_0 = o_11.attenuation_0 * (k_6 * k_6);
    }
    if(((light_3.kind_0) > 1.5f))
    {
        o_11.attenuation_0 = o_11.attenuation_0 * smoothstep(light_3.cos_outer_0, light_3.cos_inner_0, dot(normalize(light_3.direction_13), - o_11.l_18));
    }
    return o_11;
}

fn layered_direct_0( n_23 : vec3<f32>,  v_28 : vec3<f32>,  l_19 : vec3<f32>,  albedo_15 : vec3<f32>,  metallic_15 : f32,  roughness_26 : f32,  reflectance_17 : vec4<f32>,  radiance_6 : vec3<f32>,  energy_15 : vec2<f32>,  layers_32 : SurfaceLayers_0) -> vec3<f32>
{
    return layered_brdf_0(n_23, v_28, l_19, albedo_15, metallic_15, roughness_26, reflectance_17, radiance_6, energy_15, layers_32, false);
}

fn punctual_sample_0( s_15 : TracedSurface_0,  v_29 : vec3<f32>,  energy_16 : vec2<f32>,  light_4 : PunctualLight_0) -> LightSample_0
{
    var o_12 : LightSample_0;
    o_12.radiance_0 = vec3<f32>(0.0f);
    o_12.l_0 = vec3<f32>(0.0f, 1.0f, 0.0f);
    o_12.distance_0 = 0.0f;
    o_12.blends_0 = u32(0);
    o_12.glass_0 = u32(1);
    o_12.panes_0 = u32(8);
    var o_13 : LightSample_0 = o_12;
    var incidence_0 : PunctualIncidence_0 = punctual_incidence_0(light_4, s_15.position_0);
    o_13.l_0 = incidence_0.l_18;
    o_13.distance_0 = incidence_0.distance_2 * 0.99989998340606689f;
    var _S239 : bool;
    if(((incidence_0.attenuation_0) <= 0.0f))
    {
        _S239 = true;
    }
    else
    {
        _S239 = !layers_face_0(s_15.layers_0, s_15.normal_0, incidence_0.l_18);
    }
    if(_S239)
    {
        return o_13;
    }
    o_13.radiance_0 = layered_direct_0(s_15.normal_0, v_29, incidence_0.l_18, s_15.albedo_0, s_15.metallic_0, s_15.roughness_0, hit_reflectance_0(s_15), light_4.radiance_5 * vec3<f32>(incidence_0.attenuation_0), energy_16, s_15.layers_0);
    return o_13;
}

fn picked_punctual_sample_0( s_16 : TracedSurface_0,  v_30 : vec3<f32>,  energy_17 : vec2<f32>,  rng_5 : ptr<function, PathRng_0>) -> LightSample_0
{
    const _S240 : vec3<f32> = vec3<f32>(0.2125999927520752f, 0.71520000696182251f, 0.072200000286102295f);
    var o_14 : LightSample_0;
    o_14.radiance_0 = vec3<f32>(0.0f);
    o_14.l_0 = vec3<f32>(0.0f, 1.0f, 0.0f);
    o_14.distance_0 = 0.0f;
    o_14.blends_0 = u32(0);
    o_14.glass_0 = u32(1);
    o_14.panes_0 = u32(8);
    var picked_0 : LightSample_0 = o_14;
    var _S241 : u32 = traceFrame_0.lights_0.x;
    if(_S241 == u32(0))
    {
        return picked_0;
    }
    var _S242 : u32 = min(_S241, u32(16));
    var _S243 : vec2<f32> = rng_next_pair_0(&((*rng_5)));
    var u_7 : vec2<f32> = _S243;
    var chosen_0 : f32 = 1.0f;
    var i_2 : u32 = u32(0);
    var total_0 : f32 = 0.0f;
    loop
    {
        if((i_2 < _S242))
        {
        }
        else
        {
            break;
        }
        var first_3 : u32 = i_2 * _S241 / _S242;
        var _S244 : u32 = i_2 + u32(1);
        var _S245 : u32 = _S244 * _S241 / _S242;
        var stretch_4 : u32 = _S245 - first_3;
        var _S246 : u32 = (first_3 + drawn_index_0(u_7.y, stretch_4)) * u32(4);
        var light_5 : LightSample_0 = punctual_sample_0(s_16, v_30, energy_17, unpack_punctual_light_0(tracerLights_0[_S246], tracerLights_0[_S246 + u32(1)], tracerLights_0[_S246 + u32(2)], tracerLights_0[_S246 + u32(3)]));
        var _S247 : vec3<f32> = light_5.radiance_0 * vec3<f32>(f32(stretch_4));
        light_5.radiance_0 = _S247;
        var weight_1 : f32 = dot(_S247, _S240);
        if((weight_1 <= 0.0f))
        {
            i_2 = _S244;
            continue;
        }
        var total_1 : f32 = total_0 + weight_1;
        var share_2 : f32 = weight_1 / total_1;
        var chosen_1 : f32;
        if(((u_7.x) <= share_2))
        {
            picked_0 = light_5;
            u_7[i32(0)] = u_7[i32(0)] / share_2;
            chosen_1 = weight_1;
        }
        else
        {
            u_7[i32(0)] = (u_7.x - share_2) / (1.0f - share_2);
            chosen_1 = chosen_0;
        }
        chosen_0 = chosen_1;
        total_0 = total_1;
        i_2 = _S244;
    }
    picked_0.radiance_0 = picked_0.radiance_0 * vec3<f32>((total_0 / chosen_0));
    return picked_0;
}

fn TracerScene_sun_radiance_0() -> vec3<f32>
{
    return traceFrame_0.light_radiance_0.xyz;
}

fn cloud_sun_transmittance_0( cloud_5 : Clouds_0,  toLight_4 : vec3<f32>,  position_10 : vec3<f32>) -> f32
{
    var oT_2 : vec2<f32>;
    var _S248 : bool = box_intersect_0(position_10, toLight_4, cloud_5, &(oT_2));
    if(!_S248)
    {
        return 1.0f;
    }
    var chord_0 : f32 = oT_2.y - oT_2.x;
    var ahead_1 : f32;
    if((chord_0 > 0.0f))
    {
        ahead_1 = saturate((oT_2.y - max(oT_2.x, 0.0f)) / chord_0);
    }
    else
    {
        ahead_1 = 0.0f;
    }
    return exp(- cloud_sunward_depth_0(cloud_5, toLight_4, position_10) * ahead_1);
}

fn sun_sample_0( s_17 : TracedSurface_0,  v_31 : vec3<f32>,  energy_18 : vec2<f32>,  l_20 : vec3<f32>,  radiance_7 : vec3<f32>) -> LightSample_0
{
    var o_15 : LightSample_0;
    o_15.radiance_0 = vec3<f32>(0.0f);
    o_15.l_0 = vec3<f32>(0.0f, 1.0f, 0.0f);
    o_15.distance_0 = 0.0f;
    o_15.blends_0 = u32(0);
    o_15.glass_0 = u32(1);
    o_15.panes_0 = u32(8);
    var o_16 : LightSample_0 = o_15;
    o_16.l_0 = l_20;
    o_16.distance_0 = 10000.0f;
    if(!layers_face_0(s_17.layers_0, s_17.normal_0, l_20))
    {
        return o_16;
    }
    o_16.radiance_0 = layered_direct_0(s_17.normal_0, v_31, l_20, s_17.albedo_0, s_17.metallic_0, s_17.roughness_0, hit_reflectance_0(s_17), radiance_7, energy_18, s_17.layers_0);
    return o_16;
}

fn sun_light_sample_0( s_18 : TracedSurface_0,  v_32 : vec3<f32>,  energy_19 : vec2<f32>,  l_21 : vec3<f32>) -> LightSample_0
{
    var _S249 : f32;
    var _S250 : vec3<f32> = TracerScene_sun_radiance_0();
    loop
    {
        if(((traceFrame_0.cloud_shadow_gate_0.x) < 0.5f))
        {
            _S249 = 1.0f;
            break;
        }
        var scene_2 : CloudParams_0;
        scene_2.cloudMeshScale_0 = traceFrame_0.cloud_params_0.cloudMeshScale_0;
        scene_2.cloudMeshOffset_0 = traceFrame_0.cloud_params_0.cloudMeshOffset_0;
        scene_2.cloudParameters_0 = traceFrame_0.cloud_params_0.cloudParameters_0;
        scene_2.cloudLightMarch_0 = traceFrame_0.cloud_params_0.cloudLightMarch_0;
        _S249 = cloud_sun_transmittance_0(clouds_from_0(scene_2), traceFrame_0.light_dir_0.xyz, s_18.position_0);
        break;
    }
    return sun_sample_0(s_18, v_32, energy_19, l_21, _S250 * vec3<f32>(_S249));
}

struct CubePlace_0
{
     face_2 : u32,
     uv_6 : vec2<f32>,
};

fn cube_place_0( dir_4 : vec3<f32>) -> CubePlace_0
{
    var along_3 : vec3<f32> = abs(dir_4);
    var o_17 : CubePlace_0;
    var _S251 : f32 = along_3.x;
    var _S252 : f32 = along_3.y;
    var _S253 : bool;
    if((_S251 >= _S252))
    {
        _S253 = (_S251 >= (along_3.z));
    }
    else
    {
        _S253 = false;
    }
    var _S254 : u32;
    var _S255 : f32;
    var at_4 : vec2<f32>;
    if(_S253)
    {
        var _S256 : bool = ((dir_4.x) > 0.0f);
        if(_S256)
        {
            _S254 = u32(0);
        }
        else
        {
            _S254 = u32(1);
        }
        o_17.face_2 = _S254;
        if(_S256)
        {
            _S255 = - dir_4.z;
        }
        else
        {
            _S255 = dir_4.z;
        }
        at_4 = vec2<f32>(_S255, - dir_4.y) / vec2<f32>(_S251);
    }
    else
    {
        var _S257 : f32 = along_3.z;
        if((_S252 >= _S257))
        {
            var _S258 : bool = ((dir_4.y) > 0.0f);
            if(_S258)
            {
                _S254 = u32(2);
            }
            else
            {
                _S254 = u32(3);
            }
            o_17.face_2 = _S254;
            var _S259 : f32 = dir_4.x;
            if(_S258)
            {
                _S255 = dir_4.z;
            }
            else
            {
                _S255 = - dir_4.z;
            }
            at_4 = vec2<f32>(_S259, _S255) / vec2<f32>(_S252);
        }
        else
        {
            var _S260 : bool = ((dir_4.z) > 0.0f);
            if(_S260)
            {
                _S254 = u32(4);
            }
            else
            {
                _S254 = u32(5);
            }
            o_17.face_2 = _S254;
            if(_S260)
            {
                _S255 = dir_4.x;
            }
            else
            {
                _S255 = - dir_4.x;
            }
            at_4 = vec2<f32>(_S255, - dir_4.y) / vec2<f32>(_S257);
        }
    }
    var _S261 : vec2<f32> = vec2<f32>(0.5f);
    o_17.uv_6 = _S261 * at_4 + _S261;
    return o_17;
}

fn sky_table_pdf_0( dir_5 : vec3<f32>) -> f32
{
    var _S262 : u32 = u32(traceFrame_0.sky_turn_0.z);
    if(_S262 == u32(0))
    {
        return 0.0f;
    }
    var place_1 : CubePlace_0 = cube_place_0(turn_about_up_0(dir_5, traceFrame_0.sky_turn_0.x));
    var _S263 : vec2<u32> = min(vec2<u32>(place_1.uv_6 * vec2<f32>(f32(_S262))), vec2<u32>((_S262 - u32(1))));
    var _S264 : u32 = (place_1.face_2 * _S262 + _S263.y) * _S262 + _S263.x;
    var _S265 : u32 = u32(traceFrame_0.sky_turn_0.z);
    var _S266 : u32 = _S264 % _S265;
    var _S267 : i32 = i32(_S266);
    var _S268 : u32 = _S264 / _S265;
    var _S269 : vec3<i32> = vec3<i32>(_S267, i32(_S268), i32(0));
    return sky_cell_density_0((textureLoad((tracerSkyTable_0), ((_S269)).xy, ((_S269)).z)).z, place_1.uv_6);
}

fn unit_disk_point_0( u_8 : vec2<f32>) -> vec2<f32>
{
    var angle_0 : f32 = 6.2831854820251465f * u_8.y;
    return vec2<f32>(sqrt(u_8.x)) * vec2<f32>(cos(angle_0), sin(angle_0));
}

fn orthonormal_basis_0( n_24 : vec3<f32>,  t_10 : ptr<function, vec3<f32>>,  b_11 : ptr<function, vec3<f32>>)
{
    var _S270 : f32 = n_24.z;
    var s_19 : f32;
    if((_S270 >= 0.0f))
    {
        s_19 = 1.0f;
    }
    else
    {
        s_19 = -1.0f;
    }
    var a_13 : f32 = -1.0f / (s_19 + _S270);
    var _S271 : f32 = n_24.x;
    var _S272 : f32 = n_24.y;
    var c_11 : f32 = _S271 * _S272 * a_13;
    (*t_10) = vec3<f32>(1.0f + s_19 * _S271 * _S271 * a_13, s_19 * c_11, - s_19 * _S271);
    (*b_11) = vec3<f32>(c_11, s_19 + _S272 * _S272 * a_13, - _S272);
    return;
}

fn sun_disk_direction_0( l_22 : vec3<f32>,  tan_radius_0 : f32,  at_5 : vec2<f32>) -> vec3<f32>
{
    var t_11 : vec3<f32>;
    var b_12 : vec3<f32>;
    orthonormal_basis_0(l_22, &(t_11), &(b_12));
    return normalize(l_22 + (t_11 * vec3<f32>(at_5.x) + b_12 * vec3<f32>(at_5.y)) * vec3<f32>(tan_radius_0));
}

fn drawn_sun_direction_0( rng_6 : ptr<function, PathRng_0>) -> vec3<f32>
{
    var _S273 : vec3<f32> = traceFrame_0.light_dir_0.xyz;
    var _S274 : f32 = traceFrame_0.sky_turn_0.y;
    var l_23 : vec3<f32>;
    if((_S274 > 0.0f))
    {
        var _S275 : vec2<f32> = rng_next_pair_0(&((*rng_6)));
        l_23 = sun_disk_direction_0(_S273, _S274, unit_disk_point_0(_S275));
    }
    else
    {
        l_23 = _S273;
    }
    return l_23;
}

struct PathFog_0
{
     left_2 : vec3<f32>,
     sky_2 : vec3<f32>,
     point_0 : TracedSurface_0,
     sun_1 : LightSample_0,
};

fn next_event_0( s_20 : TracedSurface_0,  takes_light_0 : bool,  bounces_0 : u32,  arrived_1 : TracedSegment_0,  energy_20 : vec2<f32>,  throughput_0 : vec3<f32>,  medium_3 : vec3<f32>,  fog_1 : PathFog_0,  rng_7 : ptr<function, PathRng_0>) -> vec3<f32>
{
    var v_33 : vec3<f32> = - arrived_1.direction_0;
    if(((traceFrame_0.furnace_0.w) > 0.5f))
    {
        return vec3<f32>(0.0f);
    }
    var o_18 : LightSample_0;
    var _S276 : vec3<f32> = vec3<f32>(0.0f);
    o_18.radiance_0 = _S276;
    o_18.l_0 = vec3<f32>(0.0f, 1.0f, 0.0f);
    o_18.distance_0 = 0.0f;
    o_18.blends_0 = u32(0);
    o_18.glass_0 = u32(1);
    o_18.panes_0 = u32(8);
    var lights_1 : array<LightSample_0, i32(5)>;
    lights_1[i32(0)] = o_18;
    lights_1[i32(1)] = o_18;
    lights_1[i32(2)] = o_18;
    lights_1[i32(3)] = o_18;
    lights_1[i32(4)] = fog_1.sun_1;
    if(takes_light_0)
    {
        var _S277 : vec3<f32> = drawn_sun_direction_0(&((*rng_7)));
        lights_1[i32(0)] = sun_light_sample_0(s_20, v_33, energy_20, _S277);
        var _S278 : LightSample_0 = picked_punctual_sample_0(s_20, v_33, energy_20, &((*rng_7)));
        lights_1[i32(1)] = _S278;
        if((bounces_0 > u32(0)))
        {
            var _S279 : LightSample_0 = sky_light_sample_0(s_20, v_33, energy_20, &((*rng_7)));
            lights_1[i32(2)] = _S279;
            var _S280 : LightSample_0 = emitter_light_sample_0(s_20, arrived_1, energy_20, &((*rng_7)));
            lights_1[i32(3)] = _S280;
            var _S281 : u32 = min(bounces_0 - u32(1), u32(8));
            lights_1[i32(2)].panes_0 = _S281;
            lights_1[i32(3)].panes_0 = _S281;
        }
        lights_1[i32(0)].radiance_0 = lights_1[i32(0)].radiance_0 * throughput_0;
        lights_1[i32(1)].radiance_0 = lights_1[i32(1)].radiance_0 * throughput_0;
        lights_1[i32(2)].radiance_0 = lights_1[i32(2)].radiance_0 * throughput_0;
        lights_1[i32(3)].radiance_0 = lights_1[i32(3)].radiance_0 * throughput_0;
    }
    var i_3 : u32 = u32(0);
    var lit_0 : vec3<f32> = _S276;
    loop
    {
        if((i_3 < u32(5)))
        {
        }
        else
        {
            break;
        }
        var _S282 : bool = i_3 == u32(4);
        var from_0 : TracedSurface_0;
        if(_S282)
        {
            from_0 = fog_1.point_0;
        }
        else
        {
            from_0 = s_20;
        }
        var _S283 : LightSample_0 = lights_1[i_3];
        var _S284 : vec3<f32>;
        if(_S282)
        {
            _S284 = _S276;
        }
        else
        {
            _S284 = medium_3;
        }
        var lit_1 : vec3<f32> = lit_0 + shadowed_0(from_0, _S283, _S284);
        i_3 = i_3 + u32(1);
        lit_0 = lit_1;
    }
    return lit_0;
}

fn sky_is_computed_0( mode_2 : f32) -> bool
{
    return (mode_2 > 2.5f);
}

fn over_horizon_0( dir_6 : vec3<f32>) -> f32
{
    return atan2(dir_6.y, length(dir_6.xz)) + 0.012538833543658257f;
}

fn sky_view_place_0( dir_7 : vec3<f32>,  sun_2 : vec3<f32>) -> vec2<f32>
{
    var _S285 : vec2<f32> = dir_7.xz;
    var _S286 : vec2<f32> = sun_2.xz;
    var column_0 : f32 = min(0.5f * length(_S285 / vec2<f32>(max(length(_S285), 9.99999997475242708e-07f)) - _S286 / vec2<f32>(max(length(_S286), 9.99999997475242708e-07f))), 1.0f) * 63.0f;
    var over_0 : f32 = over_horizon_0(dir_7);
    if((over_0 < 0.0f))
    {
        return vec2<f32>(column_0, 47.0f - 47.0f * sqrt(min(- over_0 / 1.5582575798034668f, 1.0f)));
    }
    return vec2<f32>(column_0, 48.0f + 47.0f * sqrt(min(over_0 / 1.5833351612091064f, 1.0f)));
}

fn TracerSkyViewTexels_texel_0( at_6 : vec2<i32>) -> vec3<f32>
{
    var _S287 : vec3<i32> = vec3<i32>(at_6, i32(0));
    return (textureLoad((tracerSkyView_0), ((_S287)).xy, ((_S287)).z)).xyz;
}

fn sky_view_radiance_0( dir_8 : vec3<f32>,  sun_3 : vec3<f32>) -> vec3<f32>
{
    var place_2 : vec2<f32> = sky_view_place_0(dir_8, sun_3);
    var last_row_0 : i32;
    if(((place_2.y) < 48.0f))
    {
        last_row_0 = i32(46);
    }
    else
    {
        last_row_0 = i32(94);
    }
    var _S288 : vec2<i32> = min(vec2<i32>(place_2), vec2<i32>(i32(62), last_row_0));
    var blend_0 : vec2<f32> = place_2 - vec2<f32>(_S288);
    var _S289 : vec3<f32> = vec3<f32>(blend_0.x);
    return mix(mix(TracerSkyViewTexels_texel_0(_S288), TracerSkyViewTexels_texel_0(_S288 + vec2<i32>(i32(1), i32(0))), _S289), mix(TracerSkyViewTexels_texel_0(_S288 + vec2<i32>(i32(0), i32(1))), TracerSkyViewTexels_texel_0(_S288 + vec2<i32>(i32(1), i32(1))), _S289), vec3<f32>(blend_0.y));
}

fn sky_view_sun_0( dir_9 : vec3<f32>,  sun_4 : vec3<f32>,  light_6 : vec3<f32>,  tan_radius_1 : f32) -> vec3<f32>
{
    var along_4 : f32 = dot(dir_9, sun_4);
    var _S290 : bool;
    if((tan_radius_1 <= 0.0f))
    {
        _S290 = true;
    }
    else
    {
        _S290 = (along_4 <= 0.0f);
    }
    if(_S290)
    {
        _S290 = true;
    }
    else
    {
        _S290 = ((over_horizon_0(dir_9)) < 0.0f);
    }
    if(_S290)
    {
        return vec3<f32>(0.0f);
    }
    return light_6 * vec3<f32>((10.0f * (1.0f - smoothstep(0.89999997615814209f, 1.1000000238418579f, length(cross(dir_9, sun_4)) / (along_4 * tan_radius_1)))));
}

fn computed_sky_0( dir_10 : vec3<f32>,  sun_5 : vec3<f32>,  light_7 : vec3<f32>,  tan_radius_2 : f32) -> vec3<f32>
{
    return sky_view_radiance_0(dir_10, sun_5) + sky_view_sun_0(dir_10, sun_5, light_7, tan_radius_2);
}

fn hdr_safe_0( radiance_8 : vec3<f32>) -> vec3<f32>
{
    var _S291 : vec3<f32> = vec3<f32>(0.0f);
    return clamp(select(radiance_8, _S291, ((((bitcast<vec3<u32>>((radiance_8))) & (vec3<u32>(u32(2147483647))))) > vec3<u32>(u32(2139095040)))), _S291, vec3<f32>(65000.0f));
}

fn aces_tonemap_inverse_0( display_0 : vec3<f32>) -> vec3<f32>
{
    var y_0 : vec3<f32> = clamp(display_0, vec3<f32>(0.0f), vec3<f32>(1.0f));
    var qa_0 : vec3<f32> = vec3<f32>(2.5099999904632568f) - vec3<f32>(2.4300000667572021f) * y_0;
    var qb_0 : vec3<f32> = vec3<f32>(0.029999999329447746f) - vec3<f32>(0.5899999737739563f) * y_0;
    return (- qb_0 + sqrt(qb_0 * qb_0 + vec3<f32>(4.0f) * qa_0 * vec3<f32>(0.14000000059604645f) * y_0)) / (vec3<f32>(2.0f) * qa_0);
}

fn sun_disk_0( dir_11 : vec3<f32>,  lightDir_0 : vec3<f32>,  intensity_0 : f32) -> vec3<f32>
{
    var _S292 : f32 = max(dot(dir_11, normalize(lightDir_0)), 0.0f);
    return vec3<f32>(1.0f, 0.94999998807907104f, 0.85000002384185791f) * vec3<f32>((pow(_S292, 1200.0f) * 24.0f + pow(_S292, 48.0f) * 0.5f)) * vec3<f32>((intensity_0 * 0.40000000596046448f));
}

fn drawn_sky_0( mode_3 : f32,  image_0 : vec3<f32>,  dir_12 : vec3<f32>,  light_dir_1 : vec3<f32>,  sun_intensity_0 : f32) -> vec3<f32>
{
    if(sky_is_computed_0(mode_3))
    {
        return hdr_safe_0(image_0);
    }
    if((mode_3 > 1.5f))
    {
        return aces_tonemap_inverse_0(vec3<f32>(0.0f, 0.0f, 0.5f));
    }
    if((mode_3 > 0.5f))
    {
        return aces_tonemap_inverse_0(image_0);
    }
    return hdr_safe_0(sky_gradient_0(dir_12) + sun_disk_0(dir_12, light_dir_1, sun_intensity_0));
}

fn path_miss_0( origin_6 : vec3<f32>,  dir_13 : vec3<f32>,  bounce_2 : u32,  pdf_7 : f32) -> vec3<f32>
{
    var sky_3 : vec3<f32>;
    if(((traceFrame_0.furnace_0.w) > 0.5f))
    {
        sky_3 = vec3<f32>(traceFrame_0.furnace_0.x);
    }
    else
    {
        if(bounce_2 == u32(0))
        {
            var mode_4 : f32 = f32(traceFrame_0.lights_0.w);
            var sun_6 : vec3<f32> = traceFrame_0.light_dir_0.xyz;
            if(sky_is_computed_0(mode_4))
            {
                sky_3 = computed_sky_0(dir_13, sun_6, traceFrame_0.light_radiance_0.xyz, traceFrame_0.sky_turn_0.y);
            }
            else
            {
                sky_3 = (textureSampleLevel((tracerSkybox_0), (tracerIblSampler_0), (turn_about_up_0(dir_13, traceFrame_0.sky_turn_0.x)), (0.0f))).xyz;
            }
            var _S293 : vec3<f32> = drawn_sky_0(mode_4, sky_3, dir_13, sun_6, traceFrame_0.light_dir_0.w);
            sky_3 = _S293;
        }
        else
        {
            var baked_1 : vec3<f32> = (textureSampleLevel((tracerPrefiltered_0), (tracerIblSampler_0), (turn_about_up_0(dir_13, traceFrame_0.sky_turn_0.x)), (0.0f))).xyz + traceFrame_0.sky_ground_0.xyz * vec3<f32>(share_below_horizon_0(dir_13.y, 0.0f));
            if((traceFrame_0.lights_0.y) != u32(0))
            {
                sky_3 = baked_1;
            }
            else
            {
                sky_3 = sky_gradient_0(dir_13);
            }
            if(((traceFrame_0.cloud_shadow_gate_0.x) >= 0.5f))
            {
                var scene_3 : CloudParams_0;
                scene_3.cloudMeshScale_0 = traceFrame_0.cloud_params_0.cloudMeshScale_0;
                scene_3.cloudMeshOffset_0 = traceFrame_0.cloud_params_0.cloudMeshOffset_0;
                scene_3.cloudParameters_0 = traceFrame_0.cloud_params_0.cloudParameters_0;
                scene_3.cloudLightMarch_0 = traceFrame_0.cloud_params_0.cloudLightMarch_0;
                sky_3 = sky_3 * vec3<f32>(cloud_sky_transmittance_0(clouds_from_0(scene_3), traceFrame_0.light_dir_0.xyz, origin_6, dir_13));
            }
            var _S294 : vec3<f32> = sky_3 * vec3<f32>(traceFrame_0.light_radiance_0.w);
            var _S295 : f32 = sky_table_pdf_0(dir_13);
            sky_3 = _S294 * vec3<f32>(power_heuristic_0(pdf_7, _S295));
        }
    }
    return sky_3;
}

fn no_path_fog_0() -> PathFog_0
{
    var o_19 : PathFog_0;
    o_19.left_2 = vec3<f32>(1.0f);
    var _S296 : vec3<f32> = vec3<f32>(0.0f);
    o_19.sky_2 = _S296;
    var _S297 : vec4<f32> = vec4<f32>(0.0f);
    var _S298 : vec2<f32> = vec2<f32>(0.0f);
    o_19.point_0 = TracedSurface_x24init_0(_S296, _S296, _S296, _S296, _S296, 0.0f, _S297, 0.0f, 0.0f, 0.0f, false, SurfaceLayers_x24init_0(0.0f, 0.0f, _S296, _S298, _S296, 0.0f, 0.0f, 0.0f, _S296, _S298, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, _S296, _S296, 0.0f, 0.0f, 0.0f, _S297), 0.0f);
    var o_20 : LightSample_0;
    o_20.radiance_0 = _S296;
    o_20.l_0 = vec3<f32>(0.0f, 1.0f, 0.0f);
    o_20.distance_0 = 0.0f;
    o_20.blends_0 = u32(0);
    o_20.glass_0 = u32(1);
    o_20.panes_0 = u32(8);
    o_19.sun_1 = o_20;
    return o_19;
}

struct Fog_0
{
     density_2 : f32,
     eye_height_0 : f32,
     inverse_height_0 : f32,
     reach_0 : f32,
     sky_4 : vec3<f32>,
     anisotropy_2 : f32,
     eye_1 : vec3<f32>,
     shade_0 : f32,
     axis_3 : vec3<f32>,
     corner_1 : vec3<f32>,
     across_7 : vec4<f32>,
     down_2 : vec4<f32>,
     to_sun_1 : vec3<f32>,
     sun_7 : vec3<f32>,
     far_takes_1 : vec3<f32>,
     far_molecules_1 : vec3<f32>,
     far_haze_1 : vec3<f32>,
     far_glow_1 : vec3<f32>,
};

fn fog_unpack_0() -> Fog_0
{
    var fog_2 : Fog_0;
    fog_2.density_2 = traceFrame_0.fog_0.air_0.x;
    fog_2.eye_height_0 = traceFrame_0.fog_0.air_0.y;
    fog_2.inverse_height_0 = traceFrame_0.fog_0.air_0.z;
    fog_2.reach_0 = traceFrame_0.fog_0.air_0.w;
    fog_2.sky_4 = traceFrame_0.fog_0.sky_0.xyz;
    fog_2.anisotropy_2 = traceFrame_0.fog_0.sky_0.w;
    fog_2.eye_1 = traceFrame_0.fog_0.eye_0.xyz;
    fog_2.shade_0 = traceFrame_0.fog_0.eye_0.w;
    fog_2.axis_3 = traceFrame_0.fog_0.axis_0.xyz;
    fog_2.corner_1 = traceFrame_0.fog_0.corner_0.xyz;
    fog_2.across_7 = traceFrame_0.fog_0.across_0;
    fog_2.down_2 = traceFrame_0.fog_0.down_0;
    fog_2.to_sun_1 = traceFrame_0.fog_0.to_sun_0.xyz;
    fog_2.sun_7 = traceFrame_0.fog_0.sun_0.xyz;
    fog_2.far_takes_1 = traceFrame_0.fog_0.far_takes_0.xyz;
    fog_2.far_molecules_1 = traceFrame_0.fog_0.far_molecules_0.xyz;
    fog_2.far_haze_1 = traceFrame_0.fog_0.far_haze_0.xyz;
    fog_2.far_glow_1 = traceFrame_0.fog_0.far_glow_0.xyz;
    return fog_2;
}

fn TracerScene_fog_0() -> Fog_0
{
    return fog_unpack_0();
}

fn fog_sky_distance_0( fog_3 : Fog_0) -> f32
{
    return 1.0e+06f / fog_3.inverse_height_0;
}

fn far_air_left_0( fog_4 : Fog_0,  distance_3 : f32) -> vec3<f32>
{
    return exp(- fog_4.far_takes_1 * vec3<f32>(distance_3));
}

fn far_air_light_0( fog_5 : Fog_0,  dir_14 : vec3<f32>) -> vec3<f32>
{
    var cosine_3 : f32 = dot(dir_14, fog_5.to_sun_1);
    var spread_1 : f32 = 1.6400001049041748f - 1.6000000238418579f * cosine_3;
    return (fog_5.far_molecules_1 + fog_5.far_haze_1 * vec3<f32>((0.71999990940093994f / (2.6400001049041748f * spread_1 * sqrt(spread_1))))) * vec3<f32>((0.059683103114366531f * (1.0f + cosine_3 * cosine_3))) + fog_5.far_glow_1;
}

fn fog_air_0( height_1 : f32) -> f32
{
    return exp(- max(height_1, 0.0f));
}

fn fog_air_below_0( height_2 : f32) -> f32
{
    return min(height_2, 0.0f) - fog_air_0(height_2);
}

fn fog_optical_depth_0( fog_6 : Fog_0,  rise_0 : f32,  distance_4 : f32) -> f32
{
    var climb_0 : f32 = rise_0 * distance_4 * fog_6.inverse_height_0;
    var mean_0 : f32;
    if(((abs(climb_0)) < 0.0099999997764825821f))
    {
        mean_0 = fog_air_0(fog_6.eye_height_0 + 0.5f * climb_0);
    }
    else
    {
        mean_0 = (fog_air_below_0(fog_6.eye_height_0 + climb_0) - fog_air_below_0(fog_6.eye_height_0)) / climb_0;
    }
    return fog_6.density_2 * distance_4 * mean_0;
}

fn fog_distance_0( fog_7 : Fog_0,  rise_1 : f32,  depth_0 : f32) -> f32
{
    var rise_in_heights_0 : f32 = rise_1 * fog_7.inverse_height_0;
    var climb_1 : f32 = depth_0 / max(fog_7.density_2 * fog_air_0(fog_7.eye_height_0), 1.00000000317107685e-30f) * rise_in_heights_0;
    if(((abs(climb_1)) < 0.0099999997764825821f))
    {
        return depth_0 / max(fog_7.density_2 * fog_air_0(fog_7.eye_height_0 + 0.5f * climb_1), 1.00000000317107685e-30f);
    }
    var below_2 : f32 = fog_air_below_0(fog_7.eye_height_0) + depth_0 * rise_in_heights_0 / fog_7.density_2;
    var height_3 : f32;
    if((below_2 < -1.0f))
    {
        height_3 = below_2 + 1.0f;
    }
    else
    {
        height_3 = - log(max(- below_2, 1.00000000317107685e-30f));
    }
    return (height_3 - fog_7.eye_height_0) / rise_in_heights_0;
}

fn fog_drawn_distance_0( fog_8 : Fog_0,  rise_2 : f32,  distance_5 : f32,  u_9 : f32) -> f32
{
    return clamp(fog_distance_0(fog_8, rise_2, - log(max(1.0f - u_9 * (1.0f - exp(- fog_optical_depth_0(fog_8, rise_2, distance_5))), 1.00000001168609742e-07f))), 0.0f, distance_5);
}

fn phase_HG_0( cosTheta_0 : f32,  g_1 : f32) -> f32
{
    var _S299 : f32 = g_1 * g_1;
    var denom_1 : f32 = 1.0f + _S299 - 2.0f * g_1 * cosTheta_0;
    return 0.07957746833562851f * ((1.0f - _S299) / (denom_1 * sqrt(denom_1)));
}

fn fog_glow_0( fog_9 : Fog_0,  dir_15 : vec3<f32>) -> vec3<f32>
{
    return fog_9.sun_7 * vec3<f32>(phase_HG_0(dot(dir_15, fog_9.to_sun_1), fog_9.anisotropy_2));
}

fn path_fog_0( dir_16 : vec3<f32>,  hit_6 : bool,  position_11 : vec3<f32>,  rng_8 : ptr<function, PathRng_0>) -> PathFog_0
{
    var o_21 : PathFog_0 = no_path_fog_0();
    var _S300 : Fog_0 = TracerScene_fog_0();
    if(((traceFrame_0.furnace_0.w) > 0.5f))
    {
        return o_21;
    }
    var distance_6 : f32;
    if(hit_6)
    {
        distance_6 = dot(position_11 - _S300.eye_1, dir_16);
    }
    else
    {
        distance_6 = fog_sky_distance_0(_S300);
    }
    var _S301 : bool;
    if(hit_6)
    {
        _S301 = ((_S300.far_takes_1.x) > 0.0f);
    }
    else
    {
        _S301 = false;
    }
    if(_S301)
    {
        var _S302 : vec3<f32> = far_air_left_0(_S300, distance_6);
        o_21.left_2 = _S302;
        o_21.sky_2 = far_air_light_0(_S300, dir_16) * (vec3<f32>(1.0f) - _S302);
    }
    if(((_S300.density_2) <= 0.0f))
    {
        return o_21;
    }
    var _S303 : f32 = dir_16.y;
    var left_3 : f32 = exp(- fog_optical_depth_0(_S300, _S303, distance_6));
    var _S304 : vec3<f32> = vec3<f32>(left_3);
    o_21.left_2 = o_21.left_2 * _S304;
    var _S305 : f32 = 1.0f - left_3;
    o_21.sky_2 = o_21.sky_2 * _S304 + _S300.sky_4 * vec3<f32>(_S305);
    var _S306 : f32 = rng_next_0(&((*rng_8)));
    var _S307 : vec3<f32> = _S300.eye_1 + dir_16 * vec3<f32>(fog_drawn_distance_0(_S300, _S303, distance_6, _S306));
    o_21.point_0.position_0 = _S307;
    var _S308 : vec3<f32> = drawn_sun_direction_0(&((*rng_8)));
    o_21.sun_1.l_0 = _S308;
    o_21.sun_1.distance_0 = 10000.0f;
    var _S309 : vec3<f32> = fog_glow_0(_S300, dir_16);
    loop
    {
        if(((traceFrame_0.cloud_shadow_gate_0.x) < 0.5f))
        {
            distance_6 = 1.0f;
            break;
        }
        var scene_4 : CloudParams_0;
        scene_4.cloudMeshScale_0 = traceFrame_0.cloud_params_0.cloudMeshScale_0;
        scene_4.cloudMeshOffset_0 = traceFrame_0.cloud_params_0.cloudMeshOffset_0;
        scene_4.cloudParameters_0 = traceFrame_0.cloud_params_0.cloudParameters_0;
        scene_4.cloudLightMarch_0 = traceFrame_0.cloud_params_0.cloudLightMarch_0;
        distance_6 = cloud_sun_transmittance_0(clouds_from_0(scene_4), traceFrame_0.light_dir_0.xyz, _S307);
        break;
    }
    o_21.sun_1.radiance_0 = _S309 * vec3<f32>((_S305 * distance_6));
    return o_21;
}

fn furnace_surface_0( s_21 : TracedSurface_0) -> TracedSurface_0
{
    var _S310 : TracedSurface_0 = s_21;
    var _S311 : vec2<f32> = traceFrame_0.furnace_0.yz;
    _S310.albedo_0 = vec3<f32>(1.0f);
    _S310.emissive_0 = vec3<f32>(0.0f);
    _S310.unlit_0 = false;
    _S310.layers_0 = no_layers_0();
    _S310.metallic_0 = _S311.x;
    _S310.roughness_0 = clamp(_S311.y, 0.045000001788139343f, 1.0f);
    return _S310;
}

fn emitter_density_2( instance_9 : u32,  triangle_9 : u32) -> f32
{
    if((TracerScene_emitter_instances_0()) == u32(0))
    {
        return 0.0f;
    }
    var _S312 : EmitterCell_0 = TracerScene_emitter_instance_0(instance_9);
    if(((_S312.chance_0) <= 0.0f))
    {
        return 0.0f;
    }
    var _S313 : u32 = _S312.item_0 + u32(1);
    var count_2 : u32 = TracerScene_emitter_triangle_0(_S312.item_0).item_0;
    var low_1 : u32 = _S313;
    loop
    {
        if((count_2 > u32(1)))
        {
        }
        else
        {
            break;
        }
        var ahead_2 : u32 = count_2 / u32(2);
        var _S314 : u32 = low_1 + ahead_2;
        if(((TracerScene_emitter_triangle_0(_S314).item_0) <= triangle_9))
        {
            low_1 = _S314;
        }
        count_2 = count_2 - ahead_2;
    }
    var _S315 : EmitterCell_0 = TracerScene_emitter_triangle_0(low_1);
    if((_S315.item_0) != triangle_9)
    {
        return 0.0f;
    }
    return density_over_0(_S312.chance_0 * _S315.chance_0, emitter_span_0(TracerScene_emitter_corners_0(instance_9, triangle_9)));
}

struct PathDepth_0
{
     wanted_0 : bool,
     ray_14 : TracedSegment_0,
     hit_7 : bool,
     position_12 : vec3<f32>,
     albedo_16 : vec3<f32>,
     normal_12 : vec3<f32>,
};

fn russian_roulette_survives_0( bounce_3 : u32,  throughput_1 : ptr<function, vec3<f32>>,  rng_9 : ptr<function, PathRng_0>) -> bool
{
    if((bounce_3 < u32(3)))
    {
        return true;
    }
    var survival_0 : f32 = clamp(max((*throughput_1).x, max((*throughput_1).y, (*throughput_1).z)), 0.05000000074505806f, 0.94999998807907104f);
    var _S316 : f32 = rng_next_0(&((*rng_9)));
    if((_S316 > survival_0))
    {
        return false;
    }
    (*throughput_1) = (*throughput_1) / vec3<f32>(survival_0);
    return true;
}

fn trace_closest_0( ray_15 : TraceRay_0) -> TraceHit_0
{
    return walk_bvh_0(ray_15, false);
}

fn drawn_color_0( throughput_2 : vec3<f32>,  u_10 : f32) -> u32
{
    var _S317 : f32 = throughput_2.x;
    var _S318 : f32 = _S317 + throughput_2.y;
    var place_3 : f32 = u_10 * (_S318 + throughput_2.z);
    var _S319 : u32;
    if((place_3 < _S317))
    {
        _S319 = u32(0);
    }
    else
    {
        if((place_3 < _S318))
        {
            _S319 = u32(1);
        }
        else
        {
            _S319 = u32(2);
        }
    }
    return _S319;
}

fn take_color_0( layers_33 : ptr<function, SurfaceLayers_0>,  channel_0 : u32)
{
    if((((*layers_33).dispersion_0) <= 0.0f))
    {
        return;
    }
    var outside_0 : bool = (((*layers_33).bend_0) >= 1.0f);
    var index_15 : f32;
    if(outside_0)
    {
        index_15 = (*layers_33).bend_0;
    }
    else
    {
        index_15 = 1.0f / (*layers_33).bend_0;
    }
    var _S320 : f32 = max(index_15 + (f32(channel_0) - 1.0f) * (0.02500000037252903f * (*layers_33).dispersion_0) * (index_15 - 1.0f), 1.0f);
    if(outside_0)
    {
        index_15 = _S320;
    }
    else
    {
        index_15 = 1.0f / _S320;
    }
    (*layers_33).bend_0 = index_15;
    return;
}

fn only_color_0( channel_1 : u32) -> vec3<f32>
{
    var all_colors_0 : bool = (channel_1 >= u32(3));
    var _S321 : bool;
    if(all_colors_0)
    {
        _S321 = true;
    }
    else
    {
        _S321 = channel_1 == u32(0);
    }
    var _S322 : f32;
    if(_S321)
    {
        _S322 = 1.0f;
    }
    else
    {
        _S322 = 0.0f;
    }
    if(all_colors_0)
    {
        _S321 = true;
    }
    else
    {
        _S321 = channel_1 == u32(1);
    }
    var _S323 : f32;
    if(_S321)
    {
        _S323 = 1.0f;
    }
    else
    {
        _S323 = 0.0f;
    }
    if(all_colors_0)
    {
        _S321 = true;
    }
    else
    {
        _S321 = channel_1 == u32(2);
    }
    var _S324 : f32;
    if(_S321)
    {
        _S324 = 1.0f;
    }
    else
    {
        _S324 = 0.0f;
    }
    return vec3<f32>(_S322, _S323, _S324);
}

fn emission_share_0( s_22 : TracedSurface_0,  from_1 : vec3<f32>,  dir_17 : vec3<f32>,  bounce_4 : u32,  pdf_8 : f32) -> f32
{
    if(bounce_4 == u32(0))
    {
        return 1.0f;
    }
    return power_heuristic_0(pdf_8, emitter_pdf_0(s_22.emitter_density_0, s_22.face_normal_0, dir_17, distance(s_22.position_0, from_1)));
}

fn dielectric_seen_0( dielectric_4 : vec4<f32>,  layers_34 : SurfaceLayers_0,  n_25 : vec3<f32>) -> vec4<f32>
{
    var _S325 : bool;
    if(((layers_34.transmission_0) <= 0.0f))
    {
        _S325 = true;
    }
    else
    {
        _S325 = ((layers_34.bend_0) >= 1.0f);
    }
    if(_S325)
    {
        return dielectric_4;
    }
    var outside_1 : f32 = dot(n_25, layers_34.through_0);
    if((outside_1 <= 0.0f))
    {
        return vec4<f32>(1.0f);
    }
    var mirrored_3 : vec3<f32> = fresnel_schlick_0(outside_1, dielectric_4);
    return vec4<f32>(mirrored_3, max(mirrored_3.x, max(mirrored_3.y, mirrored_3.z)));
}

fn denoise_on_plane_0( centre_1 : vec3<f32>,  position_13 : vec3<f32>,  normal_13 : vec3<f32>,  distance_7 : f32) -> bool
{
    return ((abs(dot(normal_13, centre_1 - position_13))) <= (0.0099999997764825821f * distance_7));
}

fn layered_albedo_0( below_3 : vec3<f32>,  layers_35 : SurfaceLayers_0) -> vec3<f32>
{
    return below_3 * vec3<f32>(layers_transmission_0(layers_35)) + sheen_albedo_0(layers_35) * vec3<f32>(coat_transmission_0(layers_35)) + vec3<f32>(coat_albedo_0(layers_35));
}

fn denoise_albedo_0( albedo_17 : vec3<f32>,  metallic_16 : f32,  reflectance_18 : vec3<f32>,  fog_left_0 : vec3<f32>) -> vec3<f32>
{
    var _S326 : vec3<f32> = vec3<f32>(1.0f);
    return mix(_S326, clamp(albedo_17 * vec3<f32>((1.0f - metallic_16)) + reflectance_18, vec3<f32>(0.019999999552965164f), _S326), fog_left_0);
}

fn cosine_direction_0( n_26 : vec3<f32>,  u_11 : vec2<f32>) -> vec3<f32>
{
    var theta_0 : f32 = 6.2831854820251465f * u_11.x;
    var z_0 : f32 = 2.0f * u_11.y - 1.0f;
    var r_2 : f32 = sqrt(max(1.0f - z_0 * z_0, 0.0f));
    var direction_14 : vec3<f32> = n_26 + vec3<f32>(r_2 * cos(theta_0), r_2 * sin(theta_0), z_0);
    var _S327 : vec3<f32>;
    if(((dot(direction_14, direction_14)) < 9.99999993922529029e-09f))
    {
        _S327 = n_26;
    }
    else
    {
        _S327 = direction_14;
    }
    return _S327;
}

fn sample_bounce_0( n_27 : vec3<f32>,  face_normal_4 : vec3<f32>,  v_34 : vec3<f32>,  albedo_18 : vec3<f32>,  metallic_17 : f32,  roughness_27 : f32,  reflectance_19 : vec4<f32>,  energy_21 : vec2<f32>,  rng_10 : ptr<function, PathRng_0>) -> Bounce_0
{
    var specular_2 : f32 = specular_lobe_probability_0(albedo_18, metallic_17, reflectance_19, max(dot(n_27, v_34), 9.9999997473787516e-05f));
    var alpha_13 : f32 = roughness_27 * roughness_27;
    var t_12 : vec3<f32>;
    var b_13 : vec3<f32>;
    orthonormal_basis_0(n_27, &(t_12), &(b_13));
    var _S328 : vec2<f32> = rng_next_pair_0(&((*rng_10)));
    var u_12 : vec2<f32> = _S328;
    var glossy_0 : bool = ((_S328.x) < specular_2);
    var _S329 : f32;
    if(glossy_0)
    {
        _S329 = u_12.x / specular_2;
    }
    else
    {
        _S329 = (u_12.x - specular_2) / (1.0f - specular_2);
    }
    u_12[i32(0)] = _S329;
    var direction_15 : vec3<f32>;
    if(glossy_0)
    {
        var h_11 : vec3<f32> = sample_ggx_visible_normal_0(vec3<f32>(dot(v_34, t_12), dot(v_34, b_13), dot(v_34, n_27)), alpha_13, u_12);
        direction_15 = reflect(- v_34, vec3<f32>(h_11.x) * t_12 + vec3<f32>(h_11.y) * b_13 + vec3<f32>(h_11.z) * n_27);
    }
    else
    {
        direction_15 = cosine_direction_0(n_27, u_12);
    }
    return bounce_towards_0(direction_15, n_27, face_normal_4, v_34, albedo_18, metallic_17, roughness_27, reflectance_19, energy_21);
}

fn mirrored_direction_0( n_28 : vec3<f32>,  v_35 : vec3<f32>,  alpha_14 : f32,  u_13 : vec2<f32>) -> vec3<f32>
{
    var t_13 : vec3<f32>;
    var b_14 : vec3<f32>;
    orthonormal_basis_0(n_28, &(t_13), &(b_14));
    var h_12 : vec3<f32> = sample_ggx_visible_normal_0(vec3<f32>(dot(v_35, t_13), dot(v_35, b_14), dot(v_35, n_28)), alpha_14, u_13);
    return normalize(reflect(- v_35, vec3<f32>(h_12.x) * t_13 + vec3<f32>(h_12.y) * b_14 + vec3<f32>(h_12.z) * n_28));
}

fn through_direction_0( n_29 : vec3<f32>,  layers_36 : SurfaceLayers_0,  u_14 : vec2<f32>) -> vec3<f32>
{
    var _S330 : bool;
    if(((layers_36.through_alpha_0) <= 0.0f))
    {
        _S330 = true;
    }
    else
    {
        var _S331 : vec3<f32> = layers_36.through_0;
        _S330 = ((dot(_S331, _S331)) <= 0.0f);
    }
    if(_S330)
    {
        return - layers_36.through_0;
    }
    var mirrored_4 : vec3<f32> = mirrored_direction_0(n_29, layers_36.through_0, layers_36.through_alpha_0, u_14);
    return mirrored_4 - n_29 * vec3<f32>((2.0f * max(dot(n_29, mirrored_4), 0.0f)));
}

fn base_direction_0( n_30 : vec3<f32>,  v_36 : vec3<f32>,  roughness_28 : f32,  layers_37 : SurfaceLayers_0,  u_15 : vec2<f32>) -> vec3<f32>
{
    if(((layers_37.anisotropy_0) <= 0.0f))
    {
        return mirrored_direction_0(n_30, v_36, roughness_28 * roughness_28, u_15);
    }
    var h_13 : vec3<f32> = stretched_normal_0(stretched_frame_0(n_30, layers_37.stretch_0, v_36), layers_37.stretch_alpha_0, u_15);
    return normalize(reflect(- v_36, vec3<f32>(h_13.x) * layers_37.stretch_0 + vec3<f32>(h_13.y) * cross(n_30, layers_37.stretch_0) + vec3<f32>(h_13.z) * n_30));
}

fn scattered_direction_0( n_31 : vec3<f32>,  u_16 : vec2<f32>) -> vec3<f32>
{
    var theta_1 : f32 = 6.2831854820251465f * u_16.x;
    var z_1 : f32 = 2.0f * u_16.y - 1.0f;
    var r_3 : f32 = sqrt(max(1.0f - z_1 * z_1, 0.0f));
    var direction_16 : vec3<f32> = n_31 + vec3<f32>(r_3 * cos(theta_1), r_3 * sin(theta_1), z_1);
    var _S332 : vec3<f32>;
    if(((dot(direction_16, direction_16)) < 9.99999993922529029e-09f))
    {
        _S332 = n_31;
    }
    else
    {
        _S332 = direction_16;
    }
    return normalize(_S332);
}

fn even_direction_0( n_32 : vec3<f32>,  u_17 : vec2<f32>) -> vec3<f32>
{
    var t_14 : vec3<f32>;
    var b_15 : vec3<f32>;
    orthonormal_basis_0(n_32, &(t_14), &(b_15));
    var phi_1 : f32 = 6.2831854820251465f * u_17.x;
    var _S333 : f32 = u_17.y;
    var across_8 : f32 = sqrt(max(1.0f - _S333 * _S333, 0.0f));
    return normalize(vec3<f32>((across_8 * cos(phi_1))) * t_14 + vec3<f32>((across_8 * sin(phi_1))) * b_15 + vec3<f32>(_S333) * n_32);
}

fn layered_bounce_0( n_33 : vec3<f32>,  face_normal_5 : vec3<f32>,  v_37 : vec3<f32>,  albedo_19 : vec3<f32>,  metallic_18 : f32,  roughness_29 : f32,  reflectance_20 : vec4<f32>,  energy_22 : vec2<f32>,  layers_38 : SurfaceLayers_0,  rng_11 : ptr<function, PathRng_0>) -> Bounce_0
{
    if(!has_layers_0(layers_38))
    {
        var _S334 : Bounce_0 = sample_bounce_0(n_33, face_normal_5, v_37, albedo_19, metallic_18, roughness_29, reflectance_20, energy_22, &((*rng_11)));
        return _S334;
    }
    var chances_2 : vec4<f32> = layered_chances_0(albedo_19, metallic_18, reflectance_20, energy_22, layers_38);
    var u_18 : vec2<f32> = rng_next_pair_0(&((*rng_11)));
    var _S335 : f32 = chances_2.x;
    var _S336 : f32 = chances_2.y;
    var glossy_1 : f32 = _S335 + _S336;
    var through_2 : f32 = through_chance_0(chances_2, layers_38);
    var _S337 : bool;
    if((through_2 > 0.0f))
    {
        _S337 = ((u_18.x) >= (1.0f - through_2));
    }
    else
    {
        _S337 = false;
    }
    var direction_17 : vec3<f32>;
    if(_S337)
    {
        var direction_18 : vec3<f32> = through_direction_0(n_33, layers_38, vec2<f32>(saturate((u_18.x - 1.0f + through_2) / through_2), u_18.y));
        if(((layers_38.through_alpha_0) <= 0.0f))
        {
            var clear_0 : Bounce_0;
            clear_0.direction_9 = direction_18;
            clear_0.pdf_1 = 9.99999995904e+11f;
            var _S338 : vec3<f32> = through_share_0(albedo_19, metallic_18, reflectance_20, energy_22, layers_38) * vec3<f32>((layers_transmission_0(layers_38) / through_2));
            var _S339 : f32;
            if(((dot(face_normal_5, direction_18)) < 0.0f))
            {
                _S339 = 1.0f;
            }
            else
            {
                _S339 = 0.0f;
            }
            clear_0.weight_0 = _S338 * vec3<f32>(_S339);
            return clear_0;
        }
        direction_17 = direction_18;
    }
    else
    {
        var _S340 : f32 = u_18.x;
        if((_S340 < _S335))
        {
            var _S341 : f32 = layers_38.coat_roughness_0;
            direction_17 = mirrored_direction_0(layers_38.coat_normal_0, v_37, _S341 * _S341, vec2<f32>(_S340 / _S335, u_18.y));
        }
        else
        {
            if((_S340 < glossy_1))
            {
                direction_17 = base_direction_0(n_33, v_37, roughness_29, layers_38, vec2<f32>((_S340 - _S335) / _S336, u_18.y));
            }
            else
            {
                var _S342 : f32 = chances_2.z;
                if((_S340 < (glossy_1 + _S342)))
                {
                    _S337 = true;
                }
                else
                {
                    _S337 = ((chances_2.w) <= 0.0f);
                }
                if(_S337)
                {
                    direction_17 = scattered_direction_0(n_33, vec2<f32>(saturate((_S340 - glossy_1) / max(_S342, 9.99999997475242708e-07f)), u_18.y));
                }
                else
                {
                    direction_17 = even_direction_0(n_33, vec2<f32>(saturate((_S340 - glossy_1 - _S342) / chances_2.w), u_18.y));
                }
            }
        }
    }
    return layered_towards_0(direction_17, n_33, face_normal_5, v_37, albedo_19, metallic_18, roughness_29, reflectance_20, energy_22, layers_38);
}

fn trace_path_0( camera_0 : TracedSegment_0,  max_bounces_0 : u32,  rng_12 : ptr<function, PathRng_0>,  depth_1 : ptr<function, PathDepth_0>) -> vec3<f32>
{
    var probing_0 : bool = (*depth_1).wanted_0;
    var ray_16 : TracedSegment_0;
    var _S343 : TracedSegment_0;
    if((*depth_1).wanted_0)
    {
        _S343 = (*depth_1).ray_14;
    }
    else
    {
        _S343 = camera_0;
    }
    ray_16 = _S343;
    var _S344 : vec3<f32> = vec3<f32>(1.0f);
    var throughput_3 : vec3<f32> = _S344;
    var _S345 : vec3<f32> = vec3<f32>(0.0f);
    var probing_1 : bool = probing_0;
    var medium_4 : vec3<f32> = _S345;
    var bounced_from_0 : vec3<f32> = ray_16.origin_0;
    var bounce_pdf_0 : f32 = 9.99999995904e+11f;
    var looking_0 : bool = true;
    var panes_1 : u32 = u32(0);
    var bounce_5 : u32 = u32(0);
    var radiance_9 : vec3<f32> = _S345;
    loop
    {
        var _S346 : bool;
        if(probing_1)
        {
            _S346 = true;
        }
        else
        {
            _S346 = (bounce_5 < max_bounces_0);
        }
        if(_S346)
        {
        }
        else
        {
            break;
        }
        var _S347 : bool = !probing_1;
        var _S348 : bool;
        if(_S347)
        {
            var _S349 : bool = russian_roulette_survives_0(bounce_5, &(throughput_3), &((*rng_12)));
            _S348 = !_S349;
        }
        else
        {
            _S348 = false;
        }
        if(_S348)
        {
            break;
        }
        if(_S347)
        {
            ray_16.blends_1 = blend_choice_0((*rng_12), u32(0));
        }
        var s_23 : TracedSurface_0;
        var _S350 : TracedSegment_0 = ray_16;
        var ray_17 : TraceRay_0;
        ray_17.origin_1 = _S350.origin_0;
        ray_17.tmin_1 = _S350.tmin_0;
        ray_17.direction_1 = _S350.direction_0;
        ray_17.tmax_1 = _S350.tmax_0;
        ray_17.blends_2 = _S350.blends_1;
        var _S351 : TraceRay_0 = ray_17;
        var hit_8 : TraceHit_0 = trace_closest_0(ray_17);
        var found_0 : bool = (hit_8.instance_0) != u32(4294967295);
        var _S352 : TracedSurface_0;
        if(found_0)
        {
            _S352 = shade_hit_0(_S351, hit_8, _S350.cone_0);
        }
        else
        {
            var _S353 : vec4<f32> = vec4<f32>(0.0f);
            var _S354 : vec2<f32> = vec2<f32>(0.0f);
            _S352 = TracedSurface_x24init_0(_S345, _S345, _S345, _S345, _S345, 0.0f, _S353, 0.0f, 0.0f, 0.0f, false, SurfaceLayers_x24init_0(0.0f, 0.0f, _S345, _S354, _S345, 0.0f, 0.0f, 0.0f, _S345, _S354, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, _S345, _S345, 0.0f, 0.0f, 0.0f, _S353), 0.0f);
        }
        s_23 = _S352;
        if((any((((s_23.emissive_0) > vec3<f32>(0.0f))))))
        {
            s_23.emitter_density_0 = emitter_density_2(hit_8.instance_0, hit_8.triangle_0);
        }
        var _S355 : bool;
        if(probing_1)
        {
            _S355 = found_0;
        }
        else
        {
            _S355 = false;
        }
        var _S356 : bool;
        if(_S355)
        {
            _S356 = ((s_23.layers_0.transmission_0) > 0.0f);
        }
        else
        {
            _S356 = false;
        }
        if(_S356)
        {
            ray_16.tmin_0 = behind_blend_0(distance(ray_16.origin_0, s_23.position_0));
            continue;
        }
        if(probing_1)
        {
            (*depth_1).hit_7 = found_0;
            (*depth_1).position_12 = s_23.position_0;
            ray_16 = camera_0;
            probing_1 = false;
            continue;
        }
        if(((traceFrame_0.furnace_0.w) > 0.5f))
        {
            s_23 = furnace_surface_0(s_23);
        }
        var _S357 : PathFog_0 = no_path_fog_0();
        var _S358 : bool = bounce_5 == u32(0);
        var fog_10 : PathFog_0;
        if(_S358)
        {
            var _S359 : PathFog_0 = path_fog_0(ray_16.direction_0, found_0, s_23.position_0, &((*rng_12)));
            fog_10 = _S359;
        }
        else
        {
            fog_10 = _S357;
        }
        var radiance_10 : vec3<f32> = radiance_9 + fog_10.sky_2;
        var _S360 : PathFog_0 = fog_10;
        throughput_3 = throughput_3 * fog_10.left_2;
        if(found_0)
        {
            throughput_3 = throughput_3 * body_left_0(medium_4, distance(ray_16.origin_0, s_23.position_0));
        }
        var _S361 : bool = !found_0;
        var ends_0 : bool;
        if(_S361)
        {
            ends_0 = true;
        }
        else
        {
            ends_0 = s_23.unlit_0;
        }
        var v_38 : vec3<f32> = - ray_16.direction_0;
        s_23.normal_0 = facing_normal_0(s_23, v_38);
        var layers_39 : SurfaceLayers_0 = s_23.layers_0;
        var _S362 : bool = !ends_0;
        var _S363 : bool;
        if(_S362)
        {
            _S363 = ((layers_39.dispersion_0) > 0.0f);
        }
        else
        {
            _S363 = false;
        }
        if(_S363)
        {
            var _S364 : f32 = rng_next_0(&((*rng_12)));
            var color_2 : u32 = drawn_color_0(throughput_3, _S364);
            take_color_0(&(layers_39), color_2);
            throughput_3 = only_color_0(color_2) * vec3<f32>((throughput_3.x + throughput_3.y + throughput_3.z));
        }
        var energy_23 : vec2<f32> = layers_toward_0(&(layers_39), s_23.normal_0, v_38, s_23.roughness_0);
        film_toward_0(&(layers_39), surface_reflectance_0(s_23.albedo_0, s_23.metallic_0, s_23.dielectric_0), s_23.normal_0, v_38);
        s_23.layers_0 = layers_39;
        var share_3 : f32 = emission_share_0(s_23, bounced_from_0, ray_16.direction_0, bounce_5, bounce_pdf_0);
        var _S365 : vec3<f32>;
        if(s_23.unlit_0)
        {
            _S365 = s_23.albedo_0;
        }
        else
        {
            _S365 = s_23.emissive_0 * vec3<f32>((coat_transmission_0(layers_39) * share_3));
        }
        s_23.dielectric_0 = dielectric_seen_0(s_23.dielectric_0, layers_39, s_23.normal_0);
        var own_0 : vec3<f32>;
        if(_S361)
        {
            var _S366 : vec3<f32> = ray_16.direction_0;
            var _S367 : u32;
            if(looking_0)
            {
                _S367 = u32(0);
            }
            else
            {
                _S367 = bounce_5;
            }
            var _S368 : vec3<f32> = path_miss_0(bounced_from_0, _S366, _S367, bounce_pdf_0);
            own_0 = _S368;
        }
        else
        {
            own_0 = _S365;
        }
        var _S369 : bool;
        var shared_0 : bool;
        if(_S358)
        {
            if(found_0)
            {
                _S369 = (*depth_1).hit_7;
            }
            else
            {
                _S369 = false;
            }
            if(_S369)
            {
                shared_0 = denoise_on_plane_0((*depth_1).position_12, s_23.position_0, s_23.face_normal_0, distance((*depth_1).position_12, ray_16.origin_0));
            }
            else
            {
                shared_0 = false;
            }
            var _S370 : vec3<f32>;
            if(shared_0)
            {
                _S370 = s_23.normal_0;
            }
            else
            {
                _S370 = _S345;
            }
            (*depth_1).normal_12 = _S370;
            var mirrored_5 : vec3<f32> = layered_albedo_0(hit_reflectance_0(s_23).xyz, layers_39);
            var scattered_0 : vec3<f32> = s_23.albedo_0 * vec3<f32>(layers_transmission_0(layers_39));
            var _S371 : vec3<f32>;
            if(ends_0)
            {
                _S371 = _S344;
            }
            else
            {
                _S371 = denoise_albedo_0(scattered_0, s_23.metallic_0, mirrored_5, _S360.left_2);
            }
            (*depth_1).albedo_16 = _S371;
        }
        var _S372 : vec3<f32> = throughput_3 * own_0;
        var _S373 : vec3<f32> = next_event_0(s_23, _S362, max_bounces_0 - bounce_5 - u32(1), ray_16, energy_23, throughput_3, medium_4, fog_10, &((*rng_12)));
        var radiance_11 : vec3<f32> = radiance_10 + (_S372 + _S373);
        if(ends_0)
        {
            radiance_9 = radiance_11;
            break;
        }
        var next_1 : Bounce_0 = layered_bounce_0(s_23.normal_0, s_23.face_normal_0, v_38, s_23.albedo_0, s_23.metallic_0, s_23.roughness_0, hit_reflectance_0(s_23), energy_23, layers_39, &((*rng_12)));
        if((all(((next_1.weight_0) == _S345))))
        {
            radiance_9 = radiance_11;
            break;
        }
        throughput_3 = throughput_3 * next_1.weight_0;
        var through_3 : bool = goes_through_0(layers_39, s_23.normal_0, next_1.direction_9);
        var _S374 : vec3<f32> = medium_along_0(layers_39, s_23.normal_0, next_1.direction_9, medium_4);
        if(looking_0)
        {
            _S369 = through_3;
        }
        else
        {
            _S369 = false;
        }
        if(_S369)
        {
            looking_0 = ((next_1.pdf_1) >= 9.99999995904e+11f);
        }
        else
        {
            looking_0 = false;
        }
        ray_16.cone_0 = bounced_cone_0(ray_16.cone_0, distance(ray_16.origin_0, s_23.position_0), next_1.pdf_1);
        ray_16.origin_0 = ray_start_0(s_23, next_1.direction_9);
        ray_16.tmin_0 = 0.0010000000474974513f;
        ray_16.direction_0 = next_1.direction_9;
        ray_16.tmax_0 = 10000.0f;
        if(through_3)
        {
            shared_0 = ((next_1.pdf_1) >= 9.99999995904e+11f);
        }
        else
        {
            shared_0 = false;
        }
        var _S375 : bool;
        if(shared_0)
        {
            _S375 = (layers_39.bend_0) == 1.0f;
        }
        else
        {
            _S375 = false;
        }
        var straight_0 : bool;
        if(_S375)
        {
            straight_0 = (panes_1 < u32(8));
        }
        else
        {
            straight_0 = false;
        }
        if(straight_0)
        {
            panes_1 = panes_1 + u32(1);
        }
        else
        {
            panes_1 = u32(0);
        }
        if(straight_0)
        {
        }
        else
        {
            bounce_pdf_0 = next_1.pdf_1;
        }
        if(straight_0)
        {
        }
        else
        {
            bounced_from_0 = ray_16.origin_0;
        }
        var _S376 : u32 = bounce_5 + u32(1);
        medium_4 = _S374;
        bounce_5 = _S376;
        radiance_9 = radiance_11;
    }
    return radiance_9;
}

struct CameraRay_0
{
     origin_7 : vec3<f32>,
     direction_19 : vec3<f32>,
     length_1 : f32,
};

fn fullscreen_uv_to_ndc_0( uv_7 : vec2<f32>) -> vec2<f32>
{
    return vec2<f32>(uv_7.x * 2.0f - 1.0f, 1.0f - uv_7.y * 2.0f);
}

fn camera_ray_0( clip_to_world_0 : mat4x4<f32>,  ndc_0 : vec2<f32>) -> CameraRay_0
{
    var near_1 : vec4<f32> = (((vec4<f32>(ndc_0, 1.0f, 1.0f)) * (clip_to_world_0)));
    var far_0 : vec4<f32> = (((vec4<f32>(ndc_0, 0.0f, 1.0f)) * (clip_to_world_0)));
    var ray_18 : CameraRay_0;
    var _S377 : vec3<f32> = near_1.xyz / vec3<f32>(near_1.w);
    ray_18.origin_7 = _S377;
    var span_2 : vec3<f32> = far_0.xyz / vec3<f32>(far_0.w) - _S377;
    ray_18.direction_19 = normalize(span_2);
    ray_18.length_1 = length(span_2);
    return ray_18;
}

fn camera_ray_through_pixel_0( clip_to_world_1 : mat4x4<f32>,  pixel_0 : vec2<f32>,  size_2 : vec2<f32>) -> CameraRay_0
{
    return camera_ray_0(clip_to_world_1, fullscreen_uv_to_ndc_0(pixel_0 / size_2));
}

fn camera_cone_0( ray_19 : CameraRay_0,  beside_0 : CameraRay_0,  share_4 : f32) -> RayCone_0
{
    var near_2 : f32 = distance(ray_19.origin_7, beside_0.origin_7);
    var far_1 : f32 = distance(ray_19.origin_7 + ray_19.direction_19 * vec3<f32>(ray_19.length_1), beside_0.origin_7 + beside_0.direction_19 * vec3<f32>(beside_0.length_1));
    var cone_5 : RayCone_0;
    cone_5.width_0 = near_2 * share_4;
    cone_5.spread_0 = (far_1 - near_2) / max(ray_19.length_1, 9.99999997475242708e-07f) * share_4;
    return cone_5;
}

fn pixel_cone_0( ray_20 : CameraRay_0,  pixel_1 : vec2<f32>,  share_5 : f32) -> RayCone_0
{
    return camera_cone_0(ray_20, camera_ray_through_pixel_0(mat4x4<f32>(traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(3)]), pixel_1 + vec2<f32>(0.0f, 1.0f), vec2<f32>(traceFrame_0.size_0.xy)), share_5);
}

fn TracedSegment_x24init_0( origin_8 : vec3<f32>,  tmin_3 : f32,  direction_20 : vec3<f32>,  tmax_4 : f32,  cone_6 : RayCone_0,  blends_4 : u32) -> TracedSegment_0
{
    var _S378 : TracedSegment_0;
    _S378.origin_0 = origin_8;
    _S378.tmin_0 = tmin_3;
    _S378.direction_0 = direction_20;
    _S378.tmax_0 = tmax_4;
    _S378.cone_0 = cone_6;
    _S378.blends_1 = blends_4;
    return _S378;
}

fn camera_segment_0( pixel_2 : vec2<f32>) -> TracedSegment_0
{
    var ray_21 : CameraRay_0 = camera_ray_through_pixel_0(mat4x4<f32>(traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(3)]), pixel_2, vec2<f32>(traceFrame_0.size_0.xy));
    return TracedSegment_x24init_0(ray_21.origin_7, 0.0f, ray_21.direction_19, ray_21.length_1, pixel_cone_0(ray_21, pixel_2, 0.25f), u32(1));
}

fn CameraRay_x24init_0( origin_9 : vec3<f32>,  direction_21 : vec3<f32>,  length_2 : f32) -> CameraRay_0
{
    var _S379 : CameraRay_0;
    _S379.origin_7 = origin_9;
    _S379.direction_19 = direction_21;
    _S379.length_1 = length_2;
    return _S379;
}

fn thin_lens_ray_0( clip_to_world_2 : mat4x4<f32>,  pinhole_0 : CameraRay_0,  radius_1 : f32,  focus_0 : f32,  u_19 : vec2<f32>) -> CameraRay_0
{
    var right_0 : vec3<f32> = normalize(camera_ray_0(clip_to_world_2, vec2<f32>(1.0f, 0.0f)).origin_7 - camera_ray_0(clip_to_world_2, vec2<f32>(-1.0f, 0.0f)).origin_7);
    var up_1 : vec3<f32> = normalize(camera_ray_0(clip_to_world_2, vec2<f32>(0.0f, 1.0f)).origin_7 - camera_ray_0(clip_to_world_2, vec2<f32>(0.0f, -1.0f)).origin_7);
    var axis_4 : vec3<f32> = cross(right_0, up_1);
    var at_7 : vec2<f32> = unit_disk_point_0(u_19) * vec2<f32>(radius_1);
    var along_5 : f32 = abs(dot(pinhole_0.direction_19, axis_4));
    var offset_1 : vec3<f32> = right_0 * vec3<f32>(at_7.x) + up_1 * vec3<f32>(at_7.y);
    var ray_22 : CameraRay_0;
    ray_22.origin_7 = pinhole_0.origin_7 + offset_1;
    var _S380 : vec3<f32> = normalize(pinhole_0.direction_19 * vec3<f32>((focus_0 / along_5)) - offset_1);
    ray_22.direction_19 = _S380;
    ray_22.length_1 = pinhole_0.length_1 * along_5 / abs(dot(_S380, axis_4));
    return ray_22;
}

fn trace_pixel_path_0( pixel_3 : vec2<u32>,  rng_13 : ptr<function, PathRng_0>,  depth_2 : ptr<function, PathDepth_0>) -> vec3<f32>
{
    var jitter_0 : vec2<f32> = rng_next_pair_0(&((*rng_13)));
    var camera_1 : TracedSegment_0 = camera_segment_0(vec2<f32>(pixel_3) + jitter_0);
    var lens_0 : vec2<f32> = traceFrame_0.cloud_shadow_gate_0.yz;
    var _S381 : f32 = lens_0.x;
    if((_S381 > 0.0f))
    {
        var ray_23 : CameraRay_0 = CameraRay_x24init_0(camera_1.origin_0, camera_1.direction_0, camera_1.tmax_0);
        var _S382 : mat4x4<f32> = mat4x4<f32>(traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(3)]);
        var _S383 : f32 = lens_0.y;
        var _S384 : vec2<f32> = rng_next_pair_0(&((*rng_13)));
        var ray_24 : CameraRay_0 = thin_lens_ray_0(_S382, ray_23, _S381, _S383, _S384);
        camera_1.origin_0 = ray_24.origin_7;
        camera_1.direction_0 = ray_24.direction_19;
        camera_1.tmax_0 = ray_24.length_1;
    }
    var _S385 : vec3<f32> = trace_path_0(camera_1, traceFrame_0.size_0.z, &((*rng_13)), &((*depth_2)));
    return _S385;
}

fn TracerScene_emitter_instances_1() -> u32
{
    var _S386 : u32;
    if(((traceFrame_0.sky_turn_0.w) > 0.5f))
    {
        _S386 = tracerInfo_0.instance_count_0;
    }
    else
    {
        _S386 = u32(0);
    }
    return _S386;
}

fn TracerScene_emitter_instance_1( index_16 : u32) -> EmitterCell_0
{
    return load_instance_emitter_0(index_16);
}

fn TracerScene_emitter_triangle_1( index_17 : u32) -> EmitterCell_0
{
    return load_triangle_emitter_0(index_17);
}

fn TracerScene_emitter_corners_1( instance_10 : u32,  triangle_10 : u32) -> EmitterCorners_0
{
    return world_corners_0(instance_10, triangle_10);
}

fn draw_emitter_1( which_2 : vec2<f32>,  part_2 : vec2<f32>,  place_4 : vec2<f32>) -> EmitterPoint_0
{
    var o_22 : EmitterPoint_0;
    var _S387 : u32 = drawn_index_0(which_2.x, TracerScene_emitter_instances_1());
    o_22.instance_6 = _S387;
    var _S388 : EmitterCell_0 = TracerScene_emitter_instance_1(_S387);
    var of_instance_1 : EmitterCell_0;
    if(((which_2.y) >= (_S388.keep_0)))
    {
        o_22.instance_6 = _S388.other_0;
        of_instance_1 = TracerScene_emitter_instance_1(_S388.other_0);
    }
    else
    {
        of_instance_1 = _S388;
    }
    var first_4 : u32 = of_instance_1.item_0 + u32(1);
    var _S389 : EmitterCell_0 = TracerScene_emitter_triangle_1(first_4 + drawn_index_0(part_2.x, TracerScene_emitter_triangle_1(of_instance_1.item_0).item_0));
    var of_triangle_1 : EmitterCell_0;
    if(((part_2.y) >= (_S389.keep_0)))
    {
        of_triangle_1 = TracerScene_emitter_triangle_1(first_4 + _S389.other_0);
    }
    else
    {
        of_triangle_1 = _S389;
    }
    o_22.triangle_6 = of_triangle_1.item_0;
    var _S390 : vec2<f32> = triangle_point_0(place_4);
    o_22.barycentrics_3 = _S390;
    var _S391 : EmitterCorners_0 = TracerScene_emitter_corners_1(o_22.instance_6, of_triangle_1.item_0);
    var _S392 : f32 = _S390.x;
    var _S393 : f32 = _S390.y;
    o_22.position_2 = _S391.a_6 * vec3<f32>((1.0f - _S392 - _S393)) + _S391.b_5 * vec3<f32>(_S392) + _S391.c_6 * vec3<f32>(_S393);
    var span_3 : vec3<f32> = emitter_span_0(_S391);
    o_22.normal_3 = span_3 / vec3<f32>(max(length(span_3), 9.99999968265522539e-21f));
    o_22.density_0 = density_over_0(of_instance_1.chance_0 * of_triangle_1.chance_0, span_3);
    return o_22;
}

fn draw_sky_1( pick_2 : vec2<f32>,  within_1 : vec2<f32>) -> SkyDraw_0
{
    var _S394 : u32 = u32(traceFrame_0.sky_turn_0.z);
    var index_18 : u32 = drawn_index_0(pick_2.x, u32(6) * _S394 * _S394);
    var _S395 : u32 = u32(traceFrame_0.sky_turn_0.z);
    var _S396 : u32 = index_18 % _S395;
    var _S397 : i32 = i32(_S396);
    var _S398 : u32 = index_18 / _S395;
    var _S399 : vec3<i32> = vec3<i32>(_S397, i32(_S398), i32(0));
    var _S400 : vec4<f32> = (textureLoad((tracerSkyTable_0), ((_S399)).xy, ((_S399)).z));
    var kept_3 : bool = ((pick_2.y) < (_S400.x));
    var index_19 : u32;
    if(!kept_3)
    {
        index_19 = u32(_S400.y);
    }
    else
    {
        index_19 = index_18;
    }
    var row_3 : u32 = index_19 / _S394;
    var _S401 : u32 = index_19 % _S394;
    var _S402 : f32 = f32(_S401);
    var _S403 : u32 = row_3 % _S394;
    var uv_8 : vec2<f32> = (vec2<f32>(_S402, f32(_S403)) + within_1) / vec2<f32>(f32(_S394));
    var o_23 : SkyDraw_0;
    var _S404 : u32 = row_3 / _S394;
    o_23.direction_8 = turn_about_up_0(cube_direction_0(_S404, uv_8), - traceFrame_0.sky_turn_0.x);
    var _S405 : f32;
    if(kept_3)
    {
        _S405 = _S400.z;
    }
    else
    {
        _S405 = _S400.w;
    }
    o_23.pdf_0 = sky_cell_density_0(_S405, uv_8);
    return o_23;
}

struct ConeTaps_0
{
     first_5 : vec2<f32>,
     step_2 : vec2<f32>,
     level_6 : f32,
     count_3 : u32,
};

fn cone_taps_0( across_9 : vec2<f32>,  along_6 : vec2<f32>,  texels_0 : vec2<f32>) -> ConeTaps_0
{
    var _S406 : f32 = length(across_9 * texels_0);
    var _S407 : f32 = length(along_6 * texels_0);
    var _S408 : f32 = max(_S406, _S407);
    var _S409 : f32 = max(max(min(_S406, _S407), _S408 / 16.0f), 1.0f);
    var taps_0 : ConeTaps_0;
    taps_0.level_6 = log2(_S409);
    var _S410 : u32 = max(u32(_S408 / _S409 + 0.5f), u32(1));
    taps_0.count_3 = _S410;
    taps_0.step_2 = vec2<f32>(0.0f);
    if((_S410 > u32(1)))
    {
        var _S411 : vec2<f32>;
        if((_S406 > _S407))
        {
            _S411 = across_9;
        }
        else
        {
            _S411 = along_6;
        }
        taps_0.step_2 = _S411 / vec2<f32>(f32(taps_0.count_3));
    }
    taps_0.first_5 = taps_0.step_2 * vec2<f32>((0.5f - 0.5f * f32(taps_0.count_3)));
    return taps_0;
}

fn sample_material_slot_0( material_4 : u32,  m_9 : TraceMaterial_0,  slot_8 : u32,  uvs_4 : vec4<f32>,  footprint_1 : UvFootprint_0) -> vec4<f32>
{
    var _S412 : u32;
    if((material_layer_0(m_9, slot_8)) == u32(65535))
    {
        return slot_fallback_0(slot_8);
    }
    var _S413 : vec4<f32> = vec4<f32>(0.0f);
    var offset_2 : vec2<f32> = material_slot_uv_0(material_4, m_9, slot_8, _S413);
    var taps_1 : ConeTaps_0 = cone_taps_0(material_slot_uv_0(material_4, m_9, slot_8, footprint_1.across_3) - offset_2, material_slot_uv_0(material_4, m_9, slot_8, footprint_1.along_1) - offset_2, vec2<f32>(slot_layer_size_0(slot_8)));
    var _S414 : vec2<f32> = material_slot_uv_0(material_4, m_9, slot_8, uvs_4) + taps_1.first_5;
    var i_4 : u32 = u32(0);
    var sum_0 : vec4<f32> = _S413;
    loop
    {
        _S412 = taps_1.count_3;
        if((i_4 < (taps_1.count_3)))
        {
        }
        else
        {
            break;
        }
        var sum_1 : vec4<f32> = sum_0 + read_slot_layer_0(m_9, slot_8, _S414 + taps_1.step_2 * vec2<f32>(f32(i_4)), taps_1.level_6);
        i_4 = i_4 + u32(1);
        sum_0 = sum_1;
    }
    return sum_0 / vec4<f32>(f32(_S412));
}

fn hit_texel_1( s_24 : TraceSurface_0,  m_10 : TraceMaterial_0,  slot_9 : u32) -> vec4<f32>
{
    return sample_material_slot_0(s_24.material_3, m_10, slot_9, s_24.uvs_2, s_24.footprint_0);
}

fn material_layers_0( lobes_1 : vec4<f32>,  sheen_3 : vec4<f32>,  normal_14 : vec3<f32>,  tangent_3 : vec4<f32>,  front_face_2 : bool) -> SurfaceLayers_0
{
    var layers_40 : SurfaceLayers_0 = no_layers_0();
    layers_40.coat_0 = lobes_1.x;
    layers_40.coat_roughness_0 = max(lobes_1.y, 0.045000001788139343f);
    var _S415 : vec3<f32>;
    if(front_face_2)
    {
        _S415 = normal_14;
    }
    else
    {
        _S415 = - normal_14;
    }
    layers_40.coat_normal_0 = _S415;
    layers_40.sheen_0 = sheen_3.xyz;
    layers_40.sheen_roughness_0 = max(sheen_3.w, 0.070000000298023224f);
    layers_40.anisotropy_0 = lobes_1.z;
    var _S416 : vec3<f32> = tangent_3.xyz;
    var t_15 : vec3<f32> = normalize_or_0(_S416 - normal_14 * vec3<f32>(dot(normal_14, _S416)), vec3<f32>(0.0f));
    var _S417 : f32 = lobes_1.w;
    layers_40.stretch_0 = vec3<f32>(cos(_S417)) * t_15 + vec3<f32>((sin(_S417) * tangent_3.w)) * cross(normal_14, t_15);
    return layers_40;
}

fn lay_glass_0( layers_41 : ptr<function, SurfaceLayers_0>,  glass_3 : vec4<f32>,  absorption_4 : vec4<f32>,  roughness_30 : f32,  front_face_3 : bool)
{
    var _S418 : f32 = glass_3.x;
    var body_0 : bool;
    if((_S418 > 0.0f))
    {
        body_0 = ((glass_3.z) > 0.0f);
    }
    else
    {
        body_0 = false;
    }
    (*layers_41).transmission_0 = _S418;
    (*layers_41).thickness_0 = glass_3.z;
    var turned_1 : f32;
    if(body_0)
    {
        turned_1 = glass_3.w;
    }
    else
    {
        turned_1 = 0.0f;
    }
    (*layers_41).dispersion_0 = turned_1;
    if(!body_0)
    {
        turned_1 = 1.0f;
    }
    else
    {
        if(front_face_3)
        {
            turned_1 = glass_3.y;
        }
        else
        {
            turned_1 = 1.0f / glass_3.y;
        }
    }
    (*layers_41).bend_0 = turned_1;
    var _S419 : vec3<f32>;
    if(front_face_3)
    {
        _S419 = absorption_4.xyz;
    }
    else
    {
        _S419 = vec3<f32>(0.0f);
    }
    (*layers_41).absorption_0 = _S419;
    if(body_0)
    {
        turned_1 = 0.5f * abs(1.0f - 1.0f / (*layers_41).bend_0);
    }
    else
    {
        turned_1 = 1.0f;
    }
    var alpha_15 : f32 = roughness_30 * roughness_30 * turned_1;
    if((roughness_30 > 0.045000001788139343f))
    {
        body_0 = (alpha_15 > 9.9999997473787516e-05f);
    }
    else
    {
        body_0 = false;
    }
    if(body_0)
    {
        turned_1 = alpha_15;
    }
    else
    {
        turned_1 = 0.0f;
    }
    (*layers_41).through_alpha_0 = turned_1;
    return;
}

fn lay_film_0( layers_42 : ptr<function, SurfaceLayers_0>,  film_3 : vec4<f32>)
{
    (*layers_42).film_0 = film_3.x;
    (*layers_42).film_ior_0 = film_3.y;
    (*layers_42).film_thickness_0 = film_3.z;
    return;
}

fn shade_hit_1( ray_25 : TraceRay_0,  hit_9 : TraceHit_0,  cone_7 : RayCone_0) -> TracedSurface_0
{
    var s_25 : TraceSurface_0 = trace_surface_0(ray_25, hit_9, cone_7);
    var m_11 : TraceMaterial_0 = load_material_0(s_25.material_3);
    var base_6 : vec4<f32> = hit_texel_1(s_25, m_11, u32(0));
    var mr_1 : vec4<f32> = hit_texel_1(s_25, m_11, u32(1));
    var normal_15 : vec4<f32> = hit_texel_1(s_25, m_11, u32(2));
    var emission_1 : vec4<f32> = hit_texel_1(s_25, m_11, u32(3));
    var occlusion_3 : vec4<f32> = hit_texel_1(s_25, m_11, u32(4));
    var o_24 : TracedSurface_0;
    o_24.position_0 = s_25.position_3;
    var _S420 : vec3<f32>;
    if(s_25.front_face_0)
    {
        _S420 = s_25.geometric_normal_0;
    }
    else
    {
        _S420 = - s_25.geometric_normal_0;
    }
    o_24.face_normal_0 = _S420;
    o_24.normal_0 = apply_normal_map_0(s_25.normal_5, s_25.tangent_1, tangent_space_normal_0(normal_15.xyz, m_11.normal_scale_0), s_25.front_face_0);
    o_24.albedo_0 = m_11.base_color_0.xyz * base_6.xyz * s_25.color_1.xyz;
    o_24.emissive_0 = m_11.emissive_1 * emission_1.xyz;
    o_24.metallic_0 = material_metallic_0(m_11.metallic_1, mr_1.z);
    o_24.dielectric_0 = m_11.dielectric_1;
    o_24.roughness_0 = material_roughness_0(m_11.roughness_1, mr_1.y);
    o_24.occlusion_0 = material_occlusion_0(m_11.occlusion_strength_0, occlusion_3.x);
    var _S421 : f32;
    if(i32(((m_11.flags_1) & (u32(3)))) == i32(2))
    {
        _S421 = saturate(m_11.base_color_0.w * base_6.w * s_25.color_1.w);
    }
    else
    {
        _S421 = 1.0f;
    }
    o_24.coverage_0 = _S421;
    o_24.unlit_0 = (((m_11.flags_1) & (u32(8)))) != u32(0);
    var _S422 : SurfaceLayers_0 = material_layers_0(m_11.lobes_0, m_11.sheen_1, s_25.normal_5, s_25.tangent_1, s_25.front_face_0);
    lay_glass_0(&(_S422), m_11.glass_1, m_11.absorption_1, o_24.roughness_0, s_25.front_face_0);
    var _S423 : SurfaceLayers_0 = _S422;
    lay_film_0(&(_S423), m_11.film_1);
    o_24.layers_0 = _S423;
    o_24.emitter_density_0 = 0.0f;
    return o_24;
}

fn light_left_1( s_26 : TracedSurface_0,  light_8 : LightSample_0,  medium_5 : vec3<f32>) -> vec3<f32>
{
    var _S424 : vec3<f32>;
    var _S425 : bool;
    var _S426 : bool;
    var _S427 : u32;
    var glass_4 : TracedSurface_0;
    var ray_26 : TracedSegment_0;
    ray_26.origin_0 = ray_start_0(s_26, light_8.l_0);
    ray_26.tmin_0 = 0.0010000000474974513f;
    ray_26.direction_0 = light_8.l_0;
    ray_26.tmax_0 = min(light_8.distance_0, 10000.0f);
    ray_26.cone_0.width_0 = 0.0f;
    ray_26.cone_0.spread_0 = 0.0f;
    ray_26.blends_1 = light_8.blends_0;
    var _S428 : vec3<f32> = medium_along_0(s_26.layers_0, s_26.normal_0, light_8.l_0, medium_5);
    var _S429 : vec3<f32> = vec3<f32>(1.0f);
    var any_hit_3 : bool = true;
    var _S430 : vec3<f32> = _S428;
    var walked_1 : f32 = 0.0f;
    var crossed_1 : u32 = u32(0);
    var left_4 : vec3<f32> = _S429;
    loop
    {
        var _S431 : TracedSegment_0 = ray_26;
        loop
        {
            var ray_27 : TraceRay_0;
            ray_27.origin_1 = _S431.origin_0;
            ray_27.tmin_1 = _S431.tmin_0;
            ray_27.direction_1 = _S431.direction_0;
            ray_27.tmax_1 = _S431.tmax_0;
            ray_27.blends_2 = _S431.blends_1;
            var _S432 : TraceRay_0 = ray_27;
            var hit_10 : TraceHit_0 = trace_shadow_0(ray_27, any_hit_3);
            var _S433 : vec3<f32> = vec3<f32>(0.0f);
            _S424 = _S433;
            var _S434 : vec4<f32> = vec4<f32>(0.0f);
            var _S435 : vec2<f32> = vec2<f32>(0.0f);
            var s_27 : TracedSurface_0 = TracedSurface_x24init_0(_S433, _S433, _S433, _S433, _S433, 0.0f, _S434, 0.0f, 0.0f, 0.0f, false, SurfaceLayers_x24init_0(0.0f, 0.0f, _S433, _S435, _S433, 0.0f, 0.0f, 0.0f, _S433, _S435, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, _S433, _S433, 0.0f, 0.0f, 0.0f, _S434), 0.0f);
            if((hit_10.instance_0) == u32(4294967295))
            {
                _S427 = u32(0);
                glass_4 = s_27;
                break;
            }
            var m_12 : TraceMaterial_0 = load_material_0(((tracerTriangles_0[hit_10.triangle_0].w) & (u32(16777215))));
            if(((m_12.glass_1.x) <= 0.0f))
            {
                _S425 = true;
            }
            else
            {
                _S425 = i32(((m_12.flags_1) & (u32(3)))) == i32(2);
            }
            if(_S425)
            {
                _S426 = true;
            }
            else
            {
                _S426 = (((m_12.flags_1) & (u32(8)))) != u32(0);
            }
            if(_S426)
            {
                _S427 = u32(1);
                glass_4 = s_27;
                break;
            }
            if(!any_hit_3)
            {
                glass_4 = shade_hit_1(_S432, hit_10, _S431.cone_0);
            }
            else
            {
                glass_4 = s_27;
            }
            _S427 = u32(2);
            break;
        }
        if(_S427 == u32(0))
        {
            break;
        }
        if(_S427 == u32(1))
        {
            _S425 = true;
        }
        else
        {
            _S425 = (light_8.panes_0) == u32(0);
        }
        if(_S425)
        {
            return _S424;
        }
        if(any_hit_3)
        {
            any_hit_3 = false;
            continue;
        }
        if(crossed_1 == (light_8.panes_0))
        {
            _S426 = true;
        }
        else
        {
            _S426 = !passes_glass_0(glass_4.layers_0, light_8.glass_0);
        }
        if(_S426)
        {
            return _S424;
        }
        var t_16 : f32 = distance(ray_26.origin_0, glass_4.position_0);
        var left_5 : vec3<f32> = left_4 * (straight_share_0(glass_4, light_8.l_0) * body_left_0(_S430, t_16 - walked_1));
        var _S436 : vec3<f32> = medium_along_0(glass_4.layers_0, glass_4.face_normal_0, light_8.l_0, _S430);
        ray_26.tmin_0 = behind_blend_0(t_16);
        var _S437 : u32 = crossed_1 + u32(1);
        _S430 = _S436;
        walked_1 = t_16;
        crossed_1 = _S437;
        left_4 = left_5;
    }
    if(((light_8.distance_0) < 10000.0f))
    {
        _S430 = left_4 * body_left_0(_S430, light_8.distance_0 - walked_1);
    }
    else
    {
        _S430 = left_4;
    }
    return _S430;
}

fn shadowed_1( s_28 : TracedSurface_0,  light_9 : LightSample_0,  medium_6 : vec3<f32>) -> vec3<f32>
{
    var _S438 : vec3<f32>;
    if((any((((light_9.radiance_0) > vec3<f32>(0.0f))))))
    {
        _S438 = light_9.radiance_0 * light_left_1(s_28, light_9, medium_6);
    }
    else
    {
        _S438 = vec3<f32>(0.0f);
    }
    return _S438;
}

fn TracerScene_emitter_surface_1( segment_1 : TracedSegment_0,  drawn_2 : EmitterPoint_0) -> TracedSurface_0
{
    var hit_11 : TraceHit_0;
    hit_11.t_0 = segment_1.tmax_0;
    hit_11.instance_0 = drawn_2.instance_6;
    hit_11.triangle_0 = drawn_2.triangle_6;
    hit_11.barycentrics_0 = drawn_2.barycentrics_3;
    var ray_28 : TraceRay_0;
    ray_28.origin_1 = segment_1.origin_0;
    ray_28.tmin_1 = segment_1.tmin_0;
    ray_28.direction_1 = segment_1.direction_0;
    ray_28.tmax_1 = segment_1.tmax_0;
    ray_28.blends_2 = segment_1.blends_1;
    var s_29 : TracedSurface_0 = shade_hit_1(ray_28, hit_11, segment_1.cone_0);
    if(alpha_lets_through_0(BvhCandidate_x24init_0(drawn_2.instance_6, drawn_2.triangle_6, drawn_2.barycentrics_3, ((dot(drawn_2.normal_3, segment_1.direction_0)) < 0.0f) != ((((load_instance_0(drawn_2.instance_6).flags_0) & (u32(1)))) != u32(0))), segment_1.blends_1))
    {
        s_29.emissive_0 = vec3<f32>(0.0f);
    }
    return s_29;
}

fn emitter_light_sample_1( s_30 : TracedSurface_0,  arrived_2 : TracedSegment_0,  energy_24 : vec2<f32>,  rng_14 : ptr<function, PathRng_0>) -> LightSample_0
{
    var o_25 : LightSample_0;
    o_25.radiance_0 = vec3<f32>(0.0f);
    o_25.l_0 = vec3<f32>(0.0f, 1.0f, 0.0f);
    o_25.distance_0 = 0.0f;
    o_25.blends_0 = u32(0);
    o_25.glass_0 = u32(1);
    o_25.panes_0 = u32(8);
    var o_26 : LightSample_0 = o_25;
    if((TracerScene_emitter_instances_1()) == u32(0))
    {
        return o_26;
    }
    var which_3 : vec2<f32> = rng_next_pair_0(&((*rng_14)));
    var part_3 : vec2<f32> = rng_next_pair_0(&((*rng_14)));
    var _S439 : vec2<f32> = rng_next_pair_0(&((*rng_14)));
    var _S440 : EmitterPoint_0 = draw_emitter_1(which_3, part_3, _S439);
    var ray_29 : TracedSegment_0;
    var _S441 : vec3<f32> = ray_start_0(s_30, _S440.position_2 - s_30.position_0);
    ray_29.origin_0 = _S441;
    ray_29.tmin_0 = 0.0010000000474974513f;
    var _S442 : f32 = distance(_S440.position_2, _S441);
    ray_29.tmax_0 = _S442;
    var _S443 : bool;
    if((_S442 <= 0.0010000000474974513f))
    {
        _S443 = true;
    }
    else
    {
        _S443 = ((ray_29.tmax_0) >= 10000.0f);
    }
    if(_S443)
    {
        return o_26;
    }
    var bounce_6 : Bounce_0 = layered_towards_0(_S440.position_2 - ray_29.origin_0, s_30.normal_0, s_30.face_normal_0, - arrived_2.direction_0, s_30.albedo_0, s_30.metallic_0, s_30.roughness_0, hit_reflectance_0(s_30), energy_24, s_30.layers_0);
    ray_29.direction_0 = bounce_6.direction_9;
    ray_29.cone_0 = bounced_cone_0(arrived_2.cone_0, distance(arrived_2.origin_0, s_30.position_0), bounce_6.pdf_1);
    var _S444 : u32 = blend_choice_0((*rng_14), u32(2));
    ray_29.blends_1 = _S444;
    o_26.blends_0 = _S444;
    o_26.glass_0 = u32(0);
    o_26.l_0 = bounce_6.direction_9;
    o_26.distance_0 = ray_29.tmax_0 * 0.99989998340606689f;
    var pdf_9 : f32 = emitter_pdf_0(_S440.density_0, _S440.normal_3, bounce_6.direction_9, ray_29.tmax_0);
    if(((bounce_6.pdf_1) <= 0.0f))
    {
        _S443 = true;
    }
    else
    {
        _S443 = (pdf_9 <= 0.0f);
    }
    if(_S443)
    {
        return o_26;
    }
    o_26.radiance_0 = bounce_6.weight_0 * vec3<f32>((bounce_6.pdf_1 / pdf_9 * power_heuristic_0(pdf_9, bounce_6.pdf_1))) * emission_towards_0(TracerScene_emitter_surface_1(ray_29, _S440), - o_26.l_0);
    return o_26;
}

fn sky_light_sample_1( s_31 : TracedSurface_0,  v_39 : vec3<f32>,  energy_25 : vec2<f32>,  rng_15 : ptr<function, PathRng_0>) -> LightSample_0
{
    var o_27 : LightSample_0;
    o_27.radiance_0 = vec3<f32>(0.0f);
    o_27.l_0 = vec3<f32>(0.0f, 1.0f, 0.0f);
    o_27.distance_0 = 0.0f;
    o_27.blends_0 = u32(0);
    o_27.glass_0 = u32(1);
    o_27.panes_0 = u32(8);
    var o_28 : LightSample_0 = o_27;
    if(u32(traceFrame_0.sky_turn_0.z) == u32(0))
    {
        return o_28;
    }
    var pick_3 : vec2<f32> = rng_next_pair_0(&((*rng_15)));
    var _S445 : vec2<f32> = rng_next_pair_0(&((*rng_15)));
    var _S446 : SkyDraw_0 = draw_sky_1(pick_3, _S445);
    var bounce_7 : Bounce_0 = layered_towards_0(_S446.direction_8, s_31.normal_0, s_31.face_normal_0, v_39, s_31.albedo_0, s_31.metallic_0, s_31.roughness_0, hit_reflectance_0(s_31), energy_25, s_31.layers_0);
    o_28.l_0 = bounce_7.direction_9;
    o_28.distance_0 = 10000.0f;
    o_28.blends_0 = blend_choice_0((*rng_15), u32(1));
    o_28.glass_0 = u32(0);
    var _S447 : bool;
    if(((bounce_7.pdf_1) <= 0.0f))
    {
        _S447 = true;
    }
    else
    {
        _S447 = ((_S446.pdf_0) <= 0.0f);
    }
    if(_S447)
    {
        return o_28;
    }
    var _S448 : vec3<f32> = bounce_7.weight_0 * vec3<f32>((bounce_7.pdf_1 / _S446.pdf_0 * power_heuristic_0(_S446.pdf_0, bounce_7.pdf_1)));
    var _S449 : vec3<f32> = o_28.l_0;
    var baked_2 : vec3<f32> = (textureSampleLevel((tracerPrefiltered_0), (tracerIblSampler_0), (turn_about_up_0(_S449, traceFrame_0.sky_turn_0.x)), (0.0f))).xyz + traceFrame_0.sky_ground_0.xyz * vec3<f32>(share_below_horizon_0(_S449.y, 0.0f));
    var sky_5 : vec3<f32>;
    if((traceFrame_0.lights_0.y) != u32(0))
    {
        sky_5 = baked_2;
    }
    else
    {
        sky_5 = sky_gradient_0(_S449);
    }
    if(((traceFrame_0.cloud_shadow_gate_0.x) >= 0.5f))
    {
        var scene_5 : CloudParams_0;
        scene_5.cloudMeshScale_0 = traceFrame_0.cloud_params_0.cloudMeshScale_0;
        scene_5.cloudMeshOffset_0 = traceFrame_0.cloud_params_0.cloudMeshOffset_0;
        scene_5.cloudParameters_0 = traceFrame_0.cloud_params_0.cloudParameters_0;
        scene_5.cloudLightMarch_0 = traceFrame_0.cloud_params_0.cloudLightMarch_0;
        sky_5 = sky_5 * vec3<f32>(cloud_sky_transmittance_0(clouds_from_0(scene_5), traceFrame_0.light_dir_0.xyz, s_31.position_0, _S449));
    }
    var _S450 : vec3<f32> = sky_5 * vec3<f32>(traceFrame_0.light_radiance_0.w);
    o_28.radiance_0 = _S448 * _S450;
    return o_28;
}

fn picked_punctual_sample_1( s_32 : TracedSurface_0,  v_40 : vec3<f32>,  energy_26 : vec2<f32>,  rng_16 : ptr<function, PathRng_0>) -> LightSample_0
{
    const _S451 : vec3<f32> = vec3<f32>(0.2125999927520752f, 0.71520000696182251f, 0.072200000286102295f);
    var o_29 : LightSample_0;
    o_29.radiance_0 = vec3<f32>(0.0f);
    o_29.l_0 = vec3<f32>(0.0f, 1.0f, 0.0f);
    o_29.distance_0 = 0.0f;
    o_29.blends_0 = u32(0);
    o_29.glass_0 = u32(1);
    o_29.panes_0 = u32(8);
    var picked_1 : LightSample_0 = o_29;
    var _S452 : u32 = traceFrame_0.lights_0.x;
    if(_S452 == u32(0))
    {
        return picked_1;
    }
    var _S453 : u32 = min(_S452, u32(16));
    var _S454 : vec2<f32> = rng_next_pair_0(&((*rng_16)));
    var u_20 : vec2<f32> = _S454;
    var chosen_2 : f32 = 1.0f;
    var i_5 : u32 = u32(0);
    var total_2 : f32 = 0.0f;
    loop
    {
        if((i_5 < _S453))
        {
        }
        else
        {
            break;
        }
        var first_6 : u32 = i_5 * _S452 / _S453;
        var _S455 : u32 = i_5 + u32(1);
        var _S456 : u32 = _S455 * _S452 / _S453;
        var stretch_5 : u32 = _S456 - first_6;
        var _S457 : u32 = (first_6 + drawn_index_0(u_20.y, stretch_5)) * u32(4);
        var light_10 : LightSample_0 = punctual_sample_0(s_32, v_40, energy_26, unpack_punctual_light_0(tracerLights_0[_S457], tracerLights_0[_S457 + u32(1)], tracerLights_0[_S457 + u32(2)], tracerLights_0[_S457 + u32(3)]));
        var _S458 : vec3<f32> = light_10.radiance_0 * vec3<f32>(f32(stretch_5));
        light_10.radiance_0 = _S458;
        var weight_2 : f32 = dot(_S458, _S451);
        if((weight_2 <= 0.0f))
        {
            i_5 = _S455;
            continue;
        }
        var total_3 : f32 = total_2 + weight_2;
        var share_6 : f32 = weight_2 / total_3;
        var chosen_3 : f32;
        if(((u_20.x) <= share_6))
        {
            picked_1 = light_10;
            u_20[i32(0)] = u_20[i32(0)] / share_6;
            chosen_3 = weight_2;
        }
        else
        {
            u_20[i32(0)] = (u_20.x - share_6) / (1.0f - share_6);
            chosen_3 = chosen_2;
        }
        chosen_2 = chosen_3;
        total_2 = total_3;
        i_5 = _S455;
    }
    picked_1.radiance_0 = picked_1.radiance_0 * vec3<f32>((total_2 / chosen_2));
    return picked_1;
}

fn sky_table_pdf_1( dir_18 : vec3<f32>) -> f32
{
    var _S459 : u32 = u32(traceFrame_0.sky_turn_0.z);
    if(_S459 == u32(0))
    {
        return 0.0f;
    }
    var place_5 : CubePlace_0 = cube_place_0(turn_about_up_0(dir_18, traceFrame_0.sky_turn_0.x));
    var _S460 : vec2<u32> = min(vec2<u32>(place_5.uv_6 * vec2<f32>(f32(_S459))), vec2<u32>((_S459 - u32(1))));
    var _S461 : u32 = (place_5.face_2 * _S459 + _S460.y) * _S459 + _S460.x;
    var _S462 : u32 = u32(traceFrame_0.sky_turn_0.z);
    var _S463 : u32 = _S461 % _S462;
    var _S464 : i32 = i32(_S463);
    var _S465 : u32 = _S461 / _S462;
    var _S466 : vec3<i32> = vec3<i32>(_S464, i32(_S465), i32(0));
    return sky_cell_density_0((textureLoad((tracerSkyTable_0), ((_S466)).xy, ((_S466)).z)).z, place_5.uv_6);
}

fn drawn_sun_direction_1( rng_17 : ptr<function, PathRng_0>) -> vec3<f32>
{
    var _S467 : vec3<f32> = traceFrame_0.light_dir_0.xyz;
    var _S468 : f32 = traceFrame_0.sky_turn_0.y;
    var l_24 : vec3<f32>;
    if((_S468 > 0.0f))
    {
        var _S469 : vec2<f32> = rng_next_pair_0(&((*rng_17)));
        l_24 = sun_disk_direction_0(_S467, _S468, unit_disk_point_0(_S469));
    }
    else
    {
        l_24 = _S467;
    }
    return l_24;
}

fn TracerScene_sun_radiance_1() -> vec3<f32>
{
    return traceFrame_0.light_radiance_0.xyz;
}

fn sun_light_sample_1( s_33 : TracedSurface_0,  v_41 : vec3<f32>,  energy_27 : vec2<f32>,  l_25 : vec3<f32>) -> LightSample_0
{
    var _S470 : f32;
    var _S471 : vec3<f32> = TracerScene_sun_radiance_1();
    loop
    {
        if(((traceFrame_0.cloud_shadow_gate_0.x) < 0.5f))
        {
            _S470 = 1.0f;
            break;
        }
        var scene_6 : CloudParams_0;
        scene_6.cloudMeshScale_0 = traceFrame_0.cloud_params_0.cloudMeshScale_0;
        scene_6.cloudMeshOffset_0 = traceFrame_0.cloud_params_0.cloudMeshOffset_0;
        scene_6.cloudParameters_0 = traceFrame_0.cloud_params_0.cloudParameters_0;
        scene_6.cloudLightMarch_0 = traceFrame_0.cloud_params_0.cloudLightMarch_0;
        _S470 = cloud_sun_transmittance_0(clouds_from_0(scene_6), traceFrame_0.light_dir_0.xyz, s_33.position_0);
        break;
    }
    return sun_sample_0(s_33, v_41, energy_27, l_25, _S471 * vec3<f32>(_S470));
}

fn next_event_1( s_34 : TracedSurface_0,  takes_light_1 : bool,  bounces_1 : u32,  arrived_3 : TracedSegment_0,  energy_28 : vec2<f32>,  throughput_4 : vec3<f32>,  medium_7 : vec3<f32>,  fog_11 : PathFog_0,  rng_18 : ptr<function, PathRng_0>) -> vec3<f32>
{
    var v_42 : vec3<f32> = - arrived_3.direction_0;
    if(((traceFrame_0.furnace_0.w) > 0.5f))
    {
        return vec3<f32>(0.0f);
    }
    var o_30 : LightSample_0;
    var _S472 : vec3<f32> = vec3<f32>(0.0f);
    o_30.radiance_0 = _S472;
    o_30.l_0 = vec3<f32>(0.0f, 1.0f, 0.0f);
    o_30.distance_0 = 0.0f;
    o_30.blends_0 = u32(0);
    o_30.glass_0 = u32(1);
    o_30.panes_0 = u32(8);
    var lights_2 : array<LightSample_0, i32(5)>;
    lights_2[i32(0)] = o_30;
    lights_2[i32(1)] = o_30;
    lights_2[i32(2)] = o_30;
    lights_2[i32(3)] = o_30;
    lights_2[i32(4)] = fog_11.sun_1;
    if(takes_light_1)
    {
        var _S473 : vec3<f32> = drawn_sun_direction_1(&((*rng_18)));
        lights_2[i32(0)] = sun_light_sample_1(s_34, v_42, energy_28, _S473);
        var _S474 : LightSample_0 = picked_punctual_sample_1(s_34, v_42, energy_28, &((*rng_18)));
        lights_2[i32(1)] = _S474;
        if((bounces_1 > u32(0)))
        {
            var _S475 : LightSample_0 = sky_light_sample_1(s_34, v_42, energy_28, &((*rng_18)));
            lights_2[i32(2)] = _S475;
            var _S476 : LightSample_0 = emitter_light_sample_1(s_34, arrived_3, energy_28, &((*rng_18)));
            lights_2[i32(3)] = _S476;
            var _S477 : u32 = min(bounces_1 - u32(1), u32(8));
            lights_2[i32(2)].panes_0 = _S477;
            lights_2[i32(3)].panes_0 = _S477;
        }
        lights_2[i32(0)].radiance_0 = lights_2[i32(0)].radiance_0 * throughput_4;
        lights_2[i32(1)].radiance_0 = lights_2[i32(1)].radiance_0 * throughput_4;
        lights_2[i32(2)].radiance_0 = lights_2[i32(2)].radiance_0 * throughput_4;
        lights_2[i32(3)].radiance_0 = lights_2[i32(3)].radiance_0 * throughput_4;
    }
    var i_6 : u32 = u32(0);
    var lit_2 : vec3<f32> = _S472;
    loop
    {
        if((i_6 < u32(5)))
        {
        }
        else
        {
            break;
        }
        var _S478 : bool = i_6 == u32(4);
        var from_2 : TracedSurface_0;
        if(_S478)
        {
            from_2 = fog_11.point_0;
        }
        else
        {
            from_2 = s_34;
        }
        var _S479 : LightSample_0 = lights_2[i_6];
        var _S480 : vec3<f32>;
        if(_S478)
        {
            _S480 = _S472;
        }
        else
        {
            _S480 = medium_7;
        }
        var lit_3 : vec3<f32> = lit_2 + shadowed_1(from_2, _S479, _S480);
        i_6 = i_6 + u32(1);
        lit_2 = lit_3;
    }
    return lit_2;
}

fn path_miss_1( origin_10 : vec3<f32>,  dir_19 : vec3<f32>,  bounce_8 : u32,  pdf_10 : f32) -> vec3<f32>
{
    var sky_6 : vec3<f32>;
    if(((traceFrame_0.furnace_0.w) > 0.5f))
    {
        sky_6 = vec3<f32>(traceFrame_0.furnace_0.x);
    }
    else
    {
        if(bounce_8 == u32(0))
        {
            var mode_5 : f32 = f32(traceFrame_0.lights_0.w);
            var sun_8 : vec3<f32> = traceFrame_0.light_dir_0.xyz;
            if(sky_is_computed_0(mode_5))
            {
                sky_6 = computed_sky_0(dir_19, sun_8, traceFrame_0.light_radiance_0.xyz, traceFrame_0.sky_turn_0.y);
            }
            else
            {
                sky_6 = (textureSampleLevel((tracerSkybox_0), (tracerIblSampler_0), (turn_about_up_0(dir_19, traceFrame_0.sky_turn_0.x)), (0.0f))).xyz;
            }
            var _S481 : vec3<f32> = drawn_sky_0(mode_5, sky_6, dir_19, sun_8, traceFrame_0.light_dir_0.w);
            sky_6 = _S481;
        }
        else
        {
            var baked_3 : vec3<f32> = (textureSampleLevel((tracerPrefiltered_0), (tracerIblSampler_0), (turn_about_up_0(dir_19, traceFrame_0.sky_turn_0.x)), (0.0f))).xyz + traceFrame_0.sky_ground_0.xyz * vec3<f32>(share_below_horizon_0(dir_19.y, 0.0f));
            if((traceFrame_0.lights_0.y) != u32(0))
            {
                sky_6 = baked_3;
            }
            else
            {
                sky_6 = sky_gradient_0(dir_19);
            }
            if(((traceFrame_0.cloud_shadow_gate_0.x) >= 0.5f))
            {
                var scene_7 : CloudParams_0;
                scene_7.cloudMeshScale_0 = traceFrame_0.cloud_params_0.cloudMeshScale_0;
                scene_7.cloudMeshOffset_0 = traceFrame_0.cloud_params_0.cloudMeshOffset_0;
                scene_7.cloudParameters_0 = traceFrame_0.cloud_params_0.cloudParameters_0;
                scene_7.cloudLightMarch_0 = traceFrame_0.cloud_params_0.cloudLightMarch_0;
                sky_6 = sky_6 * vec3<f32>(cloud_sky_transmittance_0(clouds_from_0(scene_7), traceFrame_0.light_dir_0.xyz, origin_10, dir_19));
            }
            var _S482 : vec3<f32> = sky_6 * vec3<f32>(traceFrame_0.light_radiance_0.w);
            var _S483 : f32 = sky_table_pdf_1(dir_19);
            sky_6 = _S482 * vec3<f32>(power_heuristic_0(pdf_10, _S483));
        }
    }
    return sky_6;
}

fn TracerScene_fog_1() -> Fog_0
{
    return fog_unpack_0();
}

fn path_fog_1( dir_20 : vec3<f32>,  hit_12 : bool,  position_14 : vec3<f32>,  rng_19 : ptr<function, PathRng_0>) -> PathFog_0
{
    var o_31 : PathFog_0 = no_path_fog_0();
    var _S484 : Fog_0 = TracerScene_fog_1();
    if(((traceFrame_0.furnace_0.w) > 0.5f))
    {
        return o_31;
    }
    var distance_8 : f32;
    if(hit_12)
    {
        distance_8 = dot(position_14 - _S484.eye_1, dir_20);
    }
    else
    {
        distance_8 = fog_sky_distance_0(_S484);
    }
    var _S485 : bool;
    if(hit_12)
    {
        _S485 = ((_S484.far_takes_1.x) > 0.0f);
    }
    else
    {
        _S485 = false;
    }
    if(_S485)
    {
        var _S486 : vec3<f32> = far_air_left_0(_S484, distance_8);
        o_31.left_2 = _S486;
        o_31.sky_2 = far_air_light_0(_S484, dir_20) * (vec3<f32>(1.0f) - _S486);
    }
    if(((_S484.density_2) <= 0.0f))
    {
        return o_31;
    }
    var _S487 : f32 = dir_20.y;
    var left_6 : f32 = exp(- fog_optical_depth_0(_S484, _S487, distance_8));
    var _S488 : vec3<f32> = vec3<f32>(left_6);
    o_31.left_2 = o_31.left_2 * _S488;
    var _S489 : f32 = 1.0f - left_6;
    o_31.sky_2 = o_31.sky_2 * _S488 + _S484.sky_4 * vec3<f32>(_S489);
    var _S490 : f32 = rng_next_0(&((*rng_19)));
    var _S491 : vec3<f32> = _S484.eye_1 + dir_20 * vec3<f32>(fog_drawn_distance_0(_S484, _S487, distance_8, _S490));
    o_31.point_0.position_0 = _S491;
    var _S492 : vec3<f32> = drawn_sun_direction_1(&((*rng_19)));
    o_31.sun_1.l_0 = _S492;
    o_31.sun_1.distance_0 = 10000.0f;
    var _S493 : vec3<f32> = fog_glow_0(_S484, dir_20);
    loop
    {
        if(((traceFrame_0.cloud_shadow_gate_0.x) < 0.5f))
        {
            distance_8 = 1.0f;
            break;
        }
        var scene_8 : CloudParams_0;
        scene_8.cloudMeshScale_0 = traceFrame_0.cloud_params_0.cloudMeshScale_0;
        scene_8.cloudMeshOffset_0 = traceFrame_0.cloud_params_0.cloudMeshOffset_0;
        scene_8.cloudParameters_0 = traceFrame_0.cloud_params_0.cloudParameters_0;
        scene_8.cloudLightMarch_0 = traceFrame_0.cloud_params_0.cloudLightMarch_0;
        distance_8 = cloud_sun_transmittance_0(clouds_from_0(scene_8), traceFrame_0.light_dir_0.xyz, _S491);
        break;
    }
    o_31.sun_1.radiance_0 = _S493 * vec3<f32>((_S489 * distance_8));
    return o_31;
}

fn furnace_surface_1( s_35 : TracedSurface_0) -> TracedSurface_0
{
    var _S494 : TracedSurface_0 = s_35;
    var _S495 : vec2<f32> = traceFrame_0.furnace_0.yz;
    _S494.albedo_0 = vec3<f32>(1.0f);
    _S494.emissive_0 = vec3<f32>(0.0f);
    _S494.unlit_0 = false;
    _S494.layers_0 = no_layers_0();
    _S494.metallic_0 = _S495.x;
    _S494.roughness_0 = clamp(_S495.y, 0.045000001788139343f, 1.0f);
    return _S494;
}

fn emitter_density_3( instance_11 : u32,  triangle_11 : u32) -> f32
{
    if((TracerScene_emitter_instances_1()) == u32(0))
    {
        return 0.0f;
    }
    var _S496 : EmitterCell_0 = TracerScene_emitter_instance_1(instance_11);
    if(((_S496.chance_0) <= 0.0f))
    {
        return 0.0f;
    }
    var _S497 : u32 = _S496.item_0 + u32(1);
    var count_4 : u32 = TracerScene_emitter_triangle_1(_S496.item_0).item_0;
    var low_2 : u32 = _S497;
    loop
    {
        if((count_4 > u32(1)))
        {
        }
        else
        {
            break;
        }
        var ahead_3 : u32 = count_4 / u32(2);
        var _S498 : u32 = low_2 + ahead_3;
        if(((TracerScene_emitter_triangle_1(_S498).item_0) <= triangle_11))
        {
            low_2 = _S498;
        }
        count_4 = count_4 - ahead_3;
    }
    var _S499 : EmitterCell_0 = TracerScene_emitter_triangle_1(low_2);
    if((_S499.item_0) != triangle_11)
    {
        return 0.0f;
    }
    return density_over_0(_S496.chance_0 * _S499.chance_0, emitter_span_0(TracerScene_emitter_corners_1(instance_11, triangle_11)));
}

fn trace_path_1( camera_2 : TracedSegment_0,  max_bounces_1 : u32,  rng_20 : ptr<function, PathRng_0>,  depth_3 : ptr<function, PathDepth_0>) -> vec3<f32>
{
    var probing_2 : bool = (*depth_3).wanted_0;
    var ray_30 : TracedSegment_0;
    var _S500 : TracedSegment_0;
    if((*depth_3).wanted_0)
    {
        _S500 = (*depth_3).ray_14;
    }
    else
    {
        _S500 = camera_2;
    }
    ray_30 = _S500;
    var _S501 : vec3<f32> = vec3<f32>(1.0f);
    var throughput_5 : vec3<f32> = _S501;
    var _S502 : vec3<f32> = vec3<f32>(0.0f);
    var probing_3 : bool = probing_2;
    var medium_8 : vec3<f32> = _S502;
    var bounced_from_1 : vec3<f32> = ray_30.origin_0;
    var bounce_pdf_1 : f32 = 9.99999995904e+11f;
    var looking_1 : bool = true;
    var panes_2 : u32 = u32(0);
    var bounce_9 : u32 = u32(0);
    var radiance_12 : vec3<f32> = _S502;
    loop
    {
        var _S503 : bool;
        if(probing_3)
        {
            _S503 = true;
        }
        else
        {
            _S503 = (bounce_9 < max_bounces_1);
        }
        if(_S503)
        {
        }
        else
        {
            break;
        }
        var _S504 : bool = !probing_3;
        var _S505 : bool;
        if(_S504)
        {
            var _S506 : bool = russian_roulette_survives_0(bounce_9, &(throughput_5), &((*rng_20)));
            _S505 = !_S506;
        }
        else
        {
            _S505 = false;
        }
        if(_S505)
        {
            break;
        }
        if(_S504)
        {
            ray_30.blends_1 = blend_choice_0((*rng_20), u32(0));
        }
        var s_36 : TracedSurface_0;
        var _S507 : TracedSegment_0 = ray_30;
        var ray_31 : TraceRay_0;
        ray_31.origin_1 = _S507.origin_0;
        ray_31.tmin_1 = _S507.tmin_0;
        ray_31.direction_1 = _S507.direction_0;
        ray_31.tmax_1 = _S507.tmax_0;
        ray_31.blends_2 = _S507.blends_1;
        var _S508 : TraceRay_0 = ray_31;
        var hit_13 : TraceHit_0 = trace_closest_0(ray_31);
        var found_1 : bool = (hit_13.instance_0) != u32(4294967295);
        var _S509 : TracedSurface_0;
        if(found_1)
        {
            _S509 = shade_hit_1(_S508, hit_13, _S507.cone_0);
        }
        else
        {
            var _S510 : vec4<f32> = vec4<f32>(0.0f);
            var _S511 : vec2<f32> = vec2<f32>(0.0f);
            _S509 = TracedSurface_x24init_0(_S502, _S502, _S502, _S502, _S502, 0.0f, _S510, 0.0f, 0.0f, 0.0f, false, SurfaceLayers_x24init_0(0.0f, 0.0f, _S502, _S511, _S502, 0.0f, 0.0f, 0.0f, _S502, _S511, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, _S502, _S502, 0.0f, 0.0f, 0.0f, _S510), 0.0f);
        }
        s_36 = _S509;
        if((any((((s_36.emissive_0) > vec3<f32>(0.0f))))))
        {
            s_36.emitter_density_0 = emitter_density_3(hit_13.instance_0, hit_13.triangle_0);
        }
        var _S512 : bool;
        if(probing_3)
        {
            _S512 = found_1;
        }
        else
        {
            _S512 = false;
        }
        var _S513 : bool;
        if(_S512)
        {
            _S513 = ((s_36.layers_0.transmission_0) > 0.0f);
        }
        else
        {
            _S513 = false;
        }
        if(_S513)
        {
            ray_30.tmin_0 = behind_blend_0(distance(ray_30.origin_0, s_36.position_0));
            continue;
        }
        if(probing_3)
        {
            (*depth_3).hit_7 = found_1;
            (*depth_3).position_12 = s_36.position_0;
            ray_30 = camera_2;
            probing_3 = false;
            continue;
        }
        if(((traceFrame_0.furnace_0.w) > 0.5f))
        {
            s_36 = furnace_surface_1(s_36);
        }
        var _S514 : PathFog_0 = no_path_fog_0();
        var _S515 : bool = bounce_9 == u32(0);
        var fog_12 : PathFog_0;
        if(_S515)
        {
            var _S516 : PathFog_0 = path_fog_1(ray_30.direction_0, found_1, s_36.position_0, &((*rng_20)));
            fog_12 = _S516;
        }
        else
        {
            fog_12 = _S514;
        }
        var radiance_13 : vec3<f32> = radiance_12 + fog_12.sky_2;
        var _S517 : PathFog_0 = fog_12;
        throughput_5 = throughput_5 * fog_12.left_2;
        if(found_1)
        {
            throughput_5 = throughput_5 * body_left_0(medium_8, distance(ray_30.origin_0, s_36.position_0));
        }
        var _S518 : bool = !found_1;
        var ends_1 : bool;
        if(_S518)
        {
            ends_1 = true;
        }
        else
        {
            ends_1 = s_36.unlit_0;
        }
        var v_43 : vec3<f32> = - ray_30.direction_0;
        s_36.normal_0 = facing_normal_0(s_36, v_43);
        var layers_43 : SurfaceLayers_0 = s_36.layers_0;
        var _S519 : bool = !ends_1;
        var _S520 : bool;
        if(_S519)
        {
            _S520 = ((layers_43.dispersion_0) > 0.0f);
        }
        else
        {
            _S520 = false;
        }
        if(_S520)
        {
            var _S521 : f32 = rng_next_0(&((*rng_20)));
            var color_3 : u32 = drawn_color_0(throughput_5, _S521);
            take_color_0(&(layers_43), color_3);
            throughput_5 = only_color_0(color_3) * vec3<f32>((throughput_5.x + throughput_5.y + throughput_5.z));
        }
        var energy_29 : vec2<f32> = layers_toward_0(&(layers_43), s_36.normal_0, v_43, s_36.roughness_0);
        film_toward_0(&(layers_43), surface_reflectance_0(s_36.albedo_0, s_36.metallic_0, s_36.dielectric_0), s_36.normal_0, v_43);
        s_36.layers_0 = layers_43;
        var share_7 : f32 = emission_share_0(s_36, bounced_from_1, ray_30.direction_0, bounce_9, bounce_pdf_1);
        var _S522 : vec3<f32>;
        if(s_36.unlit_0)
        {
            _S522 = s_36.albedo_0;
        }
        else
        {
            _S522 = s_36.emissive_0 * vec3<f32>((coat_transmission_0(layers_43) * share_7));
        }
        s_36.dielectric_0 = dielectric_seen_0(s_36.dielectric_0, layers_43, s_36.normal_0);
        var own_1 : vec3<f32>;
        if(_S518)
        {
            var _S523 : vec3<f32> = ray_30.direction_0;
            var _S524 : u32;
            if(looking_1)
            {
                _S524 = u32(0);
            }
            else
            {
                _S524 = bounce_9;
            }
            var _S525 : vec3<f32> = path_miss_1(bounced_from_1, _S523, _S524, bounce_pdf_1);
            own_1 = _S525;
        }
        else
        {
            own_1 = _S522;
        }
        var _S526 : bool;
        var shared_1 : bool;
        if(_S515)
        {
            if(found_1)
            {
                _S526 = (*depth_3).hit_7;
            }
            else
            {
                _S526 = false;
            }
            if(_S526)
            {
                shared_1 = denoise_on_plane_0((*depth_3).position_12, s_36.position_0, s_36.face_normal_0, distance((*depth_3).position_12, ray_30.origin_0));
            }
            else
            {
                shared_1 = false;
            }
            var _S527 : vec3<f32>;
            if(shared_1)
            {
                _S527 = s_36.normal_0;
            }
            else
            {
                _S527 = _S502;
            }
            (*depth_3).normal_12 = _S527;
            var mirrored_6 : vec3<f32> = layered_albedo_0(hit_reflectance_0(s_36).xyz, layers_43);
            var scattered_1 : vec3<f32> = s_36.albedo_0 * vec3<f32>(layers_transmission_0(layers_43));
            var _S528 : vec3<f32>;
            if(ends_1)
            {
                _S528 = _S501;
            }
            else
            {
                _S528 = denoise_albedo_0(scattered_1, s_36.metallic_0, mirrored_6, _S517.left_2);
            }
            (*depth_3).albedo_16 = _S528;
        }
        var _S529 : vec3<f32> = throughput_5 * own_1;
        var _S530 : vec3<f32> = next_event_1(s_36, _S519, max_bounces_1 - bounce_9 - u32(1), ray_30, energy_29, throughput_5, medium_8, fog_12, &((*rng_20)));
        var radiance_14 : vec3<f32> = radiance_13 + (_S529 + _S530);
        if(ends_1)
        {
            radiance_12 = radiance_14;
            break;
        }
        var next_2 : Bounce_0 = layered_bounce_0(s_36.normal_0, s_36.face_normal_0, v_43, s_36.albedo_0, s_36.metallic_0, s_36.roughness_0, hit_reflectance_0(s_36), energy_29, layers_43, &((*rng_20)));
        if((all(((next_2.weight_0) == _S502))))
        {
            radiance_12 = radiance_14;
            break;
        }
        throughput_5 = throughput_5 * next_2.weight_0;
        var through_4 : bool = goes_through_0(layers_43, s_36.normal_0, next_2.direction_9);
        var _S531 : vec3<f32> = medium_along_0(layers_43, s_36.normal_0, next_2.direction_9, medium_8);
        if(looking_1)
        {
            _S526 = through_4;
        }
        else
        {
            _S526 = false;
        }
        if(_S526)
        {
            looking_1 = ((next_2.pdf_1) >= 9.99999995904e+11f);
        }
        else
        {
            looking_1 = false;
        }
        ray_30.cone_0 = bounced_cone_0(ray_30.cone_0, distance(ray_30.origin_0, s_36.position_0), next_2.pdf_1);
        ray_30.origin_0 = ray_start_0(s_36, next_2.direction_9);
        ray_30.tmin_0 = 0.0010000000474974513f;
        ray_30.direction_0 = next_2.direction_9;
        ray_30.tmax_0 = 10000.0f;
        if(through_4)
        {
            shared_1 = ((next_2.pdf_1) >= 9.99999995904e+11f);
        }
        else
        {
            shared_1 = false;
        }
        var _S532 : bool;
        if(shared_1)
        {
            _S532 = (layers_43.bend_0) == 1.0f;
        }
        else
        {
            _S532 = false;
        }
        var straight_1 : bool;
        if(_S532)
        {
            straight_1 = (panes_2 < u32(8));
        }
        else
        {
            straight_1 = false;
        }
        if(straight_1)
        {
            panes_2 = panes_2 + u32(1);
        }
        else
        {
            panes_2 = u32(0);
        }
        if(straight_1)
        {
        }
        else
        {
            bounce_pdf_1 = next_2.pdf_1;
        }
        if(straight_1)
        {
        }
        else
        {
            bounced_from_1 = ray_30.origin_0;
        }
        var _S533 : u32 = bounce_9 + u32(1);
        medium_8 = _S531;
        bounce_9 = _S533;
        radiance_12 = radiance_14;
    }
    return radiance_12;
}

fn trace_pixel_path_1( pixel_4 : vec2<u32>,  rng_21 : ptr<function, PathRng_0>,  depth_4 : ptr<function, PathDepth_0>) -> vec3<f32>
{
    var jitter_1 : vec2<f32> = rng_next_pair_0(&((*rng_21)));
    var camera_3 : TracedSegment_0 = camera_segment_0(vec2<f32>(pixel_4) + jitter_1);
    var lens_1 : vec2<f32> = traceFrame_0.cloud_shadow_gate_0.yz;
    var _S534 : f32 = lens_1.x;
    if((_S534 > 0.0f))
    {
        var ray_32 : CameraRay_0 = CameraRay_x24init_0(camera_3.origin_0, camera_3.direction_0, camera_3.tmax_0);
        var _S535 : mat4x4<f32> = mat4x4<f32>(traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(3)]);
        var _S536 : f32 = lens_1.y;
        var _S537 : vec2<f32> = rng_next_pair_0(&((*rng_21)));
        var ray_33 : CameraRay_0 = thin_lens_ray_0(_S535, ray_32, _S534, _S536, _S537);
        camera_3.origin_0 = ray_33.origin_7;
        camera_3.direction_0 = ray_33.direction_19;
        camera_3.tmax_0 = ray_33.length_1;
    }
    var _S538 : vec3<f32> = trace_path_1(camera_3, traceFrame_0.size_0.z, &((*rng_21)), &((*depth_4)));
    return _S538;
}

fn TracerScene_sun_radiance_2() -> vec3<f32>
{
    return traceFrame_0.light_radiance_0.xyz;
}

fn light_left_2( s_37 : TracedSurface_0,  light_11 : LightSample_0,  medium_9 : vec3<f32>) -> vec3<f32>
{
    var _S539 : vec3<f32>;
    var _S540 : TracedSurface_0;
    var _S541 : u32;
    var ray_34 : TracedSegment_0;
    ray_34.origin_0 = ray_start_0(s_37, light_11.l_0);
    ray_34.tmin_0 = 0.0010000000474974513f;
    ray_34.direction_0 = light_11.l_0;
    ray_34.tmax_0 = min(light_11.distance_0, 10000.0f);
    ray_34.cone_0.width_0 = 0.0f;
    ray_34.cone_0.spread_0 = 0.0f;
    ray_34.blends_1 = light_11.blends_0;
    var _S542 : vec3<f32> = medium_along_0(s_37.layers_0, s_37.normal_0, light_11.l_0, medium_9);
    var _S543 : vec3<f32> = vec3<f32>(1.0f);
    var any_hit_4 : bool = true;
    var _S544 : vec3<f32> = _S542;
    var walked_2 : f32 = 0.0f;
    var crossed_2 : u32 = u32(0);
    var left_7 : vec3<f32> = _S543;
    loop
    {
        var _S545 : TracedSegment_0 = ray_34;
        loop
        {
            var ray_35 : TraceRay_0;
            ray_35.origin_1 = _S545.origin_0;
            ray_35.tmin_1 = _S545.tmin_0;
            ray_35.direction_1 = _S545.direction_0;
            ray_35.tmax_1 = _S545.tmax_0;
            ray_35.blends_2 = _S545.blends_1;
            var hit_14 : TraceHit_0 = trace_shadow_0(ray_35, any_hit_4);
            var _S546 : vec3<f32> = vec3<f32>(0.0f);
            _S539 = _S546;
            var _S547 : vec4<f32> = vec4<f32>(0.0f);
            var _S548 : vec2<f32> = vec2<f32>(0.0f);
            _S540 = TracedSurface_x24init_0(_S546, _S546, _S546, _S546, _S546, 0.0f, _S547, 0.0f, 0.0f, 0.0f, false, SurfaceLayers_x24init_0(0.0f, 0.0f, _S546, _S548, _S546, 0.0f, 0.0f, 0.0f, _S546, _S548, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, _S546, _S546, 0.0f, 0.0f, 0.0f, _S547), 0.0f);
            if((hit_14.instance_0) == u32(4294967295))
            {
                _S541 = u32(0);
                break;
            }
            _S541 = u32(1);
            break;
        }
        if(_S541 == u32(0))
        {
            break;
        }
        var _S549 : bool;
        if(_S541 == u32(1))
        {
            _S549 = true;
        }
        else
        {
            _S549 = (light_11.panes_0) == u32(0);
        }
        if(_S549)
        {
            return _S539;
        }
        if(any_hit_4)
        {
            any_hit_4 = false;
            continue;
        }
        var _S550 : bool;
        if(crossed_2 == (light_11.panes_0))
        {
            _S550 = true;
        }
        else
        {
            _S550 = !passes_glass_0(_S540.layers_0, light_11.glass_0);
        }
        if(_S550)
        {
            return _S539;
        }
        var t_17 : f32 = distance(ray_34.origin_0, _S540.position_0);
        var left_8 : vec3<f32> = left_7 * (straight_share_0(_S540, light_11.l_0) * body_left_0(_S544, t_17 - walked_2));
        var _S551 : vec3<f32> = medium_along_0(_S540.layers_0, _S540.face_normal_0, light_11.l_0, _S544);
        ray_34.tmin_0 = behind_blend_0(t_17);
        var _S552 : u32 = crossed_2 + u32(1);
        _S544 = _S551;
        walked_2 = t_17;
        crossed_2 = _S552;
        left_7 = left_8;
    }
    if(((light_11.distance_0) < 10000.0f))
    {
        _S544 = left_7 * body_left_0(_S544, light_11.distance_0 - walked_2);
    }
    else
    {
        _S544 = left_7;
    }
    return _S544;
}

fn sun_light_sample_2( s_38 : TracedSurface_0,  v_44 : vec3<f32>,  energy_30 : vec2<f32>,  l_26 : vec3<f32>) -> LightSample_0
{
    var _S553 : f32;
    var _S554 : vec3<f32> = TracerScene_sun_radiance_2();
    loop
    {
        if(((traceFrame_0.cloud_shadow_gate_0.x) < 0.5f))
        {
            _S553 = 1.0f;
            break;
        }
        var scene_9 : CloudParams_0;
        scene_9.cloudMeshScale_0 = traceFrame_0.cloud_params_0.cloudMeshScale_0;
        scene_9.cloudMeshOffset_0 = traceFrame_0.cloud_params_0.cloudMeshOffset_0;
        scene_9.cloudParameters_0 = traceFrame_0.cloud_params_0.cloudParameters_0;
        scene_9.cloudLightMarch_0 = traceFrame_0.cloud_params_0.cloudLightMarch_0;
        _S553 = cloud_sun_transmittance_0(clouds_from_0(scene_9), traceFrame_0.light_dir_0.xyz, s_38.position_0);
        break;
    }
    return sun_sample_0(s_38, v_44, energy_30, l_26, _S554 * vec3<f32>(_S553));
}

fn sun_ray_count_0( tan_radius_3 : f32) -> u32
{
    var _S555 : u32;
    if((tan_radius_3 > 0.0f))
    {
        _S555 = u32(16);
    }
    else
    {
        _S555 = u32(1);
    }
    return _S555;
}

fn sun_ray_point_0( index_20 : u32,  turn_1 : f32) -> vec2<f32>
{
    if((index_20 < u32(4)))
    {
        return unit_disk_point_0(vec2<f32>(0.875f, (f32(index_20) + turn_1) / 4.0f));
    }
    var inner_0 : f32 = f32(index_20 - u32(4));
    return unit_disk_point_0(vec2<f32>((inner_0 + 0.5f) / 16.0f, fract(inner_0 * 0.6180340051651001f + turn_1)));
}

fn sun_rays_agree_0( traced_0 : u32,  lit_4 : u32) -> bool
{
    var _S556 : bool;
    if(traced_0 == u32(5))
    {
        if(lit_4 == u32(0))
        {
            _S556 = true;
        }
        else
        {
            _S556 = lit_4 == traced_0;
        }
    }
    else
    {
        _S556 = false;
    }
    return _S556;
}

fn direct_light_0( s_39 : TracedSurface_0,  v_45 : vec3<f32>,  energy_31 : vec2<f32>,  turn_2 : f32,  medium_10 : vec3<f32>) -> vec3<f32>
{
    var _S557 : f32 = traceFrame_0.sky_turn_0.y;
    var _S558 : LightSample_0 = sun_light_sample_2(s_39, v_45, energy_31, traceFrame_0.light_dir_0.xyz);
    var _S559 : vec3<f32> = vec3<f32>(0.0f);
    var _S560 : u32;
    if((any((((_S558.radiance_0) > _S559)))))
    {
        _S560 = sun_ray_count_0(_S557);
    }
    else
    {
        _S560 = u32(0);
    }
    var _S561 : vec3<f32> = vec3<f32>(0.0f);
    var tinted_0 : bool = false;
    var i_7 : u32 = u32(0);
    var lit_5 : vec3<f32> = _S561;
    var traced_1 : u32 = u32(0);
    var sunshine_0 : vec3<f32> = _S561;
    var sunlit_0 : u32 = u32(0);
    loop
    {
        if((i_7 < (_S560 + traceFrame_0.lights_0.x)))
        {
        }
        else
        {
            break;
        }
        var light_12 : LightSample_0 = _S558;
        var _S562 : bool = (i_7 >= _S560);
        if(_S562)
        {
            var _S563 : u32 = (i_7 - _S560) * u32(4);
            light_12 = punctual_sample_0(s_39, v_45, energy_31, unpack_punctual_light_0(tracerLights_0[_S563], tracerLights_0[_S563 + u32(1)], tracerLights_0[_S563 + u32(2)], tracerLights_0[_S563 + u32(3)]));
        }
        else
        {
            if((_S557 > 0.0f))
            {
                light_12.l_0 = sun_disk_direction_0(_S558.l_0, _S557, sun_ray_point_0(i_7, turn_2));
            }
        }
        light_12.glass_0 = u32(2);
        var left_9 : vec3<f32>;
        if((any((((light_12.radiance_0) > _S559)))))
        {
            left_9 = light_left_2(s_39, light_12, medium_10);
        }
        else
        {
            left_9 = _S561;
        }
        var i_8 : u32;
        if(_S562)
        {
            var lit_6 : vec3<f32> = lit_5 + light_12.radiance_0 * left_9;
            i_8 = i_7;
            lit_5 = lit_6;
            i_7 = i_8 + u32(1);
            continue;
        }
        var traced_2 : u32 = traced_1 + u32(1);
        var sunshine_1 : vec3<f32> = sunshine_0 + left_9;
        var _S564 : bool = (any(((left_9 > _S559))));
        var _S565 : u32;
        if(_S564)
        {
            _S565 = u32(1);
        }
        else
        {
            _S565 = u32(0);
        }
        var sunlit_1 : u32 = sunlit_0 + _S565;
        var tinted_1 : bool;
        if(tinted_0)
        {
            tinted_1 = true;
        }
        else
        {
            if(_S564)
            {
                tinted_1 = (any(((left_9 < vec3<f32>(1.0f)))));
            }
            else
            {
                tinted_1 = false;
            }
        }
        var _S566 : bool;
        if(!tinted_1)
        {
            _S566 = sun_rays_agree_0(traced_2, sunlit_1);
        }
        else
        {
            _S566 = false;
        }
        if(_S566)
        {
            i_8 = _S560 - u32(1);
        }
        else
        {
            i_8 = i_7;
        }
        tinted_0 = tinted_1;
        traced_1 = traced_2;
        sunshine_0 = sunshine_1;
        sunlit_0 = sunlit_1;
        i_7 = i_8 + u32(1);
    }
    return lit_5 + _S558.radiance_0 * (sunshine_0 / vec3<f32>(f32(max(traced_1, u32(1)))));
}

fn direct_light_1( s_40 : TracedSurface_0,  v_46 : vec3<f32>,  energy_32 : vec2<f32>,  turn_3 : f32,  medium_11 : vec3<f32>) -> vec3<f32>
{
    var _S567 : f32 = traceFrame_0.sky_turn_0.y;
    var _S568 : LightSample_0 = sun_light_sample_1(s_40, v_46, energy_32, traceFrame_0.light_dir_0.xyz);
    var _S569 : vec3<f32> = vec3<f32>(0.0f);
    var _S570 : u32;
    if((any((((_S568.radiance_0) > _S569)))))
    {
        _S570 = sun_ray_count_0(_S567);
    }
    else
    {
        _S570 = u32(0);
    }
    var _S571 : vec3<f32> = vec3<f32>(0.0f);
    var tinted_2 : bool = false;
    var i_9 : u32 = u32(0);
    var lit_7 : vec3<f32> = _S571;
    var traced_3 : u32 = u32(0);
    var sunshine_2 : vec3<f32> = _S571;
    var sunlit_2 : u32 = u32(0);
    loop
    {
        if((i_9 < (_S570 + traceFrame_0.lights_0.x)))
        {
        }
        else
        {
            break;
        }
        var light_13 : LightSample_0 = _S568;
        var _S572 : bool = (i_9 >= _S570);
        if(_S572)
        {
            var _S573 : u32 = (i_9 - _S570) * u32(4);
            light_13 = punctual_sample_0(s_40, v_46, energy_32, unpack_punctual_light_0(tracerLights_0[_S573], tracerLights_0[_S573 + u32(1)], tracerLights_0[_S573 + u32(2)], tracerLights_0[_S573 + u32(3)]));
        }
        else
        {
            if((_S567 > 0.0f))
            {
                light_13.l_0 = sun_disk_direction_0(_S568.l_0, _S567, sun_ray_point_0(i_9, turn_3));
            }
        }
        light_13.glass_0 = u32(2);
        var left_10 : vec3<f32>;
        if((any((((light_13.radiance_0) > _S569)))))
        {
            left_10 = light_left_1(s_40, light_13, medium_11);
        }
        else
        {
            left_10 = _S571;
        }
        var i_10 : u32;
        if(_S572)
        {
            var lit_8 : vec3<f32> = lit_7 + light_13.radiance_0 * left_10;
            i_10 = i_9;
            lit_7 = lit_8;
            i_9 = i_10 + u32(1);
            continue;
        }
        var traced_4 : u32 = traced_3 + u32(1);
        var sunshine_3 : vec3<f32> = sunshine_2 + left_10;
        var _S574 : bool = (any(((left_10 > _S569))));
        var _S575 : u32;
        if(_S574)
        {
            _S575 = u32(1);
        }
        else
        {
            _S575 = u32(0);
        }
        var sunlit_3 : u32 = sunlit_2 + _S575;
        var tinted_3 : bool;
        if(tinted_2)
        {
            tinted_3 = true;
        }
        else
        {
            if(_S574)
            {
                tinted_3 = (any(((left_10 < vec3<f32>(1.0f)))));
            }
            else
            {
                tinted_3 = false;
            }
        }
        var _S576 : bool;
        if(!tinted_3)
        {
            _S576 = sun_rays_agree_0(traced_4, sunlit_3);
        }
        else
        {
            _S576 = false;
        }
        if(_S576)
        {
            i_10 = _S570 - u32(1);
        }
        else
        {
            i_10 = i_9;
        }
        tinted_2 = tinted_3;
        traced_3 = traced_4;
        sunshine_2 = sunshine_3;
        sunlit_2 = sunlit_3;
        i_9 = i_10 + u32(1);
    }
    return lit_7 + _S568.radiance_0 * (sunshine_2 / vec3<f32>(f32(max(traced_3, u32(1)))));
}

struct SkyLight_0
{
     irradiance_0 : vec3<f32>,
     reflection_0 : vec3<f32>,
     energy_33 : vec2<f32>,
};

struct SkySeen_0
{
     diffuse_0 : vec3<f32>,
     mirror_1 : vec3<f32>,
};

fn TracerAmbientMaps_energy_0( nDotV_0 : f32,  roughness_31 : f32) -> vec2<f32>
{
    return (textureSampleLevel((tracerBrdfLut_0), (tracerIblSampler_0), (vec2<f32>(nDotV_0, roughness_31)), (0.0f))).xy;
}

fn TracerAmbientMaps_irradiance_0( n_34 : vec3<f32>) -> vec3<f32>
{
    return (textureSampleLevel((tracerIrradiance_0), (tracerIblSampler_0), (n_34), (0.0f))).xyz;
}

fn TracerAmbientMaps_reflection_0( r_4 : vec3<f32>,  roughness_32 : f32) -> vec3<f32>
{
    return (textureSampleLevel((tracerPrefiltered_0), (tracerIblSampler_0), (r_4), (roughness_32 * f32(traceFrame_0.lights_0.z)))).xyz;
}

fn hemisphere_irradiance_0( n_35 : vec3<f32>) -> vec3<f32>
{
    var _S577 : f32 = n_35.y;
    return mix(vec3<f32>(0.18000000715255737f, 0.15999999642372131f, 0.15000000596046448f) * vec3<f32>(0.69999998807907104f), mix(vec3<f32>(0.55000001192092896f, 0.62000000476837158f, 0.72000002861022949f), vec3<f32>(0.090000003576278687f, 0.15999999642372131f, 0.34999999403953552f), vec3<f32>(pow(clamp(_S577, 0.0f, 1.0f), 0.69999998807907104f))), vec3<f32>(clamp(_S577 * 0.5f + 0.5f, 0.0f, 1.0f)));
}

fn sky_light_0( baked_4 : bool,  sky_yaw_0 : f32,  ground_0 : vec3<f32>,  n_36 : vec3<f32>,  r_5 : vec3<f32>,  n_dot_v_7 : f32,  roughness_33 : f32,  surfaceEnergy_0 : vec2<f32>,  seen_1 : SkySeen_0) -> SkyLight_0
{
    var down_3 : f32 = share_below_horizon_0(n_36.y, 1.0f);
    var aside_4 : f32 = share_below_horizon_0(r_5.y, roughness_33);
    var lit_9 : vec3<f32>;
    var irradiance_1 : vec3<f32>;
    var reflection_1 : vec3<f32>;
    var energy_34 : vec2<f32>;
    if(baked_4)
    {
        var _S578 : vec2<f32> = TracerAmbientMaps_energy_0(max(n_dot_v_7, 0.0f), roughness_33);
        var _S579 : vec3<f32> = TracerAmbientMaps_irradiance_0(turn_about_up_0(n_36, sky_yaw_0));
        var _S580 : vec3<f32> = TracerAmbientMaps_reflection_0(turn_about_up_0(r_5, sky_yaw_0), roughness_33);
        if((all(((ground_0 <= vec3<f32>(0.0f))))))
        {
            var irradiance_2 : vec3<f32> = _S579 * vec3<f32>(mix(seen_1.diffuse_0.x, seen_1.diffuse_0.y, down_3));
            var reflection_2 : vec3<f32> = _S580 * vec3<f32>(mix(seen_1.mirror_1.x, seen_1.mirror_1.y, aside_4));
            if(((max(seen_1.diffuse_0.z, seen_1.mirror_1.z)) > 0.0f))
            {
                lit_9 = TracerAmbientMaps_irradiance_0(vec3<f32>(0.0f, -1.0f, 0.0f));
            }
            else
            {
                lit_9 = ground_0;
            }
            irradiance_1 = irradiance_2;
            reflection_1 = reflection_2;
        }
        else
        {
            var _S581 : vec3<f32> = _S579 * vec3<f32>(seen_1.diffuse_0.x) + ground_0 * vec3<f32>((down_3 * seen_1.diffuse_0.y));
            var _S582 : vec3<f32> = _S580 * vec3<f32>(seen_1.mirror_1.x) + ground_0 * vec3<f32>((aside_4 * seen_1.mirror_1.y));
            lit_9 = ground_0;
            irradiance_1 = _S581;
            reflection_1 = _S582;
        }
        energy_34 = _S578;
    }
    else
    {
        var irradiance_3 : vec3<f32> = hemisphere_irradiance_0(n_36) * vec3<f32>(mix(seen_1.diffuse_0.x, seen_1.diffuse_0.y, down_3));
        var _S583 : vec3<f32> = mix(sky_gradient_0(r_5) * vec3<f32>(mix(seen_1.mirror_1.x, seen_1.mirror_1.y, aside_4)), irradiance_3, vec3<f32>((roughness_33 * roughness_33)));
        lit_9 = hemisphere_irradiance_0(vec3<f32>(0.0f, -1.0f, 0.0f));
        energy_34 = surfaceEnergy_0;
        irradiance_1 = irradiance_3;
        reflection_1 = _S583;
    }
    var light_14 : SkyLight_0;
    light_14.irradiance_0 = irradiance_1 + lit_9 * vec3<f32>(seen_1.diffuse_0.z);
    light_14.reflection_0 = reflection_1 + lit_9 * vec3<f32>(seen_1.mirror_1.z);
    light_14.energy_33 = energy_34;
    return light_14;
}

fn ambient_split_sum_0( irradiance_4 : vec3<f32>,  reflection_3 : vec3<f32>,  albedo_20 : vec3<f32>,  metallic_19 : f32,  reflectance_21 : vec4<f32>,  energy_35 : vec2<f32>) -> vec3<f32>
{
    var specularAlbedo_0 : vec3<f32> = specular_albedo_0(energy_35, reflectance_21);
    return saturate(vec3<f32>(1.0f) - specularAlbedo_0) * vec3<f32>((1.0f - metallic_19)) * albedo_20 * irradiance_4 + reflection_3 * specularAlbedo_0;
}

fn sky_ambient_0( baked_5 : bool,  sky_yaw_1 : f32,  ground_1 : vec3<f32>,  n_37 : vec3<f32>,  v_47 : vec3<f32>,  albedo_21 : vec3<f32>,  metallic_20 : f32,  roughness_34 : f32,  reflectance_22 : vec4<f32>,  surfaceEnergy_1 : vec2<f32>,  seen_2 : SkySeen_0) -> vec3<f32>
{
    var _S584 : SkyLight_0 = sky_light_0(baked_5, sky_yaw_1, ground_1, n_37, reflect(- v_47, n_37), dot(n_37, v_47), roughness_34, surfaceEnergy_1, seen_2);
    return ambient_split_sum_0(_S584.irradiance_0, _S584.reflection_0, albedo_21, metallic_20, reflectance_22, _S584.energy_33);
}

struct SkyVisibilityGrid_0
{
     across_1 : vec4<f32>,
     up_0 : vec4<f32>,
     along_0 : vec4<f32>,
     extent_cell_0 : vec4<f32>,
};

fn sky_all_seen_0() -> SkySeen_0
{
    var seen_3 : SkySeen_0;
    const _S585 : vec3<f32> = vec3<f32>(1.0f, 1.0f, 0.0f);
    seen_3.diffuse_0 = _S585;
    seen_3.mirror_1 = _S585;
    return seen_3;
}

fn TracerSkyVisibility_texel_0( place_6 : vec3<f32>) -> vec4<f32>
{
    return (textureSampleLevel((tracerSkyVisibility_0), (tracerIblSampler_0), (place_6), (0.0f)));
}

fn sky_mean_height_0( height_4 : f32) -> f32
{
    return mix(0.42441320419311523f, 0.66666668653488159f, height_4 * height_4);
}

fn sky_shares_0( sky_7 : vec4<f32>,  ground_2 : vec4<f32>,  lit_10 : vec4<f32>,  toward_0 : vec3<f32>,  high_0 : f32,  reach_1 : f32) -> vec3<f32>
{
    var half_moments_0 : vec4<f32> = vec4<f32>(1.0f, reach_1 * toward_0.x, 2.0f * (high_0 - 0.5f), reach_1 * toward_0.z);
    return saturate(vec3<f32>(dot(sky_7, half_moments_0), dot(ground_2, half_moments_0), dot(lit_10, vec4<f32>(1.0f, vec3<f32>(reach_1) * toward_0)))) * vec3<f32>(1.0f, 1.0f, 3.3333332538604736f);
}

fn sky_seen_0( grid_0 : SkyVisibilityGrid_0,  position_15 : vec3<f32>,  n_38 : vec3<f32>,  v_48 : vec3<f32>,  roughness_35 : f32) -> SkySeen_0
{
    var cell_2 : f32 = grid_0.extent_cell_0.w;
    if((cell_2 <= 0.0f))
    {
        return sky_all_seen_0();
    }
    var extent_0 : vec3<f32> = grid_0.extent_cell_0.xyz;
    var _S586 : f32 = extent_0.z;
    var turn_4 : mat3x3<f32> = mat3x3<f32>(grid_0.across_1.xyz * vec3<f32>(extent_0.x), grid_0.up_0.xyz * vec3<f32>(extent_0.y), grid_0.along_0.xyz * vec3<f32>(_S586));
    var normal_16 : vec3<f32> = normalize((((n_38) * (turn_4))));
    var mirror_2 : vec3<f32> = normalize((((reflect(- v_48, n_38)) * (turn_4))));
    var at_8 : vec4<f32> = vec4<f32>(position_15, 1.0f);
    var _S587 : f32 = 0.5f * cell_2;
    var _S588 : vec3<f32> = vec3<f32>(dot(grid_0.across_1, at_8), dot(grid_0.up_0, at_8), dot(grid_0.along_0, at_8)) + normal_16 * (vec3<f32>(_S587) / extent_0);
    var place_7 : vec3<f32> = _S588;
    var rim_0 : f32 = _S587 / _S586;
    place_7[i32(2)] = clamp(_S588.z, rim_0, 1.0f - rim_0);
    var _S589 : vec4<f32> = TracerSkyVisibility_texel_0(vec3<f32>(place_7.xy, place_7.z / 3.0f));
    var _S590 : vec4<f32> = TracerSkyVisibility_texel_0(vec3<f32>(place_7.xy, (place_7.z + 1.0f) / 3.0f));
    var _S591 : vec4<f32> = TracerSkyVisibility_texel_0(vec3<f32>(place_7.xy, (place_7.z + 2.0f) / 3.0f));
    var seen_4 : SkySeen_0;
    seen_4.diffuse_0 = sky_shares_0(_S589, _S590, _S591, normal_16, sky_mean_height_0(normal_16.y), 0.66666668653488159f);
    var _S592 : f32 = mirror_2.y;
    seen_4.mirror_1 = sky_shares_0(_S589, _S590, _S591, mirror_2, mix(abs(_S592), sky_mean_height_0(_S592), roughness_35), mix(1.0f, 0.66666668653488159f, roughness_35));
    return seen_4;
}

fn stretched_mirror_normal_0( n_39 : vec3<f32>,  v_49 : vec3<f32>,  stretch_6 : vec3<f32>,  roughness_36 : f32,  strength_2 : f32) -> vec3<f32>
{
    var across_10 : vec3<f32> = cross(n_39, stretch_6);
    var band_0 : vec3<f32> = v_49 - across_10 * vec3<f32>(dot(across_10, v_49));
    if(((dot(band_0, band_0)) < 9.9999997473787516e-05f))
    {
        return n_39;
    }
    var even_0 : f32 = 1.0f - strength_2 * (1.0f - roughness_36);
    var even_1 : f32 = even_0 * even_0;
    return normalize(mix(normalize(band_0), n_39, vec3<f32>((even_1 * even_1))));
}

fn surface_sky_0( baked_6 : bool,  sky_yaw_2 : f32,  ground_3 : vec3<f32>,  grid_1 : SkyVisibilityGrid_0,  position_16 : vec3<f32>,  n_40 : vec3<f32>,  v_50 : vec3<f32>,  roughness_37 : f32,  energy_36 : vec2<f32>,  layers_44 : SurfaceLayers_0,  bent_0 : vec3<f32>) -> SkyLight_0
{
    var seen_5 : SkySeen_0 = sky_seen_0(grid_1, position_16, n_40, v_50, roughness_37);
    var _S593 : bool = ((layers_44.anisotropy_0) > 0.0f);
    var mirror_3 : vec3<f32>;
    if(_S593)
    {
        var mirror_4 : vec3<f32> = stretched_mirror_normal_0(n_40, v_50, layers_44.stretch_0, roughness_37, layers_44.anisotropy_0);
        seen_5.mirror_1 = sky_seen_0(grid_1, position_16, mirror_4, v_50, roughness_37).mirror_1;
        mirror_3 = mirror_4;
    }
    else
    {
        mirror_3 = n_40;
    }
    var sky_8 : SkyLight_0 = sky_light_0(baked_6, sky_yaw_2, ground_3, bent_0, reflect(- v_50, mirror_3), dot(n_40, v_50), roughness_37, energy_36, seen_5);
    if(_S593)
    {
        sky_8.energy_33 = energy_36;
    }
    return sky_8;
}

fn layered_ambient_0( baked_7 : bool,  sky_yaw_3 : f32,  ground_4 : vec3<f32>,  grid_2 : SkyVisibilityGrid_0,  position_17 : vec3<f32>,  n_41 : vec3<f32>,  v_51 : vec3<f32>,  albedo_22 : vec3<f32>,  metallic_21 : f32,  roughness_38 : f32,  reflectance_23 : vec4<f32>,  energy_37 : vec2<f32>,  layers_45 : SurfaceLayers_0,  bent_1 : vec3<f32>) -> vec3<f32>
{
    var _S594 : SkyLight_0 = surface_sky_0(baked_7, sky_yaw_3, ground_4, grid_2, position_17, n_41, v_51, roughness_38, energy_37, layers_45, bent_1);
    var below_4 : vec3<f32> = ambient_split_sum_0(_S594.irradiance_0, _S594.reflection_0, albedo_22 * vec3<f32>((1.0f - layers_45.transmission_0)), metallic_21, reflectance_23, _S594.energy_33);
    var below_5 : vec3<f32>;
    if(has_sheen_0(layers_45))
    {
        below_5 = below_4 * vec3<f32>(sheen_transmission_0(layers_45)) + sheen_albedo_0(layers_45) * _S594.irradiance_0;
    }
    else
    {
        below_5 = below_4;
    }
    if(((layers_45.coat_0) <= 0.0f))
    {
        return below_5;
    }
    return below_5 * vec3<f32>(coat_transmission_0(layers_45)) + sky_ambient_0(baked_7, sky_yaw_3, ground_4, layers_45.coat_normal_0, v_51, vec3<f32>(0.0f), 0.0f, layers_45.coat_roughness_0, vec4<f32>(0.039999999105930328f, 0.039999999105930328f, 0.039999999105930328f, 1.0f), layers_45.coat_energy_0, sky_seen_0(grid_2, position_17, layers_45.coat_normal_0, v_51, layers_45.coat_roughness_0)) * vec3<f32>(layers_45.coat_0);
}

fn tile_pixel_0( thread_0 : vec2<u32>,  pixel_5 : ptr<function, vec2<u32>>) -> bool
{
    (*pixel_5) = traceTile_0.rect_0.xy + thread_0;
    var _S595 : bool;
    if(((thread_0.x) < (traceTile_0.rect_0.z)))
    {
        _S595 = ((thread_0.y) < (traceTile_0.rect_0.w));
    }
    else
    {
        _S595 = false;
    }
    return _S595;
}

fn pixel_index_0( pixel_6 : vec2<u32>) -> u32
{
    return pixel_6.y * traceFrame_0.size_0.x + pixel_6.x;
}

fn no_depth_0() -> PathDepth_0
{
    var d_7 : PathDepth_0;
    d_7.wanted_0 = false;
    var _S596 : vec3<f32> = vec3<f32>(0.0f);
    d_7.ray_14.origin_0 = _S596;
    d_7.ray_14.tmin_0 = 0.0f;
    d_7.ray_14.direction_0 = vec3<f32>(0.0f, 0.0f, 1.0f);
    d_7.ray_14.tmax_0 = 0.0f;
    d_7.ray_14.cone_0.width_0 = 0.0f;
    d_7.ray_14.cone_0.spread_0 = 0.0f;
    d_7.ray_14.blends_1 = u32(1);
    d_7.hit_7 = false;
    d_7.position_12 = _S596;
    d_7.albedo_16 = vec3<f32>(1.0f);
    d_7.normal_12 = _S596;
    return d_7;
}

struct DenoiseSurface_0
{
     position_18 : vec3<f32>,
     normal_17 : vec3<f32>,
     distance_9 : f32,
     hit_15 : bool,
     whole_0 : f32,
};

fn denoise_surface_0( clip_to_world_3 : mat4x4<f32>,  ndc_1 : vec2<f32>,  depth_5 : f32,  normal_18 : vec3<f32>) -> DenoiseSurface_0
{
    var at_9 : vec4<f32> = (((vec4<f32>(ndc_1, depth_5, 1.0f)) * (clip_to_world_3)));
    var o_32 : DenoiseSurface_0;
    var _S597 : f32 = at_9.w;
    o_32.position_18 = at_9.xyz / vec3<f32>(_S597);
    o_32.normal_17 = normal_18;
    o_32.distance_9 = 1.0f / _S597;
    o_32.hit_15 = depth_5 != 0.0f;
    o_32.whole_0 = 1.0f;
    return o_32;
}

struct DenoiseGuide_0
{
     albedo_23 : vec4<f32>,
     normal_19 : vec4<f32>,
};

fn denoise_no_guide_0() -> DenoiseGuide_0
{
    var o_33 : DenoiseGuide_0;
    var _S598 : vec4<f32> = vec4<f32>(0.0f);
    o_33.albedo_23 = _S598;
    o_33.normal_19 = _S598;
    return o_33;
}

fn PathRng_x24init_0( seed_2 : u32,  index_21 : u32,  dimension_1 : u32) -> PathRng_0
{
    var _S599 : PathRng_0;
    _S599.seed_0 = seed_2;
    _S599.index_12 = index_21;
    _S599.dimension_0 = dimension_1;
    return _S599;
}

fn path_rng_seed_0( pixel_index_1 : u32,  stream_0 : u32) -> PathRng_0
{
    return PathRng_x24init_0(mix_bits_0(pixel_index_1), stream_0, u32(0));
}

fn clamp_sample_0( radiance_15 : vec3<f32>,  limit_0 : f32) -> vec3<f32>
{
    var _S600 : f32 = max(radiance_15.x, max(radiance_15.y, radiance_15.z));
    var _S601 : bool;
    if((limit_0 > 0.0f))
    {
        _S601 = (_S600 > limit_0);
    }
    else
    {
        _S601 = false;
    }
    var _S602 : vec3<f32>;
    if(_S601)
    {
        _S602 = radiance_15 * vec3<f32>((limit_0 / _S600));
    }
    else
    {
        _S602 = radiance_15;
    }
    return _S602;
}

fn denoise_light_0( radiance_16 : vec3<f32>,  albedo_24 : vec3<f32>) -> vec3<f32>
{
    return radiance_16 / max(albedo_24, vec3<f32>(0.019999999552965164f));
}

fn denoise_luma_0( light_15 : vec3<f32>) -> f32
{
    return dot(light_15, vec3<f32>(0.2125999927520752f, 0.71520000696182251f, 0.072200000286102295f));
}

fn denoise_added_0( sum_2 : DenoiseGuide_0,  radiance_17 : vec3<f32>,  albedo_25 : vec3<f32>,  normal_20 : vec3<f32>) -> DenoiseGuide_0
{
    var _S603 : DenoiseGuide_0 = sum_2;
    var luma_0 : f32 = denoise_luma_0(denoise_light_0(radiance_17, albedo_25));
    _S603.albedo_23 = _S603.albedo_23 + vec4<f32>(albedo_25, luma_0 * luma_0);
    _S603.normal_19 = _S603.normal_19 + vec4<f32>(normal_20, luma_0);
    return _S603;
}

fn probe_depth_0( depth_6 : PathDepth_0) -> f32
{
    var clip_0 : vec4<f32> = (((vec4<f32>(depth_6.position_12, 1.0f)) * (mat4x4<f32>(traceFrame_0.view_proj_0.data_0[i32(0)][i32(0)], traceFrame_0.view_proj_0.data_0[i32(1)][i32(0)], traceFrame_0.view_proj_0.data_0[i32(2)][i32(0)], traceFrame_0.view_proj_0.data_0[i32(3)][i32(0)], traceFrame_0.view_proj_0.data_0[i32(0)][i32(1)], traceFrame_0.view_proj_0.data_0[i32(1)][i32(1)], traceFrame_0.view_proj_0.data_0[i32(2)][i32(1)], traceFrame_0.view_proj_0.data_0[i32(3)][i32(1)], traceFrame_0.view_proj_0.data_0[i32(0)][i32(2)], traceFrame_0.view_proj_0.data_0[i32(1)][i32(2)], traceFrame_0.view_proj_0.data_0[i32(2)][i32(2)], traceFrame_0.view_proj_0.data_0[i32(3)][i32(2)], traceFrame_0.view_proj_0.data_0[i32(0)][i32(3)], traceFrame_0.view_proj_0.data_0[i32(1)][i32(3)], traceFrame_0.view_proj_0.data_0[i32(2)][i32(3)], traceFrame_0.view_proj_0.data_0[i32(3)][i32(3)]))));
    var _S604 : f32;
    if(depth_6.hit_7)
    {
        _S604 = saturate(clip_0.z / clip_0.w);
    }
    else
    {
        _S604 = 0.0f;
    }
    return _S604;
}

fn DenoiseGuide_x24init_0( albedo_26 : vec4<f32>,  normal_21 : vec4<f32>) -> DenoiseGuide_0
{
    var _S605 : DenoiseGuide_0;
    _S605.albedo_23 = albedo_26;
    _S605.normal_19 = normal_21;
    return _S605;
}

fn denoise_averaged_0( mean_1 : DenoiseGuide_0,  held_0 : f32,  sum_3 : DenoiseGuide_0,  added_0 : f32) -> DenoiseGuide_0
{
    var _S606 : DenoiseGuide_0 = sum_3;
    if((held_0 > 0.0f))
    {
        var _S607 : vec4<f32> = vec4<f32>(held_0);
        _S606.albedo_23 = _S606.albedo_23 + mean_1.albedo_23 * _S607;
        _S606.normal_19 = _S606.normal_19 + mean_1.normal_19 * _S607;
    }
    var _S608 : vec4<f32> = vec4<f32>((held_0 + added_0));
    _S606.albedo_23 = _S606.albedo_23 / _S608;
    _S606.normal_19 = _S606.normal_19 / _S608;
    return _S606;
}

fn path_trace_thread_0( thread_1 : vec2<u32>)
{
    var pixel_7 : vec2<u32>;
    var _S609 : bool = tile_pixel_0(thread_1, &(pixel_7));
    if(!_S609)
    {
        return;
    }
    var index_22 : u32 = pixel_index_0(pixel_7);
    var probe_0 : PathDepth_0 = no_depth_0();
    var _S610 : bool = (traceTile_0.samples_0.x) == u32(0);
    probe_0.wanted_0 = _S610;
    var _S611 : vec2<f32> = vec2<f32>(0.5f);
    probe_0.ray_14 = camera_segment_0(vec2<f32>(pixel_7) + _S611);
    if(!_S610)
    {
        var middle_1 : DenoiseSurface_0 = denoise_surface_0(mat4x4<f32>(traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(3)]), fullscreen_uv_to_ndc_0((vec2<f32>(pixel_7) + _S611) / vec2<f32>(traceFrame_0.size_0.xy)), traceAccumulation_0[index_22].w, vec3<f32>(0.0f));
        probe_0.hit_7 = middle_1.hit_15;
        probe_0.position_12 = middle_1.position_18;
    }
    var _S612 : vec3<f32> = vec3<f32>(0.0f);
    var _S613 : u32 = max(traceFrame_0.size_0.w, u32(1)) - u32(1) + traceTile_0.samples_0.z;
    var seen_6 : DenoiseGuide_0 = denoise_no_guide_0();
    var i_11 : u32 = u32(0);
    var sum_4 : vec3<f32> = _S612;
    loop
    {
        if((i_11 < (traceTile_0.samples_0.y)))
        {
        }
        else
        {
            break;
        }
        var rng_22 : PathRng_0 = path_rng_seed_0(index_22, _S613 + i_11);
        var _S614 : vec3<f32> = trace_pixel_path_0(pixel_7, &(rng_22), &(probe_0));
        var path_0 : vec3<f32> = clamp_sample_0(hdr_safe_0(_S614), (bitcast<f32>((traceTile_0.samples_0.w))));
        var sum_5 : vec3<f32> = sum_4 + path_0;
        var _S615 : DenoiseGuide_0 = denoise_added_0(seen_6, path_0, probe_0.albedo_16, probe_0.normal_12);
        probe_0.wanted_0 = false;
        var _S616 : u32 = i_11 + u32(1);
        seen_6 = _S615;
        i_11 = _S616;
        sum_4 = sum_5;
    }
    var before_0 : f32 = f32(traceTile_0.samples_0.z);
    var held_1 : vec4<f32> = traceAccumulation_0[index_22];
    var previous_0 : vec3<f32>;
    if(((traceTile_0.samples_0.z) > u32(0)))
    {
        previous_0 = held_1.xyz;
    }
    else
    {
        previous_0 = _S612;
    }
    var depth_7 : f32;
    if((traceTile_0.samples_0.x) == u32(0))
    {
        depth_7 = probe_depth_0(probe_0);
    }
    else
    {
        depth_7 = held_1.w;
    }
    var added_1 : f32 = f32(traceTile_0.samples_0.y);
    traceAccumulation_0[index_22] = vec4<f32>((previous_0 * vec3<f32>(before_0) + sum_4) / vec3<f32>((before_0 + added_1)), depth_7);
    if((traceFrame_0.size_0.w) == u32(0))
    {
        return;
    }
    var pixels_0 : u32 = traceFrame_0.size_0.x * traceFrame_0.size_0.y;
    var _S617 : u32 = index_22 + pixels_0;
    var _S618 : u32 = index_22 + u32(2) * pixels_0;
    var guide_0 : DenoiseGuide_0 = denoise_averaged_0(DenoiseGuide_x24init_0(traceAccumulation_0[_S617], traceAccumulation_0[_S618]), before_0, seen_6, added_1);
    traceAccumulation_0[_S617] = guide_0.albedo_23;
    traceAccumulation_0[_S618] = guide_0.normal_19;
    return;
}

fn path_trace_thread_1( thread_2 : vec2<u32>)
{
    var pixel_8 : vec2<u32>;
    var _S619 : bool = tile_pixel_0(thread_2, &(pixel_8));
    if(!_S619)
    {
        return;
    }
    var index_23 : u32 = pixel_index_0(pixel_8);
    var probe_1 : PathDepth_0 = no_depth_0();
    var _S620 : bool = (traceTile_0.samples_0.x) == u32(0);
    probe_1.wanted_0 = _S620;
    var _S621 : vec2<f32> = vec2<f32>(0.5f);
    probe_1.ray_14 = camera_segment_0(vec2<f32>(pixel_8) + _S621);
    if(!_S620)
    {
        var middle_2 : DenoiseSurface_0 = denoise_surface_0(mat4x4<f32>(traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(3)]), fullscreen_uv_to_ndc_0((vec2<f32>(pixel_8) + _S621) / vec2<f32>(traceFrame_0.size_0.xy)), traceAccumulation_0[index_23].w, vec3<f32>(0.0f));
        probe_1.hit_7 = middle_2.hit_15;
        probe_1.position_12 = middle_2.position_18;
    }
    var _S622 : vec3<f32> = vec3<f32>(0.0f);
    var _S623 : u32 = max(traceFrame_0.size_0.w, u32(1)) - u32(1) + traceTile_0.samples_0.z;
    var seen_7 : DenoiseGuide_0 = denoise_no_guide_0();
    var i_12 : u32 = u32(0);
    var sum_6 : vec3<f32> = _S622;
    loop
    {
        if((i_12 < (traceTile_0.samples_0.y)))
        {
        }
        else
        {
            break;
        }
        var rng_23 : PathRng_0 = path_rng_seed_0(index_23, _S623 + i_12);
        var _S624 : vec3<f32> = trace_pixel_path_1(pixel_8, &(rng_23), &(probe_1));
        var path_1 : vec3<f32> = clamp_sample_0(hdr_safe_0(_S624), (bitcast<f32>((traceTile_0.samples_0.w))));
        var sum_7 : vec3<f32> = sum_6 + path_1;
        var _S625 : DenoiseGuide_0 = denoise_added_0(seen_7, path_1, probe_1.albedo_16, probe_1.normal_12);
        probe_1.wanted_0 = false;
        var _S626 : u32 = i_12 + u32(1);
        seen_7 = _S625;
        i_12 = _S626;
        sum_6 = sum_7;
    }
    var before_1 : f32 = f32(traceTile_0.samples_0.z);
    var held_2 : vec4<f32> = traceAccumulation_0[index_23];
    var previous_1 : vec3<f32>;
    if(((traceTile_0.samples_0.z) > u32(0)))
    {
        previous_1 = held_2.xyz;
    }
    else
    {
        previous_1 = _S622;
    }
    var depth_8 : f32;
    if((traceTile_0.samples_0.x) == u32(0))
    {
        depth_8 = probe_depth_0(probe_1);
    }
    else
    {
        depth_8 = held_2.w;
    }
    var added_2 : f32 = f32(traceTile_0.samples_0.y);
    traceAccumulation_0[index_23] = vec4<f32>((previous_1 * vec3<f32>(before_1) + sum_6) / vec3<f32>((before_1 + added_2)), depth_8);
    if((traceFrame_0.size_0.w) == u32(0))
    {
        return;
    }
    var pixels_1 : u32 = traceFrame_0.size_0.x * traceFrame_0.size_0.y;
    var _S627 : u32 = index_23 + pixels_1;
    var _S628 : u32 = index_23 + u32(2) * pixels_1;
    var guide_1 : DenoiseGuide_0 = denoise_averaged_0(DenoiseGuide_x24init_0(traceAccumulation_0[_S627], traceAccumulation_0[_S628]), before_1, seen_7, added_2);
    traceAccumulation_0[_S627] = guide_1.albedo_23;
    traceAccumulation_0[_S628] = guide_1.normal_19;
    return;
}

fn bayer_rank_0( pixel_9 : vec2<u32>) -> u32
{
    var y_1 : u32 = ((pixel_9.y) & (u32(7)));
    var v_52 : u32 = ((((pixel_9.x) & (u32(7)))) ^ (y_1));
    return (((((((((((((v_52 & (u32(1)))) << (u32(5)))) | (((((y_1 & (u32(1)))) << (u32(4))))))) | (((((v_52 & (u32(2)))) << (u32(2))))))) | (((((y_1 & (u32(2)))) << (u32(1))))))) | (((((v_52 & (u32(4)))) >> (u32(1))))))) | (((((y_1 & (u32(4)))) >> (u32(2))))));
}

fn layered_ambient_1( baked_8 : bool,  sky_yaw_4 : f32,  ground_5 : vec3<f32>,  grid_3 : SkyVisibilityGrid_0,  position_19 : vec3<f32>,  n_42 : vec3<f32>,  v_53 : vec3<f32>,  albedo_27 : vec3<f32>,  metallic_22 : f32,  roughness_39 : f32,  reflectance_24 : vec4<f32>,  energy_38 : vec2<f32>,  layers_46 : SurfaceLayers_0) -> vec3<f32>
{
    return layered_ambient_0(baked_8, sky_yaw_4, ground_5, grid_3, position_19, n_42, v_53, albedo_27, metallic_22, roughness_39, reflectance_24, energy_38, layers_46, n_42);
}

fn cloud_corner_share_0( corner_2 : vec2<f32>,  height_5 : f32) -> f32
{
    var reach_2 : vec2<f32> = sqrt(corner_2 * corner_2 + vec2<f32>((height_5 * height_5)));
    var slope_1 : vec2<f32> = corner_2 / reach_2;
    return (slope_1.x * atan(corner_2.y / reach_2.x) + slope_1.y * atan(corner_2.x / reach_2.y)) / 6.2831854820251465f;
}

fn cloud_ambient_transmittance_0( cloud_6 : Clouds_0,  toLight_5 : vec3<f32>,  position_20 : vec3<f32>,  n_43 : vec3<f32>) -> f32
{
    var centre_2 : vec3<f32> = cloud_6.offset_0 - position_20;
    var _S629 : bool = (all((((abs(centre_2)) < (cloud_6.radius_0)))));
    var _S630 : f32 = 0.0099999997764825821f * min(min(cloud_6.radius_0.x, cloud_6.radius_0.y), cloud_6.radius_0.z);
    var face_3 : i32 = i32(0);
    var lost_0 : f32 = 0.0f;
    loop
    {
        if((face_3 < i32(6)))
        {
        }
        else
        {
            break;
        }
        var axis_5 : i32 = face_3 / i32(2);
        var across_11 : i32 = (axis_5 + i32(1)) % i32(3);
        var along_7 : i32 = (axis_5 + i32(2)) % i32(3);
        var side_2 : f32;
        if((face_3 % i32(2)) == i32(0))
        {
            side_2 = 1.0f;
        }
        else
        {
            side_2 = -1.0f;
        }
        var _S631 : f32 = side_2 * centre_2[axis_5];
        var _S632 : f32;
        if(_S629)
        {
            _S632 = cloud_6.radius_0[axis_5];
        }
        else
        {
            _S632 = - cloud_6.radius_0[axis_5];
        }
        var distance_10 : f32 = _S631 + _S632;
        if((distance_10 <= 0.0f))
        {
            face_3 = face_3 + i32(1);
            continue;
        }
        var _S633 : f32 = max(distance_10, _S630);
        var middle_3 : vec2<f32> = vec2<f32>(centre_2[across_11], centre_2[along_7]);
        var half_0 : vec2<f32> = vec2<f32>(cloud_6.radius_0[across_11], cloud_6.radius_0[along_7]);
        var lo_2 : vec2<f32> = middle_3 - half_0;
        var hi_2 : vec2<f32> = middle_3 + half_0;
        var share_8 : f32 = cloud_corner_share_0(hi_2, _S633) - cloud_corner_share_0(vec2<f32>(lo_2.x, hi_2.y), _S633) - cloud_corner_share_0(vec2<f32>(hi_2.x, lo_2.y), _S633) + cloud_corner_share_0(lo_2, _S633);
        var _S634 : vec2<f32> = vec2<f32>(_S633);
        var _S635 : vec2<f32> = atan(lo_2 / _S634);
        var _S636 : vec2<f32> = atan(hi_2 / _S634);
        var i_13 : i32 = i32(0);
        var seen_8 : f32 = 0.0f;
        var faceLost_0 : f32 = 0.0f;
        loop
        {
            if((i_13 < i32(9)))
            {
            }
            else
            {
                break;
            }
            var slope_2 : vec2<f32> = tan(mix(_S635, _S636, (vec2<f32>(f32(i_13 % i32(3)), f32(i_13 / i32(3))) + vec2<f32>(0.5f)) / vec2<f32>(3.0f)));
            var towards_0 : vec3<f32>;
            if(axis_5 == i32(0))
            {
                towards_0 = vec3<f32>(side_2, slope_2.x, slope_2.y);
            }
            else
            {
                if(axis_5 == i32(1))
                {
                    towards_0 = vec3<f32>(slope_2.y, side_2, slope_2.x);
                }
                else
                {
                    towards_0 = vec3<f32>(slope_2.x, slope_2.y, side_2);
                }
            }
            var stretch_7 : vec2<f32> = vec2<f32>(1.0f) + slope_2 * slope_2;
            var reach_3 : f32 = dot(towards_0, towards_0);
            var weight_3 : f32 = stretch_7.x * stretch_7.y / (reach_3 * reach_3);
            var seen_9 : f32 = seen_8 + weight_3;
            var _S637 : f32 = max(dot(n_43, towards_0), 0.0f);
            if((_S637 > 0.0f))
            {
                faceLost_0 = faceLost_0 + weight_3 * _S637 * (1.0f - cloud_sky_transmittance_0(cloud_6, toLight_5, position_20, normalize(towards_0)));
            }
            i_13 = i_13 + i32(1);
            seen_8 = seen_9;
        }
        lost_0 = lost_0 + share_8 * faceLost_0 / seen_8;
        face_3 = face_3 + i32(1);
    }
    return 1.0f - saturate(lost_0);
}

fn traced_ambient_0( s_41 : TracedSurface_0,  v_54 : vec3<f32>,  energy_39 : vec2<f32>) -> vec3<f32>
{
    var _S638 : bool = (traceFrame_0.lights_0.y) != u32(0);
    var _S639 : f32 = traceFrame_0.sky_turn_0.x;
    var _S640 : vec3<f32> = traceFrame_0.sky_ground_0.xyz;
    var grid_4 : SkyVisibilityGrid_0;
    grid_4.across_1 = traceFrame_0.seen_0.across_1;
    grid_4.up_0 = traceFrame_0.seen_0.up_0;
    grid_4.along_0 = traceFrame_0.seen_0.along_0;
    grid_4.extent_cell_0 = traceFrame_0.seen_0.extent_cell_0;
    var _S641 : vec3<f32> = layered_ambient_1(_S638, _S639, _S640, grid_4, s_41.position_0, s_41.normal_0, v_54, s_41.albedo_0, s_41.metallic_0, s_41.roughness_0, hit_reflectance_0(s_41), energy_39, s_41.layers_0);
    var clouds_0 : f32;
    if(((traceFrame_0.cloud_shadow_gate_0.x) >= 0.5f))
    {
        var scene_10 : CloudParams_0;
        scene_10.cloudMeshScale_0 = traceFrame_0.cloud_params_0.cloudMeshScale_0;
        scene_10.cloudMeshOffset_0 = traceFrame_0.cloud_params_0.cloudMeshOffset_0;
        scene_10.cloudParameters_0 = traceFrame_0.cloud_params_0.cloudParameters_0;
        scene_10.cloudLightMarch_0 = traceFrame_0.cloud_params_0.cloudLightMarch_0;
        clouds_0 = cloud_ambient_transmittance_0(clouds_from_0(scene_10), traceFrame_0.light_dir_0.xyz, s_41.position_0, s_41.normal_0);
    }
    else
    {
        clouds_0 = 1.0f;
    }
    return vec3<f32>((traceFrame_0.light_radiance_0.w * s_41.occlusion_0 * clouds_0)) * _S641;
}

fn ray_traced_light_0( s_42 : TracedSurface_0,  v_55 : vec3<f32>,  energy_40 : vec2<f32>,  pixel_10 : vec2<u32>,  medium_12 : vec3<f32>) -> vec3<f32>
{
    if(s_42.unlit_0)
    {
        return s_42.albedo_0;
    }
    return direct_light_0(s_42, v_55, energy_40, (f32(bayer_rank_0(pixel_10)) + 0.5f) / 64.0f, medium_12) + traced_ambient_0(s_42, v_55, energy_40) + s_42.emissive_0 * vec3<f32>(coat_transmission_0(s_42.layers_0));
}

fn through_far_air_0( fog_13 : Fog_0,  color_4 : vec3<f32>,  position_21 : vec3<f32>) -> vec3<f32>
{
    if(((fog_13.far_takes_1.x) <= 0.0f))
    {
        return color_4;
    }
    var way_2 : vec3<f32> = position_21 - fog_13.eye_1;
    var distance_11 : f32 = length(way_2);
    var left_11 : vec3<f32> = far_air_left_0(fog_13, distance_11);
    return hdr_safe_0(color_4 * left_11 + far_air_light_0(fog_13, way_2 / vec3<f32>(distance_11)) * (vec3<f32>(1.0f) - left_11));
}

fn fog_place_0( fog_14 : Fog_0,  position_22 : vec3<f32>) -> vec3<f32>
{
    var way_3 : vec3<f32> = position_22 - fog_14.eye_1;
    var depth_9 : f32 = dot(way_3, fog_14.axis_3);
    var aside_5 : vec3<f32> = way_3 / vec3<f32>(depth_9) - fog_14.corner_1;
    return vec3<f32>(dot(aside_5, fog_14.across_7.xyz) * fog_14.across_7.w, dot(aside_5, fog_14.down_2.xyz) * fog_14.down_2.w, log(1.0f + (exp(3.0f) - 1.0f) * saturate(depth_9 / max(fog_14.reach_0, 9.99999997475242708e-07f))) / 3.0f * 0.9921875f);
}

fn TracerFogVolume_sunlit_0( place_8 : vec3<f32>) -> f32
{
    return (textureSampleLevel((tracerFogVolume_0), (tracerIblSampler_0), (place_8), (0.0f))).x;
}

fn fogged_0( fog_15 : Fog_0,  color_5 : vec3<f32>,  position_23 : vec3<f32>) -> vec3<f32>
{
    if(((fog_15.density_2) <= 0.0f))
    {
        return color_5;
    }
    var way_4 : vec3<f32> = position_23 - fog_15.eye_1;
    var distance_12 : f32 = length(way_4);
    var dir_21 : vec3<f32> = way_4 / vec3<f32>(distance_12);
    var _S642 : f32 = dir_21.y;
    var left_12 : f32 = exp(- fog_optical_depth_0(fog_15, _S642, distance_12));
    var sunlit_4 : f32;
    var left_within_0 : f32;
    if(((fog_15.reach_0) > 0.0f))
    {
        var _S643 : f32 = exp(- fog_optical_depth_0(fog_15, _S642, distance_12 * min(fog_15.reach_0 / dot(way_4, fog_15.axis_3), 1.0f)));
        sunlit_4 = TracerFogVolume_sunlit_0(fog_place_0(fog_15, position_23));
        left_within_0 = _S643;
    }
    else
    {
        sunlit_4 = 1.0f;
        left_within_0 = 1.0f;
    }
    return hdr_safe_0(color_5 * vec3<f32>(left_12) + fog_15.sky_4 * vec3<f32>((1.0f - left_12)) + fog_glow_0(fog_15, dir_21) * vec3<f32>((sunlit_4 * (1.0f - left_within_0) + left_within_0 - left_12)));
}

fn seen_at_0( fog_16 : Fog_0,  color_6 : vec3<f32>,  position_24 : vec3<f32>) -> vec3<f32>
{
    return fogged_0(fog_16, through_far_air_0(fog_16, color_6, position_24), position_24);
}

fn ray_traced_light_1( s_43 : TracedSurface_0,  v_56 : vec3<f32>,  energy_41 : vec2<f32>,  pixel_11 : vec2<u32>,  medium_13 : vec3<f32>) -> vec3<f32>
{
    if(s_43.unlit_0)
    {
        return s_43.albedo_0;
    }
    return direct_light_1(s_43, v_56, energy_41, (f32(bayer_rank_0(pixel_11)) + 0.5f) / 64.0f, medium_13) + traced_ambient_0(s_43, v_56, energy_41) + s_43.emissive_0 * vec3<f32>(coat_transmission_0(s_43.layers_0));
}

fn pixel_ray_0( pixel_12 : vec2<f32>) -> TraceRay_0
{
    var camera_4 : CameraRay_0 = camera_ray_through_pixel_0(mat4x4<f32>(traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(0)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(1)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(2)], traceFrame_0.inv_view_proj_0.data_0[i32(0)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(1)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(2)][i32(3)], traceFrame_0.inv_view_proj_0.data_0[i32(3)][i32(3)]), pixel_12, vec2<f32>(traceFrame_0.size_0.xy));
    var ray_36 : TraceRay_0;
    ray_36.origin_1 = camera_4.origin_7;
    ray_36.tmin_1 = 0.0f;
    ray_36.direction_1 = camera_4.direction_19;
    ray_36.tmax_1 = camera_4.length_1;
    ray_36.blends_2 = u32(0);
    return ray_36;
}

fn sky_behind_glass_0( fog_17 : Fog_0,  dir_22 : vec3<f32>) -> vec3<f32>
{
    var mode_6 : f32 = f32(traceFrame_0.lights_0.w);
    var sun_9 : vec3<f32> = traceFrame_0.light_dir_0.xyz;
    var image_1 : vec3<f32>;
    if(sky_is_computed_0(mode_6))
    {
        image_1 = computed_sky_0(dir_22, sun_9, traceFrame_0.light_radiance_0.xyz, traceFrame_0.sky_turn_0.y);
    }
    else
    {
        image_1 = (textureSampleLevel((tracerSkybox_0), (tracerIblSampler_0), (turn_about_up_0(dir_22, traceFrame_0.sky_turn_0.x)), (0.0f))).xyz;
    }
    var _S644 : vec3<f32> = drawn_sky_0(mode_6, image_1, dir_22, sun_9, traceFrame_0.light_dir_0.w);
    return fogged_0(fog_17, _S644, fog_17.eye_1 + dir_22 * vec3<f32>(fog_sky_distance_0(fog_17)));
}

fn looks_through_0( s_44 : TracedSurface_0) -> bool
{
    var _S645 : bool;
    if(!s_44.unlit_0)
    {
        _S645 = ((s_44.layers_0.transmission_0) > 0.0f);
    }
    else
    {
        _S645 = false;
    }
    if(_S645)
    {
        _S645 = (s_44.coverage_0) == 1.0f;
    }
    else
    {
        _S645 = false;
    }
    return _S645;
}

fn toward_eye_0( s_45 : ptr<function, TracedSurface_0>,  v_57 : vec3<f32>) -> vec2<f32>
{
    var _S646 : bool;
    if((((*s_45).layers_0.transmission_0) > 0.0f))
    {
        _S646 = ((dot((*s_45).normal_0, v_57)) < 9.9999997473787516e-05f);
    }
    else
    {
        _S646 = false;
    }
    if(_S646)
    {
        (*s_45).normal_0 = (*s_45).face_normal_0;
    }
    var layers_47 : SurfaceLayers_0 = (*s_45).layers_0;
    var energy_42 : vec2<f32> = layers_toward_0(&(layers_47), (*s_45).normal_0, v_57, (*s_45).roughness_0);
    film_toward_0(&(layers_47), surface_reflectance_0((*s_45).albedo_0, (*s_45).metallic_0, (*s_45).dielectric_0), (*s_45).normal_0, v_57);
    (*s_45).layers_0 = layers_47;
    return energy_42;
}

fn ndc_depth_0( ray_37 : TraceRay_0,  hit_16 : TraceHit_0) -> f32
{
    if((hit_16.instance_0) == u32(4294967295))
    {
        return 0.0f;
    }
    var clip_1 : vec4<f32> = (((vec4<f32>(ray_37.origin_1 + ray_37.direction_1 * vec3<f32>(hit_16.t_0), 1.0f)) * (mat4x4<f32>(traceFrame_0.view_proj_0.data_0[i32(0)][i32(0)], traceFrame_0.view_proj_0.data_0[i32(1)][i32(0)], traceFrame_0.view_proj_0.data_0[i32(2)][i32(0)], traceFrame_0.view_proj_0.data_0[i32(3)][i32(0)], traceFrame_0.view_proj_0.data_0[i32(0)][i32(1)], traceFrame_0.view_proj_0.data_0[i32(1)][i32(1)], traceFrame_0.view_proj_0.data_0[i32(2)][i32(1)], traceFrame_0.view_proj_0.data_0[i32(3)][i32(1)], traceFrame_0.view_proj_0.data_0[i32(0)][i32(2)], traceFrame_0.view_proj_0.data_0[i32(1)][i32(2)], traceFrame_0.view_proj_0.data_0[i32(2)][i32(2)], traceFrame_0.view_proj_0.data_0[i32(3)][i32(2)], traceFrame_0.view_proj_0.data_0[i32(0)][i32(3)], traceFrame_0.view_proj_0.data_0[i32(1)][i32(3)], traceFrame_0.view_proj_0.data_0[i32(2)][i32(3)], traceFrame_0.view_proj_0.data_0[i32(3)][i32(3)]))));
    return saturate(clip_1.z / clip_1.w);
}

fn glass_colors_0( layers_48 : SurfaceLayers_0) -> u32
{
    var _S647 : u32;
    if(((layers_48.dispersion_0) > 0.0f))
    {
        _S647 = u32(3);
    }
    else
    {
        _S647 = u32(1);
    }
    return _S647;
}

fn glass_draw_0( ray_38 : u32,  turn_5 : f32) -> vec2<f32>
{
    var _S648 : f32 = f32(ray_38);
    return vec2<f32>((_S648 + fract(64.0f * turn_5 * 0.6180340051651001f)) / 8.0f, fract(_S648 * 0.6180340051651001f + turn_5));
}

struct GlassWay_0
{
     origin_11 : vec3<f32>,
     direction_22 : vec3<f32>,
     left_13 : vec3<f32>,
     crossed_3 : bool,
     absorption_5 : vec3<f32>,
};

fn behind_glass_0( s_46 : TracedSurface_0,  v_58 : vec3<f32>,  energy_43 : vec2<f32>,  u_21 : vec2<f32>,  color_7 : u32) -> GlassWay_0
{
    var _S649 : TracedSurface_0 = s_46;
    var layers_49 : SurfaceLayers_0 = _S649.layers_0;
    var _S650 : bool;
    if(((layers_49.dispersion_0) > 0.0f))
    {
        _S650 = (color_7 < u32(3));
    }
    else
    {
        _S650 = false;
    }
    if(_S650)
    {
        take_color_0(&(layers_49), color_7);
        glass_toward_0(&(layers_49), _S649.normal_0, v_58);
        _S649.layers_0 = layers_49;
    }
    _S649.dielectric_0 = dielectric_seen_0(_S649.dielectric_0, layers_49, _S649.normal_0);
    var way_5 : GlassWay_0;
    way_5.left_13 = vec3<f32>(1.0f);
    way_5.crossed_3 = false;
    way_5.absorption_5 = layers_49.absorption_0;
    if(((dot(layers_49.through_0, layers_49.through_0)) > 0.0f))
    {
        way_5.left_13 = through_share_0(_S649.albedo_0, _S649.metallic_0, hit_reflectance_0(_S649), energy_43, layers_49) * vec3<f32>(layers_transmission_0(layers_49));
        way_5.direction_22 = through_direction_0(_S649.normal_0, layers_49, u_21);
        way_5.crossed_3 = ((layers_49.thickness_0) > 0.0f);
    }
    else
    {
        way_5.direction_22 = reflect(- v_58, _S649.normal_0);
    }
    way_5.origin_11 = ray_start_0(_S649, way_5.direction_22);
    return way_5;
}

fn ray_trace_pixel_0( pixel_13 : vec2<u32>) -> vec4<f32>
{
    var color_8 : vec3<f32>;
    var _S651 : vec2<f32> = vec2<f32>(pixel_13) + vec2<f32>(0.5f);
    var eye_2 : TraceRay_0 = pixel_ray_0(_S651);
    eye_2.blends_2 = u32(2);
    var _S652 : RayCone_0 = pixel_cone_0(CameraRay_x24init_0(eye_2.origin_1, eye_2.direction_1, eye_2.tmax_1), _S651, traceFrame_0.cloud_shadow_gate_0.w);
    var _S653 : Fog_0 = fog_unpack_0();
    var _S654 : f32 = (f32(bayer_rank_0(pixel_13)) + 0.5f) / 64.0f;
    var _S655 : vec3<f32> = vec3<f32>(0.0f);
    var rays_0 : u32 = u32(1);
    var depth_10 : f32 = 0.0f;
    var colors_0 : u32 = u32(1);
    var i_14 : u32 = u32(0);
    var color_9 : vec3<f32> = _S655;
    loop
    {
        if((i_14 < rays_0))
        {
        }
        else
        {
            break;
        }
        var ray_39 : TraceRay_0 = eye_2;
        var _S656 : vec3<f32> = vec3<f32>(1.0f);
        var _S657 : u32 = i_14 % u32(3);
        var air_1 : vec3<f32> = _S655;
        var cone_8 : RayCone_0 = _S652;
        var medium_14 : vec3<f32> = _S655;
        var walked_3 : f32 = 0.0f;
        var shared_2 : bool = true;
        var depth_11 : f32 = depth_10;
        var channel_2 : u32 = _S657;
        var colors_1 : u32 = colors_0;
        var rays_1 : u32 = rays_0;
        var layer_0 : u32 = u32(0);
        var left_14 : vec3<f32> = _S656;
        var color_10 : vec3<f32> = color_9;
        loop
        {
            if((layer_0 < u32(8)))
            {
            }
            else
            {
                depth_10 = depth_11;
                color_8 = color_10;
                break;
            }
            var hit_17 : TraceHit_0 = trace_closest_0(ray_39);
            if((hit_17.instance_0) == u32(4294967295))
            {
                if((layer_0 > u32(0)))
                {
                    color_8 = color_10 + left_14 * max(sky_behind_glass_0(_S653, ray_39.direction_1) - air_1, _S655);
                }
                else
                {
                    color_8 = color_10;
                }
                depth_10 = depth_11;
                break;
            }
            var _S658 : TracedSurface_0 = shade_hit_1(ray_39, hit_17, cone_8);
            var s_47 : TracedSurface_0 = _S658;
            var left_15 : vec3<f32> = left_14 * body_left_0(medium_14, hit_17.t_0 - walked_3);
            var glass_5 : bool = looks_through_0(_S658);
            var _S659 : bool;
            if(glass_5)
            {
                _S659 = true;
            }
            else
            {
                _S659 = (layer_0 + u32(1)) == u32(8);
            }
            var covered_0 : f32;
            if(_S659)
            {
                covered_0 = 1.0f;
            }
            else
            {
                covered_0 = s_47.coverage_0;
            }
            var energy_44 : vec2<f32> = toward_eye_0(&(s_47), - ray_39.direction_1);
            var _S660 : bool;
            if(((s_47.layers_0.bend_0) >= 1.0f))
            {
                if(i_14 == u32(0))
                {
                    _S660 = true;
                }
                else
                {
                    _S660 = !shared_2;
                }
            }
            else
            {
                _S660 = false;
            }
            if(_S660)
            {
                color_8 = color_10 + left_15 * vec3<f32>(covered_0) * max(seen_at_0(_S653, ray_traced_light_1(s_47, - ray_39.direction_1, energy_44, pixel_13, medium_14), s_47.position_0) - air_1, _S655);
            }
            else
            {
                color_8 = color_10;
            }
            var depth_12 : f32;
            var shared_3 : bool;
            if(i_14 == u32(0))
            {
                if(!glass_5)
                {
                    shared_3 = (covered_0 > 0.5f);
                }
                else
                {
                    shared_3 = false;
                }
                var _S661 : bool;
                if(shared_3)
                {
                    _S661 = (depth_11 <= 9.99999971718068537e-10f);
                }
                else
                {
                    _S661 = false;
                }
                if(_S661)
                {
                    depth_12 = ndc_depth_0(ray_39, hit_17);
                }
                else
                {
                    depth_12 = 9.99999971718068537e-10f;
                }
                depth_12 = max(depth_11, depth_12);
            }
            else
            {
                depth_12 = depth_11;
            }
            if(!glass_5)
            {
                var left_16 : vec3<f32> = left_15 * vec3<f32>((1.0f - covered_0));
                if(covered_0 == 1.0f)
                {
                    depth_10 = depth_12;
                    break;
                }
                ray_39.tmin_1 = behind_blend_0(hit_17.t_0);
                walked_3 = hit_17.t_0;
                left_14 = left_16;
                var _S662 : u32 = layer_0 + u32(1);
                depth_11 = depth_12;
                layer_0 = _S662;
                color_10 = color_8;
                continue;
            }
            var colors_2 : u32;
            var channel_3 : u32;
            var rays_2 : u32;
            var left_17 : vec3<f32>;
            if(shared_2)
            {
                var colors_3 : u32 = glass_colors_0(s_47.layers_0);
                if((colors_3 > u32(1)))
                {
                    colors_2 = channel_2;
                }
                else
                {
                    colors_2 = u32(3);
                }
                if(((s_47.layers_0.through_alpha_0) > 0.0f))
                {
                    channel_3 = u32(8);
                }
                else
                {
                    channel_3 = u32(1);
                }
                var rays_3 : u32 = colors_3 * channel_3;
                var left_18 : vec3<f32> = left_15 * (only_color_0(colors_2) * vec3<f32>((f32(colors_3) / f32(rays_3))));
                var _S663 : u32 = colors_2;
                colors_2 = colors_3;
                channel_3 = _S663;
                shared_3 = false;
                rays_2 = rays_3;
                left_17 = left_18;
            }
            else
            {
                colors_2 = colors_1;
                channel_3 = channel_2;
                shared_3 = shared_2;
                rays_2 = rays_1;
                left_17 = left_15;
            }
            var _S664 : vec3<f32> = seen_at_0(_S653, _S655, s_47.position_0);
            var _S665 : TracedSurface_0 = s_47;
            var _S666 : vec3<f32> = - ray_39.direction_1;
            var _S667 : u32 = i_14 / colors_2;
            var way_6 : GlassWay_0 = behind_glass_0(_S665, _S666, energy_44, glass_draw_0(_S667, _S654), channel_3);
            var left_19 : vec3<f32> = left_17 * way_6.left_13;
            var _S668 : vec3<f32>;
            if(way_6.crossed_3)
            {
                _S668 = way_6.absorption_5;
            }
            else
            {
                _S668 = medium_14;
            }
            var cone_9 : RayCone_0 = bounced_cone_0(cone_8, hit_17.t_0, 9.99999995904e+11f);
            var next_3 : TracedSegment_0 = TracedSegment_x24init_0(way_6.origin_11, 0.0010000000474974513f, way_6.direction_22, 10000.0f, cone_9, u32(2));
            var ray_40 : TraceRay_0;
            ray_40.origin_1 = next_3.origin_0;
            ray_40.tmin_1 = next_3.tmin_0;
            ray_40.direction_1 = next_3.direction_0;
            ray_40.tmax_1 = next_3.tmax_0;
            ray_40.blends_2 = next_3.blends_1;
            ray_39 = ray_40;
            air_1 = _S664;
            cone_8 = cone_9;
            medium_14 = _S668;
            walked_3 = 0.0f;
            shared_2 = shared_3;
            channel_2 = channel_3;
            colors_1 = colors_2;
            rays_1 = rays_2;
            left_14 = left_19;
            var _S662 : u32 = layer_0 + u32(1);
            depth_11 = depth_12;
            layer_0 = _S662;
            color_10 = color_8;
        }
        var _S669 : u32 = i_14 + u32(1);
        rays_0 = rays_1;
        colors_0 = colors_1;
        i_14 = _S669;
        color_9 = color_8;
    }
    return vec4<f32>(color_9, depth_10);
}

@compute
@workgroup_size(8, 8, 1)
fn cs_ray_trace(@builtin(global_invocation_id) id_0 : vec3<u32>)
{
    var pixel_14 : vec2<u32>;
    var _S670 : bool = tile_pixel_0(id_0.xy, &(pixel_14));
    if(!_S670)
    {
        return;
    }
    var traced_5 : vec4<f32> = ray_trace_pixel_0(pixel_14);
    traceAccumulation_0[pixel_index_0(pixel_14)] = vec4<f32>(hdr_safe_0(traced_5.xyz), traced_5.w);
    return;
}

fn ray_trace_solid_pixel_0( pixel_15 : vec2<u32>) -> vec4<f32>
{
    var _S671 : vec2<f32> = vec2<f32>(pixel_15) + vec2<f32>(0.5f);
    var ray_41 : TraceRay_0 = pixel_ray_0(_S671);
    var hit_18 : TraceHit_0 = trace_closest_0(ray_41);
    if((hit_18.instance_0) == u32(4294967295))
    {
        return vec4<f32>(0.0f, 0.0f, 0.0f, 0.0f);
    }
    var s_48 : TracedSurface_0 = shade_hit_1(ray_41, hit_18, pixel_cone_0(CameraRay_x24init_0(ray_41.origin_1, ray_41.direction_1, ray_41.tmax_1), _S671, traceFrame_0.cloud_shadow_gate_0.w));
    var _S672 : vec3<f32> = - ray_41.direction_1;
    var energy_45 : vec2<f32> = toward_eye_0(&(s_48), _S672);
    return vec4<f32>(seen_at_0(fog_unpack_0(), ray_traced_light_0(s_48, _S672, energy_45, pixel_15, vec3<f32>(0.0f)), s_48.position_0), ndc_depth_0(ray_41, hit_18));
}

@compute
@workgroup_size(8, 8, 1)
fn cs_ray_trace_solid(@builtin(global_invocation_id) id_1 : vec3<u32>)
{
    var pixel_16 : vec2<u32>;
    var _S673 : bool = tile_pixel_0(id_1.xy, &(pixel_16));
    if(!_S673)
    {
        return;
    }
    var traced_6 : vec4<f32> = ray_trace_solid_pixel_0(pixel_16);
    traceAccumulation_0[pixel_index_0(pixel_16)] = vec4<f32>(hdr_safe_0(traced_6.xyz), traced_6.w);
    return;
}

@compute
@workgroup_size(8, 8, 1)
fn cs_path_trace(@builtin(global_invocation_id) id_2 : vec3<u32>)
{
    path_trace_thread_1(id_2.xy);
    return;
}

@compute
@workgroup_size(8, 8, 1)
fn cs_path_trace_plain(@builtin(global_invocation_id) id_3 : vec3<u32>)
{
    path_trace_thread_0(id_3.xy);
    return;
}

