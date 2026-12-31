@binding(0) @group(0) var<storage, read> vectorInputs_0 : array<u32>;

@binding(1) @group(0) var<storage, read_write> vectorOutputs_0 : array<u32>;

struct DenoiseLight_0
{
     light_0 : vec3<f32>,
     variance_0 : f32,
     samples_0 : f32,
};

struct GreyWall_0
{
     light_there_0 : f32,
     variance_1 : f32,
     samples_1 : f32,
     ripple_0 : f32,
     distance_0 : f32,
};

struct DenoiseSurface_0
{
     position_0 : vec3<f32>,
     normal_0 : vec3<f32>,
     distance_1 : f32,
     hit_0 : bool,
     whole_0 : f32,
};

fn denoise_dark_0() -> DenoiseLight_0
{
    var o_0 : DenoiseLight_0;
    o_0.light_0 = vec3<f32>(0.0f);
    o_0.variance_0 = 0.0f;
    o_0.samples_0 = 0.0f;
    return o_0;
}

fn GreyWall_size_0( this_0 : GreyWall_0) -> vec2<i32>
{
    return vec2<i32>(i32(16), i32(12));
}

fn GreyWall_surface_0( this_1 : GreyWall_0,  pixel_0 : vec2<i32>) -> DenoiseSurface_0
{
    var o_1 : DenoiseSurface_0;
    o_1.position_0 = vec3<f32>(0.019999999552965164f * f32(pixel_0.x), 0.019999999552965164f * f32(pixel_0.y), - this_1.distance_0);
    o_1.normal_0 = vec3<f32>(0.0f, 0.0f, 1.0f);
    o_1.distance_1 = this_1.distance_0;
    o_1.hit_0 = true;
    o_1.whole_0 = 1.0f;
    return o_1;
}

fn denoise_same_surface_0( a_0 : DenoiseSurface_0,  b_0 : DenoiseSurface_0) -> f32
{
    var _S1 : bool;
    if(!a_0.hit_0)
    {
        _S1 = true;
    }
    else
    {
        _S1 = !b_0.hit_0;
    }
    if(_S1)
    {
        return 0.0f;
    }
    return pow(saturate(dot(a_0.normal_0, b_0.normal_0)), 64.0f) * exp(- (abs(dot(a_0.normal_0, b_0.position_0 - a_0.position_0)) / (0.0099999997764825821f * a_0.distance_1)));
}

fn GreyWall_light_0( this_2 : GreyWall_0,  pixel_1 : vec2<i32>) -> DenoiseLight_0
{
    var o_2 : DenoiseLight_0;
    var _S2 : i32 = pixel_1.x;
    var _S3 : i32 = pixel_1.y;
    o_2.light_0 = vec3<f32>((this_2.light_there_0 * (1.0f + this_2.ripple_0 * f32(((i32(5) * _S2 + i32(3) * _S3) & (i32(7)))))));
    o_2.variance_0 = this_2.variance_1 * (1.0f + 0.25f * f32(((_S2 + i32(2) * _S3) & (i32(3)))));
    o_2.samples_0 = this_2.samples_1;
    return o_2;
}

fn denoise_before_0( last_0 : GreyWall_0,  place_0 : vec2<f32>,  now_0 : DenoiseSurface_0) -> DenoiseLight_0
{
    var _S4 : DenoiseLight_0 = denoise_dark_0();
    var o_3 : DenoiseLight_0 = _S4;
    var at_0 : vec2<f32> = place_0 - vec2<f32>(0.5f);
    var _S5 : vec2<f32> = floor(at_0);
    var _S6 : vec2<i32> = vec2<i32>(_S5);
    var _S7 : vec2<f32> = at_0 - _S5;
    var i_0 : i32 = i32(0);
    var total_0 : f32 = 0.0f;
    loop
    {
        if((i_0 < i32(4)))
        {
        }
        else
        {
            break;
        }
        var _S8 : i32 = (i_0 & (i32(1)));
        var _S9 : i32 = (i_0 >> (u32(1)));
        var pixel_2 : vec2<i32> = _S6 + vec2<i32>(_S8, _S9);
        var _S10 : bool;
        if((any(((pixel_2 < vec2<i32>(i32(0)))))))
        {
            _S10 = true;
        }
        else
        {
            _S10 = (any(((pixel_2 >= (GreyWall_size_0(last_0))))));
        }
        if(_S10)
        {
            i_0 = i_0 + i32(1);
            continue;
        }
        var _S11 : f32;
        if(_S8 == i32(1))
        {
            _S11 = _S7.x;
        }
        else
        {
            _S11 = 1.0f - _S7.x;
        }
        var _S12 : f32;
        if(_S9 == i32(1))
        {
            _S12 = _S7.y;
        }
        else
        {
            _S12 = 1.0f - _S7.y;
        }
        var weight_0 : f32 = _S11 * _S12 * denoise_same_surface_0(now_0, GreyWall_surface_0(last_0, pixel_2));
        var tap_0 : DenoiseLight_0 = GreyWall_light_0(last_0, pixel_2);
        o_3.light_0 = o_3.light_0 + tap_0.light_0 * vec3<f32>(weight_0);
        o_3.variance_0 = o_3.variance_0 + tap_0.variance_0 * weight_0;
        o_3.samples_0 = o_3.samples_0 + tap_0.samples_0 * weight_0;
        total_0 = total_0 + weight_0;
        i_0 = i_0 + i32(1);
    }
    if((total_0 < 0.10000000149011612f))
    {
        return _S4;
    }
    o_3.light_0 = o_3.light_0 / vec3<f32>(total_0);
    o_3.variance_0 = o_3.variance_0 / total_0;
    return o_3;
}

