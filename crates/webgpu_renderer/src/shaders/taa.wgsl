@binding(0) @group(0) var sceneTex_0 : texture_2d<f32>;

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

@binding(2) @group(0) var lastTex_0 : texture_2d<f32>;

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

fn CloudedPictures_color_0( texel_2 : vec2<i32>) -> vec3<f32>
{
    var _S14 : vec3<i32> = vec3<i32>(texel_2, i32(0));
    var cloud_0 : vec4<f32> = (textureLoad((cloudTex_0), ((_S14)).xy, ((_S14)).z));
    return cloud_0.xyz + (textureLoad((sceneTex_0), ((_S14)).xy, ((_S14)).z)).xyz * vec3<f32>((1.0f - cloud_0.w));
}

fn temporal_ycocg_0( rgb_0 : vec3<f32>) -> vec3<f32>
{
    return vec3<f32>(dot(rgb_0, vec3<f32>(0.25f, 0.5f, 0.25f)), 0.5f * (rgb_0.x - rgb_0.z), dot(rgb_0, vec3<f32>(-0.25f, 0.5f, -0.25f)));
}

fn scene_depth_at_0( texel_3 : vec2<i32>) -> f32
{
    var _S15 : vec3<i32> = vec3<i32>(texel_3, i32(0));
    return (textureLoad((depthTex_0), ((_S15)).xy, ((_S15)).z));
}

fn CloudedPictures_depth_0( texel_4 : vec2<i32>) -> f32
{
    return scene_depth_at_0(texel_4);
}

fn CloudedPictures_motion_0( texel_5 : vec2<i32>) -> vec2<f32>
{
    var _S16 : vec3<i32> = vec3<i32>(texel_5, i32(0));
    return (textureLoad((motionTex_0), ((_S16)).xy, ((_S16)).z).xy);
}

fn fullscreen_uv_to_ndc_0( uv_0 : vec2<f32>) -> vec2<f32>
{
    return vec2<f32>(uv_0.x * 2.0f - 1.0f, 1.0f - uv_0.y * 2.0f);
}

fn temporal_place_0( frame_0 : TemporalFrame_0,  ndc_0 : vec2<f32>,  depth_0 : f32) -> vec2<f32>
{
    var shown_0 : vec2<f32> = ndc_0 - frame_0.jitter_0;
    var _S17 : f32;
    if((depth_0 <= 0.0f))
    {
        _S17 = frame_0.sky_depth_0;
    }
    else
    {
        _S17 = depth_0;
    }
    var last_0 : vec4<f32> = (((vec4<f32>(shown_0, _S17, 1.0f)) * (frame_0.reprojection_1)));
    var _S18 : f32 = last_0.w;
    var _S19 : vec2<f32>;
    if((_S18 > 0.0f))
    {
        _S19 = ndc_0 + (last_0.xy / vec2<f32>(_S18) - shown_0);
    }
    else
    {
        _S19 = vec2<f32>(2.0f, 0.0f);
    }
    return _S19;
}

fn fullscreen_ndc_to_uv_0( ndc_1 : vec2<f32>) -> vec2<f32>
{
    return vec2<f32>(ndc_1.x * 0.5f + 0.5f, 0.5f - ndc_1.y * 0.5f);
}

fn temporal_clip_0( history_0 : vec3<f32>,  mean_1 : vec3<f32>,  reach_0 : vec3<f32>) -> vec3<f32>
{
    var offset_0 : vec3<f32> = history_0 - mean_1;
    var units_0 : vec3<f32> = abs(offset_0) / max(reach_0, vec3<f32>(9.9999997473787516e-05f));
    var _S20 : f32 = max(units_0.x, max(units_0.y, units_0.z));
    var _S21 : vec3<f32>;
    if((_S20 > 1.0f))
    {
        _S21 = mean_1 + offset_0 / vec3<f32>(_S20);
    }
    else
    {
        _S21 = history_0;
    }
    return _S21;
}

fn temporal_frames_0( before_0 : f32,  moved_0 : f32,  most_0 : f32) -> f32
{
    return min(before_0 * saturate(1.0f - moved_0 / 0.10000000149011612f) + 1.0f, most_0);
}

fn temporal_rgb_0( ycocg_0 : vec3<f32>) -> vec3<f32>
{
    var _S22 : f32 = ycocg_0.x;
    var _S23 : f32 = ycocg_0.z;
    var magenta_0 : f32 = _S22 - _S23;
    var _S24 : f32 = ycocg_0.y;
    return vec3<f32>(magenta_0 + _S24, _S22 + _S23, magenta_0 - _S24);
}

