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

@binding(1) @group(0) var depthTex_0 : texture_depth_2d;

@binding(5) @group(0) var cloudTex_0 : texture_2d<f32>;

@binding(6) @group(0) var motionTex_0 : texture_2d<f32>;

fn last_texel_0( texel_0 : vec2<i32>) -> vec4<f32>
{
    var _S1 : vec3<i32> = vec3<i32>(texel_0, i32(0));
    return (textureLoad((lastTex_0), ((_S1)).xy, ((_S1)).z));
}

fn CloudedPictures_last_0( texel_1 : vec2<i32>) -> vec4<f32>
{
    return last_texel_0(texel_1);
}

fn exposure_luminance_0( color_0 : vec3<f32>) -> f32
{
    return dot(color_0, vec3<f32>(0.2125999927520752f, 0.71520000696182251f, 0.072200000286102295f));
}

fn temporal_shown_0( radiance_0 : vec3<f32>,  exposure_0 : f32) -> vec3<f32>
{
    var exposed_0 : vec3<f32> = radiance_0 * vec3<f32>(exposure_0);
    return exposed_0 / vec3<f32>((1.0f + exposure_luminance_0(exposed_0)));
}

fn temporal_history_0( at_0 : vec2<f32>,  size_0 : vec2<i32>,  exposure_1 : f32) -> vec4<f32>
{
    var _S2 : vec2<f32> = at_0 - vec2<f32>(0.5f);
    var first_0 : vec2<f32> = floor(_S2);
    var f_0 : vec2<f32> = _S2 - first_0;
    var _S3 : vec2<f32> = vec2<f32>(0.60000002384185791f);
    var _S4 : vec2<f32> = _S3 * f_0;
    var _S5 : vec2<f32> = vec2<f32>(1.0f);
    var _S6 : vec2<f32> = vec2<f32>(1.3999999761581421f) * f_0;
    var _S7 : array<vec2<f32>, i32(4)> = array<vec2<f32>, i32(4)>( _S4 * (f_0 * (vec2<f32>(2.0f) - f_0) - _S5), _S5 + f_0 * f_0 * (_S6 - vec2<f32>(2.4000000953674316f)), f_0 * (_S3 + f_0 * (vec2<f32>(1.7999999523162842f) - _S6)), _S4 * f_0 * (f_0 - _S5) );
    var _S8 : vec4<f32> = vec4<f32>(0.0f);
    var _S9 : vec2<f32> = vec2<f32>(0.0f);
    var y_0 : i32 = i32(0);
    var sum_0 : vec4<f32> = _S8;
    var total_0 : vec2<f32> = _S9;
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
            var _S10 : bool;
            if(!across_0)
            {
                _S10 = !down_0;
            }
            else
            {
                _S10 = false;
            }
            if(_S10)
            {
                x_0 = x_0 + i32(1);
                continue;
            }
            var weight_0 : f32 = _S7[x_0].x * _S7[y_0].y;
            var _S11 : bool;
            if(across_0)
            {
                _S11 = down_0;
            }
            else
            {
                _S11 = false;
            }
            var counted_0 : f32;
            if(_S11)
            {
                counted_0 = weight_0;
            }
            else
            {
                counted_0 = 0.0f;
            }
            var _S12 : vec2<i32> = vec2<i32>(i32(1));
            var _S13 : vec4<f32> = CloudedPictures_last_0(clamp(vec2<i32>(first_0) + vec2<i32>(x_0, y_0) - _S12, vec2<i32>(i32(0)), size_0 - _S12));
            var total_2 : vec2<f32> = total_1 + vec2<f32>(weight_0, counted_0);
            sum_1 = sum_1 + vec4<f32>(vec3<f32>(weight_0) * temporal_shown_0(_S13.xyz, exposure_1), counted_0 * _S13.w);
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
     exposure_2 : f32,
};

fn fullscreen_ndc_to_uv_0( ndc_0 : vec2<f32>) -> vec2<f32>
{
    return vec2<f32>(ndc_0.x * 0.5f + 0.5f, 0.5f - ndc_0.y * 0.5f);
}

fn CloudedPictures_color_0( texel_2 : vec2<i32>) -> vec3<f32>
{
    var _S14 : vec3<i32> = vec3<i32>(texel_2, i32(0));
    var cloud_0 : vec4<f32> = (textureLoad((cloudTex_0), ((_S14)).xy, ((_S14)).z));
    return cloud_0.xyz + (textureLoad((sceneTex_0), ((_S14)).xy, ((_S14)).z)).xyz * vec3<f32>((1.0f - cloud_0.w));
}

