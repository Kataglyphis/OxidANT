@binding(0) @group(0) var<storage, read> vectorInputs_0 : array<u32>;

@binding(1) @group(0) var<storage, read_write> vectorOutputs_0 : array<u32>;

struct MovedEdge_0
{
     near_shade_0 : vec3<f32>,
     far_shade_0 : vec3<f32>,
     depths_0 : vec2<f32>,
     edge_0 : i32,
     was_0 : i32,
     size_0 : vec2<i32>,
     spanned_0 : f32,
     motion_near_0 : vec2<f32>,
     per_pixel_0 : i32,
};

struct TemporalFrame_0
{
     reprojection_0 : mat4x4<f32>,
     jitter_0 : vec2<f32>,
     sky_depth_0 : f32,
     frames_0 : f32,
     held_0 : bool,
     moves_0 : bool,
     exposure_0 : f32,
};

fn fullscreen_ndc_to_uv_0( ndc_0 : vec2<f32>) -> vec2<f32>
{
    return vec2<f32>(ndc_0.x * 0.5f + 0.5f, 0.5f - ndc_0.y * 0.5f);
}

fn MovedEdge_samples_0( this_0 : MovedEdge_0) -> i32
{
    return this_0.per_pixel_0;
}

struct TemporalPixel_0
{
     shown_0 : array<vec3<f32>, i32(4)>,
     apart_0 : bool,
};

fn MovedEdge_shade_0( this_1 : MovedEdge_0,  texel_0 : vec2<i32>,  at_0 : i32) -> vec3<f32>
{
    var _S1 : i32 = texel_0.x;
    var _S2 : vec3<f32>;
    if((_S1 < at_0))
    {
        _S2 = this_1.near_shade_0;
    }
    else
    {
        _S2 = this_1.far_shade_0;
    }
    return _S2 * vec3<f32>((1.0f + 0.125f * f32(((_S1 + i32(3) * texel_0.y) & (i32(3))))));
}

fn MovedEdge_sampled_0( this_2 : MovedEdge_0,  texel_1 : vec2<i32>,  index_0 : i32) -> vec3<f32>
{
    var _S3 : vec3<f32> = MovedEdge_shade_0(this_2, texel_1, this_2.edge_0);
    var _S4 : f32;
    if((texel_1.x) == (this_2.edge_0))
    {
        _S4 = 1.0f + 0.0625f * f32(index_0);
    }
    else
    {
        _S4 = 1.0f;
    }
    return _S3 * vec3<f32>(_S4);
}

fn exposure_luminance_0( color_0 : vec3<f32>) -> f32
{
    return dot(color_0, vec3<f32>(0.2125999927520752f, 0.71520000696182251f, 0.072200000286102295f));
}

fn temporal_shown_0( radiance_0 : vec3<f32>,  exposure_1 : f32) -> vec3<f32>
{
    var exposed_0 : vec3<f32> = radiance_0 * vec3<f32>(exposure_1);
    return exposed_0 / vec3<f32>((1.0f + exposure_luminance_0(exposed_0)));
}

fn temporal_pixel_0( texels_0 : MovedEdge_0,  texel_2 : vec2<i32>,  samples_0 : i32,  exposure_2 : f32) -> TemporalPixel_0
{
    var pixel_0 : TemporalPixel_0;
    pixel_0.apart_0 = false;
    var index_1 : i32 = i32(0);
    loop
    {
        if((index_1 < i32(4)))
        {
        }
        else
        {
            break;
        }
        var _S5 : i32 = index_1;
        var _S6 : bool = (index_1 < samples_0);
        var _S7 : vec3<f32>;
        if(_S6)
        {
            _S7 = temporal_shown_0(MovedEdge_sampled_0(texels_0, texel_2, index_1), exposure_2);
        }
        else
        {
            _S7 = vec3<f32>(0.0f);
        }
        pixel_0.shown_0[_S5] = _S7;
        var _S8 : bool;
        if(pixel_0.apart_0)
        {
            _S8 = true;
        }
        else
        {
            if(_S6)
            {
                _S8 = (any(((pixel_0.shown_0[_S5]) != (pixel_0.shown_0[i32(0)]))));
            }
            else
            {
                _S8 = false;
            }
        }
        pixel_0.apart_0 = _S8;
        index_1 = index_1 + i32(1);
    }
    return pixel_0;
}

