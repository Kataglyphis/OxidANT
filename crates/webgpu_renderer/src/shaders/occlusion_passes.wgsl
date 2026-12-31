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
@binding(2) @group(0) var<storage, read> occlusionFound_0 : array<vec2<u32>>;

@binding(6) @group(0) var<storage, read_write> occlusionTo_0 : array<vec2<u32>>;

@binding(4) @group(0) var<storage, read_write> occlusionNext_0 : array<vec4<u32>>;

@binding(1) @group(0) var occlusionDepth_0 : texture_depth_2d;

@binding(5) @group(0) var<storage, read> occlusionFrom_0 : array<vec2<u32>>;

@binding(3) @group(0) var<storage, read> occlusionLast_0 : array<vec4<u32>>;

struct FilterTexels_0
{
     share_0 : u32,
};

fn picture_size_0() -> vec2<i32>
{
    return vec2<i32>(occlusionFrame_0.view_0.size_0.xy);
}

fn FilterTexels_size_0( this_0 : FilterTexels_0) -> vec2<i32>
{
    return picture_size_0();
}

struct DenoiseLight_0
{
     light_0 : vec3<f32>,
     variance_0 : f32,
     samples_0 : f32,
};

fn texel_index_0( pixel_0 : vec2<i32>) -> u32
{
    return u32(pixel_0.y) * occlusionFrame_0.view_0.size_0.x + u32(pixel_0.x);
}

fn occlusion_unpack_share_0( word_0 : u32,  samples_1 : f32) -> DenoiseLight_0
{
    var held_0 : vec2<f32> = unpack2x16float(word_0);
    var o_0 : DenoiseLight_0;
    o_0.light_0 = vec3<f32>(held_0.x);
    var _S1 : f32 = held_0.y;
    o_0.variance_0 = _S1 * _S1;
    o_0.samples_0 = samples_1;
    return o_0;
}

fn FilterTexels_light_0( this_1 : FilterTexels_0,  pixel_1 : vec2<i32>) -> DenoiseLight_0
{
    var words_0 : vec2<u32> = occlusionFrom_0[texel_index_0(pixel_1)];
    var _S2 : u32;
    if((this_1.share_0) == u32(0))
    {
        _S2 = words_0.x;
    }
    else
    {
        _S2 = words_0.y;
    }
    return occlusion_unpack_share_0(_S2, 0.0f);
}

fn denoise_steadied_0( texels_0 : FilterTexels_0,  pixel_2 : vec2<i32>) -> f32
{
    var i_0 : i32 = i32(0);
    var sum_0 : f32 = 0.0f;
    var total_0 : f32 = 0.0f;
    loop
    {
        if((i_0 < i32(9)))
        {
        }
        else
        {
            break;
        }
        var step_0 : vec2<i32> = vec2<i32>(i_0 % i32(3), i_0 / i32(3)) - vec2<i32>(i32(1));
        var tap_0 : vec2<i32> = pixel_2 + step_0;
        var _S3 : bool;
        if((any(((tap_0 < vec2<i32>(i32(0)))))))
        {
            _S3 = true;
        }
        else
        {
            _S3 = (any(((tap_0 >= (FilterTexels_size_0(texels_0))))));
        }
        if(_S3)
        {
            i_0 = i_0 + i32(1);
            continue;
        }
        var _S4 : f32;
        if((step_0.x) == i32(0))
        {
            _S4 = 2.0f;
        }
        else
        {
            _S4 = 1.0f;
        }
        var _S5 : f32;
        if((step_0.y) == i32(0))
        {
            _S5 = 2.0f;
        }
        else
        {
            _S5 = 1.0f;
        }
        var weight_0 : f32 = _S4 * _S5;
        var total_1 : f32 = total_0 + weight_0;
        sum_0 = sum_0 + FilterTexels_light_0(texels_0, tap_0).variance_0 * weight_0;
        total_0 = total_1;
        i_0 = i_0 + i32(1);
    }
    return sum_0 / total_0;
}

struct LastTexels_0
{
     share_1 : u32,
};

struct DenoiseSurface_0
{
     position_0 : vec3<f32>,
     normal_0 : vec3<f32>,
     distance_0 : f32,
     hit_0 : bool,
     whole_0 : f32,
};

fn denoise_dark_0() -> DenoiseLight_0
{
    var o_1 : DenoiseLight_0;
    o_1.light_0 = vec3<f32>(0.0f);
    o_1.variance_0 = 0.0f;
    o_1.samples_0 = 0.0f;
    return o_1;
}

