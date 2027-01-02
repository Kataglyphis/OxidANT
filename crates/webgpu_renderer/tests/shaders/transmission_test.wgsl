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

struct SurfaceLayers_0
{
     coat_0 : f32,
     coat_roughness_0 : f32,
     coat_normal_0 : vec3<f32>,
     coat_energy_0 : vec2<f32>,
     sheen_0 : vec3<f32>,
     sheen_roughness_0 : f32,
     sheen_seen_0 : f32,
     anisotropy_0 : f32,
     stretch_0 : vec3<f32>,
     stretch_alpha_0 : vec2<f32>,
     transmission_0 : f32,
     through_alpha_0 : f32,
     thickness_0 : f32,
     bend_0 : f32,
     dispersion_0 : f32,
     absorption_0 : vec3<f32>,
     through_0 : vec3<f32>,
     film_0 : f32,
     film_ior_0 : f32,
     film_thickness_0 : f32,
     film_seen_0 : vec4<f32>,
};

fn no_layers_0() -> SurfaceLayers_0
{
    var layers_0 : SurfaceLayers_0;
    layers_0.coat_0 = 0.0f;
    layers_0.coat_roughness_0 = 0.0f;
    var _S2 : vec3<f32> = vec3<f32>(0.0f);
    layers_0.coat_normal_0 = _S2;
    var _S3 : vec2<f32> = vec2<f32>(0.0f);
    layers_0.coat_energy_0 = _S3;
    layers_0.sheen_0 = _S2;
    layers_0.sheen_roughness_0 = 0.0f;
    layers_0.sheen_seen_0 = 0.0f;
    layers_0.anisotropy_0 = 0.0f;
    layers_0.stretch_0 = _S2;
    layers_0.stretch_alpha_0 = _S3;
    layers_0.transmission_0 = 0.0f;
    layers_0.through_alpha_0 = 0.0f;
    layers_0.thickness_0 = 0.0f;
    layers_0.dispersion_0 = 0.0f;
    layers_0.bend_0 = 1.0f;
    layers_0.absorption_0 = _S2;
    layers_0.through_0 = _S2;
    layers_0.film_0 = 0.0f;
    layers_0.film_ior_0 = 1.0f;
    layers_0.film_thickness_0 = 0.0f;
    layers_0.film_seen_0 = vec4<f32>(0.0f);
    return layers_0;
}

fn lay_glass_0( layers_1 : ptr<function, SurfaceLayers_0>,  glass_0 : vec4<f32>,  absorption_1 : vec4<f32>,  roughness_0 : f32,  front_face_0 : bool)
{
    var _S4 : f32 = glass_0.x;
    var body_0 : bool;
    if((_S4 > 0.0f))
    {
        body_0 = ((glass_0.z) > 0.0f);
    }
    else
    {
        body_0 = false;
    }
    (*layers_1).transmission_0 = _S4;
    (*layers_1).thickness_0 = glass_0.z;
    var turned_0 : f32;
    if(body_0)
    {
        turned_0 = glass_0.w;
    }
    else
    {
        turned_0 = 0.0f;
    }
    (*layers_1).dispersion_0 = turned_0;
    if(!body_0)
    {
        turned_0 = 1.0f;
    }
    else
    {
        if(front_face_0)
        {
            turned_0 = glass_0.y;
        }
        else
        {
            turned_0 = 1.0f / glass_0.y;
        }
    }
    (*layers_1).bend_0 = turned_0;
    var _S5 : vec3<f32>;
    if(front_face_0)
    {
        _S5 = absorption_1.xyz;
    }
    else
    {
        _S5 = vec3<f32>(0.0f);
    }
    (*layers_1).absorption_0 = _S5;
    if(body_0)
    {
        turned_0 = 0.5f * abs(1.0f - 1.0f / (*layers_1).bend_0);
    }
    else
    {
        turned_0 = 1.0f;
    }
    var alpha_0 : f32 = roughness_0 * roughness_0 * turned_0;
    if((roughness_0 > 0.045000001788139343f))
    {
        body_0 = (alpha_0 > 9.9999997473787516e-05f);
    }
    else
    {
        body_0 = false;
    }
    if(body_0)
    {
        turned_0 = alpha_0;
    }
    else
    {
        turned_0 = 0.0f;
    }
    (*layers_1).through_alpha_0 = turned_0;
    return;
}

