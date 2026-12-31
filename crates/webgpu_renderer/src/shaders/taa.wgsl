@binding(0) @group(0) var sceneTex_0 : texture_2d<f32>;

@binding(2) @group(0) var lastTex_0 : texture_2d<f32>;

struct _MatrixStorage_float4x4_ColMajorstd140_0
{
    @align(16) data_0 : array<vec4<f32>, i32(4)>,
};

struct TemporalUniforms_std140_0
{
    @align(16) reprojection_0 : _MatrixStorage_float4x4_ColMajorstd140_0,
    @align(16) view_0 : vec4<f32>,
    @align(16) mean_0 : vec4<f32>,
};

@binding(3) @group(0) var<uniform> temporalUniforms_0 : TemporalUniforms_std140_0;
@binding(4) @group(0) var<storage, read> exposureState_0 : array<f32>;

@binding(6) @group(0) var motionTex_0 : texture_2d<f32>;

@binding(1) @group(0) var depthTex_0 : texture_depth_2d;

@binding(5) @group(0) var cloudTex_0 : texture_2d<f32>;

@binding(0) @group(1) var samplesTex_0 : texture_multisampled_2d<f32>;

struct TemporalPixel_0
{
     shown_0 : array<vec3<f32>, i32(4)>,
     apart_0 : bool,
};

fn FourSamples_radiance_0( texel_0 : vec2<i32>,  index_0 : i32) -> vec3<f32>
{
    return (textureLoad((samplesTex_0), (texel_0), (index_0))).xyz;
}

fn Clouded_over_0( radiance_0 : vec3<f32>,  texel_1 : vec2<i32>) -> vec3<f32>
{
    var _S1 : vec3<i32> = vec3<i32>(texel_1, i32(0));
    var cloud_0 : vec4<f32> = (textureLoad((cloudTex_0), ((_S1)).xy, ((_S1)).z));
    return cloud_0.xyz + radiance_0 * vec3<f32>((1.0f - cloud_0.w));
}

fn Pictures_sampled_0( texel_2 : vec2<i32>,  index_1 : i32) -> vec3<f32>
{
    return Clouded_over_0(FourSamples_radiance_0(texel_2, index_1), texel_2);
}

fn exposure_luminance_0( color_0 : vec3<f32>) -> f32
{
    return dot(color_0, vec3<f32>(0.2125999927520752f, 0.71520000696182251f, 0.072200000286102295f));
}

fn temporal_shown_0( radiance_1 : vec3<f32>,  exposure_0 : f32) -> vec3<f32>
{
    var exposed_0 : vec3<f32> = radiance_1 * vec3<f32>(exposure_0);
    return exposed_0 / vec3<f32>((1.0f + exposure_luminance_0(exposed_0)));
}

fn temporal_pixel_0( texel_3 : vec2<i32>,  samples_0 : i32,  exposure_1 : f32) -> TemporalPixel_0
{
    var pixel_0 : TemporalPixel_0;
    pixel_0.apart_0 = false;
    var index_2 : i32 = i32(0);
    loop
    {
        if((index_2 < i32(4)))
        {
        }
        else
        {
            break;
        }
        var _S2 : i32 = index_2;
        var _S3 : bool = (index_2 < samples_0);
        var _S4 : vec3<f32>;
        if(_S3)
        {
            _S4 = temporal_shown_0(Pictures_sampled_0(texel_3, index_2), exposure_1);
        }
        else
        {
            _S4 = vec3<f32>(0.0f);
        }
        pixel_0.shown_0[_S2] = _S4;
        var _S5 : bool;
        if(pixel_0.apart_0)
        {
            _S5 = true;
        }
        else
        {
            if(_S3)
            {
                _S5 = (any(((pixel_0.shown_0[_S2]) != (pixel_0.shown_0[i32(0)]))));
            }
            else
            {
                _S5 = false;
            }
        }
        pixel_0.apart_0 = _S5;
        index_2 = index_2 + i32(1);
    }
    return pixel_0;
}

fn last_texel_0( texel_4 : vec2<i32>) -> vec4<f32>
{
    var _S6 : vec3<i32> = vec3<i32>(texel_4, i32(0));
    return (textureLoad((lastTex_0), ((_S6)).xy, ((_S6)).z));
}

fn Pictures_last_0( texel_5 : vec2<i32>) -> vec4<f32>
{
    return last_texel_0(texel_5);
}

fn temporal_history_0( at_0 : vec2<f32>,  size_0 : vec2<i32>,  exposure_2 : f32) -> vec4<f32>
{
    var _S7 : vec2<f32> = at_0 - vec2<f32>(0.5f);
    var first_0 : vec2<f32> = floor(_S7);
    var f_0 : vec2<f32> = _S7 - first_0;
    var _S8 : vec2<f32> = vec2<f32>(0.60000002384185791f);
    var _S9 : vec2<f32> = _S8 * f_0;
    var _S10 : vec2<f32> = vec2<f32>(1.0f);
    var _S11 : vec2<f32> = vec2<f32>(1.3999999761581421f) * f_0;
    var _S12 : array<vec2<f32>, i32(4)> = array<vec2<f32>, i32(4)>( _S9 * (f_0 * (vec2<f32>(2.0f) - f_0) - _S10), _S10 + f_0 * f_0 * (_S11 - vec2<f32>(2.4000000953674316f)), f_0 * (_S8 + f_0 * (vec2<f32>(1.7999999523162842f) - _S11)), _S9 * f_0 * (f_0 - _S10) );
    var _S13 : vec4<f32> = vec4<f32>(0.0f);
    var _S14 : vec2<f32> = vec2<f32>(0.0f);
    var y_0 : i32 = i32(0);
    var sum_0 : vec4<f32> = _S13;
    var total_0 : vec2<f32> = _S14;
    loop
    {
        if((y_0 < i32(4)))
        {
        }
        else
        {
            break;
        }
        var x_0 : i32 = i32(0);
        var sum_1 : vec4<f32> = sum_0;
        var total_1 : vec2<f32> = total_0;
        loop
        {
            if((x_0 < i32(4)))
            {
            }
            else
            {
                break;
            }
            var across_0 : bool;
            if(x_0 == i32(1))
            {
                across_0 = true;
            }
            else
            {
                across_0 = x_0 == i32(2);
            }
            var down_0 : bool;
            if(y_0 == i32(1))
            {
                down_0 = true;
            }
            else
            {
                down_0 = y_0 == i32(2);
            }
            var _S15 : bool;
            if(!across_0)
            {
                _S15 = !down_0;
            }
            else
            {
                _S15 = false;
            }
            if(_S15)
            {
                x_0 = x_0 + i32(1);
                continue;
            }
            var weight_0 : f32 = _S12[x_0].x * _S12[y_0].y;
            var _S16 : bool;
            if(across_0)
            {
                _S16 = down_0;
            }
            else
            {
                _S16 = false;
            }
            var counted_0 : f32;
            if(_S16)
            {
                counted_0 = weight_0;
            }
            else
            {
                counted_0 = 0.0f;
            }
            var _S17 : vec2<i32> = vec2<i32>(i32(1));
            var _S18 : vec4<f32> = Pictures_last_0(clamp(vec2<i32>(first_0) + vec2<i32>(x_0, y_0) - _S17, vec2<i32>(i32(0)), size_0 - _S17));
            var total_2 : vec2<f32> = total_1 + vec2<f32>(weight_0, counted_0);
            sum_1 = sum_1 + vec4<f32>(vec3<f32>(weight_0) * temporal_shown_0(_S18.xyz, exposure_2), counted_0 * _S18.w);
            total_1 = total_2;
            x_0 = x_0 + i32(1);
        }
        y_0 = y_0 + i32(1);
        sum_0 = sum_1;
        total_0 = total_1;
    }
    return sum_0 / vec4<f32>(vec3<f32>(total_0.x), total_0.y);
}

struct TemporalFrame_0
{
     reprojection_1 : mat4x4<f32>,
     jitter_0 : vec2<f32>,
     sky_depth_0 : f32,
     frames_0 : f32,
     held_0 : bool,
     moves_0 : bool,
     exposure_3 : f32,
};

fn fullscreen_ndc_to_uv_0( ndc_0 : vec2<f32>) -> vec2<f32>
{
    return vec2<f32>(ndc_0.x * 0.5f + 0.5f, 0.5f - ndc_0.y * 0.5f);
}

fn FourSamples_count_0() -> i32
{
    return i32(4);
}

fn Pictures_samples_0() -> i32
{
    return FourSamples_count_0();
}

const TEMPORAL_SAMPLES_0 : array<vec2<f32>, i32(4)> = array<vec2<f32>, i32(4)>( vec2<f32>(-0.125f, -0.375f), vec2<f32>(0.375f, -0.125f), vec2<f32>(-0.375f, 0.125f), vec2<f32>(0.125f, 0.375f) );
fn temporal_sample_place_0( index_3 : i32,  samples_1 : i32) -> vec2<f32>
{
    var _S19 : vec2<f32>;
    if(samples_1 == i32(4))
    {
        _S19 = TEMPORAL_SAMPLES_0[(index_3 & (i32(3)))];
    }
    else
    {
        _S19 = vec2<f32>(0.0f);
    }
    return _S19;
}

