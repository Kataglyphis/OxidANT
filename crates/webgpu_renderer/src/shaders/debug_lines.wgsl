@binding(0) @group(0) var tracedDepth_0 : texture_2d<f32>;

struct LineVsOut_0
{
    @builtin(position) position_0 : vec4<f32>,
    @location(0) light_0 : vec3<f32>,
};

struct vertexInput_0
{
    @location(0) clip_0 : vec4<f32>,
    @location(1) light_1 : vec4<f32>,
};

@vertex
fn vs_main( _S1 : vertexInput_0) -> LineVsOut_0
{
    var o_0 : LineVsOut_0;
    o_0.position_0 = _S1.clip_0;
    o_0.light_0 = _S1.light_1.xyz;
    return o_0;
}

struct pixelOutput_0
{
    @location(0) output_0 : vec4<f32>,
};

struct pixelInput_0
{
    @location(0) light_2 : vec3<f32>,
};

@fragment
fn fs_main( _S2 : pixelInput_0, @builtin(position) position_1 : vec4<f32>) -> pixelOutput_0
{
    var _S3 : pixelOutput_0 = pixelOutput_0( vec4<f32>(_S2.light_2, 1.0f) );
    return _S3;
}

struct pixelOutput_1
{
    @location(0) output_1 : vec4<f32>,
};

struct pixelInput_1
{
    @location(0) light_3 : vec3<f32>,
};

@fragment
fn fs_behind( _S4 : pixelInput_1, @builtin(position) position_2 : vec4<f32>) -> pixelOutput_1
{
    var _S5 : pixelOutput_1 = pixelOutput_1( vec4<f32>(_S4.light_3, 0.20000000298023224f) );
    return _S5;
}

struct pixelOutput_2
{
    @location(0) output_2 : vec4<f32>,
};

struct pixelInput_2
{
    @location(0) light_4 : vec3<f32>,
};

@fragment
fn fs_traced( _S6 : pixelInput_2, @builtin(position) position_3 : vec4<f32>) -> pixelOutput_2
{
    var _S7 : vec3<i32> = vec3<i32>(vec2<i32>(position_3.xy), i32(0));
    var _S8 : f32;
    if(((position_3.z) >= (textureLoad((tracedDepth_0), ((_S7)).xy, ((_S7)).z).x)))
    {
        _S8 = 1.0f;
    }
    else
    {
        _S8 = 0.20000000298023224f;
    }
    var _S9 : pixelOutput_2 = pixelOutput_2( vec4<f32>(_S6.light_4, _S8) );
    return _S9;
}