fn temporal_reading_0( texel_3 : vec2<i32>,  size_1 : vec2<i32>,  scene_0 : vec2<i32>,  nearest_0 : vec2<i32>,  frame_0 : TemporalFrame_0) -> vec4<f32>
{
    var _S15 : vec2<f32> = vec2<f32>(0.5f);
    var _S16 : vec2<f32> = vec2<f32>(size_1);
    var _S17 : vec2<f32> = vec2<f32>(scene_0);
    var _S18 : vec2<f32> = (vec2<f32>(texel_3) + _S15) / _S16 * _S17;
    var _S19 : vec2<f32> = (fullscreen_ndc_to_uv_0(frame_0.jitter_0) - fullscreen_ndc_to_uv_0(vec2<f32>(0.0f))) * _S17;
    var _S20 : vec3<f32> = vec3<f32>(0.0f);
    var y_1 : i32 = i32(-1);
    var sum_2 : vec3<f32> = _S20;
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
            var off_0 : vec2<f32> = (vec2<f32>(other_0) + _S15 - _S19 - _S18) * _S16 / _S17;
            var weight_1 : f32 = exp(-2.2899999618530273f * dot(off_0, off_0));
            var sum_3 : vec3<f32> = sum_2 + vec3<f32>(weight_1) * temporal_shown_0(CloudedPictures_color_0(other_0), frame_0.exposure_2);
            var total_4 : f32 = total_3 + weight_1;
            x_1 = x_1 + i32(1);
            sum_2 = sum_3;
            total_3 = total_4;
        }
        y_1 = y_1 + i32(1);
    }
    return vec4<f32>(sum_2 / vec3<f32>(total_3), max(total_3, 0.0099999997764825821f));
}

fn temporal_nearest_0( texel_4 : vec2<i32>,  size_2 : vec2<i32>,  scene_1 : vec2<i32>,  jitter_1 : vec2<f32>) -> vec2<i32>
{
    var _S21 : vec2<f32> = vec2<f32>(scene_1);
    return clamp(vec2<i32>(floor((vec2<f32>(texel_4) + vec2<f32>(0.5f)) / vec2<f32>(size_2) * _S21 + (fullscreen_ndc_to_uv_0(jitter_1) - fullscreen_ndc_to_uv_0(vec2<f32>(0.0f))) * _S21)), vec2<i32>(i32(0)), scene_1 - vec2<i32>(i32(1)));
}

fn temporal_radiance_0( shown_0 : vec3<f32>,  exposure_3 : f32) -> vec3<f32>
{
    return shown_0 / vec3<f32>((max(1.0f - exposure_luminance_0(shown_0), 9.9999997473787516e-06f) * exposure_3));
}

fn temporal_ycocg_0( rgb_0 : vec3<f32>) -> vec3<f32>
{
    return vec3<f32>(dot(rgb_0, vec3<f32>(0.25f, 0.5f, 0.25f)), 0.5f * (rgb_0.x - rgb_0.z), dot(rgb_0, vec3<f32>(-0.25f, 0.5f, -0.25f)));
}

fn scene_depth_at_0( texel_5 : vec2<i32>) -> f32
{
    var _S22 : vec3<i32> = vec3<i32>(texel_5, i32(0));
    return (textureLoad((depthTex_0), ((_S22)).xy, ((_S22)).z));
}

fn CloudedPictures_depth_0( texel_6 : vec2<i32>) -> f32
{
    return scene_depth_at_0(texel_6);
}

fn CloudedPictures_motion_0( texel_7 : vec2<i32>) -> vec2<f32>
{
    var _S23 : vec3<i32> = vec3<i32>(texel_7, i32(0));
    return (textureLoad((motionTex_0), ((_S23)).xy, ((_S23)).z).xy);
}

fn fullscreen_uv_to_ndc_0( uv_0 : vec2<f32>) -> vec2<f32>
{
    return vec2<f32>(uv_0.x * 2.0f - 1.0f, 1.0f - uv_0.y * 2.0f);
}

