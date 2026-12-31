struct SkinVertex_std430_0
{
    @align(16) joints_0 : vec4<f32>,
    @align(16) weights_0 : vec4<f32>,
};

@binding(0) @group(1) var<storage, read> skinVertices_0 : array<SkinVertex_std430_0>;

struct _MatrixStorage_float4x4_ColMajorstd140_0
{
    @align(16) data_0 : array<vec4<f32>, i32(4)>,
};

struct MotionFrame_std140_0
{
    @align(16) view_proj_0 : _MatrixStorage_float4x4_ColMajorstd140_0,
    @align(16) last_view_proj_0 : _MatrixStorage_float4x4_ColMajorstd140_0,
    @align(16) jitter_0 : vec4<f32>,
};

@binding(0) @group(0) var<uniform> frame_0 : MotionFrame_std140_0;
struct MotionDraw_std140_0
{
    @align(16) pose_0 : u32,
    @align(4) last_pose_0 : u32,
    @align(8) instances_0 : u32,
    @align(4) last_instances_0 : u32,
};

@binding(1) @group(0) var<uniform> draw_0 : MotionDraw_std140_0;
struct _MatrixStorage_float4x4_ColMajorstd430_0
{
    @align(16) data_1 : array<vec4<f32>, i32(4)>,
};

@binding(2) @group(0) var<storage, read> matrices_0 : array<_MatrixStorage_float4x4_ColMajorstd430_0>;

@binding(3) @group(0) var depthTex_0 : texture_depth_2d;

fn is_weighted_0( weights_1 : vec4<f32>) -> bool
{
    return ((dot(weights_1, vec4<f32>(1.0f))) > 9.9999997473787516e-05f);
}

fn blend_joints_0( joint0_0 : mat4x4<f32>,  joint1_0 : mat4x4<f32>,  joint2_0 : mat4x4<f32>,  joint3_0 : mat4x4<f32>,  weights_2 : vec4<f32>) -> mat4x4<f32>
{
    var _S1 : mat4x4<f32> = mat4x4<f32>(weights_2.x, weights_2.x, weights_2.x, weights_2.x, weights_2.x, weights_2.x, weights_2.x, weights_2.x, weights_2.x, weights_2.x, weights_2.x, weights_2.x, weights_2.x, weights_2.x, weights_2.x, weights_2.x);
    var _S2 : mat4x4<f32> = mat4x4<f32>(weights_2.y, weights_2.y, weights_2.y, weights_2.y, weights_2.y, weights_2.y, weights_2.y, weights_2.y, weights_2.y, weights_2.y, weights_2.y, weights_2.y, weights_2.y, weights_2.y, weights_2.y, weights_2.y);
    var _S3 : mat4x4<f32> = mat4x4<f32>(weights_2.z, weights_2.z, weights_2.z, weights_2.z, weights_2.z, weights_2.z, weights_2.z, weights_2.z, weights_2.z, weights_2.z, weights_2.z, weights_2.z, weights_2.z, weights_2.z, weights_2.z, weights_2.z);
    var _S4 : mat4x4<f32> = mat4x4<f32>(weights_2.w, weights_2.w, weights_2.w, weights_2.w, weights_2.w, weights_2.w, weights_2.w, weights_2.w, weights_2.w, weights_2.w, weights_2.w, weights_2.w, weights_2.w, weights_2.w, weights_2.w, weights_2.w);
    var _S5 : mat4x4<f32> = mat4x4<f32>(joint0_0[0] * _S1[0], joint0_0[1] * _S1[1], joint0_0[2] * _S1[2], joint0_0[3] * _S1[3]) + mat4x4<f32>(joint1_0[0] * _S2[0], joint1_0[1] * _S2[1], joint1_0[2] * _S2[2], joint1_0[3] * _S2[3]) + mat4x4<f32>(joint2_0[0] * _S3[0], joint2_0[1] * _S3[1], joint2_0[2] * _S3[2], joint2_0[3] * _S3[3]) + mat4x4<f32>(joint3_0[0] * _S4[0], joint3_0[1] * _S4[1], joint3_0[2] * _S4[2], joint3_0[3] * _S4[3]);
    var _S6 : mat4x4<f32> = mat4x4<f32>(1.0f / dot(weights_2, vec4<f32>(1.0f)), 1.0f / dot(weights_2, vec4<f32>(1.0f)), 1.0f / dot(weights_2, vec4<f32>(1.0f)), 1.0f / dot(weights_2, vec4<f32>(1.0f)), 1.0f / dot(weights_2, vec4<f32>(1.0f)), 1.0f / dot(weights_2, vec4<f32>(1.0f)), 1.0f / dot(weights_2, vec4<f32>(1.0f)), 1.0f / dot(weights_2, vec4<f32>(1.0f)), 1.0f / dot(weights_2, vec4<f32>(1.0f)), 1.0f / dot(weights_2, vec4<f32>(1.0f)), 1.0f / dot(weights_2, vec4<f32>(1.0f)), 1.0f / dot(weights_2, vec4<f32>(1.0f)), 1.0f / dot(weights_2, vec4<f32>(1.0f)), 1.0f / dot(weights_2, vec4<f32>(1.0f)), 1.0f / dot(weights_2, vec4<f32>(1.0f)), 1.0f / dot(weights_2, vec4<f32>(1.0f)));
    return mat4x4<f32>(_S5[0] * _S6[0], _S5[1] * _S6[1], _S5[2] * _S6[2], _S5[3] * _S6[3]);
}

