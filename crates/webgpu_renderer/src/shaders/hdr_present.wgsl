@binding(0) @group(0) var hdrScene_0 : texture_2d<f32>;

@binding(1) @group(0) var hdrEditor_0 : texture_2d<f32>;

struct HdrPresentUniforms_std140_0
{
    @align(16) params_0 : vec4<f32>,
};

@binding(2) @group(0) var<uniform> hdrPresent_0 : HdrPresentUniforms_std140_0;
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

fn srgb_to_linear_0( encoded_0 : vec3<f32>) -> vec3<f32>
{
    return select(pow((max(encoded_0, vec3<f32>(0.0f)) + vec3<f32>(0.054999999701976776f)) / vec3<f32>(1.0549999475479126f), vec3<f32>(2.4000000953674316f)), encoded_0 / vec3<f32>(12.920000076293945f), (encoded_0 < vec3<f32>(0.040449999272823334f)));
}

fn hdr_surface_0( encoded_scene_0 : vec3<f32>,  ui_0 : vec4<f32>,  white_0 : f32) -> vec3<f32>
{
    var encoded_1 : vec3<f32> = ui_0.xyz + encoded_scene_0 * vec3<f32>((1.0f - ui_0.w));
    if((white_0 <= 0.0f))
    {
        return encoded_1;
    }
    return srgb_to_linear_0(encoded_1) * vec3<f32>(white_0);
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
fn fs_main( _S1 : pixelInput_0, @builtin(position) svPosition_1 : vec4<f32>) -> pixelOutput_0
{
    var at_0 : vec3<i32> = vec3<i32>(vec2<i32>(svPosition_1.xy), i32(0));
    var _S2 : pixelOutput_0 = pixelOutput_0( vec4<f32>(hdr_surface_0((textureLoad((hdrScene_0), ((at_0)).xy, ((at_0)).z)).xyz, (textureLoad((hdrEditor_0), ((at_0)).xy, ((at_0)).z)), hdrPresent_0.params_0.x), 1.0f) );
    return _S2;
}