fn temporal_place_0( frame_1 : TemporalFrame_0,  ndc_1 : vec2<f32>,  depth_0 : f32) -> vec2<f32>
{
    var shown_1 : vec2<f32> = ndc_1 - frame_1.jitter_0;
    var _S24 : f32;
    if((depth_0 <= 0.0f))
    {
        _S24 = frame_1.sky_depth_0;
    }
    else
    {
        _S24 = depth_0;
    }
    var last_0 : vec4<f32> = (((vec4<f32>(shown_1, _S24, 1.0f)) * (frame_1.reprojection_1)));
    var _S25 : f32 = last_0.w;
    var _S26 : vec2<f32>;
    if((_S25 > 0.0f))
    {
        _S26 = ndc_1 + (last_0.xy / vec2<f32>(_S25) - shown_1);
    }
    else
    {
        _S26 = vec2<f32>(2.0f, 0.0f);
    }
    return _S26;
}

fn temporal_clip_0( history_0 : vec3<f32>,  mean_1 : vec3<f32>,  reach_0 : vec3<f32>) -> vec3<f32>
{
    var offset_0 : vec3<f32> = history_0 - mean_1;
    var units_0 : vec3<f32> = abs(offset_0) / max(reach_0, vec3<f32>(9.9999997473787516e-05f));
    var _S27 : f32 = max(units_0.x, max(units_0.y, units_0.z));
    var _S28 : vec3<f32>;
    if((_S27 > 1.0f))
    {
        _S28 = mean_1 + offset_0 / vec3<f32>(_S27);
    }
    else
    {
        _S28 = history_0;
    }
    return _S28;
}

fn temporal_frames_0( before_0 : f32,  moved_0 : f32,  share_0 : f32,  most_0 : f32) -> f32
{
    return min(before_0 * saturate(1.0f - moved_0 / 0.10000000149011612f) + share_0, most_0);
}

fn temporal_rgb_0( ycocg_0 : vec3<f32>) -> vec3<f32>
{
    var _S29 : f32 = ycocg_0.x;
    var _S30 : f32 = ycocg_0.z;
    var magenta_0 : f32 = _S29 - _S30;
    var _S31 : f32 = ycocg_0.y;
    return vec3<f32>(magenta_0 + _S31, _S29 + _S30, magenta_0 - _S31);
}

fn hdr_safe_0( radiance_1 : vec3<f32>) -> vec3<f32>
{
    var _S32 : vec3<f32> = vec3<f32>(0.0f);
    return clamp(select(radiance_1, _S32, ((((bitcast<vec3<u32>>((radiance_1))) & (vec3<u32>(u32(2147483647))))) > vec3<u32>(u32(2139095040)))), _S32, vec3<f32>(65000.0f));
}