fn temporal_reading_0( texel_6 : vec2<i32>,  size_1 : vec2<i32>,  scene_0 : vec2<i32>,  nearest_0 : vec2<i32>,  frame_0 : TemporalFrame_0) -> vec4<f32>
{
    var _S20 : vec2<f32> = vec2<f32>(0.5f);
    var _S21 : vec2<f32> = vec2<f32>(size_1);
    var _S22 : vec2<f32> = vec2<f32>(scene_0);
    var _S23 : vec2<f32> = (vec2<f32>(texel_6) + _S20) / _S21 * _S22;
    var _S24 : vec2<f32> = (fullscreen_ndc_to_uv_0(frame_0.jitter_0) - fullscreen_ndc_to_uv_0(vec2<f32>(0.0f))) * _S22;
    var _S25 : i32 = Pictures_samples_0();
    var _S26 : vec3<f32> = vec3<f32>(0.0f);
    var y_1 : i32 = i32(-1);
    var sum_2 : vec3<f32> = _S26;
    var total_3 : f32 = 0.0f;
    loop
    {
        if((y_1 <= i32(1)))
        {
        }
        else
        {
            break;
        }
        var x_1 : i32 = i32(-1);
        loop
        {
            if((x_1 <= i32(1)))
            {
            }
            else
            {
                break;
            }
            var other_0 : vec2<i32> = clamp(nearest_0 + vec2<i32>(x_1, y_1), vec2<i32>(i32(0)), scene_0 - vec2<i32>(i32(1)));
            var _S27 : TemporalPixel_0 = temporal_pixel_0(other_0, _S25, frame_0.exposure_3);
            var _S28 : i32;
            if(_S27.apart_0)
            {
                _S28 = _S25;
            }
            else
            {
                _S28 = i32(1);
            }
            var index_4 : i32 = i32(0);
            var sum_3 : vec3<f32> = sum_2;
            var total_4 : f32 = total_3;
            loop
            {
                if((index_4 < _S28))
                {
                }
                else
                {
                    break;
                }
                var off_0 : vec2<f32> = (vec2<f32>(other_0) + _S20 + temporal_sample_place_0(index_4, _S28) - _S24 - _S23) * _S21 / _S22;
                var weight_1 : f32 = exp(-2.2899999618530273f * dot(off_0, off_0)) / f32(_S28);
                var sum_4 : vec3<f32> = sum_3 + vec3<f32>(weight_1) * _S27.shown_0[index_4];
                var total_5 : f32 = total_4 + weight_1;
                index_4 = index_4 + i32(1);
                sum_3 = sum_4;
                total_4 = total_5;
            }
            x_1 = x_1 + i32(1);
            sum_2 = sum_3;
            total_3 = total_4;
        }
        y_1 = y_1 + i32(1);
    }
    return vec4<f32>(sum_2 / vec3<f32>(total_3), max(total_3, 0.0099999997764825821f));
}

fn temporal_nearest_0( texel_7 : vec2<i32>,  size_2 : vec2<i32>,  scene_1 : vec2<i32>,  jitter_1 : vec2<f32>) -> vec2<i32>
{
    var _S29 : vec2<f32> = vec2<f32>(scene_1);
    return clamp(vec2<i32>(floor((vec2<f32>(texel_7) + vec2<f32>(0.5f)) / vec2<f32>(size_2) * _S29 + (fullscreen_ndc_to_uv_0(jitter_1) - fullscreen_ndc_to_uv_0(vec2<f32>(0.0f))) * _S29)), vec2<i32>(i32(0)), scene_1 - vec2<i32>(i32(1)));
}

fn Pictures_color_0( texel_8 : vec2<i32>) -> vec3<f32>
{
    var _S30 : vec3<i32> = vec3<i32>(texel_8, i32(0));
    return Clouded_over_0((textureLoad((sceneTex_0), ((_S30)).xy, ((_S30)).z)).xyz, texel_8);
}

fn temporal_radiance_0( shown_1 : vec3<f32>,  exposure_4 : f32) -> vec3<f32>
{
    return shown_1 / vec3<f32>((max(1.0f - exposure_luminance_0(shown_1), 9.9999997473787516e-06f) * exposure_4));
}

fn temporal_ycocg_0( rgb_0 : vec3<f32>) -> vec3<f32>
{
    return vec3<f32>(dot(rgb_0, vec3<f32>(0.25f, 0.5f, 0.25f)), 0.5f * (rgb_0.x - rgb_0.z), dot(rgb_0, vec3<f32>(-0.25f, 0.5f, -0.25f)));
}

fn scene_depth_at_0( texel_9 : vec2<i32>) -> f32
{
    var _S31 : vec3<i32> = vec3<i32>(texel_9, i32(0));
    return (textureLoad((depthTex_0), ((_S31)).xy, ((_S31)).z));
}

fn Pictures_depth_0( texel_10 : vec2<i32>) -> f32
{
    return scene_depth_at_0(texel_10);
}

fn Pictures_motion_0( texel_11 : vec2<i32>) -> vec2<f32>
{
    var _S32 : vec3<i32> = vec3<i32>(texel_11, i32(0));
    return (textureLoad((motionTex_0), ((_S32)).xy, ((_S32)).z).xy);
}

fn fullscreen_uv_to_ndc_0( uv_0 : vec2<f32>) -> vec2<f32>
{
    return vec2<f32>(uv_0.x * 2.0f - 1.0f, 1.0f - uv_0.y * 2.0f);
}

fn temporal_place_0( frame_1 : TemporalFrame_0,  ndc_1 : vec2<f32>,  depth_0 : f32) -> vec2<f32>
{
    var shown_2 : vec2<f32> = ndc_1 - frame_1.jitter_0;
    var _S33 : f32;
    if((depth_0 <= 0.0f))
    {
        _S33 = frame_1.sky_depth_0;
    }
    else
    {
        _S33 = depth_0;
    }
    var last_0 : vec4<f32> = (((vec4<f32>(shown_2, _S33, 1.0f)) * (frame_1.reprojection_1)));
    var _S34 : f32 = last_0.w;
    var _S35 : vec2<f32>;
    if((_S34 > 0.0f))
    {
        _S35 = ndc_1 + (last_0.xy / vec2<f32>(_S34) - shown_2);
    }
    else
    {
        _S35 = vec2<f32>(2.0f, 0.0f);
    }
    return _S35;
}

fn temporal_clip_0( history_0 : vec3<f32>,  mean_1 : vec3<f32>,  reach_0 : vec3<f32>) -> vec3<f32>
{
    var offset_0 : vec3<f32> = history_0 - mean_1;
    var units_0 : vec3<f32> = abs(offset_0) / max(reach_0, vec3<f32>(9.9999997473787516e-05f));
    var _S36 : f32 = max(units_0.x, max(units_0.y, units_0.z));
    var _S37 : vec3<f32>;
    if((_S36 > 1.0f))
    {
        _S37 = mean_1 + offset_0 / vec3<f32>(_S36);
    }
    else
    {
        _S37 = history_0;
    }
    return _S37;
}

fn temporal_frames_0( before_0 : f32,  moved_0 : f32,  share_0 : f32,  most_0 : f32) -> f32
{
    return min(before_0 * saturate(1.0f - moved_0 / 0.10000000149011612f) + share_0, most_0);
}

fn temporal_rgb_0( ycocg_0 : vec3<f32>) -> vec3<f32>
{
    var _S38 : f32 = ycocg_0.x;
    var _S39 : f32 = ycocg_0.z;
    var magenta_0 : f32 = _S38 - _S39;
    var _S40 : f32 = ycocg_0.y;
    return vec3<f32>(magenta_0 + _S40, _S38 + _S39, magenta_0 - _S40);
}

fn hdr_safe_0( radiance_2 : vec3<f32>) -> vec3<f32>
{
    var _S41 : vec3<f32> = vec3<f32>(0.0f);
    return clamp(select(radiance_2, _S41, ((((bitcast<vec3<u32>>((radiance_2))) & (vec3<u32>(u32(2147483647))))) > vec3<u32>(u32(2139095040)))), _S41, vec3<f32>(65000.0f));
}

fn temporal_resolve_0( texel_12 : vec2<i32>,  size_3 : vec2<i32>,  scene_2 : vec2<i32>,  frame_2 : TemporalFrame_0) -> vec4<f32>
{
    var motion_0 : vec2<f32>;
    var carried_0 : bool;
    var whole_0 : bool = (all((scene_2 == size_3)));
    var center_0 : vec2<i32>;
    if(whole_0)
    {
        center_0 = texel_12;
    }
    else
    {
        center_0 = temporal_nearest_0(texel_12, size_3, scene_2, frame_2.jitter_0);
    }
    var _S42 : vec3<f32> = Pictures_color_0(center_0);
    var _S43 : vec4<f32> = vec4<f32>(temporal_shown_0(_S42, frame_2.exposure_3), 1.0f);
    var color_1 : vec3<f32>;
    var reading_0 : vec4<f32>;
    if(!whole_0)
    {
        var _S44 : vec4<f32> = temporal_reading_0(texel_12, size_3, scene_2, center_0, frame_2);
        color_1 = temporal_radiance_0(_S44.xyz, frame_2.exposure_3);
        reading_0 = _S44;
    }
    else
    {
        color_1 = _S42;
        reading_0 = _S43;
    }
    var _S45 : f32 = reading_0.w;
    var alone_0 : vec4<f32> = vec4<f32>(color_1, _S45);
    if(((frame_2.frames_0) < 1.0f))
    {
        return alone_0;
    }
    var last_1 : vec4<f32>;
    if(frame_2.held_0)
    {
        var _S46 : vec4<f32> = Pictures_last_0(texel_12);
        last_1 = _S46;
        last_1[i32(3)] = min(_S46.w + _S45, frame_2.frames_0);
        var _S47 : vec3<f32> = temporal_shown_0(last_1.xyz, frame_2.exposure_3);
        last_1.x = _S47.x;
        last_1.y = _S47.y;
        last_1.z = _S47.z;
    }
    else
    {
        var _S48 : vec3<f32> = vec3<f32>(0.0f);
        var _S49 : vec2<f32> = vec2<f32>(0.0f);
        var nearest_1 : f32 = 0.0f;
        var moved_1 : f32 = 0.0f;
        var motion_1 : vec2<f32> = _S49;
        var y_2 : i32 = i32(-1);
        var sum_5 : vec3<f32> = _S48;
        var squares_0 : vec3<f32> = _S48;
        loop
        {
            if((y_2 <= i32(1)))
            {
            }
            else
            {
                break;
            }
            var moved_2 : f32 = moved_1;
            motion_0 = motion_1;
            var x_2 : i32 = i32(-1);
            loop
            {
                if((x_2 <= i32(1)))
                {
                }
                else
                {
                    break;
                }
                var other_1 : vec2<i32> = clamp(center_0 + vec2<i32>(x_2, y_2), vec2<i32>(i32(0)), scene_2 - vec2<i32>(i32(1)));
                var around_0 : vec3<f32> = temporal_ycocg_0(temporal_shown_0(Pictures_color_0(other_1), frame_2.exposure_3));
                var sum_6 : vec3<f32> = sum_5 + around_0;
                var squares_1 : vec3<f32> = squares_0 + around_0 * around_0;
                var _S50 : f32 = Pictures_depth_0(other_1);
                var _S51 : f32 = max(nearest_1, _S50);
                if(!frame_2.moves_0)
                {
                    carried_0 = true;
                }
                else
                {
                    carried_0 = (_S50 <= moved_2);
                }
                if(carried_0)
                {
                    var _S52 : i32 = x_2 + i32(1);
                    nearest_1 = _S51;
                    x_2 = _S52;
                    sum_5 = sum_6;
                    squares_0 = squares_1;
                    continue;
                }
                var _S53 : vec2<f32> = Pictures_motion_0(other_1);
                if(((_S53.x) >= 64.0f))
                {
                    var _S52 : i32 = x_2 + i32(1);
                    nearest_1 = _S51;
                    x_2 = _S52;
                    sum_5 = sum_6;
                    squares_0 = squares_1;
                    continue;
                }
                moved_2 = _S50;
                motion_0 = _S53;
                var _S52 : i32 = x_2 + i32(1);
                nearest_1 = _S51;
                x_2 = _S52;
                sum_5 = sum_6;
                squares_0 = squares_1;
            }
            var _S54 : i32 = y_2 + i32(1);
            moved_1 = moved_2;
            motion_1 = motion_0;
            y_2 = _S54;
        }
        var _S55 : vec2<f32> = vec2<f32>(size_3);
        var ndc_2 : vec2<f32> = fullscreen_uv_to_ndc_0((vec2<f32>(texel_12) + vec2<f32>(0.5f)) / _S55);
        if((moved_1 > 0.0f))
        {
            carried_0 = (moved_1 >= (0.94999998807907104f * nearest_1));
        }
        else
        {
            carried_0 = false;
        }
        if(carried_0)
        {
            motion_0 = ndc_2 + motion_1;
        }
        else
        {
            motion_0 = temporal_place_0(frame_2, ndc_2, nearest_1);
        }
        if((any((((abs(motion_0)) > vec2<f32>(1.0f))))))
        {
            return alone_0;
        }
        var _S56 : vec4<f32> = temporal_history_0(fullscreen_ndc_to_uv_0(motion_0) * _S55, size_3, frame_2.exposure_3);
        last_1 = _S56;
        var _S57 : vec3<f32> = vec3<f32>(9.0f);
        var mean_2 : vec3<f32> = sum_5 / _S57;
        var history_1 : vec3<f32> = temporal_ycocg_0(_S56.xyz);
        var kept_0 : vec3<f32> = temporal_clip_0(history_1, mean_2, vec3<f32>(1.25f) * sqrt(max(squares_0 / _S57 - mean_2 * mean_2, _S48)));
        last_1[i32(3)] = temporal_frames_0(_S56.w, length(kept_0 - history_1), _S45, frame_2.frames_0);
        var _S58 : vec3<f32> = temporal_rgb_0(kept_0);
        last_1.x = _S58.x;
        last_1.y = _S58.y;
        last_1.z = _S58.z;
    }
    return vec4<f32>(hdr_safe_0(temporal_radiance_0(mix(last_1.xyz, reading_0.xyz, vec3<f32>((_S45 / last_1.w))), frame_2.exposure_3)), last_1.w);
}

