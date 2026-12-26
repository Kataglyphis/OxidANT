@binding(0) @group(0) var<storage, read> vectorInputs_0 : array<u32>;

@binding(1) @group(0) var<storage, read_write> vectorOutputs_0 : array<u32>;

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

struct PunctualLight_0
{
     position_1 : vec3<f32>,
     kind_0 : f32,
     radiance_0 : vec3<f32>,
     range_0 : f32,
     direction_0 : vec3<f32>,
     cos_inner_0 : f32,
     cos_outer_0 : f32,
};

struct FogParams_0
{
     air_0 : vec4<f32>,
     sky_0 : vec4<f32>,
     eye_0 : vec4<f32>,
     axis_0 : vec4<f32>,
     corner_0 : vec4<f32>,
     across_0 : vec4<f32>,
     down_0 : vec4<f32>,
     to_sun_0 : vec4<f32>,
     sun_0 : vec4<f32>,
     far_takes_0 : vec4<f32>,
     far_molecules_0 : vec4<f32>,
     far_haze_0 : vec4<f32>,
     far_glow_0 : vec4<f32>,
};

struct FloorScene_0
{
     floor_0 : TracedSurface_0,
     sun_l_0 : vec3<f32>,
     sun_rad_0 : vec3<f32>,
     light_0 : PunctualLight_0,
     lights_0 : u32,
     furnace_0 : vec4<f32>,
     sun_t_0 : f32,
     sun_tan_0 : f32,
     air_1 : FogParams_0,
     table_edge_0 : u32,
     table_yaw_0 : f32,
     lamp_0 : vec3<f32>,
};

fn FloorScene_sky_table_edge_0( this_0 : FloorScene_0) -> u32
{
    return this_0.table_edge_0;
}

fn FloorScene_sky_table_yaw_0( this_1 : FloorScene_0) -> f32
{
    return this_1.table_yaw_0;
}

fn turn_about_up_0( dir_0 : vec3<f32>,  yaw_0 : f32) -> vec3<f32>
{
    var c_0 : f32 = cos(yaw_0);
    var s_0 : f32 = sin(yaw_0);
    var _S1 : f32 = dir_0.x;
    var _S2 : f32 = dir_0.z;
    return vec3<f32>(c_0 * _S1 + s_0 * _S2, dir_0.y, c_0 * _S2 - s_0 * _S1);
}

struct CubePlace_0
{
     face_0 : u32,
     uv_0 : vec2<f32>,
};

fn cube_place_0( dir_1 : vec3<f32>) -> CubePlace_0
{
    var along_0 : vec3<f32> = abs(dir_1);
    var o_0 : CubePlace_0;
    var _S3 : f32 = along_0.x;
    var _S4 : f32 = along_0.y;
    var _S5 : bool;
    if((_S3 >= _S4))
    {
        _S5 = (_S3 >= (along_0.z));
    }
    else
    {
        _S5 = false;
    }
    var _S6 : u32;
    var _S7 : f32;
    var at_0 : vec2<f32>;
    if(_S5)
    {
        var _S8 : bool = ((dir_1.x) > 0.0f);
        if(_S8)
        {
            _S6 = u32(0);
        }
        else
        {
            _S6 = u32(1);
        }
        o_0.face_0 = _S6;
        if(_S8)
        {
            _S7 = - dir_1.z;
        }
        else
        {
            _S7 = dir_1.z;
        }
        at_0 = vec2<f32>(_S7, - dir_1.y) / vec2<f32>(_S3);
    }
    else
    {
        var _S9 : f32 = along_0.z;
        if((_S4 >= _S9))
        {
            var _S10 : bool = ((dir_1.y) > 0.0f);
            if(_S10)
            {
                _S6 = u32(2);
            }
            else
            {
                _S6 = u32(3);
            }
            o_0.face_0 = _S6;
            var _S11 : f32 = dir_1.x;
            if(_S10)
            {
                _S7 = dir_1.z;
            }
            else
            {
                _S7 = - dir_1.z;
            }
            at_0 = vec2<f32>(_S11, _S7) / vec2<f32>(_S4);
        }
        else
        {
            var _S12 : bool = ((dir_1.z) > 0.0f);
            if(_S12)
            {
                _S6 = u32(4);
            }
            else
            {
                _S6 = u32(5);
            }
            o_0.face_0 = _S6;
            if(_S12)
            {
                _S7 = dir_1.x;
            }
            else
            {
                _S7 = - dir_1.x;
            }
            at_0 = vec2<f32>(_S7, - dir_1.y) / vec2<f32>(_S9);
        }
    }
    var _S13 : vec2<f32> = vec2<f32>(0.5f);
    o_0.uv_0 = _S13 * at_0 + _S13;
    return o_0;
}

fn FloorScene_table_share_0( this_2 : FloorScene_0,  index_0 : u32) -> f32
{
    return 0.25f + 0.5f * f32(index_0 % u32(5));
}

fn FloorScene_sky_table_cell_0( this_3 : FloorScene_0,  index_1 : u32) -> vec4<f32>
{
    var other_0 : u32 = (index_1 + u32(7)) % (u32(6) * this_3.table_edge_0 * this_3.table_edge_0);
    return vec4<f32>(0.25f * f32(index_1 % u32(5)), f32(other_0), FloorScene_table_share_0(this_3, index_1), FloorScene_table_share_0(this_3, other_0));
}

fn sky_cell_density_0( share_0 : f32,  uv_1 : vec2<f32>) -> f32
{
    var at_1 : vec2<f32> = vec2<f32>(2.0f) * uv_1 - vec2<f32>(1.0f);
    var squared_0 : f32 = 1.0f + dot(at_1, at_1);
    return share_0 * squared_0 * sqrt(squared_0) / 24.0f;
}

fn sky_table_pdf_0( table_0 : FloorScene_0,  dir_2 : vec3<f32>) -> f32
{
    var edge_0 : u32 = FloorScene_sky_table_edge_0(table_0);
    if(edge_0 == u32(0))
    {
        return 0.0f;
    }
    var place_0 : CubePlace_0 = cube_place_0(turn_about_up_0(dir_2, FloorScene_sky_table_yaw_0(table_0)));
    var _S14 : vec2<u32> = min(vec2<u32>(place_0.uv_0 * vec2<f32>(f32(edge_0))), vec2<u32>((edge_0 - u32(1))));
    var _S15 : vec4<f32> = FloorScene_sky_table_cell_0(table_0, (place_0.face_0 * edge_0 + _S14.y) * edge_0 + _S14.x);
    return sky_cell_density_0(_S15.z, place_0.uv_0);
}

struct SkyDraw_0
{
     direction_1 : vec3<f32>,
     pdf_0 : f32,
};

fn drawn_index_0( u_0 : f32,  count_0 : u32) -> u32
{
    return min(u32(u_0 * f32(count_0)), count_0 - u32(1));
}

fn cube_direction_0( face_1 : u32,  uv_2 : vec2<f32>) -> vec3<f32>
{
    var a_0 : f32 = 2.0f * uv_2.x - 1.0f;
    var b_0 : f32 = 1.0f - 2.0f * uv_2.y;
    var dir_3 : vec3<f32>;
    switch(face_1)
    {
    case u32(0):
        {
            dir_3 = vec3<f32>(1.0f, b_0, - a_0);
        }
    case u32(1):
        {
            dir_3 = vec3<f32>(-1.0f, b_0, a_0);
        }
    case u32(2):
        {
            dir_3 = vec3<f32>(a_0, 1.0f, - b_0);
        }
    case u32(3):
        {
            dir_3 = vec3<f32>(a_0, -1.0f, b_0);
        }
    case u32(4):
        {
            dir_3 = vec3<f32>(a_0, b_0, 1.0f);
        }
    default :
        {
            dir_3 = vec3<f32>(- a_0, b_0, -1.0f);
        }
    }
    return normalize(dir_3);
}

fn draw_sky_0( table_1 : FloorScene_0,  pick_0 : vec2<f32>,  within_0 : vec2<f32>) -> SkyDraw_0
{
    var edge_1 : u32 = FloorScene_sky_table_edge_0(table_1);
    var index_2 : u32 = drawn_index_0(pick_0.x, u32(6) * edge_1 * edge_1);
    var cell_0 : vec4<f32> = FloorScene_sky_table_cell_0(table_1, index_2);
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
    var _S16 : u32 = index_3 % edge_1;
    var _S17 : f32 = f32(_S16);
    var _S18 : u32 = row_0 % edge_1;
    var uv_3 : vec2<f32> = (vec2<f32>(_S17, f32(_S18)) + within_0) / vec2<f32>(f32(edge_1));
    var o_1 : SkyDraw_0;
    var _S19 : u32 = row_0 / edge_1;
    o_1.direction_1 = turn_about_up_0(cube_direction_0(_S19, uv_3), - FloorScene_sky_table_yaw_0(table_1));
    var _S20 : f32;
    if(kept_0)
    {
        _S20 = cell_0.z;
    }
    else
    {
        _S20 = cell_0.w;
    }
    o_1.pdf_0 = sky_cell_density_0(_S20, uv_3);
    return o_1;
}

struct EmitterPoint_0
{
     instance_0 : u32,
     triangle_0 : u32,
     barycentrics_0 : vec2<f32>,
     position_2 : vec3<f32>,
     normal_1 : vec3<f32>,
     density_0 : f32,
};

fn FloorScene_emitter_instances_0( this_4 : FloorScene_0) -> u32
{
    var _S21 : u32;
    if((any((((this_4.lamp_0) > vec3<f32>(0.0f))))))
    {
        _S21 = u32(2);
    }
    else
    {
        _S21 = u32(0);
    }
    return _S21;
}

struct EmitterCell_0
{
     keep_0 : f32,
     other_1 : u32,
     chance_0 : f32,
     item_0 : u32,
};

fn EmitterCell_x24init_0( keep_1 : f32,  other_2 : u32,  chance_1 : f32,  item_1 : u32) -> EmitterCell_0
{
    var _S22 : EmitterCell_0;
    _S22.keep_0 = keep_1;
    _S22.other_1 = other_2;
    _S22.chance_0 = chance_1;
    _S22.item_0 = item_1;
    return _S22;
}

fn FloorScene_emitter_instance_0( this_5 : FloorScene_0,  index_4 : u32) -> EmitterCell_0
{
    var _S23 : f32 = f32(index_4);
    return EmitterCell_x24init_0(_S23, u32(1), _S23, u32(0));
}

fn FloorScene_emitter_triangle_0( this_6 : FloorScene_0,  index_5 : u32) -> EmitterCell_0
{
    var head_0 : EmitterCell_0 = EmitterCell_x24init_0(0.0f, u32(0), 0.0f, u32(2));
    var first_0 : EmitterCell_0 = EmitterCell_x24init_0(0.5f, u32(1), 0.25f, u32(0));
    var second_0 : EmitterCell_0 = EmitterCell_x24init_0(1.0f, u32(1), 0.75f, u32(1));
    var _S24 : EmitterCell_0;
    if(index_5 == u32(0))
    {
        _S24 = head_0;
    }
    else
    {
        if(index_5 == u32(1))
        {
            _S24 = first_0;
        }
        else
        {
            _S24 = second_0;
        }
    }
    return _S24;
}

fn triangle_point_0( u_1 : vec2<f32>) -> vec2<f32>
{
    var _S25 : f32 = u_1.y;
    var _S26 : f32 = u_1.x;
    var _S27 : vec2<f32>;
    if((_S25 > _S26))
    {
        var _S28 : f32 = 0.5f * _S26;
        _S27 = vec2<f32>(_S28, _S25 - _S28);
    }
    else
    {
        var _S29 : f32 = 0.5f * _S25;
        _S27 = vec2<f32>(_S26 - _S29, _S29);
    }
    return _S27;
}

struct EmitterCorners_0
{
     a_1 : vec3<f32>,
     b_1 : vec3<f32>,
     c_1 : vec3<f32>,
};

fn FloorScene_emitter_corners_0( this_7 : FloorScene_0,  instance_1 : u32,  triangle_1 : u32) -> EmitterCorners_0
{
    var o_2 : EmitterCorners_0;
    o_2.a_1 = vec3<f32>(-1.5f, 3.0f, -1.5f);
    var _S30 : bool = triangle_1 == u32(0);
    var _S31 : vec3<f32>;
    if(_S30)
    {
        _S31 = vec3<f32>(1.5f, 3.0f, -1.5f);
    }
    else
    {
        _S31 = vec3<f32>(1.5f, 3.0f, 1.5f);
    }
    o_2.b_1 = _S31;
    if(_S30)
    {
        _S31 = vec3<f32>(1.5f, 3.0f, 1.5f);
    }
    else
    {
        _S31 = vec3<f32>(-1.5f, 3.0f, 1.5f);
    }
    o_2.c_1 = _S31;
    return o_2;
}

fn emitter_span_0( corners_0 : EmitterCorners_0) -> vec3<f32>
{
    return cross(corners_0.b_1 - corners_0.a_1, corners_0.c_1 - corners_0.a_1);
}

fn density_over_0( chance_2 : f32,  span_0 : vec3<f32>) -> f32
{
    return chance_2 / max(0.5f * length(span_0), 9.99999968265522539e-21f);
}

fn draw_emitter_0( table_2 : FloorScene_0,  which_0 : vec2<f32>,  part_0 : vec2<f32>,  place_1 : vec2<f32>) -> EmitterPoint_0
{
    var o_3 : EmitterPoint_0;
    var _S32 : u32 = drawn_index_0(which_0.x, FloorScene_emitter_instances_0(table_2));
    o_3.instance_0 = _S32;
    var of_instance_0 : EmitterCell_0 = FloorScene_emitter_instance_0(table_2, _S32);
    var of_instance_1 : EmitterCell_0;
    if(((which_0.y) >= (of_instance_0.keep_0)))
    {
        o_3.instance_0 = of_instance_0.other_1;
        of_instance_1 = FloorScene_emitter_instance_0(table_2, of_instance_0.other_1);
    }
    else
    {
        of_instance_1 = of_instance_0;
    }
    var first_1 : u32 = of_instance_1.item_0 + u32(1);
    var of_triangle_0 : EmitterCell_0 = FloorScene_emitter_triangle_0(table_2, first_1 + drawn_index_0(part_0.x, FloorScene_emitter_triangle_0(table_2, of_instance_1.item_0).item_0));
    var of_triangle_1 : EmitterCell_0;
    if(((part_0.y) >= (of_triangle_0.keep_0)))
    {
        of_triangle_1 = FloorScene_emitter_triangle_0(table_2, first_1 + of_triangle_0.other_1);
    }
    else
    {
        of_triangle_1 = of_triangle_0;
    }
    o_3.triangle_0 = of_triangle_1.item_0;
    var _S33 : vec2<f32> = triangle_point_0(place_1);
    o_3.barycentrics_0 = _S33;
    var corners_1 : EmitterCorners_0 = FloorScene_emitter_corners_0(table_2, o_3.instance_0, of_triangle_1.item_0);
    var _S34 : f32 = _S33.x;
    var _S35 : f32 = _S33.y;
    o_3.position_2 = corners_1.a_1 * vec3<f32>((1.0f - _S34 - _S35)) + corners_1.b_1 * vec3<f32>(_S34) + corners_1.c_1 * vec3<f32>(_S35);
    var span_1 : vec3<f32> = emitter_span_0(corners_1);
    o_3.normal_1 = span_1 / vec3<f32>(max(length(span_1), 9.99999968265522539e-21f));
    o_3.density_0 = density_over_0(of_instance_1.chance_0 * of_triangle_1.chance_0, span_1);
    return o_3;
}

struct RayCone_0
{
     width_0 : f32,
     spread_0 : f32,
};

struct TracedSegment_0
{
     origin_0 : vec3<f32>,
     tmin_0 : f32,
     direction_2 : vec3<f32>,
     tmax_0 : f32,
     cone_0 : RayCone_0,
     blends_0 : u32,
};

struct PathRng_0
{
     seed_0 : u32,
     index_6 : u32,
     dimension_0 : u32,
};

struct PathDepth_0
{
     wanted_0 : bool,
     ray_0 : TracedSegment_0,
     hit_0 : bool,
     position_3 : vec3<f32>,
     albedo_1 : vec3<f32>,
     normal_2 : vec3<f32>,
};

fn mix_bits_0( x_0 : u32) -> u32
{
    var state_0 : u32 = x_0 * u32(747796405) + u32(2891336453);
    var word_0 : u32 = ((((state_0 >> ((((state_0 >> (u32(28)))) + u32(4))))) ^ (state_0))) * u32(277803737);
    return (((word_0 >> (u32(22)))) ^ (word_0));
}

fn owen_scramble_0( x_1 : u32,  seed_1 : u32) -> u32
{
    var _S36 : u32 = reverseBits(x_1);
    var _S37 : u32 = (((_S36 ^ ((_S36 * u32(1025551850))))) + seed_1) * ((((seed_1 >> (u32(16)))) | (u32(1))));
    var _S38 : u32 = (_S37 ^ ((_S37 * u32(89287766))));
    return reverseBits((_S38 ^ ((_S38 * u32(1403136100)))));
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
    var index_8 : u32 = owen_scramble_0((*rng_0).index_6, pair_0);
    var second_1 : bool = ((((*rng_0).dimension_0) & (u32(1)))) != u32(0);
    var bits_0 : u32;
    if(second_1)
    {
        bits_0 = sobol_second_0(index_8);
    }
    else
    {
        bits_0 = reverseBits(index_8);
    }
    (*rng_0).dimension_0 = (*rng_0).dimension_0 + u32(1);
    var _S39 : u32;
    if(second_1)
    {
        _S39 = u32(2);
    }
    else
    {
        _S39 = u32(1);
    }
    return f32(owen_scramble_0(bits_0, mix_bits_0((pair_0 ^ (_S39))))) / 4.294967296e+09f;
}

fn russian_roulette_survives_0( bounce_0 : u32,  throughput_0 : ptr<function, vec3<f32>>,  rng_1 : ptr<function, PathRng_0>) -> bool
{
    if((bounce_0 < u32(3)))
    {
        return true;
    }
    var survival_0 : f32 = clamp(max((*throughput_0).x, max((*throughput_0).y, (*throughput_0).z)), 0.05000000074505806f, 0.94999998807907104f);
    var _S40 : f32 = rng_next_0(&((*rng_1)));
    if((_S40 > survival_0))
    {
        return false;
    }
    (*throughput_0) = (*throughput_0) / vec3<f32>(survival_0);
    return true;
}

fn blend_choice_0( rng_2 : PathRng_0,  ray_1 : u32) -> u32
{
    return ((mix_bits_0(((rng_2.seed_0) ^ ((mix_bits_0(((rng_2.index_6) ^ ((mix_bits_0(rng_2.dimension_0 * u32(4) + ray_1)))))))))) | (u32(4)));
}