fn denoise_luma_0( light_1 : vec3<f32>) -> f32
{
    return dot(light_1, vec3<f32>(0.2125999927520752f, 0.71520000696182251f, 0.072200000286102295f));
}

fn denoise_spread_0( texels_0 : GreyWall_0,  pixel_3 : vec2<i32>) -> f32
{
    var _S13 : DenoiseSurface_0 = GreyWall_surface_0(texels_0, pixel_3);
    var _S14 : vec2<f32> = vec2<f32>(0.0f);
    var i_1 : i32 = i32(0);
    var moments_0 : vec2<f32> = _S14;
    var total_1 : f32 = 0.0f;
    loop
    {
        if((i_1 < i32(25)))
        {
        }
        else
        {
            break;
        }
        var tap_1 : vec2<i32> = pixel_3 + vec2<i32>(i_1 % i32(5), i_1 / i32(5)) - vec2<i32>(i32(2));
        var _S15 : bool;
        if((any(((tap_1 < vec2<i32>(i32(0)))))))
        {
            _S15 = true;
        }
        else
        {
            _S15 = (any(((tap_1 >= (GreyWall_size_0(texels_0))))));
        }
        if(_S15)
        {
            i_1 = i_1 + i32(1);
            continue;
        }
        var there_0 : DenoiseSurface_0 = GreyWall_surface_0(texels_0, tap_1);
        var weight_1 : f32 = denoise_same_surface_0(_S13, there_0) * there_0.whole_0;
        var luma_0 : f32 = denoise_luma_0(GreyWall_light_0(texels_0, tap_1).light_0);
        var total_2 : f32 = total_1 + weight_1;
        moments_0 = moments_0 + vec2<f32>(luma_0, luma_0 * luma_0) * vec2<f32>(weight_1);
        total_1 = total_2;
        i_1 = i_1 + i32(1);
    }
    var moments_1 : vec2<f32> = moments_0 / vec2<f32>(max(total_1, 1.0f));
    var _S16 : f32 = moments_1.x;
    return max(moments_1.y - _S16 * _S16, 0.0f);
}

fn denoise_mean_variance_0( moments_2 : vec2<f32>,  samples_2 : f32) -> f32
{
    var _S17 : f32 = moments_2.x;
    return max(moments_2.y - _S17 * _S17, 0.0f) / max(samples_2, 1.0f);
}

fn denoise_joined_0( now_1 : DenoiseLight_0,  before_0 : DenoiseLight_0,  most_0 : f32) -> DenoiseLight_0
{
    var _S18 : f32 = now_1.samples_0 + min(before_0.samples_0, most_0) * saturate(1.0f - now_1.samples_0 / 512.0f);
    var share_0 : f32 = now_1.samples_0 / max(_S18, 1.0f);
    var o_4 : DenoiseLight_0;
    o_4.light_0 = mix(before_0.light_0, now_1.light_0, vec3<f32>(share_0));
    var _S19 : f32 = 1.0f - share_0;
    o_4.variance_0 = share_0 * share_0 * now_1.variance_0 + _S19 * _S19 * before_0.variance_0;
    o_4.samples_0 = _S18;
    return o_4;
}

fn denoise_begun_0( now_2 : GreyWall_0,  pixel_4 : vec2<i32>,  moments_3 : vec2<f32>,  last_1 : GreyWall_0,  place_1 : vec2<f32>,  has_last_0 : bool,  most_1 : f32) -> DenoiseLight_0
{
    var o_5 : DenoiseLight_0 = GreyWall_light_0(now_2, pixel_4);
    var surface_0 : DenoiseSurface_0 = GreyWall_surface_0(now_2, pixel_4);
    if(!surface_0.hit_0)
    {
        return o_5;
    }
    o_5.variance_0 = denoise_mean_variance_0(moments_3, o_5.samples_0);
    if(((o_5.samples_0) < 16.0f))
    {
        o_5.variance_0 = max(o_5.variance_0, denoise_spread_0(now_2, pixel_4));
    }
    if(!has_last_0)
    {
        return o_5;
    }
    return denoise_joined_0(o_5, denoise_before_0(last_1, place_1, surface_0), most_1);
}

struct SeenDepth_0
{
     flat_0 : vec3<f32>,
     edge_0 : i32,
     behind_0 : f32,
     eye_0 : vec3<f32>,
};

fn SeenDepth_depth_0( this_3 : SeenDepth_0,  texel_0 : vec2<i32>) -> f32
{
    var _S20 : bool;
    if((any(((texel_0 < vec2<i32>(i32(0)))))))
    {
        _S20 = true;
    }
    else
    {
        _S20 = (any(((texel_0 >= vec2<i32>(i32(16), i32(12))))));
    }
    if(_S20)
    {
        return 1.0e+06f;
    }
    var _S21 : i32 = texel_0.x;
    var shown_0 : f32 = this_3.flat_0.x + this_3.flat_0.y * f32(_S21) + this_3.flat_0.z * f32(texel_0.y);
    var _S22 : f32;
    if((_S21 >= (this_3.edge_0)))
    {
        _S22 = shown_0 * this_3.behind_0;
    }
    else
    {
        _S22 = shown_0;
    }
    return _S22;
}

