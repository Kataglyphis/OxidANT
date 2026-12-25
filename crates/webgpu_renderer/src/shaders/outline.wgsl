@binding(1) @group(0) var silhouette_0 : texture_2d<f32>;

struct OutlineUniforms_std140_0
{
    @align(16) color_0 : vec4<f32>,
    @align(16) params_0 : vec4<f32>,
};

@binding(0) @group(0) var<uniform> u_0 : OutlineUniforms_std140_0;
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

fn reached_0( texel_0 : vec2<i32>,  size_0 : vec2<i32>,  width_0 : f32) -> f32
{
    var reach_0 : i32 = i32(ceil(width_0));
    var _S1 : i32 = - reach_0;
    var most_0 : f32 = 0.0f;
    var y_1 : i32 = _S1;
    loop
    {
        if((y_1 <= reach_0))
        {
        }
        else
        {
            break;
        }
        var most_1 : f32 = most_0;
        var x_1 : i32 = _S1;
        loop
        {
            if((x_1 <= reach_0))
            {
            }
            else
            {
                break;
            }
            var _S2 : vec2<i32> = vec2<i32>(x_1, y_1);
            var at_0 : vec2<i32> = texel_0 + _S2;
            var weight_0 : f32 = saturate(width_0 + 1.0f - length(vec2<f32>(_S2)));
            var _S3 : bool;
            if((weight_0 <= 0.0f))
            {
                _S3 = true;
            }
            else
            {
                _S3 = (any(((at_0 < vec2<i32>(i32(0))))));
            }
            var _S4 : bool;
            if(_S3)
            {
                _S4 = true;
            }
            else
            {
                _S4 = (any(((at_0 >= size_0))));
            }
            if(_S4)
            {
                x_1 = x_1 + i32(1);
                continue;
            }
            var _S5 : vec3<i32> = vec3<i32>(at_0, i32(0));
            most_1 = max(most_1, weight_0 * (textureLoad((silhouette_0), ((_S5)).xy, ((_S5)).z)).x);
            x_1 = x_1 + i32(1);
        }
        var y_2 : i32 = y_1 + i32(1);
        most_0 = most_1;
        y_1 = y_2;
    }
    return most_0;
}

struct pixelOutput_0
{
    @location(0) output_0 : vec4<f32>,
};

struct pixelInput_0
{
    @location(0) uv_1 : vec2<f32>,
};

@fragment
fn fs_main( _S6 : pixelInput_0, @builtin(position) svPosition_1 : vec4<f32>) -> pixelOutput_0
{
    var width_1 : u32;
    var height_0 : u32;
    {var dim = textureDimensions((silhouette_0));((width_1)) = dim.x;((height_0)) = dim.y;};
    var _S7 : vec2<i32> = vec2<i32>(svPosition_1.xy);
    var _S8 : vec3<i32> = vec3<i32>(_S7, i32(0));
    var _S9 : pixelOutput_0 = pixelOutput_0( vec4<f32>(u_0.color_0.xyz, 1.0f) * vec4<f32>((u_0.color_0.w * (reached_0(_S7, vec2<i32>(i32(width_1), i32(height_0)), u_0.params_0.x) * (1.0f - (textureLoad((silhouette_0), ((_S8)).xy, ((_S8)).z)).x)))) );
    return _S9;
}

