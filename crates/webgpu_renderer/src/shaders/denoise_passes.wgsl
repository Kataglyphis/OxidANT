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

@binding(0) @group(0) var<uniform> denoiseFrame_0 : DenoiseFrame_std140_0;
@binding(1) @group(0) var<storage, read> denoiseTraced_0 : array<vec4<f32>>;

@binding(5) @group(0) var<storage, read_write> denoiseTo_0 : array<vec2<u32>>;

@binding(3) @group(0) var<storage, read_write> denoiseNext_0 : array<vec4<u32>>;

@binding(2) @group(0) var<storage, read> denoiseLast_0 : array<vec4<u32>>;

@binding(4) @group(0) var<storage, read> denoiseFrom_0 : array<vec2<u32>>;

fn picture_size_0() -> vec2<i32>
{
    return vec2<i32>(denoiseFrame_0.size_0.xy);
}

fn FilterTexels_size_0() -> vec2<i32>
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
    return u32(pixel_0.y) * denoiseFrame_0.size_0.x + u32(pixel_0.x);
}

fn denoise_unpack_light_0( words_0 : vec2<u32>) -> DenoiseLight_0
{
    var o_0 : DenoiseLight_0;
    var _S1 : u32 = words_0.x;
    var _S2 : u32 = words_0.y;
    o_0.light_0 = vec3<f32>((unpack2x16float(((_S1 & (u32(65535))))).x), (unpack2x16float(((_S1 >> (u32(16))))).x), (unpack2x16float(((_S2 & (u32(65535))))).x));
    var deviation_0 : f32 = (unpack2x16float(((_S2 >> (u32(16))))).x);
    o_0.variance_0 = deviation_0 * deviation_0;
    o_0.samples_0 = 0.0f;
    return o_0;
}

fn FilterTexels_light_0( pixel_1 : vec2<i32>) -> DenoiseLight_0
{
    return denoise_unpack_light_0(denoiseFrom_0[texel_index_0(pixel_1)]);
}

fn denoise_steadied_0( pixel_2 : vec2<i32>) -> f32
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
            _S3 = (any(((tap_0 >= (FilterTexels_size_0())))));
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
        sum_0 = sum_0 + FilterTexels_light_0(tap_0).variance_0 * weight_0;
        total_0 = total_1;
        i_0 = i_0 + i32(1);
    }
    return sum_0 / total_0;
}

struct DenoiseSurface_0
{
     position_0 : vec3<f32>,
     normal_0 : vec3<f32>,
     distance_0 : f32,
     hit_0 : bool,
};

fn denoise_dark_0() -> DenoiseLight_0
{
    var o_1 : DenoiseLight_0;
    o_1.light_0 = vec3<f32>(0.0f);
    o_1.variance_0 = 0.0f;
    o_1.samples_0 = 0.0f;
    return o_1;
}

fn LastTexels_size_0() -> vec2<i32>
{
    return picture_size_0();
}

fn fullscreen_uv_to_ndc_0( uv_0 : vec2<f32>) -> vec2<f32>
{
    return vec2<f32>(uv_0.x * 2.0f - 1.0f, 1.0f - uv_0.y * 2.0f);
}

fn texel_ndc_0( pixel_3 : vec2<i32>) -> vec2<f32>
{
    return fullscreen_uv_to_ndc_0((vec2<f32>(pixel_3) + vec2<f32>(0.5f)) / vec2<f32>(denoiseFrame_0.size_0.xy));
}

fn denoise_unpack_normal_0( word_0 : u32) -> vec4<f32>
{
    var at_0 : vec2<f32> = vec2<f32>(f32((word_0 & (u32(4095)))), f32((((word_0 >> (u32(12)))) & (u32(4095))))) / vec2<f32>(2047.0f) - vec2<f32>(1.0f);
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
    return vec4<f32>(normalize(n_0), f32((word_0 >> (u32(24)))));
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
    return o_2;
}