fn gtao_slope_0( before_1 : vec2<f32>,  center_0 : f32,  after_0 : vec2<f32>,  tolerance_0 : f32) -> f32
{
    var _S23 : f32 = before_1.x;
    var behind_1 : f32 = abs(2.0f * _S23 - before_1.y - center_0);
    var _S24 : f32 = after_0.x;
    var ahead_0 : f32 = abs(2.0f * _S24 - after_0.y - center_0);
    if(((min(behind_1, ahead_0)) > tolerance_0))
    {
        return 0.0f;
    }
    var _S25 : f32;
    if((ahead_0 < behind_1))
    {
        _S25 = _S24 - center_0;
    }
    else
    {
        _S25 = center_0 - _S23;
    }
    return _S25;
}

fn gtao_depth_slope_0( texels_1 : SeenDepth_0,  texel_1 : vec2<i32>,  step_0 : vec2<i32>,  depth_0 : f32,  tolerance_1 : f32) -> f32
{
    var _S26 : vec2<i32> = vec2<i32>(i32(2)) * step_0;
    return gtao_slope_0(vec2<f32>(SeenDepth_depth_0(texels_1, texel_1 - step_0), SeenDepth_depth_0(texels_1, texel_1 - _S26)), depth_0, vec2<f32>(SeenDepth_depth_0(texels_1, texel_1 + step_0), SeenDepth_depth_0(texels_1, texel_1 + _S26)), tolerance_1);
}

fn SeenDepth_position_0( this_4 : SeenDepth_0,  texel_2 : vec2<i32>,  depth_1 : f32) -> vec3<f32>
{
    return this_4.eye_0 + vec3<f32>(0.05000000074505806f * f32(texel_2.x - i32(8)), 0.05000000074505806f * f32(i32(8) - texel_2.y), -1.0f) / vec3<f32>(depth_1);
}

fn gtao_normal_0( texels_2 : SeenDepth_0,  texel_3 : vec2<i32>,  depth_2 : f32,  nearness_0 : f32,  p_0 : vec3<f32>,  eye_1 : vec3<f32>) -> vec3<f32>
{
    const right_0 : vec2<i32> = vec2<i32>(i32(1), i32(0));
    const down_0 : vec2<i32> = vec2<i32>(i32(0), i32(1));
    var tolerance_2 : f32 = 0.0099999997764825821f * nearness_0;
    var n_0 : vec3<f32> = normalize(cross(SeenDepth_position_0(texels_2, texel_3 + right_0, depth_2 + gtao_depth_slope_0(texels_2, texel_3, right_0, depth_2, tolerance_2)) - p_0, SeenDepth_position_0(texels_2, texel_3 + down_0, depth_2 + gtao_depth_slope_0(texels_2, texel_3, down_0, depth_2, tolerance_2)) - p_0));
    var _S27 : vec3<f32>;
    if(((dot(n_0, p_0 - eye_1)) > 0.0f))
    {
        _S27 = - n_0;
    }
    else
    {
        _S27 = n_0;
    }
    return _S27;
}

struct DenoiseFrame_0
{
     size_0 : vec4<u32>,
     clip_to_world_0 : mat4x4<f32>,
     last_world_to_clip_0 : mat4x4<f32>,
     last_clip_to_world_0 : mat4x4<f32>,
     last_2 : vec4<u32>,
};

struct OcclusionFrame_0
{
     view_0 : DenoiseFrame_0,
     sun_0 : vec4<f32>,
     sky_0 : vec4<f32>,
     drawn_0 : vec4<u32>,
};

fn occlusion_noisy_0( frame_0 : OcclusionFrame_0,  share_1 : u32) -> bool
{
    var _S28 : bool;
    if(share_1 == u32(0))
    {
        _S28 = ((frame_0.sun_0.w) > 0.0f);
    }
    else
    {
        _S28 = ((frame_0.sky_0.x) > 0.0f);
    }
    return _S28;
}

fn fullscreen_ndc_to_uv_0( ndc_0 : vec2<f32>) -> vec2<f32>
{
    return vec2<f32>(ndc_0.x * 0.5f + 0.5f, 0.5f - ndc_0.y * 0.5f);
}

fn denoise_place_0( world_to_clip_0 : mat4x4<f32>,  position_1 : vec3<f32>,  size_1 : vec2<f32>) -> vec2<f32>
{
    var clip_0 : vec4<f32> = (((vec4<f32>(position_1, 1.0f)) * (world_to_clip_0)));
    var _S29 : f32 = clip_0.w;
    var _S30 : vec2<f32>;
    if((_S29 > 0.0f))
    {
        _S30 = fullscreen_ndc_to_uv_0(clip_0.xy / vec2<f32>(_S29)) * size_1;
    }
    else
    {
        _S30 = vec2<f32>(-1.0e+06f);
    }
    return _S30;
}

fn occlusion_kept_0( pixel_5 : vec2<i32>,  place_2 : vec2<f32>,  frames_since_change_0 : u32) -> f32
{
    if((frames_since_change_0 < u32(32)))
    {
        return 8.0f;
    }
    var off_0 : vec2<f32> = abs(place_2 - (vec2<f32>(pixel_5) + vec2<f32>(0.5f)));
    var _S31 : f32;
    if(((max(off_0.x, off_0.y)) < 0.0099999997764825821f))
    {
        _S31 = 255.0f;
    }
    else
    {
        _S31 = 64.0f;
    }
    return _S31;
}