struct SkinVertex_0
{
     joints_0 : vec4<f32>,
     weights_0 : vec4<f32>,
};

fn placed_0( pose_1 : u32,  instance_0 : u32,  skin_0 : SkinVertex_0,  position_0 : vec3<f32>) -> vec4<f32>
{
    var _S7 : mat4x4<f32> = mat4x4<f32>(matrices_0[pose_1].data_1[i32(0)][i32(0)], matrices_0[pose_1].data_1[i32(1)][i32(0)], matrices_0[pose_1].data_1[i32(2)][i32(0)], matrices_0[pose_1].data_1[i32(3)][i32(0)], matrices_0[pose_1].data_1[i32(0)][i32(1)], matrices_0[pose_1].data_1[i32(1)][i32(1)], matrices_0[pose_1].data_1[i32(2)][i32(1)], matrices_0[pose_1].data_1[i32(3)][i32(1)], matrices_0[pose_1].data_1[i32(0)][i32(2)], matrices_0[pose_1].data_1[i32(1)][i32(2)], matrices_0[pose_1].data_1[i32(2)][i32(2)], matrices_0[pose_1].data_1[i32(3)][i32(2)], matrices_0[pose_1].data_1[i32(0)][i32(3)], matrices_0[pose_1].data_1[i32(1)][i32(3)], matrices_0[pose_1].data_1[i32(2)][i32(3)], matrices_0[pose_1].data_1[i32(3)][i32(3)]);
    var model_0 : mat4x4<f32>;
    if(is_weighted_0(skin_0.weights_0))
    {
        var j_0 : vec4<u32> = vec4<u32>(skin_0.joints_0) + vec4<u32>(pose_1) + vec4<u32>(u32(1));
        model_0 = blend_joints_0(mat4x4<f32>(matrices_0[j_0.x].data_1[i32(0)][i32(0)], matrices_0[j_0.x].data_1[i32(1)][i32(0)], matrices_0[j_0.x].data_1[i32(2)][i32(0)], matrices_0[j_0.x].data_1[i32(3)][i32(0)], matrices_0[j_0.x].data_1[i32(0)][i32(1)], matrices_0[j_0.x].data_1[i32(1)][i32(1)], matrices_0[j_0.x].data_1[i32(2)][i32(1)], matrices_0[j_0.x].data_1[i32(3)][i32(1)], matrices_0[j_0.x].data_1[i32(0)][i32(2)], matrices_0[j_0.x].data_1[i32(1)][i32(2)], matrices_0[j_0.x].data_1[i32(2)][i32(2)], matrices_0[j_0.x].data_1[i32(3)][i32(2)], matrices_0[j_0.x].data_1[i32(0)][i32(3)], matrices_0[j_0.x].data_1[i32(1)][i32(3)], matrices_0[j_0.x].data_1[i32(2)][i32(3)], matrices_0[j_0.x].data_1[i32(3)][i32(3)]), mat4x4<f32>(matrices_0[j_0.y].data_1[i32(0)][i32(0)], matrices_0[j_0.y].data_1[i32(1)][i32(0)], matrices_0[j_0.y].data_1[i32(2)][i32(0)], matrices_0[j_0.y].data_1[i32(3)][i32(0)], matrices_0[j_0.y].data_1[i32(0)][i32(1)], matrices_0[j_0.y].data_1[i32(1)][i32(1)], matrices_0[j_0.y].data_1[i32(2)][i32(1)], matrices_0[j_0.y].data_1[i32(3)][i32(1)], matrices_0[j_0.y].data_1[i32(0)][i32(2)], matrices_0[j_0.y].data_1[i32(1)][i32(2)], matrices_0[j_0.y].data_1[i32(2)][i32(2)], matrices_0[j_0.y].data_1[i32(3)][i32(2)], matrices_0[j_0.y].data_1[i32(0)][i32(3)], matrices_0[j_0.y].data_1[i32(1)][i32(3)], matrices_0[j_0.y].data_1[i32(2)][i32(3)], matrices_0[j_0.y].data_1[i32(3)][i32(3)]), mat4x4<f32>(matrices_0[j_0.z].data_1[i32(0)][i32(0)], matrices_0[j_0.z].data_1[i32(1)][i32(0)], matrices_0[j_0.z].data_1[i32(2)][i32(0)], matrices_0[j_0.z].data_1[i32(3)][i32(0)], matrices_0[j_0.z].data_1[i32(0)][i32(1)], matrices_0[j_0.z].data_1[i32(1)][i32(1)], matrices_0[j_0.z].data_1[i32(2)][i32(1)], matrices_0[j_0.z].data_1[i32(3)][i32(1)], matrices_0[j_0.z].data_1[i32(0)][i32(2)], matrices_0[j_0.z].data_1[i32(1)][i32(2)], matrices_0[j_0.z].data_1[i32(2)][i32(2)], matrices_0[j_0.z].data_1[i32(3)][i32(2)], matrices_0[j_0.z].data_1[i32(0)][i32(3)], matrices_0[j_0.z].data_1[i32(1)][i32(3)], matrices_0[j_0.z].data_1[i32(2)][i32(3)], matrices_0[j_0.z].data_1[i32(3)][i32(3)]), mat4x4<f32>(matrices_0[j_0.w].data_1[i32(0)][i32(0)], matrices_0[j_0.w].data_1[i32(1)][i32(0)], matrices_0[j_0.w].data_1[i32(2)][i32(0)], matrices_0[j_0.w].data_1[i32(3)][i32(0)], matrices_0[j_0.w].data_1[i32(0)][i32(1)], matrices_0[j_0.w].data_1[i32(1)][i32(1)], matrices_0[j_0.w].data_1[i32(2)][i32(1)], matrices_0[j_0.w].data_1[i32(3)][i32(1)], matrices_0[j_0.w].data_1[i32(0)][i32(2)], matrices_0[j_0.w].data_1[i32(1)][i32(2)], matrices_0[j_0.w].data_1[i32(2)][i32(2)], matrices_0[j_0.w].data_1[i32(3)][i32(2)], matrices_0[j_0.w].data_1[i32(0)][i32(3)], matrices_0[j_0.w].data_1[i32(1)][i32(3)], matrices_0[j_0.w].data_1[i32(2)][i32(3)], matrices_0[j_0.w].data_1[i32(3)][i32(3)]), skin_0.weights_0);
    }
    else
    {
        model_0 = _S7;
    }
    return ((((((vec4<f32>(position_0, 1.0f)) * (model_0)))) * (mat4x4<f32>(matrices_0[instance_0].data_1[i32(0)][i32(0)], matrices_0[instance_0].data_1[i32(1)][i32(0)], matrices_0[instance_0].data_1[i32(2)][i32(0)], matrices_0[instance_0].data_1[i32(3)][i32(0)], matrices_0[instance_0].data_1[i32(0)][i32(1)], matrices_0[instance_0].data_1[i32(1)][i32(1)], matrices_0[instance_0].data_1[i32(2)][i32(1)], matrices_0[instance_0].data_1[i32(3)][i32(1)], matrices_0[instance_0].data_1[i32(0)][i32(2)], matrices_0[instance_0].data_1[i32(1)][i32(2)], matrices_0[instance_0].data_1[i32(2)][i32(2)], matrices_0[instance_0].data_1[i32(3)][i32(2)], matrices_0[instance_0].data_1[i32(0)][i32(3)], matrices_0[instance_0].data_1[i32(1)][i32(3)], matrices_0[instance_0].data_1[i32(2)][i32(3)], matrices_0[instance_0].data_1[i32(3)][i32(3)]))));
}