fn FloorScene_lamp_surface_0( this_8 : FloorScene_0,  ray_2 : TracedSegment_0,  t_0 : f32) -> TracedSurface_0
{
    var s_1 : TracedSurface_0 = this_8.floor_0;
    s_1.position_0 = ray_2.origin_0 + ray_2.direction_2 * vec3<f32>(t_0);
    s_1.face_normal_0 = vec3<f32>(0.0f, -1.0f, 0.0f);
    s_1.normal_0 = - this_8.floor_0.normal_0;
    s_1.emissive_0 = this_8.lamp_0 / vec3<f32>((1.0f + ray_2.cone_0.width_0 + ray_2.cone_0.spread_0 * t_0));
    return s_1;
}

fn emitter_density_1( table_3 : FloorScene_0,  instance_2 : u32,  triangle_2 : u32) -> f32
{
    if((FloorScene_emitter_instances_0(table_3)) == u32(0))
    {
        return 0.0f;
    }
    var of_instance_2 : EmitterCell_0 = FloorScene_emitter_instance_0(table_3, instance_2);
    if(((of_instance_2.chance_0) <= 0.0f))
    {
        return 0.0f;
    }
    var _S41 : u32 = of_instance_2.item_0 + u32(1);
    var count_1 : u32 = FloorScene_emitter_triangle_0(table_3, of_instance_2.item_0).item_0;
    var low_0 : u32 = _S41;
    loop
    {
        if((count_1 > u32(1)))
        {
        }
        else
        {
            break;
        }
        var ahead_0 : u32 = count_1 / u32(2);
        var _S42 : u32 = low_0 + ahead_0;
        if(((FloorScene_emitter_triangle_0(table_3, _S42).item_0) <= triangle_2))
        {
            low_0 = _S42;
        }
        count_1 = count_1 - ahead_0;
    }
    var of_triangle_2 : EmitterCell_0 = FloorScene_emitter_triangle_0(table_3, low_0);
    if((of_triangle_2.item_0) != triangle_2)
    {
        return 0.0f;
    }
    return density_over_0(of_instance_2.chance_0 * of_triangle_2.chance_0, emitter_span_0(FloorScene_emitter_corners_0(table_3, instance_2, triangle_2)));
}

fn FloorScene_closest_0( this_9 : FloorScene_0,  ray_3 : TracedSegment_0,  s_2 : ptr<function, TracedSurface_0>) -> bool
{
    var _S43 : f32 = ray_3.origin_0.y;
    var _S44 : f32 = ray_3.direction_2.y;
    var up_0 : f32 = (3.0f - _S43) / _S44;
    var at_2 : vec3<f32> = ray_3.origin_0 + ray_3.direction_2 * vec3<f32>(up_0);
    var found_0 : bool;
    if((any((((this_9.lamp_0) > vec3<f32>(0.0f))))))
    {
        found_0 = (_S44 > 0.0f);
    }
    else
    {
        found_0 = false;
    }
    if(found_0)
    {
        found_0 = ((abs(at_2.x)) < 1.5f);
    }
    else
    {
        found_0 = false;
    }
    if(found_0)
    {
        found_0 = ((abs(at_2.z)) < 1.5f);
    }
    else
    {
        found_0 = false;
    }
    if(found_0)
    {
        found_0 = (up_0 <= (ray_3.tmax_0));
    }
    else
    {
        found_0 = false;
    }
    if(found_0)
    {
        (*s_2) = FloorScene_lamp_surface_0(this_9, ray_3, up_0);
        var _S45 : u32;
        if(((at_2.x) > (at_2.z)))
        {
            _S45 = u32(0);
        }
        else
        {
            _S45 = u32(1);
        }
        (*s_2).emitter_density_0 = emitter_density_1(this_9, u32(1), _S45);
        return true;
    }
    var t_1 : f32 = - _S43 / _S44;
    if((_S44 < 0.0f))
    {
        found_0 = (t_1 >= (ray_3.tmin_0));
    }
    else
    {
        found_0 = false;
    }
    if(found_0)
    {
        found_0 = (t_1 <= (ray_3.tmax_0));
    }
    else
    {
        found_0 = false;
    }
    (*s_2) = this_9.floor_0;
    var _S46 : vec3<f32>;
    if(found_0)
    {
        _S46 = ray_3.origin_0 + ray_3.direction_2 * vec3<f32>(t_1);
    }
    else
    {
        _S46 = vec3<f32>(0.0f);
    }
    (*s_2).position_0 = _S46;
    return found_0;
}

fn FloorScene_furnace_on_0( this_10 : FloorScene_0) -> bool
{
    return ((this_10.furnace_0.w) > 0.5f);
}

fn FloorScene_furnace_material_0( this_11 : FloorScene_0) -> vec2<f32>
{
    return this_11.furnace_0.yz;
}

fn no_layers_0() -> SurfaceLayers_0
{
    var layers_1 : SurfaceLayers_0;
    layers_1.coat_0 = 0.0f;
    layers_1.coat_roughness_0 = 0.0f;
    var _S47 : vec3<f32> = vec3<f32>(0.0f);
    layers_1.coat_normal_0 = _S47;
    var _S48 : vec2<f32> = vec2<f32>(0.0f);
    layers_1.coat_energy_0 = _S48;
    layers_1.sheen_0 = _S47;
    layers_1.sheen_roughness_0 = 0.0f;
    layers_1.sheen_seen_0 = 0.0f;
    layers_1.anisotropy_0 = 0.0f;
    layers_1.stretch_0 = _S47;
    layers_1.stretch_alpha_0 = _S48;
    return layers_1;
}

fn furnace_surface_0( scene_0 : FloorScene_0,  s_3 : TracedSurface_0) -> TracedSurface_0
{
    var _S49 : TracedSurface_0 = s_3;
    var material_0 : vec2<f32> = FloorScene_furnace_material_0(scene_0);
    _S49.albedo_0 = vec3<f32>(1.0f);
    _S49.emissive_0 = vec3<f32>(0.0f);
    _S49.unlit_0 = false;
    _S49.layers_0 = no_layers_0();
    _S49.metallic_0 = material_0.x;
    _S49.roughness_0 = clamp(material_0.y, 0.045000001788139343f, 1.0f);
    return _S49;
}

struct LightSample_0
{
     radiance_1 : vec3<f32>,
     l_0 : vec3<f32>,
     distance_0 : f32,
     blends_1 : u32,
};

struct PathFog_0
{
     left_0 : vec3<f32>,
     sky_1 : vec3<f32>,
     point_0 : TracedSurface_0,
     sun_1 : LightSample_0,
};

fn SurfaceLayers_x24init_0( coat_1 : f32,  coat_roughness_1 : f32,  coat_normal_1 : vec3<f32>,  coat_energy_1 : vec2<f32>,  sheen_1 : vec3<f32>,  sheen_roughness_1 : f32,  sheen_seen_1 : f32,  anisotropy_1 : f32,  stretch_1 : vec3<f32>,  stretch_alpha_1 : vec2<f32>) -> SurfaceLayers_0
{
    var _S50 : SurfaceLayers_0;
    _S50.coat_0 = coat_1;
    _S50.coat_roughness_0 = coat_roughness_1;
    _S50.coat_normal_0 = coat_normal_1;
    _S50.coat_energy_0 = coat_energy_1;
    _S50.sheen_0 = sheen_1;
    _S50.sheen_roughness_0 = sheen_roughness_1;
    _S50.sheen_seen_0 = sheen_seen_1;
    _S50.anisotropy_0 = anisotropy_1;
    _S50.stretch_0 = stretch_1;
    _S50.stretch_alpha_0 = stretch_alpha_1;
    return _S50;
}

fn TracedSurface_x24init_0( position_4 : vec3<f32>,  face_normal_1 : vec3<f32>,  normal_3 : vec3<f32>,  albedo_2 : vec3<f32>,  emissive_1 : vec3<f32>,  metallic_1 : f32,  dielectric_1 : vec4<f32>,  roughness_1 : f32,  occlusion_1 : f32,  coverage_1 : f32,  unlit_1 : bool,  layers_2 : SurfaceLayers_0,  emitter_density_2 : f32) -> TracedSurface_0
{
    var _S51 : TracedSurface_0;
    _S51.position_0 = position_4;
    _S51.face_normal_0 = face_normal_1;
    _S51.normal_0 = normal_3;
    _S51.albedo_0 = albedo_2;
    _S51.emissive_0 = emissive_1;
    _S51.metallic_0 = metallic_1;
    _S51.dielectric_0 = dielectric_1;
    _S51.roughness_0 = roughness_1;
    _S51.occlusion_0 = occlusion_1;
    _S51.coverage_0 = coverage_1;
    _S51.unlit_0 = unlit_1;
    _S51.layers_0 = layers_2;
    _S51.emitter_density_0 = emitter_density_2;
    return _S51;
}

fn no_path_fog_0() -> PathFog_0
{
    var o_4 : PathFog_0;
    o_4.left_0 = vec3<f32>(1.0f);
    var _S52 : vec3<f32> = vec3<f32>(0.0f);
    o_4.sky_1 = _S52;
    var _S53 : vec2<f32> = vec2<f32>(0.0f);
    o_4.point_0 = TracedSurface_x24init_0(_S52, _S52, _S52, _S52, _S52, 0.0f, vec4<f32>(0.0f), 0.0f, 0.0f, 0.0f, false, SurfaceLayers_x24init_0(0.0f, 0.0f, _S52, _S53, _S52, 0.0f, 0.0f, 0.0f, _S52, _S53), 0.0f);
    var o_5 : LightSample_0;
    o_5.radiance_1 = _S52;
    o_5.l_0 = vec3<f32>(0.0f, 1.0f, 0.0f);
    o_5.distance_0 = 0.0f;
    o_5.blends_1 = u32(0);
    o_4.sun_1 = o_5;
    return o_4;
}

struct Fog_0
{
     density_1 : f32,
     eye_height_0 : f32,
     inverse_height_0 : f32,
     reach_0 : f32,
     sky_2 : vec3<f32>,
     anisotropy_2 : f32,
     eye_1 : vec3<f32>,
     shade_0 : f32,
     axis_1 : vec3<f32>,
     corner_1 : vec3<f32>,
     across_1 : vec4<f32>,
     down_1 : vec4<f32>,
     to_sun_1 : vec3<f32>,
     sun_2 : vec3<f32>,
     far_takes_1 : vec3<f32>,
     far_molecules_1 : vec3<f32>,
     far_haze_1 : vec3<f32>,
     far_glow_1 : vec3<f32>,
};

fn fog_unpack_0( params_0 : FogParams_0) -> Fog_0
{
    var fog_0 : Fog_0;
    fog_0.density_1 = params_0.air_0.x;
    fog_0.eye_height_0 = params_0.air_0.y;
    fog_0.inverse_height_0 = params_0.air_0.z;
    fog_0.reach_0 = params_0.air_0.w;
    fog_0.sky_2 = params_0.sky_0.xyz;
    fog_0.anisotropy_2 = params_0.sky_0.w;
    fog_0.eye_1 = params_0.eye_0.xyz;
    fog_0.shade_0 = params_0.eye_0.w;
    fog_0.axis_1 = params_0.axis_0.xyz;
    fog_0.corner_1 = params_0.corner_0.xyz;
    fog_0.across_1 = params_0.across_0;
    fog_0.down_1 = params_0.down_0;
    fog_0.to_sun_1 = params_0.to_sun_0.xyz;
    fog_0.sun_2 = params_0.sun_0.xyz;
    fog_0.far_takes_1 = params_0.far_takes_0.xyz;
    fog_0.far_molecules_1 = params_0.far_molecules_0.xyz;
    fog_0.far_haze_1 = params_0.far_haze_0.xyz;
    fog_0.far_glow_1 = params_0.far_glow_0.xyz;
    return fog_0;
}

fn FloorScene_fog_0( this_12 : FloorScene_0) -> Fog_0
{
    return fog_unpack_0(this_12.air_1);
}

fn fog_sky_distance_0( fog_1 : Fog_0) -> f32
{
    return 1.0e+06f / fog_1.inverse_height_0;
}

fn far_air_left_0( fog_2 : Fog_0,  distance_1 : f32) -> vec3<f32>
{
    return exp(- fog_2.far_takes_1 * vec3<f32>(distance_1));
}

fn far_air_light_0( fog_3 : Fog_0,  dir_4 : vec3<f32>) -> vec3<f32>
{
    var cosine_0 : f32 = dot(dir_4, fog_3.to_sun_1);
    var spread_1 : f32 = 1.6400001049041748f - 1.6000000238418579f * cosine_0;
    return (fog_3.far_molecules_1 + fog_3.far_haze_1 * vec3<f32>((0.71999990940093994f / (2.6400001049041748f * spread_1 * sqrt(spread_1))))) * vec3<f32>((0.059683103114366531f * (1.0f + cosine_0 * cosine_0))) + fog_3.far_glow_1;
}

fn fog_air_0( height_0 : f32) -> f32
{
    return exp(- max(height_0, 0.0f));
}

fn fog_air_below_0( height_1 : f32) -> f32
{
    return min(height_1, 0.0f) - fog_air_0(height_1);
}

fn fog_optical_depth_0( fog_4 : Fog_0,  rise_0 : f32,  distance_2 : f32) -> f32
{
    var climb_0 : f32 = rise_0 * distance_2 * fog_4.inverse_height_0;
    var mean_0 : f32;
    if(((abs(climb_0)) < 0.0099999997764825821f))
    {
        mean_0 = fog_air_0(fog_4.eye_height_0 + 0.5f * climb_0);
    }
    else
    {
        mean_0 = (fog_air_below_0(fog_4.eye_height_0 + climb_0) - fog_air_below_0(fog_4.eye_height_0)) / climb_0;
    }
    return fog_4.density_1 * distance_2 * mean_0;
}

fn fog_distance_0( fog_5 : Fog_0,  rise_1 : f32,  depth_0 : f32) -> f32
{
    var rise_in_heights_0 : f32 = rise_1 * fog_5.inverse_height_0;
    var climb_1 : f32 = depth_0 / max(fog_5.density_1 * fog_air_0(fog_5.eye_height_0), 1.00000000317107685e-30f) * rise_in_heights_0;
    if(((abs(climb_1)) < 0.0099999997764825821f))
    {
        return depth_0 / max(fog_5.density_1 * fog_air_0(fog_5.eye_height_0 + 0.5f * climb_1), 1.00000000317107685e-30f);
    }
    var below_0 : f32 = fog_air_below_0(fog_5.eye_height_0) + depth_0 * rise_in_heights_0 / fog_5.density_1;
    var height_2 : f32;
    if((below_0 < -1.0f))
    {
        height_2 = below_0 + 1.0f;
    }
    else
    {
        height_2 = - log(max(- below_0, 1.00000000317107685e-30f));
    }
    return (height_2 - fog_5.eye_height_0) / rise_in_heights_0;
}

fn fog_drawn_distance_0( fog_6 : Fog_0,  rise_2 : f32,  distance_3 : f32,  u_2 : f32) -> f32
{
    return clamp(fog_distance_0(fog_6, rise_2, - log(max(1.0f - u_2 * (1.0f - exp(- fog_optical_depth_0(fog_6, rise_2, distance_3))), 1.00000001168609742e-07f))), 0.0f, distance_3);
}

fn FloorScene_sun_direction_0( this_13 : FloorScene_0) -> vec3<f32>
{
    return this_13.sun_l_0;
}

fn FloorScene_sun_tan_radius_0( this_14 : FloorScene_0) -> f32
{
    return this_14.sun_tan_0;
}

fn rng_next_pair_0( rng_3 : ptr<function, PathRng_0>) -> vec2<f32>
{
    (*rng_3).dimension_0 = (*rng_3).dimension_0 + ((((*rng_3).dimension_0) & (u32(1))));
    var x_7 : f32 = rng_next_0(&((*rng_3)));
    var _S54 : f32 = rng_next_0(&((*rng_3)));
    return vec2<f32>(x_7, _S54);
}

fn unit_disk_point_0( u_3 : vec2<f32>) -> vec2<f32>
{
    var angle_0 : f32 = 6.2831854820251465f * u_3.y;
    return vec2<f32>(sqrt(u_3.x)) * vec2<f32>(cos(angle_0), sin(angle_0));
}

fn orthonormal_basis_0( n_0 : vec3<f32>,  t_2 : ptr<function, vec3<f32>>,  b_2 : ptr<function, vec3<f32>>)
{
    var _S55 : f32 = n_0.z;
    var s_4 : f32;
    if((_S55 >= 0.0f))
    {
        s_4 = 1.0f;
    }
    else
    {
        s_4 = -1.0f;
    }
    var a_2 : f32 = -1.0f / (s_4 + _S55);
    var _S56 : f32 = n_0.x;
    var _S57 : f32 = n_0.y;
    var c_2 : f32 = _S56 * _S57 * a_2;
    (*t_2) = vec3<f32>(1.0f + s_4 * _S56 * _S56 * a_2, s_4 * c_2, - s_4 * _S56);
    (*b_2) = vec3<f32>(c_2, s_4 + _S57 * _S57 * a_2, - _S57);
    return;
}

fn sun_disk_direction_0( l_1 : vec3<f32>,  tan_radius_0 : f32,  at_3 : vec2<f32>) -> vec3<f32>
{
    var t_3 : vec3<f32>;
    var b_3 : vec3<f32>;
    orthonormal_basis_0(l_1, &(t_3), &(b_3));
    return normalize(l_1 + (t_3 * vec3<f32>(at_3.x) + b_3 * vec3<f32>(at_3.y)) * vec3<f32>(tan_radius_0));
}

fn drawn_sun_direction_0( scene_1 : FloorScene_0,  rng_4 : ptr<function, PathRng_0>) -> vec3<f32>
{
    var l_2 : vec3<f32> = FloorScene_sun_direction_0(scene_1);
    var tan_radius_1 : f32 = FloorScene_sun_tan_radius_0(scene_1);
    var l_3 : vec3<f32>;
    if((tan_radius_1 > 0.0f))
    {
        var _S58 : vec2<f32> = rng_next_pair_0(&((*rng_4)));
        l_3 = sun_disk_direction_0(l_2, tan_radius_1, unit_disk_point_0(_S58));
    }
    else
    {
        l_3 = l_2;
    }
    return l_3;
}

fn phase_HG_0( cosTheta_0 : f32,  g_0 : f32) -> f32
{
    var _S59 : f32 = g_0 * g_0;
    var denom_0 : f32 = 1.0f + _S59 - 2.0f * g_0 * cosTheta_0;
    return 0.07957746833562851f * ((1.0f - _S59) / (denom_0 * sqrt(denom_0)));
}

fn fog_glow_0( fog_7 : Fog_0,  dir_5 : vec3<f32>) -> vec3<f32>
{
    return fog_7.sun_2 * vec3<f32>(phase_HG_0(dot(dir_5, fog_7.to_sun_1), fog_7.anisotropy_2));
}

fn FloorScene_sun_transmittance_0( this_15 : FloorScene_0,  position_5 : vec3<f32>) -> f32
{
    return this_15.sun_t_0;
}

