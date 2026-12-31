@binding(0) @group(0) var<storage, read> vectorInputs_0 : array<u32>;

@binding(1) @group(0) var<storage, read_write> vectorOutputs_0 : array<u32>;

struct DenoiseLight_0
{
     light_0 : vec3<f32>,
     variance_0 : f32,
     samples_0 : f32,
};

struct MottledWall_0
{
     extent_0 : vec2<i32>,
     edge_0 : i32,
     sky_0 : i32,
     normal_near_0 : vec3<f32>,
     normal_far_0 : vec3<f32>,
     distances_0 : vec2<f32>,
     wholes_0 : vec2<f32>,
     tone_0 : DenoiseLight_0,
     ripple_0 : f32,
};

fn MottledWall_light_0( this_0 : MottledWall_0,  pixel_0 : vec2<i32>) -> DenoiseLight_0
{
    var o_0 : DenoiseLight_0;
    var _S1 : i32 = pixel_0.x;
    var _S2 : i32 = pixel_0.y;
    o_0.light_0 = this_0.tone_0.light_0 * vec3<f32>((1.0f + this_0.ripple_0 * f32(((i32(5) * _S1 + i32(3) * _S2) & (i32(7))))));
    o_0.variance_0 = this_0.tone_0.variance_0 * (1.0f + 0.25f * f32(((_S1 + i32(2) * _S2) & (i32(3)))));
    o_0.samples_0 = this_0.tone_0.samples_0;
    return o_0;
}

struct DenoiseSurface_0
{
     position_0 : vec3<f32>,
     normal_0 : vec3<f32>,
     distance_0 : f32,
     hit_0 : bool,
     whole_0 : f32,
};

fn MottledWall_surface_0( this_1 : MottledWall_0,  pixel_1 : vec2<i32>) -> DenoiseSurface_0
{
    var _S3 : i32 = pixel_1.x;
    var near_0 : bool = (_S3 < (this_1.edge_0));
    var o_1 : DenoiseSurface_0;
    var _S4 : vec3<f32>;
    if(near_0)
    {
        _S4 = this_1.normal_near_0;
    }
    else
    {
        _S4 = this_1.normal_far_0;
    }
    o_1.normal_0 = _S4;
    var _S5 : f32;
    if(near_0)
    {
        _S5 = this_1.distances_0.x;
    }
    else
    {
        _S5 = this_1.distances_0.y;
    }
    o_1.distance_0 = _S5;
    var _S6 : i32 = pixel_1.y;
    o_1.position_0 = vec3<f32>(0.019999999552965164f * f32(_S3), 0.019999999552965164f * f32(_S6), - _S5);
    o_1.hit_0 = (_S6 >= (this_1.sky_0));
    if(near_0)
    {
        _S5 = this_1.wholes_0.x;
    }
    else
    {
        _S5 = this_1.wholes_0.y;
    }
    o_1.whole_0 = _S5;
    return o_1;
}

fn denoise_mean_variance_0( moments_0 : vec2<f32>,  samples_1 : f32) -> f32
{
    var _S7 : f32 = moments_0.x;
    return max(moments_0.y - _S7 * _S7, 0.0f) / max(samples_1, 1.0f);
}

fn MottledWall_size_0( this_2 : MottledWall_0) -> vec2<i32>
{
    return this_2.extent_0;
}

fn denoise_same_surface_0( a_0 : DenoiseSurface_0,  b_0 : DenoiseSurface_0) -> f32
{
    var _S8 : bool;
    if(!a_0.hit_0)
    {
        _S8 = true;
    }
    else
    {
        _S8 = !b_0.hit_0;
    }
    if(_S8)
    {
        return 0.0f;
    }
    return pow(saturate(dot(a_0.normal_0, b_0.normal_0)), 64.0f) * exp(- (abs(dot(a_0.normal_0, b_0.position_0 - a_0.position_0)) / (0.0099999997764825821f * a_0.distance_0)));
}

fn denoise_luma_0( light_1 : vec3<f32>) -> f32
{
    return dot(light_1, vec3<f32>(0.2125999927520752f, 0.71520000696182251f, 0.072200000286102295f));
}

fn denoise_spread_0( texels_0 : MottledWall_0,  pixel_2 : vec2<i32>) -> f32
{
    var _S9 : DenoiseSurface_0 = MottledWall_surface_0(texels_0, pixel_2);
    var _S10 : vec2<f32> = vec2<f32>(0.0f);
    var i_0 : i32 = i32(0);
    var moments_1 : vec2<f32> = _S10;
    var total_0 : f32 = 0.0f;
    loop
    {
        if((i_0 < i32(25)))
        {
        }
        else
        {
            break;
        }
        var tap_0 : vec2<i32> = pixel_2 + vec2<i32>(i_0 % i32(5), i_0 / i32(5)) - vec2<i32>(i32(2));
        var _S11 : bool;
        if((any(((tap_0 < vec2<i32>(i32(0)))))))
        {
            _S11 = true;
        }
        else
        {
            _S11 = (any(((tap_0 >= (MottledWall_size_0(texels_0))))));
        }
        if(_S11)
        {
            i_0 = i_0 + i32(1);
            continue;
        }
        var there_0 : DenoiseSurface_0 = MottledWall_surface_0(texels_0, tap_0);
        var weight_0 : f32 = denoise_same_surface_0(_S9, there_0) * there_0.whole_0;
        var luma_0 : f32 = denoise_luma_0(MottledWall_light_0(texels_0, tap_0).light_0);
        var total_1 : f32 = total_0 + weight_0;
        moments_1 = moments_1 + vec2<f32>(luma_0, luma_0 * luma_0) * vec2<f32>(weight_0);
        total_0 = total_1;
        i_0 = i_0 + i32(1);
    }
    var moments_2 : vec2<f32> = moments_1 / vec2<f32>(max(total_0, 1.0f));
    var _S12 : f32 = moments_2.x;
    return max(moments_2.y - _S12 * _S12, 0.0f);
}

