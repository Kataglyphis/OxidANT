@binding(0) @group(0) var<storage, read> vectorInputs_0 : array<u32>;

@binding(1) @group(0) var<storage, read_write> vectorOutputs_0 : array<u32>;

struct SkySeen_0
{
     diffuse_0 : vec3<f32>,
     mirror_0 : vec3<f32>,
};

struct EchoVolume_0
{
     base_0 : vec4<f32>,
};

struct SkyVisibilityGrid_0
{
     across_0 : vec4<f32>,
     up_0 : vec4<f32>,
     along_0 : vec4<f32>,
     extent_cell_0 : vec4<f32>,
};

fn sky_all_seen_0() -> SkySeen_0
{
    var seen_0 : SkySeen_0;
    const _S1 : vec3<f32> = vec3<f32>(1.0f, 1.0f, 0.0f);
    seen_0.diffuse_0 = _S1;
    seen_0.mirror_0 = _S1;
    return seen_0;
}

fn EchoVolume_texel_0( this_0 : EchoVolume_0,  place_0 : vec3<f32>) -> vec4<f32>
{
    return this_0.base_0 + vec4<f32>(0.30000001192092896f, -0.20000000298023224f, 0.10000000149011612f, 0.25f) * vec4<f32>(place_0.x) + vec4<f32>(-0.10000000149011612f, 0.20000000298023224f, 0.30000001192092896f, -0.30000001192092896f) * vec4<f32>(place_0.y) + vec4<f32>(-0.40000000596046448f, 0.30000001192092896f, -0.20000000298023224f, 0.20000000298023224f) * vec4<f32>(place_0.z);
}

fn sky_mean_height_0( height_0 : f32) -> f32
{
    return mix(0.42441320419311523f, 0.66666668653488159f, height_0 * height_0);
}

fn sky_shares_0( sky_0 : vec4<f32>,  ground_0 : vec4<f32>,  lit_0 : vec4<f32>,  toward_0 : vec3<f32>,  high_0 : f32,  reach_0 : f32) -> vec3<f32>
{
    var half_moments_0 : vec4<f32> = vec4<f32>(1.0f, reach_0 * toward_0.x, 2.0f * (high_0 - 0.5f), reach_0 * toward_0.z);
    return saturate(vec3<f32>(dot(sky_0, half_moments_0), dot(ground_0, half_moments_0), dot(lit_0, vec4<f32>(1.0f, vec3<f32>(reach_0) * toward_0)))) * vec3<f32>(1.0f, 1.0f, 3.3333332538604736f);
}

fn sky_seen_0( volume_0 : EchoVolume_0,  grid_0 : SkyVisibilityGrid_0,  position_0 : vec3<f32>,  n_0 : vec3<f32>,  v_0 : vec3<f32>,  roughness_0 : f32) -> SkySeen_0
{
    var cell_0 : f32 = grid_0.extent_cell_0.w;
    if((cell_0 <= 0.0f))
    {
        return sky_all_seen_0();
    }
    var extent_0 : vec3<f32> = grid_0.extent_cell_0.xyz;
    var _S2 : f32 = extent_0.z;
    var turn_0 : mat3x3<f32> = mat3x3<f32>(grid_0.across_0.xyz * vec3<f32>(extent_0.x), grid_0.up_0.xyz * vec3<f32>(extent_0.y), grid_0.along_0.xyz * vec3<f32>(_S2));
    var normal_0 : vec3<f32> = normalize((((n_0) * (turn_0))));
    var mirror_1 : vec3<f32> = normalize((((reflect(- v_0, n_0)) * (turn_0))));
    var at_0 : vec4<f32> = vec4<f32>(position_0, 1.0f);
    var _S3 : f32 = 0.5f * cell_0;
    var _S4 : vec3<f32> = vec3<f32>(dot(grid_0.across_0, at_0), dot(grid_0.up_0, at_0), dot(grid_0.along_0, at_0)) + normal_0 * (vec3<f32>(_S3) / extent_0);
    var place_1 : vec3<f32> = _S4;
    var rim_0 : f32 = _S3 / _S2;
    place_1[i32(2)] = clamp(_S4.z, rim_0, 1.0f - rim_0);
    var sky_1 : vec4<f32> = EchoVolume_texel_0(volume_0, vec3<f32>(place_1.xy, place_1.z / 3.0f));
    var ground_1 : vec4<f32> = EchoVolume_texel_0(volume_0, vec3<f32>(place_1.xy, (place_1.z + 1.0f) / 3.0f));
    var lit_1 : vec4<f32> = EchoVolume_texel_0(volume_0, vec3<f32>(place_1.xy, (place_1.z + 2.0f) / 3.0f));
    var seen_1 : SkySeen_0;
    seen_1.diffuse_0 = sky_shares_0(sky_1, ground_1, lit_1, normal_0, sky_mean_height_0(normal_0.y), 0.66666668653488159f);
    var _S5 : f32 = mirror_1.y;
    seen_1.mirror_0 = sky_shares_0(sky_1, ground_1, lit_1, mirror_1, mix(abs(_S5), sky_mean_height_0(_S5), roughness_0), mix(1.0f, 0.66666668653488159f, roughness_0));
    return seen_1;
}