fn LastTexels_size_0( this_2 : LastTexels_0) -> vec2<i32>
{
    return picture_size_0();
}

fn fullscreen_uv_to_ndc_0( uv_0 : vec2<f32>) -> vec2<f32>
{
    return vec2<f32>(uv_0.x * 2.0f - 1.0f, 1.0f - uv_0.y * 2.0f);
}

fn denoise_unpack_normal_0( word_1 : u32) -> vec4<f32>
{
    var at_0 : vec2<f32> = vec2<f32>(f32((word_1 & (u32(4095)))), f32((((word_1 >> (u32(12)))) & (u32(4095))))) / vec2<f32>(2047.0f) - vec2<f32>(1.0f);
    var _S6 : vec3<f32> = vec3<f32>(at_0, 1.0f - abs(at_0.x) - abs(at_0.y));
    var n_0 : vec3<f32> = _S6;
    var _S7 : f32 = max(- _S6.z, 0.0f);
    var _S8 : vec2<f32> = _S6.xy;
    var _S9 : f32;
    if(((_S6.x) < 0.0f))
    {
        _S9 = _S7;
    }
    else
    {
        _S9 = - _S7;
    }
    var _S10 : f32;
    if(((n_0.y) < 0.0f))
    {
        _S10 = _S7;
    }
    else
    {
        _S10 = - _S7;
    }
    var _S11 : vec2<f32> = _S8 + vec2<f32>(_S9, _S10);
    n_0.x = _S11.x;
    n_0.y = _S11.y;
    return vec4<f32>(normalize(n_0), f32((word_1 >> (u32(24)))));
}

fn denoise_surface_0( clip_to_world_1 : mat4x4<f32>,  ndc_0 : vec2<f32>,  depth_0 : f32,  normal_1 : vec3<f32>) -> DenoiseSurface_0
{
    var at_1 : vec4<f32> = (((vec4<f32>(ndc_0, depth_0, 1.0f)) * (clip_to_world_1)));
    var o_2 : DenoiseSurface_0;
    var _S12 : f32 = at_1.w;
    o_2.position_0 = at_1.xyz / vec3<f32>(_S12);
    o_2.normal_0 = normal_1;
    o_2.distance_0 = 1.0f / _S12;
    o_2.hit_0 = depth_0 != 0.0f;
    o_2.whole_0 = 1.0f;
    return o_2;
}

fn seen_surface_0( clip_to_world_2 : mat4x4<f32>,  pixel_3 : vec2<i32>,  depth_1 : f32,  normal_2 : u32) -> DenoiseSurface_0
{
    return denoise_surface_0(clip_to_world_2, fullscreen_uv_to_ndc_0((vec2<f32>(pixel_3) + vec2<f32>(0.5f)) / vec2<f32>(occlusionFrame_0.view_0.size_0.xy)), depth_1, denoise_unpack_normal_0(normal_2).xyz);
}

fn LastTexels_surface_0( this_3 : LastTexels_0,  pixel_4 : vec2<i32>) -> DenoiseSurface_0
{
    var words_1 : vec4<u32> = occlusionLast_0[texel_index_0(pixel_4)];
    return seen_surface_0(mat4x4<f32>(occlusionFrame_0.view_0.last_clip_to_world_0.data_0[i32(0)][i32(0)], occlusionFrame_0.view_0.last_clip_to_world_0.data_0[i32(1)][i32(0)], occlusionFrame_0.view_0.last_clip_to_world_0.data_0[i32(2)][i32(0)], occlusionFrame_0.view_0.last_clip_to_world_0.data_0[i32(3)][i32(0)], occlusionFrame_0.view_0.last_clip_to_world_0.data_0[i32(0)][i32(1)], occlusionFrame_0.view_0.last_clip_to_world_0.data_0[i32(1)][i32(1)], occlusionFrame_0.view_0.last_clip_to_world_0.data_0[i32(2)][i32(1)], occlusionFrame_0.view_0.last_clip_to_world_0.data_0[i32(3)][i32(1)], occlusionFrame_0.view_0.last_clip_to_world_0.data_0[i32(0)][i32(2)], occlusionFrame_0.view_0.last_clip_to_world_0.data_0[i32(1)][i32(2)], occlusionFrame_0.view_0.last_clip_to_world_0.data_0[i32(2)][i32(2)], occlusionFrame_0.view_0.last_clip_to_world_0.data_0[i32(3)][i32(2)], occlusionFrame_0.view_0.last_clip_to_world_0.data_0[i32(0)][i32(3)], occlusionFrame_0.view_0.last_clip_to_world_0.data_0[i32(1)][i32(3)], occlusionFrame_0.view_0.last_clip_to_world_0.data_0[i32(2)][i32(3)], occlusionFrame_0.view_0.last_clip_to_world_0.data_0[i32(3)][i32(3)]), pixel_4, (bitcast<f32>((words_1.w))), words_1.z);
}