struct MotionVarying_0
{
    @builtin(position) svPosition_0 : vec4<f32>,
    @location(0) now_0 : vec4<f32>,
    @location(1) last_0 : vec4<f32>,
};

struct vertexInput_0
{
    @location(0) position_1 : vec3<f32>,
    @location(1) lastPosition_0 : vec3<f32>,
};

fn skin_of_0( _S8 : u32) -> SkinVertex_0
{
    var _S9 : vec2<u32> = vec2<u32>(arrayLength(&skinVertices_0), 32);
    var count_0 : u32 = _S9.x;
    var found_0 : SkinVertex_0;
    var _S10 : vec4<f32> = vec4<f32>(0.0f);
    found_0.joints_0 = _S10;
    found_0.weights_0 = _S10;
    if((_S8 < count_0))
    {
        var _S11 : SkinVertex_std430_0 = skinVertices_0[_S8];
        found_0.joints_0 = _S11.joints_0;
        found_0.weights_0 = _S11.weights_0;
    }
    return found_0;
}

@vertex
fn vs_main( _S12 : vertexInput_0, @builtin(vertex_index) vertex_0 : u32, @builtin(instance_index) instance_1 : u32) -> MotionVarying_0
{
    var _S13 : SkinVertex_0 = skin_of_0(vertex_0);
    var o_0 : MotionVarying_0;
    var _S14 : vec4<f32> = (((placed_0(draw_0.pose_0, draw_0.instances_0 + instance_1, _S13, _S12.position_1)) * (mat4x4<f32>(frame_0.view_proj_0.data_0[i32(0)][i32(0)], frame_0.view_proj_0.data_0[i32(1)][i32(0)], frame_0.view_proj_0.data_0[i32(2)][i32(0)], frame_0.view_proj_0.data_0[i32(3)][i32(0)], frame_0.view_proj_0.data_0[i32(0)][i32(1)], frame_0.view_proj_0.data_0[i32(1)][i32(1)], frame_0.view_proj_0.data_0[i32(2)][i32(1)], frame_0.view_proj_0.data_0[i32(3)][i32(1)], frame_0.view_proj_0.data_0[i32(0)][i32(2)], frame_0.view_proj_0.data_0[i32(1)][i32(2)], frame_0.view_proj_0.data_0[i32(2)][i32(2)], frame_0.view_proj_0.data_0[i32(3)][i32(2)], frame_0.view_proj_0.data_0[i32(0)][i32(3)], frame_0.view_proj_0.data_0[i32(1)][i32(3)], frame_0.view_proj_0.data_0[i32(2)][i32(3)], frame_0.view_proj_0.data_0[i32(3)][i32(3)]))));
    o_0.svPosition_0 = _S14;
    o_0.now_0 = _S14;
    o_0.last_0 = (((placed_0(draw_0.last_pose_0, draw_0.last_instances_0 + instance_1, _S13, _S12.lastPosition_0)) * (mat4x4<f32>(frame_0.last_view_proj_0.data_0[i32(0)][i32(0)], frame_0.last_view_proj_0.data_0[i32(1)][i32(0)], frame_0.last_view_proj_0.data_0[i32(2)][i32(0)], frame_0.last_view_proj_0.data_0[i32(3)][i32(0)], frame_0.last_view_proj_0.data_0[i32(0)][i32(1)], frame_0.last_view_proj_0.data_0[i32(1)][i32(1)], frame_0.last_view_proj_0.data_0[i32(2)][i32(1)], frame_0.last_view_proj_0.data_0[i32(3)][i32(1)], frame_0.last_view_proj_0.data_0[i32(0)][i32(2)], frame_0.last_view_proj_0.data_0[i32(1)][i32(2)], frame_0.last_view_proj_0.data_0[i32(2)][i32(2)], frame_0.last_view_proj_0.data_0[i32(3)][i32(2)], frame_0.last_view_proj_0.data_0[i32(0)][i32(3)], frame_0.last_view_proj_0.data_0[i32(1)][i32(3)], frame_0.last_view_proj_0.data_0[i32(2)][i32(3)], frame_0.last_view_proj_0.data_0[i32(3)][i32(3)]))));
    return o_0;
}