fn temporal_radiance_0( shown_1 : vec3<f32>,  exposure_3 : f32) -> vec3<f32>
{
    return shown_1 / vec3<f32>((max(1.0f - exposure_luminance_0(shown_1), 9.9999997473787516e-06f) * exposure_3));
}

fn hdr_safe_0( radiance_1 : vec3<f32>) -> vec3<f32>
{
    var _S25 : vec3<f32> = vec3<f32>(0.0f);
    return clamp(select(radiance_1, _S25, ((((bitcast<vec3<u32>>((radiance_1))) & (vec3<u32>(u32(2147483647))))) > vec3<u32>(u32(2139095040)))), _S25, vec3<f32>(65000.0f));
}

fn temporal_resolve_0( texel_6 : vec2<i32>,  size_1 : vec2<i32>,  frame_1 : TemporalFrame_0) -> vec4<f32>
{
    var motion_0 : vec2<f32>;
    var carried_0 : bool;
    var _S26 : vec3<f32> = CloudedPictures_color_0(texel_6);
    if(((frame_1.frames_0) < 1.0f))
    {
        return vec4<f32>(_S26, 1.0f);
    }
    var shown_2 : vec3<f32> = temporal_shown_0(_S26, frame_1.exposure_2);
    var last_1 : vec4<f32>;
    if(frame_1.held_0)
    {
        var _S27 : vec4<f32> = CloudedPictures_last_0(texel_6);
        last_1 = _S27;
        last_1[i32(3)] = min(_S27.w + 1.0f, frame_1.frames_0);
        var _S28 : vec3<f32> = temporal_shown_0(last_1.xyz, frame_1.exposure_2);
        last_1.x = _S28.x;
        last_1.y = _S28.y;
        last_1.z = _S28.z;
    }
    else
    {
        var _S29 : vec3<f32> = vec3<f32>(0.0f);
        var _S30 : vec2<f32> = vec2<f32>(0.0f);
        var nearest_0 : f32 = 0.0f;
        var moved_1 : f32 = 0.0f;
        var motion_1 : vec2<f32> = _S30;
        var y_1 : i32 = i32(-1);
        var sum_2 : vec3<f32> = _S29;
        var squares_0 : vec3<f32> = _S29;
        loop
        {
            if((y_1 <= i32(1)))
            {
            }
            else
            {
                break;
            }
            var moved_2 : f32 = moved_1;
            motion_0 = motion_1;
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
                var other_0 : vec2<i32> = clamp(texel_6 + vec2<i32>(x_1, y_1), vec2<i32>(i32(0)), size_1 - vec2<i32>(i32(1)));
                var around_0 : vec3<f32> = temporal_ycocg_0(temporal_shown_0(CloudedPictures_color_0(other_0), frame_1.exposure_2));
                var sum_3 : vec3<f32> = sum_2 + around_0;
                var squares_1 : vec3<f32> = squares_0 + around_0 * around_0;
                var _S31 : f32 = CloudedPictures_depth_0(other_0);
                var _S32 : f32 = max(nearest_0, _S31);
                if(!frame_1.moves_0)
                {
                    carried_0 = true;
                }
                else
                {
                    carried_0 = (_S31 <= moved_2);
                }
                if(carried_0)
                {
                    var _S33 : i32 = x_1 + i32(1);
                    nearest_0 = _S32;
                    x_1 = _S33;
                    sum_2 = sum_3;
                    squares_0 = squares_1;
                    continue;
                }
                var _S34 : vec2<f32> = CloudedPictures_motion_0(other_0);
                if(((_S34.x) >= 64.0f))
                {
                    var _S33 : i32 = x_1 + i32(1);
                    nearest_0 = _S32;
                    x_1 = _S33;
                    sum_2 = sum_3;
                    squares_0 = squares_1;
                    continue;
                }
                moved_2 = _S31;
                motion_0 = _S34;
                var _S33 : i32 = x_1 + i32(1);
                nearest_0 = _S32;
                x_1 = _S33;
                sum_2 = sum_3;
                squares_0 = squares_1;
            }
            var _S35 : i32 = y_1 + i32(1);
            moved_1 = moved_2;
            motion_1 = motion_0;
            y_1 = _S35;
        }
        var _S36 : vec2<f32> = vec2<f32>(size_1);
        var ndc_2 : vec2<f32> = fullscreen_uv_to_ndc_0((vec2<f32>(texel_6) + vec2<f32>(0.5f)) / _S36);
        if((moved_1 > 0.0f))
        {
            carried_0 = (moved_1 >= (0.94999998807907104f * nearest_0));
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
            motion_0 = temporal_place_0(frame_1, ndc_2, nearest_0);
        }
        if((any((((abs(motion_0)) > vec2<f32>(1.0f))))))
        {
            return vec4<f32>(_S26, 1.0f);
        }
        var _S37 : vec4<f32> = temporal_history_0(fullscreen_ndc_to_uv_0(motion_0) * _S36, size_1, frame_1.exposure_2);
        last_1 = _S37;
        var _S38 : vec3<f32> = vec3<f32>(9.0f);
        var mean_2 : vec3<f32> = sum_2 / _S38;
        var history_1 : vec3<f32> = temporal_ycocg_0(_S37.xyz);
        var kept_0 : vec3<f32> = temporal_clip_0(history_1, mean_2, vec3<f32>(1.25f) * sqrt(max(squares_0 / _S38 - mean_2 * mean_2, _S29)));
        last_1[i32(3)] = temporal_frames_0(_S37.w, length(kept_0 - history_1), frame_1.frames_0);
        var _S39 : vec3<f32> = temporal_rgb_0(kept_0);
        last_1.x = _S39.x;
        last_1.y = _S39.y;
        last_1.z = _S39.z;
    }
    return vec4<f32>(hdr_safe_0(temporal_radiance_0(mix(last_1.xyz, shown_2, vec3<f32>((1.0f / last_1.w))), frame_1.exposure_2)), last_1.w);
}