fn temporal_resolve_0( texel_8 : vec2<i32>,  size_3 : vec2<i32>,  scene_2 : vec2<i32>,  frame_2 : TemporalFrame_0) -> vec4<f32>
{
    var motion_0 : vec2<f32>;
    var carried_0 : bool;
    var whole_0 : bool = (all((scene_2 == size_3)));
    var center_0 : vec2<i32>;
    if(whole_0)
    {
        center_0 = texel_8;
    }
    else
    {
        center_0 = temporal_nearest_0(texel_8, size_3, scene_2, frame_2.jitter_0);
    }
    var _S33 : vec3<f32> = CloudedPictures_color_0(center_0);
    var _S34 : vec4<f32> = vec4<f32>(temporal_shown_0(_S33, frame_2.exposure_2), 1.0f);
    var color_1 : vec3<f32>;
    var reading_0 : vec4<f32>;
    if(!whole_0)
    {
        var _S35 : vec4<f32> = temporal_reading_0(texel_8, size_3, scene_2, center_0, frame_2);
        color_1 = temporal_radiance_0(_S35.xyz, frame_2.exposure_2);
        reading_0 = _S35;
    }
    else
    {
        color_1 = _S33;
        reading_0 = _S34;
    }
    var _S36 : f32 = reading_0.w;
    var alone_0 : vec4<f32> = vec4<f32>(color_1, _S36);
    if(((frame_2.frames_0) < 1.0f))
    {
        return alone_0;
    }
    var last_1 : vec4<f32>;
    if(frame_2.held_0)
    {
        var _S37 : vec4<f32> = CloudedPictures_last_0(texel_8);
        last_1 = _S37;
        last_1[i32(3)] = min(_S37.w + _S36, frame_2.frames_0);
        var _S38 : vec3<f32> = temporal_shown_0(last_1.xyz, frame_2.exposure_2);
        last_1.x = _S38.x;
        last_1.y = _S38.y;
        last_1.z = _S38.z;
    }
    else
    {
        var _S39 : vec3<f32> = vec3<f32>(0.0f);
        var _S40 : vec2<f32> = vec2<f32>(0.0f);
        var nearest_1 : f32 = 0.0f;
        var moved_1 : f32 = 0.0f;
        var motion_1 : vec2<f32> = _S40;
        var y_2 : i32 = i32(-1);
        var sum_4 : vec3<f32> = _S39;
        var squares_0 : vec3<f32> = _S39;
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
                var around_0 : vec3<f32> = temporal_ycocg_0(temporal_shown_0(CloudedPictures_color_0(other_1), frame_2.exposure_2));
                var sum_5 : vec3<f32> = sum_4 + around_0;
                var squares_1 : vec3<f32> = squares_0 + around_0 * around_0;
                var _S41 : f32 = CloudedPictures_depth_0(other_1);
                var _S42 : f32 = max(nearest_1, _S41);
                if(!frame_2.moves_0)
                {
                    carried_0 = true;
                }
                else
                {
                    carried_0 = (_S41 <= moved_2);
                }
                if(carried_0)
                {
                    var _S43 : i32 = x_2 + i32(1);
                    nearest_1 = _S42;
                    x_2 = _S43;
                    sum_4 = sum_5;
                    squares_0 = squares_1;
                    continue;
                }
                var _S44 : vec2<f32> = CloudedPictures_motion_0(other_1);
                if(((_S44.x) >= 64.0f))
                {
                    var _S43 : i32 = x_2 + i32(1);
                    nearest_1 = _S42;
                    x_2 = _S43;
                    sum_4 = sum_5;
                    squares_0 = squares_1;
                    continue;
                }
                moved_2 = _S41;
                motion_0 = _S44;
                var _S43 : i32 = x_2 + i32(1);
                nearest_1 = _S42;
                x_2 = _S43;
                sum_4 = sum_5;
                squares_0 = squares_1;
            }
            var _S45 : i32 = y_2 + i32(1);
            moved_1 = moved_2;
            motion_1 = motion_0;
            y_2 = _S45;
        }
        var _S46 : vec2<f32> = vec2<f32>(size_3);
        var ndc_2 : vec2<f32> = fullscreen_uv_to_ndc_0((vec2<f32>(texel_8) + vec2<f32>(0.5f)) / _S46);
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
        var _S47 : vec4<f32> = temporal_history_0(fullscreen_ndc_to_uv_0(motion_0) * _S46, size_3, frame_2.exposure_2);
        last_1 = _S47;
        var _S48 : vec3<f32> = vec3<f32>(9.0f);
        var mean_2 : vec3<f32> = sum_4 / _S48;
        var history_1 : vec3<f32> = temporal_ycocg_0(_S47.xyz);
        var kept_0 : vec3<f32> = temporal_clip_0(history_1, mean_2, vec3<f32>(1.25f) * sqrt(max(squares_0 / _S48 - mean_2 * mean_2, _S39)));
        last_1[i32(3)] = temporal_frames_0(_S47.w, length(kept_0 - history_1), _S36, frame_2.frames_0);
        var _S49 : vec3<f32> = temporal_rgb_0(kept_0);
        last_1.x = _S49.x;
        last_1.y = _S49.y;
        last_1.z = _S49.z;
    }
    return vec4<f32>(hdr_safe_0(temporal_radiance_0(mix(last_1.xyz, reading_0.xyz, vec3<f32>((_S36 / last_1.w))), frame_2.exposure_2)), last_1.w);
}

fn ScenePictures_last_0( texel_9 : vec2<i32>) -> vec4<f32>
{
    return last_texel_0(texel_9);
}