fn path_fog_0( scene_2 : FloorScene_0,  dir_6 : vec3<f32>,  hit_1 : bool,  position_6 : vec3<f32>,  rng_5 : ptr<function, PathRng_0>) -> PathFog_0
{
    var o_6 : PathFog_0 = no_path_fog_0();
    var fog_8 : Fog_0 = FloorScene_fog_0(scene_2);
    if(FloorScene_furnace_on_0(scene_2))
    {
        return o_6;
    }
    var distance_4 : f32;
    if(hit_1)
    {
        distance_4 = dot(position_6 - fog_8.eye_1, dir_6);
    }
    else
    {
        distance_4 = fog_sky_distance_0(fog_8);
    }
    var _S60 : bool;
    if(hit_1)
    {
        _S60 = ((fog_8.far_takes_1.x) > 0.0f);
    }
    else
    {
        _S60 = false;
    }
    if(_S60)
    {
        var _S61 : vec3<f32> = far_air_left_0(fog_8, distance_4);
        o_6.left_0 = _S61;
        o_6.sky_1 = far_air_light_0(fog_8, dir_6) * (vec3<f32>(1.0f) - _S61);
    }
    if(((fog_8.density_1) <= 0.0f))
    {
        return o_6;
    }
    var _S62 : f32 = dir_6.y;
    var left_1 : f32 = exp(- fog_optical_depth_0(fog_8, _S62, distance_4));
    var _S63 : vec3<f32> = vec3<f32>(left_1);
    o_6.left_0 = o_6.left_0 * _S63;
    var _S64 : f32 = 1.0f - left_1;
    o_6.sky_1 = o_6.sky_1 * _S63 + fog_8.sky_2 * vec3<f32>(_S64);
    var _S65 : f32 = rng_next_0(&((*rng_5)));
    var _S66 : vec3<f32> = fog_8.eye_1 + dir_6 * vec3<f32>(fog_drawn_distance_0(fog_8, _S62, distance_4, _S65));
    o_6.point_0.position_0 = _S66;
    var _S67 : vec3<f32> = drawn_sun_direction_0(scene_2, &((*rng_5)));
    o_6.sun_1.l_0 = _S67;
    o_6.sun_1.distance_0 = 10000.0f;
    o_6.sun_1.radiance_1 = fog_glow_0(fog_8, dir_6) * vec3<f32>((_S64 * FloorScene_sun_transmittance_0(scene_2, _S66)));
    return o_6;
}

fn facing_normal_0( s_5 : TracedSurface_0,  v_0 : vec3<f32>) -> vec3<f32>
{
    var _S68 : vec3<f32>;
    if(((dot(s_5.normal_0, v_0)) < 9.9999997473787516e-05f))
    {
        _S68 = s_5.face_normal_0;
    }
    else
    {
        _S68 = s_5.normal_0;
    }
    return _S68;
}

fn ggx_energy_coordinates_0( n_dot_v_0 : f32,  roughness_2 : f32) -> vec2<f32>
{
    var low_1 : vec2<f32> = vec2<f32>(pow(9.9999997473787516e-05f, 0.3333333432674408f), sqrt(0.045000001788139343f));
    return (vec2<f32>(pow(clamp(n_dot_v_0, 9.9999997473787516e-05f, 1.0f), 0.3333333432674408f), sqrt(clamp(roughness_2, 0.045000001788139343f, 1.0f))) - low_1) / (vec2<f32>(1.0f) - low_1);
}

fn ggx_energy_weights_0( f_0 : f32) -> vec4<f32>
{
    var g_1 : f32 = 1.0f - f_0;
    return vec4<f32>(g_1 * g_1 * g_1, 4.0f - 6.0f * f_0 * f_0 + 3.0f * f_0 * f_0 * f_0, 4.0f - 6.0f * g_1 * g_1 + 3.0f * g_1 * g_1 * g_1, f_0 * f_0 * f_0) / vec4<f32>(6.0f);
}

const GGX_ENERGY_COEFFICIENTS_0 : array<vec2<f32>, i32(196)> = array<vec2<f32>, i32(196)>( vec2<f32>(0.037553600966930389f, 3.0516560077667236f), vec2<f32>(0.039639599621295929f, 0.65487277507781982f), vec2<f32>(0.072967797517776489f, 0.51261270046234131f), vec2<f32>(0.17118540406227112f, 0.62788808345794678f), vec2<f32>(0.30981320142745972f, 0.50604218244552612f), vec2<f32>(0.44191190600395203f, 0.40881091356277466f), vec2<f32>(0.55946820974349976f, 0.28783369064331055f), vec2<f32>(0.65159928798675537f, 0.20042069256305695f), vec2<f32>(0.70950692892074585f, 0.12844389677047729f), vec2<f32>(0.73192507028579712f, 0.082023896276950836f), vec2<f32>(0.7161983847618103f, 0.050054199993610382f), vec2<f32>(0.66943138837814331f, 0.031127000227570534f), vec2<f32>(0.59648841619491577f, 0.01862730085849762f), vec2<f32>(0.50741302967071533f, 0.012810300104320049f), vec2<f32>(-0.0093083996325731277f, -0.050965100526809692f), vec2<f32>(0.032676901668310165f, 0.88316977024078369f), vec2<f32>(0.11045809835195541f, 0.81648111343383789f), vec2<f32>(0.20676289498806f, 0.65160852670669556f), vec2<f32>(0.32054820656776428f, 0.53221142292022705f), vec2<f32>(0.4455254077911377f, 0.40326109528541565f), vec2<f32>(0.56171208620071411f, 0.2928445041179657f), vec2<f32>(0.65319478511810303f, 0.19869279861450195f), vec2<f32>(0.71095079183578491f, 0.12985430657863617f), vec2<f32>(0.7316511869430542f, 0.081501200795173645f), vec2<f32>(0.71713531017303467f, 0.050520800054073334f), vec2<f32>(0.66998302936553955f, 0.030874399468302727f), vec2<f32>(0.59695768356323242f, 0.01905369944870472f), vec2<f32>(0.50688481330871582f, 0.011363600380718708f), vec2<f32>(0.010585299693048f, 0.99188041687011719f), vec2<f32>(0.0020731999538838863f, 0.40556570887565613f), vec2<f32>(0.058628499507904053f, 0.55259382724761963f), vec2<f32>(0.16572730243206024f, 0.58792608976364136f), vec2<f32>(0.29784908890724182f, 0.50322818756103516f), vec2<f32>(0.4318917989730835f, 0.39728268980979919f), vec2<f32>(0.55288940668106079f, 0.2878929078578949f), vec2<f32>(0.64753270149230957f, 0.19779230654239655f), vec2<f32>(0.70724570751190186f, 0.12865540385246277f), vec2<f32>(0.72979277372360229f, 0.081281803548336029f), vec2<f32>(0.71553927659988403f, 0.050132200121879578f), vec2<f32>(0.66890257596969604f, 0.030810099095106125f), vec2<f32>(0.59605568647384644f, 0.018810199573636055f), vec2<f32>(0.50637918710708618f, 0.011774799786508083f), vec2<f32>(0.045746300369501114f, 1.025954008102417f), vec2<f32>(0.037434399127960205f, 0.88119810819625854f), vec2<f32>(0.044262498617172241f, 0.52496278285980225f), vec2<f32>(0.11310549825429916f, 0.46600010991096497f), vec2<f32>(0.23485749959945679f, 0.4375700056552887f), vec2<f32>(0.37963598966598511f, 0.36149460077285767f), vec2<f32>(0.51556599140167236f, 0.27323558926582336f), vec2<f32>(0.622580885887146f, 0.18986819684505463f), vec2<f32>(0.69136160612106323f, 0.12518900632858276f), vec2<f32>(0.71929609775543213f, 0.079071700572967529f), vec2<f32>(0.70917361974716187f, 0.049000799655914307f), vec2<f32>(0.66434282064437866f, 0.029954699799418449f), vec2<f32>(0.59224581718444824f, 0.018370399251580238f), vec2<f32>(0.5022997260093689f, 0.0110470000654459f), vec2<f32>(0.1206125020980835f, 0.77379542589187622f), vec2<f32>(0.12222660332918167f, 0.83616697788238525f), vec2<f32>(0.11106769740581512f, 0.74211102724075317f), vec2<f32>(0.12635010480880737f, 0.50614690780639648f), vec2<f32>(0.20402370393276215f, 0.39524701237678528f), vec2<f32>(0.32609659433364868f, 0.32315808534622192f), vec2<f32>(0.46191799640655518f, 0.24740250408649445f), vec2<f32>(0.57957160472869873f, 0.17592360079288483f), vec2<f32>(0.66025441884994507f, 0.11711639910936356f), vec2<f32>(0.69881141185760498f, 0.074622303247451782f), vec2<f32>(0.69453942775726318f, 0.046205401420593262f), vec2<f32>(0.65352827310562134f, 0.028243200853466988f), vec2<f32>(0.582955002784729f, 0.017136299982666969f), vec2<f32>(0.49382159113883972f, 0.010423099622130394f), vec2<f32>(0.26457729935646057f, 0.79617220163345337f), vec2<f32>(0.25447279214859009f, 0.71848297119140625f), vec2<f32>(0.24372699856758118f, 0.67536389827728271f), vec2<f32>(0.22911170125007629f, 0.58072292804718018f), vec2<f32>(0.24631629884243011f, 0.4128555953502655f), vec2<f32>(0.32152768969535828f, 0.3022313117980957f), vec2<f32>(0.42885839939117432f, 0.22238540649414062f), vec2<f32>(0.53810352087020874f, 0.157231405377388f), vec2<f32>(0.6227080225944519f, 0.10510919988155365f), vec2<f32>(0.66763401031494141f, 0.067231200635433197f), vec2<f32>(0.67200499773025513f, 0.041613798588514328f), vec2<f32>(0.63588422536849976f, 0.025304500013589859f), vec2<f32>(0.56762188673019409f, 0.015184500254690647f), vec2<f32>(0.47794249653816223f, 0.0090939002111554146f), vec2<f32>(0.43767940998077393f, 0.52778768539428711f), vec2<f32>(0.43497830629348755f, 0.55565857887268066f), vec2<f32>(0.42141589522361755f, 0.53836488723754883f), vec2<f32>(0.4008432924747467f, 0.49193951487541199f), vec2<f32>(0.37870550155639648f, 0.40763860940933228f), vec2<f32>(0.38813981413841248f, 0.28910300135612488f), vec2<f32>(0.44539439678192139f, 0.20043960213661194f), vec2<f32>(0.52257758378982544f, 0.13623130321502686f), vec2<f32>(0.59163397550582886f, 0.08995489776134491f), vec2<f32>(0.63798898458480835f, 0.057067699730396271f), vec2<f32>(0.64467430114746094f, 0.035208698362112045f), vec2<f32>(0.61179417371749878f, 0.021161999553442001f), vec2<f32>(0.5443912148475647f, 0.01255400013178587f), vec2<f32>(0.45556539297103882f, 0.0071943001821637154f), vec2<f32>(0.63681560754776001f, 0.37943580746650696f), vec2<f32>(0.63195270299911499f, 0.36018449068069458f), vec2<f32>(0.62122827768325806f, 0.35363009572029114f), vec2<f32>(0.59902858734130859f, 0.34027791023254395f), vec2<f32>(0.56643378734588623f, 0.30496558547019958f), vec2<f32>(0.5314096212387085f, 0.24438419938087463f), vec2<f32>(0.52357661724090576f, 0.16980840265750885f), vec2<f32>(0.5474010705947876f, 0.11221110075712204f), vec2<f32>(0.58856910467147827f, 0.071839697659015656f), vec2<f32>(0.61636549234390259f, 0.044951301068067551f), vec2<f32>(0.61752068996429443f, 0.027303200215101242f), vec2<f32>(0.58241552114486694f, 0.016233699396252632f), vec2<f32>(0.51425069570541382f, 0.0093830004334449768f), vec2<f32>(0.42317068576812744f, 0.0054049999453127384f), vec2<f32>(0.81267541646957397f, 0.17737489938735962f), vec2<f32>(0.81089460849761963f, 0.18592619895935059f), vec2<f32>(0.80203372240066528f, 0.18450069427490234f), vec2<f32>(0.78451091051101685f, 0.17923450469970703f), vec2<f32>(0.75236481428146362f, 0.17097190022468567f), vec2<f32>(0.70702672004699707f, 0.15113990008831024f), vec2<f32>(0.65327489376068115f, 0.11831910163164139f), vec2<f32>(0.62291878461837769f, 0.080542996525764465f), vec2<f32>(0.61463671922683716f, 0.051355399191379547f), vec2<f32>(0.61291992664337158f, 0.031513098627328873f), vec2<f32>(0.59584552049636841f, 0.018898999318480492f), vec2<f32>(0.5510483980178833f, 0.011001300066709518f), vec2<f32>(0.4772191047668457f, 0.0062648002058267593f), vec2<f32>(0.38401719927787781f, 0.0033825000282377005f), vec2<f32>(0.93769299983978271f, 0.067987002432346344f), vec2<f32>(0.93442130088806152f, 0.062844499945640564f), vec2<f32>(0.92932981252670288f, 0.062490198761224747f), vec2<f32>(0.91649138927459717f, 0.062854699790477753f), vec2<f32>(0.89388298988342285f, 0.061788100749254227f), vec2<f32>(0.85349130630493164f, 0.060242399573326111f), vec2<f32>(0.79553717374801636f, 0.054342899471521378f), vec2<f32>(0.72840338945388794f, 0.042959801852703094f), vec2<f32>(0.67323261499404907f, 0.029264500364661217f), vec2<f32>(0.63030177354812622f, 0.01836870051920414f), vec2<f32>(0.58399122953414917f, 0.010949400253593922f), vec2<f32>(0.5202292799949646f, 0.0063193999230861664f), vec2<f32>(0.43539279699325562f, 0.0035077000502496958f), vec2<f32>(0.33793559670448303f, 0.0019296000245958567f), vec2<f32>(0.99163192510604858f, 0.0048468997702002525f), vec2<f32>(0.99116522073745728f, 0.0079667996615171432f), vec2<f32>(0.98792862892150879f, 0.0080693000927567482f), vec2<f32>(0.98114508390426636f, 0.0078320000320672989f), vec2<f32>(0.96755552291870117f, 0.0086650997400283813f), vec2<f32>(0.94221091270446777f, 0.0096126003190875053f), vec2<f32>(0.89904522895812988f, 0.011190500110387802f), vec2<f32>(0.83300900459289551f, 0.011757499538362026f), vec2<f32>(0.75132989883422852f, 0.010313199833035469f), vec2<f32>(0.66817468404769897f, 0.0073938998393714428f), vec2<f32>(0.58449500799179077f, 0.0046966997906565666f), vec2<f32>(0.49239379167556763f, 0.0027479999698698521f), vec2<f32>(0.39069679379463196f, 0.0015397999668493867f), vec2<f32>(0.28739228844642639f, 0.00080069998512044549f), vec2<f32>(1.0003083944320679f, 0.001324899960309267f), vec2<f32>(1.0005995035171509f, -0.0010415000142529607f), vec2<f32>(0.99918842315673828f, -0.001095099956728518f), vec2<f32>(0.99662727117538452f, -0.00078689999645575881f), vec2<f32>(0.99067902565002441f, -0.00099460000637918711f), vec2<f32>(0.9789891242980957f, -0.00078649999340996146f), vec2<f32>(0.95506691932678223f, -0.00063089997274801135f), vec2<f32>(0.90853261947631836f, -4.8499998229090124e-05f), vec2<f32>(0.83005660772323608f, 0.00064739998197183013f), vec2<f32>(0.72199207544326782f, 0.0010636999504640698f), vec2<f32>(0.59814202785491943f, 0.00094429997261613607f), vec2<f32>(0.46943360567092896f, 0.00065719999838620424f), vec2<f32>(0.34491020441055298f, 0.00038939999649301171f), vec2<f32>(0.23603999614715576f, 0.00023839999630581588f), vec2<f32>(0.99982082843780518f, -0.0022625999990850687f), vec2<f32>(0.99921691417694092f, 0.00083259999519214034f), vec2<f32>(0.99951702356338501f, 0.00091000000247731805f), vec2<f32>(0.99938511848449707f, 0.00050560000818222761f), vec2<f32>(0.9986388087272644f, 0.00080109998816624284f), vec2<f32>(0.99591022729873657f, 0.00060789997223764658f), vec2<f32>(0.98590642213821411f, 0.00062870001420378685f), vec2<f32>(0.95896798372268677f, 0.00030819998937658966f), vec2<f32>(0.89731162786483765f, -5.1099999836878851e-05f), vec2<f32>(0.78470510244369507f, -0.00027940000290982425f), vec2<f32>(0.62571001052856445f, -0.00019700000120792538f), vec2<f32>(0.45251798629760742f, -0.00010209999891230837f), vec2<f32>(0.29973480105400085f, -3.3299998904112726e-05f), vec2<f32>(0.18639770150184631f, -3.4600001526996493e-05f), vec2<f32>(1.0049622058868408f, 0.0091308001428842545f), vec2<f32>(1.0013868808746338f, -0.0024170998949557543f), vec2<f32>(1.0036776065826416f, -0.0027135000564157963f), vec2<f32>(1.0048162937164307f, -0.0012006999459117651f), vec2<f32>(1.008644700050354f, -0.0023252000100910664f), vec2<f32>(1.0113898515701294f, -0.0016758999554440379f), vec2<f32>(1.0123437643051147f, -0.0019672000780701637f), vec2<f32>(0.99929207563400269f, -0.0011944000143557787f), vec2<f32>(0.95524948835372925f, -0.00035449999268166721f), vec2<f32>(0.85058838129043579f, 0.00027970000519417226f), vec2<f32>(0.6671786904335022f, 0.00011629999789875001f), vec2<f32>(0.44304949045181274f, 1.5300000086426735e-05f), vec2<f32>(0.25579911470413208f, -5.6400000175926834e-05f), vec2<f32>(0.14276920258998871f, 4.659999831346795e-05f) );
fn ggx_energy_fit_0( t_4 : vec2<f32>) -> vec2<f32>
{
    var x_8 : vec2<f32> = t_4 * vec2<f32>(11.0f) + vec2<f32>(1.0f);
    var cell_1 : vec2<f32> = clamp(floor(x_8), vec2<f32>(1.0f), vec2<f32>(11.0f));
    var _S69 : f32 = cell_1.x;
    var _S70 : vec4<f32> = ggx_energy_weights_0(x_8.x - _S69);
    var _S71 : f32 = cell_1.y;
    var _S72 : vec4<f32> = ggx_energy_weights_0(x_8.y - _S71);
    var _S73 : i32 = i32(_S69 - 1.0f) * i32(14) + i32(_S71 - 1.0f);
    var _S74 : vec2<f32> = vec2<f32>(0.0f);
    var i_0 : i32 = i32(0);
    var e_0 : vec2<f32> = _S74;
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
        var row_1 : vec2<f32> = _S74;
        loop
        {
            if((j_0 < i32(4)))
            {
            }
            else
            {
                break;
            }
            var row_2 : vec2<f32> = row_1 + GGX_ENERGY_COEFFICIENTS_0[_S73 + i_0 * i32(14) + j_0] * vec2<f32>(_S72[j_0]);
            j_0 = j_0 + i32(1);
            row_1 = row_2;
        }
        var e_1 : vec2<f32> = e_0 + row_1 * vec2<f32>(_S70[i_0]);
        i_0 = i_0 + i32(1);
        e_0 = e_1;
    }
    return e_0;
}