fn ScenePictures_last_0( texel_7 : vec2<i32>) -> vec4<f32>
{
    return last_texel_0(texel_7);
}

fn temporal_history_1( at_1 : vec2<f32>,  size_2 : vec2<i32>,  exposure_4 : f32) -> vec4<f32>
{
    var _S40 : vec2<f32> = at_1 - vec2<f32>(0.5f);
    var first_1 : vec2<f32> = floor(_S40);
    var f_1 : vec2<f32> = _S40 - first_1;
    var _S41 : vec2<f32> = vec2<f32>(0.60000002384185791f);
    var _S42 : vec2<f32> = _S41 * f_1;
    var _S43 : vec2<f32> = vec2<f32>(1.0f);
    var _S44 : vec2<f32> = vec2<f32>(1.3999999761581421f) * f_1;
    var _S45 : array<vec2<f32>, i32(4)> = array<vec2<f32>, i32(4)>( _S42 * (f_1 * (vec2<f32>(2.0f) - f_1) - _S43), _S43 + f_1 * f_1 * (_S44 - vec2<f32>(2.4000000953674316f)), f_1 * (_S41 + f_1 * (vec2<f32>(1.7999999523162842f) - _S44)), _S42 * f_1 * (f_1 - _S43) );
    var _S46 : vec4<f32> = vec4<f32>(0.0f);
    var _S47 : vec2<f32> = vec2<f32>(0.0f);
    var y_2 : i32 = i32(0);
    var sum_4 : vec4<f32> = _S46;
    var total_3 : vec2<f32> = _S47;
    loop
    {
        if((y_2 < i32(4)))
        {
        }
        else
        {
            break;
        }
        var x_2 : i32 = i32(0);
        var sum_5 : vec4<f32> = sum_4;
        var total_4 : vec2<f32> = total_3;
        loop
        {
            if((x_2 < i32(4)))
            {
            }
            else
            {
                break;
            }
            var across_1 : bool;
            if(x_2 == i32(1))
            {
                across_1 = true;
            }
            else
            {
                across_1 = x_2 == i32(2);
            }
            var down_1 : bool;
            if(y_2 == i32(1))
            {
                down_1 = true;
            }
            else
            {
                down_1 = y_2 == i32(2);
            }
            var _S48 : bool;
            if(!across_1)
            {
                _S48 = !down_1;
            }
            else
            {
                _S48 = false;
            }
            if(_S48)
            {
                x_2 = x_2 + i32(1);
                continue;
            }
            var weight_1 : f32 = _S45[x_2].x * _S45[y_2].y;
            var _S49 : bool;
            if(across_1)
            {
                _S49 = down_1;
            }
            else
            {
                _S49 = false;
            }
            var counted_1 : f32;
            if(_S49)
            {
                counted_1 = weight_1;
            }
            else
            {
                counted_1 = 0.0f;
            }
            var _S50 : vec2<i32> = vec2<i32>(i32(1));
            var _S51 : vec4<f32> = ScenePictures_last_0(clamp(vec2<i32>(first_1) + vec2<i32>(x_2, y_2) - _S50, vec2<i32>(i32(0)), size_2 - _S50));
            var total_5 : vec2<f32> = total_4 + vec2<f32>(weight_1, counted_1);
            sum_5 = sum_5 + vec4<f32>(vec3<f32>(weight_1) * temporal_shown_0(_S51.xyz, exposure_4), counted_1 * _S51.w);
            total_4 = total_5;
            x_2 = x_2 + i32(1);
        }
        y_2 = y_2 + i32(1);
        sum_4 = sum_5;
        total_3 = total_4;
    }
    return sum_4 / vec4<f32>(vec3<f32>(total_3.x), total_3.y);
}