fn temporal_history_1( at_1 : vec2<f32>,  size_4 : vec2<i32>,  exposure_4 : f32) -> vec4<f32>
{
    var _S50 : vec2<f32> = at_1 - vec2<f32>(0.5f);
    var first_1 : vec2<f32> = floor(_S50);
    var f_1 : vec2<f32> = _S50 - first_1;
    var _S51 : vec2<f32> = vec2<f32>(0.60000002384185791f);
    var _S52 : vec2<f32> = _S51 * f_1;
    var _S53 : vec2<f32> = vec2<f32>(1.0f);
    var _S54 : vec2<f32> = vec2<f32>(1.3999999761581421f) * f_1;
    var _S55 : array<vec2<f32>, i32(4)> = array<vec2<f32>, i32(4)>( _S52 * (f_1 * (vec2<f32>(2.0f) - f_1) - _S53), _S53 + f_1 * f_1 * (_S54 - vec2<f32>(2.4000000953674316f)), f_1 * (_S51 + f_1 * (vec2<f32>(1.7999999523162842f) - _S54)), _S52 * f_1 * (f_1 - _S53) );
    var _S56 : vec4<f32> = vec4<f32>(0.0f);
    var _S57 : vec2<f32> = vec2<f32>(0.0f);
    var y_3 : i32 = i32(0);
    var sum_6 : vec4<f32> = _S56;
    var total_5 : vec2<f32> = _S57;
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
        var sum_7 : vec4<f32> = sum_6;
        var total_6 : vec2<f32> = total_5;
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
            var _S58 : bool;
            if(!across_1)
            {
                _S58 = !down_1;
            }
            else
            {
                _S58 = false;
            }
            if(_S58)
            {
                x_3 = x_3 + i32(1);
                continue;
            }
            var weight_2 : f32 = _S55[x_3].x * _S55[y_3].y;
            var _S59 : bool;
            if(across_1)
            {
                _S59 = down_1;
            }
            else
            {
                _S59 = false;
            }
            var counted_1 : f32;
            if(_S59)
            {
                counted_1 = weight_2;
            }
            else
            {
                counted_1 = 0.0f;
            }
            var _S60 : vec2<i32> = vec2<i32>(i32(1));
            var _S61 : vec4<f32> = ScenePictures_last_0(clamp(vec2<i32>(first_1) + vec2<i32>(x_3, y_3) - _S60, vec2<i32>(i32(0)), size_4 - _S60));
            var total_7 : vec2<f32> = total_6 + vec2<f32>(weight_2, counted_1);
            sum_7 = sum_7 + vec4<f32>(vec3<f32>(weight_2) * temporal_shown_0(_S61.xyz, exposure_4), counted_1 * _S61.w);
            total_6 = total_7;
            x_3 = x_3 + i32(1);
        }
        y_3 = y_3 + i32(1);
        sum_6 = sum_7;
        total_5 = total_6;
    }
    return sum_6 / vec4<f32>(vec3<f32>(total_5.x), total_5.y);
}

fn ScenePictures_color_0( texel_10 : vec2<i32>) -> vec3<f32>
{
    var _S62 : vec3<i32> = vec3<i32>(texel_10, i32(0));
    return (textureLoad((sceneTex_0), ((_S62)).xy, ((_S62)).z)).xyz;
}

fn temporal_reading_1( texel_11 : vec2<i32>,  size_5 : vec2<i32>,  scene_3 : vec2<i32>,  nearest_2 : vec2<i32>,  frame_3 : TemporalFrame_0) -> vec4<f32>
{
    var _S63 : vec2<f32> = vec2<f32>(0.5f);
    var _S64 : vec2<f32> = vec2<f32>(size_5);
    var _S65 : vec2<f32> = vec2<f32>(scene_3);
    var _S66 : vec2<f32> = (vec2<f32>(texel_11) + _S63) / _S64 * _S65;
    var _S67 : vec2<f32> = (fullscreen_ndc_to_uv_0(frame_3.jitter_0) - fullscreen_ndc_to_uv_0(vec2<f32>(0.0f))) * _S65;
    var _S68 : vec3<f32> = vec3<f32>(0.0f);
    var y_4 : i32 = i32(-1);
    var sum_8 : vec3<f32> = _S68;
    var total_8 : f32 = 0.0f;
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
            var off_1 : vec2<f32> = (vec2<f32>(other_2) + _S63 - _S67 - _S66) * _S64 / _S65;
            var weight_3 : f32 = exp(-2.2899999618530273f * dot(off_1, off_1));
            var sum_9 : vec3<f32> = sum_8 + vec3<f32>(weight_3) * temporal_shown_0(ScenePictures_color_0(other_2), frame_3.exposure_2);
            var total_9 : f32 = total_8 + weight_3;
            x_4 = x_4 + i32(1);
            sum_8 = sum_9;
            total_8 = total_9;
        }
        y_4 = y_4 + i32(1);
    }
    return vec4<f32>(sum_8 / vec3<f32>(total_8), max(total_8, 0.0099999997764825821f));
}