fn ggx_energy_0( n_dot_v_1 : f32,  roughness_3 : f32) -> vec2<f32>
{
    return ggx_energy_fit_0(ggx_energy_coordinates_0(n_dot_v_1, roughness_3));
}

fn coat_toward_0( layers_3 : ptr<function, SurfaceLayers_0>,  n_1 : vec3<f32>,  v_1 : vec3<f32>)
{
    if((((*layers_3).coat_0) <= 0.0f))
    {
        return;
    }
    if(((dot((*layers_3).coat_normal_0, v_1)) < 9.9999997473787516e-05f))
    {
        (*layers_3).coat_normal_0 = n_1;
    }
    (*layers_3).coat_energy_0 = ggx_energy_0(dot((*layers_3).coat_normal_0, v_1), (*layers_3).coat_roughness_0);
    return;
}

fn has_sheen_0( layers_4 : SurfaceLayers_0) -> bool
{
    return ((max(layers_4.sheen_0.x, max(layers_4.sheen_0.y, layers_4.sheen_0.z))) > 0.0f);
}

fn sheen_energy_0( n_dot_v_2 : f32,  roughness_4 : f32) -> f32
{
    var u_4 : f32 = 2.0f * sqrt(clamp(n_dot_v_2, 9.9999997473787516e-05f, 1.0f)) - 1.0f;
    var _S75 : vec4<f32> = vec4<f32>((2.7000000476837158f * sqrt(clamp(roughness_4, 0.070000000298023224f, 1.0f)) - 1.7000000476837158f));
    var _S76 : f32 = u_4 * u_4;
    return exp(dot(((((vec4<f32>(0.62050002813339233f, 1.2259500026702881f, 0.1979299932718277f, -0.2125999927520752f) * _S75 + vec4<f32>(-1.1440900564193726f, -2.0266199111938477f, -1.0843700170516968f, -0.11653999984264374f)) * _S75 + vec4<f32>(0.33842000365257263f, 1.5206600427627563f, 1.5649000406265259f, 0.45194000005722046f)) * _S75 + vec4<f32>(0.027739999815821648f, -1.8876199722290039f, -1.3797199726104736f, -0.24627000093460083f)) * _S75 + vec4<f32>(0.67765998840332031f, 2.0054600238800049f, 1.4270700216293335f, 0.49434998631477356f)) * _S75 + vec4<f32>(-1.1346999406814575f, -1.7041300535202026f, -0.94463998079299927f, -0.4380899965763092f), vec4<f32>(1.0f, u_4, _S76, _S76 * u_4)));
}

fn stretched_alpha_0( roughness_5 : f32,  strength_0 : f32) -> vec2<f32>
{
    var _S77 : f32 = max(roughness_5, 0.045000001788139343f);
    var across_2 : f32 = _S77 * _S77;
    return vec2<f32>(mix(across_2, 1.0f, strength_0 * strength_0), across_2);
}

fn stretched_frame_0( n_2 : vec3<f32>,  stretch_2 : vec3<f32>,  direction_3 : vec3<f32>) -> vec3<f32>
{
    return vec3<f32>(dot(direction_3, stretch_2), dot(direction_3, cross(n_2, stretch_2)), dot(direction_3, n_2));
}

fn sample_ggx_visible_normal_0( v_2 : vec3<f32>,  alpha_0 : f32,  u_5 : vec2<f32>) -> vec3<f32>
{
    var vh_0 : vec3<f32> = normalize(vec3<f32>(alpha_0 * v_2.x, alpha_0 * v_2.y, v_2.z));
    var _S78 : f32 = vh_0.x;
    var _S79 : f32 = vh_0.y;
    var length_squared_0 : f32 = _S78 * _S78 + _S79 * _S79;
    var t1_0 : vec3<f32>;
    if((length_squared_0 > 0.0f))
    {
        t1_0 = vec3<f32>(- _S79, _S78, 0.0f) / vec3<f32>(sqrt(length_squared_0));
    }
    else
    {
        t1_0 = vec3<f32>(1.0f, 0.0f, 0.0f);
    }
    var r_0 : f32 = sqrt(u_5.x);
    var phi_0 : f32 = 6.2831854820251465f * u_5.y;
    var p1_0 : f32 = r_0 * cos(phi_0);
    var s_6 : f32 = 0.5f * (1.0f + vh_0.z);
    var _S80 : f32 = 1.0f - p1_0 * p1_0;
    var p2_0 : f32 = (1.0f - s_6) * sqrt(max(_S80, 0.0f)) + s_6 * (r_0 * sin(phi_0));
    var nh_0 : vec3<f32> = vec3<f32>(p1_0) * t1_0 + vec3<f32>(p2_0) * cross(vh_0, t1_0) + vec3<f32>(sqrt(max(_S80 - p2_0 * p2_0, 0.0f))) * vh_0;
    return normalize(vec3<f32>(alpha_0 * nh_0.x, alpha_0 * nh_0.y, max(nh_0.z, 9.99999997475242708e-07f)));
}

fn stretched_normal_0( v_3 : vec3<f32>,  alpha_1 : vec2<f32>,  u_6 : vec2<f32>) -> vec3<f32>
{
    var h_0 : vec3<f32> = sample_ggx_visible_normal_0(normalize(vec3<f32>(alpha_1 * v_3.xy, v_3.z)), 1.0f, u_6);
    return normalize(vec3<f32>(alpha_1 * h_0.xy, h_0.z));
}

fn stretched_roughness_0( direction_4 : vec3<f32>,  alpha_2 : vec2<f32>) -> f32
{
    var _S81 : vec2<f32> = direction_4.xy;
    var squares_0 : vec2<f32> = _S81 * _S81;
    var aside_0 : f32 = squares_0.x + squares_0.y;
    var wide_0 : f32;
    if((aside_0 > 9.999999960041972e-13f))
    {
        wide_0 = dot(alpha_2 * alpha_2, squares_0) / aside_0;
    }
    else
    {
        wide_0 = alpha_2.x * alpha_2.y;
    }
    return sqrt(sqrt(wide_0));
}

fn smith_k_sampled_0( roughness_6 : f32) -> f32
{
    var _S82 : f32 = max(roughness_6, 0.045000001788139343f);
    return _S82 * _S82 / 2.0f;
}

fn smith_k_analytic_0( roughness_7 : f32) -> f32
{
    var r_1 : f32 = max(roughness_7, 0.045000001788139343f) + 1.0f;
    return r_1 * r_1 / 8.0f;
}

fn stretched_masking_0( direction_5 : vec3<f32>,  alpha_3 : vec2<f32>,  sampled_0 : bool) -> f32
{
    var roughness_8 : f32 = stretched_roughness_0(direction_5, alpha_3);
    var k_0 : f32;
    if(sampled_0)
    {
        k_0 = smith_k_sampled_0(roughness_8);
    }
    else
    {
        k_0 = smith_k_analytic_0(roughness_8);
    }
    var _S83 : f32 = max(direction_5.z, 9.9999997473787516e-05f);
    return _S83 / (_S83 * (1.0f - k_0) + k_0);
}

fn stretched_energy_0( v_4 : vec3<f32>,  alpha_4 : vec2<f32>) -> vec2<f32>
{
    var view_0 : vec3<f32> = vec3<f32>(v_4.xy, max(v_4.z, 9.9999997473787516e-05f));
    var _S84 : vec2<f32> = vec2<f32>(0.0f);
    var i_1 : u32 = u32(0);
    var kept_1 : vec2<f32> = _S84;
    loop
    {
        if((i_1 < u32(32)))
        {
        }
        else
        {
            break;
        }
        var _S85 : f32 = f32(i_1);
        var h_1 : vec3<f32> = stretched_normal_0(view_0, alpha_4, vec2<f32>((_S85 + 0.5f) / 32.0f, fract(_S85 * 0.6180340051651001f + 0.90625f)));
        var v_dot_h_0 : f32 = dot(view_0, h_1);
        var l_4 : vec3<f32> = vec3<f32>((2.0f * v_dot_h_0)) * h_1 - view_0;
        if(((l_4.z) <= 0.0f))
        {
            i_1 = i_1 + u32(1);
            continue;
        }
        var grazing_0 : f32 = pow(clamp(1.0f - v_dot_h_0, 0.0f, 1.0f), 5.0f);
        kept_1 = kept_1 + vec2<f32>(stretched_masking_0(l_4, alpha_4, true)) * vec2<f32>(1.0f - grazing_0, grazing_0);
        i_1 = i_1 + u32(1);
    }
    var aside_1 : vec2<f32> = alpha_4 * view_0.xy;
    var _S86 : f32 = view_0.z;
    return kept_1 * vec2<f32>((stretched_masking_0(view_0, alpha_4, true) / (2.0f * _S86 / (_S86 + sqrt(dot(aside_1, aside_1) + _S86 * _S86)) * 32.0f)));
}

fn layers_toward_0( layers_5 : ptr<function, SurfaceLayers_0>,  n_3 : vec3<f32>,  v_5 : vec3<f32>,  roughness_9 : f32) -> vec2<f32>
{
    coat_toward_0(&((*layers_5)), n_3, v_5);
    if(has_sheen_0((*layers_5)))
    {
        (*layers_5).sheen_seen_0 = sheen_energy_0(dot(n_3, v_5), (*layers_5).sheen_roughness_0);
    }
    if((((*layers_5).anisotropy_0) > 0.0f))
    {
        var stretch_3 : vec3<f32> = (*layers_5).stretch_0 - n_3 * vec3<f32>(dot(n_3, (*layers_5).stretch_0));
        if(((dot(stretch_3, stretch_3)) < 9.9999997473787516e-05f))
        {
            (*layers_5).anisotropy_0 = 0.0f;
        }
        else
        {
            var _S87 : vec3<f32> = normalize(stretch_3);
            (*layers_5).stretch_0 = _S87;
            var _S88 : vec2<f32> = stretched_alpha_0(roughness_9, (*layers_5).anisotropy_0);
            (*layers_5).stretch_alpha_0 = _S88;
            return stretched_energy_0(stretched_frame_0(n_3, _S87, v_5), _S88);
        }
    }
    return ggx_energy_0(dot(n_3, v_5), roughness_9);
}

fn multiscatter_gain_0( energy_0 : vec2<f32>,  reflectance_0 : vec4<f32>) -> vec3<f32>
{
    return vec3<f32>(1.0f) + reflectance_0.xyz * vec3<f32>((1.0f / max(energy_0.x + energy_0.y, 0.0010000000474974513f) - 1.0f));
}

fn specular_albedo_0( energy_1 : vec2<f32>,  reflectance_1 : vec4<f32>) -> vec3<f32>
{
    return multiscatter_gain_0(energy_1, reflectance_1) * (reflectance_1.xyz * vec3<f32>(energy_1.x) + vec3<f32>((reflectance_1.w * energy_1.y)));
}

fn coat_albedo_0( layers_6 : SurfaceLayers_0) -> f32
{
    return layers_6.coat_0 * specular_albedo_0(layers_6.coat_energy_0, vec4<f32>(0.039999999105930328f, 0.039999999105930328f, 0.039999999105930328f, 1.0f)).x;
}

fn coat_transmission_0( layers_7 : SurfaceLayers_0) -> f32
{
    return 1.0f - coat_albedo_0(layers_7);
}

fn emitter_pdf_0( density_2 : f32,  normal_4 : vec3<f32>,  l_5 : vec3<f32>,  distance_5 : f32) -> f32
{
    return density_2 * distance_5 * distance_5 / max(abs(dot(normal_4, l_5)), 9.99999997475242708e-07f);
}

fn power_heuristic_0( pdf_1 : f32,  other_3 : f32) -> f32
{
    if((other_3 <= 0.0f))
    {
        return 1.0f;
    }
    var _S89 : f32 = max(pdf_1, other_3);
    var a_3 : f32 = pdf_1 / _S89;
    var b_4 : f32 = other_3 / _S89;
    var _S90 : f32 = a_3 * a_3;
    return _S90 / (_S90 + b_4 * b_4);
}

fn emission_share_0( s_7 : TracedSurface_0,  ray_4 : TracedSegment_0,  bounce_1 : u32,  pdf_2 : f32) -> f32
{
    if(bounce_1 == u32(0))
    {
        return 1.0f;
    }
    return power_heuristic_0(pdf_2, emitter_pdf_0(s_7.emitter_density_0, s_7.face_normal_0, ray_4.direction_2, distance(s_7.position_0, ray_4.origin_0)));
}

fn FloorScene_furnace_sky_0( this_16 : FloorScene_0) -> vec3<f32>
{
    return vec3<f32>(this_16.furnace_0.x);
}

fn FloorScene_camera_sky_0( this_17 : FloorScene_0,  dir_7 : vec3<f32>) -> vec3<f32>
{
    var _S91 : vec3<f32> = vec3<f32>(0.5f);
    return dir_7 * _S91 + _S91;
}

fn FloorScene_bounce_sky_0( this_18 : FloorScene_0,  origin_1 : vec3<f32>,  dir_8 : vec3<f32>) -> vec3<f32>
{
    var _S92 : vec3<f32> = vec3<f32>(0.5f);
    return (dir_8 * _S92 + _S92) * vec3<f32>((0.25f + 0.0099999997764825821f * origin_1.x));
}

fn path_miss_0( scene_3 : FloorScene_0,  origin_2 : vec3<f32>,  dir_9 : vec3<f32>,  bounce_2 : u32,  pdf_3 : f32) -> vec3<f32>
{
    var sky_3 : vec3<f32>;
    if(FloorScene_furnace_on_0(scene_3))
    {
        sky_3 = FloorScene_furnace_sky_0(scene_3);
    }
    else
    {
        if(bounce_2 == u32(0))
        {
            sky_3 = FloorScene_camera_sky_0(scene_3, dir_9);
        }
        else
        {
            var _S93 : vec3<f32> = FloorScene_bounce_sky_0(scene_3, origin_2, dir_9);
            var _S94 : f32 = sky_table_pdf_0(scene_3, dir_9);
            sky_3 = _S93 * vec3<f32>(power_heuristic_0(pdf_3, _S94));
        }
    }
    return sky_3;
}

fn denoise_on_plane_0( centre_0 : vec3<f32>,  position_7 : vec3<f32>,  normal_5 : vec3<f32>,  distance_6 : f32) -> bool
{
    return ((abs(dot(normal_5, centre_0 - position_7))) <= (0.0099999997764825821f * distance_6));
}

fn surface_reflectance_0( albedo_3 : vec3<f32>,  metallic_2 : f32,  dielectric_2 : vec4<f32>) -> vec4<f32>
{
    return mix(dielectric_2, vec4<f32>(albedo_3, 1.0f), vec4<f32>(metallic_2));
}

fn hit_reflectance_0( s_8 : TracedSurface_0) -> vec4<f32>
{
    return surface_reflectance_0(s_8.albedo_0, s_8.metallic_0, s_8.dielectric_0);
}

fn sheen_albedo_0( layers_8 : SurfaceLayers_0) -> vec3<f32>
{
    return layers_8.sheen_0 * vec3<f32>(min(layers_8.sheen_seen_0, 1.0f));
}

fn sheen_transmission_0( layers_9 : SurfaceLayers_0) -> f32
{
    var kept_2 : vec3<f32> = sheen_albedo_0(layers_9);
    return 1.0f - max(kept_2.x, max(kept_2.y, kept_2.z));
}

fn layers_transmission_0( layers_10 : SurfaceLayers_0) -> f32
{
    return coat_transmission_0(layers_10) * sheen_transmission_0(layers_10);
}

fn layered_albedo_0( below_1 : vec3<f32>,  layers_11 : SurfaceLayers_0) -> vec3<f32>
{
    return below_1 * vec3<f32>(layers_transmission_0(layers_11)) + sheen_albedo_0(layers_11) * vec3<f32>(coat_transmission_0(layers_11)) + vec3<f32>(coat_albedo_0(layers_11));
}

fn denoise_albedo_0( albedo_4 : vec3<f32>,  metallic_3 : f32,  reflectance_2 : vec3<f32>,  fog_left_0 : vec3<f32>) -> vec3<f32>
{
    var _S95 : vec3<f32> = vec3<f32>(1.0f);
    return mix(_S95, clamp(albedo_4 * vec3<f32>((1.0f - metallic_3)) + reflectance_2, vec3<f32>(0.019999999552965164f), _S95), fog_left_0);
}

fn FloorScene_sun_radiance_0( this_19 : FloorScene_0) -> vec3<f32>
{
    return this_19.sun_rad_0;
}

fn layers_face_0( layers_12 : SurfaceLayers_0,  n_4 : vec3<f32>,  l_6 : vec3<f32>) -> bool
{
    var _S96 : bool;
    if(((dot(n_4, l_6)) > 0.0f))
    {
        _S96 = true;
    }
    else
    {
        if(((layers_12.coat_0) > 0.0f))
        {
            _S96 = ((dot(layers_12.coat_normal_0, l_6)) > 0.0f);
        }
        else
        {
            _S96 = false;
        }
    }
    return _S96;
}

fn stretched_distribution_0( h_2 : vec3<f32>,  alpha_5 : vec2<f32>) -> f32
{
    var slope_0 : vec2<f32> = h_2.xy / alpha_5;
    var _S97 : f32 = h_2.z;
    var d_0 : f32 = dot(slope_0, slope_0) + _S97 * _S97;
    return 1.0f / (3.1415927410125732f * alpha_5.x * alpha_5.y * d_0 * d_0);
}

fn fresnel_schlick_0( cos_theta_0 : f32,  reflectance_3 : vec4<f32>) -> vec3<f32>
{
    var _S98 : vec3<f32> = reflectance_3.xyz;
    return _S98 + (vec3<f32>(reflectance_3.w) - _S98) * vec3<f32>(pow(clamp(1.0f - cos_theta_0, 0.0f, 1.0f), 5.0f));
}

fn lambert_diffuse_0( albedo_5 : vec3<f32>) -> vec3<f32>
{
    return albedo_5 / vec3<f32>(3.1415927410125732f);
}

fn stretched_brdf_0( v_6 : vec3<f32>,  l_7 : vec3<f32>,  albedo_6 : vec3<f32>,  metallic_4 : f32,  alpha_6 : vec2<f32>,  reflectance_4 : vec4<f32>,  radiance_2 : vec3<f32>,  energy_2 : vec2<f32>,  sampled_1 : bool) -> vec3<f32>
{
    var _S99 : f32 = l_7.z;
    if((_S99 <= 0.0f))
    {
        return vec3<f32>(0.0f);
    }
    var h_3 : vec3<f32> = normalize(v_6 + l_7);
    return (saturate(vec3<f32>(1.0f) - specular_albedo_0(energy_2, reflectance_4)) * vec3<f32>((1.0f - metallic_4)) * lambert_diffuse_0(albedo_6) + multiscatter_gain_0(energy_2, reflectance_4) * fresnel_schlick_0(max(dot(h_3, v_6), 0.0f), reflectance_4) * vec3<f32>((stretched_distribution_0(h_3, alpha_6) * (stretched_masking_0(v_6, alpha_6, sampled_1) * stretched_masking_0(l_7, alpha_6, sampled_1)) / max(4.0f * max(v_6.z, 9.9999997473787516e-05f) * _S99, 9.99999997475242708e-07f)))) * radiance_2 * vec3<f32>(_S99);
}