fn Uncovered_over_0( radiance_3 : vec3<f32>,  texel_13 : vec2<i32>) -> vec3<f32>
{
    return radiance_3;
}

fn Pictures_sampled_1( texel_14 : vec2<i32>,  index_5 : i32) -> vec3<f32>
{
    return Uncovered_over_0(FourSamples_radiance_0(texel_14, index_5), texel_14);
}

fn temporal_pixel_1( texel_15 : vec2<i32>,  samples_2 : i32,  exposure_5 : f32) -> TemporalPixel_0
{
    var pixel_1 : TemporalPixel_0;
    pixel_1.apart_0 = false;
    var index_6 : i32 = i32(0);
    loop
    {
        if((index_6 < i32(4)))
        {
        }
        else
        {
            break;
        }
        var _S59 : i32 = index_6;
        var _S60 : bool = (index_6 < samples_2);
        var _S61 : vec3<f32>;
        if(_S60)
        {
            _S61 = temporal_shown_0(Pictures_sampled_1(texel_15, index_6), exposure_5);
        }
        else
        {
            _S61 = vec3<f32>(0.0f);
        }
        pixel_1.shown_0[_S59] = _S61;
        var _S62 : bool;
        if(pixel_1.apart_0)
        {
            _S62 = true;
        }
        else
        {
            if(_S60)
            {
                _S62 = (any(((pixel_1.shown_0[_S59]) != (pixel_1.shown_0[i32(0)]))));
            }
            else
            {
                _S62 = false;
            }
        }
        pixel_1.apart_0 = _S62;
        index_6 = index_6 + i32(1);
    }
    return pixel_1;
}

fn Pictures_last_1( texel_16 : vec2<i32>) -> vec4<f32>
{
    return last_texel_0(texel_16);
}

fn temporal_history_1( at_1 : vec2<f32>,  size_4 : vec2<i32>,  exposure_6 : f32) -> vec4<f32>
{
    var _S63 : vec2<f32> = at_1 - vec2<f32>(0.5f);
    var first_1 : vec2<f32> = floor(_S63);
    var f_1 : vec2<f32> = _S63 - first_1;
    var _S64 : vec2<f32> = vec2<f32>(0.60000002384185791f);
    var _S65 : vec2<f32> = _S64 * f_1;
    var _S66 : vec2<f32> = vec2<f32>(1.0f);
    var _S67 : vec2<f32> = vec2<f32>(1.3999999761581421f) * f_1;
    var _S68 : array<vec2<f32>, i32(4)> = array<vec2<f32>, i32(4)>( _S65 * (f_1 * (vec2<f32>(2.0f) - f_1) - _S66), _S66 + f_1 * f_1 * (_S67 - vec2<f32>(2.4000000953674316f)), f_1 * (_S64 + f_1 * (vec2<f32>(1.7999999523162842f) - _S67)), _S65 * f_1 * (f_1 - _S66) );
    var _S69 : vec4<f32> = vec4<f32>(0.0f);
    var _S70 : vec2<f32> = vec2<f32>(0.0f);
    var y_3 : i32 = i32(0);
    var sum_7 : vec4<f32> = _S69;
    var total_6 : vec2<f32> = _S70;
    loop
    {
        if((y_3 < i32(4)))
        {
        }
        else
        {
            break;
        }
        var x_3 : i32 = i32(0);
        var sum_8 : vec4<f32> = sum_7;
        var total_7 : vec2<f32> = total_6;
        loop
        {
            if((x_3 < i32(4)))
            {
            }
            else
            {
                break;
            }
            var across_1 : bool;
            if(x_3 == i32(1))
            {
                across_1 = true;
            }
            else
            {
                across_1 = x_3 == i32(2);
            }
            var down_1 : bool;
            if(y_3 == i32(1))
            {
                down_1 = true;
            }
            else
            {
                down_1 = y_3 == i32(2);
            }
            var _S71 : bool;
            if(!across_1)
            {
                _S71 = !down_1;
            }
            else
            {
                _S71 = false;
            }
            if(_S71)
            {
                x_3 = x_3 + i32(1);
                continue;
            }
            var weight_2 : f32 = _S68[x_3].x * _S68[y_3].y;
            var _S72 : bool;
            if(across_1)
            {
                _S72 = down_1;
            }
            else
            {
                _S72 = false;
            }
            var counted_1 : f32;
            if(_S72)
            {
                counted_1 = weight_2;
            }
            else
            {
                counted_1 = 0.0f;
            }
            var _S73 : vec2<i32> = vec2<i32>(i32(1));
            var _S74 : vec4<f32> = Pictures_last_1(clamp(vec2<i32>(first_1) + vec2<i32>(x_3, y_3) - _S73, vec2<i32>(i32(0)), size_4 - _S73));
            var total_8 : vec2<f32> = total_7 + vec2<f32>(weight_2, counted_1);
            sum_8 = sum_8 + vec4<f32>(vec3<f32>(weight_2) * temporal_shown_0(_S74.xyz, exposure_6), counted_1 * _S74.w);
            total_7 = total_8;
            x_3 = x_3 + i32(1);
        }
        y_3 = y_3 + i32(1);
        sum_7 = sum_8;
        total_6 = total_7;
    }
    return sum_7 / vec4<f32>(vec3<f32>(total_6.x), total_6.y);
}

fn Pictures_samples_1() -> i32
{
    return FourSamples_count_0();
}

fn temporal_reading_1( texel_17 : vec2<i32>,  size_5 : vec2<i32>,  scene_3 : vec2<i32>,  nearest_2 : vec2<i32>,  frame_3 : TemporalFrame_0) -> vec4<f32>
{
    var _S75 : vec2<f32> = vec2<f32>(0.5f);
    var _S76 : vec2<f32> = vec2<f32>(size_5);
    var _S77 : vec2<f32> = vec2<f32>(scene_3);
    var _S78 : vec2<f32> = (vec2<f32>(texel_17) + _S75) / _S76 * _S77;
    var _S79 : vec2<f32> = (fullscreen_ndc_to_uv_0(frame_3.jitter_0) - fullscreen_ndc_to_uv_0(vec2<f32>(0.0f))) * _S77;
    var _S80 : i32 = Pictures_samples_1();
    var _S81 : vec3<f32> = vec3<f32>(0.0f);
    var y_4 : i32 = i32(-1);
    var sum_9 : vec3<f32> = _S81;
    var total_9 : f32 = 0.0f;
    loop
    {
        if((y_4 <= i32(1)))
        {
        }
        else
        {
            break;
        }
        var x_4 : i32 = i32(-1);
        loop
        {
            if((x_4 <= i32(1)))
            {
            }
            else
            {
                break;
            }
            var other_2 : vec2<i32> = clamp(nearest_2 + vec2<i32>(x_4, y_4), vec2<i32>(i32(0)), scene_3 - vec2<i32>(i32(1)));
            var _S82 : TemporalPixel_0 = temporal_pixel_1(other_2, _S80, frame_3.exposure_3);
            var _S83 : i32;
            if(_S82.apart_0)
            {
                _S83 = _S80;
            }
            else
            {
                _S83 = i32(1);
            }
            var index_7 : i32 = i32(0);
            var sum_10 : vec3<f32> = sum_9;
            var total_10 : f32 = total_9;
            loop
            {
                if((index_7 < _S83))
                {
                }
                else
                {
                    break;
                }
                var off_1 : vec2<f32> = (vec2<f32>(other_2) + _S75 + temporal_sample_place_0(index_7, _S83) - _S79 - _S78) * _S76 / _S77;
                var weight_3 : f32 = exp(-2.2899999618530273f * dot(off_1, off_1)) / f32(_S83);
                var sum_11 : vec3<f32> = sum_10 + vec3<f32>(weight_3) * _S82.shown_0[index_7];
                var total_11 : f32 = total_10 + weight_3;
                index_7 = index_7 + i32(1);
                sum_10 = sum_11;
                total_10 = total_11;
            }
            x_4 = x_4 + i32(1);
            sum_9 = sum_10;
            total_9 = total_10;
        }
        y_4 = y_4 + i32(1);
    }
    return vec4<f32>(sum_9 / vec3<f32>(total_9), max(total_9, 0.0099999997764825821f));
}