fn denoise_same_surface_0( a_0 : DenoiseSurface_0,  b_0 : DenoiseSurface_0) -> f32
{
    var _S13 : bool;
    if(!a_0.hit_0)
    {
        _S13 = true;
    }
    else
    {
        _S13 = !b_0.hit_0;
    }
    if(_S13)
    {
        return 0.0f;
    }
    return pow(saturate(dot(a_0.normal_0, b_0.normal_0)), 64.0f) * exp(- (abs(dot(a_0.normal_0, b_0.position_0 - a_0.position_0)) / (0.0099999997764825821f * a_0.distance_0)));
}

fn LastTexels_light_0( this_4 : LastTexels_0,  pixel_5 : vec2<i32>) -> DenoiseLight_0
{
    var words_2 : vec4<u32> = occlusionLast_0[texel_index_0(pixel_5)];
    var _S14 : u32;
    if((this_4.share_1) == u32(0))
    {
        _S14 = words_2.x;
    }
    else
    {
        _S14 = words_2.y;
    }
    return occlusion_unpack_share_0(_S14, denoise_unpack_normal_0(words_2.z).w);
}

fn denoise_before_0( last_1 : LastTexels_0,  place_0 : vec2<f32>,  now_0 : DenoiseSurface_0) -> DenoiseLight_0
{
    var _S15 : DenoiseLight_0 = denoise_dark_0();
    var o_3 : DenoiseLight_0 = _S15;
    var at_2 : vec2<f32> = place_0 - vec2<f32>(0.5f);
    var _S16 : vec2<f32> = floor(at_2);
    var _S17 : vec2<i32> = vec2<i32>(_S16);
    var _S18 : vec2<f32> = at_2 - _S16;
    var i_1 : i32 = i32(0);
    var total_2 : f32 = 0.0f;
    loop
    {
        if((i_1 < i32(4)))
        {
        }
        else
        {
            break;
        }
        var _S19 : i32 = (i_1 & (i32(1)));
        var _S20 : i32 = (i_1 >> (u32(1)));
        var pixel_6 : vec2<i32> = _S17 + vec2<i32>(_S19, _S20);
        var _S21 : bool;
        if((any(((pixel_6 < vec2<i32>(i32(0)))))))
        {
            _S21 = true;
        }
        else
        {
            _S21 = (any(((pixel_6 >= (LastTexels_size_0(last_1))))));
        }
        if(_S21)
        {
            i_1 = i_1 + i32(1);
            continue;
        }
        var _S22 : f32;
        if(_S19 == i32(1))
        {
            _S22 = _S18.x;
        }
        else
        {
            _S22 = 1.0f - _S18.x;
        }
        var _S23 : f32;
        if(_S20 == i32(1))
        {
            _S23 = _S18.y;
        }
        else
        {
            _S23 = 1.0f - _S18.y;
        }
        var weight_1 : f32 = _S22 * _S23 * denoise_same_surface_0(now_0, LastTexels_surface_0(last_1, pixel_6));
        var tap_1 : DenoiseLight_0 = LastTexels_light_0(last_1, pixel_6);
        o_3.light_0 = o_3.light_0 + tap_1.light_0 * vec3<f32>(weight_1);
        o_3.variance_0 = o_3.variance_0 + tap_1.variance_0 * weight_1;
        o_3.samples_0 = o_3.samples_0 + tap_1.samples_0 * weight_1;
        total_2 = total_2 + weight_1;
        i_1 = i_1 + i32(1);
    }
    if((total_2 < 0.10000000149011612f))
    {
        return _S15;
    }
    o_3.light_0 = o_3.light_0 / vec3<f32>(total_2);
    o_3.variance_0 = o_3.variance_0 / total_2;
    return o_3;
}

struct FoundTexels_0
{
     share_2 : u32,
};