fn distribution_ggx_0( n_dot_h_0 : f32,  roughness_10 : f32) -> f32
{
    var _S100 : f32 = max(roughness_10, 0.045000001788139343f);
    var a_4 : f32 = _S100 * _S100;
    var a2_0 : f32 = a_4 * a_4;
    var denom_1 : f32 = n_dot_h_0 * n_dot_h_0 * (a2_0 - 1.0f) + 1.0f;
    return a2_0 / (3.1415927410125732f * max(denom_1 * denom_1, 9.99999968265522539e-21f));
}

fn geometry_smith_k_0( n_dot_v_3 : f32,  n_dot_l_0 : f32,  k_1 : f32) -> f32
{
    var _S101 : f32 = 1.0f - k_1;
    return n_dot_v_3 / max(n_dot_v_3 * _S101 + k_1, 9.99999997475242708e-07f) * (n_dot_l_0 / max(n_dot_l_0 * _S101 + k_1, 9.99999997475242708e-07f));
}

fn ggx_single_scatter_0( n_dot_v_4 : f32,  n_dot_l_1 : f32,  n_dot_h_1 : f32,  h_dot_v_0 : f32,  roughness_11 : f32,  reflectance_5 : vec4<f32>,  k_2 : f32) -> vec3<f32>
{
    return vec3<f32>((distribution_ggx_0(n_dot_h_1, roughness_11) * geometry_smith_k_0(n_dot_v_4, n_dot_l_1, k_2))) * fresnel_schlick_0(h_dot_v_0, reflectance_5) / vec3<f32>(max(4.0f * n_dot_v_4 * n_dot_l_1, 9.99999997475242708e-07f));
}

fn brdf_smith_k_0( n_5 : vec3<f32>,  v_7 : vec3<f32>,  l_8 : vec3<f32>,  albedo_7 : vec3<f32>,  metallic_5 : f32,  roughness_12 : f32,  reflectance_6 : vec4<f32>,  radiance_3 : vec3<f32>,  k_3 : f32,  energy_3 : vec2<f32>) -> vec3<f32>
{
    var h_4 : vec3<f32> = normalize(l_8 + v_7);
    var _S102 : f32 = max(dot(n_5, l_8), 0.0f);
    return (saturate(vec3<f32>(1.0f) - specular_albedo_0(energy_3, reflectance_6)) * vec3<f32>((1.0f - metallic_5)) * lambert_diffuse_0(albedo_7) + multiscatter_gain_0(energy_3, reflectance_6) * ggx_single_scatter_0(max(dot(n_5, v_7), 9.9999997473787516e-05f), _S102, max(dot(n_5, h_4), 0.0f), max(dot(h_4, v_7), 0.0f), max(roughness_12, 0.045000001788139343f), reflectance_6, k_3)) * radiance_3 * vec3<f32>(_S102);
}

fn base_brdf_0( n_6 : vec3<f32>,  v_8 : vec3<f32>,  l_9 : vec3<f32>,  albedo_8 : vec3<f32>,  metallic_6 : f32,  roughness_13 : f32,  reflectance_7 : vec4<f32>,  radiance_4 : vec3<f32>,  energy_4 : vec2<f32>,  layers_13 : SurfaceLayers_0,  sampled_2 : bool) -> vec3<f32>
{
    if(((layers_13.anisotropy_0) > 0.0f))
    {
        return stretched_brdf_0(stretched_frame_0(n_6, layers_13.stretch_0, v_8), stretched_frame_0(n_6, layers_13.stretch_0, l_9), albedo_8, metallic_6, layers_13.stretch_alpha_0, reflectance_7, radiance_4, energy_4, sampled_2);
    }
    var k_4 : f32;
    if(sampled_2)
    {
        k_4 = smith_k_sampled_0(roughness_13);
    }
    else
    {
        k_4 = smith_k_analytic_0(roughness_13);
    }
    return brdf_smith_k_0(n_6, v_8, l_9, albedo_8, metallic_6, roughness_13, reflectance_7, radiance_4, k_4, energy_4);
}

fn sheen_hiding_0( cosine_1 : f32,  roughness_14 : f32) -> f32
{
    var smoothness_0 : f32 = 1.0f - roughness_14 * roughness_14;
    var t_5 : f32 = smoothness_0 * smoothness_0;
    var a_5 : f32 = mix(21.547300338745117f, 25.324499130249023f, t_5);
    var b_5 : f32 = mix(3.8298699855804443f, 3.324350118637085f, t_5);
    var c_3 : f32 = mix(0.19822999835014343f, 0.16800999641418457f, t_5);
    var d_1 : f32 = mix(-1.9775999784469604f, -1.2739299535751343f, t_5);
    var e_2 : f32 = mix(-4.3205399513244629f, -4.8596701622009277f, t_5);
    var x_9 : f32 = clamp(cosine_1, 9.9999997473787516e-05f, 1.0f);
    var _S103 : bool = (x_9 < 0.5f);
    var near_0 : f32;
    if(_S103)
    {
        near_0 = x_9;
    }
    else
    {
        near_0 = 1.0f - x_9;
    }
    var curve_0 : f32 = a_5 / (1.0f + b_5 * pow(max(near_0, 1.00000001168609742e-07f), c_3)) + d_1 * near_0 + e_2;
    if(_S103)
    {
        return exp(curve_0);
    }
    return exp(2.0f * (a_5 / (1.0f + b_5 * pow(0.5f, c_3)) + d_1 * 0.5f + e_2) - curve_0);
}

fn sheen_distribution_0( n_dot_h_2 : f32,  roughness_15 : f32) -> f32
{
    var power_0 : f32 = 1.0f / (roughness_15 * roughness_15);
    return (2.0f + power_0) * pow(max(1.0f - n_dot_h_2 * n_dot_h_2, 1.00000001168609742e-07f), 0.5f * power_0) / 6.2831854820251465f;
}

fn sheen_lobe_0( n_7 : vec3<f32>,  v_9 : vec3<f32>,  l_10 : vec3<f32>,  roughness_16 : f32) -> f32
{
    var n_dot_l_2 : f32 = dot(n_7, l_10);
    if((n_dot_l_2 <= 0.0f))
    {
        return 0.0f;
    }
    var _S104 : f32 = max(dot(n_7, v_9), 9.9999997473787516e-05f);
    return sheen_distribution_0(saturate(dot(n_7, normalize(v_9 + l_10))), roughness_16) / ((1.0f + sheen_hiding_0(_S104, roughness_16) + sheen_hiding_0(n_dot_l_2, roughness_16)) * 4.0f * _S104);
}

fn layered_brdf_0( n_8 : vec3<f32>,  v_10 : vec3<f32>,  l_11 : vec3<f32>,  albedo_9 : vec3<f32>,  metallic_7 : f32,  roughness_17 : f32,  reflectance_8 : vec4<f32>,  radiance_5 : vec3<f32>,  energy_5 : vec2<f32>,  layers_14 : SurfaceLayers_0,  sampled_3 : bool) -> vec3<f32>
{
    var below_2 : vec3<f32> = base_brdf_0(n_8, v_10, l_11, albedo_9, metallic_7, roughness_17, reflectance_8, radiance_5, energy_5, layers_14, sampled_3);
    var below_3 : vec3<f32>;
    if(has_sheen_0(layers_14))
    {
        below_3 = below_2 * vec3<f32>(sheen_transmission_0(layers_14)) + layers_14.sheen_0 * radiance_5 * vec3<f32>((sheen_lobe_0(n_8, v_10, l_11, layers_14.sheen_roughness_0) / max(layers_14.sheen_seen_0, 1.0f)));
    }
    else
    {
        below_3 = below_2;
    }
    if(((layers_14.coat_0) <= 0.0f))
    {
        return below_3;
    }
    var coat_k_0 : f32;
    if(sampled_3)
    {
        coat_k_0 = smith_k_sampled_0(layers_14.coat_roughness_0);
    }
    else
    {
        coat_k_0 = smith_k_analytic_0(layers_14.coat_roughness_0);
    }
    return below_3 * vec3<f32>(coat_transmission_0(layers_14)) + brdf_smith_k_0(layers_14.coat_normal_0, v_10, l_11, vec3<f32>(0.0f), 0.0f, layers_14.coat_roughness_0, vec4<f32>(0.039999999105930328f, 0.039999999105930328f, 0.039999999105930328f, 1.0f), radiance_5, coat_k_0, layers_14.coat_energy_0) * vec3<f32>(layers_14.coat_0);
}

fn layered_direct_0( n_9 : vec3<f32>,  v_11 : vec3<f32>,  l_12 : vec3<f32>,  albedo_10 : vec3<f32>,  metallic_8 : f32,  roughness_18 : f32,  reflectance_9 : vec4<f32>,  radiance_6 : vec3<f32>,  energy_6 : vec2<f32>,  layers_15 : SurfaceLayers_0) -> vec3<f32>
{
    return layered_brdf_0(n_9, v_11, l_12, albedo_10, metallic_8, roughness_18, reflectance_9, radiance_6, energy_6, layers_15, false);
}

fn sun_sample_0( s_9 : TracedSurface_0,  v_12 : vec3<f32>,  energy_7 : vec2<f32>,  l_13 : vec3<f32>,  radiance_7 : vec3<f32>) -> LightSample_0
{
    var o_7 : LightSample_0;
    o_7.radiance_1 = vec3<f32>(0.0f);
    o_7.l_0 = vec3<f32>(0.0f, 1.0f, 0.0f);
    o_7.distance_0 = 0.0f;
    o_7.blends_1 = u32(0);
    var o_8 : LightSample_0 = o_7;
    o_8.l_0 = l_13;
    o_8.distance_0 = 10000.0f;
    if(!layers_face_0(s_9.layers_0, s_9.normal_0, l_13))
    {
        return o_8;
    }
    o_8.radiance_1 = layered_direct_0(s_9.normal_0, v_12, l_13, s_9.albedo_0, s_9.metallic_0, s_9.roughness_0, hit_reflectance_0(s_9), radiance_7, energy_7, s_9.layers_0);
    return o_8;
}

fn sun_light_sample_0( scene_4 : FloorScene_0,  s_10 : TracedSurface_0,  v_13 : vec3<f32>,  energy_8 : vec2<f32>,  l_14 : vec3<f32>) -> LightSample_0
{
    return sun_sample_0(s_10, v_13, energy_8, l_14, FloorScene_sun_radiance_0(scene_4) * vec3<f32>(FloorScene_sun_transmittance_0(scene_4, s_10.position_0)));
}

fn FloorScene_punctual_count_0( this_20 : FloorScene_0) -> u32
{
    return this_20.lights_0;
}

fn FloorScene_punctual_0( this_21 : FloorScene_0,  index_9 : u32) -> PunctualLight_0
{
    var l_15 : PunctualLight_0 = this_21.light_0;
    var _S105 : f32 = f32(index_9);
    l_15.position_1[i32(2)] = l_15.position_1[i32(2)] + 0.5f * _S105;
    l_15.radiance_0 = l_15.radiance_0 / vec3<f32>((1.0f + _S105));
    return l_15;
}

struct PunctualIncidence_0
{
     l_16 : vec3<f32>,
     distance_7 : f32,
     attenuation_0 : f32,
};

fn punctual_incidence_0( light_1 : PunctualLight_0,  position_8 : vec3<f32>) -> PunctualIncidence_0
{
    var o_9 : PunctualIncidence_0;
    o_9.attenuation_0 = 1.0f;
    if(((light_1.kind_0) > 2.5f))
    {
        o_9.l_16 = normalize(- light_1.direction_0);
        o_9.distance_7 = 3.00000000549775576e+38f;
        return o_9;
    }
    var toLight_0 : vec3<f32> = light_1.position_1 - position_8;
    var _S106 : f32 = max(length(toLight_0), 9.9999997473787516e-05f);
    o_9.distance_7 = _S106;
    o_9.l_16 = toLight_0 / vec3<f32>(_S106);
    o_9.attenuation_0 = 1.0f / (_S106 * _S106);
    if(((light_1.range_0) > 0.0f))
    {
        var k_5 : f32 = clamp(1.0f - pow(o_9.distance_7 / light_1.range_0, 4.0f), 0.0f, 1.0f);
        o_9.attenuation_0 = o_9.attenuation_0 * (k_5 * k_5);
    }
    if(((light_1.kind_0) > 1.5f))
    {
        o_9.attenuation_0 = o_9.attenuation_0 * smoothstep(light_1.cos_outer_0, light_1.cos_inner_0, dot(normalize(light_1.direction_0), - o_9.l_16));
    }
    return o_9;
}

fn punctual_sample_0( s_11 : TracedSurface_0,  v_14 : vec3<f32>,  energy_9 : vec2<f32>,  light_2 : PunctualLight_0) -> LightSample_0
{
    var o_10 : LightSample_0;
    o_10.radiance_1 = vec3<f32>(0.0f);
    o_10.l_0 = vec3<f32>(0.0f, 1.0f, 0.0f);
    o_10.distance_0 = 0.0f;
    o_10.blends_1 = u32(0);
    var o_11 : LightSample_0 = o_10;
    var incidence_0 : PunctualIncidence_0 = punctual_incidence_0(light_2, s_11.position_0);
    o_11.l_0 = incidence_0.l_16;
    o_11.distance_0 = incidence_0.distance_7 * 0.99989998340606689f;
    var _S107 : bool;
    if(((incidence_0.attenuation_0) <= 0.0f))
    {
        _S107 = true;
    }
    else
    {
        _S107 = !layers_face_0(s_11.layers_0, s_11.normal_0, incidence_0.l_16);
    }
    if(_S107)
    {
        return o_11;
    }
    o_11.radiance_1 = layered_direct_0(s_11.normal_0, v_14, incidence_0.l_16, s_11.albedo_0, s_11.metallic_0, s_11.roughness_0, hit_reflectance_0(s_11), light_2.radiance_0 * vec3<f32>(incidence_0.attenuation_0), energy_9, s_11.layers_0);
    return o_11;
}

fn picked_punctual_sample_0( scene_5 : FloorScene_0,  s_12 : TracedSurface_0,  v_15 : vec3<f32>,  energy_10 : vec2<f32>,  rng_6 : ptr<function, PathRng_0>) -> LightSample_0
{
    const _S108 : vec3<f32> = vec3<f32>(0.2125999927520752f, 0.71520000696182251f, 0.072200000286102295f);
    var o_12 : LightSample_0;
    o_12.radiance_1 = vec3<f32>(0.0f);
    o_12.l_0 = vec3<f32>(0.0f, 1.0f, 0.0f);
    o_12.distance_0 = 0.0f;
    o_12.blends_1 = u32(0);
    var picked_0 : LightSample_0 = o_12;
    var count_2 : u32 = FloorScene_punctual_count_0(scene_5);
    if(count_2 == u32(0))
    {
        return picked_0;
    }
    var _S109 : u32 = min(count_2, u32(16));
    var _S110 : vec2<f32> = rng_next_pair_0(&((*rng_6)));
    var u_7 : vec2<f32> = _S110;
    var chosen_0 : f32 = 1.0f;
    var i_2 : u32 = u32(0);
    var total_0 : f32 = 0.0f;
    loop
    {
        if((i_2 < _S109))
        {
        }
        else
        {
            break;
        }
        var first_2 : u32 = i_2 * count_2 / _S109;
        var _S111 : u32 = i_2 + u32(1);
        var _S112 : u32 = _S111 * count_2 / _S109;
        var stretch_4 : u32 = _S112 - first_2;
        var light_3 : LightSample_0 = punctual_sample_0(s_12, v_15, energy_10, FloorScene_punctual_0(scene_5, first_2 + drawn_index_0(u_7.y, stretch_4)));
        var _S113 : vec3<f32> = light_3.radiance_1 * vec3<f32>(f32(stretch_4));
        light_3.radiance_1 = _S113;
        var weight_0 : f32 = dot(_S113, _S108);
        if((weight_0 <= 0.0f))
        {
            i_2 = _S111;
            continue;
        }
        var total_1 : f32 = total_0 + weight_0;
        var share_1 : f32 = weight_0 / total_1;
        var chosen_1 : f32;
        if(((u_7.x) <= share_1))
        {
            picked_0 = light_3;
            u_7[i32(0)] = u_7[i32(0)] / share_1;
            chosen_1 = weight_0;
        }
        else
        {
            u_7[i32(0)] = (u_7.x - share_1) / (1.0f - share_1);
            chosen_1 = chosen_0;
        }
        chosen_0 = chosen_1;
        total_0 = total_1;
        i_2 = _S111;
    }
    picked_0.radiance_1 = picked_0.radiance_1 * vec3<f32>((total_0 / chosen_0));
    return picked_0;
}

struct Bounce_0
{
     direction_6 : vec3<f32>,
     weight_1 : vec3<f32>,
     pdf_4 : f32,
};

fn has_layers_0( layers_16 : SurfaceLayers_0) -> bool
{
    var _S114 : bool;
    if(((layers_16.coat_0) > 0.0f))
    {
        _S114 = true;
    }
    else
    {
        _S114 = has_sheen_0(layers_16);
    }
    if(_S114)
    {
        _S114 = true;
    }
    else
    {
        _S114 = ((layers_16.anisotropy_0) > 0.0f);
    }
    return _S114;
}

fn specular_lobe_probability_0( albedo_11 : vec3<f32>,  metallic_9 : f32,  reflectance_10 : vec4<f32>,  n_dot_v_5 : f32) -> f32
{
    const LUMA_0 : vec3<f32> = vec3<f32>(0.2125999927520752f, 0.71520000696182251f, 0.072200000286102295f);
    var fresnel_0 : vec3<f32> = fresnel_schlick_0(n_dot_v_5, reflectance_10);
    var specular_0 : f32 = dot(fresnel_0, LUMA_0);
    return clamp(specular_0 / max(specular_0 + dot((vec3<f32>(1.0f) - fresnel_0) * vec3<f32>((1.0f - metallic_9)) * albedo_11, LUMA_0), 9.99999997475242708e-07f), 0.10000000149011612f, 1.0f);
}

fn ggx_visible_normal_pdf_0( n_dot_v_6 : f32,  n_dot_h_3 : f32,  alpha_7 : f32) -> f32
{
    var a2_1 : f32 = alpha_7 * alpha_7;
    var d_2 : f32 = n_dot_h_3 * n_dot_h_3 * (a2_1 - 1.0f) + 1.0f;
    return a2_1 / (3.1415927410125732f * d_2 * d_2) * (2.0f * n_dot_v_6 / (n_dot_v_6 + sqrt(a2_1 + (1.0f - a2_1) * n_dot_v_6 * n_dot_v_6))) / (4.0f * n_dot_v_6);
}