fn Pictures_color_1( texel_18 : vec2<i32>) -> vec3<f32>
{
    var _S84 : vec3<i32> = vec3<i32>(texel_18, i32(0));
    return Uncovered_over_0((textureLoad((sceneTex_0), ((_S84)).xy, ((_S84)).z)).xyz, texel_18);
}

fn Pictures_depth_1( texel_19 : vec2<i32>) -> f32
{
    return scene_depth_at_0(texel_19);
}

fn Pictures_motion_1( texel_20 : vec2<i32>) -> vec2<f32>
{
    var _S85 : vec3<i32> = vec3<i32>(texel_20, i32(0));
    return (textureLoad((motionTex_0), ((_S85)).xy, ((_S85)).z).xy);
}

fn temporal_resolve_1( texel_21 : vec2<i32>,  size_6 : vec2<i32>,  scene_4 : vec2<i32>,  frame_4 : TemporalFrame_0) -> vec4<f32>
{
    var motion_2 : vec2<f32>;
    var carried_1 : bool;
    var whole_1 : bool = (all((scene_4 == size_6)));
    var center_1 : vec2<i32>;
    if(whole_1)
    {
        center_1 = texel_21;
    }
    else
    {
        center_1 = temporal_nearest_0(texel_21, size_6, scene_4, frame_4.jitter_0);
    }
    var _S86 : vec3<f32> = Pictures_color_1(center_1);
    var _S87 : vec4<f32> = vec4<f32>(temporal_shown_0(_S86, frame_4.exposure_3), 1.0f);
    var color_2 : vec3<f32>;
    var reading_1 : vec4<f32>;
    if(!whole_1)
    {
        var _S88 : vec4<f32> = temporal_reading_1(texel_21, size_6, scene_4, center_1, frame_4);
        color_2 = temporal_radiance_0(_S88.xyz, frame_4.exposure_3);
        reading_1 = _S88;
    }
    else
    {
        color_2 = _S86;
        reading_1 = _S87;
    }
    var _S89 : f32 = reading_1.w;
    var alone_1 : vec4<f32> = vec4<f32>(color_2, _S89);
    if(((frame_4.frames_0) < 1.0f))
    {
        return alone_1;
    }
    var last_2 : vec4<f32>;
    if(frame_4.held_0)
    {
        var _S90 : vec4<f32> = Pictures_last_1(texel_21);
        last_2 = _S90;
        last_2[i32(3)] = min(_S90.w + _S89, frame_4.frames_0);
        var _S91 : vec3<f32> = temporal_shown_0(last_2.xyz, frame_4.exposure_3);
        last_2.x = _S91.x;
        last_2.y = _S91.y;
        last_2.z = _S91.z;
    }
    else
    {
        var _S92 : vec3<f32> = vec3<f32>(0.0f);
        var _S93 : vec2<f32> = vec2<f32>(0.0f);
        var nearest_3 : f32 = 0.0f;
        var moved_3 : f32 = 0.0f;
        var motion_3 : vec2<f32> = _S93;
        var y_5 : i32 = i32(-1);
        var sum_12 : vec3<f32> = _S92;
        var squares_2 : vec3<f32> = _S92;
        loop
        {
            if((y_5 <= i32(1)))
            {
            }
            else
            {
                break;
            }
            var moved_4 : f32 = moved_3;
            motion_2 = motion_3;
            var x_5 : i32 = i32(-1);
            loop
            {
                if((x_5 <= i32(1)))
                {
                }
                else
                {
                    break;
                }
                var other_3 : vec2<i32> = clamp(center_1 + vec2<i32>(x_5, y_5), vec2<i32>(i32(0)), scene_4 - vec2<i32>(i32(1)));
                var around_1 : vec3<f32> = temporal_ycocg_0(temporal_shown_0(Pictures_color_1(other_3), frame_4.exposure_3));
                var sum_13 : vec3<f32> = sum_12 + around_1;
                var squares_3 : vec3<f32> = squares_2 + around_1 * around_1;
                var _S94 : f32 = Pictures_depth_1(other_3);
                var _S95 : f32 = max(nearest_3, _S94);
                if(!frame_4.moves_0)
                {
                    carried_1 = true;
                }
                else
                {
                    carried_1 = (_S94 <= moved_4);
                }
                if(carried_1)
                {
                    var _S96 : i32 = x_5 + i32(1);
                    nearest_3 = _S95;
                    x_5 = _S96;
                    sum_12 = sum_13;
                    squares_2 = squares_3;
                    continue;
                }
                var _S97 : vec2<f32> = Pictures_motion_1(other_3);
                if(((_S97.x) >= 64.0f))
                {
                    var _S96 : i32 = x_5 + i32(1);
                    nearest_3 = _S95;
                    x_5 = _S96;
                    sum_12 = sum_13;
                    squares_2 = squares_3;
                    continue;
                }
                moved_4 = _S94;
                motion_2 = _S97;
                var _S96 : i32 = x_5 + i32(1);
                nearest_3 = _S95;
                x_5 = _S96;
                sum_12 = sum_13;
                squares_2 = squares_3;
            }
            var _S98 : i32 = y_5 + i32(1);
            moved_3 = moved_4;
            motion_3 = motion_2;
            y_5 = _S98;
        }
        var _S99 : vec2<f32> = vec2<f32>(size_6);
        var ndc_3 : vec2<f32> = fullscreen_uv_to_ndc_0((vec2<f32>(texel_21) + vec2<f32>(0.5f)) / _S99);
        if((moved_3 > 0.0f))
        {
            carried_1 = (moved_3 >= (0.94999998807907104f * nearest_3));
        }
        else
        {
            carried_1 = false;
        }
        if(carried_1)
        {
            motion_2 = ndc_3 + motion_3;
        }
        else
        {
            motion_2 = temporal_place_0(frame_4, ndc_3, nearest_3);
        }
        if((any((((abs(motion_2)) > vec2<f32>(1.0f))))))
        {
            return alone_1;
        }
        var _S100 : vec4<f32> = temporal_history_1(fullscreen_ndc_to_uv_0(motion_2) * _S99, size_6, frame_4.exposure_3);
        last_2 = _S100;
        var _S101 : vec3<f32> = vec3<f32>(9.0f);
        var mean_3 : vec3<f32> = sum_12 / _S101;
        var history_2 : vec3<f32> = temporal_ycocg_0(_S100.xyz);
        var kept_1 : vec3<f32> = temporal_clip_0(history_2, mean_3, vec3<f32>(1.25f) * sqrt(max(squares_2 / _S101 - mean_3 * mean_3, _S92)));
        last_2[i32(3)] = temporal_frames_0(_S100.w, length(kept_1 - history_2), _S89, frame_4.frames_0);
        var _S102 : vec3<f32> = temporal_rgb_0(kept_1);
        last_2.x = _S102.x;
        last_2.y = _S102.y;
        last_2.z = _S102.z;
    }
    return vec4<f32>(hdr_safe_0(temporal_radiance_0(mix(last_2.xyz, reading_1.xyz, vec3<f32>((_S89 / last_2.w))), frame_4.exposure_3)), last_2.w);
}

fn OneSample_radiance_0( texel_22 : vec2<i32>,  index_8 : i32) -> vec3<f32>
{
    var _S103 : vec3<i32> = vec3<i32>(texel_22, i32(0));
    return (textureLoad((sceneTex_0), ((_S103)).xy, ((_S103)).z)).xyz;
}

fn Pictures_sampled_2( texel_23 : vec2<i32>,  index_9 : i32) -> vec3<f32>
{
    return Clouded_over_0(OneSample_radiance_0(texel_23, index_9), texel_23);
}

fn temporal_pixel_2( texel_24 : vec2<i32>,  samples_3 : i32,  exposure_7 : f32) -> TemporalPixel_0
{
    var pixel_2 : TemporalPixel_0;
    pixel_2.apart_0 = false;
    var index_10 : i32 = i32(0);
    loop
    {
        if((index_10 < i32(4)))
        {
        }
        else
        {
            break;
        }
        var _S104 : i32 = index_10;
        var _S105 : bool = (index_10 < samples_3);
        var _S106 : vec3<f32>;
        if(_S105)
        {
            _S106 = temporal_shown_0(Pictures_sampled_2(texel_24, index_10), exposure_7);
        }
        else
        {
            _S106 = vec3<f32>(0.0f);
        }
        pixel_2.shown_0[_S104] = _S106;
        var _S107 : bool;
        if(pixel_2.apart_0)
        {
            _S107 = true;
        }
        else
        {
            if(_S105)
            {
                _S107 = (any(((pixel_2.shown_0[_S104]) != (pixel_2.shown_0[i32(0)]))));
            }
            else
            {
                _S107 = false;
            }
        }
        pixel_2.apart_0 = _S107;
        index_10 = index_10 + i32(1);
    }
    return pixel_2;
}

fn Pictures_last_2( texel_25 : vec2<i32>) -> vec4<f32>
{
    return last_texel_0(texel_25);
}