fn drawn_surface_0( pixel_7 : vec2<i32>) -> DenoiseSurface_0
{
    var _S24 : vec3<i32> = vec3<i32>(pixel_7, i32(0));
    return seen_surface_0(mat4x4<f32>(occlusionFrame_0.view_0.clip_to_world_0.data_0[i32(0)][i32(0)], occlusionFrame_0.view_0.clip_to_world_0.data_0[i32(1)][i32(0)], occlusionFrame_0.view_0.clip_to_world_0.data_0[i32(2)][i32(0)], occlusionFrame_0.view_0.clip_to_world_0.data_0[i32(3)][i32(0)], occlusionFrame_0.view_0.clip_to_world_0.data_0[i32(0)][i32(1)], occlusionFrame_0.view_0.clip_to_world_0.data_0[i32(1)][i32(1)], occlusionFrame_0.view_0.clip_to_world_0.data_0[i32(2)][i32(1)], occlusionFrame_0.view_0.clip_to_world_0.data_0[i32(3)][i32(1)], occlusionFrame_0.view_0.clip_to_world_0.data_0[i32(0)][i32(2)], occlusionFrame_0.view_0.clip_to_world_0.data_0[i32(1)][i32(2)], occlusionFrame_0.view_0.clip_to_world_0.data_0[i32(2)][i32(2)], occlusionFrame_0.view_0.clip_to_world_0.data_0[i32(3)][i32(2)], occlusionFrame_0.view_0.clip_to_world_0.data_0[i32(0)][i32(3)], occlusionFrame_0.view_0.clip_to_world_0.data_0[i32(1)][i32(3)], occlusionFrame_0.view_0.clip_to_world_0.data_0[i32(2)][i32(3)], occlusionFrame_0.view_0.clip_to_world_0.data_0[i32(3)][i32(3)]), pixel_7, (textureLoad((occlusionDepth_0), ((_S24)).xy, ((_S24)).z)), occlusionFound_0[texel_index_0(pixel_7)].y);
}

fn FoundTexels_surface_0( this_5 : FoundTexels_0,  pixel_8 : vec2<i32>) -> DenoiseSurface_0
{
    return drawn_surface_0(pixel_8);
}

fn FoundTexels_size_0( this_6 : FoundTexels_0) -> vec2<i32>
{
    return picture_size_0();
}

fn occlusion_unpack_0( word_2 : u32,  share_3 : u32) -> f32
{
    var open_0 : vec2<f32> = unpack2x16float(word_2);
    var _S25 : f32;
    if(share_3 == u32(0))
    {
        _S25 = open_0.x;
    }
    else
    {
        _S25 = open_0.y;
    }
    return _S25;
}

fn FoundTexels_light_0( this_7 : FoundTexels_0,  pixel_9 : vec2<i32>) -> DenoiseLight_0
{
    var o_4 : DenoiseLight_0;
    o_4.light_0 = vec3<f32>(occlusion_unpack_0(occlusionFound_0[texel_index_0(pixel_9)].x, this_7.share_2));
    o_4.variance_0 = 0.0f;
    o_4.samples_0 = f32(occlusionFrame_0.view_0.size_0.z);
    return o_4;
}

fn denoise_luma_0( light_1 : vec3<f32>) -> f32
{
    return dot(light_1, vec3<f32>(0.2125999927520752f, 0.71520000696182251f, 0.072200000286102295f));
}

fn denoise_spread_0( texels_1 : FoundTexels_0,  pixel_10 : vec2<i32>) -> f32
{
    var _S26 : DenoiseSurface_0 = FoundTexels_surface_0(texels_1, pixel_10);
    var _S27 : vec2<f32> = vec2<f32>(0.0f);
    var i_2 : i32 = i32(0);
    var moments_0 : vec2<f32> = _S27;
    var total_3 : f32 = 0.0f;
    loop
    {
        if((i_2 < i32(25)))
        {
        }
        else
        {
            break;
        }
        var tap_2 : vec2<i32> = pixel_10 + vec2<i32>(i_2 % i32(5), i_2 / i32(5)) - vec2<i32>(i32(2));
        var _S28 : bool;
        if((any(((tap_2 < vec2<i32>(i32(0)))))))
        {
            _S28 = true;
        }
        else
        {
            _S28 = (any(((tap_2 >= (FoundTexels_size_0(texels_1))))));
        }
        if(_S28)
        {
            i_2 = i_2 + i32(1);
            continue;
        }
        var there_0 : DenoiseSurface_0 = FoundTexels_surface_0(texels_1, tap_2);
        var weight_2 : f32 = denoise_same_surface_0(_S26, there_0) * there_0.whole_0;
        var luma_0 : f32 = denoise_luma_0(FoundTexels_light_0(texels_1, tap_2).light_0);
        var total_4 : f32 = total_3 + weight_2;
        moments_0 = moments_0 + vec2<f32>(luma_0, luma_0 * luma_0) * vec2<f32>(weight_2);
        total_3 = total_4;
        i_2 = i_2 + i32(1);
    }
    var moments_1 : vec2<f32> = moments_0 / vec2<f32>(max(total_3, 1.0f));
    var _S29 : f32 = moments_1.x;
    return max(moments_1.y - _S29 * _S29, 0.0f);
}

