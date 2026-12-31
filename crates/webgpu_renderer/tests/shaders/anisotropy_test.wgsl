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

fn stretched_alpha_0( roughness_0 : f32,  strength_0 : f32) -> vec2<f32>
{
    var _S2 : f32 = max(roughness_0, 0.045000001788139343f);
    var across_0 : f32 = _S2 * _S2;
    return vec2<f32>(mix(across_0, 1.0f, strength_0 * strength_0), across_0);
}

fn stretched_frame_0( n_0 : vec3<f32>,  stretch_0 : vec3<f32>,  direction_0 : vec3<f32>) -> vec3<f32>
{
    return vec3<f32>(dot(direction_0, stretch_0), dot(direction_0, cross(n_0, stretch_0)), dot(direction_0, n_0));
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

fn VectorOutputs_put_2( this_7 : ptr<function, VectorOutputs_0>,  value_1 : vec2<f32>)
{
    VectorOutputs_put_1(&((*this_7)), value_1.x);
    VectorOutputs_put_1(&((*this_7)), value_1.y);
    return;
}

fn VectorOutputs_put_3( this_8 : ptr<function, VectorOutputs_0>,  value_2 : vec3<f32>)
{
    VectorOutputs_put_1(&((*this_8)), value_2.x);
    VectorOutputs_put_1(&((*this_8)), value_2.y);
    VectorOutputs_put_1(&((*this_8)), value_2.z);
    return;
}

fn stretched_distribution_0( h_0 : vec3<f32>,  alpha_0 : vec2<f32>) -> f32
{
    var slope_0 : vec2<f32> = h_0.xy / alpha_0;
    var _S3 : f32 = h_0.z;
    var d_0 : f32 = dot(slope_0, slope_0) + _S3 * _S3;
    return 1.0f / (3.1415927410125732f * alpha_0.x * alpha_0.y * d_0 * d_0);
}

fn stretched_roughness_0( direction_1 : vec3<f32>,  alpha_1 : vec2<f32>) -> f32
{
    var _S4 : vec2<f32> = direction_1.xy;
    var squares_0 : vec2<f32> = _S4 * _S4;
    var aside_0 : f32 = squares_0.x + squares_0.y;
    var wide_0 : f32;
    if((aside_0 > 9.999999960041972e-13f))
    {
        wide_0 = dot(alpha_1 * alpha_1, squares_0) / aside_0;
    }
    else
    {
        wide_0 = alpha_1.x * alpha_1.y;
    }
    return sqrt(sqrt(wide_0));
}

fn smith_k_sampled_0( roughness_1 : f32) -> f32
{
    var _S5 : f32 = max(roughness_1, 0.045000001788139343f);
    return _S5 * _S5 / 2.0f;
}

fn smith_k_analytic_0( roughness_2 : f32) -> f32
{
    var r_0 : f32 = max(roughness_2, 0.045000001788139343f) + 1.0f;
    return r_0 * r_0 / 8.0f;
}

fn stretched_masking_0( direction_2 : vec3<f32>,  alpha_2 : vec2<f32>,  sampled_0 : bool) -> f32
{
    var roughness_3 : f32 = stretched_roughness_0(direction_2, alpha_2);
    var k_0 : f32;
    if(sampled_0)
    {
        k_0 = smith_k_sampled_0(roughness_3);
    }
    else
    {
        k_0 = smith_k_analytic_0(roughness_3);
    }
    var _S6 : f32 = max(direction_2.z, 9.9999997473787516e-05f);
    return _S6 / (_S6 * (1.0f - k_0) + k_0);
}

fn sample_ggx_visible_normal_0( v_0 : vec3<f32>,  alpha_3 : f32,  u_0 : vec2<f32>) -> vec3<f32>
{
    var vh_0 : vec3<f32> = normalize(vec3<f32>(alpha_3 * v_0.x, alpha_3 * v_0.y, v_0.z));
    var _S7 : f32 = vh_0.x;
    var _S8 : f32 = vh_0.y;
    var length_squared_0 : f32 = _S7 * _S7 + _S8 * _S8;
    var t1_0 : vec3<f32>;
    if((length_squared_0 > 0.0f))
    {
        t1_0 = vec3<f32>(- _S8, _S7, 0.0f) / vec3<f32>(sqrt(length_squared_0));
    }
    else
    {
        t1_0 = vec3<f32>(1.0f, 0.0f, 0.0f);
    }
    var r_1 : f32 = sqrt(u_0.x);
    var phi_0 : f32 = 6.2831854820251465f * u_0.y;
    var p1_0 : f32 = r_1 * cos(phi_0);
    var s_0 : f32 = 0.5f * (1.0f + vh_0.z);
    var _S9 : f32 = 1.0f - p1_0 * p1_0;
    var p2_0 : f32 = (1.0f - s_0) * sqrt(max(_S9, 0.0f)) + s_0 * (r_1 * sin(phi_0));
    var nh_0 : vec3<f32> = vec3<f32>(p1_0) * t1_0 + vec3<f32>(p2_0) * cross(vh_0, t1_0) + vec3<f32>(sqrt(max(_S9 - p2_0 * p2_0, 0.0f))) * vh_0;
    return normalize(vec3<f32>(alpha_3 * nh_0.x, alpha_3 * nh_0.y, max(nh_0.z, 9.99999997475242708e-07f)));
}

fn stretched_normal_0( v_1 : vec3<f32>,  alpha_4 : vec2<f32>,  u_1 : vec2<f32>) -> vec3<f32>
{
    var h_1 : vec3<f32> = sample_ggx_visible_normal_0(normalize(vec3<f32>(alpha_4 * v_1.xy, v_1.z)), 1.0f, u_1);
    return normalize(vec3<f32>(alpha_4 * h_1.xy, h_1.z));
}

fn stretched_pdf_0( v_2 : vec3<f32>,  h_2 : vec3<f32>,  alpha_5 : vec2<f32>) -> f32
{
    var aside_1 : vec2<f32> = alpha_5 * v_2.xy;
    var _S10 : f32 = max(v_2.z, 9.9999997473787516e-05f);
    return stretched_distribution_0(h_2, alpha_5) / (2.0f * (_S10 + sqrt(dot(aside_1, aside_1) + _S10 * _S10)));
}

fn stretched_energy_0( v_3 : vec3<f32>,  alpha_6 : vec2<f32>) -> vec2<f32>
{
    var view_0 : vec3<f32> = vec3<f32>(v_3.xy, max(v_3.z, 9.9999997473787516e-05f));
    var _S11 : vec2<f32> = vec2<f32>(0.0f);
    var i_0 : u32 = u32(0);
    var kept_0 : vec2<f32> = _S11;
    loop
    {
        if((i_0 < u32(32)))
        {
        }
        else
        {
            break;
        }
        var _S12 : f32 = f32(i_0);
        var h_3 : vec3<f32> = stretched_normal_0(view_0, alpha_6, vec2<f32>((_S12 + 0.5f) / 32.0f, fract(_S12 * 0.6180340051651001f + 0.90625f)));
        var v_dot_h_0 : f32 = dot(view_0, h_3);
        var l_0 : vec3<f32> = vec3<f32>((2.0f * v_dot_h_0)) * h_3 - view_0;
        if(((l_0.z) <= 0.0f))
        {
            i_0 = i_0 + u32(1);
            continue;
        }
        var grazing_0 : f32 = pow(clamp(1.0f - v_dot_h_0, 0.0f, 1.0f), 5.0f);
        kept_0 = kept_0 + vec2<f32>(stretched_masking_0(l_0, alpha_6, true)) * vec2<f32>(1.0f - grazing_0, grazing_0);
        i_0 = i_0 + u32(1);
    }
    var aside_2 : vec2<f32> = alpha_6 * view_0.xy;
    var _S13 : f32 = view_0.z;
    return kept_0 * vec2<f32>((stretched_masking_0(view_0, alpha_6, true) / (2.0f * _S13 / (_S13 + sqrt(dot(aside_2, aside_2) + _S13 * _S13)) * 32.0f)));
}

fn multiscatter_gain_0( energy_0 : vec2<f32>,  reflectance_0 : vec4<f32>) -> vec3<f32>
{
    return vec3<f32>(1.0f) + reflectance_0.xyz * vec3<f32>((1.0f / max(energy_0.x + energy_0.y, 0.0010000000474974513f) - 1.0f));
}

fn fresnel_schlick_0( cos_theta_0 : f32,  reflectance_1 : vec4<f32>) -> vec3<f32>
{
    var _S14 : vec3<f32> = reflectance_1.xyz;
    return _S14 + (vec3<f32>(reflectance_1.w) - _S14) * vec3<f32>(pow(clamp(1.0f - cos_theta_0, 0.0f, 1.0f), 5.0f));
}

fn specular_albedo_0( energy_1 : vec2<f32>,  reflectance_2 : vec4<f32>) -> vec3<f32>
{
    return multiscatter_gain_0(energy_1, reflectance_2) * (reflectance_2.xyz * vec3<f32>(energy_1.x) + vec3<f32>((reflectance_2.w * energy_1.y)));
}

fn lambert_diffuse_0( albedo_0 : vec3<f32>) -> vec3<f32>
{
    return albedo_0 / vec3<f32>(3.1415927410125732f);
}

fn stretched_brdf_0( v_4 : vec3<f32>,  l_1 : vec3<f32>,  albedo_1 : vec3<f32>,  metallic_0 : f32,  alpha_7 : vec2<f32>,  reflectance_3 : vec4<f32>,  radiance_0 : vec3<f32>,  energy_2 : vec2<f32>,  sampled_1 : bool) -> vec3<f32>
{
    var _S15 : f32 = l_1.z;
    if((_S15 <= 0.0f))
    {
        return vec3<f32>(0.0f);
    }
    var h_4 : vec3<f32> = normalize(v_4 + l_1);
    return (saturate(vec3<f32>(1.0f) - specular_albedo_0(energy_2, reflectance_3)) * vec3<f32>((1.0f - metallic_0)) * lambert_diffuse_0(albedo_1) + multiscatter_gain_0(energy_2, reflectance_3) * fresnel_schlick_0(max(dot(h_4, v_4), 0.0f), reflectance_3) * vec3<f32>((stretched_distribution_0(h_4, alpha_7) * (stretched_masking_0(v_4, alpha_7, sampled_1) * stretched_masking_0(l_1, alpha_7, sampled_1)) / max(4.0f * max(v_4.z, 9.9999997473787516e-05f) * _S15, 9.99999997475242708e-07f)))) * radiance_0 * vec3<f32>(_S15);
}

fn stretched_mirror_normal_0( n_1 : vec3<f32>,  v_5 : vec3<f32>,  stretch_1 : vec3<f32>,  roughness_4 : f32,  strength_1 : f32) -> vec3<f32>
{
    var across_1 : vec3<f32> = cross(n_1, stretch_1);
    var band_0 : vec3<f32> = v_5 - across_1 * vec3<f32>(dot(across_1, v_5));
    if(((dot(band_0, band_0)) < 9.9999997473787516e-05f))
    {
        return n_1;
    }
    var even_0 : f32 = 1.0f - strength_1 * (1.0f - roughness_4);
    var even_1 : f32 = even_0 * even_0;
    return normalize(mix(normalize(band_0), n_1, vec3<f32>((even_1 * even_1))));
}

@compute
@workgroup_size(1, 1, 1)
fn anisotropy_test_main(@builtin(global_invocation_id) tid_0 : vec3<u32>)
{
    var _S16 : u32 = tid_0.x;
    var inputs_1 : VectorInputs_0 = vector_inputs_0(_S16);
    var n_2 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var stretch_2 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var world_v_0 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var world_l_0 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var albedo_2 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var metallic_1 : f32 = VectorInputs_f32_0(&(inputs_1));
    var roughness_5 : f32 = VectorInputs_f32_0(&(inputs_1));
    var strength_2 : f32 = VectorInputs_f32_0(&(inputs_1));
    var reflectance_4 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_1));
    var radiance_1 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var u_2 : vec2<f32> = VectorInputs_f32x2_0(&(inputs_1));
    var outputs_1 : VectorOutputs_0 = vector_outputs_0(_S16);
    var alpha_8 : vec2<f32> = stretched_alpha_0(roughness_5, strength_2);
    var v_6 : vec3<f32> = stretched_frame_0(n_2, stretch_2, world_v_0);
    var l_2 : vec3<f32> = stretched_frame_0(n_2, stretch_2, world_l_0);
    var h_5 : vec3<f32> = normalize(v_6 + l_2);
    VectorOutputs_put_2(&(outputs_1), alpha_8);
    VectorOutputs_put_3(&(outputs_1), l_2);
    VectorOutputs_put_1(&(outputs_1), stretched_distribution_0(h_5, alpha_8));
    VectorOutputs_put_1(&(outputs_1), stretched_roughness_0(l_2, alpha_8));
    VectorOutputs_put_1(&(outputs_1), stretched_masking_0(l_2, alpha_8, true));
    VectorOutputs_put_1(&(outputs_1), stretched_masking_0(l_2, alpha_8, false));
    VectorOutputs_put_3(&(outputs_1), stretched_normal_0(v_6, alpha_8, u_2));
    VectorOutputs_put_1(&(outputs_1), stretched_pdf_0(v_6, h_5, alpha_8));
    var energy_3 : vec2<f32> = stretched_energy_0(v_6, alpha_8);
    VectorOutputs_put_2(&(outputs_1), energy_3);
    VectorOutputs_put_2(&(outputs_1), energy_3);
    VectorOutputs_put_3(&(outputs_1), stretched_brdf_0(v_6, l_2, albedo_2, metallic_1, alpha_8, reflectance_4, radiance_1, energy_3, true));
    VectorOutputs_put_3(&(outputs_1), stretched_brdf_0(v_6, l_2, albedo_2, metallic_1, alpha_8, reflectance_4, radiance_1, energy_3, false));
    VectorOutputs_put_3(&(outputs_1), stretched_mirror_normal_0(n_2, world_v_0, stretch_2, roughness_5, strength_2));
    return;
}