fn temporal_history_2( at_2 : vec2<f32>,  size_7 : vec2<i32>,  exposure_8 : f32) -> vec4<f32>
{
    var _S108 : vec2<f32> = at_2 - vec2<f32>(0.5f);
    var first_2 : vec2<f32> = floor(_S108);
    var f_2 : vec2<f32> = _S108 - first_2;
    var _S109 : vec2<f32> = vec2<f32>(0.60000002384185791f);
    var _S110 : vec2<f32> = _S109 * f_2;
    var _S111 : vec2<f32> = vec2<f32>(1.0f);
    var _S112 : vec2<f32> = vec2<f32>(1.3999999761581421f) * f_2;
    var _S113 : array<vec2<f32>, i32(4)> = array<vec2<f32>, i32(4)>( _S110 * (f_2 * (vec2<f32>(2.0f) - f_2) - _S111), _S111 + f_2 * f_2 * (_S112 - vec2<f32>(2.4000000953674316f)), f_2 * (_S109 + f_2 * (vec2<f32>(1.7999999523162842f) - _S112)), _S110 * f_2 * (f_2 - _S111) );
    var _S114 : vec4<f32> = vec4<f32>(0.0f);
    var _S115 : vec2<f32> = vec2<f32>(0.0f);
    var y_6 : i32 = i32(0);
    var sum_14 : vec4<f32> = _S114;
    var total_12 : vec2<f32> = _S115;
    loop
    {
        if((y_6 < i32(4)))
        {
        }
        else
        {
            break;
        }
        var x_6 : i32 = i32(0);
        var sum_15 : vec4<f32> = sum_14;
        var total_13 : vec2<f32> = total_12;
        loop
        {
            if((x_6 < i32(4)))
            {
            }
            else
            {
                break;
            }
            var across_2 : bool;
            if(x_6 == i32(1))
            {
                across_2 = true;
            }
            else
            {
                across_2 = x_6 == i32(2);
            }
            var down_2 : bool;
            if(y_6 == i32(1))
            {
                down_2 = true;
            }
            else
            {
                down_2 = y_6 == i32(2);
            }
            var _S116 : bool;
            if(!across_2)
            {
                _S116 = !down_2;
            }
            else
            {
                _S116 = false;
            }
            if(_S116)
            {
                x_6 = x_6 + i32(1);
                continue;
            }
            var weight_4 : f32 = _S113[x_6].x * _S113[y_6].y;
            var _S117 : bool;
            if(across_2)
            {
                _S117 = down_2;
            }
            else
            {
                _S117 = false;
            }
            var counted_2 : f32;
            if(_S117)
            {
                counted_2 = weight_4;
            }
            else
            {
                counted_2 = 0.0f;
            }
            var _S118 : vec2<i32> = vec2<i32>(i32(1));
            var _S119 : vec4<f32> = Pictures_last_2(clamp(vec2<i32>(first_2) + vec2<i32>(x_6, y_6) - _S118, vec2<i32>(i32(0)), size_7 - _S118));
            var total_14 : vec2<f32> = total_13 + vec2<f32>(weight_4, counted_2);
            sum_15 = sum_15 + vec4<f32>(vec3<f32>(weight_4) * temporal_shown_0(_S119.xyz, exposure_8), counted_2 * _S119.w);
            total_13 = total_14;
            x_6 = x_6 + i32(1);
        }
        y_6 = y_6 + i32(1);
        sum_14 = sum_15;
        total_12 = total_13;
    }
    return sum_14 / vec4<f32>(vec3<f32>(total_12.x), total_12.y);
}

fn OneSample_count_0() -> i32
{
    return i32(1);
}

fn Pictures_samples_2() -> i32
{
    return OneSample_count_0();
}

fn temporal_reading_2( texel_26 : vec2<i32>,  size_8 : vec2<i32>,  scene_5 : vec2<i32>,  nearest_4 : vec2<i32>,  frame_5 : TemporalFrame_0) -> vec4<f32>
{
    var _S120 : vec2<f32> = vec2<f32>(0.5f);
    var _S121 : vec2<f32> = vec2<f32>(size_8);
    var _S122 : vec2<f32> = vec2<f32>(scene_5);
    var _S123 : vec2<f32> = (vec2<f32>(texel_26) + _S120) / _S121 * _S122;
    var _S124 : vec2<f32> = (fullscreen_ndc_to_uv_0(frame_5.jitter_0) - fullscreen_ndc_to_uv_0(vec2<f32>(0.0f))) * _S122;
    var _S125 : i32 = Pictures_samples_2();
    var _S126 : vec3<f32> = vec3<f32>(0.0f);
    var y_7 : i32 = i32(-1);
    var sum_16 : vec3<f32> = _S126;
    var total_15 : f32 = 0.0f;
    loop
    {
        if((y_7 <= i32(1)))
        {
        }
        else
        {
            break;
        }
        var x_7 : i32 = i32(-1);
        loop
        {
            if((x_7 <= i32(1)))
            {
            }
            else
            {
                break;
            }
            var other_4 : vec2<i32> = clamp(nearest_4 + vec2<i32>(x_7, y_7), vec2<i32>(i32(0)), scene_5 - vec2<i32>(i32(1)));
            var _S127 : TemporalPixel_0 = temporal_pixel_2(other_4, _S125, frame_5.exposure_3);
            var _S128 : i32;
            if(_S127.apart_0)
            {
                _S128 = _S125;
            }
            else
            {
                _S128 = i32(1);
            }
            var index_11 : i32 = i32(0);
            var sum_17 : vec3<f32> = sum_16;
            var total_16 : f32 = total_15;
            loop
            {
                if((index_11 < _S128))
                {
                }
                else
                {
                    break;
                }
                var off_2 : vec2<f32> = (vec2<f32>(other_4) + _S120 + temporal_sample_place_0(index_11, _S128) - _S124 - _S123) * _S121 / _S122;
                var weight_5 : f32 = exp(-2.2899999618530273f * dot(off_2, off_2)) / f32(_S128);
                var sum_18 : vec3<f32> = sum_17 + vec3<f32>(weight_5) * _S127.shown_0[index_11];
                var total_17 : f32 = total_16 + weight_5;
                index_11 = index_11 + i32(1);
                sum_17 = sum_18;
                total_16 = total_17;
            }
            x_7 = x_7 + i32(1);
            sum_16 = sum_17;
            total_15 = total_16;
        }
        y_7 = y_7 + i32(1);
    }
    return vec4<f32>(sum_16 / vec3<f32>(total_15), max(total_15, 0.0099999997764825821f));
}

fn Pictures_color_2( texel_27 : vec2<i32>) -> vec3<f32>
{
    var _S129 : vec3<i32> = vec3<i32>(texel_27, i32(0));
    return Clouded_over_0((textureLoad((sceneTex_0), ((_S129)).xy, ((_S129)).z)).xyz, texel_27);
}

fn Pictures_depth_2( texel_28 : vec2<i32>) -> f32
{
    return scene_depth_at_0(texel_28);
}

fn Pictures_motion_2( texel_29 : vec2<i32>) -> vec2<f32>
{
    var _S130 : vec3<i32> = vec3<i32>(texel_29, i32(0));
    return (textureLoad((motionTex_0), ((_S130)).xy, ((_S130)).z).xy);
}

fn temporal_resolve_2( texel_30 : vec2<i32>,  size_9 : vec2<i32>,  scene_6 : vec2<i32>,  frame_6 : TemporalFrame_0) -> vec4<f32>
{
    var motion_4 : vec2<f32>;
    var carried_2 : bool;
    var whole_2 : bool = (all((scene_6 == size_9)));
    var center_2 : vec2<i32>;
    if(whole_2)
    {
        center_2 = texel_30;
    }
    else
    {
        center_2 = temporal_nearest_0(texel_30, size_9, scene_6, frame_6.jitter_0);
    }
    var _S131 : vec3<f32> = Pictures_color_2(center_2);
    var _S132 : vec4<f32> = vec4<f32>(temporal_shown_0(_S131, frame_6.exposure_3), 1.0f);
    var color_3 : vec3<f32>;
    var reading_2 : vec4<f32>;
    if(!whole_2)
    {
        var _S133 : vec4<f32> = temporal_reading_2(texel_30, size_9, scene_6, center_2, frame_6);
        color_3 = temporal_radiance_0(_S133.xyz, frame_6.exposure_3);
        reading_2 = _S133;
    }
    else
    {
        color_3 = _S131;
        reading_2 = _S132;
    }
    var _S134 : f32 = reading_2.w;
    var alone_2 : vec4<f32> = vec4<f32>(color_3, _S134);
    if(((frame_6.frames_0) < 1.0f))
    {
        return alone_2;
    }
    var last_3 : vec4<f32>;
    if(frame_6.held_0)
    {
        var _S135 : vec4<f32> = Pictures_last_2(texel_30);
        last_3 = _S135;
        last_3[i32(3)] = min(_S135.w + _S134, frame_6.frames_0);
        var _S136 : vec3<f32> = temporal_shown_0(last_3.xyz, frame_6.exposure_3);
        last_3.x = _S136.x;
        last_3.y = _S136.y;
        last_3.z = _S136.z;
    }
    else
    {
        var _S137 : vec3<f32> = vec3<f32>(0.0f);
        var _S138 : vec2<f32> = vec2<f32>(0.0f);
        var nearest_5 : f32 = 0.0f;
        var moved_5 : f32 = 0.0f;
        var motion_5 : vec2<f32> = _S138;
        var y_8 : i32 = i32(-1);
        var sum_19 : vec3<f32> = _S137;
        var squares_4 : vec3<f32> = _S137;
        loop
        {
            if((y_8 <= i32(1)))
            {
            }
            else
            {
                break;
            }
            var moved_6 : f32 = moved_5;
            motion_4 = motion_5;
            var x_8 : i32 = i32(-1);
            loop
            {
                if((x_8 <= i32(1)))
                {
                }
                else
                {
                    break;
                }
                var other_5 : vec2<i32> = clamp(center_2 + vec2<i32>(x_8, y_8), vec2<i32>(i32(0)), scene_6 - vec2<i32>(i32(1)));
                var around_2 : vec3<f32> = temporal_ycocg_0(temporal_shown_0(Pictures_color_2(other_5), frame_6.exposure_3));
                var sum_20 : vec3<f32> = sum_19 + around_2;
                var squares_5 : vec3<f32> = squares_4 + around_2 * around_2;
                var _S139 : f32 = Pictures_depth_2(other_5);
                var _S140 : f32 = max(nearest_5, _S139);
                if(!frame_6.moves_0)
                {
                    carried_2 = true;
                }
                else
                {
                    carried_2 = (_S139 <= moved_6);
                }
                if(carried_2)
                {
                    var _S141 : i32 = x_8 + i32(1);
                    nearest_5 = _S140;
                    x_8 = _S141;
                    sum_19 = sum_20;
                    squares_4 = squares_5;
                    continue;
                }
                var _S142 : vec2<f32> = Pictures_motion_2(other_5);
                if(((_S142.x) >= 64.0f))
                {
                    var _S141 : i32 = x_8 + i32(1);
                    nearest_5 = _S140;
                    x_8 = _S141;
                    sum_19 = sum_20;
                    squares_4 = squares_5;
                    continue;
                }
                moved_6 = _S139;
                motion_4 = _S142;
                var _S141 : i32 = x_8 + i32(1);
                nearest_5 = _S140;
                x_8 = _S141;
                sum_19 = sum_20;
                squares_4 = squares_5;
            }
            var _S143 : i32 = y_8 + i32(1);
            moved_5 = moved_6;
            motion_5 = motion_4;
            y_8 = _S143;
        }
        var _S144 : vec2<f32> = vec2<f32>(size_9);
        var ndc_4 : vec2<f32> = fullscreen_uv_to_ndc_0((vec2<f32>(texel_30) + vec2<f32>(0.5f)) / _S144);
        if((moved_5 > 0.0f))
        {
            carried_2 = (moved_5 >= (0.94999998807907104f * nearest_5));
        }
        else
        {
            carried_2 = false;
        }
        if(carried_2)
        {
            motion_4 = ndc_4 + motion_5;
        }
        else
        {
            motion_4 = temporal_place_0(frame_6, ndc_4, nearest_5);
        }
        if((any((((abs(motion_4)) > vec2<f32>(1.0f))))))
        {
            return alone_2;
        }
        var _S145 : vec4<f32> = temporal_history_2(fullscreen_ndc_to_uv_0(motion_4) * _S144, size_9, frame_6.exposure_3);
        last_3 = _S145;
        var _S146 : vec3<f32> = vec3<f32>(9.0f);
        var mean_4 : vec3<f32> = sum_19 / _S146;
        var history_3 : vec3<f32> = temporal_ycocg_0(_S145.xyz);
        var kept_2 : vec3<f32> = temporal_clip_0(history_3, mean_4, vec3<f32>(1.25f) * sqrt(max(squares_4 / _S146 - mean_4 * mean_4, _S137)));
        last_3[i32(3)] = temporal_frames_0(_S145.w, length(kept_2 - history_3), _S134, frame_6.frames_0);
        var _S147 : vec3<f32> = temporal_rgb_0(kept_2);
        last_3.x = _S147.x;
        last_3.y = _S147.y;
        last_3.z = _S147.z;
    }
    return vec4<f32>(hdr_safe_0(temporal_radiance_0(mix(last_3.xyz, reading_2.xyz, vec3<f32>((_S134 / last_3.w))), frame_6.exposure_3)), last_3.w);
}