fn denoise_mean_variance_0( moments_2 : vec2<f32>,  samples_2 : f32) -> f32
{
    var _S30 : f32 = moments_2.x;
    return max(moments_2.y - _S30 * _S30, 0.0f) / max(samples_2, 1.0f);
}

fn denoise_joined_0( now_1 : DenoiseLight_0,  before_0 : DenoiseLight_0,  most_0 : f32) -> DenoiseLight_0
{
    var _S31 : f32 = now_1.samples_0 + min(before_0.samples_0, most_0) * saturate(1.0f - now_1.samples_0 / 512.0f);
    var share_4 : f32 = now_1.samples_0 / max(_S31, 1.0f);
    var o_5 : DenoiseLight_0;
    o_5.light_0 = mix(before_0.light_0, now_1.light_0, vec3<f32>(share_4));
    var _S32 : f32 = 1.0f - share_4;
    o_5.variance_0 = share_4 * share_4 * now_1.variance_0 + _S32 * _S32 * before_0.variance_0;
    o_5.samples_0 = _S31;
    return o_5;
}

fn denoise_begun_0( now_2 : FoundTexels_0,  pixel_11 : vec2<i32>,  moments_3 : vec2<f32>,  last_2 : LastTexels_0,  place_1 : vec2<f32>,  has_last_0 : bool,  most_1 : f32) -> DenoiseLight_0
{
    var o_6 : DenoiseLight_0 = FoundTexels_light_0(now_2, pixel_11);
    var surface_0 : DenoiseSurface_0 = FoundTexels_surface_0(now_2, pixel_11);
    if(!surface_0.hit_0)
    {
        return o_6;
    }
    o_6.variance_0 = denoise_mean_variance_0(moments_3, o_6.samples_0);
    if(((o_6.samples_0) < 16.0f))
    {
        o_6.variance_0 = max(o_6.variance_0, denoise_spread_0(now_2, pixel_11));
    }
    if(!has_last_0)
    {
        return o_6;
    }
    return denoise_joined_0(o_6, denoise_before_0(last_2, place_1, surface_0), most_1);
}

fn FilterTexels_surface_0( this_8 : FilterTexels_0,  pixel_12 : vec2<i32>) -> DenoiseSurface_0
{
    return drawn_surface_0(pixel_12);
}

fn denoise_same_light_0( a_1 : f32,  b_1 : f32,  variance_1 : f32) -> f32
{
    return exp(- abs(a_1 - b_1) / (3.0f * sqrt(variance_1) + 9.9999997473787516e-06f));
}

fn denoise_filtered_0( texels_2 : FilterTexels_0,  pixel_13 : vec2<i32>,  step_1 : i32) -> DenoiseLight_0
{
    var surface_1 : DenoiseSurface_0 = FilterTexels_surface_0(texels_2, pixel_13);
    var centre_0 : DenoiseLight_0 = FilterTexels_light_0(texels_2, pixel_13);
    if(!surface_1.hit_0)
    {
        return centre_0;
    }
    var _S33 : f32 = denoise_steadied_0(texels_2, pixel_13);
    var _S34 : f32 = denoise_luma_0(centre_0.light_0);
    var _S35 : vec3<f32> = vec3<f32>(0.0f);
    var i_3 : i32 = i32(0);
    var light_2 : vec3<f32> = _S35;
    var spread_0 : f32 = 0.0f;
    var total_5 : f32 = 0.0f;
    loop
    {
        if((i_3 < i32(25)))
        {
        }
        else
        {
            break;
        }
        var off_0 : vec2<i32> = vec2<i32>(i_3 % i32(5), i_3 / i32(5)) - vec2<i32>(i32(2));
        var tap_3 : vec2<i32> = pixel_13 + off_0 * vec2<i32>(step_1);
        var _S36 : vec2<i32> = vec2<i32>(i32(0));
        var _S37 : bool;
        if((any(((tap_3 < _S36)))))
        {
            _S37 = true;
        }
        else
        {
            _S37 = (any(((tap_3 >= (FilterTexels_size_0(texels_2))))));
        }
        if(_S37)
        {
            i_3 = i_3 + i32(1);
            continue;
        }
        var there_1 : DenoiseLight_0 = FilterTexels_light_0(texels_2, tap_3);
        var far_0 : vec2<i32> = abs(off_0);
        var _S38 : i32 = far_0.x;
        var _S39 : f32;
        if(_S38 == i32(0))
        {
            _S39 = 6.0f;
        }
        else
        {
            if(_S38 == i32(1))
            {
                _S39 = 4.0f;
            }
            else
            {
                _S39 = 1.0f;
            }
        }
        var _S40 : i32 = far_0.y;
        var _S41 : f32;
        if(_S40 == i32(0))
        {
            _S41 = 6.0f;
        }
        else
        {
            if(_S40 == i32(1))
            {
                _S41 = 4.0f;
            }
            else
            {
                _S41 = 1.0f;
            }
        }
        var weight_3 : f32 = _S39 * _S41;
        var weight_4 : f32;
        if((any((off_0 != _S36))))
        {
            var around_0 : DenoiseSurface_0 = FilterTexels_surface_0(texels_2, tap_3);
            weight_4 = weight_3 * (denoise_same_surface_0(surface_1, around_0) * around_0.whole_0 * denoise_same_light_0(_S34, denoise_luma_0(there_1.light_0), _S33));
        }
        else
        {
            weight_4 = weight_3;
        }
        var spread_1 : f32 = spread_0 + there_1.variance_0 * weight_4 * weight_4;
        var total_6 : f32 = total_5 + weight_4;
        light_2 = light_2 + there_1.light_0 * vec3<f32>(weight_4);
        spread_0 = spread_1;
        total_5 = total_6;
        i_3 = i_3 + i32(1);
    }
    var o_7 : DenoiseLight_0;
    o_7.light_0 = light_2 / vec3<f32>(total_5);
    o_7.variance_0 = spread_0 / (total_5 * total_5);
    o_7.samples_0 = centre_0.samples_0;
    return o_7;
}