const TEMPORAL_SAMPLES_0 : array<vec2<f32>, i32(4)> = array<vec2<f32>, i32(4)>( vec2<f32>(-0.125f, -0.375f), vec2<f32>(0.375f, -0.125f), vec2<f32>(-0.375f, 0.125f), vec2<f32>(0.125f, 0.375f) );
fn temporal_sample_place_0( index_2 : i32,  samples_1 : i32) -> vec2<f32>
{
    var _S9 : vec2<f32>;
    if(samples_1 == i32(4))
    {
        _S9 = TEMPORAL_SAMPLES_0[(index_2 & (i32(3)))];
    }
    else
    {
        _S9 = vec2<f32>(0.0f);
    }
    return _S9;
}

fn temporal_reading_0( texels_1 : MovedEdge_0,  texel_3 : vec2<i32>,  size_1 : vec2<i32>,  scene_0 : vec2<i32>,  nearest_0 : vec2<i32>,  frame_0 : TemporalFrame_0) -> vec4<f32>
{
    var _S10 : vec2<f32> = vec2<f32>(0.5f);
    var _S11 : vec2<f32> = vec2<f32>(size_1);
    var _S12 : vec2<f32> = vec2<f32>(scene_0);
    var _S13 : vec2<f32> = (vec2<f32>(texel_3) + _S10) / _S11 * _S12;
    var _S14 : vec2<f32> = (fullscreen_ndc_to_uv_0(frame_0.jitter_0) - fullscreen_ndc_to_uv_0(vec2<f32>(0.0f))) * _S12;
    var _S15 : i32 = MovedEdge_samples_0(texels_1);
    var _S16 : vec3<f32> = vec3<f32>(0.0f);
    var y_0 : i32 = i32(-1);
    var sum_0 : vec3<f32> = _S16;
    var total_0 : f32 = 0.0f;
    loop
    {
        if((y_0 <= i32(1)))
        {
        }
        else
        {
            break;
        }
        var x_0 : i32 = i32(-1);
        loop
        {
            if((x_0 <= i32(1)))
            {
            }
            else
            {
                break;
            }
            var other_0 : vec2<i32> = clamp(nearest_0 + vec2<i32>(x_0, y_0), vec2<i32>(i32(0)), scene_0 - vec2<i32>(i32(1)));
            var pixel_1 : TemporalPixel_0 = temporal_pixel_0(texels_1, other_0, _S15, frame_0.exposure_0);
            var _S17 : i32;
            if(pixel_1.apart_0)
            {
                _S17 = _S15;
            }
            else
            {
                _S17 = i32(1);
            }
            var index_3 : i32 = i32(0);
            var sum_1 : vec3<f32> = sum_0;
            var total_1 : f32 = total_0;
            loop
            {
                if((index_3 < _S17))
                {
                }
                else
                {
                    break;
                }
                var off_0 : vec2<f32> = (vec2<f32>(other_0) + _S10 + temporal_sample_place_0(index_3, _S17) - _S14 - _S13) * _S11 / _S12;
                var weight_0 : f32 = exp(-2.2899999618530273f * dot(off_0, off_0)) / f32(_S17);
                var sum_2 : vec3<f32> = sum_1 + vec3<f32>(weight_0) * pixel_1.shown_0[index_3];
                var total_2 : f32 = total_1 + weight_0;
                index_3 = index_3 + i32(1);
                sum_1 = sum_2;
                total_1 = total_2;
            }
            x_0 = x_0 + i32(1);
            sum_0 = sum_1;
            total_0 = total_1;
        }
        y_0 = y_0 + i32(1);
    }
    return vec4<f32>(sum_0 / vec3<f32>(total_0), max(total_0, 0.0099999997764825821f));
}

fn temporal_nearest_0( texel_4 : vec2<i32>,  size_2 : vec2<i32>,  scene_1 : vec2<i32>,  jitter_1 : vec2<f32>) -> vec2<i32>
{
    var _S18 : vec2<f32> = vec2<f32>(scene_1);
    return clamp(vec2<i32>(floor((vec2<f32>(texel_4) + vec2<f32>(0.5f)) / vec2<f32>(size_2) * _S18 + (fullscreen_ndc_to_uv_0(jitter_1) - fullscreen_ndc_to_uv_0(vec2<f32>(0.0f))) * _S18)), vec2<i32>(i32(0)), scene_1 - vec2<i32>(i32(1)));
}