fn brdf_sampled_0( n_10 : vec3<f32>,  v_16 : vec3<f32>,  l_17 : vec3<f32>,  albedo_12 : vec3<f32>,  metallic_10 : f32,  roughness_19 : f32,  reflectance_11 : vec4<f32>,  energy_11 : vec2<f32>) -> vec3<f32>
{
    return brdf_smith_k_0(n_10, v_16, l_17, albedo_12, metallic_10, roughness_19, reflectance_11, vec3<f32>(1.0f), smith_k_sampled_0(roughness_19), energy_11);
}

fn bounce_towards_0( direction_7 : vec3<f32>,  n_11 : vec3<f32>,  face_normal_2 : vec3<f32>,  v_17 : vec3<f32>,  albedo_13 : vec3<f32>,  metallic_11 : f32,  roughness_20 : f32,  reflectance_12 : vec4<f32>,  energy_12 : vec2<f32>) -> Bounce_0
{
    var o_13 : Bounce_0;
    var _S115 : vec3<f32> = normalize(direction_7);
    o_13.direction_6 = _S115;
    o_13.weight_1 = vec3<f32>(0.0f);
    o_13.pdf_4 = 0.0f;
    var n_dot_l_3 : f32 = dot(n_11, _S115);
    var _S116 : bool;
    if((n_dot_l_3 <= 0.0f))
    {
        _S116 = true;
    }
    else
    {
        _S116 = ((dot(face_normal_2, o_13.direction_6)) <= 0.0f);
    }
    if(_S116)
    {
        return o_13;
    }
    var _S117 : f32 = max(dot(n_11, v_17), 9.9999997473787516e-05f);
    var specular_1 : f32 = specular_lobe_probability_0(albedo_13, metallic_11, reflectance_12, _S117);
    var _S118 : f32 = specular_1 * ggx_visible_normal_pdf_0(_S117, max(dot(n_11, normalize(v_17 + o_13.direction_6)), 0.0f), roughness_20 * roughness_20) + (1.0f - specular_1) * n_dot_l_3 / 3.1415927410125732f;
    o_13.pdf_4 = _S118;
    o_13.weight_1 = brdf_sampled_0(n_11, v_17, o_13.direction_6, albedo_13, metallic_11, roughness_20, reflectance_12, energy_12) / vec3<f32>(max(_S118, 9.99999997475242708e-07f));
    return o_13;
}

fn layered_chances_0( albedo_14 : vec3<f32>,  metallic_12 : f32,  reflectance_13 : vec4<f32>,  energy_13 : vec2<f32>,  layers_17 : SurfaceLayers_0) -> vec4<f32>
{
    const LUMA_1 : vec3<f32> = vec3<f32>(0.2125999927520752f, 0.71520000696182251f, 0.072200000286102295f);
    var mirrored_0 : vec3<f32> = specular_albedo_0(energy_13, reflectance_13);
    var under_all_0 : f32 = layers_transmission_0(layers_17);
    var _S119 : f32 = coat_albedo_0(layers_17);
    var _S120 : f32 = under_all_0 * dot(mirrored_0, LUMA_1);
    var _S121 : f32 = under_all_0 * dot(saturate(vec3<f32>(1.0f) - mirrored_0) * vec3<f32>((1.0f - metallic_12)) * albedo_14, LUMA_1);
    var _S122 : f32 = coat_transmission_0(layers_17) * dot(sheen_albedo_0(layers_17), LUMA_1);
    var _S123 : f32;
    if((_S119 > 0.0f))
    {
        _S123 = max(_S119, 0.10000000149011612f);
    }
    else
    {
        _S123 = 0.0f;
    }
    var _S124 : f32;
    if((_S120 > 0.0f))
    {
        _S124 = max(_S120, 0.10000000149011612f);
    }
    else
    {
        _S124 = 0.0f;
    }
    var _S125 : f32;
    if((_S121 > 0.0f))
    {
        _S125 = max(_S121, 0.10000000149011612f);
    }
    else
    {
        _S125 = 0.0f;
    }
    var _S126 : f32;
    if((_S122 > 0.0f))
    {
        _S126 = max(_S122, 0.10000000149011612f);
    }
    else
    {
        _S126 = 0.0f;
    }
    return vec4<f32>(_S123, _S124, _S125, _S126) / vec4<f32>((_S123 + _S124 + _S125 + _S126));
}

fn stretched_pdf_0( v_18 : vec3<f32>,  h_5 : vec3<f32>,  alpha_8 : vec2<f32>) -> f32
{
    var aside_2 : vec2<f32> = alpha_8 * v_18.xy;
    var _S127 : f32 = max(v_18.z, 9.9999997473787516e-05f);
    return stretched_distribution_0(h_5, alpha_8) / (2.0f * (_S127 + sqrt(dot(aside_2, aside_2) + _S127 * _S127)));
}

fn base_pdf_0( n_12 : vec3<f32>,  v_19 : vec3<f32>,  h_6 : vec3<f32>,  roughness_21 : f32,  layers_18 : SurfaceLayers_0) -> f32
{
    if(((layers_18.anisotropy_0) > 0.0f))
    {
        return stretched_pdf_0(stretched_frame_0(n_12, layers_18.stretch_0, v_19), stretched_frame_0(n_12, layers_18.stretch_0, h_6), layers_18.stretch_alpha_0);
    }
    return ggx_visible_normal_pdf_0(max(dot(n_12, v_19), 9.9999997473787516e-05f), max(dot(n_12, h_6), 0.0f), roughness_21 * roughness_21);
}

fn layered_pdf_0( n_13 : vec3<f32>,  v_20 : vec3<f32>,  l_18 : vec3<f32>,  roughness_22 : f32,  layers_19 : SurfaceLayers_0,  chances_0 : vec4<f32>) -> f32
{
    var h_7 : vec3<f32> = normalize(v_20 + l_18);
    var mirrored_1 : f32;
    if(((dot(n_13, h_7)) > 0.0f))
    {
        mirrored_1 = chances_0.y * base_pdf_0(n_13, v_20, h_7, roughness_22, layers_19);
    }
    else
    {
        mirrored_1 = 0.0f;
    }
    var _S128 : f32 = dot(n_13, l_18);
    var pdf_5 : f32 = mirrored_1 + chances_0.z * max(_S128, 0.0f) / 3.1415927410125732f;
    var pdf_6 : f32;
    if((_S128 > 0.0f))
    {
        pdf_6 = pdf_5 + chances_0.w / 6.2831854820251465f;
    }
    else
    {
        pdf_6 = pdf_5;
    }
    var _S129 : f32 = chances_0.x;
    var _S130 : bool;
    if((_S129 > 0.0f))
    {
        _S130 = ((dot(layers_19.coat_normal_0, h_7)) > 0.0f);
    }
    else
    {
        _S130 = false;
    }
    if(_S130)
    {
        var _S131 : f32 = layers_19.coat_roughness_0;
        pdf_6 = pdf_6 + _S129 * ggx_visible_normal_pdf_0(max(dot(layers_19.coat_normal_0, v_20), 9.9999997473787516e-05f), max(dot(layers_19.coat_normal_0, h_7), 0.0f), _S131 * _S131);
    }
    return pdf_6;
}

fn layered_sampled_0( n_14 : vec3<f32>,  v_21 : vec3<f32>,  l_19 : vec3<f32>,  albedo_15 : vec3<f32>,  metallic_13 : f32,  roughness_23 : f32,  reflectance_14 : vec4<f32>,  energy_14 : vec2<f32>,  layers_20 : SurfaceLayers_0) -> vec3<f32>
{
    return layered_brdf_0(n_14, v_21, l_19, albedo_15, metallic_13, roughness_23, reflectance_14, vec3<f32>(1.0f), energy_14, layers_20, true);
}

fn layered_towards_0( direction_8 : vec3<f32>,  n_15 : vec3<f32>,  face_normal_3 : vec3<f32>,  v_22 : vec3<f32>,  albedo_16 : vec3<f32>,  metallic_14 : f32,  roughness_24 : f32,  reflectance_15 : vec4<f32>,  energy_15 : vec2<f32>,  layers_21 : SurfaceLayers_0) -> Bounce_0
{
    if(!has_layers_0(layers_21))
    {
        return bounce_towards_0(direction_8, n_15, face_normal_3, v_22, albedo_16, metallic_14, roughness_24, reflectance_15, energy_15);
    }
    var o_14 : Bounce_0;
    var _S132 : vec3<f32> = normalize(direction_8);
    o_14.direction_6 = _S132;
    o_14.weight_1 = vec3<f32>(0.0f);
    o_14.pdf_4 = 0.0f;
    var _S133 : bool;
    if(((dot(face_normal_3, _S132)) <= 0.0f))
    {
        _S133 = true;
    }
    else
    {
        _S133 = !layers_face_0(layers_21, n_15, o_14.direction_6);
    }
    if(_S133)
    {
        return o_14;
    }
    var _S134 : f32 = layered_pdf_0(n_15, v_22, o_14.direction_6, roughness_24, layers_21, layered_chances_0(albedo_16, metallic_14, reflectance_15, energy_15, layers_21));
    o_14.pdf_4 = _S134;
    o_14.weight_1 = layered_sampled_0(n_15, v_22, o_14.direction_6, albedo_16, metallic_14, roughness_24, reflectance_15, energy_15, layers_21) / vec3<f32>(max(_S134, 9.99999997475242708e-07f));
    return o_14;
}

fn sky_light_sample_0( scene_6 : FloorScene_0,  s_13 : TracedSurface_0,  v_23 : vec3<f32>,  energy_16 : vec2<f32>,  rng_7 : ptr<function, PathRng_0>) -> LightSample_0
{
    var o_15 : LightSample_0;
    o_15.radiance_1 = vec3<f32>(0.0f);
    o_15.l_0 = vec3<f32>(0.0f, 1.0f, 0.0f);
    o_15.distance_0 = 0.0f;
    o_15.blends_1 = u32(0);
    var o_16 : LightSample_0 = o_15;
    if((FloorScene_sky_table_edge_0(scene_6)) == u32(0))
    {
        return o_16;
    }
    var pick_1 : vec2<f32> = rng_next_pair_0(&((*rng_7)));
    var _S135 : vec2<f32> = rng_next_pair_0(&((*rng_7)));
    var sky_4 : SkyDraw_0 = draw_sky_0(scene_6, pick_1, _S135);
    var bounce_3 : Bounce_0 = layered_towards_0(sky_4.direction_1, s_13.normal_0, s_13.face_normal_0, v_23, s_13.albedo_0, s_13.metallic_0, s_13.roughness_0, hit_reflectance_0(s_13), energy_16, s_13.layers_0);
    o_16.l_0 = bounce_3.direction_6;
    o_16.distance_0 = 10000.0f;
    o_16.blends_1 = blend_choice_0((*rng_7), u32(1));
    var _S136 : bool;
    if(((bounce_3.pdf_4) <= 0.0f))
    {
        _S136 = true;
    }
    else
    {
        _S136 = ((sky_4.pdf_0) <= 0.0f);
    }
    if(_S136)
    {
        return o_16;
    }
    o_16.radiance_1 = bounce_3.weight_1 * vec3<f32>((bounce_3.pdf_4 / sky_4.pdf_0 * power_heuristic_0(sky_4.pdf_0, bounce_3.pdf_4))) * FloorScene_bounce_sky_0(scene_6, s_13.position_0, o_16.l_0);
    return o_16;
}

fn bounced_cone_0( cone_1 : RayCone_0,  t_6 : f32,  pdf_7 : f32) -> RayCone_0
{
    var next_0 : RayCone_0;
    next_0.width_0 = cone_1.width_0 + cone_1.spread_0 * t_6;
    next_0.spread_0 = cone_1.spread_0 + 0.25f / sqrt(3.1415927410125732f * max(pdf_7, 9.9999997473787516e-05f));
    return next_0;
}

fn FloorScene_emitter_surface_0( this_22 : FloorScene_0,  ray_5 : TracedSegment_0,  drawn_0 : EmitterPoint_0) -> TracedSurface_0
{
    return FloorScene_lamp_surface_0(this_22, ray_5, ray_5.tmax_0);
}

fn emission_towards_0( s_14 : TracedSurface_0,  v_24 : vec3<f32>) -> vec3<f32>
{
    var layers_22 : SurfaceLayers_0 = s_14.layers_0;
    coat_toward_0(&(layers_22), facing_normal_0(s_14, v_24), v_24);
    return s_14.emissive_0 * vec3<f32>(coat_transmission_0(layers_22));
}

fn emitter_light_sample_0( scene_7 : FloorScene_0,  s_15 : TracedSurface_0,  arrived_0 : TracedSegment_0,  energy_17 : vec2<f32>,  rng_8 : ptr<function, PathRng_0>) -> LightSample_0
{
    var o_17 : LightSample_0;
    o_17.radiance_1 = vec3<f32>(0.0f);
    o_17.l_0 = vec3<f32>(0.0f, 1.0f, 0.0f);
    o_17.distance_0 = 0.0f;
    o_17.blends_1 = u32(0);
    var o_18 : LightSample_0 = o_17;
    if((FloorScene_emitter_instances_0(scene_7)) == u32(0))
    {
        return o_18;
    }
    var which_1 : vec2<f32> = rng_next_pair_0(&((*rng_8)));
    var part_1 : vec2<f32> = rng_next_pair_0(&((*rng_8)));
    var _S137 : vec2<f32> = rng_next_pair_0(&((*rng_8)));
    var drawn_1 : EmitterPoint_0 = draw_emitter_0(scene_7, which_1, part_1, _S137);
    var ray_6 : TracedSegment_0;
    var _S138 : vec3<f32> = s_15.position_0 + s_15.face_normal_0 * vec3<f32>(9.9999997473787516e-05f);
    ray_6.origin_0 = _S138;
    ray_6.tmin_0 = 0.0010000000474974513f;
    var _S139 : f32 = distance(drawn_1.position_2, _S138);
    ray_6.tmax_0 = _S139;
    var _S140 : bool;
    if((_S139 <= 0.0010000000474974513f))
    {
        _S140 = true;
    }
    else
    {
        _S140 = ((ray_6.tmax_0) >= 10000.0f);
    }
    if(_S140)
    {
        return o_18;
    }
    var bounce_4 : Bounce_0 = layered_towards_0(drawn_1.position_2 - ray_6.origin_0, s_15.normal_0, s_15.face_normal_0, - arrived_0.direction_2, s_15.albedo_0, s_15.metallic_0, s_15.roughness_0, hit_reflectance_0(s_15), energy_17, s_15.layers_0);
    ray_6.direction_2 = bounce_4.direction_6;
    ray_6.cone_0 = bounced_cone_0(arrived_0.cone_0, distance(arrived_0.origin_0, s_15.position_0), bounce_4.pdf_4);
    var _S141 : u32 = blend_choice_0((*rng_8), u32(2));
    ray_6.blends_0 = _S141;
    o_18.blends_1 = _S141;
    o_18.l_0 = bounce_4.direction_6;
    o_18.distance_0 = ray_6.tmax_0 * 0.99989998340606689f;
    var pdf_8 : f32 = emitter_pdf_0(drawn_1.density_0, drawn_1.normal_1, bounce_4.direction_6, ray_6.tmax_0);
    if(((bounce_4.pdf_4) <= 0.0f))
    {
        _S140 = true;
    }
    else
    {
        _S140 = (pdf_8 <= 0.0f);
    }
    if(_S140)
    {
        return o_18;
    }
    o_18.radiance_1 = bounce_4.weight_1 * vec3<f32>((bounce_4.pdf_4 / pdf_8 * power_heuristic_0(pdf_8, bounce_4.pdf_4))) * emission_towards_0(FloorScene_emitter_surface_0(scene_7, ray_6, drawn_1), - o_18.l_0);
    return o_18;
}

fn FloorScene_visible_0( this_23 : FloorScene_0,  s_16 : TracedSurface_0,  l_20 : vec3<f32>,  distance_8 : f32,  blends_2 : u32) -> bool
{
    return ((l_20.x) < 0.5f);
}

fn shadowed_0( scene_8 : FloorScene_0,  s_17 : TracedSurface_0,  light_4 : LightSample_0) -> vec3<f32>
{
    var _S142 : bool;
    if((any((((light_4.radiance_1) > vec3<f32>(0.0f))))))
    {
        _S142 = FloorScene_visible_0(scene_8, s_17, light_4.l_0, light_4.distance_0, light_4.blends_1);
    }
    else
    {
        _S142 = false;
    }
    var _S143 : vec3<f32>;
    if(_S142)
    {
        _S143 = light_4.radiance_1;
    }
    else
    {
        _S143 = vec3<f32>(0.0f);
    }
    return _S143;
}

fn next_event_0( scene_9 : FloorScene_0,  s_18 : TracedSurface_0,  takes_light_0 : bool,  bounces_0 : bool,  arrived_1 : TracedSegment_0,  energy_18 : vec2<f32>,  throughput_1 : vec3<f32>,  fog_9 : PathFog_0,  rng_9 : ptr<function, PathRng_0>) -> vec3<f32>
{
    var v_25 : vec3<f32> = - arrived_1.direction_2;
    if(FloorScene_furnace_on_0(scene_9))
    {
        return vec3<f32>(0.0f);
    }
    var o_19 : LightSample_0;
    var _S144 : vec3<f32> = vec3<f32>(0.0f);
    o_19.radiance_1 = _S144;
    o_19.l_0 = vec3<f32>(0.0f, 1.0f, 0.0f);
    o_19.distance_0 = 0.0f;
    o_19.blends_1 = u32(0);
    var lights_1 : array<LightSample_0, i32(5)>;
    lights_1[i32(0)] = o_19;
    lights_1[i32(1)] = o_19;
    lights_1[i32(2)] = o_19;
    lights_1[i32(3)] = o_19;
    lights_1[i32(4)] = fog_9.sun_1;
    if(takes_light_0)
    {
        var to_sun_2 : vec3<f32> = drawn_sun_direction_0(scene_9, &((*rng_9)));
        lights_1[i32(0)] = sun_light_sample_0(scene_9, s_18, v_25, energy_18, to_sun_2);
        var _S145 : LightSample_0 = picked_punctual_sample_0(scene_9, s_18, v_25, energy_18, &((*rng_9)));
        lights_1[i32(1)] = _S145;
        if(bounces_0)
        {
            var _S146 : LightSample_0 = sky_light_sample_0(scene_9, s_18, v_25, energy_18, &((*rng_9)));
            lights_1[i32(2)] = _S146;
            var _S147 : LightSample_0 = emitter_light_sample_0(scene_9, s_18, arrived_1, energy_18, &((*rng_9)));
            lights_1[i32(3)] = _S147;
        }
        lights_1[i32(0)].radiance_1 = lights_1[i32(0)].radiance_1 * throughput_1;
        lights_1[i32(1)].radiance_1 = lights_1[i32(1)].radiance_1 * throughput_1;
        lights_1[i32(2)].radiance_1 = lights_1[i32(2)].radiance_1 * throughput_1;
        lights_1[i32(3)].radiance_1 = lights_1[i32(3)].radiance_1 * throughput_1;
    }
    var i_3 : u32 = u32(0);
    var lit_0 : vec3<f32> = _S144;
    loop
    {
        if((i_3 < u32(5)))
        {
        }
        else
        {
            break;
        }
        var from_0 : TracedSurface_0;
        if(i_3 == u32(4))
        {
            from_0 = fog_9.point_0;
        }
        else
        {
            from_0 = s_18;
        }
        var lit_1 : vec3<f32> = lit_0 + shadowed_0(scene_9, from_0, lights_1[i_3]);
        i_3 = i_3 + u32(1);
        lit_0 = lit_1;
    }
    return lit_0;
}