fn LastTexels_surface_0( pixel_4 : vec2<i32>) -> DenoiseSurface_0
{
    var words_1 : vec4<u32> = denoiseLast_0[texel_index_0(pixel_4)];
    return denoise_surface_0(mat4x4<f32>(denoiseFrame_0.last_clip_to_world_0.data_0[i32(0)][i32(0)], denoiseFrame_0.last_clip_to_world_0.data_0[i32(1)][i32(0)], denoiseFrame_0.last_clip_to_world_0.data_0[i32(2)][i32(0)], denoiseFrame_0.last_clip_to_world_0.data_0[i32(3)][i32(0)], denoiseFrame_0.last_clip_to_world_0.data_0[i32(0)][i32(1)], denoiseFrame_0.last_clip_to_world_0.data_0[i32(1)][i32(1)], denoiseFrame_0.last_clip_to_world_0.data_0[i32(2)][i32(1)], denoiseFrame_0.last_clip_to_world_0.data_0[i32(3)][i32(1)], denoiseFrame_0.last_clip_to_world_0.data_0[i32(0)][i32(2)], denoiseFrame_0.last_clip_to_world_0.data_0[i32(1)][i32(2)], denoiseFrame_0.last_clip_to_world_0.data_0[i32(2)][i32(2)], denoiseFrame_0.last_clip_to_world_0.data_0[i32(3)][i32(2)], denoiseFrame_0.last_clip_to_world_0.data_0[i32(0)][i32(3)], denoiseFrame_0.last_clip_to_world_0.data_0[i32(1)][i32(3)], denoiseFrame_0.last_clip_to_world_0.data_0[i32(2)][i32(3)], denoiseFrame_0.last_clip_to_world_0.data_0[i32(3)][i32(3)]), texel_ndc_0(pixel_4), (bitcast<f32>((words_1.w))), denoise_unpack_normal_0(words_1.z).xyz);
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

fn LastTexels_light_0( pixel_5 : vec2<i32>) -> DenoiseLight_0
{
    var words_2 : vec4<u32> = denoiseLast_0[texel_index_0(pixel_5)];
    var o_3 : DenoiseLight_0 = denoise_unpack_light_0(words_2.xy);
    o_3.samples_0 = denoise_unpack_normal_0(words_2.z).w;
    return o_3;
}

fn denoise_before_0( place_0 : vec2<f32>,  now_0 : DenoiseSurface_0) -> DenoiseLight_0
{
    var _S14 : DenoiseLight_0 = denoise_dark_0();
    var o_4 : DenoiseLight_0 = _S14;
    var at_2 : vec2<f32> = place_0 - vec2<f32>(0.5f);
    var _S15 : vec2<f32> = floor(at_2);
    var _S16 : vec2<i32> = vec2<i32>(_S15);
    var _S17 : vec2<f32> = at_2 - _S15;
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
        var _S18 : i32 = (i_1 & (i32(1)));
        var _S19 : i32 = (i_1 >> (u32(1)));
        var pixel_6 : vec2<i32> = _S16 + vec2<i32>(_S18, _S19);
        var _S20 : bool;
        if((any(((pixel_6 < vec2<i32>(i32(0)))))))
        {
            _S20 = true;
        }
        else
        {
            _S20 = (any(((pixel_6 >= (LastTexels_size_0())))));
        }
        if(_S20)
        {
            i_1 = i_1 + i32(1);
            continue;
        }
        var _S21 : f32;
        if(_S18 == i32(1))
        {
            _S21 = _S17.x;
        }
        else
        {
            _S21 = 1.0f - _S17.x;
        }
        var _S22 : f32;
        if(_S19 == i32(1))
        {
            _S22 = _S17.y;
        }
        else
        {
            _S22 = 1.0f - _S17.y;
        }
        var weight_1 : f32 = _S21 * _S22 * denoise_same_surface_0(now_0, LastTexels_surface_0(pixel_6));
        var _S23 : DenoiseLight_0 = LastTexels_light_0(pixel_6);
        o_4.light_0 = o_4.light_0 + _S23.light_0 * vec3<f32>(weight_1);
        o_4.variance_0 = o_4.variance_0 + _S23.variance_0 * weight_1;
        o_4.samples_0 = o_4.samples_0 + _S23.samples_0 * weight_1;
        total_2 = total_2 + weight_1;
        i_1 = i_1 + i32(1);
    }
    if((total_2 < 0.10000000149011612f))
    {
        return _S14;
    }
    o_4.light_0 = o_4.light_0 / vec3<f32>(total_2);
    o_4.variance_0 = o_4.variance_0 / total_2;
    return o_4;
}