fn MovedEdge_color_0( this_3 : MovedEdge_0,  texel_5 : vec2<i32>) -> vec3<f32>
{
    return MovedEdge_shade_0(this_3, texel_5, this_3.edge_0);
}

fn temporal_radiance_0( shown_1 : vec3<f32>,  exposure_3 : f32) -> vec3<f32>
{
    return shown_1 / vec3<f32>((max(1.0f - exposure_luminance_0(shown_1), 9.9999997473787516e-06f) * exposure_3));
}

fn MovedEdge_last_0( this_4 : MovedEdge_0,  texel_6 : vec2<i32>) -> vec4<f32>
{
    var _S19 : vec3<f32> = MovedEdge_shade_0(this_4, texel_6, this_4.was_0);
    var _S20 : f32;
    if(((texel_6.x) < (this_4.was_0)))
    {
        _S20 = this_4.spanned_0;
    }
    else
    {
        _S20 = 0.5f * this_4.spanned_0;
    }
    return vec4<f32>(_S19, _S20);
}

fn temporal_ycocg_0( rgb_0 : vec3<f32>) -> vec3<f32>
{
    return vec3<f32>(dot(rgb_0, vec3<f32>(0.25f, 0.5f, 0.25f)), 0.5f * (rgb_0.x - rgb_0.z), dot(rgb_0, vec3<f32>(-0.25f, 0.5f, -0.25f)));
}

fn MovedEdge_depth_0( this_5 : MovedEdge_0,  texel_7 : vec2<i32>) -> f32
{
    var _S21 : f32;
    if(((texel_7.x) < (this_5.edge_0)))
    {
        _S21 = this_5.depths_0.x;
    }
    else
    {
        _S21 = this_5.depths_0.y;
    }
    return _S21;
}

fn MovedEdge_motion_0( this_6 : MovedEdge_0,  texel_8 : vec2<i32>) -> vec2<f32>
{
    var _S22 : vec2<f32>;
    if(((texel_8.x) < (this_6.edge_0)))
    {
        _S22 = this_6.motion_near_0;
    }
    else
    {
        _S22 = vec2<f32>(64.0f);
    }
    return _S22;
}

fn fullscreen_uv_to_ndc_0( uv_0 : vec2<f32>) -> vec2<f32>
{
    return vec2<f32>(uv_0.x * 2.0f - 1.0f, 1.0f - uv_0.y * 2.0f);
}

fn temporal_place_0( frame_1 : TemporalFrame_0,  ndc_1 : vec2<f32>,  depth_0 : f32) -> vec2<f32>
{
    var shown_2 : vec2<f32> = ndc_1 - frame_1.jitter_0;
    var _S23 : f32;
    if((depth_0 <= 0.0f))
    {
        _S23 = frame_1.sky_depth_0;
    }
    else
    {
        _S23 = depth_0;
    }
    var last_0 : vec4<f32> = (((vec4<f32>(shown_2, _S23, 1.0f)) * (frame_1.reprojection_0)));
    var _S24 : f32 = last_0.w;
    var _S25 : vec2<f32>;
    if((_S24 > 0.0f))
    {
        _S25 = ndc_1 + (last_0.xy / vec2<f32>(_S24) - shown_2);
    }
    else
    {
        _S25 = vec2<f32>(2.0f, 0.0f);
    }
    return _S25;
}