fn occlusion_joined_0( found_0 : GreyWall_0,  last_3 : GreyWall_0,  pixel_6 : vec2<i32>,  frame_1 : OcclusionFrame_0,  share_2 : u32) -> DenoiseLight_0
{
    if(!occlusion_noisy_0(frame_1, share_2))
    {
        return GreyWall_light_0(found_0, pixel_6);
    }
    var place_3 : vec2<f32> = denoise_place_0(frame_1.view_0.last_world_to_clip_0, GreyWall_surface_0(found_0, pixel_6).position_0, vec2<f32>(frame_1.view_0.size_0.xy));
    var open_0 : f32 = GreyWall_light_0(found_0, pixel_6).light_0.x;
    var o_6 : DenoiseLight_0 = denoise_begun_0(found_0, pixel_6, vec2<f32>(open_0, open_0 * open_0), last_3, place_3, (frame_1.view_0.last_2.x) != u32(0), occlusion_kept_0(pixel_6, place_3, frame_1.drawn_0.y));
    o_6.samples_0 = round(o_6.samples_0);
    return o_6;
}

struct WallScene_0
{
     plane_0 : vec4<f32>,
};

fn denoise_pack_normal_0( normal_1 : vec3<f32>,  samples_3 : f32) -> u32
{
    var n_1 : vec3<f32> = normal_1 / vec3<f32>(max(abs(normal_1.x) + abs(normal_1.y) + abs(normal_1.z), 9.99999997475242708e-07f));
    var _S32 : vec2<f32> = vec2<f32>(1.0f) - abs(n_1.yx);
    var _S33 : f32;
    if(((n_1.x) < 0.0f))
    {
        _S33 = -1.0f;
    }
    else
    {
        _S33 = 1.0f;
    }
    var _S34 : f32;
    if(((n_1.y) < 0.0f))
    {
        _S34 = -1.0f;
    }
    else
    {
        _S34 = 1.0f;
    }
    var folded_0 : vec2<f32> = _S32 * vec2<f32>(_S33, _S34);
    var _S35 : vec2<f32>;
    if(((n_1.z) < 0.0f))
    {
        _S35 = folded_0;
    }
    else
    {
        _S35 = n_1.xy;
    }
    var _S36 : vec2<f32> = vec2<f32>(2047.0f);
    var _S37 : vec2<u32> = vec2<u32>(round(_S35 * _S36 + _S36));
    return ((((_S37.x) | ((((_S37.y) << (u32(12))))))) | (((u32(min(samples_3, 255.0f)) << (u32(24))))));
}

fn occlusion_pack_0( open_1 : vec2<f32>,  normal_2 : vec3<f32>) -> vec2<u32>
{
    return vec2<u32>(pack2x16float(open_1), denoise_pack_normal_0(normal_2, 0.0f));
}

fn gtao_nearness_0( depth_3 : f32,  infinity_0 : f32) -> f32
{
    return max(depth_3 - infinity_0, 1.00000001168609742e-07f);
}

struct PathRng_0
{
     seed_0 : u32,
     index_0 : u32,
     dimension_0 : u32,
};

fn mix_bits_0( x_0 : u32) -> u32
{
    var state_0 : u32 = x_0 * u32(747796405) + u32(2891336453);
    var word_0 : u32 = ((((state_0 >> ((((state_0 >> (u32(28)))) + u32(4))))) ^ (state_0))) * u32(277803737);
    return (((word_0 >> (u32(22)))) ^ (word_0));
}

fn PathRng_x24init_0( seed_1 : u32,  index_1 : u32,  dimension_1 : u32) -> PathRng_0
{
    var _S38 : PathRng_0;
    _S38.seed_0 = seed_1;
    _S38.index_0 = index_1;
    _S38.dimension_0 = dimension_1;
    return _S38;
}

fn path_rng_seed_0( pixel_index_0 : u32,  stream_0 : u32) -> PathRng_0
{
    return PathRng_x24init_0(mix_bits_0(pixel_index_0), stream_0, u32(0));
}

fn owen_scramble_0( x_1 : u32,  seed_2 : u32) -> u32
{
    var _S39 : u32 = reverseBits(x_1);
    var _S40 : u32 = (((_S39 ^ ((_S39 * u32(1025551850))))) + seed_2) * ((((seed_2 >> (u32(16)))) | (u32(1))));
    var _S41 : u32 = (_S40 ^ ((_S40 * u32(89287766))));
    return reverseBits((_S41 ^ ((_S41 * u32(1403136100)))));
}

fn sobol_second_0( index_2 : u32) -> u32
{
    var x_2 : u32 = reverseBits(index_2);
    var x_3 : u32 = (x_2 ^ (((x_2 << (u32(16))))));
    var x_4 : u32 = (x_3 ^ (((((x_3 & (u32(16711935)))) << (u32(8))))));
    var x_5 : u32 = (x_4 ^ (((((x_4 & (u32(252645135)))) << (u32(4))))));
    var x_6 : u32 = (x_5 ^ (((((x_5 & (u32(858993459)))) << (u32(2))))));
    return (x_6 ^ (((((x_6 & (u32(1431655765)))) << (u32(1))))));
}