fn traced_surface_0( pixel_7 : vec2<i32>) -> DenoiseSurface_0
{
    var index_0 : u32 = texel_index_0(pixel_7);
    var normal_2 : vec3<f32> = denoiseTraced_0[index_0 + u32(2) * denoiseFrame_0.size_0.x * denoiseFrame_0.size_0.y].xyz;
    return denoise_surface_0(mat4x4<f32>(denoiseFrame_0.clip_to_world_0.data_0[i32(0)][i32(0)], denoiseFrame_0.clip_to_world_0.data_0[i32(1)][i32(0)], denoiseFrame_0.clip_to_world_0.data_0[i32(2)][i32(0)], denoiseFrame_0.clip_to_world_0.data_0[i32(3)][i32(0)], denoiseFrame_0.clip_to_world_0.data_0[i32(0)][i32(1)], denoiseFrame_0.clip_to_world_0.data_0[i32(1)][i32(1)], denoiseFrame_0.clip_to_world_0.data_0[i32(2)][i32(1)], denoiseFrame_0.clip_to_world_0.data_0[i32(3)][i32(1)], denoiseFrame_0.clip_to_world_0.data_0[i32(0)][i32(2)], denoiseFrame_0.clip_to_world_0.data_0[i32(1)][i32(2)], denoiseFrame_0.clip_to_world_0.data_0[i32(2)][i32(2)], denoiseFrame_0.clip_to_world_0.data_0[i32(3)][i32(2)], denoiseFrame_0.clip_to_world_0.data_0[i32(0)][i32(3)], denoiseFrame_0.clip_to_world_0.data_0[i32(1)][i32(3)], denoiseFrame_0.clip_to_world_0.data_0[i32(2)][i32(3)], denoiseFrame_0.clip_to_world_0.data_0[i32(3)][i32(3)]), texel_ndc_0(pixel_7), denoiseTraced_0[index_0].w, normal_2 / vec3<f32>(max(length(normal_2), 9.99999997475242708e-07f)));
}

fn TracedTexels_surface_0( pixel_8 : vec2<i32>) -> DenoiseSurface_0
{
    return traced_surface_0(pixel_8);
}

fn TracedTexels_size_0() -> vec2<i32>
{
    return picture_size_0();
}

fn denoise_light_0( radiance_0 : vec3<f32>,  albedo_0 : vec3<f32>) -> vec3<f32>
{
    return radiance_0 / max(albedo_0, vec3<f32>(0.019999999552965164f));
}

fn TracedTexels_light_0( pixel_9 : vec2<i32>) -> DenoiseLight_0
{
    var index_1 : u32 = texel_index_0(pixel_9);
    var o_5 : DenoiseLight_0;
    o_5.light_0 = denoise_light_0(denoiseTraced_0[index_1].xyz, denoiseTraced_0[index_1 + denoiseFrame_0.size_0.x * denoiseFrame_0.size_0.y].xyz);
    o_5.variance_0 = 0.0f;
    o_5.samples_0 = f32(denoiseFrame_0.size_0.z);
    return o_5;
}

fn denoise_luma_0( light_1 : vec3<f32>) -> f32
{
    return dot(light_1, vec3<f32>(0.2125999927520752f, 0.71520000696182251f, 0.072200000286102295f));
}

