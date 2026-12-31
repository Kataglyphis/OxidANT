@binding(0) @group(0) var sceneDepth_0 : texture_depth_2d;

@binding(1) @group(0) var depthBelow_0 : texture_2d<f32>;

@binding(2) @group(0) var litBelow_0 : texture_2d<f32>;

@binding(3) @group(0) var litSampler_0 : sampler;

struct FullscreenVsOut_0
{
    @builtin(position) svPosition_0 : vec4<f32>,
    @location(0) uv_0 : vec2<f32>,
};

fn fullscreen_vs_0( vid_0 : u32) -> FullscreenVsOut_0
{
    var x_0 : f32 = f32(vid_0 / u32(2)) * 4.0f - 1.0f;
    var y_0 : f32 = f32(vid_0 % u32(2)) * 4.0f - 1.0f;
    var o_0 : FullscreenVsOut_0;
    o_0.svPosition_0 = vec4<f32>(x_0, y_0, 0.0f, 1.0f);
    o_0.uv_0 = vec2<f32>((x_0 + 1.0f) * 0.5f, 1.0f - (y_0 + 1.0f) * 0.5f);
    return o_0;
}

@vertex
fn vs_main(@builtin(vertex_index) vid_1 : u32) -> FullscreenVsOut_0
{
    return fullscreen_vs_0(vid_1);
}

fn ssr_level_size_0( size_0 : vec2<i32>,  level_0 : i32) -> vec2<i32>
{
    return max((size_0 >> (vec2<u32>(u32(level_0)))), vec2<i32>(i32(1), i32(1)));
}

fn ssr_last_source_0( texel_0 : vec2<i32>,  size_1 : vec2<i32>,  source_0 : vec2<i32>) -> vec2<i32>
{
    var _S1 : vec2<i32> = vec2<i32>(i32(1));
    var _S2 : vec2<i32> = min(texel_0 * vec2<i32>(i32(2)) + _S1, source_0 - _S1);
    var _S3 : i32;
    if(((texel_0.x + i32(1)) >= (size_1.x)))
    {
        _S3 = source_0.x - i32(1);
    }
    else
    {
        _S3 = _S2.x;
    }
    var _S4 : i32;
    if(((texel_0.y + i32(1)) >= (size_1.y)))
    {
        _S4 = source_0.y - i32(1);
    }
    else
    {
        _S4 = _S2.y;
    }
    return vec2<i32>(_S3, _S4);
}

struct pixelOutput_0
{
    @location(0) output_0 : f32,
};

struct pixelInput_0
{
    @location(0) uv_1 : vec2<f32>,
};

@fragment
fn fs_nearest_first( _S5 : pixelInput_0, @builtin(position) svPosition_1 : vec4<f32>) -> pixelOutput_0
{
    var width_0 : u32;
    var height_0 : u32;
    {var dim = textureDimensions((sceneDepth_0));((width_0)) = dim.x;((height_0)) = dim.y;};
    var source_1 : vec2<i32> = vec2<i32>(i32(width_0), i32(height_0));
    var _S6 : vec2<i32> = vec2<i32>(svPosition_1.xy);
    var _S7 : vec2<i32> = ssr_last_source_0(_S6, ssr_level_size_0(source_1, i32(1)), source_1);
    var _S8 : i32 = i32(2) * _S6.y;
    var nearest_0 : f32 = 0.0f;
    var y_1 : i32 = _S8;
    loop
    {
        if((y_1 <= (_S7.y)))
        {
        }
        else
        {
            break;
        }
        var x_1 : i32 = i32(2) * _S6.x;
        loop
        {
            if((x_1 <= (_S7.x)))
            {
            }
            else
            {
                break;
            }
            var _S9 : vec3<i32> = vec3<i32>(x_1, y_1, i32(0));
            var _S10 : f32 = max(nearest_0, (textureLoad((sceneDepth_0), ((_S9)).xy, ((_S9)).z)));
            var _S11 : i32 = x_1 + i32(1);
            nearest_0 = _S10;
            x_1 = _S11;
        }
        y_1 = y_1 + i32(1);
    }
    var _S12 : pixelOutput_0 = pixelOutput_0( nearest_0 );
    return _S12;
}

struct pixelOutput_1
{
    @location(0) output_1 : f32,
};

struct pixelInput_1
{
    @location(0) uv_2 : vec2<f32>,
};