fn rng_next_0( rng_0 : ptr<function, PathRng_0>) -> f32
{
    var pair_0 : u32 = mix_bits_0((((*rng_0).seed_0) ^ ((mix_bits_0((((*rng_0).dimension_0) >> (u32(1))))))));
    var index_3 : u32 = owen_scramble_0((*rng_0).index_0, pair_0);
    var second_0 : bool = ((((*rng_0).dimension_0) & (u32(1)))) != u32(0);
    var bits_0 : u32;
    if(second_0)
    {
        bits_0 = sobol_second_0(index_3);
    }
    else
    {
        bits_0 = reverseBits(index_3);
    }
    (*rng_0).dimension_0 = (*rng_0).dimension_0 + u32(1);
    var _S42 : u32;
    if(second_0)
    {
        _S42 = u32(2);
    }
    else
    {
        _S42 = u32(1);
    }
    return f32(owen_scramble_0(bits_0, mix_bits_0((pair_0 ^ (_S42))))) / 4.294967296e+09f;
}

fn rng_next_pair_0( rng_1 : ptr<function, PathRng_0>) -> vec2<f32>
{
    (*rng_1).dimension_0 = (*rng_1).dimension_0 + ((((*rng_1).dimension_0) & (u32(1))));
    var x_7 : f32 = rng_next_0(&((*rng_1)));
    var _S43 : f32 = rng_next_0(&((*rng_1)));
    return vec2<f32>(x_7, _S43);
}

fn unit_disk_point_0( u_0 : vec2<f32>) -> vec2<f32>
{
    var angle_0 : f32 = 6.2831854820251465f * u_0.y;
    return vec2<f32>(sqrt(u_0.x)) * vec2<f32>(cos(angle_0), sin(angle_0));
}

fn orthonormal_basis_0( n_2 : vec3<f32>,  t_0 : ptr<function, vec3<f32>>,  b_1 : ptr<function, vec3<f32>>)
{
    var _S44 : f32 = n_2.z;
    var s_0 : f32;
    if((_S44 >= 0.0f))
    {
        s_0 = 1.0f;
    }
    else
    {
        s_0 = -1.0f;
    }
    var a_1 : f32 = -1.0f / (s_0 + _S44);
    var _S45 : f32 = n_2.x;
    var _S46 : f32 = n_2.y;
    var c_0 : f32 = _S45 * _S46 * a_1;
    (*t_0) = vec3<f32>(1.0f + s_0 * _S45 * _S45 * a_1, s_0 * c_0, - s_0 * _S45);
    (*b_1) = vec3<f32>(c_0, s_0 + _S46 * _S46 * a_1, - _S46);
    return;
}

fn sun_disk_direction_0( l_0 : vec3<f32>,  tan_radius_0 : f32,  at_1 : vec2<f32>) -> vec3<f32>
{
    var t_1 : vec3<f32>;
    var b_2 : vec3<f32>;
    orthonormal_basis_0(l_0, &(t_1), &(b_2));
    return normalize(l_0 + (t_1 * vec3<f32>(at_1.x) + b_2 * vec3<f32>(at_1.y)) * vec3<f32>(tan_radius_0));
}

fn WallScene_nearest_0( this_5 : WallScene_0,  origin_0 : vec3<f32>,  direction_0 : vec3<f32>,  reach_0 : f32) -> f32
{
    var _S47 : vec3<f32> = this_5.plane_0.xyz;
    var towards_0 : f32 = dot(_S47, direction_0);
    if((towards_0 >= 0.0f))
    {
        return reach_0;
    }
    var along_0 : f32 = (this_5.plane_0.w - dot(_S47, origin_0)) / towards_0;
    var _S48 : bool;
    if((along_0 > 0.0f))
    {
        _S48 = (along_0 < reach_0);
    }
    else
    {
        _S48 = false;
    }
    var _S49 : f32;
    if(_S48)
    {
        _S49 = along_0;
    }
    else
    {
        _S49 = reach_0;
    }
    return _S49;
}

fn WallScene_blocked_0( this_6 : WallScene_0,  origin_1 : vec3<f32>,  direction_1 : vec3<f32>,  reach_1 : f32) -> bool
{
    return ((WallScene_nearest_0(this_6, origin_1, direction_1, reach_1)) < reach_1);
}

fn cosine_direction_0( n_3 : vec3<f32>,  u_1 : vec2<f32>) -> vec3<f32>
{
    var theta_0 : f32 = 6.2831854820251465f * u_1.x;
    var z_0 : f32 = 2.0f * u_1.y - 1.0f;
    var r_0 : f32 = sqrt(max(1.0f - z_0 * z_0, 0.0f));
    var direction_2 : vec3<f32> = n_3 + vec3<f32>(r_0 * cos(theta_0), r_0 * sin(theta_0), z_0);
    var _S50 : vec3<f32>;
    if(((dot(direction_2, direction_2)) < 9.99999993922529029e-09f))
    {
        _S50 = n_3;
    }
    else
    {
        _S50 = direction_2;
    }
    return _S50;
}

fn gtao_falloff_0( distance_2 : f32,  radius_0 : f32) -> f32
{
    return saturate((radius_0 - distance_2) / (radius_0 * 0.61500000953674316f));
}