fn temporal_history_0( texels_2 : MovedEdge_0,  at_1 : vec2<f32>,  size_3 : vec2<i32>,  exposure_4 : f32) -> vec4<f32>
{
    var _S26 : vec2<f32> = at_1 - vec2<f32>(0.5f);
    var first_0 : vec2<f32> = floor(_S26);
    var f_0 : vec2<f32> = _S26 - first_0;
    var _S27 : vec2<f32> = vec2<f32>(0.60000002384185791f);
    var _S28 : vec2<f32> = _S27 * f_0;
    var _S29 : vec2<f32> = vec2<f32>(1.0f);
    var _S30 : vec2<f32> = vec2<f32>(1.3999999761581421f) * f_0;
    var _S31 : array<vec2<f32>, i32(4)> = array<vec2<f32>, i32(4)>( _S28 * (f_0 * (vec2<f32>(2.0f) - f_0) - _S29), _S29 + f_0 * f_0 * (_S30 - vec2<f32>(2.4000000953674316f)), f_0 * (_S27 + f_0 * (vec2<f32>(1.7999999523162842f) - _S30)), _S28 * f_0 * (f_0 - _S29) );
    var _S32 : vec4<f32> = vec4<f32>(0.0f);
    var _S33 : vec2<f32> = vec2<f32>(0.0f);
    var y_1 : i32 = i32(0);
    var sum_3 : vec4<f32> = _S32;
    var total_3 : vec2<f32> = _S33;
    loop
    {
        if((y_1 < i32(4)))
        {
        }
        else
        {
            break;
        }
        var x_1 : i32 = i32(0);
        var sum_4 : vec4<f32> = sum_3;
        var total_4 : vec2<f32> = total_3;
        loop
        {
            if((x_1 < i32(4)))
            {
            }
            else
            {
                break;
            }
            var across_0 : bool;
            if(x_1 == i32(1))
            {
                across_0 = true;
            }
            else
            {
                across_0 = x_1 == i32(2);
            }
            var down_0 : bool;
            if(y_1 == i32(1))
            {
                down_0 = true;
            }
            else
            {
                down_0 = y_1 == i32(2);
            }
            var _S34 : bool;
            if(!across_0)
            {
                _S34 = !down_0;
            }
            else
            {
                _S34 = false;
            }
            if(_S34)
            {
                x_1 = x_1 + i32(1);
                continue;
            }
            var weight_1 : f32 = _S31[x_1].x * _S31[y_1].y;
            var _S35 : bool;
            if(across_0)
            {
                _S35 = down_0;
            }
            else
            {
                _S35 = false;
            }
            var counted_0 : f32;
            if(_S35)
            {
                counted_0 = weight_1;
            }
            else
            {
                counted_0 = 0.0f;
            }
            var _S36 : vec2<i32> = vec2<i32>(i32(1));
            var last_1 : vec4<f32> = MovedEdge_last_0(texels_2, clamp(vec2<i32>(first_0) + vec2<i32>(x_1, y_1) - _S36, vec2<i32>(i32(0)), size_3 - _S36));
            var total_5 : vec2<f32> = total_4 + vec2<f32>(weight_1, counted_0);
            sum_4 = sum_4 + vec4<f32>(vec3<f32>(weight_1) * temporal_shown_0(last_1.xyz, exposure_4), counted_0 * last_1.w);
            total_4 = total_5;
            x_1 = x_1 + i32(1);
        }
        y_1 = y_1 + i32(1);
        sum_3 = sum_4;
        total_3 = total_4;
    }
    return sum_3 / vec4<f32>(vec3<f32>(total_3.x), total_3.y);
}

fn temporal_clip_0( history_0 : vec3<f32>,  mean_0 : vec3<f32>,  reach_0 : vec3<f32>) -> vec3<f32>
{
    var offset_0 : vec3<f32> = history_0 - mean_0;
    var units_0 : vec3<f32> = abs(offset_0) / max(reach_0, vec3<f32>(9.9999997473787516e-05f));
    var _S37 : f32 = max(units_0.x, max(units_0.y, units_0.z));
    var _S38 : vec3<f32>;
    if((_S37 > 1.0f))
    {
        _S38 = mean_0 + offset_0 / vec3<f32>(_S37);
    }
    else
    {
        _S38 = history_0;
    }
    return _S38;
}

fn temporal_frames_0( before_0 : f32,  moved_0 : f32,  share_0 : f32,  most_0 : f32) -> f32
{
    return min(before_0 * saturate(1.0f - moved_0 / 0.10000000149011612f) + share_0, most_0);
}

fn temporal_rgb_0( ycocg_0 : vec3<f32>) -> vec3<f32>
{
    var _S39 : f32 = ycocg_0.x;
    var _S40 : f32 = ycocg_0.z;
    var magenta_0 : f32 = _S39 - _S40;
    var _S41 : f32 = ycocg_0.y;
    return vec3<f32>(magenta_0 + _S41, _S39 + _S40, magenta_0 - _S41);
}

fn hdr_safe_0( radiance_1 : vec3<f32>) -> vec3<f32>
{
    var _S42 : vec3<f32> = vec3<f32>(0.0f);
    return clamp(select(radiance_1, _S42, ((((bitcast<vec3<u32>>((radiance_1))) & (vec3<u32>(u32(2147483647))))) > vec3<u32>(u32(2139095040)))), _S42, vec3<f32>(65000.0f));
}