fn ScenePictures_depth_0( texel_12 : vec2<i32>) -> f32
{
    return scene_depth_at_0(texel_12);
}

fn ScenePictures_motion_0( texel_13 : vec2<i32>) -> vec2<f32>
{
    var _S69 : vec3<i32> = vec3<i32>(texel_13, i32(0));
    return (textureLoad((motionTex_0), ((_S69)).xy, ((_S69)).z).xy);
}

fn temporal_resolve_1( texel_14 : vec2<i32>,  size_6 : vec2<i32>,  scene_4 : vec2<i32>,  frame_4 : TemporalFrame_0) -> vec4<f32>
{
    var motion_2 : vec2<f32>;
    var carried_1 : bool;
    var whole_1 : bool = (all((scene_4 == size_6)));
    var center_1 : vec2<i32>;
    if(whole_1)
    {
        center_1 = texel_14;
    }
    else
    {
        center_1 = temporal_nearest_0(texel_14, size_6, scene_4, frame_4.jitter_0);
    }
    var _S70 : vec3<f32> = ScenePictures_color_0(center_1);
    var _S71 : vec4<f32> = vec4<f32>(temporal_shown_0(_S70, frame_4.exposure_2), 1.0f);
    var color_2 : vec3<f32>;
    var reading_1 : vec4<f32>;
    if(!whole_1)
    {
        var _S72 : vec4<f32> = temporal_reading_1(texel_14, size_6, scene_4, center_1, frame_4);
        color_2 = temporal_radiance_0(_S72.xyz, frame_4.exposure_2);
        reading_1 = _S72;
    }
    else
    {
        color_2 = _S70;
        reading_1 = _S71;
    }
    var _S73 : f32 = reading_1.w;
    var alone_1 : vec4<f32> = vec4<f32>(color_2, _S73);
    if(((frame_4.frames_0) < 1.0f))
    {
        return alone_1;
    }
    var last_2 : vec4<f32>;
    if(frame_4.held_0)
    {
        var _S74 : vec4<f32> = ScenePictures_last_0(texel_14);
        last_2 = _S74;
        last_2[i32(3)] = min(_S74.w + _S73, frame_4.frames_0);
        var _S75 : vec3<f32> = temporal_shown_0(last_2.xyz, frame_4.exposure_2);
        last_2.x = _S75.x;
        last_2.y = _S75.y;
        last_2.z = _S75.z;
    }
    else
    {
        var _S76 : vec3<f32> = vec3<f32>(0.0f);
        var _S77 : vec2<f32> = vec2<f32>(0.0f);
        var nearest_3 : f32 = 0.0f;
        var moved_3 : f32 = 0.0f;
        var motion_3 : vec2<f32> = _S77;
        var y_5 : i32 = i32(-1);
        var sum_10 : vec3<f32> = _S76;
        var squares_2 : vec3<f32> = _S76;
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
                var around_1 : vec3<f32> = temporal_ycocg_0(temporal_shown_0(ScenePictures_color_0(other_3), frame_4.exposure_2));
                var sum_11 : vec3<f32> = sum_10 + around_1;
                var squares_3 : vec3<f32> = squares_2 + around_1 * around_1;
                var _S78 : f32 = ScenePictures_depth_0(other_3);
                var _S79 : f32 = max(nearest_3, _S78);
                if(!frame_4.moves_0)
                {
                    carried_1 = true;
                }
                else
                {
                    carried_1 = (_S78 <= moved_4);
                }
                if(carried_1)
                {
                    var _S80 : i32 = x_5 + i32(1);
                    nearest_3 = _S79;
                    x_5 = _S80;
                    sum_10 = sum_11;
                    squares_2 = squares_3;
                    continue;
                }
                var _S81 : vec2<f32> = ScenePictures_motion_0(other_3);
                if(((_S81.x) >= 64.0f))
                {
                    var _S80 : i32 = x_5 + i32(1);
                    nearest_3 = _S79;
                    x_5 = _S80;
                    sum_10 = sum_11;
                    squares_2 = squares_3;
                    continue;
                }
                moved_4 = _S78;
                motion_2 = _S81;
                var _S80 : i32 = x_5 + i32(1);
                nearest_3 = _S79;
                x_5 = _S80;
                sum_10 = sum_11;
                squares_2 = squares_3;
            }
            var _S82 : i32 = y_5 + i32(1);
            moved_3 = moved_4;
            motion_3 = motion_2;
            y_5 = _S82;
        }
        var _S83 : vec2<f32> = vec2<f32>(size_6);
        var ndc_3 : vec2<f32> = fullscreen_uv_to_ndc_0((vec2<f32>(texel_14) + vec2<f32>(0.5f)) / _S83);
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
        var _S84 : vec4<f32> = temporal_history_1(fullscreen_ndc_to_uv_0(motion_2) * _S83, size_6, frame_4.exposure_2);
        last_2 = _S84;
        var _S85 : vec3<f32> = vec3<f32>(9.0f);
        var mean_3 : vec3<f32> = sum_10 / _S85;
        var history_2 : vec3<f32> = temporal_ycocg_0(_S84.xyz);
        var kept_1 : vec3<f32> = temporal_clip_0(history_2, mean_3, vec3<f32>(1.25f) * sqrt(max(squares_2 / _S85 - mean_3 * mean_3, _S76)));
        last_2[i32(3)] = temporal_frames_0(_S84.w, length(kept_1 - history_2), _S73, frame_4.frames_0);
        var _S86 : vec3<f32> = temporal_rgb_0(kept_1);
        last_2.x = _S86.x;
        last_2.y = _S86.y;
        last_2.z = _S86.z;
    }
    return vec4<f32>(hdr_safe_0(temporal_radiance_0(mix(last_2.xyz, reading_1.xyz, vec3<f32>((_S73 / last_2.w))), frame_4.exposure_2)), last_2.w);
}