fn Pictures_sampled_3( texel_31 : vec2<i32>,  index_12 : i32) -> vec3<f32>
{
    return Uncovered_over_0(OneSample_radiance_0(texel_31, index_12), texel_31);
}

fn temporal_pixel_3( texel_32 : vec2<i32>,  samples_4 : i32,  exposure_9 : f32) -> TemporalPixel_0
{
    var pixel_3 : TemporalPixel_0;
    pixel_3.apart_0 = false;
    var index_13 : i32 = i32(0);
    loop
    {
        if((index_13 < i32(4)))
        {
        }
        else
        {
            break;
        }
        var _S148 : i32 = index_13;
        var _S149 : bool = (index_13 < samples_4);
        var _S150 : vec3<f32>;
        if(_S149)
        {
            _S150 = temporal_shown_0(Pictures_sampled_3(texel_32, index_13), exposure_9);
        }
        else
        {
            _S150 = vec3<f32>(0.0f);
        }
        pixel_3.shown_0[_S148] = _S150;
        var _S151 : bool;
        if(pixel_3.apart_0)
        {
            _S151 = true;
        }
        else
        {
            if(_S149)
            {
                _S151 = (any(((pixel_3.shown_0[_S148]) != (pixel_3.shown_0[i32(0)]))));
            }
            else
            {
                _S151 = false;
            }
        }
        pixel_3.apart_0 = _S151;
        index_13 = index_13 + i32(1);
    }
    return pixel_3;
}

fn Pictures_last_3( texel_33 : vec2<i32>) -> vec4<f32>
{
    return last_texel_0(texel_33);
}

fn temporal_history_3( at_3 : vec2<f32>,  size_10 : vec2<i32>,  exposure_10 : f32) -> vec4<f32>
{
    var _S152 : vec2<f32> = at_3 - vec2<f32>(0.5f);
    var first_3 : vec2<f32> = floor(_S152);
    var f_3 : vec2<f32> = _S152 - first_3;
    var _S153 : vec2<f32> = vec2<f32>(0.60000002384185791f);
    var _S154 : vec2<f32> = _S153 * f_3;
    var _S155 : vec2<f32> = vec2<f32>(1.0f);
    var _S156 : vec2<f32> = vec2<f32>(1.3999999761581421f) * f_3;
    var _S157 : array<vec2<f32>, i32(4)> = array<vec2<f32>, i32(4)>( _S154 * (f_3 * (vec2<f32>(2.0f) - f_3) - _S155), _S155 + f_3 * f_3 * (_S156 - vec2<f32>(2.4000000953674316f)), f_3 * (_S153 + f_3 * (vec2<f32>(1.7999999523162842f) - _S156)), _S154 * f_3 * (f_3 - _S155) );
    var _S158 : vec4<f32> = vec4<f32>(0.0f);
    var _S159 : vec2<f32> = vec2<f32>(0.0f);
    var y_9 : i32 = i32(0);
    var sum_21 : vec4<f32> = _S158;
    var total_18 : vec2<f32> = _S159;
    loop
    {
        if((y_9 < i32(4)))
        {
        }
        else
        {
            break;
        }
        var x_9 : i32 = i32(0);
        var sum_22 : vec4<f32> = sum_21;
        var total_19 : vec2<f32> = total_18;
        loop
        {
            if((x_9 < i32(4)))
            {
            }
            else
            {
                break;
            }
            var across_3 : bool;
            if(x_9 == i32(1))
            {
                across_3 = true;
            }
            else
            {
                across_3 = x_9 == i32(2);
            }
            var down_3 : bool;
            if(y_9 == i32(1))
            {
                down_3 = true;
            }
            else
            {
                down_3 = y_9 == i32(2);
            }
            var _S160 : bool;
            if(!across_3)
            {
                _S160 = !down_3;
            }
            else
            {
                _S160 = false;
            }
            if(_S160)
            {
                x_9 = x_9 + i32(1);
                continue;
            }
            var weight_6 : f32 = _S157[x_9].x * _S157[y_9].y;
            var _S161 : bool;
            if(across_3)
            {
                _S161 = down_3;
            }
            else
            {
                _S161 = false;
            }
            var counted_3 : f32;
            if(_S161)
            {
                counted_3 = weight_6;
            }
            else
            {
                counted_3 = 0.0f;
            }
            var _S162 : vec2<i32> = vec2<i32>(i32(1));
            var _S163 : vec4<f32> = Pictures_last_3(clamp(vec2<i32>(first_3) + vec2<i32>(x_9, y_9) - _S162, vec2<i32>(i32(0)), size_10 - _S162));
            var total_20 : vec2<f32> = total_19 + vec2<f32>(weight_6, counted_3);
            sum_22 = sum_22 + vec4<f32>(vec3<f32>(weight_6) * temporal_shown_0(_S163.xyz, exposure_10), counted_3 * _S163.w);
            total_19 = total_20;
            x_9 = x_9 + i32(1);
        }
        y_9 = y_9 + i32(1);
        sum_21 = sum_22;
        total_18 = total_19;
    }
    return sum_21 / vec4<f32>(vec3<f32>(total_18.x), total_18.y);
}

fn Pictures_samples_3() -> i32
{
    return OneSample_count_0();
}

fn temporal_reading_3( texel_34 : vec2<i32>,  size_11 : vec2<i32>,  scene_7 : vec2<i32>,  nearest_6 : vec2<i32>,  frame_7 : TemporalFrame_0) -> vec4<f32>
{
    var _S164 : vec2<f32> = vec2<f32>(0.5f);
    var _S165 : vec2<f32> = vec2<f32>(size_11);
    var _S166 : vec2<f32> = vec2<f32>(scene_7);
    var _S167 : vec2<f32> = (vec2<f32>(texel_34) + _S164) / _S165 * _S166;
    var _S168 : vec2<f32> = (fullscreen_ndc_to_uv_0(frame_7.jitter_0) - fullscreen_ndc_to_uv_0(vec2<f32>(0.0f))) * _S166;
    var _S169 : i32 = Pictures_samples_3();
    var _S170 : vec3<f32> = vec3<f32>(0.0f);
    var y_10 : i32 = i32(-1);
    var sum_23 : vec3<f32> = _S170;
    var total_21 : f32 = 0.0f;
    loop
    {
        if((y_10 <= i32(1)))
        {
        }
        else
        {
            break;
        }
        var x_10 : i32 = i32(-1);
        loop
        {
            if((x_10 <= i32(1)))
            {
            }
            else
            {
                break;
            }
            var other_6 : vec2<i32> = clamp(nearest_6 + vec2<i32>(x_10, y_10), vec2<i32>(i32(0)), scene_7 - vec2<i32>(i32(1)));
            var _S171 : TemporalPixel_0 = temporal_pixel_3(other_6, _S169, frame_7.exposure_3);
            var _S172 : i32;
            if(_S171.apart_0)
            {
                _S172 = _S169;
            }
            else
            {
                _S172 = i32(1);
            }
            var index_14 : i32 = i32(0);
            var sum_24 : vec3<f32> = sum_23;
            var total_22 : f32 = total_21;
            loop
            {
                if((index_14 < _S172))
                {
                }
                else
                {
                    break;
                }
                var off_3 : vec2<f32> = (vec2<f32>(other_6) + _S164 + temporal_sample_place_0(index_14, _S172) - _S168 - _S167) * _S165 / _S166;
                var weight_7 : f32 = exp(-2.2899999618530273f * dot(off_3, off_3)) / f32(_S172);
                var sum_25 : vec3<f32> = sum_24 + vec3<f32>(weight_7) * _S171.shown_0[index_14];
                var total_23 : f32 = total_22 + weight_7;
                index_14 = index_14 + i32(1);
                sum_24 = sum_25;
                total_22 = total_23;
            }
            x_10 = x_10 + i32(1);
            sum_23 = sum_24;
            total_21 = total_22;
        }
        y_10 = y_10 + i32(1);
    }
    return vec4<f32>(sum_23 / vec3<f32>(total_21), max(total_21, 0.0099999997764825821f));
}