fn cosine_direction_0( n_16 : vec3<f32>,  u_8 : vec2<f32>) -> vec3<f32>
{
    var theta_0 : f32 = 6.2831854820251465f * u_8.x;
    var z_0 : f32 = 2.0f * u_8.y - 1.0f;
    var r_2 : f32 = sqrt(max(1.0f - z_0 * z_0, 0.0f));
    var direction_9 : vec3<f32> = n_16 + vec3<f32>(r_2 * cos(theta_0), r_2 * sin(theta_0), z_0);
    var _S148 : vec3<f32>;
    if(((dot(direction_9, direction_9)) < 9.99999993922529029e-09f))
    {
        _S148 = n_16;
    }
    else
    {
        _S148 = direction_9;
    }
    return _S148;
}

fn sample_bounce_0( n_17 : vec3<f32>,  face_normal_4 : vec3<f32>,  v_26 : vec3<f32>,  albedo_17 : vec3<f32>,  metallic_15 : f32,  roughness_25 : f32,  reflectance_16 : vec4<f32>,  energy_19 : vec2<f32>,  rng_10 : ptr<function, PathRng_0>) -> Bounce_0
{
    var specular_2 : f32 = specular_lobe_probability_0(albedo_17, metallic_15, reflectance_16, max(dot(n_17, v_26), 9.9999997473787516e-05f));
    var alpha_9 : f32 = roughness_25 * roughness_25;
    var t_7 : vec3<f32>;
    var b_6 : vec3<f32>;
    orthonormal_basis_0(n_17, &(t_7), &(b_6));
    var _S149 : vec2<f32> = rng_next_pair_0(&((*rng_10)));
    var u_9 : vec2<f32> = _S149;
    var glossy_0 : bool = ((_S149.x) < specular_2);
    var _S150 : f32;
    if(glossy_0)
    {
        _S150 = u_9.x / specular_2;
    }
    else
    {
        _S150 = (u_9.x - specular_2) / (1.0f - specular_2);
    }
    u_9[i32(0)] = _S150;
    var direction_10 : vec3<f32>;
    if(glossy_0)
    {
        var h_8 : vec3<f32> = sample_ggx_visible_normal_0(vec3<f32>(dot(v_26, t_7), dot(v_26, b_6), dot(v_26, n_17)), alpha_9, u_9);
        direction_10 = reflect(- v_26, vec3<f32>(h_8.x) * t_7 + vec3<f32>(h_8.y) * b_6 + vec3<f32>(h_8.z) * n_17);
    }
    else
    {
        direction_10 = cosine_direction_0(n_17, u_9);
    }
    return bounce_towards_0(direction_10, n_17, face_normal_4, v_26, albedo_17, metallic_15, roughness_25, reflectance_16, energy_19);
}

fn mirrored_direction_0( n_18 : vec3<f32>,  v_27 : vec3<f32>,  alpha_10 : f32,  u_10 : vec2<f32>) -> vec3<f32>
{
    var t_8 : vec3<f32>;
    var b_7 : vec3<f32>;
    orthonormal_basis_0(n_18, &(t_8), &(b_7));
    var h_9 : vec3<f32> = sample_ggx_visible_normal_0(vec3<f32>(dot(v_27, t_8), dot(v_27, b_7), dot(v_27, n_18)), alpha_10, u_10);
    return normalize(reflect(- v_27, vec3<f32>(h_9.x) * t_8 + vec3<f32>(h_9.y) * b_7 + vec3<f32>(h_9.z) * n_18));
}

fn base_direction_0( n_19 : vec3<f32>,  v_28 : vec3<f32>,  roughness_26 : f32,  layers_23 : SurfaceLayers_0,  u_11 : vec2<f32>) -> vec3<f32>
{
    if(((layers_23.anisotropy_0) <= 0.0f))
    {
        return mirrored_direction_0(n_19, v_28, roughness_26 * roughness_26, u_11);
    }
    var h_10 : vec3<f32> = stretched_normal_0(stretched_frame_0(n_19, layers_23.stretch_0, v_28), layers_23.stretch_alpha_0, u_11);
    return normalize(reflect(- v_28, vec3<f32>(h_10.x) * layers_23.stretch_0 + vec3<f32>(h_10.y) * cross(n_19, layers_23.stretch_0) + vec3<f32>(h_10.z) * n_19));
}

fn scattered_direction_0( n_20 : vec3<f32>,  u_12 : vec2<f32>) -> vec3<f32>
{
    var theta_1 : f32 = 6.2831854820251465f * u_12.x;
    var z_1 : f32 = 2.0f * u_12.y - 1.0f;
    var r_3 : f32 = sqrt(max(1.0f - z_1 * z_1, 0.0f));
    var direction_11 : vec3<f32> = n_20 + vec3<f32>(r_3 * cos(theta_1), r_3 * sin(theta_1), z_1);
    var _S151 : vec3<f32>;
    if(((dot(direction_11, direction_11)) < 9.99999993922529029e-09f))
    {
        _S151 = n_20;
    }
    else
    {
        _S151 = direction_11;
    }
    return normalize(_S151);
}

fn even_direction_0( n_21 : vec3<f32>,  u_13 : vec2<f32>) -> vec3<f32>
{
    var t_9 : vec3<f32>;
    var b_8 : vec3<f32>;
    orthonormal_basis_0(n_21, &(t_9), &(b_8));
    var phi_1 : f32 = 6.2831854820251465f * u_13.x;
    var _S152 : f32 = u_13.y;
    var across_3 : f32 = sqrt(max(1.0f - _S152 * _S152, 0.0f));
    return normalize(vec3<f32>((across_3 * cos(phi_1))) * t_9 + vec3<f32>((across_3 * sin(phi_1))) * b_8 + vec3<f32>(_S152) * n_21);
}

fn layered_bounce_0( n_22 : vec3<f32>,  face_normal_5 : vec3<f32>,  v_29 : vec3<f32>,  albedo_18 : vec3<f32>,  metallic_16 : f32,  roughness_27 : f32,  reflectance_17 : vec4<f32>,  energy_20 : vec2<f32>,  layers_24 : SurfaceLayers_0,  rng_11 : ptr<function, PathRng_0>) -> Bounce_0
{
    if(!has_layers_0(layers_24))
    {
        var _S153 : Bounce_0 = sample_bounce_0(n_22, face_normal_5, v_29, albedo_18, metallic_16, roughness_27, reflectance_17, energy_20, &((*rng_11)));
        return _S153;
    }
    var chances_1 : vec4<f32> = layered_chances_0(albedo_18, metallic_16, reflectance_17, energy_20, layers_24);
    var u_14 : vec2<f32> = rng_next_pair_0(&((*rng_11)));
    var _S154 : f32 = chances_1.x;
    var _S155 : f32 = chances_1.y;
    var glossy_1 : f32 = _S154 + _S155;
    var _S156 : f32 = u_14.x;
    var direction_12 : vec3<f32>;
    if((_S156 < _S154))
    {
        var _S157 : f32 = layers_24.coat_roughness_0;
        direction_12 = mirrored_direction_0(layers_24.coat_normal_0, v_29, _S157 * _S157, vec2<f32>(_S156 / _S154, u_14.y));
    }
    else
    {
        if((_S156 < glossy_1))
        {
            direction_12 = base_direction_0(n_22, v_29, roughness_27, layers_24, vec2<f32>((_S156 - _S154) / _S155, u_14.y));
        }
        else
        {
            var _S158 : f32 = chances_1.z;
            var _S159 : bool;
            if((_S156 < (glossy_1 + _S158)))
            {
                _S159 = true;
            }
            else
            {
                _S159 = ((chances_1.w) <= 0.0f);
            }
            if(_S159)
            {
                direction_12 = scattered_direction_0(n_22, vec2<f32>(saturate((_S156 - glossy_1) / max(_S158, 9.99999997475242708e-07f)), u_14.y));
            }
            else
            {
                direction_12 = even_direction_0(n_22, vec2<f32>(saturate((_S156 - glossy_1 - _S158) / chances_1.w), u_14.y));
            }
        }
    }
    return layered_towards_0(direction_12, n_22, face_normal_5, v_29, albedo_18, metallic_16, roughness_27, reflectance_17, energy_20, layers_24);
}

fn trace_path_0( scene_10 : FloorScene_0,  camera_0 : TracedSegment_0,  max_bounces_0 : u32,  rng_12 : ptr<function, PathRng_0>,  depth_1 : ptr<function, PathDepth_0>) -> vec3<f32>
{
    var probing_0 : bool = (*depth_1).wanted_0;
    var ray_7 : TracedSegment_0;
    var _S160 : TracedSegment_0;
    if((*depth_1).wanted_0)
    {
        _S160 = (*depth_1).ray_0;
    }
    else
    {
        _S160 = camera_0;
    }
    ray_7 = _S160;
    var _S161 : vec3<f32> = vec3<f32>(1.0f);
    var throughput_2 : vec3<f32> = _S161;
    var _S162 : vec3<f32> = vec3<f32>(0.0f);
    var probing_1 : bool = probing_0;
    var bounce_pdf_0 : f32 = 0.0f;
    var bounce_5 : u32 = u32(0);
    var radiance_8 : vec3<f32> = _S162;
    loop
    {
        var _S163 : bool;
        if(probing_1)
        {
            _S163 = true;
        }
        else
        {
            _S163 = (bounce_5 < max_bounces_0);
        }
        if(_S163)
        {
        }
        else
        {
            break;
        }
        var _S164 : bool = !probing_1;
        var _S165 : bool;
        if(_S164)
        {
            var _S166 : bool = russian_roulette_survives_0(bounce_5, &(throughput_2), &((*rng_12)));
            _S165 = !_S166;
        }
        else
        {
            _S165 = false;
        }
        if(_S165)
        {
            break;
        }
        if(_S164)
        {
            ray_7.blends_0 = blend_choice_0((*rng_12), u32(0));
        }
        var s_19 : TracedSurface_0;
        var hit_2 : bool = FloorScene_closest_0(scene_10, ray_7, &(s_19));
        if(probing_1)
        {
            (*depth_1).hit_0 = hit_2;
            (*depth_1).position_3 = s_19.position_0;
            ray_7 = camera_0;
            probing_1 = false;
            continue;
        }
        if(FloorScene_furnace_on_0(scene_10))
        {
            s_19 = furnace_surface_0(scene_10, s_19);
        }
        var _S167 : PathFog_0 = no_path_fog_0();
        var _S168 : bool = bounce_5 == u32(0);
        var fog_10 : PathFog_0;
        if(_S168)
        {
            var _S169 : PathFog_0 = path_fog_0(scene_10, ray_7.direction_2, hit_2, s_19.position_0, &((*rng_12)));
            fog_10 = _S169;
        }
        else
        {
            fog_10 = _S167;
        }
        var radiance_9 : vec3<f32> = radiance_8 + fog_10.sky_1;
        var _S170 : PathFog_0 = fog_10;
        throughput_2 = throughput_2 * fog_10.left_0;
        var _S171 : bool = !hit_2;
        var ends_0 : bool;
        if(_S171)
        {
            ends_0 = true;
        }
        else
        {
            ends_0 = s_19.unlit_0;
        }
        var v_30 : vec3<f32> = - ray_7.direction_2;
        var _S172 : vec3<f32> = facing_normal_0(s_19, v_30);
        s_19.normal_0 = _S172;
        var layers_25 : SurfaceLayers_0 = s_19.layers_0;
        var energy_21 : vec2<f32> = layers_toward_0(&(layers_25), _S172, v_30, s_19.roughness_0);
        s_19.layers_0 = layers_25;
        var _S173 : vec3<f32>;
        if(s_19.unlit_0)
        {
            _S173 = s_19.albedo_0;
        }
        else
        {
            _S173 = s_19.emissive_0 * vec3<f32>((coat_transmission_0(layers_25) * emission_share_0(s_19, ray_7, bounce_5, bounce_pdf_0)));
        }
        var own_0 : vec3<f32>;
        if(_S171)
        {
            var _S174 : vec3<f32> = path_miss_0(scene_10, ray_7.origin_0, ray_7.direction_2, bounce_5, bounce_pdf_0);
            own_0 = _S174;
        }
        else
        {
            own_0 = _S173;
        }
        if(_S168)
        {
            var _S175 : bool;
            if(hit_2)
            {
                _S175 = (*depth_1).hit_0;
            }
            else
            {
                _S175 = false;
            }
            var shared_0 : bool;
            if(_S175)
            {
                shared_0 = denoise_on_plane_0((*depth_1).position_3, s_19.position_0, s_19.face_normal_0, distance((*depth_1).position_3, ray_7.origin_0));
            }
            else
            {
                shared_0 = false;
            }
            var _S176 : vec3<f32>;
            if(shared_0)
            {
                _S176 = s_19.normal_0;
            }
            else
            {
                _S176 = _S162;
            }
            (*depth_1).normal_2 = _S176;
            var mirrored_2 : vec3<f32> = layered_albedo_0(hit_reflectance_0(s_19).xyz, layers_25);
            var scattered_0 : vec3<f32> = s_19.albedo_0 * vec3<f32>(layers_transmission_0(layers_25));
            var _S177 : vec3<f32>;
            if(ends_0)
            {
                _S177 = _S161;
            }
            else
            {
                _S177 = denoise_albedo_0(scattered_0, s_19.metallic_0, mirrored_2, _S170.left_0);
            }
            (*depth_1).albedo_1 = _S177;
        }
        var _S178 : vec3<f32> = throughput_2 * own_0;
        var _S179 : u32 = bounce_5 + u32(1);
        var _S180 : vec3<f32> = next_event_0(scene_10, s_19, !ends_0, (_S179 < max_bounces_0), ray_7, energy_21, throughput_2, fog_10, &((*rng_12)));
        var radiance_10 : vec3<f32> = radiance_9 + (_S178 + _S180);
        if(ends_0)
        {
            radiance_8 = radiance_10;
            break;
        }
        var next_1 : Bounce_0 = layered_bounce_0(s_19.normal_0, s_19.face_normal_0, v_30, s_19.albedo_0, s_19.metallic_0, s_19.roughness_0, hit_reflectance_0(s_19), energy_21, layers_25, &((*rng_12)));
        if((all(((next_1.weight_1) == _S162))))
        {
            radiance_8 = radiance_10;
            break;
        }
        throughput_2 = throughput_2 * next_1.weight_1;
        ray_7.cone_0 = bounced_cone_0(ray_7.cone_0, distance(ray_7.origin_0, s_19.position_0), next_1.pdf_4);
        ray_7.origin_0 = s_19.position_0 + s_19.face_normal_0 * vec3<f32>(9.9999997473787516e-05f);
        ray_7.tmin_0 = 0.0010000000474974513f;
        ray_7.direction_2 = next_1.direction_6;
        ray_7.tmax_0 = 10000.0f;
        bounce_pdf_0 = next_1.pdf_4;
        bounce_5 = _S179;
        radiance_8 = radiance_10;
    }
    return radiance_8;
}

struct VectorInputs_0
{
     at_4 : u32,
};

fn vector_inputs_0( case_index_0 : u32) -> VectorInputs_0
{
    var inputs_0 : VectorInputs_0;
    inputs_0.at_4 = u32(2) + case_index_0 * vectorInputs_0[i32(0)];
    return inputs_0;
}

fn VectorInputs_u32_0( this_24 : ptr<function, VectorInputs_0>) -> u32
{
    var word_1 : u32 = vectorInputs_0[(*this_24).at_4];
    (*this_24).at_4 = (*this_24).at_4 + u32(1);
    return word_1;
}

fn VectorInputs_f32_0( this_25 : ptr<function, VectorInputs_0>) -> f32
{
    var _S181 : u32 = VectorInputs_u32_0(&((*this_25)));
    return (bitcast<f32>((_S181)));
}

fn VectorInputs_f32x3_0( this_26 : ptr<function, VectorInputs_0>) -> vec3<f32>
{
    var x_10 : f32 = VectorInputs_f32_0(&((*this_26)));
    var y_0 : f32 = VectorInputs_f32_0(&((*this_26)));
    var z_2 : f32 = VectorInputs_f32_0(&((*this_26)));
    return vec3<f32>(x_10, y_0, z_2);
}

fn VectorInputs_f32x4_0( this_27 : ptr<function, VectorInputs_0>) -> vec4<f32>
{
    var xyz_0 : vec3<f32> = VectorInputs_f32x3_0(&((*this_27)));
    var w_0 : f32 = VectorInputs_f32_0(&((*this_27)));
    return vec4<f32>(xyz_0, w_0);
}

fn unpack_punctual_light_0( a_6 : vec4<f32>,  b_9 : vec4<f32>,  c_4 : vec4<f32>,  d_3 : vec4<f32>) -> PunctualLight_0
{
    var light_5 : PunctualLight_0;
    light_5.position_1 = a_6.xyz;
    light_5.kind_0 = a_6.w;
    light_5.radiance_0 = b_9.xyz;
    light_5.range_0 = b_9.w;
    light_5.direction_0 = c_4.xyz;
    light_5.cos_inner_0 = c_4.w;
    light_5.cos_outer_0 = d_3.x;
    return light_5;
}

fn PathRng_x24init_0( seed_2 : u32,  index_10 : u32,  dimension_1 : u32) -> PathRng_0
{
    var _S182 : PathRng_0;
    _S182.seed_0 = seed_2;
    _S182.index_6 = index_10;
    _S182.dimension_0 = dimension_1;
    return _S182;
}

fn read_rng_0( inputs_1 : ptr<function, VectorInputs_0>) -> PathRng_0
{
    var seed_3 : u32 = VectorInputs_u32_0(&((*inputs_1)));
    var index_11 : u32 = VectorInputs_u32_0(&((*inputs_1)));
    var _S183 : u32 = VectorInputs_u32_0(&((*inputs_1)));
    return PathRng_x24init_0(seed_3, index_11, _S183);
}

fn normalize_or_0( v_31 : vec3<f32>,  fallback_0 : vec3<f32>) -> vec3<f32>
{
    var _S184 : vec3<f32>;
    if(((dot(v_31, v_31)) > 1.00000000317107685e-30f))
    {
        _S184 = normalize(v_31);
    }
    else
    {
        _S184 = fallback_0;
    }
    return _S184;
}