fn exposure_scale_0( ev_0 : f32) -> f32
{
    return exp2(ev_0);
}

fn temporal_stored_0( radiance_2 : vec3<f32>) -> vec3<f32>
{
    return (bitcast<vec3<f32>>(((((bitcast<vec3<u32>>((radiance_2))) + vec3<u32>(u32(4096))) & (vec3<u32>(u32(4294959104)))))));
}

fn resolve_0( position_0 : vec2<f32>) -> vec4<f32>
{
    var w_0 : u32;
    var h_0 : u32;
    {var dim = textureDimensions((sceneTex_0));((w_0)) = dim.x;((h_0)) = dim.y;};
    var wide_0 : u32;
    var high_0 : u32;
    {var dim = textureDimensions((lastTex_0));((wide_0)) = dim.x;((high_0)) = dim.y;};
    var frame_5 : TemporalFrame_0;
    frame_5.reprojection_1 = mat4x4<f32>(temporalUniforms_0.reprojection_0.data_0[i32(0)][i32(0)], temporalUniforms_0.reprojection_0.data_0[i32(1)][i32(0)], temporalUniforms_0.reprojection_0.data_0[i32(2)][i32(0)], temporalUniforms_0.reprojection_0.data_0[i32(3)][i32(0)], temporalUniforms_0.reprojection_0.data_0[i32(0)][i32(1)], temporalUniforms_0.reprojection_0.data_0[i32(1)][i32(1)], temporalUniforms_0.reprojection_0.data_0[i32(2)][i32(1)], temporalUniforms_0.reprojection_0.data_0[i32(3)][i32(1)], temporalUniforms_0.reprojection_0.data_0[i32(0)][i32(2)], temporalUniforms_0.reprojection_0.data_0[i32(1)][i32(2)], temporalUniforms_0.reprojection_0.data_0[i32(2)][i32(2)], temporalUniforms_0.reprojection_0.data_0[i32(3)][i32(2)], temporalUniforms_0.reprojection_0.data_0[i32(0)][i32(3)], temporalUniforms_0.reprojection_0.data_0[i32(1)][i32(3)], temporalUniforms_0.reprojection_0.data_0[i32(2)][i32(3)], temporalUniforms_0.reprojection_0.data_0[i32(3)][i32(3)]);
    frame_5.jitter_0 = temporalUniforms_0.view_0.xy;
    frame_5.sky_depth_0 = temporalUniforms_0.view_0.z;
    frame_5.frames_0 = temporalUniforms_0.mean_0.x;
    frame_5.held_0 = ((temporalUniforms_0.mean_0.y) > 0.5f);
    frame_5.moves_0 = ((temporalUniforms_0.mean_0.z) > 0.5f);
    frame_5.exposure_2 = exposure_scale_0(exposureState_0[i32(0)]);
    var _S87 : vec4<f32> = temporal_resolve_0(vec2<i32>(position_0), vec2<i32>(i32(wide_0), i32(high_0)), vec2<i32>(i32(w_0), i32(h_0)), frame_5);
    return vec4<f32>(temporal_stored_0(_S87.xyz), _S87.w);
}