fn ScenePictures_color_0( texel_8 : vec2<i32>) -> vec3<f32>
{
    var _S52 : vec3<i32> = vec3<i32>(texel_8, i32(0));
    return (textureLoad((sceneTex_0), ((_S52)).xy, ((_S52)).z)).xyz;
}

fn ScenePictures_depth_0( texel_9 : vec2<i32>) -> f32
{
    return scene_depth_at_0(texel_9);
}

fn ScenePictures_motion_0( texel_10 : vec2<i32>) -> vec2<f32>
{
    var _S53 : vec3<i32> = vec3<i32>(texel_10, i32(0));
    return (textureLoad((motionTex_0), ((_S53)).xy, ((_S53)).z).xy);
}

fn temporal_resolve_1( texel_11 : vec2<i32>,  size_3 : vec2<i32>,  frame_2 : TemporalFrame_0) -> vec4<f32>
{
    var motion_2 : vec2<f32>;
    var carried_1 : bool;
    var _S54 : vec3<f32> = ScenePictures_color_0(texel_11);
    if(((frame_2.frames_0) < 1.0f))
    {
        return vec4<f32>(_S54, 1.0f);
    }
    var shown_3 : vec3<f32> = temporal_shown_0(_S54, frame_2.exposure_2);
    var last_2 : vec4<f32>;
    if(frame_2.held_0)
    {
        var _S55 : vec4<f32> = ScenePictures_last_0(texel_11);
        last_2 = _S55;
        last_2[i32(3)] = min(_S55.w + 1.0f, frame_2.frames_0);
        var _S56 : vec3<f32> = temporal_shown_0(last_2.xyz, frame_2.exposure_2);
        last_2.x = _S56.x;
        last_2.y = _S56.y;
        last_2.z = _S56.z;
    }
    else
    {
        var _S57 : vec3<f32> = vec3<f32>(0.0f);
        var _S58 : vec2<f32> = vec2<f32>(0.0f);
        var nearest_1 : f32 = 0.0f;
        var moved_3 : f32 = 0.0f;
        var motion_3 : vec2<f32> = _S58;
        var y_3 : i32 = i32(-1);
        var sum_6 : vec3<f32> = _S57;
        var squares_2 : vec3<f32> = _S57;
        loop
        {
            if((y_3 <= i32(1)))
            {
            }
            else
            {
                break;
            }
            var moved_4 : f32 = moved_3;
            motion_2 = motion_3;
            var x_3 : i32 = i32(-1);
            loop
            {
                if((x_3 <= i32(1)))
                {
                }
                else
                {
                    break;
                }
                var other_1 : vec2<i32> = clamp(texel_11 + vec2<i32>(x_3, y_3), vec2<i32>(i32(0)), size_3 - vec2<i32>(i32(1)));
                var around_1 : vec3<f32> = temporal_ycocg_0(temporal_shown_0(ScenePictures_color_0(other_1), frame_2.exposure_2));
                var sum_7 : vec3<f32> = sum_6 + around_1;
                var squares_3 : vec3<f32> = squares_2 + around_1 * around_1;
                var _S59 : f32 = ScenePictures_depth_0(other_1);
                var _S60 : f32 = max(nearest_1, _S59);
                if(!frame_2.moves_0)
                {
                    carried_1 = true;
                }
                else
                {
                    carried_1 = (_S59 <= moved_4);
                }
                if(carried_1)
                {
                    var _S61 : i32 = x_3 + i32(1);
                    nearest_1 = _S60;
                    x_3 = _S61;
                    sum_6 = sum_7;
                    squares_2 = squares_3;
                    continue;
                }
                var _S62 : vec2<f32> = ScenePictures_motion_0(other_1);
                if(((_S62.x) >= 64.0f))
                {
                    var _S61 : i32 = x_3 + i32(1);
                    nearest_1 = _S60;
                    x_3 = _S61;
                    sum_6 = sum_7;
                    squares_2 = squares_3;
                    continue;
                }
                moved_4 = _S59;
                motion_2 = _S62;
                var _S61 : i32 = x_3 + i32(1);
                nearest_1 = _S60;
                x_3 = _S61;
                sum_6 = sum_7;
                squares_2 = squares_3;
            }
            var _S63 : i32 = y_3 + i32(1);
            moved_3 = moved_4;
            motion_3 = motion_2;
            y_3 = _S63;
        }
        var _S64 : vec2<f32> = vec2<f32>(size_3);
        var ndc_3 : vec2<f32> = fullscreen_uv_to_ndc_0((vec2<f32>(texel_11) + vec2<f32>(0.5f)) / _S64);
        if((moved_3 > 0.0f))
        {
            carried_1 = (moved_3 >= (0.94999998807907104f * nearest_1));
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
            motion_2 = temporal_place_0(frame_2, ndc_3, nearest_1);
        }
        if((any((((abs(motion_2)) > vec2<f32>(1.0f))))))
        {
            return vec4<f32>(_S54, 1.0f);
        }
        var _S65 : vec4<f32> = temporal_history_1(fullscreen_ndc_to_uv_0(motion_2) * _S64, size_3, frame_2.exposure_2);
        last_2 = _S65;
        var _S66 : vec3<f32> = vec3<f32>(9.0f);
        var mean_3 : vec3<f32> = sum_6 / _S66;
        var history_2 : vec3<f32> = temporal_ycocg_0(_S65.xyz);
        var kept_1 : vec3<f32> = temporal_clip_0(history_2, mean_3, vec3<f32>(1.25f) * sqrt(max(squares_2 / _S66 - mean_3 * mean_3, _S57)));
        last_2[i32(3)] = temporal_frames_0(_S65.w, length(kept_1 - history_2), frame_2.frames_0);
        var _S67 : vec3<f32> = temporal_rgb_0(kept_1);
        last_2.x = _S67.x;
        last_2.y = _S67.y;
        last_2.z = _S67.z;
    }
    return vec4<f32>(hdr_safe_0(temporal_radiance_0(mix(last_2.xyz, shown_3, vec3<f32>((1.0f / last_2.w))), frame_2.exposure_2)), last_2.w);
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
    var frame_3 : TemporalFrame_0;
    frame_3.reprojection_1 = mat4x4<f32>(temporalUniforms_0.reprojection_0.data_0[i32(0)][i32(0)], temporalUniforms_0.reprojection_0.data_0[i32(1)][i32(0)], temporalUniforms_0.reprojection_0.data_0[i32(2)][i32(0)], temporalUniforms_0.reprojection_0.data_0[i32(3)][i32(0)], temporalUniforms_0.reprojection_0.data_0[i32(0)][i32(1)], temporalUniforms_0.reprojection_0.data_0[i32(1)][i32(1)], temporalUniforms_0.reprojection_0.data_0[i32(2)][i32(1)], temporalUniforms_0.reprojection_0.data_0[i32(3)][i32(1)], temporalUniforms_0.reprojection_0.data_0[i32(0)][i32(2)], temporalUniforms_0.reprojection_0.data_0[i32(1)][i32(2)], temporalUniforms_0.reprojection_0.data_0[i32(2)][i32(2)], temporalUniforms_0.reprojection_0.data_0[i32(3)][i32(2)], temporalUniforms_0.reprojection_0.data_0[i32(0)][i32(3)], temporalUniforms_0.reprojection_0.data_0[i32(1)][i32(3)], temporalUniforms_0.reprojection_0.data_0[i32(2)][i32(3)], temporalUniforms_0.reprojection_0.data_0[i32(3)][i32(3)]);
    frame_3.jitter_0 = temporalUniforms_0.view_0.xy;
    frame_3.sky_depth_0 = temporalUniforms_0.view_0.z;
    frame_3.frames_0 = temporalUniforms_0.mean_0.x;
    frame_3.held_0 = ((temporalUniforms_0.mean_0.y) > 0.5f);
    frame_3.moves_0 = ((temporalUniforms_0.mean_0.z) > 0.5f);
    frame_3.exposure_2 = exposure_scale_0(exposureState_0[i32(0)]);
    var _S68 : vec4<f32> = temporal_resolve_0(vec2<i32>(position_0), vec2<i32>(i32(w_0), i32(h_0)), frame_3);
    return vec4<f32>(temporal_stored_0(_S68.xyz), _S68.w);
}