fn denoise_spread_0( pixel_10 : vec2<i32>) -> f32
{
    var _S24 : DenoiseSurface_0 = TracedTexels_surface_0(pixel_10);
    var _S25 : vec2<f32> = vec2<f32>(0.0f);
    var i_2 : i32 = i32(0);
    var moments_0 : vec2<f32> = _S25;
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
        var tap_1 : vec2<i32> = pixel_10 + vec2<i32>(i_2 % i32(5), i_2 / i32(5)) - vec2<i32>(i32(2));
        var _S26 : bool;
        if((any(((tap_1 < vec2<i32>(i32(0)))))))
        {
            _S26 = true;
        }
        else
        {
            _S26 = (any(((tap_1 >= (TracedTexels_size_0())))));
        }
        if(_S26)
        {
            i_2 = i_2 + i32(1);
            continue;
        }
        var weight_2 : f32 = denoise_same_surface_0(_S24, TracedTexels_surface_0(tap_1));
        var luma_0 : f32 = denoise_luma_0(TracedTexels_light_0(tap_1).light_0);
        var total_4 : f32 = total_3 + weight_2;
        moments_0 = moments_0 + vec2<f32>(luma_0, luma_0 * luma_0) * vec2<f32>(weight_2);
        total_3 = total_4;
        i_2 = i_2 + i32(1);
    }
    var moments_1 : vec2<f32> = moments_0 / vec2<f32>(max(total_3, 1.0f));
    var _S27 : f32 = moments_1.x;
    return max(moments_1.y - _S27 * _S27, 0.0f);
}

fn FilterTexels_surface_0( pixel_11 : vec2<i32>) -> DenoiseSurface_0
{
    return traced_surface_0(pixel_11);
}

fn denoise_same_light_0( a_1 : f32,  b_1 : f32,  variance_1 : f32) -> f32
{
    return exp(- abs(a_1 - b_1) / (4.0f * sqrt(variance_1) + 9.9999997473787516e-06f));
}

fn denoise_filtered_0( pixel_12 : vec2<i32>,  step_1 : i32) -> DenoiseLight_0
{
    var _S28 : DenoiseSurface_0 = FilterTexels_surface_0(pixel_12);
    var _S29 : DenoiseLight_0 = FilterTexels_light_0(pixel_12);
    if(!_S28.hit_0)
    {
        return _S29;
    }
    var _S30 : f32 = denoise_steadied_0(pixel_12);
    var _S31 : f32 = denoise_luma_0(_S29.light_0);
    var _S32 : vec3<f32> = vec3<f32>(0.0f);
    var i_3 : i32 = i32(0);
    var light_2 : vec3<f32> = _S32;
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
        var tap_2 : vec2<i32> = pixel_12 + off_0 * vec2<i32>(step_1);
        var _S33 : vec2<i32> = vec2<i32>(i32(0));
        var _S34 : bool;
        if((any(((tap_2 < _S33)))))
        {
            _S34 = true;
        }
        else
        {
            _S34 = (any(((tap_2 >= (FilterTexels_size_0())))));
        }
        if(_S34)
        {
            i_3 = i_3 + i32(1);
            continue;
        }
        var _S35 : DenoiseLight_0 = FilterTexels_light_0(tap_2);
        var far_0 : vec2<i32> = abs(off_0);
        var _S36 : i32 = far_0.x;
        var _S37 : f32;
        if(_S36 == i32(0))
        {
            _S37 = 6.0f;
        }
        else
        {
            if(_S36 == i32(1))
            {
                _S37 = 4.0f;
            }
            else
            {
                _S37 = 1.0f;
            }
        }
        var _S38 : i32 = far_0.y;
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
        var weight_3 : f32 = _S37 * _S39;
        var weight_4 : f32;
        if((any((off_0 != _S33))))
        {
            weight_4 = weight_3 * (denoise_same_surface_0(_S28, FilterTexels_surface_0(tap_2)) * denoise_same_light_0(_S31, denoise_luma_0(_S35.light_0), _S30));
        }
        else
        {
            weight_4 = weight_3;
        }
        var spread_1 : f32 = spread_0 + _S35.variance_0 * weight_4 * weight_4;
        var total_6 : f32 = total_5 + weight_4;
        light_2 = light_2 + _S35.light_0 * vec3<f32>(weight_4);
        spread_0 = spread_1;
        total_5 = total_6;
        i_3 = i_3 + i32(1);
    }
    var o_6 : DenoiseLight_0;
    o_6.light_0 = light_2 / vec3<f32>(total_5);
    o_6.variance_0 = spread_0 / (total_5 * total_5);
    o_6.samples_0 = _S29.samples_0;
    return o_6;
}