fn material_layers_0( lobes_0 : vec4<f32>,  sheen_2 : vec4<f32>,  normal_6 : vec3<f32>,  tangent_0 : vec4<f32>,  front_face_0 : bool) -> SurfaceLayers_0
{
    var layers_26 : SurfaceLayers_0 = no_layers_0();
    layers_26.coat_0 = lobes_0.x;
    layers_26.coat_roughness_0 = max(lobes_0.y, 0.045000001788139343f);
    var _S185 : vec3<f32>;
    if(front_face_0)
    {
        _S185 = normal_6;
    }
    else
    {
        _S185 = - normal_6;
    }
    layers_26.coat_normal_0 = _S185;
    layers_26.sheen_0 = sheen_2.xyz;
    layers_26.sheen_roughness_0 = max(sheen_2.w, 0.070000000298023224f);
    layers_26.anisotropy_0 = lobes_0.z;
    var _S186 : vec3<f32> = tangent_0.xyz;
    var t_10 : vec3<f32> = normalize_or_0(_S186 - normal_6 * vec3<f32>(dot(normal_6, _S186)), vec3<f32>(0.0f));
    var _S187 : f32 = lobes_0.w;
    layers_26.stretch_0 = vec3<f32>(cos(_S187)) * t_10 + vec3<f32>((sin(_S187) * tangent_0.w)) * cross(normal_6, t_10);
    return layers_26;
}

struct VectorOutputs_0
{
     at_5 : u32,
};

fn vector_outputs_0( case_index_1 : u32) -> VectorOutputs_0
{
    var outputs_0 : VectorOutputs_0;
    outputs_0.at_5 = case_index_1 * vectorInputs_0[i32(1)];
    return outputs_0;
}

fn VectorOutputs_put_0( this_28 : ptr<function, VectorOutputs_0>,  word_2 : u32)
{
    vectorOutputs_0[(*this_28).at_5] = word_2;
    (*this_28).at_5 = (*this_28).at_5 + u32(1);
    return;
}

fn VectorOutputs_put_1( this_29 : ptr<function, VectorOutputs_0>,  value_0 : f32)
{
    VectorOutputs_put_0(&((*this_29)), (bitcast<u32>((value_0))));
    return;
}

fn VectorOutputs_put_2( this_30 : ptr<function, VectorOutputs_0>,  value_1 : vec3<f32>)
{
    VectorOutputs_put_1(&((*this_30)), value_1.x);
    VectorOutputs_put_1(&((*this_30)), value_1.y);
    VectorOutputs_put_1(&((*this_30)), value_1.z);
    return;
}

fn VectorOutputs_put_3( this_31 : ptr<function, VectorOutputs_0>,  value_2 : vec4<f32>)
{
    VectorOutputs_put_2(&((*this_31)), value_2.xyz);
    VectorOutputs_put_1(&((*this_31)), value_2.w);
    return;
}

fn TracedSegment_x24init_0( origin_3 : vec3<f32>,  tmin_1 : f32,  direction_13 : vec3<f32>,  tmax_1 : f32,  cone_2 : RayCone_0,  blends_3 : u32) -> TracedSegment_0
{
    var _S188 : TracedSegment_0;
    _S188.origin_0 = origin_3;
    _S188.tmin_0 = tmin_1;
    _S188.direction_2 = direction_13;
    _S188.tmax_0 = tmax_1;
    _S188.cone_0 = cone_2;
    _S188.blends_0 = blends_3;
    return _S188;
}

fn no_depth_0() -> PathDepth_0
{
    var d_4 : PathDepth_0;
    d_4.wanted_0 = false;
    var _S189 : vec3<f32> = vec3<f32>(0.0f);
    d_4.ray_0.origin_0 = _S189;
    d_4.ray_0.tmin_0 = 0.0f;
    d_4.ray_0.direction_2 = vec3<f32>(0.0f, 0.0f, 1.0f);
    d_4.ray_0.tmax_0 = 0.0f;
    d_4.ray_0.cone_0.width_0 = 0.0f;
    d_4.ray_0.cone_0.spread_0 = 0.0f;
    d_4.ray_0.blends_0 = u32(1);
    d_4.hit_0 = false;
    d_4.position_3 = _S189;
    d_4.albedo_1 = vec3<f32>(1.0f);
    d_4.normal_2 = _S189;
    return d_4;
}

@compute
@workgroup_size(1, 1, 1)
fn path_integrator_test_main(@builtin(global_invocation_id) tid_0 : vec3<u32>)
{
    var _S190 : u32 = tid_0.x;
    var inputs_2 : VectorInputs_0 = vector_inputs_0(_S190);
    var scene_11 : FloorScene_0;
    var _S191 : vec3<f32> = vec3<f32>(0.0f);
    var _S192 : vec4<f32> = vec4<f32>(0.0f);
    var _S193 : vec2<f32> = vec2<f32>(0.0f);
    var s_20 : TracedSurface_0 = TracedSurface_x24init_0(_S191, _S191, _S191, _S191, _S191, 0.0f, _S192, 0.0f, 0.0f, 0.0f, false, SurfaceLayers_x24init_0(0.0f, 0.0f, _S191, _S193, _S191, 0.0f, 0.0f, 0.0f, _S191, _S193), 0.0f);
    scene_11.floor_0 = s_20;
    const _S194 : vec3<f32> = vec3<f32>(0.0f, 1.0f, 0.0f);
    scene_11.floor_0.face_normal_0 = _S194;
    var _S195 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_2));
    scene_11.floor_0.normal_0 = _S195;
    var _S196 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_2));
    scene_11.floor_0.albedo_0 = _S196;
    var _S197 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_2));
    scene_11.floor_0.emissive_0 = _S197;
    var _S198 : f32 = VectorInputs_f32_0(&(inputs_2));
    scene_11.floor_0.metallic_0 = _S198;
    var _S199 : f32 = VectorInputs_f32_0(&(inputs_2));
    scene_11.floor_0.roughness_0 = _S199;
    var _S200 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_2));
    scene_11.floor_0.dielectric_0 = _S200;
    scene_11.floor_0.occlusion_0 = 1.0f;
    var _S201 : u32 = VectorInputs_u32_0(&(inputs_2));
    scene_11.floor_0.unlit_0 = _S201 != u32(0);
    var _S202 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_2));
    scene_11.sun_l_0 = _S202;
    var _S203 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_2));
    scene_11.sun_rad_0 = _S203;
    var a_7 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_2));
    var b_10 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_2));
    var c_5 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_2));
    var d_5 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_2));
    var _S204 : PunctualLight_0 = unpack_punctual_light_0(a_7, b_10, c_5, d_5);
    scene_11.light_0 = _S204;
    var _S205 : u32 = VectorInputs_u32_0(&(inputs_2));
    scene_11.lights_0 = _S205;
    var _S206 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_2));
    scene_11.furnace_0 = _S206;
    var camera_1 : TracedSegment_0;
    camera_1.cone_0.width_0 = 0.25f;
    camera_1.cone_0.spread_0 = 0.125f;
    camera_1.blends_0 = u32(0);
    var _S207 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_2));
    camera_1.origin_0 = _S207;
    camera_1.tmin_0 = 0.0f;
    var _S208 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_2));
    camera_1.direction_2 = _S208;
    var _S209 : f32 = VectorInputs_f32_0(&(inputs_2));
    camera_1.tmax_0 = _S209;
    var max_bounces_1 : u32 = VectorInputs_u32_0(&(inputs_2));
    var rng_13 : PathRng_0 = read_rng_0(&(inputs_2));
    var _S210 : u32 = VectorInputs_u32_0(&(inputs_2));
    var probe_0 : bool = _S210 != u32(0);
    var s_21 : TracedSurface_0 = scene_11.floor_0;
    var _S211 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_2));
    s_21.position_0 = _S211;
    var v_32 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_2));
    var _S212 : f32 = VectorInputs_f32_0(&(inputs_2));
    scene_11.sun_t_0 = _S212;
    var _S213 : f32 = VectorInputs_f32_0(&(inputs_2));
    scene_11.sun_tan_0 = _S213;
    var lobes_1 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_2));
    var sheen_3 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_2));
    var vertex_normal_0 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_2));
    var _S214 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_2));
    var _S215 : SurfaceLayers_0 = material_layers_0(lobes_1, sheen_3, vertex_normal_0, _S214, true);
    scene_11.floor_0.layers_0 = _S215;
    var _S216 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_2));
    scene_11.air_1.air_0 = _S216;
    var _S217 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_2));
    scene_11.air_1.sky_0 = _S217;
    scene_11.air_1.eye_0 = vec4<f32>(_S207, 1.0f);
    scene_11.air_1.axis_0 = vec4<f32>(_S208, 0.0f);
    scene_11.air_1.corner_0 = _S192;
    scene_11.air_1.across_0 = _S192;
    scene_11.air_1.down_0 = _S192;
    scene_11.air_1.to_sun_0 = vec4<f32>(_S202, 0.0f);
    scene_11.air_1.sun_0 = vec4<f32>(_S203, 0.0f);
    var _S218 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_2));
    scene_11.air_1.far_takes_0 = vec4<f32>(_S218, 0.0f);
    var _S219 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_2));
    scene_11.air_1.far_molecules_0 = vec4<f32>(_S219, 0.0f);
    var _S220 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_2));
    scene_11.air_1.far_haze_0 = vec4<f32>(_S220, 0.0f);
    var _S221 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_2));
    scene_11.air_1.far_glow_0 = vec4<f32>(_S221, 0.0f);
    var _S222 : u32 = VectorInputs_u32_0(&(inputs_2));
    scene_11.table_edge_0 = _S222;
    var _S223 : f32 = VectorInputs_f32_0(&(inputs_2));
    scene_11.table_yaw_0 = _S223;
    var bounce_pdf_1 : f32 = VectorInputs_f32_0(&(inputs_2));
    var _S224 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_2));
    scene_11.lamp_0 = _S224;
    var layers_27 : SurfaceLayers_0 = _S215;
    var energy_22 : vec2<f32> = layers_toward_0(&(layers_27), s_21.normal_0, v_32, s_21.roughness_0);
    s_21.layers_0 = layers_27;
    var outputs_1 : VectorOutputs_0 = vector_outputs_0(_S190);
    VectorOutputs_put_3(&(outputs_1), vec4<f32>(s_20.position_0.x + s_20.normal_0.y + s_20.face_normal_0.z, s_20.albedo_0.x + s_20.emissive_0.y, s_20.roughness_0 + s_20.metallic_0 + s_20.occlusion_0, f32(s_20.unlit_0)));
    var o_20 : LightSample_0;
    o_20.radiance_1 = _S191;
    o_20.l_0 = _S194;
    o_20.distance_0 = 0.0f;
    o_20.blends_1 = u32(0);
    VectorOutputs_put_3(&(outputs_1), hit_reflectance_0(s_21));
    VectorOutputs_put_3(&(outputs_1), vec4<f32>(o_20.radiance_1, o_20.distance_0));
    VectorOutputs_put_2(&(outputs_1), o_20.l_0);
    var sun_3 : LightSample_0 = sun_sample_0(s_21, v_32, energy_22, _S202, _S203);
    VectorOutputs_put_2(&(outputs_1), sun_3.radiance_1);
    VectorOutputs_put_2(&(outputs_1), sun_3.l_0);
    VectorOutputs_put_1(&(outputs_1), sun_3.distance_0);
    VectorOutputs_put_2(&(outputs_1), sun_light_sample_0(scene_11, s_21, v_32, energy_22, _S202).radiance_1);
    var drawn_rng_0 : PathRng_0 = rng_13;
    var _S225 : vec3<f32> = drawn_sun_direction_0(scene_11, &(drawn_rng_0));
    VectorOutputs_put_2(&(outputs_1), _S225);
    VectorOutputs_put_0(&(outputs_1), drawn_rng_0.dimension_0);
    var punctual_0 : LightSample_0 = punctual_sample_0(s_21, v_32, energy_22, _S204);
    VectorOutputs_put_2(&(outputs_1), punctual_0.radiance_1);
    VectorOutputs_put_2(&(outputs_1), punctual_0.l_0);
    VectorOutputs_put_1(&(outputs_1), punctual_0.distance_0);
    VectorOutputs_put_2(&(outputs_1), shadowed_0(scene_11, s_21, sun_3));
    VectorOutputs_put_2(&(outputs_1), shadowed_0(scene_11, s_21, punctual_0));
    var picked_rng_0 : PathRng_0 = rng_13;
    var _S226 : LightSample_0 = picked_punctual_sample_0(scene_11, s_21, v_32, energy_22, &(picked_rng_0));
    VectorOutputs_put_2(&(outputs_1), _S226.radiance_1);
    VectorOutputs_put_0(&(outputs_1), picked_rng_0.dimension_0);
    var clear_0 : PathFog_0 = no_path_fog_0();
    VectorOutputs_put_2(&(outputs_1), clear_0.left_0);
    VectorOutputs_put_2(&(outputs_1), clear_0.sky_1 + clear_0.point_0.position_0 + clear_0.sun_1.radiance_1);
    var fog_rng_0 : PathRng_0 = rng_13;
    var misty_0 : PathFog_0 = path_fog_0(scene_11, normalize(_S211 - _S207), true, _S211, &(fog_rng_0));
    VectorOutputs_put_2(&(outputs_1), misty_0.left_0);
    VectorOutputs_put_2(&(outputs_1), misty_0.sky_1);
    VectorOutputs_put_2(&(outputs_1), misty_0.point_0.position_0);
    VectorOutputs_put_2(&(outputs_1), misty_0.sun_1.radiance_1);
    VectorOutputs_put_2(&(outputs_1), misty_0.sun_1.l_0);
    VectorOutputs_put_0(&(outputs_1), fog_rng_0.dimension_0);
    var sky_rng_0 : PathRng_0 = rng_13;
    var before_sky_0 : PathFog_0 = path_fog_0(scene_11, _S208, false, _S211, &(sky_rng_0));
    VectorOutputs_put_2(&(outputs_1), before_sky_0.left_0);
    VectorOutputs_put_2(&(outputs_1), before_sky_0.sky_1);
    var arrived_2 : TracedSegment_0 = camera_1;
    arrived_2.direction_2 = - v_32;
    var event_rng_0 : PathRng_0 = rng_13;
    var _S227 : vec3<f32> = vec3<f32>(1.0f);
    var _S228 : vec3<f32> = next_event_0(scene_11, s_21, true, true, arrived_2, energy_22, _S227, clear_0, &(event_rng_0));
    VectorOutputs_put_2(&(outputs_1), _S228);
    VectorOutputs_put_0(&(outputs_1), event_rng_0.dimension_0);
    var both_rng_0 : PathRng_0 = rng_13;
    var _S229 : vec3<f32> = next_event_0(scene_11, s_21, true, true, arrived_2, energy_22, vec3<f32>(0.5f, 0.25f, 0.125f), misty_0, &(both_rng_0));
    VectorOutputs_put_2(&(outputs_1), _S229);
    var fog_only_rng_0 : PathRng_0 = rng_13;
    var _S230 : vec3<f32> = next_event_0(scene_11, s_21, false, true, arrived_2, energy_22, _S227, misty_0, &(fog_only_rng_0));
    VectorOutputs_put_2(&(outputs_1), _S230);
    VectorOutputs_put_0(&(outputs_1), fog_only_rng_0.dimension_0);
    var last_rng_0 : PathRng_0 = rng_13;
    var _S231 : vec3<f32> = next_event_0(scene_11, s_21, true, false, arrived_2, energy_22, _S227, clear_0, &(last_rng_0));
    VectorOutputs_put_2(&(outputs_1), _S231);
    VectorOutputs_put_0(&(outputs_1), last_rng_0.dimension_0);
    var table_rng_0 : PathRng_0 = rng_13;
    var sky_5 : LightSample_0 = sky_light_sample_0(scene_11, s_21, v_32, energy_22, &(table_rng_0));
    VectorOutputs_put_2(&(outputs_1), sky_5.radiance_1);
    VectorOutputs_put_2(&(outputs_1), sky_5.l_0);
    VectorOutputs_put_1(&(outputs_1), sky_5.distance_0);
    VectorOutputs_put_0(&(outputs_1), table_rng_0.dimension_0);
    VectorOutputs_put_2(&(outputs_1), facing_normal_0(s_21, v_32));
    VectorOutputs_put_2(&(outputs_1), emission_towards_0(scene_11.floor_0, v_32));
    var lamp_rng_0 : PathRng_0 = rng_13;
    var lamp_1 : LightSample_0 = emitter_light_sample_0(scene_11, s_21, arrived_2, energy_22, &(lamp_rng_0));
    VectorOutputs_put_2(&(outputs_1), lamp_1.radiance_1);
    VectorOutputs_put_2(&(outputs_1), lamp_1.l_0);
    VectorOutputs_put_1(&(outputs_1), lamp_1.distance_0);
    VectorOutputs_put_0(&(outputs_1), lamp_rng_0.dimension_0);
    var up_1 : TracedSegment_0 = TracedSegment_x24init_0(_S211, 0.0f, _S194, 10000.0f, camera_1.cone_0, u32(0));
    var above_0 : TracedSurface_0;
    var lit_above_0 : bool = FloorScene_closest_0(scene_11, up_1, &(above_0));
    var _S232 : f32;
    if(lit_above_0)
    {
        _S232 = above_0.emitter_density_0;
    }
    else
    {
        _S232 = 0.0f;
    }
    VectorOutputs_put_1(&(outputs_1), _S232);
    VectorOutputs_put_1(&(outputs_1), emission_share_0(above_0, up_1, u32(0), bounce_pdf_1));
    VectorOutputs_put_1(&(outputs_1), emission_share_0(above_0, up_1, u32(1), bounce_pdf_1));
    var white_0 : TracedSurface_0 = furnace_surface_0(scene_11, s_21);
    VectorOutputs_put_3(&(outputs_1), vec4<f32>(white_0.albedo_0.x, white_0.emissive_0.x, white_0.metallic_0, white_0.roughness_0));
    VectorOutputs_put_1(&(outputs_1), f32(white_0.unlit_0));
    var _S233 : u32;
    if(has_layers_0(white_0.layers_0))
    {
        _S233 = u32(1);
    }
    else
    {
        _S233 = u32(0);
    }
    VectorOutputs_put_0(&(outputs_1), _S233);
    var _S234 : vec3<f32> = path_miss_0(scene_11, camera_1.origin_0, camera_1.direction_2, u32(0), bounce_pdf_1);
    VectorOutputs_put_2(&(outputs_1), _S234);
    var _S235 : vec3<f32> = path_miss_0(scene_11, camera_1.origin_0, camera_1.direction_2, u32(1), bounce_pdf_1);
    VectorOutputs_put_2(&(outputs_1), _S235);
    var depth_2 : PathDepth_0 = no_depth_0();
    VectorOutputs_put_0(&(outputs_1), select(u32(0), u32(1), depth_2.wanted_0) + u32(2) * select(u32(0), u32(1), depth_2.hit_0));
    depth_2.wanted_0 = probe_0;
    depth_2.ray_0 = camera_1;
    var path_rng_0 : PathRng_0 = rng_13;
    var _S236 : vec3<f32> = trace_path_0(scene_11, camera_1, max_bounces_1, &(path_rng_0), &(depth_2));
    VectorOutputs_put_2(&(outputs_1), _S236);
    VectorOutputs_put_0(&(outputs_1), path_rng_0.dimension_0);
    VectorOutputs_put_0(&(outputs_1), select(u32(0), u32(1), depth_2.hit_0));
    VectorOutputs_put_2(&(outputs_1), depth_2.position_3);
    VectorOutputs_put_2(&(outputs_1), depth_2.albedo_1);
    return;
}