struct VectorInputs_0
{
     at_1 : u32,
};

fn vector_inputs_0( case_index_0 : u32) -> VectorInputs_0
{
    var inputs_0 : VectorInputs_0;
    inputs_0.at_1 = u32(2) + case_index_0 * vectorInputs_0[i32(0)];
    return inputs_0;
}

fn VectorInputs_u32_0( this_1 : ptr<function, VectorInputs_0>) -> u32
{
    var word_0 : u32 = vectorInputs_0[(*this_1).at_1];
    (*this_1).at_1 = (*this_1).at_1 + u32(1);
    return word_0;
}

fn VectorInputs_f32_0( this_2 : ptr<function, VectorInputs_0>) -> f32
{
    var _S6 : u32 = VectorInputs_u32_0(&((*this_2)));
    return (bitcast<f32>((_S6)));
}

fn VectorInputs_f32x3_0( this_3 : ptr<function, VectorInputs_0>) -> vec3<f32>
{
    var x_0 : f32 = VectorInputs_f32_0(&((*this_3)));
    var y_0 : f32 = VectorInputs_f32_0(&((*this_3)));
    var z_0 : f32 = VectorInputs_f32_0(&((*this_3)));
    return vec3<f32>(x_0, y_0, z_0);
}

fn VectorInputs_f32x4_0( this_4 : ptr<function, VectorInputs_0>) -> vec4<f32>
{
    var xyz_0 : vec3<f32> = VectorInputs_f32x3_0(&((*this_4)));
    var w_0 : f32 = VectorInputs_f32_0(&((*this_4)));
    return vec4<f32>(xyz_0, w_0);
}

struct VectorOutputs_0
{
     at_2 : u32,
};

fn vector_outputs_0( case_index_1 : u32) -> VectorOutputs_0
{
    var outputs_0 : VectorOutputs_0;
    outputs_0.at_2 = case_index_1 * vectorInputs_0[i32(1)];
    return outputs_0;
}

fn VectorOutputs_put_0( this_5 : ptr<function, VectorOutputs_0>,  word_1 : u32)
{
    vectorOutputs_0[(*this_5).at_2] = word_1;
    (*this_5).at_2 = (*this_5).at_2 + u32(1);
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

fn VectorOutputs_put_3( this_8 : ptr<function, VectorOutputs_0>,  value_2 : vec4<f32>)
{
    VectorOutputs_put_2(&((*this_8)), value_2.xyz);
    VectorOutputs_put_1(&((*this_8)), value_2.w);
    return;
}

@compute
@workgroup_size(1, 1, 1)
fn sky_visibility_test_main(@builtin(global_invocation_id) tid_0 : vec3<u32>)
{
    var _S7 : u32 = tid_0.x;
    var inputs_1 : VectorInputs_0 = vector_inputs_0(_S7);
    var volume_1 : EchoVolume_0;
    var _S8 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_1));
    volume_1.base_0 = _S8;
    var grid_1 : SkyVisibilityGrid_0;
    var _S9 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_1));
    grid_1.across_0 = _S9;
    var _S10 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_1));
    grid_1.up_0 = _S10;
    var _S11 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_1));
    grid_1.along_0 = _S11;
    var _S12 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_1));
    grid_1.extent_cell_0 = _S12;
    var position_1 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var n_1 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var v_1 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var roughness_1 : f32 = VectorInputs_f32_0(&(inputs_1));
    var outputs_1 : VectorOutputs_0 = vector_outputs_0(_S7);
    var all_0 : SkySeen_0 = sky_all_seen_0();
    VectorOutputs_put_2(&(outputs_1), all_0.diffuse_0);
    VectorOutputs_put_2(&(outputs_1), all_0.mirror_0);
    var _S13 : f32 = n_1.y;
    VectorOutputs_put_1(&(outputs_1), sky_mean_height_0(_S13));
    VectorOutputs_put_2(&(outputs_1), sky_shares_0(_S8, _S9, _S10, n_1, abs(_S13), roughness_1));
    var seen_2 : SkySeen_0 = sky_seen_0(volume_1, grid_1, position_1, n_1, v_1, roughness_1);
    VectorOutputs_put_2(&(outputs_1), seen_2.diffuse_0);
    VectorOutputs_put_2(&(outputs_1), seen_2.mirror_0);
    var grid_2 : SkyVisibilityGrid_0;
    grid_2.across_0 = grid_1.across_0;
    grid_2.up_0 = grid_1.up_0;
    grid_2.along_0 = grid_1.along_0;
    grid_2.extent_cell_0 = grid_1.extent_cell_0;
    VectorOutputs_put_3(&(outputs_1), grid_2.across_0);
    VectorOutputs_put_3(&(outputs_1), grid_2.up_0);
    VectorOutputs_put_3(&(outputs_1), grid_2.along_0);
    VectorOutputs_put_3(&(outputs_1), grid_2.extent_cell_0);
    return;
}