fn denoise_dark_0() -> DenoiseLight_0
{
    var o_2 : DenoiseLight_0;
    o_2.light_0 = vec3<f32>(0.0f);
    o_2.variance_0 = 0.0f;
    o_2.samples_0 = 0.0f;
    return o_2;
}

fn denoise_before_0( last_0 : MottledWall_0,  place_0 : vec2<f32>,  now_0 : DenoiseSurface_0) -> DenoiseLight_0
{
    var _S13 : DenoiseLight_0 = denoise_dark_0();
    var o_3 : DenoiseLight_0 = _S13;
    var at_0 : vec2<f32> = place_0 - vec2<f32>(0.5f);
    var _S14 : vec2<f32> = floor(at_0);
    var _S15 : vec2<i32> = vec2<i32>(_S14);
    var _S16 : vec2<f32> = at_0 - _S14;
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
        var _S17 : i32 = (i_1 & (i32(1)));
        var _S18 : i32 = (i_1 >> (u32(1)));
        var pixel_3 : vec2<i32> = _S15 + vec2<i32>(_S17, _S18);
        var _S19 : bool;
        if((any(((pixel_3 < vec2<i32>(i32(0)))))))
        {
            _S19 = true;
        }
        else
        {
            _S19 = (any(((pixel_3 >= (MottledWall_size_0(last_0))))));
        }
        if(_S19)
        {
            i_1 = i_1 + i32(1);
            continue;
        }
        var _S20 : f32;
        if(_S17 == i32(1))
        {
            _S20 = _S16.x;
        }
        else
        {
            _S20 = 1.0f - _S16.x;
        }
        var _S21 : f32;
        if(_S18 == i32(1))
        {
            _S21 = _S16.y;
        }
        else
        {
            _S21 = 1.0f - _S16.y;
        }
        var weight_1 : f32 = _S20 * _S21 * denoise_same_surface_0(now_0, MottledWall_surface_0(last_0, pixel_3));
        var tap_1 : DenoiseLight_0 = MottledWall_light_0(last_0, pixel_3);
        o_3.light_0 = o_3.light_0 + tap_1.light_0 * vec3<f32>(weight_1);
        o_3.variance_0 = o_3.variance_0 + tap_1.variance_0 * weight_1;
        o_3.samples_0 = o_3.samples_0 + tap_1.samples_0 * weight_1;
        total_2 = total_2 + weight_1;
        i_1 = i_1 + i32(1);
    }
    if((total_2 < 0.10000000149011612f))
    {
        return _S13;
    }
    o_3.light_0 = o_3.light_0 / vec3<f32>(total_2);
    o_3.variance_0 = o_3.variance_0 / total_2;
    return o_3;
}

fn denoise_joined_0( now_1 : DenoiseLight_0,  before_0 : DenoiseLight_0,  most_0 : f32) -> DenoiseLight_0
{
    var _S22 : f32 = now_1.samples_0 + min(before_0.samples_0, most_0) * saturate(1.0f - now_1.samples_0 / 512.0f);
    var share_0 : f32 = now_1.samples_0 / max(_S22, 1.0f);
    var o_4 : DenoiseLight_0;
    o_4.light_0 = mix(before_0.light_0, now_1.light_0, vec3<f32>(share_0));
    var _S23 : f32 = 1.0f - share_0;
    o_4.variance_0 = share_0 * share_0 * now_1.variance_0 + _S23 * _S23 * before_0.variance_0;
    o_4.samples_0 = _S22;
    return o_4;
}