fn occlusion_sample_0( scene_0 : WallScene_0,  origin_2 : vec3<f32>,  normal_3 : vec3<f32>,  frame_2 : OcclusionFrame_0,  pixel_index_1 : u32,  index_4 : u32) -> vec2<f32>
{
    var rng_2 : PathRng_0 = path_rng_seed_0(pixel_index_1, index_4);
    var at_sun_0 : vec2<f32> = rng_next_pair_0(&(rng_2));
    var at_sky_0 : vec2<f32> = rng_next_pair_0(&(rng_2));
    var open_2 : vec2<f32> = vec2<f32>(1.0f);
    var _S51 : f32 = frame_2.sun_0.w;
    if((_S51 >= 0.0f))
    {
        var l_1 : vec3<f32> = sun_disk_direction_0(frame_2.sun_0.xyz, _S51, unit_disk_point_0(at_sun_0));
        var lit_0 : bool = ((dot(normal_3, l_1)) > 0.0f);
        var lit_1 : bool;
        if(lit_0)
        {
            lit_1 = !WallScene_blocked_0(scene_0, origin_2, l_1, 10000.0f);
        }
        else
        {
            lit_1 = lit_0;
        }
        var _S52 : f32;
        if(lit_1)
        {
            _S52 = 1.0f;
        }
        else
        {
            _S52 = 0.0f;
        }
        open_2[i32(0)] = _S52;
    }
    var _S53 : f32 = frame_2.sky_0.x;
    if((_S53 > 0.0f))
    {
        open_2[i32(1)] = 1.0f - gtao_falloff_0(WallScene_nearest_0(scene_0, origin_2, normalize(cosine_direction_0(normal_3, at_sky_0)), _S53), _S53);
    }
    return open_2;
}

fn occlusion_found_0( scene_1 : WallScene_0,  depths_0 : SeenDepth_0,  frame_3 : OcclusionFrame_0,  eye_2 : vec3<f32>,  pixel_7 : vec2<i32>) -> vec2<u32>
{
    var depth_4 : f32 = SeenDepth_depth_0(depths_0, pixel_7);
    if((depth_4 <= 0.0f))
    {
        return occlusion_pack_0(vec2<f32>(1.0f), vec3<f32>(0.0f, 0.0f, 1.0f));
    }
    var p_1 : vec3<f32> = SeenDepth_position_0(depths_0, pixel_7, depth_4);
    var n_4 : vec3<f32> = gtao_normal_0(depths_0, pixel_7, depth_4, gtao_nearness_0(depth_4, frame_3.sky_0.y), p_1, eye_2);
    var _S54 : vec3<f32> = p_1 + n_4 * vec3<f32>((9.9999997473787516e-05f + 0.00019999999494757503f * length(p_1 - eye_2)));
    var _S55 : u32 = u32(pixel_7.y) * frame_3.view_0.size_0.x + u32(pixel_7.x);
    var _S56 : u32 = max(frame_3.view_0.size_0.z, u32(1));
    var _S57 : vec2<f32> = vec2<f32>(0.0f);
    var i_2 : u32 = u32(0);
    var open_3 : vec2<f32> = _S57;
    loop
    {
        if((i_2 < _S56))
        {
        }
        else
        {
            break;
        }
        var open_4 : vec2<f32> = open_3 + occlusion_sample_0(scene_1, _S54, n_4, frame_3, _S55, frame_3.drawn_0.x + i_2);
        i_2 = i_2 + u32(1);
        open_3 = open_4;
    }
    return occlusion_pack_0(open_3 / vec2<f32>(f32(_S56)), n_4);
}

struct VectorInputs_0
{
     at_2 : u32,
};

fn vector_inputs_0( case_index_0 : u32) -> VectorInputs_0
{
    var inputs_0 : VectorInputs_0;
    inputs_0.at_2 = u32(2) + case_index_0 * vectorInputs_0[i32(0)];
    return inputs_0;
}

fn VectorInputs_u32_0( this_7 : ptr<function, VectorInputs_0>) -> u32
{
    var word_1 : u32 = vectorInputs_0[(*this_7).at_2];
    (*this_7).at_2 = (*this_7).at_2 + u32(1);
    return word_1;
}

fn VectorInputs_i32_0( this_8 : ptr<function, VectorInputs_0>) -> i32
{
    var _S58 : u32 = VectorInputs_u32_0(&((*this_8)));
    return (bitcast<i32>((_S58)));
}

fn VectorInputs_f32_0( this_9 : ptr<function, VectorInputs_0>) -> f32
{
    var _S59 : u32 = VectorInputs_u32_0(&((*this_9)));
    return (bitcast<f32>((_S59)));
}

fn VectorInputs_f32x3_0( this_10 : ptr<function, VectorInputs_0>) -> vec3<f32>
{
    var x_8 : f32 = VectorInputs_f32_0(&((*this_10)));
    var y_0 : f32 = VectorInputs_f32_0(&((*this_10)));
    var z_1 : f32 = VectorInputs_f32_0(&((*this_10)));
    return vec3<f32>(x_8, y_0, z_1);
}

fn VectorInputs_f32x4_0( this_11 : ptr<function, VectorInputs_0>) -> vec4<f32>
{
    var xyz_0 : vec3<f32> = VectorInputs_f32x3_0(&((*this_11)));
    var w_0 : f32 = VectorInputs_f32_0(&((*this_11)));
    return vec4<f32>(xyz_0, w_0);
}

fn VectorInputs_f32x2_0( this_12 : ptr<function, VectorInputs_0>) -> vec2<f32>
{
    var x_9 : f32 = VectorInputs_f32_0(&((*this_12)));
    var y_1 : f32 = VectorInputs_f32_0(&((*this_12)));
    return vec2<f32>(x_9, y_1);
}

fn fullscreen_ndc_uv_y_sign_0() -> f32
{
    return -1.0f;
}

struct VectorOutputs_0
{
     at_3 : u32,
};