fn Pictures_color_3( texel_35 : vec2<i32>) -> vec3<f32>
{
    var _S173 : vec3<i32> = vec3<i32>(texel_35, i32(0));
    return Uncovered_over_0((textureLoad((sceneTex_0), ((_S173)).xy, ((_S173)).z)).xyz, texel_35);
}

fn Pictures_depth_3( texel_36 : vec2<i32>) -> f32
{
    return scene_depth_at_0(texel_36);
}

fn Pictures_motion_3( texel_37 : vec2<i32>) -> vec2<f32>
{
    var _S174 : vec3<i32> = vec3<i32>(texel_37, i32(0));
    return (textureLoad((motionTex_0), ((_S174)).xy, ((_S174)).z).xy);
}

fn temporal_resolve_3( texel_38 : vec2<i32>,  size_12 : vec2<i32>,  scene_8 : vec2<i32>,  frame_8 : TemporalFrame_0) -> vec4<f32>
{
    var motion_6 : vec2<f32>;
    var carried_3 : bool;
    var whole_3 : bool = (all((scene_8 == size_12)));
    var center_3 : vec2<i32>;
    if(whole_3)
    {
        center_3 = texel_38;
    }
    else
    {
        center_3 = temporal_nearest_0(texel_38, size_12, scene_8, frame_8.jitter_0);
    }
    var _S175 : vec3<f32> = Pictures_color_3(center_3);
    var _S176 : vec4<f32> = vec4<f32>(temporal_shown_0(_S175, frame_8.exposure_3), 1.0f);
    var color_4 : vec3<f32>;
    var reading_3 : vec4<f32>;
    if(!whole_3)
    {
        var _S177 : vec4<f32> = temporal_reading_3(texel_38, size_12, scene_8, center_3, frame_8);
        color_4 = temporal_radiance_0(_S177.xyz, frame_8.exposure_3);
        reading_3 = _S177;
    }
    else
    {
        color_4 = _S175;
        reading_3 = _S176;
    }
    var _S178 : f32 = reading_3.w;
    var alone_3 : vec4<f32> = vec4<f32>(color_4, _S178);
    if(((frame_8.frames_0) < 1.0f))
    {
        return alone_3;
    }
    var last_4 : vec4<f32>;
    if(frame_8.held_0)
    {
        var _S179 : vec4<f32> = Pictures_last_3(texel_38);
        last_4 = _S179;
        last_4[i32(3)] = min(_S179.w + _S178, frame_8.frames_0);
        var _S180 : vec3<f32> = temporal_shown_0(last_4.xyz, frame_8.exposure_3);
        last_4.x = _S180.x;
        last_4.y = _S180.y;
        last_4.z = _S180.z;
    }
    else
    {
        var _S181 : vec3<f32> = vec3<f32>(0.0f);
        var _S182 : vec2<f32> = vec2<f32>(0.0f);
        var nearest_7 : f32 = 0.0f;
        var moved_7 : f32 = 0.0f;
        var motion_7 : vec2<f32> = _S182;
        var y_11 : i32 = i32(-1);
        var sum_26 : vec3<f32> = _S181;
        var squares_6 : vec3<f32> = _S181;
        loop
        {
            if((y_11 <= i32(1)))
            {
            }
            else
            {
                break;
            }
            var moved_8 : f32 = moved_7;
            motion_6 = motion_7;
            var x_11 : i32 = i32(-1);
            loop
            {
                if((x_11 <= i32(1)))
                {
                }
                else
                {
                    break;
                }
                var other_7 : vec2<i32> = clamp(center_3 + vec2<i32>(x_11, y_11), vec2<i32>(i32(0)), scene_8 - vec2<i32>(i32(1)));
                var around_3 : vec3<f32> = temporal_ycocg_0(temporal_shown_0(Pictures_color_3(other_7), frame_8.exposure_3));
                var sum_27 : vec3<f32> = sum_26 + around_3;
                var squares_7 : vec3<f32> = squares_6 + around_3 * around_3;
                var _S183 : f32 = Pictures_depth_3(other_7);
                var _S184 : f32 = max(nearest_7, _S183);
                if(!frame_8.moves_0)
                {
                    carried_3 = true;
                }
                else
                {
                    carried_3 = (_S183 <= moved_8);
                }
                if(carried_3)
                {
                    var _S185 : i32 = x_11 + i32(1);
                    nearest_7 = _S184;
                    x_11 = _S185;
                    sum_26 = sum_27;
                    squares_6 = squares_7;
                    continue;
                }
                var _S186 : vec2<f32> = Pictures_motion_3(other_7);
                if(((_S186.x) >= 64.0f))
                {
                    var _S185 : i32 = x_11 + i32(1);
                    nearest_7 = _S184;
                    x_11 = _S185;
                    sum_26 = sum_27;
                    squares_6 = squares_7;
                    continue;
                }
                moved_8 = _S183;
                motion_6 = _S186;
                var _S185 : i32 = x_11 + i32(1);
                nearest_7 = _S184;
                x_11 = _S185;
                sum_26 = sum_27;
                squares_6 = squares_7;
            }
            var _S187 : i32 = y_11 + i32(1);
            moved_7 = moved_8;
            motion_7 = motion_6;
            y_11 = _S187;
        }
        var _S188 : vec2<f32> = vec2<f32>(size_12);
        var ndc_5 : vec2<f32> = fullscreen_uv_to_ndc_0((vec2<f32>(texel_38) + vec2<f32>(0.5f)) / _S188);
        if((moved_7 > 0.0f))
        {
            carried_3 = (moved_7 >= (0.94999998807907104f * nearest_7));
        }
        else
        {
            carried_3 = false;
        }
        if(carried_3)
        {
            motion_6 = ndc_5 + motion_7;
        }
        else
        {
            motion_6 = temporal_place_0(frame_8, ndc_5, nearest_7);
        }
        if((any((((abs(motion_6)) > vec2<f32>(1.0f))))))
        {
            return alone_3;
        }
        var _S189 : vec4<f32> = temporal_history_3(fullscreen_ndc_to_uv_0(motion_6) * _S188, size_12, frame_8.exposure_3);
        last_4 = _S189;
        var _S190 : vec3<f32> = vec3<f32>(9.0f);
        var mean_5 : vec3<f32> = sum_26 / _S190;
        var history_4 : vec3<f32> = temporal_ycocg_0(_S189.xyz);
        var kept_3 : vec3<f32> = temporal_clip_0(history_4, mean_5, vec3<f32>(1.25f) * sqrt(max(squares_6 / _S190 - mean_5 * mean_5, _S181)));
        last_4[i32(3)] = temporal_frames_0(_S189.w, length(kept_3 - history_4), _S178, frame_8.frames_0);
        var _S191 : vec3<f32> = temporal_rgb_0(kept_3);
        last_4.x = _S191.x;
        last_4.y = _S191.y;
        last_4.z = _S191.z;
    }
    return vec4<f32>(hdr_safe_0(temporal_radiance_0(mix(last_4.xyz, reading_3.xyz, vec3<f32>((_S178 / last_4.w))), frame_8.exposure_3)), last_4.w);
}

fn exposure_scale_0( ev_0 : f32) -> f32
{
    return exp2(ev_0);
}

fn temporal_stored_0( radiance_4 : vec3<f32>) -> vec3<f32>
{
    return (bitcast<vec3<f32>>(((((bitcast<vec3<u32>>((radiance_4))) + vec3<u32>(u32(4096))) & (vec3<u32>(u32(4294959104)))))));
}

fn resolve_0( position_0 : vec2<f32>) -> vec4<f32>
{
    var w_0 : u32;
    var h_0 : u32;
    {var dim = textureDimensions((sceneTex_0));((w_0)) = dim.x;((h_0)) = dim.y;};
    var wide_0 : u32;
    var high_0 : u32;
    {var dim = textureDimensions((lastTex_0));((wide_0)) = dim.x;((high_0)) = dim.y;};
    var frame_9 : TemporalFrame_0;
    frame_9.reprojection_1 = mat4x4<f32>(temporalUniforms_0.reprojection_0.data_0[i32(0)][i32(0)], temporalUniforms_0.reprojection_0.data_0[i32(1)][i32(0)], temporalUniforms_0.reprojection_0.data_0[i32(2)][i32(0)], temporalUniforms_0.reprojection_0.data_0[i32(3)][i32(0)], temporalUniforms_0.reprojection_0.data_0[i32(0)][i32(1)], temporalUniforms_0.reprojection_0.data_0[i32(1)][i32(1)], temporalUniforms_0.reprojection_0.data_0[i32(2)][i32(1)], temporalUniforms_0.reprojection_0.data_0[i32(3)][i32(1)], temporalUniforms_0.reprojection_0.data_0[i32(0)][i32(2)], temporalUniforms_0.reprojection_0.data_0[i32(1)][i32(2)], temporalUniforms_0.reprojection_0.data_0[i32(2)][i32(2)], temporalUniforms_0.reprojection_0.data_0[i32(3)][i32(2)], temporalUniforms_0.reprojection_0.data_0[i32(0)][i32(3)], temporalUniforms_0.reprojection_0.data_0[i32(1)][i32(3)], temporalUniforms_0.reprojection_0.data_0[i32(2)][i32(3)], temporalUniforms_0.reprojection_0.data_0[i32(3)][i32(3)]);
    frame_9.jitter_0 = temporalUniforms_0.view_0.xy;
    frame_9.sky_depth_0 = temporalUniforms_0.view_0.z;
    frame_9.frames_0 = temporalUniforms_0.mean_0.x;
    frame_9.held_0 = ((temporalUniforms_0.mean_0.y) > 0.5f);
    frame_9.moves_0 = ((temporalUniforms_0.mean_0.z) > 0.5f);
    frame_9.exposure_3 = exposure_scale_0(exposureState_0[i32(0)]);
    var _S192 : vec4<f32> = temporal_resolve_0(vec2<i32>(position_0), vec2<i32>(i32(wide_0), i32(high_0)), vec2<i32>(i32(w_0), i32(h_0)), frame_9);
    return vec4<f32>(temporal_stored_0(_S192.xyz), _S192.w);
}