fn temporal_resolve_0( texels_3 : MovedEdge_0,  texel_9 : vec2<i32>,  size_4 : vec2<i32>,  scene_2 : vec2<i32>,  frame_2 : TemporalFrame_0) -> vec4<f32>
{
    var motion_0 : vec2<f32>;
    var carried_0 : bool;
    var whole_0 : bool = (all((scene_2 == size_4)));
    var center_0 : vec2<i32>;
    if(whole_0)
    {
        center_0 = texel_9;
    }
    else
    {
        center_0 = temporal_nearest_0(texel_9, size_4, scene_2, frame_2.jitter_0);
    }
    var color_1 : vec3<f32> = MovedEdge_color_0(texels_3, center_0);
    var _S43 : vec4<f32> = vec4<f32>(temporal_shown_0(color_1, frame_2.exposure_0), 1.0f);
    var color_2 : vec3<f32>;
    var reading_0 : vec4<f32>;
    if(!whole_0)
    {
        var reading_1 : vec4<f32> = temporal_reading_0(texels_3, texel_9, size_4, scene_2, center_0, frame_2);
        color_2 = temporal_radiance_0(reading_1.xyz, frame_2.exposure_0);
        reading_0 = reading_1;
    }
    else
    {
        color_2 = color_1;
        reading_0 = _S43;
    }
    var _S44 : f32 = reading_0.w;
    var alone_0 : vec4<f32> = vec4<f32>(color_2, _S44);
    if(((frame_2.frames_0) < 1.0f))
    {
        return alone_0;
    }
    var last_2 : vec4<f32>;
    if(frame_2.held_0)
    {
        var _S45 : vec4<f32> = MovedEdge_last_0(texels_3, texel_9);
        last_2 = _S45;
        last_2[i32(3)] = min(_S45.w + _S44, frame_2.frames_0);
        var _S46 : vec3<f32> = temporal_shown_0(last_2.xyz, frame_2.exposure_0);
        last_2.x = _S46.x;
        last_2.y = _S46.y;
        last_2.z = _S46.z;
    }
    else
    {
        var _S47 : vec3<f32> = vec3<f32>(0.0f);
        var _S48 : vec2<f32> = vec2<f32>(0.0f);
        var nearest_1 : f32 = 0.0f;
        var moved_1 : f32 = 0.0f;
        var motion_1 : vec2<f32> = _S48;
        var y_2 : i32 = i32(-1);
        var sum_5 : vec3<f32> = _S47;
        var squares_0 : vec3<f32> = _S47;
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
                var around_0 : vec3<f32> = temporal_ycocg_0(temporal_shown_0(MovedEdge_color_0(texels_3, other_1), frame_2.exposure_0));
                var sum_6 : vec3<f32> = sum_5 + around_0;
                var squares_1 : vec3<f32> = squares_0 + around_0 * around_0;
                var depth_1 : f32 = MovedEdge_depth_0(texels_3, other_1);
                var _S49 : f32 = max(nearest_1, depth_1);
                if(!frame_2.moves_0)
                {
                    carried_0 = true;
                }
                else
                {
                    carried_0 = (depth_1 <= moved_2);
                }
                if(carried_0)
                {
                    var _S50 : i32 = x_2 + i32(1);
                    nearest_1 = _S49;
                    x_2 = _S50;
                    sum_5 = sum_6;
                    squares_0 = squares_1;
                    continue;
                }
                var own_0 : vec2<f32> = MovedEdge_motion_0(texels_3, other_1);
                if(((own_0.x) >= 64.0f))
                {
                    var _S50 : i32 = x_2 + i32(1);
                    nearest_1 = _S49;
                    x_2 = _S50;
                    sum_5 = sum_6;
                    squares_0 = squares_1;
                    continue;
                }
                moved_2 = depth_1;
                motion_0 = own_0;
                var _S50 : i32 = x_2 + i32(1);
                nearest_1 = _S49;
                x_2 = _S50;
                sum_5 = sum_6;
                squares_0 = squares_1;
            }
            var _S51 : i32 = y_2 + i32(1);
            moved_1 = moved_2;
            motion_1 = motion_0;
            y_2 = _S51;
        }
        var _S52 : vec2<f32> = vec2<f32>(size_4);
        var ndc_2 : vec2<f32> = fullscreen_uv_to_ndc_0((vec2<f32>(texel_9) + vec2<f32>(0.5f)) / _S52);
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
        var _S53 : vec4<f32> = temporal_history_0(texels_3, fullscreen_ndc_to_uv_0(motion_0) * _S52, size_4, frame_2.exposure_0);
        last_2 = _S53;
        var _S54 : vec3<f32> = vec3<f32>(9.0f);
        var mean_1 : vec3<f32> = sum_5 / _S54;
        var history_1 : vec3<f32> = temporal_ycocg_0(_S53.xyz);
        var kept_0 : vec3<f32> = temporal_clip_0(history_1, mean_1, vec3<f32>(1.25f) * sqrt(max(squares_0 / _S54 - mean_1 * mean_1, _S47)));
        last_2[i32(3)] = temporal_frames_0(_S53.w, length(kept_0 - history_1), _S44, frame_2.frames_0);
        var _S55 : vec3<f32> = temporal_rgb_0(kept_0);
        last_2.x = _S55.x;
        last_2.y = _S55.y;
        last_2.z = _S55.z;
    }
    return vec4<f32>(hdr_safe_0(temporal_radiance_0(mix(last_2.xyz, reading_0.xyz, vec3<f32>((_S44 / last_2.w))), frame_2.exposure_0)), last_2.w);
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
    var word_0 : u32 = vectorInputs_0[(*this_7).at_2];
    (*this_7).at_2 = (*this_7).at_2 + u32(1);
    return word_0;
}