fn vector_outputs_0( case_index_1 : u32) -> VectorOutputs_0
{
    var outputs_0 : VectorOutputs_0;
    outputs_0.at_3 = case_index_1 * vectorInputs_0[i32(1)];
    return outputs_0;
}

fn VectorOutputs_put_0( this_13 : ptr<function, VectorOutputs_0>,  word_2 : u32)
{
    vectorOutputs_0[(*this_13).at_3] = word_2;
    (*this_13).at_3 = (*this_13).at_3 + u32(1);
    return;
}

fn VectorOutputs_put_1( this_14 : ptr<function, VectorOutputs_0>,  value_0 : f32)
{
    VectorOutputs_put_0(&((*this_14)), (bitcast<u32>((value_0))));
    return;
}

fn VectorOutputs_put_2( this_15 : ptr<function, VectorOutputs_0>,  value_1 : vec2<f32>)
{
    VectorOutputs_put_1(&((*this_15)), value_1.x);
    VectorOutputs_put_1(&((*this_15)), value_1.y);
    return;
}

fn occlusion_unpack_0( word_3 : u32,  share_3 : u32) -> f32
{
    var open_5 : vec2<f32> = unpack2x16float(word_3);
    var _S60 : f32;
    if(share_3 == u32(0))
    {
        _S60 = open_5.x;
    }
    else
    {
        _S60 = open_5.y;
    }
    return _S60;
}

fn denoise_unpack_normal_0( word_4 : u32) -> vec4<f32>
{
    var at_4 : vec2<f32> = vec2<f32>(f32((word_4 & (u32(4095)))), f32((((word_4 >> (u32(12)))) & (u32(4095))))) / vec2<f32>(2047.0f) - vec2<f32>(1.0f);
    var _S61 : vec3<f32> = vec3<f32>(at_4, 1.0f - abs(at_4.x) - abs(at_4.y));
    var n_5 : vec3<f32> = _S61;
    var _S62 : f32 = max(- _S61.z, 0.0f);
    var _S63 : vec2<f32> = _S61.xy;
    var _S64 : f32;
    if(((_S61.x) < 0.0f))
    {
        _S64 = _S62;
    }
    else
    {
        _S64 = - _S62;
    }
    var _S65 : f32;
    if(((n_5.y) < 0.0f))
    {
        _S65 = _S62;
    }
    else
    {
        _S65 = - _S62;
    }
    var _S66 : vec2<f32> = _S63 + vec2<f32>(_S64, _S65);
    n_5.x = _S66.x;
    n_5.y = _S66.y;
    return vec4<f32>(normalize(n_5), f32((word_4 >> (u32(24)))));
}

fn VectorOutputs_put_3( this_16 : ptr<function, VectorOutputs_0>,  value_2 : vec3<f32>)
{
    VectorOutputs_put_1(&((*this_16)), value_2.x);
    VectorOutputs_put_1(&((*this_16)), value_2.y);
    VectorOutputs_put_1(&((*this_16)), value_2.z);
    return;
}

fn occlusion_pack_share_0( share_4 : DenoiseLight_0) -> u32
{
    return pack2x16float(vec2<f32>(share_4.light_0.x, sqrt(share_4.variance_0)));
}

fn occlusion_unpack_share_0( word_5 : u32,  samples_4 : f32) -> DenoiseLight_0
{
    var held_0 : vec2<f32> = unpack2x16float(word_5);
    var o_7 : DenoiseLight_0;
    o_7.light_0 = vec3<f32>(held_0.x);
    var _S67 : f32 = held_0.y;
    o_7.variance_0 = _S67 * _S67;
    o_7.samples_0 = samples_4;
    return o_7;
}

fn put_share_0( outputs_1 : ptr<function, VectorOutputs_0>,  share_5 : DenoiseLight_0)
{
    VectorOutputs_put_3(&((*outputs_1)), vec3<f32>(share_5.light_0.x, share_5.variance_0, share_5.samples_0));
    return;
}