fn resolve_1( position_1 : vec2<f32>) -> vec4<f32>
{
    var w_1 : u32;
    var h_1 : u32;
    {var dim = textureDimensions((sceneTex_0));((w_1)) = dim.x;((h_1)) = dim.y;};
    var frame_4 : TemporalFrame_0;
    frame_4.reprojection_1 = mat4x4<f32>(temporalUniforms_0.reprojection_0.data_0[i32(0)][i32(0)], temporalUniforms_0.reprojection_0.data_0[i32(1)][i32(0)], temporalUniforms_0.reprojection_0.data_0[i32(2)][i32(0)], temporalUniforms_0.reprojection_0.data_0[i32(3)][i32(0)], temporalUniforms_0.reprojection_0.data_0[i32(0)][i32(1)], temporalUniforms_0.reprojection_0.data_0[i32(1)][i32(1)], temporalUniforms_0.reprojection_0.data_0[i32(2)][i32(1)], temporalUniforms_0.reprojection_0.data_0[i32(3)][i32(1)], temporalUniforms_0.reprojection_0.data_0[i32(0)][i32(2)], temporalUniforms_0.reprojection_0.data_0[i32(1)][i32(2)], temporalUniforms_0.reprojection_0.data_0[i32(2)][i32(2)], temporalUniforms_0.reprojection_0.data_0[i32(3)][i32(2)], temporalUniforms_0.reprojection_0.data_0[i32(0)][i32(3)], temporalUniforms_0.reprojection_0.data_0[i32(1)][i32(3)], temporalUniforms_0.reprojection_0.data_0[i32(2)][i32(3)], temporalUniforms_0.reprojection_0.data_0[i32(3)][i32(3)]);
    frame_4.jitter_0 = temporalUniforms_0.view_0.xy;
    frame_4.sky_depth_0 = temporalUniforms_0.view_0.z;
    frame_4.frames_0 = temporalUniforms_0.mean_0.x;
    frame_4.held_0 = ((temporalUniforms_0.mean_0.y) > 0.5f);
    frame_4.moves_0 = ((temporalUniforms_0.mean_0.z) > 0.5f);
    frame_4.exposure_2 = exposure_scale_0(exposureState_0[i32(0)]);
    var _S69 : vec4<f32> = temporal_resolve_1(vec2<i32>(position_1), vec2<i32>(i32(w_1), i32(h_1)), frame_4);
    return vec4<f32>(temporal_stored_0(_S69.xyz), _S69.w);
}

