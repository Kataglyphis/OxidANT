@binding(0) @group(0) var<storage, read> vectorInputs_0 : array<u32>;

@binding(1) @group(0) var<storage, read_write> vectorOutputs_0 : array<u32>;

struct VectorInputs_0
{
     at_0 : u32,
};

fn vector_inputs_0( case_index_0 : u32) -> VectorInputs_0
{
    var inputs_0 : VectorInputs_0;
    inputs_0.at_0 = u32(2) + case_index_0 * vectorInputs_0[i32(0)];
    return inputs_0;
}

fn VectorInputs_u32_0( this_0 : ptr<function, VectorInputs_0>) -> u32
{
    var word_0 : u32 = vectorInputs_0[(*this_0).at_0];
    (*this_0).at_0 = (*this_0).at_0 + u32(1);
    return word_0;
}

fn VectorInputs_f32_0( this_1 : ptr<function, VectorInputs_0>) -> f32
{
    var _S1 : u32 = VectorInputs_u32_0(&((*this_1)));
    return (bitcast<f32>((_S1)));
}

fn VectorInputs_f32x3_0( this_2 : ptr<function, VectorInputs_0>) -> vec3<f32>
{
    var x_0 : f32 = VectorInputs_f32_0(&((*this_2)));
    var y_0 : f32 = VectorInputs_f32_0(&((*this_2)));
    var z_0 : f32 = VectorInputs_f32_0(&((*this_2)));
    return vec3<f32>(x_0, y_0, z_0);
}

fn VectorInputs_f32x4_0( this_3 : ptr<function, VectorInputs_0>) -> vec4<f32>
{
    var xyz_0 : vec3<f32> = VectorInputs_f32x3_0(&((*this_3)));
    var w_0 : f32 = VectorInputs_f32_0(&((*this_3)));
    return vec4<f32>(xyz_0, w_0);
}

fn VectorInputs_f32x2_0( this_4 : ptr<function, VectorInputs_0>) -> vec2<f32>
{
    var x_1 : f32 = VectorInputs_f32_0(&((*this_4)));
    var y_1 : f32 = VectorInputs_f32_0(&((*this_4)));
    return vec2<f32>(x_1, y_1);
}

struct VectorOutputs_0
{
     at_1 : u32,
};

fn vector_outputs_0( case_index_1 : u32) -> VectorOutputs_0
{
    var outputs_0 : VectorOutputs_0;
    outputs_0.at_1 = case_index_1 * vectorInputs_0[i32(1)];
    return outputs_0;
}

struct CameraRay_0
{
     origin_0 : vec3<f32>,
     direction_0 : vec3<f32>,
     length_0 : f32,
};

fn camera_ray_0( clip_to_world_0 : mat4x4<f32>,  ndc_0 : vec2<f32>) -> CameraRay_0
{
    var near_0 : vec4<f32> = (((vec4<f32>(ndc_0, 1.0f, 1.0f)) * (clip_to_world_0)));
    var far_0 : vec4<f32> = (((vec4<f32>(ndc_0, 0.0f, 1.0f)) * (clip_to_world_0)));
    var ray_0 : CameraRay_0;
    var _S2 : vec3<f32> = near_0.xyz / vec3<f32>(near_0.w);
    ray_0.origin_0 = _S2;
    var span_0 : vec3<f32> = far_0.xyz / vec3<f32>(far_0.w) - _S2;
    ray_0.direction_0 = normalize(span_0);
    ray_0.length_0 = length(span_0);
    return ray_0;
}

fn unit_disk_point_0( u_0 : vec2<f32>) -> vec2<f32>
{
    var angle_0 : f32 = 6.2831854820251465f * u_0.y;
    return vec2<f32>(sqrt(u_0.x)) * vec2<f32>(cos(angle_0), sin(angle_0));
}

fn thin_lens_ray_0( clip_to_world_1 : mat4x4<f32>,  pinhole_0 : CameraRay_0,  radius_0 : f32,  focus_0 : f32,  u_1 : vec2<f32>) -> CameraRay_0
{
    var right_0 : vec3<f32> = normalize(camera_ray_0(clip_to_world_1, vec2<f32>(1.0f, 0.0f)).origin_0 - camera_ray_0(clip_to_world_1, vec2<f32>(-1.0f, 0.0f)).origin_0);
    var up_0 : vec3<f32> = normalize(camera_ray_0(clip_to_world_1, vec2<f32>(0.0f, 1.0f)).origin_0 - camera_ray_0(clip_to_world_1, vec2<f32>(0.0f, -1.0f)).origin_0);
    var axis_0 : vec3<f32> = cross(right_0, up_0);
    var at_2 : vec2<f32> = unit_disk_point_0(u_1) * vec2<f32>(radius_0);
    var along_0 : f32 = abs(dot(pinhole_0.direction_0, axis_0));
    var offset_0 : vec3<f32> = right_0 * vec3<f32>(at_2.x) + up_0 * vec3<f32>(at_2.y);
    var ray_1 : CameraRay_0;
    ray_1.origin_0 = pinhole_0.origin_0 + offset_0;
    var _S3 : vec3<f32> = normalize(pinhole_0.direction_0 * vec3<f32>((focus_0 / along_0)) - offset_0);
    ray_1.direction_0 = _S3;
    ray_1.length_0 = pinhole_0.length_0 * along_0 / abs(dot(_S3, axis_0));
    return ray_1;
}

fn VectorOutputs_put_0( this_5 : ptr<function, VectorOutputs_0>,  word_1 : u32)
{
    vectorOutputs_0[(*this_5).at_1] = word_1;
    (*this_5).at_1 = (*this_5).at_1 + u32(1);
    return;
}

fn VectorOutputs_put_1( this_6 : ptr<function, VectorOutputs_0>,  value_0 : f32)
{
    VectorOutputs_put_0(&((*this_6)), (bitcast<u32>((value_0))));
    return;
}

fn VectorOutputs_put_2( this_7 : ptr<function, VectorOutputs_0>,  value_1 : vec3<f32>)
{
    VectorOutputs_put_1(&((*this_7)), value_1.x);
    VectorOutputs_put_1(&((*this_7)), value_1.y);
    VectorOutputs_put_1(&((*this_7)), value_1.z);
    return;
}

@compute
@workgroup_size(1, 1, 1)
fn thin_lens_test_main(@builtin(global_invocation_id) tid_0 : vec3<u32>)
{
    var _S4 : u32 = tid_0.x;
    var inputs_1 : VectorInputs_0 = vector_inputs_0(_S4);
    var row0_0 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_1));
    var row1_0 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_1));
    var row2_0 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_1));
    var row3_0 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_1));
    var ndc_1 : vec2<f32> = VectorInputs_f32x2_0(&(inputs_1));
    var radius_1 : f32 = VectorInputs_f32_0(&(inputs_1));
    var focus_1 : f32 = VectorInputs_f32_0(&(inputs_1));
    var u_2 : vec2<f32> = VectorInputs_f32x2_0(&(inputs_1));
    var clip_to_world_2 : mat4x4<f32> = mat4x4<f32>(row0_0, row1_0, row2_0, row3_0);
    var outputs_1 : VectorOutputs_0 = vector_outputs_0(_S4);
    var ray_2 : CameraRay_0 = thin_lens_ray_0(clip_to_world_2, camera_ray_0(clip_to_world_2, ndc_1), radius_1, focus_1, u_2);
    VectorOutputs_put_2(&(outputs_1), ray_2.origin_0);
    VectorOutputs_put_2(&(outputs_1), ray_2.direction_0);
    VectorOutputs_put_1(&(outputs_1), ray_2.length_0);
    return;
}

