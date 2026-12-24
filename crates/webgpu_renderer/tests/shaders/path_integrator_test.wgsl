@binding(0) @group(0) var<storage, read> vectorInputs_0 : array<u32>;

@binding(1) @group(0) var<storage, read_write> vectorOutputs_0 : array<u32>;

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
     unlit_0 : bool,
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
    var cells_0 : u32 = u32(6) * edge_1 * edge_1;
    var _S16 : u32 = min(u32(pick_0.x * f32(cells_0)), cells_0 - u32(1));
    var cell_0 : vec4<f32> = FloorScene_sky_table_cell_0(table_1, _S16);
    var kept_0 : bool = ((pick_0.y) < (cell_0.x));
    var index_2 : u32;
    if(!kept_0)
    {
        index_2 = u32(cell_0.y);
    }
    else
    {
        index_2 = _S16;
    }
    var row_0 : u32 = index_2 / edge_1;
    var _S17 : u32 = index_2 % edge_1;
    var _S18 : f32 = f32(_S17);
    var _S19 : u32 = row_0 % edge_1;
    var uv_3 : vec2<f32> = (vec2<f32>(_S18, f32(_S19)) + within_0) / vec2<f32>(f32(edge_1));
    var o_1 : SkyDraw_0;
    var _S20 : u32 = row_0 / edge_1;
    o_1.direction_1 = turn_about_up_0(cube_direction_0(_S20, uv_3), - FloorScene_sky_table_yaw_0(table_1));
    var _S21 : f32;
    if(kept_0)
    {
        _S21 = cell_0.z;
    }
    else
    {
        _S21 = cell_0.w;
    }
    o_1.pdf_0 = sky_cell_density_0(_S21, uv_3);
    return o_1;
}

struct TracedSegment_0
{
     origin_0 : vec3<f32>,
     tmin_0 : f32,
     direction_2 : vec3<f32>,
     tmax_0 : f32,
};

struct PathRng_0
{
     seed_0 : u32,
     index_3 : u32,
     dimension_0 : u32,
};

struct PathDepth_0
{
     wanted_0 : bool,
     ray_0 : TracedSegment_0,
     hit_0 : bool,
     position_2 : vec3<f32>,
     albedo_1 : vec3<f32>,
     normal_1 : vec3<f32>,
};

fn mix_bits_0( x_0 : u32) -> u32
{
    var state_0 : u32 = x_0 * u32(747796405) + u32(2891336453);
    var word_0 : u32 = ((((state_0 >> ((((state_0 >> (u32(28)))) + u32(4))))) ^ (state_0))) * u32(277803737);
    return (((word_0 >> (u32(22)))) ^ (word_0));
}

fn owen_scramble_0( x_1 : u32,  seed_1 : u32) -> u32
{
    var _S22 : u32 = reverseBits(x_1);
    var _S23 : u32 = (((_S22 ^ ((_S22 * u32(1025551850))))) + seed_1) * ((((seed_1 >> (u32(16)))) | (u32(1))));
    var _S24 : u32 = (_S23 ^ ((_S23 * u32(89287766))));
    return reverseBits((_S24 ^ ((_S24 * u32(1403136100)))));
}

fn sobol_second_0( index_4 : u32) -> u32
{
    var x_2 : u32 = reverseBits(index_4);
    var x_3 : u32 = (x_2 ^ (((x_2 << (u32(16))))));
    var x_4 : u32 = (x_3 ^ (((((x_3 & (u32(16711935)))) << (u32(8))))));
    var x_5 : u32 = (x_4 ^ (((((x_4 & (u32(252645135)))) << (u32(4))))));
    var x_6 : u32 = (x_5 ^ (((((x_5 & (u32(858993459)))) << (u32(2))))));
    return (x_6 ^ (((((x_6 & (u32(1431655765)))) << (u32(1))))));
}

fn rng_next_0( rng_0 : ptr<function, PathRng_0>) -> f32
{
    var pair_0 : u32 = mix_bits_0((((*rng_0).seed_0) ^ ((mix_bits_0((((*rng_0).dimension_0) >> (u32(1))))))));
    var index_5 : u32 = owen_scramble_0((*rng_0).index_3, pair_0);
    var second_0 : bool = ((((*rng_0).dimension_0) & (u32(1)))) != u32(0);
    var bits_0 : u32;
    if(second_0)
    {
        bits_0 = sobol_second_0(index_5);
    }
    else
    {
        bits_0 = reverseBits(index_5);
    }
    (*rng_0).dimension_0 = (*rng_0).dimension_0 + u32(1);
    var _S25 : u32;
    if(second_0)
    {
        _S25 = u32(2);
    }
    else
    {
        _S25 = u32(1);
    }
    return f32(owen_scramble_0(bits_0, mix_bits_0((pair_0 ^ (_S25))))) / 4.294967296e+09f;
}

fn russian_roulette_survives_0( bounce_0 : u32,  throughput_0 : ptr<function, vec3<f32>>,  rng_1 : ptr<function, PathRng_0>) -> bool
{
    if((bounce_0 < u32(3)))
    {
        return true;
    }
    var survival_0 : f32 = clamp(max((*throughput_0).x, max((*throughput_0).y, (*throughput_0).z)), 0.05000000074505806f, 0.94999998807907104f);
    var _S26 : f32 = rng_next_0(&((*rng_1)));
    if((_S26 > survival_0))
    {
        return false;
    }
    (*throughput_0) = (*throughput_0) / vec3<f32>(survival_0);
    return true;
}

fn FloorScene_closest_0( this_4 : FloorScene_0,  ray_1 : TracedSegment_0,  s_1 : ptr<function, TracedSurface_0>) -> bool
{
    var _S27 : f32 = ray_1.direction_2.y;
    var t_0 : f32 = - ray_1.origin_0.y / _S27;
    var found_0 : bool;
    if((_S27 < 0.0f))
    {
        found_0 = (t_0 >= (ray_1.tmin_0));
    }
    else
    {
        found_0 = false;
    }
    if(found_0)
    {
        found_0 = (t_0 <= (ray_1.tmax_0));
    }
    else
    {
        found_0 = false;
    }
    (*s_1) = this_4.floor_0;
    var _S28 : vec3<f32>;
    if(found_0)
    {
        _S28 = ray_1.origin_0 + ray_1.direction_2 * vec3<f32>(t_0);
    }
    else
    {
        _S28 = vec3<f32>(0.0f);
    }
    (*s_1).position_0 = _S28;
    return found_0;
}

fn FloorScene_furnace_on_0( this_5 : FloorScene_0) -> bool
{
    return ((this_5.furnace_0.w) > 0.5f);
}

fn FloorScene_furnace_material_0( this_6 : FloorScene_0) -> vec2<f32>
{
    return this_6.furnace_0.yz;
}

fn furnace_surface_0( scene_0 : FloorScene_0,  s_2 : TracedSurface_0) -> TracedSurface_0
{
    var _S29 : TracedSurface_0 = s_2;
    var material_0 : vec2<f32> = FloorScene_furnace_material_0(scene_0);
    _S29.albedo_0 = vec3<f32>(1.0f);
    _S29.emissive_0 = vec3<f32>(0.0f);
    _S29.unlit_0 = false;
    _S29.metallic_0 = material_0.x;
    _S29.roughness_0 = clamp(material_0.y, 0.045000001788139343f, 1.0f);
    return _S29;
}

struct LightSample_0
{
     radiance_1 : vec3<f32>,
     l_0 : vec3<f32>,
     distance_0 : f32,
};

struct PathFog_0
{
     left_0 : vec3<f32>,
     sky_1 : vec3<f32>,
     point_0 : TracedSurface_0,
     sun_1 : LightSample_0,
};

fn TracedSurface_x24init_0( position_3 : vec3<f32>,  face_normal_1 : vec3<f32>,  normal_2 : vec3<f32>,  albedo_2 : vec3<f32>,  emissive_1 : vec3<f32>,  metallic_1 : f32,  dielectric_1 : vec4<f32>,  roughness_1 : f32,  occlusion_1 : f32,  unlit_1 : bool) -> TracedSurface_0
{
    var _S30 : TracedSurface_0;
    _S30.position_0 = position_3;
    _S30.face_normal_0 = face_normal_1;
    _S30.normal_0 = normal_2;
    _S30.albedo_0 = albedo_2;
    _S30.emissive_0 = emissive_1;
    _S30.metallic_0 = metallic_1;
    _S30.dielectric_0 = dielectric_1;
    _S30.roughness_0 = roughness_1;
    _S30.occlusion_0 = occlusion_1;
    _S30.unlit_0 = unlit_1;
    return _S30;
}

fn no_path_fog_0() -> PathFog_0
{
    var o_2 : PathFog_0;
    o_2.left_0 = vec3<f32>(1.0f);
    var _S31 : vec3<f32> = vec3<f32>(0.0f);
    o_2.sky_1 = _S31;
    o_2.point_0 = TracedSurface_x24init_0(_S31, _S31, _S31, _S31, _S31, 0.0f, vec4<f32>(0.0f), 0.0f, 0.0f, false);
    var o_3 : LightSample_0;
    o_3.radiance_1 = _S31;
    o_3.l_0 = vec3<f32>(0.0f, 1.0f, 0.0f);
    o_3.distance_0 = 0.0f;
    o_2.sun_1 = o_3;
    return o_2;
}