struct JoinedTexels_0
{
     share_5 : u32,
};

fn JoinedTexels_light_0( this_9 : JoinedTexels_0,  pixel_14 : vec2<i32>) -> DenoiseLight_0
{
    var words_3 : vec4<u32> = occlusionNext_0[texel_index_0(pixel_14)];
    var _S42 : u32;
    if((this_9.share_5) == u32(0))
    {
        _S42 = words_3.x;
    }
    else
    {
        _S42 = words_3.y;
    }
    return occlusion_unpack_share_0(_S42, denoise_unpack_normal_0(words_3.z).w);
}

fn denoise_settled_0( filtered_0 : FilterTexels_0,  own_0 : JoinedTexels_0,  pixel_15 : vec2<i32>) -> DenoiseLight_0
{
    var o_8 : DenoiseLight_0 = FilterTexels_light_0(filtered_0, pixel_15);
    var surface_2 : DenoiseSurface_0 = FilterTexels_surface_0(filtered_0, pixel_15);
    if(!surface_2.hit_0)
    {
        return o_8;
    }
    var i_4 : i32 = i32(0);
    var apart_0 : f32 = 0.0f;
    var noise_0 : f32 = 0.0f;
    loop
    {
        if((i_4 < i32(9)))
        {
        }
        else
        {
            break;
        }
        var tap_4 : vec2<i32> = pixel_15 + vec2<i32>(i_4 % i32(3), i_4 / i32(3)) - vec2<i32>(i32(1));
        var _S43 : bool;
        if((any(((tap_4 < vec2<i32>(i32(0)))))))
        {
            _S43 = true;
        }
        else
        {
            _S43 = (any(((tap_4 >= (FilterTexels_size_0(filtered_0))))));
        }
        if(_S43)
        {
            i_4 = i_4 + i32(1);
            continue;
        }
        var around_1 : DenoiseSurface_0 = FilterTexels_surface_0(filtered_0, tap_4);
        var weight_5 : f32 = denoise_same_surface_0(surface_2, around_1) * around_1.whole_0;
        var found_0 : DenoiseLight_0 = JoinedTexels_light_0(own_0, tap_4);
        var off_1 : f32 = denoise_luma_0(abs(found_0.light_0 - FilterTexels_light_0(filtered_0, tap_4).light_0));
        var noise_1 : f32 = noise_0 + found_0.variance_0 * weight_5;
        apart_0 = apart_0 + off_1 * off_1 * weight_5;
        noise_0 = noise_1;
        i_4 = i_4 + i32(1);
    }
    var found_1 : DenoiseLight_0 = JoinedTexels_light_0(own_0, pixel_15);
    o_8.light_0 = mix(o_8.light_0, found_1.light_0, vec3<f32>((max(1.0f - surface_2.whole_0, saturate(1.0f - noise_0 / max(apart_0, 9.999999960041972e-13f))) * (1.0f - 1.0f / max(found_1.samples_0, 1.0f)))));
    return o_8;
}