struct FullscreenVsOut_0
{
    @builtin(position) svPosition_0 : vec4<f32>,
    @location(0) uv_1 : vec2<f32>,
};

fn fullscreen_vs_0( vid_0 : u32) -> FullscreenVsOut_0
{
    var x_4 : f32 = f32(vid_0 / u32(2)) * 4.0f - 1.0f;
    var y_4 : f32 = f32(vid_0 % u32(2)) * 4.0f - 1.0f;
    var o_0 : FullscreenVsOut_0;
    o_0.svPosition_0 = vec4<f32>(x_4, y_4, 0.0f, 1.0f);
    o_0.uv_1 = vec2<f32>((x_4 + 1.0f) * 0.5f, 1.0f - (y_4 + 1.0f) * 0.5f);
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
fn fs_main( _S70 : pixelInput_0, @builtin(position) svPosition_1 : vec4<f32>) -> pixelOutput_0
{
    var _S71 : pixelOutput_0 = pixelOutput_0( resolve_1(svPosition_1.xy) );
    return _S71;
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
fn fs_clouds( _S72 : pixelInput_1, @builtin(position) svPosition_2 : vec4<f32>) -> pixelOutput_1
{
    var _S73 : pixelOutput_1 = pixelOutput_1( resolve_0(svPosition_2.xy) );
    return _S73;
}