fn resolve_1( position_1 : vec2<f32>) -> vec4<f32>
{
    var w_1 : u32;
    var h_1 : u32;
    {var dim = textureDimensions((sceneTex_0));((w_1)) = dim.x;((h_1)) = dim.y;};
    var wide_1 : u32;
    var high_1 : u32;
    {var dim = textureDimensions((lastTex_0));((wide_1)) = dim.x;((high_1)) = dim.y;};
    var frame_10 : TemporalFrame_0;
    frame_10.reprojection_1 = mat4x4<f32>(temporalUniforms_0.reprojection_0.data_0[i32(0)][i32(0)], temporalUniforms_0.reprojection_0.data_0[i32(1)][i32(0)], temporalUniforms_0.reprojection_0.data_0[i32(2)][i32(0)], temporalUniforms_0.reprojection_0.data_0[i32(3)][i32(0)], temporalUniforms_0.reprojection_0.data_0[i32(0)][i32(1)], temporalUniforms_0.reprojection_0.data_0[i32(1)][i32(1)], temporalUniforms_0.reprojection_0.data_0[i32(2)][i32(1)], temporalUniforms_0.reprojection_0.data_0[i32(3)][i32(1)], temporalUniforms_0.reprojection_0.data_0[i32(0)][i32(2)], temporalUniforms_0.reprojection_0.data_0[i32(1)][i32(2)], temporalUniforms_0.reprojection_0.data_0[i32(2)][i32(2)], temporalUniforms_0.reprojection_0.data_0[i32(3)][i32(2)], temporalUniforms_0.reprojection_0.data_0[i32(0)][i32(3)], temporalUniforms_0.reprojection_0.data_0[i32(1)][i32(3)], temporalUniforms_0.reprojection_0.data_0[i32(2)][i32(3)], temporalUniforms_0.reprojection_0.data_0[i32(3)][i32(3)]);
    frame_10.jitter_0 = temporalUniforms_0.view_0.xy;
    frame_10.sky_depth_0 = temporalUniforms_0.view_0.z;
    frame_10.frames_0 = temporalUniforms_0.mean_0.x;
    frame_10.held_0 = ((temporalUniforms_0.mean_0.y) > 0.5f);
    frame_10.moves_0 = ((temporalUniforms_0.mean_0.z) > 0.5f);
    frame_10.exposure_3 = exposure_scale_0(exposureState_0[i32(0)]);
    var _S193 : vec4<f32> = temporal_resolve_1(vec2<i32>(position_1), vec2<i32>(i32(wide_1), i32(high_1)), vec2<i32>(i32(w_1), i32(h_1)), frame_10);
    return vec4<f32>(temporal_stored_0(_S193.xyz), _S193.w);
}

fn resolve_2( position_2 : vec2<f32>) -> vec4<f32>
{
    var w_2 : u32;
    var h_2 : u32;
    {var dim = textureDimensions((sceneTex_0));((w_2)) = dim.x;((h_2)) = dim.y;};
    var wide_2 : u32;
    var high_2 : u32;
    {var dim = textureDimensions((lastTex_0));((wide_2)) = dim.x;((high_2)) = dim.y;};
    var frame_11 : TemporalFrame_0;
    frame_11.reprojection_1 = mat4x4<f32>(temporalUniforms_0.reprojection_0.data_0[i32(0)][i32(0)], temporalUniforms_0.reprojection_0.data_0[i32(1)][i32(0)], temporalUniforms_0.reprojection_0.data_0[i32(2)][i32(0)], temporalUniforms_0.reprojection_0.data_0[i32(3)][i32(0)], temporalUniforms_0.reprojection_0.data_0[i32(0)][i32(1)], temporalUniforms_0.reprojection_0.data_0[i32(1)][i32(1)], temporalUniforms_0.reprojection_0.data_0[i32(2)][i32(1)], temporalUniforms_0.reprojection_0.data_0[i32(3)][i32(1)], temporalUniforms_0.reprojection_0.data_0[i32(0)][i32(2)], temporalUniforms_0.reprojection_0.data_0[i32(1)][i32(2)], temporalUniforms_0.reprojection_0.data_0[i32(2)][i32(2)], temporalUniforms_0.reprojection_0.data_0[i32(3)][i32(2)], temporalUniforms_0.reprojection_0.data_0[i32(0)][i32(3)], temporalUniforms_0.reprojection_0.data_0[i32(1)][i32(3)], temporalUniforms_0.reprojection_0.data_0[i32(2)][i32(3)], temporalUniforms_0.reprojection_0.data_0[i32(3)][i32(3)]);
    frame_11.jitter_0 = temporalUniforms_0.view_0.xy;
    frame_11.sky_depth_0 = temporalUniforms_0.view_0.z;
    frame_11.frames_0 = temporalUniforms_0.mean_0.x;
    frame_11.held_0 = ((temporalUniforms_0.mean_0.y) > 0.5f);
    frame_11.moves_0 = ((temporalUniforms_0.mean_0.z) > 0.5f);
    frame_11.exposure_3 = exposure_scale_0(exposureState_0[i32(0)]);
    var _S194 : vec4<f32> = temporal_resolve_2(vec2<i32>(position_2), vec2<i32>(i32(wide_2), i32(high_2)), vec2<i32>(i32(w_2), i32(h_2)), frame_11);
    return vec4<f32>(temporal_stored_0(_S194.xyz), _S194.w);
}

fn resolve_3( position_3 : vec2<f32>) -> vec4<f32>
{
    var w_3 : u32;
    var h_3 : u32;
    {var dim = textureDimensions((sceneTex_0));((w_3)) = dim.x;((h_3)) = dim.y;};
    var wide_3 : u32;
    var high_3 : u32;
    {var dim = textureDimensions((lastTex_0));((wide_3)) = dim.x;((high_3)) = dim.y;};
    var frame_12 : TemporalFrame_0;
    frame_12.reprojection_1 = mat4x4<f32>(temporalUniforms_0.reprojection_0.data_0[i32(0)][i32(0)], temporalUniforms_0.reprojection_0.data_0[i32(1)][i32(0)], temporalUniforms_0.reprojection_0.data_0[i32(2)][i32(0)], temporalUniforms_0.reprojection_0.data_0[i32(3)][i32(0)], temporalUniforms_0.reprojection_0.data_0[i32(0)][i32(1)], temporalUniforms_0.reprojection_0.data_0[i32(1)][i32(1)], temporalUniforms_0.reprojection_0.data_0[i32(2)][i32(1)], temporalUniforms_0.reprojection_0.data_0[i32(3)][i32(1)], temporalUniforms_0.reprojection_0.data_0[i32(0)][i32(2)], temporalUniforms_0.reprojection_0.data_0[i32(1)][i32(2)], temporalUniforms_0.reprojection_0.data_0[i32(2)][i32(2)], temporalUniforms_0.reprojection_0.data_0[i32(3)][i32(2)], temporalUniforms_0.reprojection_0.data_0[i32(0)][i32(3)], temporalUniforms_0.reprojection_0.data_0[i32(1)][i32(3)], temporalUniforms_0.reprojection_0.data_0[i32(2)][i32(3)], temporalUniforms_0.reprojection_0.data_0[i32(3)][i32(3)]);
    frame_12.jitter_0 = temporalUniforms_0.view_0.xy;
    frame_12.sky_depth_0 = temporalUniforms_0.view_0.z;
    frame_12.frames_0 = temporalUniforms_0.mean_0.x;
    frame_12.held_0 = ((temporalUniforms_0.mean_0.y) > 0.5f);
    frame_12.moves_0 = ((temporalUniforms_0.mean_0.z) > 0.5f);
    frame_12.exposure_3 = exposure_scale_0(exposureState_0[i32(0)]);
    var _S195 : vec4<f32> = temporal_resolve_3(vec2<i32>(position_3), vec2<i32>(i32(wide_3), i32(high_3)), vec2<i32>(i32(w_3), i32(h_3)), frame_12);
    return vec4<f32>(temporal_stored_0(_S195.xyz), _S195.w);
}

struct FullscreenVsOut_0
{
    @builtin(position) svPosition_0 : vec4<f32>,
    @location(0) uv_1 : vec2<f32>,
};

fn fullscreen_vs_0( vid_0 : u32) -> FullscreenVsOut_0
{
    var x_12 : f32 = f32(vid_0 / u32(2)) * 4.0f - 1.0f;
    var y_12 : f32 = f32(vid_0 % u32(2)) * 4.0f - 1.0f;
    var o_0 : FullscreenVsOut_0;
    o_0.svPosition_0 = vec4<f32>(x_12, y_12, 0.0f, 1.0f);
    o_0.uv_1 = vec2<f32>((x_12 + 1.0f) * 0.5f, 1.0f - (y_12 + 1.0f) * 0.5f);
    return o_0;
}

@vertex
fn vs_main(@builtin(vertex_index) vid_1 : u32) -> FullscreenVsOut_0
{
    return fullscreen_vs_0(vid_1);
}

struct pixelOutput_0
{
    @location(0) output_0 : vec4<f32>,
};

struct pixelInput_0
{
    @location(0) uv_2 : vec2<f32>,
};

@fragment
fn fs_main( _S196 : pixelInput_0, @builtin(position) svPosition_1 : vec4<f32>) -> pixelOutput_0
{
    var _S197 : pixelOutput_0 = pixelOutput_0( resolve_3(svPosition_1.xy) );
    return _S197;
}

struct pixelOutput_1
{
    @location(0) output_1 : vec4<f32>,
};

struct pixelInput_1
{
    @location(0) uv_3 : vec2<f32>,
};

@fragment
fn fs_clouds( _S198 : pixelInput_1, @builtin(position) svPosition_2 : vec4<f32>) -> pixelOutput_1
{
    var _S199 : pixelOutput_1 = pixelOutput_1( resolve_2(svPosition_2.xy) );
    return _S199;
}

struct pixelOutput_2
{
    @location(0) output_2 : vec4<f32>,
};

struct pixelInput_2
{
    @location(0) uv_4 : vec2<f32>,
};

@fragment
fn fs_samples( _S200 : pixelInput_2, @builtin(position) svPosition_3 : vec4<f32>) -> pixelOutput_2
{
    var _S201 : pixelOutput_2 = pixelOutput_2( resolve_1(svPosition_3.xy) );
    return _S201;
}

struct pixelOutput_3
{
    @location(0) output_3 : vec4<f32>,
};

struct pixelInput_3
{
    @location(0) uv_5 : vec2<f32>,
};

@fragment
fn fs_clouds_samples( _S202 : pixelInput_3, @builtin(position) svPosition_4 : vec4<f32>) -> pixelOutput_3
{
    var _S203 : pixelOutput_3 = pixelOutput_3( resolve_0(svPosition_4.xy) );
    return _S203;
}