fn fullscreen_ndc_to_uv_0( ndc_1 : vec2<f32>) -> vec2<f32>
{
    return vec2<f32>(ndc_1.x * 0.5f + 0.5f, 0.5f - ndc_1.y * 0.5f);
}

fn denoise_place_0( world_to_clip_0 : mat4x4<f32>,  position_1 : vec3<f32>,  size_1 : vec2<f32>) -> vec2<f32>
{
    var clip_0 : vec4<f32> = (((vec4<f32>(position_1, 1.0f)) * (world_to_clip_0)));
    var _S44 : f32 = clip_0.w;
    var _S45 : vec2<f32>;
    if((_S44 > 0.0f))
    {
        _S45 = fullscreen_ndc_to_uv_0(clip_0.xy / vec2<f32>(_S44)) * size_1;
    }
    else
    {
        _S45 = vec2<f32>(-1.0e+06f);
    }
    return _S45;
}

fn occlusion_kept_0( pixel_16 : vec2<i32>,  place_2 : vec2<f32>,  frames_since_change_0 : u32) -> f32
{
    if((frames_since_change_0 < u32(32)))
    {
        return 8.0f;
    }
    var off_2 : vec2<f32> = abs(place_2 - (vec2<f32>(pixel_16) + vec2<f32>(0.5f)));
    var _S46 : f32;
    if(((max(off_2.x, off_2.y)) < 0.0099999997764825821f))
    {
        _S46 = 255.0f;
    }
    else
    {
        _S46 = 64.0f;
    }
    return _S46;
}

fn occlusion_noisy_0( _S47 : u32) -> bool
{
    var _S48 : bool;
    if(_S47 == u32(0))
    {
        _S48 = ((occlusionFrame_0.sun_0.w) > 0.0f);
    }
    else
    {
        _S48 = ((occlusionFrame_0.sky_0.x) > 0.0f);
    }
    return _S48;
}

fn occlusion_joined_0( _S49 : FoundTexels_0,  _S50 : LastTexels_0,  _S51 : vec2<i32>,  _S52 : u32) -> DenoiseLight_0
{
    if(!occlusion_noisy_0(_S52))
    {
        return FoundTexels_light_0(_S49, _S51);
    }
    var place_3 : vec2<f32> = denoise_place_0(mat4x4<f32>(occlusionFrame_0.view_0.last_world_to_clip_0.data_0[i32(0)][i32(0)], occlusionFrame_0.view_0.last_world_to_clip_0.data_0[i32(1)][i32(0)], occlusionFrame_0.view_0.last_world_to_clip_0.data_0[i32(2)][i32(0)], occlusionFrame_0.view_0.last_world_to_clip_0.data_0[i32(3)][i32(0)], occlusionFrame_0.view_0.last_world_to_clip_0.data_0[i32(0)][i32(1)], occlusionFrame_0.view_0.last_world_to_clip_0.data_0[i32(1)][i32(1)], occlusionFrame_0.view_0.last_world_to_clip_0.data_0[i32(2)][i32(1)], occlusionFrame_0.view_0.last_world_to_clip_0.data_0[i32(3)][i32(1)], occlusionFrame_0.view_0.last_world_to_clip_0.data_0[i32(0)][i32(2)], occlusionFrame_0.view_0.last_world_to_clip_0.data_0[i32(1)][i32(2)], occlusionFrame_0.view_0.last_world_to_clip_0.data_0[i32(2)][i32(2)], occlusionFrame_0.view_0.last_world_to_clip_0.data_0[i32(3)][i32(2)], occlusionFrame_0.view_0.last_world_to_clip_0.data_0[i32(0)][i32(3)], occlusionFrame_0.view_0.last_world_to_clip_0.data_0[i32(1)][i32(3)], occlusionFrame_0.view_0.last_world_to_clip_0.data_0[i32(2)][i32(3)], occlusionFrame_0.view_0.last_world_to_clip_0.data_0[i32(3)][i32(3)]), FoundTexels_surface_0(_S49, _S51).position_0, vec2<f32>(occlusionFrame_0.view_0.size_0.xy));
    var open_1 : f32 = FoundTexels_light_0(_S49, _S51).light_0.x;
    var o_9 : DenoiseLight_0 = denoise_begun_0(_S49, _S51, vec2<f32>(open_1, open_1 * open_1), _S50, place_3, (occlusionFrame_0.view_0.last_0.x) != u32(0), occlusion_kept_0(_S51, place_3, occlusionFrame_0.drawn_0.y));
    o_9.samples_0 = round(o_9.samples_0);
    return o_9;
}