fn temporal_drawn_0( depth_0 : f32,  slope_0 : f32,  drawn_0 : f32) -> bool
{
    return ((abs(drawn_0 - depth_0)) <= (slope_0 + 0.00019999999494757503f * depth_0));
}

fn temporal_motion_0( now_1 : vec4<f32>,  last_1 : vec4<f32>,  jitter_1 : vec2<f32>) -> vec2<f32>
{
    var _S15 : f32 = last_1.w;
    if((_S15 <= 0.0f))
    {
        return vec2<f32>(4.0f, 0.0f);
    }
    return clamp(last_1.xy / vec2<f32>(_S15) - (now_1.xy / vec2<f32>(now_1.w) - jitter_1), vec2<f32>(-4.0f), vec2<f32>(4.0f));
}

struct pixelOutput_0
{
    @location(0) output_0 : vec2<f32>,
};

struct pixelInput_0
{
    @location(0) now_2 : vec4<f32>,
    @location(1) last_2 : vec4<f32>,
};

@fragment
fn fs_main( _S16 : pixelInput_0, @builtin(position) svPosition_1 : vec4<f32>) -> pixelOutput_0
{
    var depth_1 : f32 = svPosition_1.z;
    var _S17 : vec3<i32> = vec3<i32>(vec2<i32>(svPosition_1.xy), i32(0));
    if(!temporal_drawn_0(depth_1, (fwidth((depth_1))), (textureLoad((depthTex_0), ((_S17)).xy, ((_S17)).z))))
    {
        discard;
    }
    var _S18 : pixelOutput_0 = pixelOutput_0( temporal_motion_0(_S16.now_2, _S16.last_2, frame_0.jitter_0.xy) );
    return _S18;
}