fn denoise_mean_variance_0( moments_2 : vec2<f32>,  samples_1 : f32) -> f32
{
    var _S40 : f32 = moments_2.x;
    return max(moments_2.y - _S40 * _S40, 0.0f) / max(samples_1, 1.0f);
}

fn denoise_joined_0( now_1 : DenoiseLight_0,  before_0 : DenoiseLight_0) -> DenoiseLight_0
{
    var _S41 : f32 = now_1.samples_0 + min(before_0.samples_0, 64.0f) * saturate(1.0f - now_1.samples_0 / 512.0f);
    var share_0 : f32 = now_1.samples_0 / max(_S41, 1.0f);
    var o_7 : DenoiseLight_0;
    o_7.light_0 = mix(before_0.light_0, now_1.light_0, vec3<f32>(share_0));
    var _S42 : f32 = 1.0f - share_0;
    o_7.variance_0 = share_0 * share_0 * now_1.variance_0 + _S42 * _S42 * before_0.variance_0;
    o_7.samples_0 = _S41;
    return o_7;
}

fn denoise_begun_0( pixel_13 : vec2<i32>,  moments_3 : vec2<f32>,  place_1 : vec2<f32>,  has_last_0 : bool) -> DenoiseLight_0
{
    var o_8 : DenoiseLight_0 = TracedTexels_light_0(pixel_13);
    var _S43 : DenoiseSurface_0 = TracedTexels_surface_0(pixel_13);
    if(!_S43.hit_0)
    {
        return o_8;
    }
    o_8.variance_0 = denoise_mean_variance_0(moments_3, o_8.samples_0);
    if(((o_8.samples_0) < 16.0f))
    {
        o_8.variance_0 = max(o_8.variance_0, denoise_spread_0(pixel_13));
    }
    if(!has_last_0)
    {
        return o_8;
    }
    return denoise_joined_0(o_8, denoise_before_0(place_1, _S43));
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

fn denoise_pack_light_0( light_3 : DenoiseLight_0) -> vec2<u32>
{
    var _S46 : vec4<f32> = min(vec4<f32>(light_3.light_0, sqrt(light_3.variance_0)), vec4<f32>(65000.0f));
    return vec2<u32>(((pack2x16float(vec2f((_S46.x),0.0))) | ((((pack2x16float(vec2f((_S46.y),0.0))) << (u32(16)))))), ((pack2x16float(vec2f((_S46.z),0.0))) | ((((pack2x16float(vec2f((_S46.w),0.0))) << (u32(16)))))));
}

fn denoise_pack_normal_0( normal_3 : vec3<f32>,  samples_2 : f32) -> u32
{
    var n_1 : vec3<f32> = normal_3 / vec3<f32>(max(abs(normal_3.x) + abs(normal_3.y) + abs(normal_3.z), 9.99999997475242708e-07f));
    var _S47 : vec2<f32> = vec2<f32>(1.0f) - abs(n_1.yx);
    var _S48 : f32;
    if(((n_1.x) < 0.0f))
    {
        _S48 = -1.0f;
    }
    else
    {
        _S48 = 1.0f;
    }
    var _S49 : f32;
    if(((n_1.y) < 0.0f))
    {
        _S49 = -1.0f;
    }
    else
    {
        _S49 = 1.0f;
    }
    var folded_0 : vec2<f32> = _S47 * vec2<f32>(_S48, _S49);
    var _S50 : vec2<f32>;
    if(((n_1.z) < 0.0f))
    {
        _S50 = folded_0;
    }
    else
    {
        _S50 = n_1.xy;
    }
    var _S51 : vec2<f32> = vec2<f32>(2047.0f);
    var _S52 : vec2<u32> = vec2<u32>(round(_S50 * _S51 + _S51));
    return ((((_S52.x) | ((((_S52.y) << (u32(12))))))) | (((u32(min(samples_2, 255.0f)) << (u32(24))))));
}

@compute
@workgroup_size(8, 8, 1)
fn cs_join(@builtin(global_invocation_id) id_0 : vec3<u32>)
{
    var _S53 : vec2<i32> = vec2<i32>(id_0.xy);
    if((any(((_S53 >= (picture_size_0()))))))
    {
        return;
    }
    var index_2 : u32 = texel_index_0(_S53);
    var pixels_0 : u32 = denoiseFrame_0.size_0.x * denoiseFrame_0.size_0.y;
    var _S54 : DenoiseSurface_0 = TracedTexels_surface_0(_S53);
    var _S55 : DenoiseLight_0 = denoise_begun_0(_S53, vec2<f32>(denoiseTraced_0[index_2 + u32(2) * pixels_0].w, denoiseTraced_0[index_2 + pixels_0].w), denoise_place_0(mat4x4<f32>(denoiseFrame_0.last_world_to_clip_0.data_0[i32(0)][i32(0)], denoiseFrame_0.last_world_to_clip_0.data_0[i32(1)][i32(0)], denoiseFrame_0.last_world_to_clip_0.data_0[i32(2)][i32(0)], denoiseFrame_0.last_world_to_clip_0.data_0[i32(3)][i32(0)], denoiseFrame_0.last_world_to_clip_0.data_0[i32(0)][i32(1)], denoiseFrame_0.last_world_to_clip_0.data_0[i32(1)][i32(1)], denoiseFrame_0.last_world_to_clip_0.data_0[i32(2)][i32(1)], denoiseFrame_0.last_world_to_clip_0.data_0[i32(3)][i32(1)], denoiseFrame_0.last_world_to_clip_0.data_0[i32(0)][i32(2)], denoiseFrame_0.last_world_to_clip_0.data_0[i32(1)][i32(2)], denoiseFrame_0.last_world_to_clip_0.data_0[i32(2)][i32(2)], denoiseFrame_0.last_world_to_clip_0.data_0[i32(3)][i32(2)], denoiseFrame_0.last_world_to_clip_0.data_0[i32(0)][i32(3)], denoiseFrame_0.last_world_to_clip_0.data_0[i32(1)][i32(3)], denoiseFrame_0.last_world_to_clip_0.data_0[i32(2)][i32(3)], denoiseFrame_0.last_world_to_clip_0.data_0[i32(3)][i32(3)]), _S54.position_0, vec2<f32>(denoiseFrame_0.size_0.xy)), (denoiseFrame_0.last_0.x) != u32(0));
    var packed_0 : vec2<u32> = denoise_pack_light_0(_S55);
    denoiseTo_0[index_2] = packed_0;
    denoiseNext_0[index_2] = vec4<u32>(packed_0, denoise_pack_normal_0(_S54.normal_0, _S55.samples_0), (bitcast<u32>((denoiseTraced_0[index_2].w))));
    return;
}

@compute
@workgroup_size(8, 8, 1)
fn cs_filter(@builtin(global_invocation_id) id_1 : vec3<u32>)
{
    var _S56 : vec2<i32> = vec2<i32>(id_1.xy);
    if((any(((_S56 >= (picture_size_0()))))))
    {
        return;
    }
    denoiseTo_0[texel_index_0(_S56)] = denoise_pack_light_0(denoise_filtered_0(_S56, i32(denoiseFrame_0.size_0.w)));
    return;
}