@fragment
fn fs_nearest( _S13 : pixelInput_1, @builtin(position) svPosition_2 : vec4<f32>) -> pixelOutput_1
{
    var width_1 : u32;
    var height_1 : u32;
    {var dim = textureDimensions((depthBelow_0));((width_1)) = dim.x;((height_1)) = dim.y;};
    var source_2 : vec2<i32> = vec2<i32>(i32(width_1), i32(height_1));
    var _S14 : vec2<i32> = vec2<i32>(svPosition_2.xy);
    var _S15 : vec2<i32> = ssr_last_source_0(_S14, ssr_level_size_0(source_2, i32(1)), source_2);
    var _S16 : i32 = i32(2) * _S14.y;
    var nearest_1 : f32 = 0.0f;
    var y_2 : i32 = _S16;
    loop
    {
        if((y_2 <= (_S15.y)))
        {
        }
        else
        {
            break;
        }
        var x_2 : i32 = i32(2) * _S14.x;
        loop
        {
            if((x_2 <= (_S15.x)))
            {
            }
            else
            {
                break;
            }
            var _S17 : vec3<i32> = vec3<i32>(x_2, y_2, i32(0));
            var _S18 : f32 = max(nearest_1, (textureLoad((depthBelow_0), ((_S17)).xy, ((_S17)).z).x));
            var _S19 : i32 = x_2 + i32(1);
            nearest_1 = _S18;
            x_2 = _S19;
        }
        y_2 = y_2 + i32(1);
    }
    var _S20 : pixelOutput_1 = pixelOutput_1( nearest_1 );
    return _S20;
}

fn hdr_safe_0( radiance_0 : vec3<f32>) -> vec3<f32>
{
    var _S21 : vec3<f32> = vec3<f32>(0.0f);
    return clamp(select(radiance_0, _S21, ((((bitcast<vec3<u32>>((radiance_0))) & (vec3<u32>(u32(2147483647))))) > vec3<u32>(u32(2139095040)))), _S21, vec3<f32>(65000.0f));
}

struct pixelOutput_2
{
    @location(0) output_2 : vec4<f32>,
};

struct pixelInput_2
{
    @location(0) uv_3 : vec2<f32>,
};

@fragment
fn fs_lit_first( _S22 : pixelInput_2, @builtin(position) svPosition_3 : vec4<f32>) -> pixelOutput_2
{
    var texel_1 : vec3<i32> = vec3<i32>(vec2<i32>(svPosition_3.xy), i32(0));
    if(((textureLoad((sceneDepth_0), ((texel_1)).xy, ((texel_1)).z)) <= 0.0f))
    {
        var _S23 : pixelOutput_2 = pixelOutput_2( vec4<f32>(0.0f, 0.0f, 0.0f, 0.0f) );
        return _S23;
    }
    var _S24 : pixelOutput_2 = pixelOutput_2( vec4<f32>(hdr_safe_0((textureLoad((litBelow_0), ((texel_1)).xy, ((texel_1)).z)).xyz), 1.0f) );
    return _S24;
}

struct pixelOutput_3
{
    @location(0) output_3 : vec4<f32>,
};

struct pixelInput_3
{
    @location(0) uv_4 : vec2<f32>,
};

@fragment
fn fs_lit( _S25 : pixelInput_3, @builtin(position) svPosition_4 : vec4<f32>) -> pixelOutput_3
{
    var width_2 : u32;
    var height_2 : u32;
    {var dim = textureDimensions((litBelow_0));((width_2)) = dim.x;((height_2)) = dim.y;};
    var aside_0 : vec2<f32> = vec2<f32>(0.75f) / vec2<f32>(f32(width_2), f32(height_2));
    var _S26 : f32 = aside_0.x;
    var _S27 : f32 = aside_0.y;
    var _S28 : pixelOutput_3 = pixelOutput_3( vec4<f32>(0.25f) * ((textureSampleLevel((litBelow_0), (litSampler_0), (_S25.uv_4 + aside_0), (0.0f))) + (textureSampleLevel((litBelow_0), (litSampler_0), (_S25.uv_4 - aside_0), (0.0f))) + (textureSampleLevel((litBelow_0), (litSampler_0), (_S25.uv_4 + vec2<f32>(_S26, - _S27)), (0.0f))) + (textureSampleLevel((litBelow_0), (litSampler_0), (_S25.uv_4 + vec2<f32>(- _S26, _S27)), (0.0f)))) );
    return _S28;
}