fn resolve_1( position_1 : vec2<f32>) -> vec4<f32>
{
    var w_1 : u32;
    var h_1 : u32;
    {var dim = textureDimensions((sceneTex_0));((w_1)) = dim.x;((h_1)) = dim.y;};
    var wide_1 : u32;
    var high_1 : u32;
    {var dim = textureDimensions((lastTex_0));((wide_1)) = dim.x;((high_1)) = dim.y;};
    var frame_6 : TemporalFrame_0;
    frame_6.reprojection_1 = mat4x4<f32>(temporalUniforms_0.reprojection_0.data_0[i32(0)][i32(0)], temporalUniforms_0.reprojection_0.data_0[i32(1)][i32(0)], temporalUniforms_0.reprojection_0.data_0[i32(2)][i32(0)], temporalUniforms_0.reprojection_0.data_0[i32(3)][i32(0)], temporalUniforms_0.reprojection_0.data_0[i32(0)][i32(1)], temporalUniforms_0.reprojection_0.data_0[i32(1)][i32(1)], temporalUniforms_0.reprojection_0.data_0[i32(2)][i32(1)], temporalUniforms_0.reprojection_0.data_0[i32(3)][i32(1)], temporalUniforms_0.reprojection_0.data_0[i32(0)][i32(2)], temporalUniforms_0.reprojection_0.data_0[i32(1)][i32(2)], temporalUniforms_0.reprojection_0.data_0[i32(2)][i32(2)], temporalUniforms_0.reprojection_0.data_0[i32(3)][i32(2)], temporalUniforms_0.reprojection_0.data_0[i32(0)][i32(3)], temporalUniforms_0.reprojection_0.data_0[i32(1)][i32(3)], temporalUniforms_0.reprojection_0.data_0[i32(2)][i32(3)], temporalUniforms_0.reprojection_0.data_0[i32(3)][i32(3)]);
    frame_6.jitter_0 = temporalUniforms_0.view_0.xy;
    frame_6.sky_depth_0 = temporalUniforms_0.view_0.z;
    frame_6.frames_0 = temporalUniforms_0.mean_0.x;
    frame_6.held_0 = ((temporalUniforms_0.mean_0.y) > 0.5f);
    frame_6.moves_0 = ((temporalUniforms_0.mean_0.z) > 0.5f);
    frame_6.exposure_2 = exposure_scale_0(exposureState_0[i32(0)]);
    var _S88 : vec4<f32> = temporal_resolve_1(vec2<i32>(position_1), vec2<i32>(i32(wide_1), i32(high_1)), vec2<i32>(i32(w_1), i32(h_1)), frame_6);
    return vec4<f32>(temporal_stored_0(_S88.xyz), _S88.w);
}

struct FullscreenVsOut_0
{
    @builtin(position) svPosition_0 : vec4<f32>,
    @location(0) uv_1 : vec2<f32>,
};

fn fullscreen_vs_0( vid_0 : u32) -> FullscreenVsOut_0
{
    var x_6 : f32 = f32(vid_0 / u32(2)) * 4.0f - 1.0f;
    var y_6 : f32 = f32(vid_0 % u32(2)) * 4.0f - 1.0f;
    var o_0 : FullscreenVsOut_0;
    o_0.svPosition_0 = vec4<f32>(x_6, y_6, 0.0f, 1.0f);
    o_0.uv_1 = vec2<f32>((x_6 + 1.0f) * 0.5f, 1.0f - (y_6 + 1.0f) * 0.5f);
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
fn fs_main( _S89 : pixelInput_0, @builtin(position) svPosition_1 : vec4<f32>) -> pixelOutput_0
{
    var _S90 : pixelOutput_0 = pixelOutput_0( resolve_1(svPosition_1.xy) );
    return _S90;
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
fn fs_clouds( _S91 : pixelInput_1, @builtin(position) svPosition_2 : vec4<f32>) -> pixelOutput_1
{
    var _S92 : pixelOutput_1 = pixelOutput_1( resolve_0(svPosition_2.xy) );
    return _S92;
}