fn glass_toward_0( layers_2 : ptr<function, SurfaceLayers_0>,  n_0 : vec3<f32>,  v_0 : vec3<f32>)
{
    var _S6 : f32 = max(dot(n_0, v_0), 9.9999997473787516e-05f);
    var eta_0 : f32 = 1.0f / (*layers_2).bend_0;
    var _S7 : f32 = eta_0 * eta_0;
    var beyond_0 : f32 = 1.0f - _S7 + _S7 * _S6 * _S6;
    var _S8 : vec3<f32>;
    if((beyond_0 > 0.0f))
    {
        _S8 = normalize(v_0 * vec3<f32>(eta_0) + n_0 * vec3<f32>((sqrt(beyond_0) - eta_0 * _S6)));
    }
    else
    {
        _S8 = vec3<f32>(0.0f);
    }
    (*layers_2).through_0 = _S8;
    return;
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

fn VectorOutputs_put_3( this_8 : ptr<function, VectorOutputs_0>,  value_2 : vec4<f32>)
{
    VectorOutputs_put_2(&((*this_8)), value_2.xyz);
    VectorOutputs_put_1(&((*this_8)), value_2.w);
    return;
}

fn goes_through_0( layers_3 : SurfaceLayers_0,  n_1 : vec3<f32>,  l_0 : vec3<f32>) -> bool
{
    var _S9 : bool;
    if(((layers_3.transmission_0) > 0.0f))
    {
        _S9 = ((dot(n_1, l_0)) < 0.0f);
    }
    else
    {
        _S9 = false;
    }
    return _S9;
}

fn medium_along_0( layers_4 : SurfaceLayers_0,  n_2 : vec3<f32>,  l_1 : vec3<f32>,  medium_0 : vec3<f32>) -> vec3<f32>
{
    var _S10 : bool;
    if(goes_through_0(layers_4, n_2, l_1))
    {
        _S10 = ((layers_4.thickness_0) > 0.0f);
    }
    else
    {
        _S10 = false;
    }
    var _S11 : vec3<f32>;
    if(_S10)
    {
        _S11 = layers_4.absorption_0;
    }
    else
    {
        _S11 = medium_0;
    }
    return _S11;
}

fn fresnel_schlick_0( cos_theta_0 : f32,  reflectance_0 : vec4<f32>) -> vec3<f32>
{
    var _S12 : vec3<f32> = reflectance_0.xyz;
    return _S12 + (vec3<f32>(reflectance_0.w) - _S12) * vec3<f32>(pow(clamp(1.0f - cos_theta_0, 0.0f, 1.0f), 5.0f));
}

fn dielectric_seen_0( dielectric_0 : vec4<f32>,  layers_5 : SurfaceLayers_0,  n_3 : vec3<f32>) -> vec4<f32>
{
    var _S13 : bool;
    if(((layers_5.transmission_0) <= 0.0f))
    {
        _S13 = true;
    }
    else
    {
        _S13 = ((layers_5.bend_0) >= 1.0f);
    }
    if(_S13)
    {
        return dielectric_0;
    }
    var outside_0 : f32 = dot(n_3, layers_5.through_0);
    if((outside_0 <= 0.0f))
    {
        return vec4<f32>(1.0f);
    }
    var mirrored_0 : vec3<f32> = fresnel_schlick_0(outside_0, dielectric_0);
    return vec4<f32>(mirrored_0, max(mirrored_0.x, max(mirrored_0.y, mirrored_0.z)));
}

fn multiscatter_gain_0( energy_0 : vec2<f32>,  reflectance_1 : vec4<f32>) -> vec3<f32>
{
    return vec3<f32>(1.0f) + reflectance_1.xyz * vec3<f32>((1.0f / max(energy_0.x + energy_0.y, 0.0010000000474974513f) - 1.0f));
}

fn specular_albedo_0( energy_1 : vec2<f32>,  reflectance_2 : vec4<f32>) -> vec3<f32>
{
    return multiscatter_gain_0(energy_1, reflectance_2) * (reflectance_2.xyz * vec3<f32>(energy_1.x) + vec3<f32>((reflectance_2.w * energy_1.y)));
}

fn through_share_0( albedo_0 : vec3<f32>,  metallic_0 : f32,  reflectance_3 : vec4<f32>,  energy_2 : vec2<f32>,  layers_6 : SurfaceLayers_0) -> vec3<f32>
{
    return saturate(vec3<f32>(1.0f) - specular_albedo_0(energy_2, reflectance_3)) * vec3<f32>(((1.0f - metallic_0) * layers_6.transmission_0)) * albedo_0;
}

fn narrow_mirror_density_0( n_4 : vec3<f32>,  u_0 : vec3<f32>,  l_2 : vec3<f32>,  alpha_1 : f32) -> f32
{
    var h_0 : vec3<f32> = u_0 + l_2;
    var size_0 : f32 = dot(h_0, h_0);
    var _S14 : bool;
    if((size_0 < 9.999999960041972e-13f))
    {
        _S14 = true;
    }
    else
    {
        _S14 = ((dot(n_4, h_0)) <= 0.0f);
    }
    if(_S14)
    {
        return 0.0f;
    }
    var h_1 : vec3<f32> = h_0 / vec3<f32>(sqrt(size_0));
    var aside_0 : vec3<f32> = cross(n_4, h_1);
    var n_dot_h_0 : f32 = dot(n_4, h_1);
    var _S15 : f32 = max(dot(n_4, u_0), 9.9999997473787516e-05f);
    var a2_0 : f32 = alpha_1 * alpha_1;
    var d_0 : f32 = n_dot_h_0 * n_dot_h_0 * a2_0 + dot(aside_0, aside_0);
    return a2_0 * (2.0f / (_S15 + sqrt(a2_0 + (1.0f - a2_0) * _S15 * _S15))) / (12.566370964050293f * d_0 * d_0);
}

fn through_density_0( layers_7 : SurfaceLayers_0,  n_5 : vec3<f32>,  l_3 : vec3<f32>) -> f32
{
    var down_0 : f32 = - dot(n_5, l_3);
    var _S16 : bool;
    if((down_0 <= 0.0f))
    {
        _S16 = true;
    }
    else
    {
        _S16 = ((layers_7.through_alpha_0) <= 0.0f);
    }
    if(_S16)
    {
        _S16 = true;
    }
    else
    {
        _S16 = ((dot(n_5, layers_7.through_0)) <= 0.0f);
    }
    if(_S16)
    {
        return 0.0f;
    }
    return narrow_mirror_density_0(n_5, layers_7.through_0, l_3 + vec3<f32>((2.0f * down_0)) * n_5, layers_7.through_alpha_0) + narrow_mirror_density_0(n_5, layers_7.through_0, l_3, layers_7.through_alpha_0);
}

fn body_left_0( absorption_2 : vec3<f32>,  length_0 : f32) -> vec3<f32>
{
    return exp(- absorption_2 * vec3<f32>(length_0));
}

fn behind_level_0( layers_8 : SurfaceLayers_0,  focal_0 : f32,  beyond_1 : f32) -> f32
{
    var _S17 : f32 = 2.0f * layers_8.through_alpha_0;
    var _S18 : f32;
    if(((layers_8.thickness_0) > 0.0f))
    {
        _S18 = 1.4142135381698608f * layers_8.bend_0;
    }
    else
    {
        _S18 = 1.0f;
    }
    return log2(1.0f + 1.2000000476837158f * focal_0 * (_S17 * _S18) * saturate(beyond_1));
}

fn take_color_0( layers_9 : ptr<function, SurfaceLayers_0>,  channel_0 : u32)
{
    if((((*layers_9).dispersion_0) <= 0.0f))
    {
        return;
    }
    var outside_1 : bool = (((*layers_9).bend_0) >= 1.0f);
    var index_0 : f32;
    if(outside_1)
    {
        index_0 = (*layers_9).bend_0;
    }
    else
    {
        index_0 = 1.0f / (*layers_9).bend_0;
    }
    var _S19 : f32 = max(index_0 + (f32(channel_0) - 1.0f) * (0.02500000037252903f * (*layers_9).dispersion_0) * (index_0 - 1.0f), 1.0f);
    if(outside_1)
    {
        index_0 = _S19;
    }
    else
    {
        index_0 = 1.0f / _S19;
    }
    (*layers_9).bend_0 = index_0;
    return;
}

fn only_color_0( channel_1 : u32) -> vec3<f32>
{
    var all_colors_0 : bool = (channel_1 >= u32(3));
    var _S20 : bool;
    if(all_colors_0)
    {
        _S20 = true;
    }
    else
    {
        _S20 = channel_1 == u32(0);
    }
    var _S21 : f32;
    if(_S20)
    {
        _S21 = 1.0f;
    }
    else
    {
        _S21 = 0.0f;
    }
    if(all_colors_0)
    {
        _S20 = true;
    }
    else
    {
        _S20 = channel_1 == u32(1);
    }
    var _S22 : f32;
    if(_S20)
    {
        _S22 = 1.0f;
    }
    else
    {
        _S22 = 0.0f;
    }
    if(all_colors_0)
    {
        _S20 = true;
    }
    else
    {
        _S20 = channel_1 == u32(2);
    }
    var _S23 : f32;
    if(_S20)
    {
        _S23 = 1.0f;
    }
    else
    {
        _S23 = 0.0f;
    }
    return vec3<f32>(_S21, _S22, _S23);
}

fn drawn_color_0( throughput_0 : vec3<f32>,  u_1 : f32) -> u32
{
    var _S24 : f32 = throughput_0.x;
    var _S25 : f32 = _S24 + throughput_0.y;
    var place_0 : f32 = u_1 * (_S25 + throughput_0.z);
    var _S26 : u32;
    if((place_0 < _S24))
    {
        _S26 = u32(0);
    }
    else
    {
        if((place_0 < _S25))
        {
            _S26 = u32(1);
        }
        else
        {
            _S26 = u32(2);
        }
    }
    return _S26;
}

@compute
@workgroup_size(1, 1, 1)
fn transmission_test_main(@builtin(global_invocation_id) tid_0 : vec3<u32>)
{
    var _S27 : u32 = tid_0.x;
    var inputs_1 : VectorInputs_0 = vector_inputs_0(_S27);
    var n_6 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var v_1 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var l_4 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var glass_1 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_1));
    var absorption_3 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_1));
    var roughness_1 : f32 = VectorInputs_f32_0(&(inputs_1));
    var _S28 : u32 = VectorInputs_u32_0(&(inputs_1));
    var front_0 : bool = _S28 != u32(0);
    var dielectric_1 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_1));
    var albedo_1 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var metallic_1 : f32 = VectorInputs_f32_0(&(inputs_1));
    var energy_3 : vec2<f32> = VectorInputs_f32x2_0(&(inputs_1));
    var alpha_2 : f32 = VectorInputs_f32_0(&(inputs_1));
    var way_0 : f32 = VectorInputs_f32_0(&(inputs_1));
    var focal_1 : f32 = VectorInputs_f32_0(&(inputs_1));
    var beyond_2 : f32 = VectorInputs_f32_0(&(inputs_1));
    var layers_10 : SurfaceLayers_0 = no_layers_0();
    lay_glass_0(&(layers_10), glass_1, absorption_3, roughness_1, front_0);
    glass_toward_0(&(layers_10), n_6, v_1);
    var outputs_1 : VectorOutputs_0 = vector_outputs_0(_S27);
    VectorOutputs_put_3(&(outputs_1), vec4<f32>(layers_10.transmission_0, layers_10.through_alpha_0, layers_10.thickness_0, layers_10.bend_0));
    VectorOutputs_put_2(&(outputs_1), layers_10.absorption_0);
    VectorOutputs_put_2(&(outputs_1), layers_10.through_0);
    var color_0 : u32;
    if(goes_through_0(layers_10, n_6, l_4))
    {
        color_0 = u32(1);
    }
    else
    {
        color_0 = u32(0);
    }
    VectorOutputs_put_0(&(outputs_1), color_0);
    VectorOutputs_put_2(&(outputs_1), medium_along_0(layers_10, n_6, l_4, vec3<f32>(alpha_2)));
    VectorOutputs_put_3(&(outputs_1), dielectric_seen_0(dielectric_1, layers_10, n_6));
    VectorOutputs_put_2(&(outputs_1), through_share_0(albedo_1, metallic_1, dielectric_1, energy_3, layers_10));
    VectorOutputs_put_1(&(outputs_1), narrow_mirror_density_0(n_6, v_1, l_4, alpha_2));
    VectorOutputs_put_1(&(outputs_1), through_density_0(layers_10, n_6, l_4));
    VectorOutputs_put_2(&(outputs_1), body_left_0(absorption_3.xyz, way_0));
    VectorOutputs_put_1(&(outputs_1), behind_level_0(layers_10, focal_1, beyond_2));
    var _S29 : vec3<f32> = vec3<f32>(0.0f);
    color_0 = u32(0);
    var bends_0 : vec3<f32> = _S29;
    loop
    {
        if((color_0 < u32(3)))
        {
        }
        else
        {
            break;
        }
        var one_0 : SurfaceLayers_0 = layers_10;
        take_color_0(&(one_0), color_0);
        var bends_1 : vec3<f32> = bends_0 + vec3<f32>(one_0.bend_0) * only_color_0(color_0);
        color_0 = color_0 + u32(1);
        bends_0 = bends_1;
    }
    VectorOutputs_put_2(&(outputs_1), bends_0);
    VectorOutputs_put_2(&(outputs_1), only_color_0(u32(3)));
    VectorOutputs_put_0(&(outputs_1), drawn_color_0(albedo_1, beyond_2));
    return;
}

