@binding(2) @group(0) var<storage, read> order_0 : array<vec2<u32>>;

struct Particle_std430_0
{
    @align(16) position_0 : vec3<f32>,
    @align(4) age_0 : f32,
    @align(16) velocity_0 : vec3<f32>,
    @align(4) life_0 : f32,
};

@binding(1) @group(0) var<storage, read> pool_0 : array<Particle_std430_0>;

struct _MatrixStorage_float4x4_ColMajorstd140_0
{
    @align(16) data_0 : array<vec4<f32>, i32(4)>,
};

struct ParticleEmitter_std140_0
{
    @align(16) place_0 : vec4<f32>,
    @align(16) aim_0 : vec4<f32>,
    @align(16) pace_0 : vec4<f32>,
    @align(16) pull_0 : vec4<f32>,
    @align(16) color_start_0 : vec4<f32>,
    @align(16) color_end_0 : vec4<f32>,
    @align(16) look_0 : vec4<f32>,
    @align(16) births_age_0 : vec4<f32>,
    @align(16) births_0 : vec4<u32>,
    @align(16) traits_0 : vec4<u32>,
};

struct _Array_std140_ParticleEmitter4_0
{
    @align(16) data_1 : array<ParticleEmitter_std140_0, i32(4)>,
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

struct ParticleFrame_std140_0
{
    @align(16) view_proj_0 : _MatrixStorage_float4x4_ColMajorstd140_0,
    @align(16) right_0 : vec4<f32>,
    @align(16) up_0 : vec4<f32>,
    @align(16) lens_0 : vec4<f32>,
    @align(16) picture_0 : vec4<f32>,
    @align(16) counts_0 : vec4<u32>,
    @align(16) emitters_0 : _Array_std140_ParticleEmitter4_0,
    @align(16) fog_0 : FogParams_std140_0,
};

@binding(0) @group(0) var<uniform> frame_0 : ParticleFrame_std140_0;
@binding(3) @group(0) var scene_depth_tex_0 : texture_2d<f32>;

@binding(4) @group(0) var sprite_fog_volume_0 : texture_3d<f32>;

@binding(5) @group(0) var sprite_sampler_0 : sampler;

struct Fog_0
{
     density_0 : f32,
     eye_height_0 : f32,
     inverse_height_0 : f32,
     reach_0 : f32,
     sky_1 : vec3<f32>,
     anisotropy_0 : f32,
     eye_1 : vec3<f32>,
     shade_0 : f32,
     axis_1 : vec3<f32>,
     corner_1 : vec3<f32>,
     across_1 : vec4<f32>,
     down_1 : vec4<f32>,
     to_sun_1 : vec3<f32>,
     sun_1 : vec3<f32>,
     far_takes_1 : vec3<f32>,
     far_molecules_1 : vec3<f32>,
     far_haze_1 : vec3<f32>,
     far_glow_1 : vec3<f32>,
};

fn fog_air_0( height_0 : f32) -> f32
{
    return exp(- max(height_0, 0.0f));
}

fn fog_air_below_0( height_1 : f32) -> f32
{
    return min(height_1, 0.0f) - fog_air_0(height_1);
}

fn fog_optical_depth_0( fog_1 : Fog_0,  rise_0 : f32,  distance_0 : f32) -> f32
{
    var climb_0 : f32 = rise_0 * distance_0 * fog_1.inverse_height_0;
    var mean_0 : f32;
    if(((abs(climb_0)) < 0.0099999997764825821f))
    {
        mean_0 = fog_air_0(fog_1.eye_height_0 + 0.5f * climb_0);
    }
    else
    {
        mean_0 = (fog_air_below_0(fog_1.eye_height_0 + climb_0) - fog_air_below_0(fog_1.eye_height_0)) / climb_0;
    }
    return fog_1.density_0 * distance_0 * mean_0;
}

fn fog_place_0( fog_2 : Fog_0,  position_1 : vec3<f32>) -> vec3<f32>
{
    var way_0 : vec3<f32> = position_1 - fog_2.eye_1;
    var depth_0 : f32 = dot(way_0, fog_2.axis_1);
    var aside_0 : vec3<f32> = way_0 / vec3<f32>(depth_0) - fog_2.corner_1;
    return vec3<f32>(dot(aside_0, fog_2.across_1.xyz) * fog_2.across_1.w, dot(aside_0, fog_2.down_1.xyz) * fog_2.down_1.w, log(1.0f + (exp(3.0f) - 1.0f) * saturate(depth_0 / max(fog_2.reach_0, 9.99999997475242708e-07f))) / 3.0f * 0.9921875f);
}

fn SpriteFogVolume_sunlit_0( place_1 : vec3<f32>) -> f32
{
    return (textureSampleLevel((sprite_fog_volume_0), (sprite_sampler_0), (place_1), (0.0f))).x;
}

fn phase_HG_0( cosTheta_0 : f32,  g_0 : f32) -> f32
{
    var _S1 : f32 = g_0 * g_0;
    var denom_0 : f32 = 1.0f + _S1 - 2.0f * g_0 * cosTheta_0;
    return 0.07957746833562851f * ((1.0f - _S1) / (denom_0 * sqrt(denom_0)));
}

fn fog_glow_0( fog_3 : Fog_0,  dir_0 : vec3<f32>) -> vec3<f32>
{
    return fog_3.sun_1 * vec3<f32>(phase_HG_0(dot(dir_0, fog_3.to_sun_1), fog_3.anisotropy_0));
}

fn hdr_safe_0( radiance_0 : vec3<f32>) -> vec3<f32>
{
    var _S2 : vec3<f32> = vec3<f32>(0.0f);
    return clamp(select(radiance_0, _S2, ((((bitcast<vec3<u32>>((radiance_0))) & (vec3<u32>(u32(2147483647))))) > vec3<u32>(u32(2139095040)))), _S2, vec3<f32>(65000.0f));
}

fn fogged_0( fog_4 : Fog_0,  color_0 : vec3<f32>,  position_2 : vec3<f32>) -> vec3<f32>
{
    if(((fog_4.density_0) <= 0.0f))
    {
        return color_0;
    }
    var way_1 : vec3<f32> = position_2 - fog_4.eye_1;
    var distance_1 : f32 = length(way_1);
    var dir_1 : vec3<f32> = way_1 / vec3<f32>(distance_1);
    var _S3 : f32 = dir_1.y;
    var left_0 : f32 = exp(- fog_optical_depth_0(fog_4, _S3, distance_1));
    var sunlit_0 : f32;
    var left_within_0 : f32;
    if(((fog_4.reach_0) > 0.0f))
    {
        var _S4 : f32 = exp(- fog_optical_depth_0(fog_4, _S3, distance_1 * min(fog_4.reach_0 / dot(way_1, fog_4.axis_1), 1.0f)));
        sunlit_0 = SpriteFogVolume_sunlit_0(fog_place_0(fog_4, position_2));
        left_within_0 = _S4;
    }
    else
    {
        sunlit_0 = 1.0f;
        left_within_0 = 1.0f;
    }
    return hdr_safe_0(color_0 * vec3<f32>(left_0) + fog_4.sky_1 * vec3<f32>((1.0f - left_0)) + fog_glow_0(fog_4, dir_1) * vec3<f32>((sunlit_0 * (1.0f - left_within_0) + left_within_0 - left_0)));
}

fn far_air_left_0( fog_5 : Fog_0,  distance_2 : f32) -> vec3<f32>
{
    return exp(- fog_5.far_takes_1 * vec3<f32>(distance_2));
}

fn far_air_light_0( fog_6 : Fog_0,  dir_2 : vec3<f32>) -> vec3<f32>
{
    var cosine_0 : f32 = dot(dir_2, fog_6.to_sun_1);
    var spread_0 : f32 = 1.6400001049041748f - 1.6000000238418579f * cosine_0;
    return (fog_6.far_molecules_1 + fog_6.far_haze_1 * vec3<f32>((0.71999990940093994f / (2.6400001049041748f * spread_0 * sqrt(spread_0))))) * vec3<f32>((0.059683103114366531f * (1.0f + cosine_0 * cosine_0))) + fog_6.far_glow_1;
}

fn through_far_air_0( fog_7 : Fog_0,  color_1 : vec3<f32>,  position_3 : vec3<f32>) -> vec3<f32>
{
    if(((fog_7.far_takes_1.x) <= 0.0f))
    {
        return color_1;
    }
    var way_2 : vec3<f32> = position_3 - fog_7.eye_1;
    var distance_3 : f32 = length(way_2);
    var left_1 : vec3<f32> = far_air_left_0(fog_7, distance_3);
    return hdr_safe_0(color_1 * left_1 + far_air_light_0(fog_7, way_2 / vec3<f32>(distance_3)) * (vec3<f32>(1.0f) - left_1));
}

fn seen_at_0( fog_8 : Fog_0,  color_2 : vec3<f32>,  position_4 : vec3<f32>) -> vec3<f32>
{
    return fogged_0(fog_8, through_far_air_0(fog_8, color_2, position_4), position_4);
}

fn particle_emitter_of_0( slot_0 : u32) -> u32
{
    var found_0 : u32 = u32(0);
    var i_0 : u32 = u32(1);
    loop
    {
        if((i_0 < u32(4)))
        {
        }
        else
        {
            break;
        }
        var _S5 : bool;
        if((i_0 < (frame_0.counts_0.z)))
        {
            _S5 = (slot_0 >= (frame_0.emitters_0.data_1[i_0].births_0.x));
        }
        else
        {
            _S5 = false;
        }
        if(_S5)
        {
            found_0 = i_0;
        }
        i_0 = i_0 + u32(1);
    }
    return found_0;
}

fn particle_envelope_0( t_0 : f32) -> f32
{
    return saturate(t_0 / 0.10000000149011612f) * saturate((1.0f - t_0) / 0.30000001192092896f);
}

fn particle_scattered_0( sun_2 : vec3<f32>,  sky_2 : vec3<f32>) -> vec3<f32>
{
    return sun_2 / vec3<f32>(12.566370964050293f) + sky_2;
}

struct SpriteVsOut_0
{
    @builtin(position) svPosition_0 : vec4<f32>,
    @location(0) at_0 : vec2<f32>,
    @interpolate(flat) @location(1) color_3 : vec4<f32>,
    @interpolate(flat) @location(2) reach_1 : vec2<f32>,
};

fn fog_unpack_0() -> Fog_0
{
    var fog_9 : Fog_0;
    fog_9.density_0 = frame_0.fog_0.air_0.x;
    fog_9.eye_height_0 = frame_0.fog_0.air_0.y;
    fog_9.inverse_height_0 = frame_0.fog_0.air_0.z;
    fog_9.reach_0 = frame_0.fog_0.air_0.w;
    fog_9.sky_1 = frame_0.fog_0.sky_0.xyz;
    fog_9.anisotropy_0 = frame_0.fog_0.sky_0.w;
    fog_9.eye_1 = frame_0.fog_0.eye_0.xyz;
    fog_9.shade_0 = frame_0.fog_0.eye_0.w;
    fog_9.axis_1 = frame_0.fog_0.axis_0.xyz;
    fog_9.corner_1 = frame_0.fog_0.corner_0.xyz;
    fog_9.across_1 = frame_0.fog_0.across_0;
    fog_9.down_1 = frame_0.fog_0.down_0;
    fog_9.to_sun_1 = frame_0.fog_0.to_sun_0.xyz;
    fog_9.sun_1 = frame_0.fog_0.sun_0.xyz;
    fog_9.far_takes_1 = frame_0.fog_0.far_takes_0.xyz;
    fog_9.far_molecules_1 = frame_0.fog_0.far_molecules_0.xyz;
    fog_9.far_haze_1 = frame_0.fog_0.far_haze_0.xyz;
    fog_9.far_glow_1 = frame_0.fog_0.far_glow_0.xyz;
    return fog_9;
}

fn seen_color_0( _S6 : u32,  _S7 : vec4<f32>,  _S8 : vec3<f32>) -> vec4<f32>
{
    var _S9 : Fog_0 = fog_unpack_0();
    var _S10 : u32 = frame_0.emitters_0.data_1[_S6].traits_0.z;
    var light_0 : vec3<f32>;
    if(((_S10 & (u32(2)))) != u32(0))
    {
        light_0 = _S7.xyz * particle_scattered_0(_S9.sun_1, _S9.sky_1);
    }
    else
    {
        light_0 = _S7.xyz;
    }
    var _S11 : vec3<f32> = seen_at_0(_S9, light_0, _S8);
    if(((_S10 & (u32(1)))) == u32(0))
    {
        return vec4<f32>(_S11, 1.0f) * vec4<f32>(_S7.w);
    }
    return vec4<f32>(max(_S11 - seen_at_0(_S9, vec3<f32>(0.0f, 0.0f, 0.0f), _S8), vec3<f32>(0.0f)) * vec3<f32>(_S7.w), 0.0f);
}

fn sprite_vs_0( vid_0 : u32,  instance_0 : u32) -> SpriteVsOut_0
{
    var slot_1 : u32 = order_0[instance_0].y;
    var particle_0 : Particle_std430_0 = pool_0[slot_1];
    var _S12 : u32 = particle_emitter_of_0(slot_1);
    var t_1 : f32 = saturate(particle_0.age_0 / max(particle_0.life_0, 9.99999997475242708e-07f));
    var corner_2 : vec2<f32> = vec2<f32>(f32((vid_0 & (u32(1)))), f32((vid_0 >> (u32(1))))) * vec2<f32>(2.0f) - vec2<f32>(1.0f);
    var aside_1 : vec3<f32> = (frame_0.right_0.xyz * vec3<f32>(corner_2.x) + frame_0.up_0.xyz * vec3<f32>(corner_2.y)) * vec3<f32>(mix(frame_0.emitters_0.data_1[_S12].look_0.x, frame_0.emitters_0.data_1[_S12].look_0.y, t_1));
    var color_4 : vec4<f32> = mix(frame_0.emitters_0.data_1[_S12].color_start_0, frame_0.emitters_0.data_1[_S12].color_end_0, vec4<f32>(t_1));
    color_4[i32(3)] = color_4[i32(3)] * particle_envelope_0(t_1);
    var o_0 : SpriteVsOut_0;
    o_0.svPosition_0 = (((vec4<f32>(particle_0.position_0 + aside_1, 1.0f)) * (mat4x4<f32>(frame_0.view_proj_0.data_0[i32(0)][i32(0)], frame_0.view_proj_0.data_0[i32(1)][i32(0)], frame_0.view_proj_0.data_0[i32(2)][i32(0)], frame_0.view_proj_0.data_0[i32(3)][i32(0)], frame_0.view_proj_0.data_0[i32(0)][i32(1)], frame_0.view_proj_0.data_0[i32(1)][i32(1)], frame_0.view_proj_0.data_0[i32(2)][i32(1)], frame_0.view_proj_0.data_0[i32(3)][i32(1)], frame_0.view_proj_0.data_0[i32(0)][i32(2)], frame_0.view_proj_0.data_0[i32(1)][i32(2)], frame_0.view_proj_0.data_0[i32(2)][i32(2)], frame_0.view_proj_0.data_0[i32(3)][i32(2)], frame_0.view_proj_0.data_0[i32(0)][i32(3)], frame_0.view_proj_0.data_0[i32(1)][i32(3)], frame_0.view_proj_0.data_0[i32(2)][i32(3)], frame_0.view_proj_0.data_0[i32(3)][i32(3)]))));
    o_0.at_0 = corner_2;
    o_0.color_3 = seen_color_0(_S12, color_4, particle_0.position_0);
    o_0.reach_1 = vec2<f32>(dot(particle_0.position_0 - frame_0.fog_0.eye_0.xyz, frame_0.fog_0.axis_0.xyz), frame_0.emitters_0.data_1[_S12].look_0.z);
    return o_0;
}

@vertex
fn vs_main(@builtin(vertex_index) vid_1 : u32, @builtin(instance_index) instance_1 : u32) -> SpriteVsOut_0
{
    return sprite_vs_0(vid_1, instance_1);
}

@vertex
fn vs_vulkan_main(@builtin(vertex_index) vid_2 : u32, @builtin(instance_index) instance_2 : u32) -> SpriteVsOut_0
{
    return sprite_vs_0(vid_2, instance_2);
}

fn particle_disk_0( at_1 : vec2<f32>) -> f32
{
    var inside_0 : f32 = saturate(1.0f - dot(at_1, at_1));
    return inside_0 * inside_0;
}

fn particle_surface_depth_0( stored_0 : f32,  lens_1 : vec2<f32>) -> f32
{
    return lens_1.y / (stored_0 + lens_1.x);
}

fn particle_fade_0( depth_1 : f32,  surface_0 : f32,  near_0 : f32,  softness_0 : f32) -> f32
{
    var _S13 : f32 = max(softness_0, 9.9999997473787516e-06f);
    return saturate((surface_0 - depth_1) / _S13) * saturate((depth_1 - near_0) / _S13);
}

fn left_at_0( texel_0 : vec2<i32>,  reach_2 : vec2<f32>) -> f32
{
    var _S14 : vec3<i32> = vec3<i32>(clamp(texel_0, vec2<i32>(i32(0), i32(0)), vec2<i32>(frame_0.picture_0.zw) - vec2<i32>(i32(1))), i32(0));
    return particle_fade_0(reach_2.x, particle_surface_depth_0((textureLoad((scene_depth_tex_0), ((_S14)).xy, ((_S14)).z).x), frame_0.lens_0.xy), frame_0.up_0.w, reach_2.y);
}

fn left_of_sprite_0( pixel_0 : vec2<f32>,  reach_3 : vec2<f32>) -> f32
{
    var at_2 : vec2<f32> = (pixel_0 * frame_0.picture_0.xy + frame_0.lens_0.zw) * frame_0.picture_0.zw - vec2<f32>(0.5f);
    var _S15 : vec2<f32> = floor(at_2);
    var _S16 : vec2<i32> = vec2<i32>(_S15);
    var f_0 : vec2<f32> = at_2 - _S15;
    var _S17 : f32 = f_0.x;
    return mix(mix(left_at_0(_S16, reach_3), left_at_0(_S16 + vec2<i32>(i32(1), i32(0)), reach_3), _S17), mix(left_at_0(_S16 + vec2<i32>(i32(0), i32(1)), reach_3), left_at_0(_S16 + vec2<i32>(i32(1), i32(1)), reach_3), _S17), f_0.y);
}

struct pixelOutput_0
{
    @location(0) output_0 : vec4<f32>,
};

struct pixelInput_0
{
    @location(0) at_3 : vec2<f32>,
    @interpolate(flat) @location(1) color_5 : vec4<f32>,
    @interpolate(flat) @location(2) reach_4 : vec2<f32>,
};

@fragment
fn fs_main( _S18 : pixelInput_0, @builtin(position) svPosition_1 : vec4<f32>) -> pixelOutput_0
{
    var _S19 : pixelOutput_0 = pixelOutput_0( _S18.color_5 * vec4<f32>((particle_disk_0(_S18.at_3) * left_of_sprite_0(svPosition_1.xy, _S18.reach_4))) );
    return _S19;
}