struct Fog_0
{
     density_0 : f32,
     eye_height_0 : f32,
     inverse_height_0 : f32,
     reach_0 : f32,
     sky_2 : vec3<f32>,
     anisotropy_0 : f32,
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
    fog_0.density_0 = params_0.air_0.x;
    fog_0.eye_height_0 = params_0.air_0.y;
    fog_0.inverse_height_0 = params_0.air_0.z;
    fog_0.reach_0 = params_0.air_0.w;
    fog_0.sky_2 = params_0.sky_0.xyz;
    fog_0.anisotropy_0 = params_0.sky_0.w;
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

fn FloorScene_fog_0( this_7 : FloorScene_0) -> Fog_0
{
    return fog_unpack_0(this_7.air_1);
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
    var spread_0 : f32 = 1.6400001049041748f - 1.6000000238418579f * cosine_0;
    return (fog_3.far_molecules_1 + fog_3.far_haze_1 * vec3<f32>((0.71999990940093994f / (2.6400001049041748f * spread_0 * sqrt(spread_0))))) * vec3<f32>((0.059683103114366531f * (1.0f + cosine_0 * cosine_0))) + fog_3.far_glow_1;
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
    return fog_4.density_0 * distance_2 * mean_0;
}

fn fog_distance_0( fog_5 : Fog_0,  rise_1 : f32,  depth_0 : f32) -> f32
{
    var rise_in_heights_0 : f32 = rise_1 * fog_5.inverse_height_0;
    var climb_1 : f32 = depth_0 / max(fog_5.density_0 * fog_air_0(fog_5.eye_height_0), 1.00000000317107685e-30f) * rise_in_heights_0;
    if(((abs(climb_1)) < 0.0099999997764825821f))
    {
        return depth_0 / max(fog_5.density_0 * fog_air_0(fog_5.eye_height_0 + 0.5f * climb_1), 1.00000000317107685e-30f);
    }
    var below_0 : f32 = fog_air_below_0(fog_5.eye_height_0) + depth_0 * rise_in_heights_0 / fog_5.density_0;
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

fn fog_drawn_distance_0( fog_6 : Fog_0,  rise_2 : f32,  distance_3 : f32,  u_0 : f32) -> f32
{
    return clamp(fog_distance_0(fog_6, rise_2, - log(max(1.0f - u_0 * (1.0f - exp(- fog_optical_depth_0(fog_6, rise_2, distance_3))), 1.00000001168609742e-07f))), 0.0f, distance_3);
}

fn FloorScene_sun_direction_0( this_8 : FloorScene_0) -> vec3<f32>
{
    return this_8.sun_l_0;
}

fn FloorScene_sun_tan_radius_0( this_9 : FloorScene_0) -> f32
{
    return this_9.sun_tan_0;
}

fn rng_next_pair_0( rng_2 : ptr<function, PathRng_0>) -> vec2<f32>
{
    (*rng_2).dimension_0 = (*rng_2).dimension_0 + ((((*rng_2).dimension_0) & (u32(1))));
    var x_7 : f32 = rng_next_0(&((*rng_2)));
    var _S32 : f32 = rng_next_0(&((*rng_2)));
    return vec2<f32>(x_7, _S32);
}

fn unit_disk_point_0( u_1 : vec2<f32>) -> vec2<f32>
{
    var angle_0 : f32 = 6.2831854820251465f * u_1.y;
    return vec2<f32>(sqrt(u_1.x)) * vec2<f32>(cos(angle_0), sin(angle_0));
}

fn orthonormal_basis_0( n_0 : vec3<f32>,  t_1 : ptr<function, vec3<f32>>,  b_1 : ptr<function, vec3<f32>>)
{
    var _S33 : f32 = n_0.z;
    var s_3 : f32;
    if((_S33 >= 0.0f))
    {
        s_3 = 1.0f;
    }
    else
    {
        s_3 = -1.0f;
    }
    var a_1 : f32 = -1.0f / (s_3 + _S33);
    var _S34 : f32 = n_0.x;
    var _S35 : f32 = n_0.y;
    var c_1 : f32 = _S34 * _S35 * a_1;
    (*t_1) = vec3<f32>(1.0f + s_3 * _S34 * _S34 * a_1, s_3 * c_1, - s_3 * _S34);
    (*b_1) = vec3<f32>(c_1, s_3 + _S35 * _S35 * a_1, - _S35);
    return;
}

fn sun_disk_direction_0( l_1 : vec3<f32>,  tan_radius_0 : f32,  at_2 : vec2<f32>) -> vec3<f32>
{
    var t_2 : vec3<f32>;
    var b_2 : vec3<f32>;
    orthonormal_basis_0(l_1, &(t_2), &(b_2));
    return normalize(l_1 + (t_2 * vec3<f32>(at_2.x) + b_2 * vec3<f32>(at_2.y)) * vec3<f32>(tan_radius_0));
}

fn drawn_sun_direction_0( scene_1 : FloorScene_0,  rng_3 : ptr<function, PathRng_0>) -> vec3<f32>
{
    var l_2 : vec3<f32> = FloorScene_sun_direction_0(scene_1);
    var tan_radius_1 : f32 = FloorScene_sun_tan_radius_0(scene_1);
    var l_3 : vec3<f32>;
    if((tan_radius_1 > 0.0f))
    {
        var _S36 : vec2<f32> = rng_next_pair_0(&((*rng_3)));
        l_3 = sun_disk_direction_0(l_2, tan_radius_1, unit_disk_point_0(_S36));
    }
    else
    {
        l_3 = l_2;
    }
    return l_3;
}

fn phase_HG_0( cosTheta_0 : f32,  g_0 : f32) -> f32
{
    var _S37 : f32 = g_0 * g_0;
    var denom_0 : f32 = 1.0f + _S37 - 2.0f * g_0 * cosTheta_0;
    return 0.07957746833562851f * ((1.0f - _S37) / (denom_0 * sqrt(denom_0)));
}

fn fog_glow_0( fog_7 : Fog_0,  dir_5 : vec3<f32>) -> vec3<f32>
{
    return fog_7.sun_2 * vec3<f32>(phase_HG_0(dot(dir_5, fog_7.to_sun_1), fog_7.anisotropy_0));
}

fn FloorScene_sun_transmittance_0( this_10 : FloorScene_0,  position_4 : vec3<f32>) -> f32
{
    return this_10.sun_t_0;
}

fn path_fog_0( scene_2 : FloorScene_0,  dir_6 : vec3<f32>,  hit_1 : bool,  position_5 : vec3<f32>,  rng_4 : ptr<function, PathRng_0>) -> PathFog_0
{
    var o_4 : PathFog_0 = no_path_fog_0();
    var fog_8 : Fog_0 = FloorScene_fog_0(scene_2);
    if(FloorScene_furnace_on_0(scene_2))
    {
        return o_4;
    }
    var distance_4 : f32;
    if(hit_1)
    {
        distance_4 = dot(position_5 - fog_8.eye_1, dir_6);
    }
    else
    {
        distance_4 = fog_sky_distance_0(fog_8);
    }
    var _S38 : bool;
    if(hit_1)
    {
        _S38 = ((fog_8.far_takes_1.x) > 0.0f);
    }
    else
    {
        _S38 = false;
    }
    if(_S38)
    {
        var _S39 : vec3<f32> = far_air_left_0(fog_8, distance_4);
        o_4.left_0 = _S39;
        o_4.sky_1 = far_air_light_0(fog_8, dir_6) * (vec3<f32>(1.0f) - _S39);
    }
    if(((fog_8.density_0) <= 0.0f))
    {
        return o_4;
    }
    var _S40 : f32 = dir_6.y;
    var left_1 : f32 = exp(- fog_optical_depth_0(fog_8, _S40, distance_4));
    var _S41 : vec3<f32> = vec3<f32>(left_1);
    o_4.left_0 = o_4.left_0 * _S41;
    var _S42 : f32 = 1.0f - left_1;
    o_4.sky_1 = o_4.sky_1 * _S41 + fog_8.sky_2 * vec3<f32>(_S42);
    var _S43 : f32 = rng_next_0(&((*rng_4)));
    var _S44 : vec3<f32> = fog_8.eye_1 + dir_6 * vec3<f32>(fog_drawn_distance_0(fog_8, _S40, distance_4, _S43));
    o_4.point_0.position_0 = _S44;
    var _S45 : vec3<f32> = drawn_sun_direction_0(scene_2, &((*rng_4)));
    o_4.sun_1.l_0 = _S45;
    o_4.sun_1.distance_0 = 10000.0f;
    o_4.sun_1.radiance_1 = fog_glow_0(fog_8, dir_6) * vec3<f32>((_S42 * FloorScene_sun_transmittance_0(scene_2, _S44)));
    return o_4;
}

fn FloorScene_furnace_sky_0( this_11 : FloorScene_0) -> vec3<f32>
{
    return vec3<f32>(this_11.furnace_0.x);
}

fn FloorScene_camera_sky_0( this_12 : FloorScene_0,  dir_7 : vec3<f32>) -> vec3<f32>
{
    var _S46 : vec3<f32> = vec3<f32>(0.5f);
    return dir_7 * _S46 + _S46;
}

fn FloorScene_bounce_sky_0( this_13 : FloorScene_0,  origin_1 : vec3<f32>,  dir_8 : vec3<f32>) -> vec3<f32>
{
    var _S47 : vec3<f32> = vec3<f32>(0.5f);
    return (dir_8 * _S47 + _S47) * vec3<f32>((0.25f + 0.0099999997764825821f * origin_1.x));
}

fn power_heuristic_0( pdf_1 : f32,  other_1 : f32) -> f32
{
    var _S48 : f32;
    if((other_1 > 0.0f))
    {
        var _S49 : f32 = pdf_1 * pdf_1;
        _S48 = _S49 / (_S49 + other_1 * other_1);
    }
    else
    {
        _S48 = 1.0f;
    }
    return _S48;
}

fn path_miss_0( scene_3 : FloorScene_0,  origin_2 : vec3<f32>,  dir_9 : vec3<f32>,  bounce_1 : u32,  pdf_2 : f32) -> vec3<f32>
{
    var sky_3 : vec3<f32>;
    if(FloorScene_furnace_on_0(scene_3))
    {
        sky_3 = FloorScene_furnace_sky_0(scene_3);
    }
    else
    {
        if(bounce_1 == u32(0))
        {
            sky_3 = FloorScene_camera_sky_0(scene_3, dir_9);
        }
        else
        {
            var _S50 : vec3<f32> = FloorScene_bounce_sky_0(scene_3, origin_2, dir_9);
            var _S51 : f32 = sky_table_pdf_0(scene_3, dir_9);
            sky_3 = _S50 * vec3<f32>(power_heuristic_0(pdf_2, _S51));
        }
    }
    return sky_3;
}

fn ggx_energy_coordinates_0( n_dot_v_0 : f32,  roughness_2 : f32) -> vec2<f32>
{
    var low_0 : vec2<f32> = vec2<f32>(pow(9.9999997473787516e-05f, 0.3333333432674408f), sqrt(0.045000001788139343f));
    return (vec2<f32>(pow(clamp(n_dot_v_0, 9.9999997473787516e-05f, 1.0f), 0.3333333432674408f), sqrt(clamp(roughness_2, 0.045000001788139343f, 1.0f))) - low_0) / (vec2<f32>(1.0f) - low_0);
}

fn ggx_energy_weights_0( f_0 : f32) -> vec4<f32>
{
    var g_1 : f32 = 1.0f - f_0;
    return vec4<f32>(g_1 * g_1 * g_1, 4.0f - 6.0f * f_0 * f_0 + 3.0f * f_0 * f_0 * f_0, 4.0f - 6.0f * g_1 * g_1 + 3.0f * g_1 * g_1 * g_1, f_0 * f_0 * f_0) / vec4<f32>(6.0f);
}

const GGX_ENERGY_COEFFICIENTS_0 : array<vec2<f32>, i32(196)> = array<vec2<f32>, i32(196)>( vec2<f32>(0.037553600966930389f, 3.0516560077667236f), vec2<f32>(0.039639599621295929f, 0.65487277507781982f), vec2<f32>(0.072967797517776489f, 0.51261270046234131f), vec2<f32>(0.17118540406227112f, 0.62788808345794678f), vec2<f32>(0.30981320142745972f, 0.50604218244552612f), vec2<f32>(0.44191190600395203f, 0.40881091356277466f), vec2<f32>(0.55946820974349976f, 0.28783369064331055f), vec2<f32>(0.65159928798675537f, 0.20042069256305695f), vec2<f32>(0.70950692892074585f, 0.12844389677047729f), vec2<f32>(0.73192507028579712f, 0.082023896276950836f), vec2<f32>(0.7161983847618103f, 0.050054199993610382f), vec2<f32>(0.66943138837814331f, 0.031127000227570534f), vec2<f32>(0.59648841619491577f, 0.01862730085849762f), vec2<f32>(0.50741302967071533f, 0.012810300104320049f), vec2<f32>(-0.0093083996325731277f, -0.050965100526809692f), vec2<f32>(0.032676901668310165f, 0.88316977024078369f), vec2<f32>(0.11045809835195541f, 0.81648111343383789f), vec2<f32>(0.20676289498806f, 0.65160852670669556f), vec2<f32>(0.32054820656776428f, 0.53221142292022705f), vec2<f32>(0.4455254077911377f, 0.40326109528541565f), vec2<f32>(0.56171208620071411f, 0.2928445041179657f), vec2<f32>(0.65319478511810303f, 0.19869279861450195f), vec2<f32>(0.71095079183578491f, 0.12985430657863617f), vec2<f32>(0.7316511869430542f, 0.081501200795173645f), vec2<f32>(0.71713531017303467f, 0.050520800054073334f), vec2<f32>(0.66998302936553955f, 0.030874399468302727f), vec2<f32>(0.59695768356323242f, 0.01905369944870472f), vec2<f32>(0.50688481330871582f, 0.011363600380718708f), vec2<f32>(0.010585299693048f, 0.99188041687011719f), vec2<f32>(0.0020731999538838863f, 0.40556570887565613f), vec2<f32>(0.058628499507904053f, 0.55259382724761963f), vec2<f32>(0.16572730243206024f, 0.58792608976364136f), vec2<f32>(0.29784908890724182f, 0.50322818756103516f), vec2<f32>(0.4318917989730835f, 0.39728268980979919f), vec2<f32>(0.55288940668106079f, 0.2878929078578949f), vec2<f32>(0.64753270149230957f, 0.19779230654239655f), vec2<f32>(0.70724570751190186f, 0.12865540385246277f), vec2<f32>(0.72979277372360229f, 0.081281803548336029f), vec2<f32>(0.71553927659988403f, 0.050132200121879578f), vec2<f32>(0.66890257596969604f, 0.030810099095106125f), vec2<f32>(0.59605568647384644f, 0.018810199573636055f), vec2<f32>(0.50637918710708618f, 0.011774799786508083f), vec2<f32>(0.045746300369501114f, 1.025954008102417f), vec2<f32>(0.037434399127960205f, 0.88119810819625854f), vec2<f32>(0.044262498617172241f, 0.52496278285980225f), vec2<f32>(0.11310549825429916f, 0.46600010991096497f), vec2<f32>(0.23485749959945679f, 0.4375700056552887f), vec2<f32>(0.37963598966598511f, 0.36149460077285767f), vec2<f32>(0.51556599140167236f, 0.27323558926582336f), vec2<f32>(0.622580885887146f, 0.18986819684505463f), vec2<f32>(0.69136160612106323f, 0.12518900632858276f), vec2<f32>(0.71929609775543213f, 0.079071700572967529f), vec2<f32>(0.70917361974716187f, 0.049000799655914307f), vec2<f32>(0.66434282064437866f, 0.029954699799418449f), vec2<f32>(0.59224581718444824f, 0.018370399251580238f), vec2<f32>(0.5022997260093689f, 0.0110470000654459f), vec2<f32>(0.1206125020980835f, 0.77379542589187622f), vec2<f32>(0.12222660332918167f, 0.83616697788238525f), vec2<f32>(0.11106769740581512f, 0.74211102724075317f), vec2<f32>(0.12635010480880737f, 0.50614690780639648f), vec2<f32>(0.20402370393276215f, 0.39524701237678528f), vec2<f32>(0.32609659433364868f, 0.32315808534622192f), vec2<f32>(0.46191799640655518f, 0.24740250408649445f), vec2<f32>(0.57957160472869873f, 0.17592360079288483f), vec2<f32>(0.66025441884994507f, 0.11711639910936356f), vec2<f32>(0.69881141185760498f, 0.074622303247451782f), vec2<f32>(0.69453942775726318f, 0.046205401420593262f), vec2<f32>(0.65352827310562134f, 0.028243200853466988f), vec2<f32>(0.582955002784729f, 0.017136299982666969f), vec2<f32>(0.49382159113883972f, 0.010423099622130394f), vec2<f32>(0.26457729935646057f, 0.79617220163345337f), vec2<f32>(0.25447279214859009f, 0.71848297119140625f), vec2<f32>(0.24372699856758118f, 0.67536389827728271f), vec2<f32>(0.22911170125007629f, 0.58072292804718018f), vec2<f32>(0.24631629884243011f, 0.4128555953502655f), vec2<f32>(0.32152768969535828f, 0.3022313117980957f), vec2<f32>(0.42885839939117432f, 0.22238540649414062f), vec2<f32>(0.53810352087020874f, 0.157231405377388f), vec2<f32>(0.6227080225944519f, 0.10510919988155365f), vec2<f32>(0.66763401031494141f, 0.067231200635433197f), vec2<f32>(0.67200499773025513f, 0.041613798588514328f), vec2<f32>(0.63588422536849976f, 0.025304500013589859f), vec2<f32>(0.56762188673019409f, 0.015184500254690647f), vec2<f32>(0.47794249653816223f, 0.0090939002111554146f), vec2<f32>(0.43767940998077393f, 0.52778768539428711f), vec2<f32>(0.43497830629348755f, 0.55565857887268066f), vec2<f32>(0.42141589522361755f, 0.53836488723754883f), vec2<f32>(0.4008432924747467f, 0.49193951487541199f), vec2<f32>(0.37870550155639648f, 0.40763860940933228f), vec2<f32>(0.38813981413841248f, 0.28910300135612488f), vec2<f32>(0.44539439678192139f, 0.20043960213661194f), vec2<f32>(0.52257758378982544f, 0.13623130321502686f), vec2<f32>(0.59163397550582886f, 0.08995489776134491f), vec2<f32>(0.63798898458480835f, 0.057067699730396271f), vec2<f32>(0.64467430114746094f, 0.035208698362112045f), vec2<f32>(0.61179417371749878f, 0.021161999553442001f), vec2<f32>(0.5443912148475647f, 0.01255400013178587f), vec2<f32>(0.45556539297103882f, 0.0071943001821637154f), vec2<f32>(0.63681560754776001f, 0.37943580746650696f), vec2<f32>(0.63195270299911499f, 0.36018449068069458f), vec2<f32>(0.62122827768325806f, 0.35363009572029114f), vec2<f32>(0.59902858734130859f, 0.34027791023254395f), vec2<f32>(0.56643378734588623f, 0.30496558547019958f), vec2<f32>(0.5314096212387085f, 0.24438419938087463f), vec2<f32>(0.52357661724090576f, 0.16980840265750885f), vec2<f32>(0.5474010705947876f, 0.11221110075712204f), vec2<f32>(0.58856910467147827f, 0.071839697659015656f), vec2<f32>(0.61636549234390259f, 0.044951301068067551f), vec2<f32>(0.61752068996429443f, 0.027303200215101242f), vec2<f32>(0.58241552114486694f, 0.016233699396252632f), vec2<f32>(0.51425069570541382f, 0.0093830004334449768f), vec2<f32>(0.42317068576812744f, 0.0054049999453127384f), vec2<f32>(0.81267541646957397f, 0.17737489938735962f), vec2<f32>(0.81089460849761963f, 0.18592619895935059f), vec2<f32>(0.80203372240066528f, 0.18450069427490234f), vec2<f32>(0.78451091051101685f, 0.17923450469970703f), vec2<f32>(0.75236481428146362f, 0.17097190022468567f), vec2<f32>(0.70702672004699707f, 0.15113990008831024f), vec2<f32>(0.65327489376068115f, 0.11831910163164139f), vec2<f32>(0.62291878461837769f, 0.080542996525764465f), vec2<f32>(0.61463671922683716f, 0.051355399191379547f), vec2<f32>(0.61291992664337158f, 0.031513098627328873f), vec2<f32>(0.59584552049636841f, 0.018898999318480492f), vec2<f32>(0.5510483980178833f, 0.011001300066709518f), vec2<f32>(0.4772191047668457f, 0.0062648002058267593f), vec2<f32>(0.38401719927787781f, 0.0033825000282377005f), vec2<f32>(0.93769299983978271f, 0.067987002432346344f), vec2<f32>(0.93442130088806152f, 0.062844499945640564f), vec2<f32>(0.92932981252670288f, 0.062490198761224747f), vec2<f32>(0.91649138927459717f, 0.062854699790477753f), vec2<f32>(0.89388298988342285f, 0.061788100749254227f), vec2<f32>(0.85349130630493164f, 0.060242399573326111f), vec2<f32>(0.79553717374801636f, 0.054342899471521378f), vec2<f32>(0.72840338945388794f, 0.042959801852703094f), vec2<f32>(0.67323261499404907f, 0.029264500364661217f), vec2<f32>(0.63030177354812622f, 0.01836870051920414f), vec2<f32>(0.58399122953414917f, 0.010949400253593922f), vec2<f32>(0.5202292799949646f, 0.0063193999230861664f), vec2<f32>(0.43539279699325562f, 0.0035077000502496958f), vec2<f32>(0.33793559670448303f, 0.0019296000245958567f), vec2<f32>(0.99163192510604858f, 0.0048468997702002525f), vec2<f32>(0.99116522073745728f, 0.0079667996615171432f), vec2<f32>(0.98792862892150879f, 0.0080693000927567482f), vec2<f32>(0.98114508390426636f, 0.0078320000320672989f), vec2<f32>(0.96755552291870117f, 0.0086650997400283813f), vec2<f32>(0.94221091270446777f, 0.0096126003190875053f), vec2<f32>(0.89904522895812988f, 0.011190500110387802f), vec2<f32>(0.83300900459289551f, 0.011757499538362026f), vec2<f32>(0.75132989883422852f, 0.010313199833035469f), vec2<f32>(0.66817468404769897f, 0.0073938998393714428f), vec2<f32>(0.58449500799179077f, 0.0046966997906565666f), vec2<f32>(0.49239379167556763f, 0.0027479999698698521f), vec2<f32>(0.39069679379463196f, 0.0015397999668493867f), vec2<f32>(0.28739228844642639f, 0.00080069998512044549f), vec2<f32>(1.0003083944320679f, 0.001324899960309267f), vec2<f32>(1.0005995035171509f, -0.0010415000142529607f), vec2<f32>(0.99918842315673828f, -0.001095099956728518f), vec2<f32>(0.99662727117538452f, -0.00078689999645575881f), vec2<f32>(0.99067902565002441f, -0.00099460000637918711f), vec2<f32>(0.9789891242980957f, -0.00078649999340996146f), vec2<f32>(0.95506691932678223f, -0.00063089997274801135f), vec2<f32>(0.90853261947631836f, -4.8499998229090124e-05f), vec2<f32>(0.83005660772323608f, 0.00064739998197183013f), vec2<f32>(0.72199207544326782f, 0.0010636999504640698f), vec2<f32>(0.59814202785491943f, 0.00094429997261613607f), vec2<f32>(0.46943360567092896f, 0.00065719999838620424f), vec2<f32>(0.34491020441055298f, 0.00038939999649301171f), vec2<f32>(0.23603999614715576f, 0.00023839999630581588f), vec2<f32>(0.99982082843780518f, -0.0022625999990850687f), vec2<f32>(0.99921691417694092f, 0.00083259999519214034f), vec2<f32>(0.99951702356338501f, 0.00091000000247731805f), vec2<f32>(0.99938511848449707f, 0.00050560000818222761f), vec2<f32>(0.9986388087272644f, 0.00080109998816624284f), vec2<f32>(0.99591022729873657f, 0.00060789997223764658f), vec2<f32>(0.98590642213821411f, 0.00062870001420378685f), vec2<f32>(0.95896798372268677f, 0.00030819998937658966f), vec2<f32>(0.89731162786483765f, -5.1099999836878851e-05f), vec2<f32>(0.78470510244369507f, -0.00027940000290982425f), vec2<f32>(0.62571001052856445f, -0.00019700000120792538f), vec2<f32>(0.45251798629760742f, -0.00010209999891230837f), vec2<f32>(0.29973480105400085f, -3.3299998904112726e-05f), vec2<f32>(0.18639770150184631f, -3.4600001526996493e-05f), vec2<f32>(1.0049622058868408f, 0.0091308001428842545f), vec2<f32>(1.0013868808746338f, -0.0024170998949557543f), vec2<f32>(1.0036776065826416f, -0.0027135000564157963f), vec2<f32>(1.0048162937164307f, -0.0012006999459117651f), vec2<f32>(1.008644700050354f, -0.0023252000100910664f), vec2<f32>(1.0113898515701294f, -0.0016758999554440379f), vec2<f32>(1.0123437643051147f, -0.0019672000780701637f), vec2<f32>(0.99929207563400269f, -0.0011944000143557787f), vec2<f32>(0.95524948835372925f, -0.00035449999268166721f), vec2<f32>(0.85058838129043579f, 0.00027970000519417226f), vec2<f32>(0.6671786904335022f, 0.00011629999789875001f), vec2<f32>(0.44304949045181274f, 1.5300000086426735e-05f), vec2<f32>(0.25579911470413208f, -5.6400000175926834e-05f), vec2<f32>(0.14276920258998871f, 4.659999831346795e-05f) );
fn ggx_energy_fit_0( t_3 : vec2<f32>) -> vec2<f32>
{
    var x_8 : vec2<f32> = t_3 * vec2<f32>(11.0f) + vec2<f32>(1.0f);
    var cell_1 : vec2<f32> = clamp(floor(x_8), vec2<f32>(1.0f), vec2<f32>(11.0f));
    var _S52 : f32 = cell_1.x;
    var _S53 : vec4<f32> = ggx_energy_weights_0(x_8.x - _S52);
    var _S54 : f32 = cell_1.y;
    var _S55 : vec4<f32> = ggx_energy_weights_0(x_8.y - _S54);
    var _S56 : i32 = i32(_S52 - 1.0f) * i32(14) + i32(_S54 - 1.0f);
    var _S57 : vec2<f32> = vec2<f32>(0.0f);
    var i_0 : i32 = i32(0);
    var e_0 : vec2<f32> = _S57;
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
        var row_1 : vec2<f32> = _S57;
        loop
        {
            if((j_0 < i32(4)))
            {
            }
            else
            {
                break;
            }
            var row_2 : vec2<f32> = row_1 + GGX_ENERGY_COEFFICIENTS_0[_S56 + i_0 * i32(14) + j_0] * vec2<f32>(_S55[j_0]);
            j_0 = j_0 + i32(1);
            row_1 = row_2;
        }
        var e_1 : vec2<f32> = e_0 + row_1 * vec2<f32>(_S53[i_0]);
        i_0 = i_0 + i32(1);
        e_0 = e_1;
    }
    return e_0;
}

fn ggx_energy_0( n_dot_v_1 : f32,  roughness_3 : f32) -> vec2<f32>
{
    return ggx_energy_fit_0(ggx_energy_coordinates_0(n_dot_v_1, roughness_3));
}

fn denoise_on_plane_0( centre_0 : vec3<f32>,  position_6 : vec3<f32>,  normal_3 : vec3<f32>,  distance_5 : f32) -> bool
{
    return ((abs(dot(normal_3, centre_0 - position_6))) <= (0.0099999997764825821f * distance_5));
}

fn surface_reflectance_0( albedo_3 : vec3<f32>,  metallic_2 : f32,  dielectric_2 : vec4<f32>) -> vec4<f32>
{
    return mix(dielectric_2, vec4<f32>(albedo_3, 1.0f), vec4<f32>(metallic_2));
}

fn hit_reflectance_0( s_4 : TracedSurface_0) -> vec4<f32>
{
    return surface_reflectance_0(s_4.albedo_0, s_4.metallic_0, s_4.dielectric_0);
}

fn denoise_albedo_0( albedo_4 : vec3<f32>,  metallic_3 : f32,  reflectance_0 : vec3<f32>,  fog_left_0 : vec3<f32>) -> vec3<f32>
{
    var _S58 : vec3<f32> = vec3<f32>(1.0f);
    return mix(_S58, clamp(albedo_4 * vec3<f32>((1.0f - metallic_3)) + reflectance_0, vec3<f32>(0.019999999552965164f), _S58), fog_left_0);
}

fn FloorScene_sun_radiance_0( this_14 : FloorScene_0) -> vec3<f32>
{
    return this_14.sun_rad_0;
}

fn smith_k_analytic_0( roughness_4 : f32) -> f32
{
    var r_0 : f32 = max(roughness_4, 0.045000001788139343f) + 1.0f;
    return r_0 * r_0 / 8.0f;
}

fn distribution_ggx_0( n_dot_h_0 : f32,  roughness_5 : f32) -> f32
{
    var _S59 : f32 = max(roughness_5, 0.045000001788139343f);
    var a_2 : f32 = _S59 * _S59;
    var a2_0 : f32 = a_2 * a_2;
    var denom_1 : f32 = n_dot_h_0 * n_dot_h_0 * (a2_0 - 1.0f) + 1.0f;
    return a2_0 / (3.1415927410125732f * max(denom_1 * denom_1, 9.99999968265522539e-21f));
}

fn geometry_smith_k_0( n_dot_v_2 : f32,  n_dot_l_0 : f32,  k_0 : f32) -> f32
{
    var _S60 : f32 = 1.0f - k_0;
    return n_dot_v_2 / max(n_dot_v_2 * _S60 + k_0, 9.99999997475242708e-07f) * (n_dot_l_0 / max(n_dot_l_0 * _S60 + k_0, 9.99999997475242708e-07f));
}

fn fresnel_schlick_0( cos_theta_0 : f32,  reflectance_1 : vec4<f32>) -> vec3<f32>
{
    var _S61 : vec3<f32> = reflectance_1.xyz;
    return _S61 + (vec3<f32>(reflectance_1.w) - _S61) * vec3<f32>(pow(clamp(1.0f - cos_theta_0, 0.0f, 1.0f), 5.0f));
}

fn ggx_single_scatter_0( n_dot_v_3 : f32,  n_dot_l_1 : f32,  n_dot_h_1 : f32,  h_dot_v_0 : f32,  roughness_6 : f32,  reflectance_2 : vec4<f32>,  k_1 : f32) -> vec3<f32>
{
    return vec3<f32>((distribution_ggx_0(n_dot_h_1, roughness_6) * geometry_smith_k_0(n_dot_v_3, n_dot_l_1, k_1))) * fresnel_schlick_0(h_dot_v_0, reflectance_2) / vec3<f32>(max(4.0f * n_dot_v_3 * n_dot_l_1, 9.99999997475242708e-07f));
}

fn multiscatter_gain_0( energy_0 : vec2<f32>,  reflectance_3 : vec4<f32>) -> vec3<f32>
{
    return vec3<f32>(1.0f) + reflectance_3.xyz * vec3<f32>((1.0f / max(energy_0.x + energy_0.y, 0.0010000000474974513f) - 1.0f));
}

fn specular_albedo_0( energy_1 : vec2<f32>,  reflectance_4 : vec4<f32>) -> vec3<f32>
{
    return multiscatter_gain_0(energy_1, reflectance_4) * (reflectance_4.xyz * vec3<f32>(energy_1.x) + vec3<f32>((reflectance_4.w * energy_1.y)));
}

fn lambert_diffuse_0( albedo_5 : vec3<f32>) -> vec3<f32>
{
    return albedo_5 / vec3<f32>(3.1415927410125732f);
}

fn brdf_smith_k_0( n_1 : vec3<f32>,  v_0 : vec3<f32>,  l_4 : vec3<f32>,  albedo_6 : vec3<f32>,  metallic_4 : f32,  roughness_7 : f32,  reflectance_5 : vec4<f32>,  radiance_2 : vec3<f32>,  k_2 : f32,  energy_2 : vec2<f32>) -> vec3<f32>
{
    var h_0 : vec3<f32> = normalize(l_4 + v_0);
    var _S62 : f32 = max(dot(n_1, l_4), 0.0f);
    return (saturate(vec3<f32>(1.0f) - specular_albedo_0(energy_2, reflectance_5)) * vec3<f32>((1.0f - metallic_4)) * lambert_diffuse_0(albedo_6) + multiscatter_gain_0(energy_2, reflectance_5) * ggx_single_scatter_0(max(dot(n_1, v_0), 9.9999997473787516e-05f), _S62, max(dot(n_1, h_0), 0.0f), max(dot(h_0, v_0), 0.0f), max(roughness_7, 0.045000001788139343f), reflectance_5, k_2)) * radiance_2 * vec3<f32>(_S62);
}

fn brdf_direct_0( n_2 : vec3<f32>,  v_1 : vec3<f32>,  l_5 : vec3<f32>,  albedo_7 : vec3<f32>,  metallic_5 : f32,  roughness_8 : f32,  reflectance_6 : vec4<f32>,  radiance_3 : vec3<f32>,  energy_3 : vec2<f32>) -> vec3<f32>
{
    return brdf_smith_k_0(n_2, v_1, l_5, albedo_7, metallic_5, roughness_8, reflectance_6, radiance_3, smith_k_analytic_0(roughness_8), energy_3);
}

fn sun_sample_0( s_5 : TracedSurface_0,  v_2 : vec3<f32>,  energy_4 : vec2<f32>,  l_6 : vec3<f32>,  radiance_4 : vec3<f32>) -> LightSample_0
{
    var o_5 : LightSample_0;
    o_5.radiance_1 = vec3<f32>(0.0f);
    o_5.l_0 = vec3<f32>(0.0f, 1.0f, 0.0f);
    o_5.distance_0 = 0.0f;
    var o_6 : LightSample_0 = o_5;
    o_6.l_0 = l_6;
    o_6.distance_0 = 10000.0f;
    if(((dot(s_5.normal_0, l_6)) <= 0.0f))
    {
        return o_6;
    }
    o_6.radiance_1 = brdf_direct_0(s_5.normal_0, v_2, l_6, s_5.albedo_0, s_5.metallic_0, s_5.roughness_0, hit_reflectance_0(s_5), radiance_4, energy_4);
    return o_6;
}

fn sun_light_sample_0( scene_4 : FloorScene_0,  s_6 : TracedSurface_0,  v_3 : vec3<f32>,  energy_5 : vec2<f32>,  l_7 : vec3<f32>) -> LightSample_0
{
    return sun_sample_0(s_6, v_3, energy_5, l_7, FloorScene_sun_radiance_0(scene_4) * vec3<f32>(FloorScene_sun_transmittance_0(scene_4, s_6.position_0)));
}

fn FloorScene_punctual_count_0( this_15 : FloorScene_0) -> u32
{
    return this_15.lights_0;
}

fn FloorScene_punctual_0( this_16 : FloorScene_0,  index_6 : u32) -> PunctualLight_0
{
    var l_8 : PunctualLight_0 = this_16.light_0;
    var _S63 : f32 = f32(index_6);
    l_8.position_1[i32(2)] = l_8.position_1[i32(2)] + 0.5f * _S63;
    l_8.radiance_0 = l_8.radiance_0 / vec3<f32>((1.0f + _S63));
    return l_8;
}

struct PunctualIncidence_0
{
     l_9 : vec3<f32>,
     distance_6 : f32,
     attenuation_0 : f32,
};

fn punctual_incidence_0( light_1 : PunctualLight_0,  position_7 : vec3<f32>) -> PunctualIncidence_0
{
    var o_7 : PunctualIncidence_0;
    o_7.attenuation_0 = 1.0f;
    if(((light_1.kind_0) > 2.5f))
    {
        o_7.l_9 = normalize(- light_1.direction_0);
        o_7.distance_6 = 3.00000000549775576e+38f;
        return o_7;
    }
    var toLight_0 : vec3<f32> = light_1.position_1 - position_7;
    var _S64 : f32 = max(length(toLight_0), 9.9999997473787516e-05f);
    o_7.distance_6 = _S64;
    o_7.l_9 = toLight_0 / vec3<f32>(_S64);
    o_7.attenuation_0 = 1.0f / (_S64 * _S64);
    if(((light_1.range_0) > 0.0f))
    {
        var k_3 : f32 = clamp(1.0f - pow(o_7.distance_6 / light_1.range_0, 4.0f), 0.0f, 1.0f);
        o_7.attenuation_0 = o_7.attenuation_0 * (k_3 * k_3);
    }
    if(((light_1.kind_0) > 1.5f))
    {
        o_7.attenuation_0 = o_7.attenuation_0 * smoothstep(light_1.cos_outer_0, light_1.cos_inner_0, dot(normalize(light_1.direction_0), - o_7.l_9));
    }
    return o_7;
}

fn punctual_sample_0( s_7 : TracedSurface_0,  v_4 : vec3<f32>,  energy_6 : vec2<f32>,  light_2 : PunctualLight_0) -> LightSample_0
{
    var o_8 : LightSample_0;
    o_8.radiance_1 = vec3<f32>(0.0f);
    o_8.l_0 = vec3<f32>(0.0f, 1.0f, 0.0f);
    o_8.distance_0 = 0.0f;
    var o_9 : LightSample_0 = o_8;
    var incidence_0 : PunctualIncidence_0 = punctual_incidence_0(light_2, s_7.position_0);
    o_9.l_0 = incidence_0.l_9;
    o_9.distance_0 = incidence_0.distance_6 * 0.99989998340606689f;
    var _S65 : bool;
    if(((incidence_0.attenuation_0) <= 0.0f))
    {
        _S65 = true;
    }
    else
    {
        _S65 = ((dot(s_7.normal_0, incidence_0.l_9)) <= 0.0f);
    }
    if(_S65)
    {
        return o_9;
    }
    o_9.radiance_1 = brdf_direct_0(s_7.normal_0, v_4, incidence_0.l_9, s_7.albedo_0, s_7.metallic_0, s_7.roughness_0, hit_reflectance_0(s_7), light_2.radiance_0 * vec3<f32>(incidence_0.attenuation_0), energy_6);
    return o_9;
}

fn picked_punctual_sample_0( scene_5 : FloorScene_0,  s_8 : TracedSurface_0,  v_5 : vec3<f32>,  energy_7 : vec2<f32>,  rng_5 : ptr<function, PathRng_0>) -> LightSample_0
{
    const _S66 : vec3<f32> = vec3<f32>(0.2125999927520752f, 0.71520000696182251f, 0.072200000286102295f);
    var o_10 : LightSample_0;
    o_10.radiance_1 = vec3<f32>(0.0f);
    o_10.l_0 = vec3<f32>(0.0f, 1.0f, 0.0f);
    o_10.distance_0 = 0.0f;
    var picked_0 : LightSample_0 = o_10;
    var count_0 : u32 = FloorScene_punctual_count_0(scene_5);
    if(count_0 == u32(0))
    {
        return picked_0;
    }
    var _S67 : u32 = min(count_0, u32(16));
    var _S68 : vec2<f32> = rng_next_pair_0(&((*rng_5)));
    var u_2 : vec2<f32> = _S68;
    var chosen_0 : f32 = 1.0f;
    var i_1 : u32 = u32(0);
    var total_0 : f32 = 0.0f;
    loop
    {
        if((i_1 < _S67))
        {
        }
        else
        {
            break;
        }
        var first_0 : u32 = i_1 * count_0 / _S67;
        var _S69 : u32 = i_1 + u32(1);
        var _S70 : u32 = _S69 * count_0 / _S67;
        var stretch_0 : u32 = _S70 - first_0;
        var _S71 : f32 = f32(stretch_0);
        var light_3 : LightSample_0 = punctual_sample_0(s_8, v_5, energy_7, FloorScene_punctual_0(scene_5, first_0 + min(u32(u_2.y * _S71), stretch_0 - u32(1))));
        var _S72 : vec3<f32> = light_3.radiance_1 * vec3<f32>(_S71);
        light_3.radiance_1 = _S72;
        var weight_0 : f32 = dot(_S72, _S66);
        if((weight_0 <= 0.0f))
        {
            i_1 = _S69;
            continue;
        }
        var total_1 : f32 = total_0 + weight_0;
        var share_1 : f32 = weight_0 / total_1;
        var chosen_1 : f32;
        if(((u_2.x) <= share_1))
        {
            picked_0 = light_3;
            u_2[i32(0)] = u_2[i32(0)] / share_1;
            chosen_1 = weight_0;
        }
        else
        {
            u_2[i32(0)] = (u_2.x - share_1) / (1.0f - share_1);
            chosen_1 = chosen_0;
        }
        chosen_0 = chosen_1;
        total_0 = total_1;
        i_1 = _S69;
    }
    picked_0.radiance_1 = picked_0.radiance_1 * vec3<f32>((total_0 / chosen_0));
    return picked_0;
}

struct Bounce_0
{
     direction_3 : vec3<f32>,
     weight_1 : vec3<f32>,
     pdf_3 : f32,
};

fn specular_lobe_probability_0( albedo_8 : vec3<f32>,  metallic_6 : f32,  reflectance_7 : vec4<f32>,  n_dot_v_4 : f32) -> f32
{
    const LUMA_0 : vec3<f32> = vec3<f32>(0.2125999927520752f, 0.71520000696182251f, 0.072200000286102295f);
    var fresnel_0 : vec3<f32> = fresnel_schlick_0(n_dot_v_4, reflectance_7);
    var specular_0 : f32 = dot(fresnel_0, LUMA_0);
    return clamp(specular_0 / max(specular_0 + dot((vec3<f32>(1.0f) - fresnel_0) * vec3<f32>((1.0f - metallic_6)) * albedo_8, LUMA_0), 9.99999997475242708e-07f), 0.10000000149011612f, 1.0f);
}

fn ggx_visible_normal_pdf_0( n_dot_v_5 : f32,  n_dot_h_2 : f32,  alpha_0 : f32) -> f32
{
    var a2_1 : f32 = alpha_0 * alpha_0;
    var d_0 : f32 = n_dot_h_2 * n_dot_h_2 * (a2_1 - 1.0f) + 1.0f;
    return a2_1 / (3.1415927410125732f * d_0 * d_0) * (2.0f * n_dot_v_5 / (n_dot_v_5 + sqrt(a2_1 + (1.0f - a2_1) * n_dot_v_5 * n_dot_v_5))) / (4.0f * n_dot_v_5);
}

fn smith_k_sampled_0( roughness_9 : f32) -> f32
{
    var _S73 : f32 = max(roughness_9, 0.045000001788139343f);
    return _S73 * _S73 / 2.0f;
}

fn brdf_sampled_0( n_3 : vec3<f32>,  v_6 : vec3<f32>,  l_10 : vec3<f32>,  albedo_9 : vec3<f32>,  metallic_7 : f32,  roughness_10 : f32,  reflectance_8 : vec4<f32>,  energy_8 : vec2<f32>) -> vec3<f32>
{
    return brdf_smith_k_0(n_3, v_6, l_10, albedo_9, metallic_7, roughness_10, reflectance_8, vec3<f32>(1.0f), smith_k_sampled_0(roughness_10), energy_8);
}

fn bounce_towards_0( direction_4 : vec3<f32>,  n_4 : vec3<f32>,  face_normal_2 : vec3<f32>,  v_7 : vec3<f32>,  albedo_10 : vec3<f32>,  metallic_8 : f32,  roughness_11 : f32,  reflectance_9 : vec4<f32>,  energy_9 : vec2<f32>) -> Bounce_0
{
    var o_11 : Bounce_0;
    var _S74 : vec3<f32> = normalize(direction_4);
    o_11.direction_3 = _S74;
    o_11.weight_1 = vec3<f32>(0.0f);
    o_11.pdf_3 = 0.0f;
    var n_dot_l_2 : f32 = dot(n_4, _S74);
    var _S75 : bool;
    if((n_dot_l_2 <= 0.0f))
    {
        _S75 = true;
    }
    else
    {
        _S75 = ((dot(face_normal_2, o_11.direction_3)) <= 0.0f);
    }
    if(_S75)
    {
        return o_11;
    }
    var _S76 : f32 = max(dot(n_4, v_7), 9.9999997473787516e-05f);
    var specular_1 : f32 = specular_lobe_probability_0(albedo_10, metallic_8, reflectance_9, _S76);
    var _S77 : f32 = specular_1 * ggx_visible_normal_pdf_0(_S76, max(dot(n_4, normalize(v_7 + o_11.direction_3)), 0.0f), roughness_11 * roughness_11) + (1.0f - specular_1) * n_dot_l_2 / 3.1415927410125732f;
    o_11.pdf_3 = _S77;
    o_11.weight_1 = brdf_sampled_0(n_4, v_7, o_11.direction_3, albedo_10, metallic_8, roughness_11, reflectance_9, energy_9) / vec3<f32>(max(_S77, 9.99999997475242708e-07f));
    return o_11;
}

fn sky_light_sample_0( scene_6 : FloorScene_0,  s_9 : TracedSurface_0,  v_8 : vec3<f32>,  energy_10 : vec2<f32>,  rng_6 : ptr<function, PathRng_0>) -> LightSample_0
{
    var o_12 : LightSample_0;
    o_12.radiance_1 = vec3<f32>(0.0f);
    o_12.l_0 = vec3<f32>(0.0f, 1.0f, 0.0f);
    o_12.distance_0 = 0.0f;
    var o_13 : LightSample_0 = o_12;
    if((FloorScene_sky_table_edge_0(scene_6)) == u32(0))
    {
        return o_13;
    }
    var pick_1 : vec2<f32> = rng_next_pair_0(&((*rng_6)));
    var _S78 : vec2<f32> = rng_next_pair_0(&((*rng_6)));
    var sky_4 : SkyDraw_0 = draw_sky_0(scene_6, pick_1, _S78);
    var bounce_2 : Bounce_0 = bounce_towards_0(sky_4.direction_1, s_9.normal_0, s_9.face_normal_0, v_8, s_9.albedo_0, s_9.metallic_0, s_9.roughness_0, hit_reflectance_0(s_9), energy_10);
    o_13.l_0 = bounce_2.direction_3;
    o_13.distance_0 = 10000.0f;
    var _S79 : bool;
    if(((bounce_2.pdf_3) <= 0.0f))
    {
        _S79 = true;
    }
    else
    {
        _S79 = ((sky_4.pdf_0) <= 0.0f);
    }
    if(_S79)
    {
        return o_13;
    }
    o_13.radiance_1 = bounce_2.weight_1 * vec3<f32>((bounce_2.pdf_3 / sky_4.pdf_0 * power_heuristic_0(sky_4.pdf_0, bounce_2.pdf_3))) * FloorScene_bounce_sky_0(scene_6, s_9.position_0, o_13.l_0);
    return o_13;
}

fn FloorScene_visible_0( this_17 : FloorScene_0,  s_10 : TracedSurface_0,  l_11 : vec3<f32>,  distance_7 : f32) -> bool
{
    return ((l_11.x) < 0.5f);
}

fn shadowed_0( scene_7 : FloorScene_0,  s_11 : TracedSurface_0,  light_4 : LightSample_0) -> vec3<f32>
{
    var _S80 : bool;
    if((any((((light_4.radiance_1) > vec3<f32>(0.0f))))))
    {
        _S80 = FloorScene_visible_0(scene_7, s_11, light_4.l_0, light_4.distance_0);
    }
    else
    {
        _S80 = false;
    }
    var _S81 : vec3<f32>;
    if(_S80)
    {
        _S81 = light_4.radiance_1;
    }
    else
    {
        _S81 = vec3<f32>(0.0f);
    }
    return _S81;
}

fn next_event_0( scene_8 : FloorScene_0,  s_12 : TracedSurface_0,  takes_light_0 : bool,  bounces_0 : bool,  v_9 : vec3<f32>,  energy_11 : vec2<f32>,  throughput_1 : vec3<f32>,  fog_9 : PathFog_0,  rng_7 : ptr<function, PathRng_0>) -> vec3<f32>
{
    if(FloorScene_furnace_on_0(scene_8))
    {
        return vec3<f32>(0.0f);
    }
    var o_14 : LightSample_0;
    var _S82 : vec3<f32> = vec3<f32>(0.0f);
    o_14.radiance_1 = _S82;
    o_14.l_0 = vec3<f32>(0.0f, 1.0f, 0.0f);
    o_14.distance_0 = 0.0f;
    var lights_1 : array<LightSample_0, i32(4)>;
    lights_1[i32(0)] = o_14;
    lights_1[i32(1)] = o_14;
    lights_1[i32(2)] = o_14;
    lights_1[i32(3)] = fog_9.sun_1;
    if(takes_light_0)
    {
        var to_sun_2 : vec3<f32> = drawn_sun_direction_0(scene_8, &((*rng_7)));
        lights_1[i32(0)] = sun_light_sample_0(scene_8, s_12, v_9, energy_11, to_sun_2);
        var _S83 : LightSample_0 = picked_punctual_sample_0(scene_8, s_12, v_9, energy_11, &((*rng_7)));
        lights_1[i32(1)] = _S83;
        if(bounces_0)
        {
            var _S84 : LightSample_0 = sky_light_sample_0(scene_8, s_12, v_9, energy_11, &((*rng_7)));
            lights_1[i32(2)] = _S84;
        }
        lights_1[i32(0)].radiance_1 = lights_1[i32(0)].radiance_1 * throughput_1;
        lights_1[i32(1)].radiance_1 = lights_1[i32(1)].radiance_1 * throughput_1;
        lights_1[i32(2)].radiance_1 = lights_1[i32(2)].radiance_1 * throughput_1;
    }
    var i_2 : u32 = u32(0);
    var lit_0 : vec3<f32> = _S82;
    loop
    {
        if((i_2 < u32(4)))
        {
        }
        else
        {
            break;
        }
        var from_0 : TracedSurface_0;
        if(i_2 == u32(3))
        {
            from_0 = fog_9.point_0;
        }
        else
        {
            from_0 = s_12;
        }
        var lit_1 : vec3<f32> = lit_0 + shadowed_0(scene_8, from_0, lights_1[i_2]);
        i_2 = i_2 + u32(1);
        lit_0 = lit_1;
    }
    return lit_0;
}

fn sample_ggx_visible_normal_0( v_10 : vec3<f32>,  alpha_1 : f32,  u_3 : vec2<f32>) -> vec3<f32>
{
    var vh_0 : vec3<f32> = normalize(vec3<f32>(alpha_1 * v_10.x, alpha_1 * v_10.y, v_10.z));
    var _S85 : f32 = vh_0.x;
    var _S86 : f32 = vh_0.y;
    var length_squared_0 : f32 = _S85 * _S85 + _S86 * _S86;
    var t1_0 : vec3<f32>;
    if((length_squared_0 > 0.0f))
    {
        t1_0 = vec3<f32>(- _S86, _S85, 0.0f) / vec3<f32>(sqrt(length_squared_0));
    }
    else
    {
        t1_0 = vec3<f32>(1.0f, 0.0f, 0.0f);
    }
    var r_1 : f32 = sqrt(u_3.x);
    var phi_0 : f32 = 6.2831854820251465f * u_3.y;
    var p1_0 : f32 = r_1 * cos(phi_0);
    var s_13 : f32 = 0.5f * (1.0f + vh_0.z);
    var _S87 : f32 = 1.0f - p1_0 * p1_0;
    var p2_0 : f32 = (1.0f - s_13) * sqrt(max(_S87, 0.0f)) + s_13 * (r_1 * sin(phi_0));
    var nh_0 : vec3<f32> = vec3<f32>(p1_0) * t1_0 + vec3<f32>(p2_0) * cross(vh_0, t1_0) + vec3<f32>(sqrt(max(_S87 - p2_0 * p2_0, 0.0f))) * vh_0;
    return normalize(vec3<f32>(alpha_1 * nh_0.x, alpha_1 * nh_0.y, max(nh_0.z, 9.99999997475242708e-07f)));
}

fn sample_bounce_0( n_5 : vec3<f32>,  face_normal_3 : vec3<f32>,  v_11 : vec3<f32>,  albedo_11 : vec3<f32>,  metallic_9 : f32,  roughness_12 : f32,  reflectance_10 : vec4<f32>,  energy_12 : vec2<f32>,  rng_8 : ptr<function, PathRng_0>) -> Bounce_0
{
    var specular_2 : f32 = specular_lobe_probability_0(albedo_11, metallic_9, reflectance_10, max(dot(n_5, v_11), 9.9999997473787516e-05f));
    var alpha_2 : f32 = roughness_12 * roughness_12;
    var t_4 : vec3<f32>;
    var b_3 : vec3<f32>;
    orthonormal_basis_0(n_5, &(t_4), &(b_3));
    var _S88 : vec2<f32> = rng_next_pair_0(&((*rng_8)));
    var u_4 : vec2<f32> = _S88;
    var glossy_0 : bool = ((_S88.x) < specular_2);
    var _S89 : f32;
    if(glossy_0)
    {
        _S89 = u_4.x / specular_2;
    }
    else
    {
        _S89 = (u_4.x - specular_2) / (1.0f - specular_2);
    }
    u_4[i32(0)] = _S89;
    var direction_5 : vec3<f32>;
    if(glossy_0)
    {
        var h_1 : vec3<f32> = sample_ggx_visible_normal_0(vec3<f32>(dot(v_11, t_4), dot(v_11, b_3), dot(v_11, n_5)), alpha_2, u_4);
        direction_5 = reflect(- v_11, vec3<f32>(h_1.x) * t_4 + vec3<f32>(h_1.y) * b_3 + vec3<f32>(h_1.z) * n_5);
    }
    else
    {
        var theta_0 : f32 = 6.2831854820251465f * u_4.x;
        var z_0 : f32 = 2.0f * u_4.y - 1.0f;
        var r_2 : f32 = sqrt(max(1.0f - z_0 * z_0, 0.0f));
        var direction_6 : vec3<f32> = n_5 + vec3<f32>(r_2 * cos(theta_0), r_2 * sin(theta_0), z_0);
        if(((dot(direction_6, direction_6)) < 9.99999993922529029e-09f))
        {
            direction_5 = n_5;
        }
        else
        {
            direction_5 = direction_6;
        }
    }
    return bounce_towards_0(direction_5, n_5, face_normal_3, v_11, albedo_11, metallic_9, roughness_12, reflectance_10, energy_12);
}

fn trace_path_0( scene_9 : FloorScene_0,  camera_0 : TracedSegment_0,  max_bounces_0 : u32,  rng_9 : ptr<function, PathRng_0>,  depth_1 : ptr<function, PathDepth_0>) -> vec3<f32>
{
    var probing_0 : bool = (*depth_1).wanted_0;
    var ray_2 : TracedSegment_0;
    var _S90 : TracedSegment_0;
    if((*depth_1).wanted_0)
    {
        _S90 = (*depth_1).ray_0;
    }
    else
    {
        _S90 = camera_0;
    }
    ray_2 = _S90;
    var _S91 : vec3<f32> = vec3<f32>(1.0f);
    var throughput_2 : vec3<f32> = _S91;
    var _S92 : vec3<f32> = vec3<f32>(0.0f);
    var probing_1 : bool = probing_0;
    var bounce_pdf_0 : f32 = 0.0f;
    var bounce_3 : u32 = u32(0);
    var radiance_5 : vec3<f32> = _S92;
    loop
    {
        var _S93 : bool;
        if(probing_1)
        {
            _S93 = true;
        }
        else
        {
            _S93 = (bounce_3 < max_bounces_0);
        }
        if(_S93)
        {
        }
        else
        {
            break;
        }
        var _S94 : bool;
        if(!probing_1)
        {
            var _S95 : bool = russian_roulette_survives_0(bounce_3, &(throughput_2), &((*rng_9)));
            _S94 = !_S95;
        }
        else
        {
            _S94 = false;
        }
        if(_S94)
        {
            break;
        }
        var s_14 : TracedSurface_0;
        var hit_2 : bool = FloorScene_closest_0(scene_9, ray_2, &(s_14));
        if(probing_1)
        {
            (*depth_1).hit_0 = hit_2;
            (*depth_1).position_2 = s_14.position_0;
            ray_2 = camera_0;
            probing_1 = false;
            continue;
        }
        if(FloorScene_furnace_on_0(scene_9))
        {
            s_14 = furnace_surface_0(scene_9, s_14);
        }
        var _S96 : PathFog_0 = no_path_fog_0();
        var _S97 : bool = bounce_3 == u32(0);
        var fog_10 : PathFog_0;
        if(_S97)
        {
            var _S98 : PathFog_0 = path_fog_0(scene_9, ray_2.direction_2, hit_2, s_14.position_0, &((*rng_9)));
            fog_10 = _S98;
        }
        else
        {
            fog_10 = _S96;
        }
        var radiance_6 : vec3<f32> = radiance_5 + fog_10.sky_1;
        var _S99 : PathFog_0 = fog_10;
        throughput_2 = throughput_2 * fog_10.left_0;
        var _S100 : bool = !hit_2;
        var ends_0 : bool;
        if(_S100)
        {
            ends_0 = true;
        }
        else
        {
            ends_0 = s_14.unlit_0;
        }
        var _S101 : vec3<f32>;
        if(s_14.unlit_0)
        {
            _S101 = s_14.albedo_0;
        }
        else
        {
            _S101 = s_14.emissive_0;
        }
        var own_0 : vec3<f32>;
        if(_S100)
        {
            var _S102 : vec3<f32> = path_miss_0(scene_9, ray_2.origin_0, ray_2.direction_2, bounce_3, bounce_pdf_0);
            own_0 = _S102;
        }
        else
        {
            own_0 = _S101;
        }
        var v_12 : vec3<f32> = - ray_2.direction_2;
        if(((dot(s_14.normal_0, v_12)) < 9.9999997473787516e-05f))
        {
            s_14.normal_0 = s_14.face_normal_0;
        }
        var energy_13 : vec2<f32> = ggx_energy_0(dot(s_14.normal_0, v_12), s_14.roughness_0);
        if(_S97)
        {
            var _S103 : bool;
            if(hit_2)
            {
                _S103 = (*depth_1).hit_0;
            }
            else
            {
                _S103 = false;
            }
            var shared_0 : bool;
            if(_S103)
            {
                shared_0 = denoise_on_plane_0((*depth_1).position_2, s_14.position_0, s_14.face_normal_0, distance((*depth_1).position_2, ray_2.origin_0));
            }
            else
            {
                shared_0 = false;
            }
            var _S104 : vec3<f32>;
            if(shared_0)
            {
                _S104 = s_14.normal_0;
            }
            else
            {
                _S104 = _S92;
            }
            (*depth_1).normal_1 = _S104;
            var _S105 : vec3<f32>;
            if(ends_0)
            {
                _S105 = _S91;
            }
            else
            {
                _S105 = denoise_albedo_0(s_14.albedo_0, s_14.metallic_0, hit_reflectance_0(s_14).xyz, _S99.left_0);
            }
            (*depth_1).albedo_1 = _S105;
        }
        var _S106 : vec3<f32> = throughput_2 * own_0;
        var _S107 : u32 = bounce_3 + u32(1);
        var _S108 : vec3<f32> = next_event_0(scene_9, s_14, !ends_0, (_S107 < max_bounces_0), v_12, energy_13, throughput_2, fog_10, &((*rng_9)));
        var radiance_7 : vec3<f32> = radiance_6 + (_S106 + _S108);
        if(ends_0)
        {
            radiance_5 = radiance_7;
            break;
        }
        var next_0 : Bounce_0 = sample_bounce_0(s_14.normal_0, s_14.face_normal_0, v_12, s_14.albedo_0, s_14.metallic_0, s_14.roughness_0, hit_reflectance_0(s_14), energy_13, &((*rng_9)));
        if((all(((next_0.weight_1) == _S92))))
        {
            radiance_5 = radiance_7;
            break;
        }
        throughput_2 = throughput_2 * next_0.weight_1;
        ray_2.origin_0 = s_14.position_0 + s_14.face_normal_0 * vec3<f32>(9.9999997473787516e-05f);
        ray_2.tmin_0 = 0.0010000000474974513f;
        ray_2.direction_2 = next_0.direction_3;
        ray_2.tmax_0 = 10000.0f;
        bounce_pdf_0 = next_0.pdf_3;
        bounce_3 = _S107;
        radiance_5 = radiance_7;
    }
    return radiance_5;
}

struct VectorInputs_0
{
     at_3 : u32,
};

fn vector_inputs_0( case_index_0 : u32) -> VectorInputs_0
{
    var inputs_0 : VectorInputs_0;
    inputs_0.at_3 = u32(2) + case_index_0 * vectorInputs_0[i32(0)];
    return inputs_0;
}

fn VectorInputs_u32_0( this_18 : ptr<function, VectorInputs_0>) -> u32
{
    var word_1 : u32 = vectorInputs_0[(*this_18).at_3];
    (*this_18).at_3 = (*this_18).at_3 + u32(1);
    return word_1;
}

fn VectorInputs_f32_0( this_19 : ptr<function, VectorInputs_0>) -> f32
{
    var _S109 : u32 = VectorInputs_u32_0(&((*this_19)));
    return (bitcast<f32>((_S109)));
}

fn VectorInputs_f32x3_0( this_20 : ptr<function, VectorInputs_0>) -> vec3<f32>
{
    var x_9 : f32 = VectorInputs_f32_0(&((*this_20)));
    var y_0 : f32 = VectorInputs_f32_0(&((*this_20)));
    var z_1 : f32 = VectorInputs_f32_0(&((*this_20)));
    return vec3<f32>(x_9, y_0, z_1);
}

fn VectorInputs_f32x4_0( this_21 : ptr<function, VectorInputs_0>) -> vec4<f32>
{
    var xyz_0 : vec3<f32> = VectorInputs_f32x3_0(&((*this_21)));
    var w_0 : f32 = VectorInputs_f32_0(&((*this_21)));
    return vec4<f32>(xyz_0, w_0);
}

fn unpack_punctual_light_0( a_3 : vec4<f32>,  b_4 : vec4<f32>,  c_2 : vec4<f32>,  d_1 : vec4<f32>) -> PunctualLight_0
{
    var light_5 : PunctualLight_0;
    light_5.position_1 = a_3.xyz;
    light_5.kind_0 = a_3.w;
    light_5.radiance_0 = b_4.xyz;
    light_5.range_0 = b_4.w;
    light_5.direction_0 = c_2.xyz;
    light_5.cos_inner_0 = c_2.w;
    light_5.cos_outer_0 = d_1.x;
    return light_5;
}

fn PathRng_x24init_0( seed_2 : u32,  index_7 : u32,  dimension_1 : u32) -> PathRng_0
{
    var _S110 : PathRng_0;
    _S110.seed_0 = seed_2;
    _S110.index_3 = index_7;
    _S110.dimension_0 = dimension_1;
    return _S110;
}

fn read_rng_0( inputs_1 : ptr<function, VectorInputs_0>) -> PathRng_0
{
    var seed_3 : u32 = VectorInputs_u32_0(&((*inputs_1)));
    var index_8 : u32 = VectorInputs_u32_0(&((*inputs_1)));
    var _S111 : u32 = VectorInputs_u32_0(&((*inputs_1)));
    return PathRng_x24init_0(seed_3, index_8, _S111);
}

struct VectorOutputs_0
{
     at_4 : u32,
};

fn vector_outputs_0( case_index_1 : u32) -> VectorOutputs_0
{
    var outputs_0 : VectorOutputs_0;
    outputs_0.at_4 = case_index_1 * vectorInputs_0[i32(1)];
    return outputs_0;
}

fn VectorOutputs_put_0( this_22 : ptr<function, VectorOutputs_0>,  word_2 : u32)
{
    vectorOutputs_0[(*this_22).at_4] = word_2;
    (*this_22).at_4 = (*this_22).at_4 + u32(1);
    return;
}

fn VectorOutputs_put_1( this_23 : ptr<function, VectorOutputs_0>,  value_0 : f32)
{
    VectorOutputs_put_0(&((*this_23)), (bitcast<u32>((value_0))));
    return;
}

fn VectorOutputs_put_2( this_24 : ptr<function, VectorOutputs_0>,  value_1 : vec3<f32>)
{
    VectorOutputs_put_1(&((*this_24)), value_1.x);
    VectorOutputs_put_1(&((*this_24)), value_1.y);
    VectorOutputs_put_1(&((*this_24)), value_1.z);
    return;
}

fn VectorOutputs_put_3( this_25 : ptr<function, VectorOutputs_0>,  value_2 : vec4<f32>)
{
    VectorOutputs_put_2(&((*this_25)), value_2.xyz);
    VectorOutputs_put_1(&((*this_25)), value_2.w);
    return;
}

fn no_depth_0() -> PathDepth_0
{
    var d_2 : PathDepth_0;
    d_2.wanted_0 = false;
    var _S112 : vec3<f32> = vec3<f32>(0.0f);
    d_2.ray_0.origin_0 = _S112;
    d_2.ray_0.tmin_0 = 0.0f;
    d_2.ray_0.direction_2 = vec3<f32>(0.0f, 0.0f, 1.0f);
    d_2.ray_0.tmax_0 = 0.0f;
    d_2.hit_0 = false;
    d_2.position_2 = _S112;
    d_2.albedo_1 = vec3<f32>(1.0f);
    d_2.normal_1 = _S112;
    return d_2;
}

@compute
@workgroup_size(1, 1, 1)
fn path_integrator_test_main(@builtin(global_invocation_id) tid_0 : vec3<u32>)
{
    var _S113 : u32 = tid_0.x;
    var inputs_2 : VectorInputs_0 = vector_inputs_0(_S113);
    var scene_10 : FloorScene_0;
    var _S114 : vec3<f32> = vec3<f32>(0.0f);
    var _S115 : vec4<f32> = vec4<f32>(0.0f);
    var s_15 : TracedSurface_0 = TracedSurface_x24init_0(_S114, _S114, _S114, _S114, _S114, 0.0f, _S115, 0.0f, 0.0f, false);
    scene_10.floor_0 = s_15;
    const _S116 : vec3<f32> = vec3<f32>(0.0f, 1.0f, 0.0f);
    scene_10.floor_0.face_normal_0 = _S116;
    var _S117 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_2));
    scene_10.floor_0.normal_0 = _S117;
    var _S118 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_2));
    scene_10.floor_0.albedo_0 = _S118;
    var _S119 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_2));
    scene_10.floor_0.emissive_0 = _S119;
    var _S120 : f32 = VectorInputs_f32_0(&(inputs_2));
    scene_10.floor_0.metallic_0 = _S120;
    var _S121 : f32 = VectorInputs_f32_0(&(inputs_2));
    scene_10.floor_0.roughness_0 = _S121;
    var _S122 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_2));
    scene_10.floor_0.dielectric_0 = _S122;
    scene_10.floor_0.occlusion_0 = 1.0f;
    var _S123 : u32 = VectorInputs_u32_0(&(inputs_2));
    scene_10.floor_0.unlit_0 = _S123 != u32(0);
    var _S124 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_2));
    scene_10.sun_l_0 = _S124;
    var _S125 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_2));
    scene_10.sun_rad_0 = _S125;
    var a_4 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_2));
    var b_5 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_2));
    var c_3 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_2));
    var d_3 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_2));
    var _S126 : PunctualLight_0 = unpack_punctual_light_0(a_4, b_5, c_3, d_3);
    scene_10.light_0 = _S126;
    var _S127 : u32 = VectorInputs_u32_0(&(inputs_2));
    scene_10.lights_0 = _S127;
    var _S128 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_2));
    scene_10.furnace_0 = _S128;
    var camera_1 : TracedSegment_0;
    var _S129 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_2));
    camera_1.origin_0 = _S129;
    camera_1.tmin_0 = 0.0f;
    var _S130 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_2));
    camera_1.direction_2 = _S130;
    var _S131 : f32 = VectorInputs_f32_0(&(inputs_2));
    camera_1.tmax_0 = _S131;
    var max_bounces_1 : u32 = VectorInputs_u32_0(&(inputs_2));
    var rng_10 : PathRng_0 = read_rng_0(&(inputs_2));
    var _S132 : u32 = VectorInputs_u32_0(&(inputs_2));
    var probe_0 : bool = _S132 != u32(0);
    var s_16 : TracedSurface_0 = scene_10.floor_0;
    var _S133 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_2));
    s_16.position_0 = _S133;
    var v_13 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_2));
    var _S134 : f32 = VectorInputs_f32_0(&(inputs_2));
    scene_10.sun_t_0 = _S134;
    var _S135 : f32 = VectorInputs_f32_0(&(inputs_2));
    scene_10.sun_tan_0 = _S135;
    var _S136 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_2));
    scene_10.air_1.air_0 = _S136;
    var _S137 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_2));
    scene_10.air_1.sky_0 = _S137;
    scene_10.air_1.eye_0 = vec4<f32>(_S129, 1.0f);
    scene_10.air_1.axis_0 = vec4<f32>(_S130, 0.0f);
    scene_10.air_1.corner_0 = _S115;
    scene_10.air_1.across_0 = _S115;
    scene_10.air_1.down_0 = _S115;
    scene_10.air_1.to_sun_0 = vec4<f32>(_S124, 0.0f);
    scene_10.air_1.sun_0 = vec4<f32>(_S125, 0.0f);
    var _S138 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_2));
    scene_10.air_1.far_takes_0 = vec4<f32>(_S138, 0.0f);
    var _S139 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_2));
    scene_10.air_1.far_molecules_0 = vec4<f32>(_S139, 0.0f);
    var _S140 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_2));
    scene_10.air_1.far_haze_0 = vec4<f32>(_S140, 0.0f);
    var _S141 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_2));
    scene_10.air_1.far_glow_0 = vec4<f32>(_S141, 0.0f);
    var _S142 : u32 = VectorInputs_u32_0(&(inputs_2));
    scene_10.table_edge_0 = _S142;
    var _S143 : f32 = VectorInputs_f32_0(&(inputs_2));
    scene_10.table_yaw_0 = _S143;
    var bounce_pdf_1 : f32 = VectorInputs_f32_0(&(inputs_2));
    var energy_14 : vec2<f32> = ggx_energy_0(dot(s_16.normal_0, v_13), s_16.roughness_0);
    var outputs_1 : VectorOutputs_0 = vector_outputs_0(_S113);
    VectorOutputs_put_3(&(outputs_1), vec4<f32>(s_15.position_0.x + s_15.normal_0.y + s_15.face_normal_0.z, s_15.albedo_0.x + s_15.emissive_0.y, s_15.roughness_0 + s_15.metallic_0 + s_15.occlusion_0, f32(s_15.unlit_0)));
    var o_15 : LightSample_0;
    o_15.radiance_1 = _S114;
    o_15.l_0 = _S116;
    o_15.distance_0 = 0.0f;
    VectorOutputs_put_3(&(outputs_1), hit_reflectance_0(s_16));
    VectorOutputs_put_3(&(outputs_1), vec4<f32>(o_15.radiance_1, o_15.distance_0));
    VectorOutputs_put_2(&(outputs_1), o_15.l_0);
    var sun_3 : LightSample_0 = sun_sample_0(s_16, v_13, energy_14, _S124, _S125);
    VectorOutputs_put_2(&(outputs_1), sun_3.radiance_1);
    VectorOutputs_put_2(&(outputs_1), sun_3.l_0);
    VectorOutputs_put_1(&(outputs_1), sun_3.distance_0);
    VectorOutputs_put_2(&(outputs_1), sun_light_sample_0(scene_10, s_16, v_13, energy_14, _S124).radiance_1);
    var drawn_rng_0 : PathRng_0 = rng_10;
    var _S144 : vec3<f32> = drawn_sun_direction_0(scene_10, &(drawn_rng_0));
    VectorOutputs_put_2(&(outputs_1), _S144);
    VectorOutputs_put_0(&(outputs_1), drawn_rng_0.dimension_0);
    var punctual_0 : LightSample_0 = punctual_sample_0(s_16, v_13, energy_14, _S126);
    VectorOutputs_put_2(&(outputs_1), punctual_0.radiance_1);
    VectorOutputs_put_2(&(outputs_1), punctual_0.l_0);
    VectorOutputs_put_1(&(outputs_1), punctual_0.distance_0);
    VectorOutputs_put_2(&(outputs_1), shadowed_0(scene_10, s_16, sun_3));
    VectorOutputs_put_2(&(outputs_1), shadowed_0(scene_10, s_16, punctual_0));
    var picked_rng_0 : PathRng_0 = rng_10;
    var _S145 : LightSample_0 = picked_punctual_sample_0(scene_10, s_16, v_13, energy_14, &(picked_rng_0));
    VectorOutputs_put_2(&(outputs_1), _S145.radiance_1);
    VectorOutputs_put_0(&(outputs_1), picked_rng_0.dimension_0);
    var clear_0 : PathFog_0 = no_path_fog_0();
    VectorOutputs_put_2(&(outputs_1), clear_0.left_0);
    VectorOutputs_put_2(&(outputs_1), clear_0.sky_1 + clear_0.point_0.position_0 + clear_0.sun_1.radiance_1);
    var fog_rng_0 : PathRng_0 = rng_10;
    var misty_0 : PathFog_0 = path_fog_0(scene_10, normalize(_S133 - _S129), true, _S133, &(fog_rng_0));
    VectorOutputs_put_2(&(outputs_1), misty_0.left_0);
    VectorOutputs_put_2(&(outputs_1), misty_0.sky_1);
    VectorOutputs_put_2(&(outputs_1), misty_0.point_0.position_0);
    VectorOutputs_put_2(&(outputs_1), misty_0.sun_1.radiance_1);
    VectorOutputs_put_2(&(outputs_1), misty_0.sun_1.l_0);
    VectorOutputs_put_0(&(outputs_1), fog_rng_0.dimension_0);
    var sky_rng_0 : PathRng_0 = rng_10;
    var before_sky_0 : PathFog_0 = path_fog_0(scene_10, _S130, false, _S133, &(sky_rng_0));
    VectorOutputs_put_2(&(outputs_1), before_sky_0.left_0);
    VectorOutputs_put_2(&(outputs_1), before_sky_0.sky_1);
    var event_rng_0 : PathRng_0 = rng_10;
    var _S146 : vec3<f32> = vec3<f32>(1.0f);
    var _S147 : vec3<f32> = next_event_0(scene_10, s_16, true, true, v_13, energy_14, _S146, clear_0, &(event_rng_0));
    VectorOutputs_put_2(&(outputs_1), _S147);
    VectorOutputs_put_0(&(outputs_1), event_rng_0.dimension_0);
    var both_rng_0 : PathRng_0 = rng_10;
    var _S148 : vec3<f32> = next_event_0(scene_10, s_16, true, true, v_13, energy_14, vec3<f32>(0.5f, 0.25f, 0.125f), misty_0, &(both_rng_0));
    VectorOutputs_put_2(&(outputs_1), _S148);
    var fog_only_rng_0 : PathRng_0 = rng_10;
    var _S149 : vec3<f32> = next_event_0(scene_10, s_16, false, true, v_13, energy_14, _S146, misty_0, &(fog_only_rng_0));
    VectorOutputs_put_2(&(outputs_1), _S149);
    VectorOutputs_put_0(&(outputs_1), fog_only_rng_0.dimension_0);
    var last_rng_0 : PathRng_0 = rng_10;
    var _S150 : vec3<f32> = next_event_0(scene_10, s_16, true, false, v_13, energy_14, _S146, clear_0, &(last_rng_0));
    VectorOutputs_put_2(&(outputs_1), _S150);
    VectorOutputs_put_0(&(outputs_1), last_rng_0.dimension_0);
    var table_rng_0 : PathRng_0 = rng_10;
    var sky_5 : LightSample_0 = sky_light_sample_0(scene_10, s_16, v_13, energy_14, &(table_rng_0));
    VectorOutputs_put_2(&(outputs_1), sky_5.radiance_1);
    VectorOutputs_put_2(&(outputs_1), sky_5.l_0);
    VectorOutputs_put_1(&(outputs_1), sky_5.distance_0);
    VectorOutputs_put_0(&(outputs_1), table_rng_0.dimension_0);
    var white_0 : TracedSurface_0 = furnace_surface_0(scene_10, s_16);
    VectorOutputs_put_3(&(outputs_1), vec4<f32>(white_0.albedo_0.x, white_0.emissive_0.x, white_0.metallic_0, white_0.roughness_0));
    VectorOutputs_put_1(&(outputs_1), f32(white_0.unlit_0));
    var _S151 : vec3<f32> = path_miss_0(scene_10, _S129, _S130, u32(0), bounce_pdf_1);
    VectorOutputs_put_2(&(outputs_1), _S151);
    var _S152 : vec3<f32> = path_miss_0(scene_10, _S129, _S130, u32(1), bounce_pdf_1);
    VectorOutputs_put_2(&(outputs_1), _S152);
    var depth_2 : PathDepth_0 = no_depth_0();
    VectorOutputs_put_0(&(outputs_1), select(u32(0), u32(1), depth_2.wanted_0) + u32(2) * select(u32(0), u32(1), depth_2.hit_0));
    depth_2.wanted_0 = probe_0;
    depth_2.ray_0 = camera_1;
    var path_rng_0 : PathRng_0 = rng_10;
    var _S153 : vec3<f32> = trace_path_0(scene_10, camera_1, max_bounces_1, &(path_rng_0), &(depth_2));
    VectorOutputs_put_2(&(outputs_1), _S153);
    VectorOutputs_put_0(&(outputs_1), path_rng_0.dimension_0);
    VectorOutputs_put_0(&(outputs_1), select(u32(0), u32(1), depth_2.hit_0));
    VectorOutputs_put_2(&(outputs_1), depth_2.position_2);
    return;
}