@compute
@workgroup_size(1, 1, 1)
fn traced_occlusion_test_main(@builtin(global_invocation_id) tid_0 : vec3<u32>)
{
    var _S68 : u32 = tid_0.x;
    var inputs_1 : VectorInputs_0 = vector_inputs_0(_S68);
    var pixel_8 : vec2<i32>;
    var _S69 : i32 = VectorInputs_i32_0(&(inputs_1));
    pixel_8[i32(0)] = _S69;
    var _S70 : i32 = VectorInputs_i32_0(&(inputs_1));
    pixel_8[i32(1)] = _S70;
    var frame_4 : OcclusionFrame_0;
    const _S71 : vec2<u32> = vec2<u32>(u32(16), u32(12));
    var _S72 : u32 = VectorInputs_u32_0(&(inputs_1));
    frame_4.view_0.size_0 = vec4<u32>(_S71, _S72, u32(0));
    var first_0 : u32 = VectorInputs_u32_0(&(inputs_1));
    var _S73 : u32 = VectorInputs_u32_0(&(inputs_1));
    frame_4.drawn_0 = vec4<u32>(first_0, _S73, u32(0), u32(0));
    var _S74 : u32 = VectorInputs_u32_0(&(inputs_1));
    frame_4.view_0.last_2 = vec4<u32>(_S74, u32(0), u32(0), u32(0));
    var _S75 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_1));
    frame_4.sun_0 = _S75;
    var reach_2 : f32 = VectorInputs_f32_0(&(inputs_1));
    var _S76 : f32 = VectorInputs_f32_0(&(inputs_1));
    frame_4.sky_0 = vec4<f32>(reach_2, _S76, 0.0f, 0.0f);
    var seen_0 : SeenDepth_0;
    var _S77 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    seen_0.eye_0 = _S77;
    var _S78 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    seen_0.flat_0 = _S78;
    var _S79 : i32 = VectorInputs_i32_0(&(inputs_1));
    seen_0.edge_0 = _S79;
    var _S80 : f32 = VectorInputs_f32_0(&(inputs_1));
    seen_0.behind_0 = _S80;
    var scene_2 : WallScene_0;
    var _S81 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_1));
    scene_2.plane_0 = _S81;
    var origin_3 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var normal_4 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var pixel_index_2 : u32 = VectorInputs_u32_0(&(inputs_1));
    var word_6 : u32 = VectorInputs_u32_0(&(inputs_1));
    var now_3 : GreyWall_0;
    var _S82 : f32 = VectorInputs_f32_0(&(inputs_1));
    now_3.light_there_0 = _S82;
    var _S83 : f32 = VectorInputs_f32_0(&(inputs_1));
    now_3.variance_1 = _S83;
    var _S84 : f32 = VectorInputs_f32_0(&(inputs_1));
    now_3.samples_1 = _S84;
    var _S85 : f32 = VectorInputs_f32_0(&(inputs_1));
    now_3.ripple_0 = _S85;
    var _S86 : f32 = VectorInputs_f32_0(&(inputs_1));
    now_3.distance_0 = _S86;
    var last_4 : GreyWall_0 = now_3;
    var _S87 : f32 = VectorInputs_f32_0(&(inputs_1));
    last_4.light_there_0 = _S87;
    var _S88 : f32 = VectorInputs_f32_0(&(inputs_1));
    last_4.variance_1 = _S88;
    var _S89 : f32 = VectorInputs_f32_0(&(inputs_1));
    last_4.samples_1 = _S89;
    var place_4 : vec2<f32> = VectorInputs_f32x2_0(&(inputs_1));
    var clip_x_0 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_1));
    var _S90 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_1));
    var _S91 : mat4x4<f32> = mat4x4<f32>(clip_x_0, _S90 * vec4<f32>(- fullscreen_ndc_uv_y_sign_0()), vec4<f32>(0.0f, 0.0f, 0.0f, 0.5f), vec4<f32>(0.0f, 0.0f, 0.0f, 1.0f));
    frame_4.view_0.last_world_to_clip_0 = _S91;
    frame_4.view_0.clip_to_world_0 = _S91;
    frame_4.view_0.last_clip_to_world_0 = _S91;
    var outputs_2 : VectorOutputs_0 = vector_outputs_0(_S68);
    var _S92 : u32;
    if(occlusion_noisy_0(frame_4, u32(0)))
    {
        _S92 = u32(1);
    }
    else
    {
        _S92 = u32(0);
    }
    VectorOutputs_put_0(&(outputs_2), _S92);
    if(occlusion_noisy_0(frame_4, u32(1)))
    {
        _S92 = u32(1);
    }
    else
    {
        _S92 = u32(0);
    }
    VectorOutputs_put_0(&(outputs_2), _S92);
    VectorOutputs_put_2(&(outputs_2), occlusion_sample_0(scene_2, origin_3, normal_4, frame_4, pixel_index_2, first_0));
    var packed_0 : vec2<u32> = occlusion_pack_0(vec2<f32>(now_3.light_there_0, last_4.light_there_0), normal_4);
    var _S93 : u32 = packed_0.x;
    VectorOutputs_put_2(&(outputs_2), vec2<f32>(occlusion_unpack_0(_S93, u32(0)), occlusion_unpack_0(_S93, u32(1))));
    VectorOutputs_put_3(&(outputs_2), denoise_unpack_normal_0(packed_0.y).xyz);
    VectorOutputs_put_2(&(outputs_2), vec2<f32>(occlusion_unpack_0(word_6, u32(0)), occlusion_unpack_0(word_6, u32(1))));
    var found_1 : vec2<u32> = occlusion_found_0(scene_2, seen_0, frame_4, seen_0.eye_0, pixel_8);
    var _S94 : u32 = found_1.x;
    VectorOutputs_put_2(&(outputs_2), vec2<f32>(occlusion_unpack_0(_S94, u32(0)), occlusion_unpack_0(_S94, u32(1))));
    VectorOutputs_put_3(&(outputs_2), denoise_unpack_normal_0(found_1.y).xyz);
    var share_6 : DenoiseLight_0;
    share_6.light_0 = vec3<f32>(last_4.light_there_0);
    share_6.variance_0 = last_4.variance_1;
    share_6.samples_0 = last_4.samples_1;
    var held_1 : DenoiseLight_0 = occlusion_unpack_share_0(occlusion_pack_share_0(share_6), last_4.samples_1);
    VectorOutputs_put_2(&(outputs_2), vec2<f32>(held_1.light_0.x, held_1.variance_0));
    put_share_0(&(outputs_2), occlusion_unpack_share_0(word_6, now_3.samples_1));
    VectorOutputs_put_1(&(outputs_2), occlusion_kept_0(pixel_8, place_4, frame_4.drawn_0.y));
    put_share_0(&(outputs_2), occlusion_joined_0(now_3, last_4, pixel_8, frame_4, u32(0)));
    put_share_0(&(outputs_2), occlusion_joined_0(now_3, last_4, pixel_8, frame_4, u32(1)));
    return;
}