fn VectorInputs_f32_0( this_8 : ptr<function, VectorInputs_0>) -> f32
{
    var _S56 : u32 = VectorInputs_u32_0(&((*this_8)));
    return (bitcast<f32>((_S56)));
}

fn VectorInputs_f32x3_0( this_9 : ptr<function, VectorInputs_0>) -> vec3<f32>
{
    var x_3 : f32 = VectorInputs_f32_0(&((*this_9)));
    var y_3 : f32 = VectorInputs_f32_0(&((*this_9)));
    var z_0 : f32 = VectorInputs_f32_0(&((*this_9)));
    return vec3<f32>(x_3, y_3, z_0);
}

fn VectorInputs_f32x2_0( this_10 : ptr<function, VectorInputs_0>) -> vec2<f32>
{
    var x_4 : f32 = VectorInputs_f32_0(&((*this_10)));
    var y_4 : f32 = VectorInputs_f32_0(&((*this_10)));
    return vec2<f32>(x_4, y_4);
}

fn VectorInputs_f32x4_0( this_11 : ptr<function, VectorInputs_0>) -> vec4<f32>
{
    var xyz_0 : vec3<f32> = VectorInputs_f32x3_0(&((*this_11)));
    var w_0 : f32 = VectorInputs_f32_0(&((*this_11)));
    return vec4<f32>(xyz_0, w_0);
}

fn fullscreen_ndc_uv_y_sign_0() -> f32
{
    return -1.0f;
}

fn VectorInputs_i32_0( this_12 : ptr<function, VectorInputs_0>) -> i32
{
    var _S57 : u32 = VectorInputs_u32_0(&((*this_12)));
    return (bitcast<i32>((_S57)));
}