fn joined_share_0( pixel_17 : vec2<i32>,  share_6 : u32) -> DenoiseLight_0
{
    var found_2 : FoundTexels_0;
    found_2.share_2 = share_6;
    var last_3 : LastTexels_0;
    last_3.share_1 = share_6;
    return occlusion_joined_0(found_2, last_3, pixel_17, share_6);
}

fn occlusion_pack_share_0( share_7 : DenoiseLight_0) -> u32
{
    return pack2x16float(vec2<f32>(share_7.light_0.x, sqrt(share_7.variance_0)));
}

fn denoise_pack_normal_0( normal_3 : vec3<f32>,  samples_3 : f32) -> u32
{
    var n_1 : vec3<f32> = normal_3 / vec3<f32>(max(abs(normal_3.x) + abs(normal_3.y) + abs(normal_3.z), 9.99999997475242708e-07f));
    var _S53 : vec2<f32> = vec2<f32>(1.0f) - abs(n_1.yx);
    var _S54 : f32;
    if(((n_1.x) < 0.0f))
    {
        _S54 = -1.0f;
    }
    else
    {
        _S54 = 1.0f;
    }
    var _S55 : f32;
    if(((n_1.y) < 0.0f))
    {
        _S55 = -1.0f;
    }
    else
    {
        _S55 = 1.0f;
    }
    var folded_0 : vec2<f32> = _S53 * vec2<f32>(_S54, _S55);
    var _S56 : vec2<f32>;
    if(((n_1.z) < 0.0f))
    {
        _S56 = folded_0;
    }
    else
    {
        _S56 = n_1.xy;
    }
    var _S57 : vec2<f32> = vec2<f32>(2047.0f);
    var _S58 : vec2<u32> = vec2<u32>(round(_S56 * _S57 + _S57));
    return ((((_S58.x) | ((((_S58.y) << (u32(12))))))) | (((u32(min(samples_3, 255.0f)) << (u32(24))))));
}

@compute
@workgroup_size(8, 8, 1)
fn cs_join(@builtin(global_invocation_id) id_0 : vec3<u32>)
{
    var _S59 : vec2<i32> = vec2<i32>(id_0.xy);
    if((any(((_S59 >= (picture_size_0()))))))
    {
        return;
    }
    var sun_1 : DenoiseLight_0 = joined_share_0(_S59, u32(0));
    var sky_1 : DenoiseLight_0 = joined_share_0(_S59, u32(1));
    var shares_0 : vec2<u32> = vec2<u32>(occlusion_pack_share_0(sun_1), occlusion_pack_share_0(sky_1));
    var index_0 : u32 = texel_index_0(_S59);
    var normal_4 : vec3<f32> = denoise_unpack_normal_0(occlusionFound_0[index_0].y).xyz;
    occlusionTo_0[index_0] = shares_0;
    var _S60 : vec3<i32> = vec3<i32>(_S59, i32(0));
    occlusionNext_0[index_0] = vec4<u32>(shares_0, denoise_pack_normal_0(normal_4, max(sun_1.samples_0, sky_1.samples_0)), (bitcast<u32>(((textureLoad((occlusionDepth_0), ((_S60)).xy, ((_S60)).z))))));
    return;
}

fn filtered_share_0( pixel_18 : vec2<i32>,  share_8 : u32) -> u32
{
    var texels_3 : FilterTexels_0;
    texels_3.share_0 = share_8;
    if(!occlusion_noisy_0(share_8))
    {
        return occlusion_pack_share_0(FilterTexels_light_0(texels_3, pixel_18));
    }
    var own_1 : JoinedTexels_0;
    own_1.share_5 = share_8;
    var step_2 : i32 = i32(occlusionFrame_0.view_0.size_0.w);
    var open_2 : DenoiseLight_0;
    if(step_2 == i32(0))
    {
        open_2 = denoise_settled_0(texels_3, own_1, pixel_18);
    }
    else
    {
        open_2 = denoise_filtered_0(texels_3, pixel_18, step_2);
    }
    return occlusion_pack_share_0(open_2);
}

@compute
@workgroup_size(8, 8, 1)
fn cs_filter(@builtin(global_invocation_id) id_1 : vec3<u32>)
{
    var _S61 : vec2<i32> = vec2<i32>(id_1.xy);
    if((any(((_S61 >= (picture_size_0()))))))
    {
        return;
    }
    occlusionTo_0[texel_index_0(_S61)] = vec2<u32>(filtered_share_0(_S61, u32(0)), filtered_share_0(_S61, u32(1)));
    return;
}