fn denoise_begun_0( now_2 : MottledWall_0,  pixel_4 : vec2<i32>,  moments_3 : vec2<f32>,  last_1 : MottledWall_0,  place_1 : vec2<f32>,  has_last_0 : bool,  most_1 : f32) -> DenoiseLight_0
{
    var o_5 : DenoiseLight_0 = MottledWall_light_0(now_2, pixel_4);
    var surface_0 : DenoiseSurface_0 = MottledWall_surface_0(now_2, pixel_4);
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

fn denoise_settled_0( filtered_0 : MottledWall_0,  own_0 : MottledWall_0,  pixel_5 : vec2<i32>) -> DenoiseLight_0
{
    var o_6 : DenoiseLight_0 = MottledWall_light_0(filtered_0, pixel_5);
    var surface_1 : DenoiseSurface_0 = MottledWall_surface_0(filtered_0, pixel_5);
    if(!surface_1.hit_0)
    {
        return o_6;
    }
    var i_2 : i32 = i32(0);
    var apart_0 : f32 = 0.0f;
    var noise_0 : f32 = 0.0f;
    loop
    {
        if((i_2 < i32(9)))
        {
        }
        else
        {
            break;
        }
        var tap_2 : vec2<i32> = pixel_5 + vec2<i32>(i_2 % i32(3), i_2 / i32(3)) - vec2<i32>(i32(1));
        var _S24 : bool;
        if((any(((tap_2 < vec2<i32>(i32(0)))))))
        {
            _S24 = true;
        }
        else
        {
            _S24 = (any(((tap_2 >= (MottledWall_size_0(filtered_0))))));
        }
        if(_S24)
        {
            i_2 = i_2 + i32(1);
            continue;
        }
        var around_0 : DenoiseSurface_0 = MottledWall_surface_0(filtered_0, tap_2);
        var weight_2 : f32 = denoise_same_surface_0(surface_1, around_0) * around_0.whole_0;
        var found_0 : DenoiseLight_0 = MottledWall_light_0(own_0, tap_2);
        var off_0 : f32 = denoise_luma_0(abs(found_0.light_0 - MottledWall_light_0(filtered_0, tap_2).light_0));
        var noise_1 : f32 = noise_0 + found_0.variance_0 * weight_2;
        apart_0 = apart_0 + off_0 * off_0 * weight_2;
        noise_0 = noise_1;
        i_2 = i_2 + i32(1);
    }
    var found_1 : DenoiseLight_0 = MottledWall_light_0(own_0, pixel_5);
    o_6.light_0 = mix(o_6.light_0, found_1.light_0, vec3<f32>((max(1.0f - surface_1.whole_0, saturate(1.0f - noise_0 / max(apart_0, 9.999999960041972e-13f))) * (1.0f - 1.0f / max(found_1.samples_0, 1.0f)))));
    return o_6;
}

fn denoise_steadied_0( texels_1 : MottledWall_0,  pixel_6 : vec2<i32>) -> f32
{
    var i_3 : i32 = i32(0);
    var sum_0 : f32 = 0.0f;
    var total_3 : f32 = 0.0f;
    loop
    {
        if((i_3 < i32(9)))
        {
        }
        else
        {
            break;
        }
        var step_0 : vec2<i32> = vec2<i32>(i_3 % i32(3), i_3 / i32(3)) - vec2<i32>(i32(1));
        var tap_3 : vec2<i32> = pixel_6 + step_0;
        var _S25 : bool;
        if((any(((tap_3 < vec2<i32>(i32(0)))))))
        {
            _S25 = true;
        }
        else
        {
            _S25 = (any(((tap_3 >= (MottledWall_size_0(texels_1))))));
        }
        if(_S25)
        {
            i_3 = i_3 + i32(1);
            continue;
        }
        var _S26 : f32;
        if((step_0.x) == i32(0))
        {
            _S26 = 2.0f;
        }
        else
        {
            _S26 = 1.0f;
        }
        var _S27 : f32;
        if((step_0.y) == i32(0))
        {
            _S27 = 2.0f;
        }
        else
        {
            _S27 = 1.0f;
        }
        var weight_3 : f32 = _S26 * _S27;
        var total_4 : f32 = total_3 + weight_3;
        sum_0 = sum_0 + MottledWall_light_0(texels_1, tap_3).variance_0 * weight_3;
        total_3 = total_4;
        i_3 = i_3 + i32(1);
    }
    return sum_0 / total_3;
}

fn denoise_same_light_0( a_1 : f32,  b_1 : f32,  variance_1 : f32) -> f32
{
    return exp(- abs(a_1 - b_1) / (3.0f * sqrt(variance_1) + 9.9999997473787516e-06f));
}

fn denoise_filtered_0( texels_2 : MottledWall_0,  pixel_7 : vec2<i32>,  step_1 : i32) -> DenoiseLight_0
{
    var surface_2 : DenoiseSurface_0 = MottledWall_surface_0(texels_2, pixel_7);
    var centre_0 : DenoiseLight_0 = MottledWall_light_0(texels_2, pixel_7);
    if(!surface_2.hit_0)
    {
        return centre_0;
    }
    var _S28 : f32 = denoise_steadied_0(texels_2, pixel_7);
    var _S29 : f32 = denoise_luma_0(centre_0.light_0);
    var _S30 : vec3<f32> = vec3<f32>(0.0f);
    var i_4 : i32 = i32(0);
    var light_2 : vec3<f32> = _S30;
    var spread_0 : f32 = 0.0f;
    var total_5 : f32 = 0.0f;
    loop
    {
        if((i_4 < i32(25)))
        {
        }
        else
        {
            break;
        }
        var off_1 : vec2<i32> = vec2<i32>(i_4 % i32(5), i_4 / i32(5)) - vec2<i32>(i32(2));
        var tap_4 : vec2<i32> = pixel_7 + off_1 * vec2<i32>(step_1);
        var _S31 : vec2<i32> = vec2<i32>(i32(0));
        var _S32 : bool;
        if((any(((tap_4 < _S31)))))
        {
            _S32 = true;
        }
        else
        {
            _S32 = (any(((tap_4 >= (MottledWall_size_0(texels_2))))));
        }
        if(_S32)
        {
            i_4 = i_4 + i32(1);
            continue;
        }
        var there_1 : DenoiseLight_0 = MottledWall_light_0(texels_2, tap_4);
        var far_0 : vec2<i32> = abs(off_1);
        var _S33 : i32 = far_0.x;
        var _S34 : f32;
        if(_S33 == i32(0))
        {
            _S34 = 6.0f;
        }
        else
        {
            if(_S33 == i32(1))
            {
                _S34 = 4.0f;
            }
            else
            {
                _S34 = 1.0f;
            }
        }
        var _S35 : i32 = far_0.y;
        var _S36 : f32;
        if(_S35 == i32(0))
        {
            _S36 = 6.0f;
        }
        else
        {
            if(_S35 == i32(1))
            {
                _S36 = 4.0f;
            }
            else
            {
                _S36 = 1.0f;
            }
        }
        var weight_4 : f32 = _S34 * _S36;
        var weight_5 : f32;
        if((any((off_1 != _S31))))
        {
            var around_1 : DenoiseSurface_0 = MottledWall_surface_0(texels_2, tap_4);
            weight_5 = weight_4 * (denoise_same_surface_0(surface_2, around_1) * around_1.whole_0 * denoise_same_light_0(_S29, denoise_luma_0(there_1.light_0), _S28));
        }
        else
        {
            weight_5 = weight_4;
        }
        var spread_1 : f32 = spread_0 + there_1.variance_0 * weight_5 * weight_5;
        var total_6 : f32 = total_5 + weight_5;
        light_2 = light_2 + there_1.light_0 * vec3<f32>(weight_5);
        spread_0 = spread_1;
        total_5 = total_6;
        i_4 = i_4 + i32(1);
    }
    var o_7 : DenoiseLight_0;
    o_7.light_0 = light_2 / vec3<f32>(total_5);
    o_7.variance_0 = spread_0 / (total_5 * total_5);
    o_7.samples_0 = centre_0.samples_0;
    return o_7;
}

struct VectorInputs_0
{
     at_1 : u32,
};

fn vector_inputs_0( case_index_0 : u32) -> VectorInputs_0
{
    var inputs_0 : VectorInputs_0;
    inputs_0.at_1 = u32(2) + case_index_0 * vectorInputs_0[i32(0)];
    return inputs_0;
}

fn VectorInputs_u32_0( this_3 : ptr<function, VectorInputs_0>) -> u32
{
    var word_0 : u32 = vectorInputs_0[(*this_3).at_1];
    (*this_3).at_1 = (*this_3).at_1 + u32(1);
    return word_0;
}

fn VectorInputs_i32_0( this_4 : ptr<function, VectorInputs_0>) -> i32
{
    var _S37 : u32 = VectorInputs_u32_0(&((*this_4)));
    return (bitcast<i32>((_S37)));
}

fn pair_input_0( inputs_1 : ptr<function, VectorInputs_0>) -> vec2<i32>
{
    var x_0 : i32 = VectorInputs_i32_0(&((*inputs_1)));
    var y_0 : i32 = VectorInputs_i32_0(&((*inputs_1)));
    return vec2<i32>(x_0, y_0);
}

fn VectorInputs_f32_0( this_5 : ptr<function, VectorInputs_0>) -> f32
{
    var _S38 : u32 = VectorInputs_u32_0(&((*this_5)));
    return (bitcast<f32>((_S38)));
}

fn VectorInputs_f32x3_0( this_6 : ptr<function, VectorInputs_0>) -> vec3<f32>
{
    var x_1 : f32 = VectorInputs_f32_0(&((*this_6)));
    var y_1 : f32 = VectorInputs_f32_0(&((*this_6)));
    var z_0 : f32 = VectorInputs_f32_0(&((*this_6)));
    return vec3<f32>(x_1, y_1, z_0);
}

fn VectorInputs_f32x2_0( this_7 : ptr<function, VectorInputs_0>) -> vec2<f32>
{
    var x_2 : f32 = VectorInputs_f32_0(&((*this_7)));
    var y_2 : f32 = VectorInputs_f32_0(&((*this_7)));
    return vec2<f32>(x_2, y_2);
}

fn light_input_0( inputs_2 : ptr<function, VectorInputs_0>) -> DenoiseLight_0
{
    var o_8 : DenoiseLight_0;
    var _S39 : vec3<f32> = VectorInputs_f32x3_0(&((*inputs_2)));
    o_8.light_0 = _S39;
    var _S40 : f32 = VectorInputs_f32_0(&((*inputs_2)));
    o_8.variance_0 = _S40;
    var _S41 : f32 = VectorInputs_f32_0(&((*inputs_2)));
    o_8.samples_0 = _S41;
    return o_8;
}

fn VectorInputs_f32x4_0( this_8 : ptr<function, VectorInputs_0>) -> vec4<f32>
{
    var xyz_0 : vec3<f32> = VectorInputs_f32x3_0(&((*this_8)));
    var w_0 : f32 = VectorInputs_f32_0(&((*this_8)));
    return vec4<f32>(xyz_0, w_0);
}

fn matrix_input_0( inputs_3 : ptr<function, VectorInputs_0>,  up_0 : vec4<f32>) -> mat4x4<f32>
{
    var x_3 : vec4<f32> = VectorInputs_f32x4_0(&((*inputs_3)));
    var y_3 : vec4<f32> = VectorInputs_f32x4_0(&((*inputs_3)));
    var z_1 : vec4<f32> = VectorInputs_f32x4_0(&((*inputs_3)));
    var w_1 : vec4<f32> = VectorInputs_f32x4_0(&((*inputs_3)));
    return mat4x4<f32>(x_3 * vec4<f32>(up_0.x), y_3 * vec4<f32>(up_0.y), z_1 * vec4<f32>(up_0.z), w_1 * vec4<f32>(up_0.w));
}

fn fullscreen_ndc_uv_y_sign_0() -> f32
{
    return -1.0f;
}

struct VectorOutputs_0
{
     at_2 : u32,
};

fn vector_outputs_0( case_index_1 : u32) -> VectorOutputs_0
{
    var outputs_0 : VectorOutputs_0;
    outputs_0.at_2 = case_index_1 * vectorInputs_0[i32(1)];
    return outputs_0;
}

fn denoise_surface_0( clip_to_world_0 : mat4x4<f32>,  ndc_0 : vec2<f32>,  depth_0 : f32,  normal_1 : vec3<f32>) -> DenoiseSurface_0
{
    var at_3 : vec4<f32> = (((vec4<f32>(ndc_0, depth_0, 1.0f)) * (clip_to_world_0)));
    var o_9 : DenoiseSurface_0;
    var _S42 : f32 = at_3.w;
    o_9.position_0 = at_3.xyz / vec3<f32>(_S42);
    o_9.normal_0 = normal_1;
    o_9.distance_0 = 1.0f / _S42;
    o_9.hit_0 = depth_0 != 0.0f;
    o_9.whole_0 = 1.0f;
    return o_9;
}

fn VectorOutputs_put_0( this_9 : ptr<function, VectorOutputs_0>,  word_1 : u32)
{
    vectorOutputs_0[(*this_9).at_2] = word_1;
    (*this_9).at_2 = (*this_9).at_2 + u32(1);
    return;
}

fn VectorOutputs_put_1( this_10 : ptr<function, VectorOutputs_0>,  value_0 : f32)
{
    VectorOutputs_put_0(&((*this_10)), (bitcast<u32>((value_0))));
    return;
}

fn VectorOutputs_put_2( this_11 : ptr<function, VectorOutputs_0>,  value_1 : vec3<f32>)
{
    VectorOutputs_put_1(&((*this_11)), value_1.x);
    VectorOutputs_put_1(&((*this_11)), value_1.y);
    VectorOutputs_put_1(&((*this_11)), value_1.z);
    return;
}

fn fullscreen_ndc_to_uv_0( ndc_1 : vec2<f32>) -> vec2<f32>
{
    return vec2<f32>(ndc_1.x * 0.5f + 0.5f, 0.5f - ndc_1.y * 0.5f);
}

fn denoise_place_0( world_to_clip_0 : mat4x4<f32>,  position_1 : vec3<f32>,  size_0 : vec2<f32>) -> vec2<f32>
{
    var clip_0 : vec4<f32> = (((vec4<f32>(position_1, 1.0f)) * (world_to_clip_0)));
    var _S43 : f32 = clip_0.w;
    var _S44 : vec2<f32>;
    if((_S43 > 0.0f))
    {
        _S44 = fullscreen_ndc_to_uv_0(clip_0.xy / vec2<f32>(_S43)) * size_0;
    }
    else
    {
        _S44 = vec2<f32>(-1.0e+06f);
    }
    return _S44;
}

fn VectorOutputs_put_3( this_12 : ptr<function, VectorOutputs_0>,  value_2 : vec2<f32>)
{
    VectorOutputs_put_1(&((*this_12)), value_2.x);
    VectorOutputs_put_1(&((*this_12)), value_2.y);
    return;
}

fn denoise_pack_light_0( light_3 : DenoiseLight_0) -> vec2<u32>
{
    var _S45 : vec4<f32> = min(vec4<f32>(light_3.light_0, sqrt(light_3.variance_0)), vec4<f32>(65000.0f));
    return vec2<u32>(pack2x16float(_S45.xy), pack2x16float(_S45.zw));
}

fn denoise_unpack_light_0( words_0 : vec2<u32>) -> DenoiseLight_0
{
    var blue_and_deviation_0 : vec2<f32> = unpack2x16float(words_0.y);
    var o_10 : DenoiseLight_0;
    o_10.light_0 = vec3<f32>(unpack2x16float(words_0.x), blue_and_deviation_0.x);
    var deviation_0 : f32 = blue_and_deviation_0.y;
    o_10.variance_0 = deviation_0 * deviation_0;
    o_10.samples_0 = 0.0f;
    return o_10;
}

fn VectorOutputs_put_4( this_13 : ptr<function, VectorOutputs_0>,  value_3 : vec4<f32>)
{
    VectorOutputs_put_2(&((*this_13)), value_3.xyz);
    VectorOutputs_put_1(&((*this_13)), value_3.w);
    return;
}

fn denoise_pack_normal_0( normal_2 : vec3<f32>,  samples_2 : f32) -> u32
{
    var n_0 : vec3<f32> = normal_2 / vec3<f32>(max(abs(normal_2.x) + abs(normal_2.y) + abs(normal_2.z), 9.99999997475242708e-07f));
    var _S46 : vec2<f32> = vec2<f32>(1.0f) - abs(n_0.yx);
    var _S47 : f32;
    if(((n_0.x) < 0.0f))
    {
        _S47 = -1.0f;
    }
    else
    {
        _S47 = 1.0f;
    }
    var _S48 : f32;
    if(((n_0.y) < 0.0f))
    {
        _S48 = -1.0f;
    }
    else
    {
        _S48 = 1.0f;
    }
    var folded_0 : vec2<f32> = _S46 * vec2<f32>(_S47, _S48);
    var _S49 : vec2<f32>;
    if(((n_0.z) < 0.0f))
    {
        _S49 = folded_0;
    }
    else
    {
        _S49 = n_0.xy;
    }
    var _S50 : vec2<f32> = vec2<f32>(2047.0f);
    var _S51 : vec2<u32> = vec2<u32>(round(_S49 * _S50 + _S50));
    return ((((_S51.x) | ((((_S51.y) << (u32(12))))))) | (((u32(min(samples_2, 255.0f)) << (u32(24))))));
}

fn denoise_unpack_normal_0( word_2 : u32) -> vec4<f32>
{
    var at_4 : vec2<f32> = vec2<f32>(f32((word_2 & (u32(4095)))), f32((((word_2 >> (u32(12)))) & (u32(4095))))) / vec2<f32>(2047.0f) - vec2<f32>(1.0f);
    var _S52 : vec3<f32> = vec3<f32>(at_4, 1.0f - abs(at_4.x) - abs(at_4.y));
    var n_1 : vec3<f32> = _S52;
    var _S53 : f32 = max(- _S52.z, 0.0f);
    var _S54 : vec2<f32> = _S52.xy;
    var _S55 : f32;
    if(((_S52.x) < 0.0f))
    {
        _S55 = _S53;
    }
    else
    {
        _S55 = - _S53;
    }
    var _S56 : f32;
    if(((n_1.y) < 0.0f))
    {
        _S56 = _S53;
    }
    else
    {
        _S56 = - _S53;
    }
    var _S57 : vec2<f32> = _S54 + vec2<f32>(_S55, _S56);
    n_1.x = _S57.x;
    n_1.y = _S57.y;
    return vec4<f32>(normalize(n_1), f32((word_2 >> (u32(24)))));
}

fn put_light_0( outputs_1 : ptr<function, VectorOutputs_0>,  light_4 : DenoiseLight_0)
{
    VectorOutputs_put_2(&((*outputs_1)), light_4.light_0);
    VectorOutputs_put_1(&((*outputs_1)), light_4.variance_0);
    VectorOutputs_put_1(&((*outputs_1)), light_4.samples_0);
    return;
}

fn denoise_albedo_0( albedo_0 : vec3<f32>,  metallic_0 : f32,  reflectance_0 : vec3<f32>,  fog_left_0 : vec3<f32>) -> vec3<f32>
{
    var _S58 : vec3<f32> = vec3<f32>(1.0f);
    return mix(_S58, clamp(albedo_0 * vec3<f32>((1.0f - metallic_0)) + reflectance_0, vec3<f32>(0.019999999552965164f), _S58), fog_left_0);
}

fn denoise_light_0( radiance_0 : vec3<f32>,  albedo_1 : vec3<f32>) -> vec3<f32>
{
    return radiance_0 / max(albedo_1, vec3<f32>(0.019999999552965164f));
}

struct DenoiseGuide_0
{
     albedo_2 : vec4<f32>,
     normal_3 : vec4<f32>,
};

fn denoise_no_guide_0() -> DenoiseGuide_0
{
    var o_11 : DenoiseGuide_0;
    var _S59 : vec4<f32> = vec4<f32>(0.0f);
    o_11.albedo_2 = _S59;
    o_11.normal_3 = _S59;
    return o_11;
}

fn denoise_added_0( sum_1 : DenoiseGuide_0,  radiance_1 : vec3<f32>,  albedo_3 : vec3<f32>,  normal_4 : vec3<f32>) -> DenoiseGuide_0
{
    var _S60 : DenoiseGuide_0 = sum_1;
    var luma_1 : f32 = denoise_luma_0(denoise_light_0(radiance_1, albedo_3));
    _S60.albedo_2 = _S60.albedo_2 + vec4<f32>(albedo_3, luma_1 * luma_1);
    _S60.normal_3 = _S60.normal_3 + vec4<f32>(normal_4, luma_1);
    return _S60;
}

fn denoise_averaged_0( mean_0 : DenoiseGuide_0,  held_0 : f32,  sum_2 : DenoiseGuide_0,  added_0 : f32) -> DenoiseGuide_0
{
    var _S61 : DenoiseGuide_0 = sum_2;
    if((held_0 > 0.0f))
    {
        var _S62 : vec4<f32> = vec4<f32>(held_0);
        _S61.albedo_2 = _S61.albedo_2 + mean_0.albedo_2 * _S62;
        _S61.normal_3 = _S61.normal_3 + mean_0.normal_3 * _S62;
    }
    var _S63 : vec4<f32> = vec4<f32>((held_0 + added_0));
    _S61.albedo_2 = _S61.albedo_2 / _S63;
    _S61.normal_3 = _S61.normal_3 / _S63;
    return _S61;
}

fn denoise_shown_0( traced_0 : vec4<f32>,  albedo_4 : vec3<f32>,  light_5 : vec3<f32>) -> vec3<f32>
{
    var _S64 : vec3<f32>;
    if((traced_0.w) == 0.0f)
    {
        _S64 = traced_0.xyz;
    }
    else
    {
        _S64 = light_5 * max(albedo_4, vec3<f32>(0.019999999552965164f));
    }
    return _S64;
}

fn denoise_on_plane_0( centre_1 : vec3<f32>,  position_2 : vec3<f32>,  normal_5 : vec3<f32>,  distance_1 : f32) -> bool
{
    return ((abs(dot(normal_5, centre_1 - position_2))) <= (0.0099999997764825821f * distance_1));
}

fn denoise_whole_0( mean_normal_0 : vec3<f32>) -> f32
{
    return saturate(10.0f * length(mean_normal_0) - 9.0f);
}

@compute
@workgroup_size(1, 1, 1)
fn denoise_test_main(@builtin(global_invocation_id) tid_0 : vec3<u32>)
{
    var _S65 : u32 = tid_0.x;
    var inputs_4 : VectorInputs_0 = vector_inputs_0(_S65);
    var now_3 : MottledWall_0;
    var _S66 : vec2<i32> = pair_input_0(&(inputs_4));
    now_3.extent_0 = _S66;
    var _S67 : i32 = VectorInputs_i32_0(&(inputs_4));
    now_3.edge_0 = _S67;
    var _S68 : i32 = VectorInputs_i32_0(&(inputs_4));
    now_3.sky_0 = _S68;
    var _S69 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_4));
    now_3.normal_near_0 = _S69;
    var _S70 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_4));
    now_3.normal_far_0 = _S70;
    var _S71 : vec2<f32> = VectorInputs_f32x2_0(&(inputs_4));
    now_3.distances_0 = _S71;
    var _S72 : vec2<f32> = VectorInputs_f32x2_0(&(inputs_4));
    now_3.wholes_0 = _S72;
    var _S73 : f32 = VectorInputs_f32_0(&(inputs_4));
    now_3.ripple_0 = _S73;
    var _S74 : DenoiseLight_0 = light_input_0(&(inputs_4));
    now_3.tone_0 = _S74;
    var last_2 : MottledWall_0 = now_3;
    var _S75 : DenoiseLight_0 = light_input_0(&(inputs_4));
    last_2.tone_0 = _S75;
    var pixel_8 : vec2<i32> = pair_input_0(&(inputs_4));
    var other_0 : vec2<i32> = pair_input_0(&(inputs_4));
    var place_2 : vec2<f32> = VectorInputs_f32x2_0(&(inputs_4));
    var apart_1 : i32 = VectorInputs_i32_0(&(inputs_4));
    var moments_4 : vec2<f32> = VectorInputs_f32x2_0(&(inputs_4));
    var _S76 : u32 = VectorInputs_u32_0(&(inputs_4));
    var has_last_1 : bool = _S76 != u32(0);
    var to_world_0 : mat4x4<f32> = matrix_input_0(&(inputs_4), vec4<f32>(1.0f));
    var to_clip_0 : mat4x4<f32> = matrix_input_0(&(inputs_4), vec4<f32>(1.0f, - fullscreen_ndc_uv_y_sign_0(), 1.0f, 1.0f));
    var ndc_2 : vec2<f32> = VectorInputs_f32x2_0(&(inputs_4));
    var depth_1 : f32 = VectorInputs_f32_0(&(inputs_4));
    var position_3 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_4));
    var albedo_5 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_4));
    var metallic_1 : f32 = VectorInputs_f32_0(&(inputs_4));
    var reflectance_1 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_4));
    var fog_left_1 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_4));
    var words_1 : vec2<u32>;
    var _S77 : u32 = VectorInputs_u32_0(&(inputs_4));
    words_1[i32(0)] = _S77;
    var _S78 : u32 = VectorInputs_u32_0(&(inputs_4));
    words_1[i32(1)] = _S78;
    var packed_normal_0 : u32 = VectorInputs_u32_0(&(inputs_4));
    var outputs_2 : VectorOutputs_0 = vector_outputs_0(_S65);
    var seen_0 : DenoiseSurface_0 = denoise_surface_0(to_world_0, ndc_2, depth_1, _S69);
    VectorOutputs_put_2(&(outputs_2), seen_0.position_0);
    VectorOutputs_put_1(&(outputs_2), seen_0.distance_0);
    var _S79 : u32;
    if(seen_0.hit_0)
    {
        _S79 = u32(1);
    }
    else
    {
        _S79 = u32(0);
    }
    VectorOutputs_put_0(&(outputs_2), _S79);
    VectorOutputs_put_3(&(outputs_2), denoise_place_0(to_clip_0, position_3, vec2<f32>(now_3.extent_0)));
    var held_1 : DenoiseLight_0 = denoise_unpack_light_0(denoise_pack_light_0(now_3.tone_0));
    VectorOutputs_put_4(&(outputs_2), vec4<f32>(held_1.light_0, held_1.variance_0));
    var unpacked_0 : DenoiseLight_0 = denoise_unpack_light_0(words_1);
    VectorOutputs_put_4(&(outputs_2), vec4<f32>(unpacked_0.light_0, unpacked_0.variance_0));
    VectorOutputs_put_4(&(outputs_2), denoise_unpack_normal_0(denoise_pack_normal_0(now_3.normal_near_0, last_2.tone_0.samples_0)));
    VectorOutputs_put_4(&(outputs_2), denoise_unpack_normal_0(packed_normal_0));
    put_light_0(&(outputs_2), denoise_dark_0());
    VectorOutputs_put_1(&(outputs_2), denoise_luma_0(now_3.tone_0.light_0));
    VectorOutputs_put_2(&(outputs_2), denoise_albedo_0(albedo_5, metallic_1, reflectance_1, fog_left_1));
    VectorOutputs_put_2(&(outputs_2), denoise_light_0(now_3.tone_0.light_0, albedo_5));
    var _S80 : DenoiseGuide_0 = denoise_no_guide_0();
    var guide_0 : DenoiseGuide_0 = denoise_added_0(_S80, now_3.tone_0.light_0, albedo_5, now_3.normal_near_0);
    VectorOutputs_put_4(&(outputs_2), guide_0.albedo_2);
    VectorOutputs_put_4(&(outputs_2), guide_0.normal_3);
    var averaged_0 : DenoiseGuide_0 = denoise_averaged_0(guide_0, last_2.tone_0.samples_0, denoise_added_0(guide_0, last_2.tone_0.light_0, reflectance_1, now_3.normal_far_0), 2.0f);
    VectorOutputs_put_4(&(outputs_2), averaged_0.albedo_2);
    VectorOutputs_put_4(&(outputs_2), averaged_0.normal_3);
    var first_0 : DenoiseGuide_0 = denoise_averaged_0(guide_0, 0.0f, _S80, 1.0f);
    VectorOutputs_put_4(&(outputs_2), first_0.albedo_2 + first_0.normal_3);
    VectorOutputs_put_2(&(outputs_2), denoise_shown_0(vec4<f32>(last_2.tone_0.light_0, depth_1), albedo_5, now_3.tone_0.light_0));
    VectorOutputs_put_1(&(outputs_2), denoise_mean_variance_0(moments_4, now_3.tone_0.samples_0));
    var here_0 : DenoiseSurface_0 = MottledWall_surface_0(now_3, pixel_8);
    VectorOutputs_put_1(&(outputs_2), denoise_same_surface_0(here_0, MottledWall_surface_0(now_3, other_0)));
    if(denoise_on_plane_0(here_0.position_0, MottledWall_surface_0(now_3, other_0).position_0, MottledWall_surface_0(now_3, other_0).normal_0, here_0.distance_0))
    {
        _S79 = u32(1);
    }
    else
    {
        _S79 = u32(0);
    }
    VectorOutputs_put_0(&(outputs_2), _S79);
    VectorOutputs_put_1(&(outputs_2), denoise_whole_0(now_3.normal_near_0 * vec3<f32>(now_3.wholes_0.x)));
    VectorOutputs_put_1(&(outputs_2), denoise_same_light_0(now_3.tone_0.light_0.x, last_2.tone_0.light_0.x, now_3.tone_0.variance_0));
    put_light_0(&(outputs_2), denoise_joined_0(now_3.tone_0, last_2.tone_0, 64.0f));
    put_light_0(&(outputs_2), denoise_before_0(last_2, place_2, here_0));
    VectorOutputs_put_1(&(outputs_2), denoise_spread_0(now_3, pixel_8));
    VectorOutputs_put_1(&(outputs_2), denoise_steadied_0(now_3, pixel_8));
    put_light_0(&(outputs_2), denoise_filtered_0(now_3, pixel_8, apart_1));
    put_light_0(&(outputs_2), denoise_settled_0(now_3, last_2, pixel_8));
    put_light_0(&(outputs_2), denoise_begun_0(now_3, pixel_8, moments_4, last_2, place_2, has_last_1, 64.0f));
    return;
}