fn pair_input_0( inputs_1 : ptr<function, VectorInputs_0>) -> vec2<i32>
{
    var x_5 : i32 = VectorInputs_i32_0(&((*inputs_1)));
    var y_5 : i32 = VectorInputs_i32_0(&((*inputs_1)));
    return vec2<i32>(x_5, y_5);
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

fn VectorOutputs_put_0( this_13 : ptr<function, VectorOutputs_0>,  word_1 : u32)
{
    vectorOutputs_0[(*this_13).at_3] = word_1;
    (*this_13).at_3 = (*this_13).at_3 + u32(1);
    return;
}

fn VectorOutputs_put_1( this_14 : ptr<function, VectorOutputs_0>,  value_0 : f32)
{
    VectorOutputs_put_0(&((*this_14)), (bitcast<u32>((value_0))));
    return;
}

fn VectorOutputs_put_2( this_15 : ptr<function, VectorOutputs_0>,  value_1 : vec3<f32>)
{
    VectorOutputs_put_1(&((*this_15)), value_1.x);
    VectorOutputs_put_1(&((*this_15)), value_1.y);
    VectorOutputs_put_1(&((*this_15)), value_1.z);
    return;
}

fn temporal_stored_0( radiance_2 : vec3<f32>) -> vec3<f32>
{
    return (bitcast<vec3<f32>>(((((bitcast<vec3<u32>>((radiance_2))) + vec3<u32>(u32(4096))) & (vec3<u32>(u32(4294959104)))))));
}

fn VectorOutputs_put_3( this_16 : ptr<function, VectorOutputs_0>,  value_2 : vec2<f32>)
{
    VectorOutputs_put_1(&((*this_16)), value_2.x);
    VectorOutputs_put_1(&((*this_16)), value_2.y);
    return;
}

fn VectorOutputs_put_4( this_17 : ptr<function, VectorOutputs_0>,  value_3 : vec4<f32>)
{
    VectorOutputs_put_2(&((*this_17)), value_3.xyz);
    VectorOutputs_put_1(&((*this_17)), value_3.w);
    return;
}

fn temporal_motion_0( now_0 : vec4<f32>,  last_3 : vec4<f32>,  jitter_2 : vec2<f32>) -> vec2<f32>
{
    var _S58 : f32 = last_3.w;
    if((_S58 <= 0.0f))
    {
        return vec2<f32>(4.0f, 0.0f);
    }
    return clamp(last_3.xy / vec2<f32>(_S58) - (now_0.xy / vec2<f32>(now_0.w) - jitter_2), vec2<f32>(-4.0f), vec2<f32>(4.0f));
}

fn temporal_drawn_0( depth_2 : f32,  slope_0 : f32,  drawn_0 : f32) -> bool
{
    return ((abs(drawn_0 - depth_2)) <= (slope_0 + 0.00019999999494757503f * depth_2));
}

@compute
@workgroup_size(1, 1, 1)
fn temporal_test_main(@builtin(global_invocation_id) tid_0 : vec3<u32>)
{
    var _S59 : u32 = tid_0.x;
    var inputs_2 : VectorInputs_0 = vector_inputs_0(_S59);
    var radiance_3 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_2));
    var shown_3 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_2));
    var history_2 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_2));
    var mean_2 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_2));
    var reach_1 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_2));
    var moved_3 : f32 = VectorInputs_f32_0(&(inputs_2));
    var ndc_3 : vec2<f32> = VectorInputs_f32x2_0(&(inputs_2));
    var depth_3 : f32 = VectorInputs_f32_0(&(inputs_2));
    var at_4 : vec2<f32> = VectorInputs_f32x2_0(&(inputs_2));
    var toLastX_0 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_2));
    var toLastY_0 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_2));
    var toLastW_0 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_2));
    var jitter_3 : vec2<f32> = VectorInputs_f32x2_0(&(inputs_2));
    var up_0 : f32 = - fullscreen_ndc_uv_y_sign_0();
    var mirrored_0 : vec4<f32> = vec4<f32>(1.0f, up_0, 1.0f, 1.0f);
    var frame_3 : TemporalFrame_0;
    frame_3.reprojection_0 = mat4x4<f32>(toLastX_0 * mirrored_0, toLastY_0 * mirrored_0 * vec4<f32>(up_0), vec4<f32>(0.0f), toLastW_0 * mirrored_0);
    var _S60 : vec2<f32> = vec2<f32>(jitter_3.x, jitter_3.y * up_0);
    frame_3.jitter_0 = _S60;
    var _S61 : f32 = VectorInputs_f32_0(&(inputs_2));
    frame_3.sky_depth_0 = _S61;
    var _S62 : f32 = VectorInputs_f32_0(&(inputs_2));
    frame_3.frames_0 = _S62;
    var _S63 : u32 = VectorInputs_u32_0(&(inputs_2));
    frame_3.held_0 = _S63 != u32(0);
    var _S64 : f32 = VectorInputs_f32_0(&(inputs_2));
    frame_3.exposure_0 = _S64;
    var texel_10 : vec2<i32> = pair_input_0(&(inputs_2));
    var picture_0 : MovedEdge_0;
    var _S65 : vec2<i32> = pair_input_0(&(inputs_2));
    picture_0.size_0 = _S65;
    var _S66 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_2));
    picture_0.near_shade_0 = _S66;
    var _S67 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_2));
    picture_0.far_shade_0 = _S67;
    var _S68 : vec2<f32> = VectorInputs_f32x2_0(&(inputs_2));
    picture_0.depths_0 = _S68;
    var _S69 : i32 = VectorInputs_i32_0(&(inputs_2));
    picture_0.edge_0 = _S69;
    var _S70 : i32 = VectorInputs_i32_0(&(inputs_2));
    picture_0.was_0 = _S70;
    var _S71 : f32 = VectorInputs_f32_0(&(inputs_2));
    picture_0.spanned_0 = _S71;
    var _S72 : u32 = VectorInputs_u32_0(&(inputs_2));
    frame_3.moves_0 = _S72 != u32(0);
    var _S73 : vec2<f32> = VectorInputs_f32x2_0(&(inputs_2));
    var _S74 : vec2<f32> = vec2<f32>(1.0f, up_0);
    picture_0.motion_near_0 = _S73 * _S74;
    var _S75 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_2));
    var now_1 : vec4<f32> = _S75 * mirrored_0;
    var _S76 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_2));
    var before_1 : vec4<f32> = _S76 * mirrored_0;
    var slope_1 : f32 = VectorInputs_f32_0(&(inputs_2));
    var drawn_1 : f32 = VectorInputs_f32_0(&(inputs_2));
    var larger_0 : vec2<i32> = pair_input_0(&(inputs_2));
    var target_0 : vec2<i32> = pair_input_0(&(inputs_2));
    var _S77 : i32 = VectorInputs_i32_0(&(inputs_2));
    picture_0.per_pixel_0 = _S77;
    var outputs_1 : VectorOutputs_0 = vector_outputs_0(_S59);
    VectorOutputs_put_2(&(outputs_1), temporal_shown_0(radiance_3, _S64));
    VectorOutputs_put_2(&(outputs_1), temporal_radiance_0(shown_3, _S64));
    VectorOutputs_put_2(&(outputs_1), temporal_stored_0(radiance_3));
    VectorOutputs_put_2(&(outputs_1), temporal_ycocg_0(radiance_3));
    VectorOutputs_put_2(&(outputs_1), temporal_rgb_0(history_2));
    VectorOutputs_put_3(&(outputs_1), temporal_place_0(frame_3, vec2<f32>(ndc_3.x, ndc_3.y * up_0), depth_3) * _S74);
    VectorOutputs_put_2(&(outputs_1), temporal_clip_0(history_2, mean_2, reach_1));
    VectorOutputs_put_1(&(outputs_1), temporal_frames_0(_S71, moved_3, 1.0f, max(_S62, 1.0f)));
    VectorOutputs_put_4(&(outputs_1), temporal_history_0(picture_0, at_4, _S65, _S64));
    VectorOutputs_put_4(&(outputs_1), temporal_resolve_0(picture_0, texel_10, _S65, _S65, frame_3));
    VectorOutputs_put_3(&(outputs_1), temporal_motion_0(now_1, before_1, _S60) * _S74);
    var _S78 : u32;
    if(temporal_drawn_0(depth_3, slope_1, drawn_1))
    {
        _S78 = u32(1);
    }
    else
    {
        _S78 = u32(0);
    }
    VectorOutputs_put_0(&(outputs_1), _S78);
    var nearest_2 : vec2<i32> = temporal_nearest_0(target_0, larger_0, picture_0.size_0, frame_3.jitter_0);
    VectorOutputs_put_0(&(outputs_1), u32(nearest_2.x));
    VectorOutputs_put_0(&(outputs_1), u32(nearest_2.y));
    VectorOutputs_put_3(&(outputs_1), temporal_sample_place_0(((target_0.x) & (i32(3))), picture_0.per_pixel_0));
    var pixel_2 : TemporalPixel_0 = temporal_pixel_0(picture_0, nearest_2, picture_0.per_pixel_0, frame_3.exposure_0);
    VectorOutputs_put_2(&(outputs_1), pixel_2.shown_0[i32(0)]);
    VectorOutputs_put_2(&(outputs_1), pixel_2.shown_0[i32(3)]);
    if(pixel_2.apart_0)
    {
        _S78 = u32(1);
    }
    else
    {
        _S78 = u32(0);
    }
    VectorOutputs_put_0(&(outputs_1), _S78);
    VectorOutputs_put_4(&(outputs_1), temporal_reading_0(picture_0, target_0, larger_0, picture_0.size_0, nearest_2, frame_3));
    VectorOutputs_put_4(&(outputs_1), temporal_resolve_0(picture_0, target_0, larger_0, picture_0.size_0, frame_3));
    return;
}

