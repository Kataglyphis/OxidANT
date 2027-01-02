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

fn lay_film_0( layers_3 : ptr<function, SurfaceLayers_0>,  film_1 : vec4<f32>)
{
    (*layers_3).film_0 = film_1.x;
    (*layers_3).film_ior_0 = film_1.y;
    (*layers_3).film_thickness_0 = film_1.z;
    return;
}

fn surface_reflectance_0( albedo_0 : vec3<f32>,  metallic_0 : f32,  dielectric_0 : vec4<f32>) -> vec4<f32>
{
    return mix(dielectric_0, vec4<f32>(albedo_0, 1.0f), vec4<f32>(metallic_0));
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

fn VectorOutputs_put_0( this_4 : ptr<function, VectorOutputs_0>,  word_1 : u32)
{
    vectorOutputs_0[(*this_4).at_1] = word_1;
    (*this_4).at_1 = (*this_4).at_1 + u32(1);
    return;
}

fn VectorOutputs_put_1( this_5 : ptr<function, VectorOutputs_0>,  value_0 : f32)
{
    VectorOutputs_put_0(&((*this_5)), (bitcast<u32>((value_0))));
    return;
}

fn VectorOutputs_put_2( this_6 : ptr<function, VectorOutputs_0>,  value_1 : vec3<f32>)
{
    VectorOutputs_put_1(&((*this_6)), value_1.x);
    VectorOutputs_put_1(&((*this_6)), value_1.y);
    VectorOutputs_put_1(&((*this_6)), value_1.z);
    return;
}

fn film_colour_0( way_0 : f32,  shift_0 : vec3<f32>) -> vec3<f32>
{
    var turn_0 : f32 = 6.28318508333336467e-09f * way_0;
    var squared_0 : f32 = turn_0 * turn_0;
    var _S9 : vec3<f32> = cos(vec3<f32>(1.681e+06f, 1.7953e+06f, 2.2084e+06f) * vec3<f32>(turn_0) + shift_0) * exp(vec3<f32>(-4.327799808e+09f, -9.304599552e+09f, -6.612100096e+09f) * vec3<f32>(squared_0));
    var xyz_1 : vec3<f32> = _S9;
    xyz_1[i32(0)] = 0.84620201587677002f * _S9.x + 0.15379799902439117f * cos(2.2399e+06f * turn_0 + shift_0.x) * exp(-4.528200192e+09f * squared_0);
    return vec3<f32>(dot(vec3<f32>(2.689655065536499f, -1.2758619785308838f, -0.41379299759864807f), xyz_1), dot(vec3<f32>(-1.0221079587936401f, 1.9782869815826416f, 0.043820999562740326f), xyz_1), dot(vec3<f32>(0.061223998665809631f, -0.22449000179767609f, 1.1632659435272217f), xyz_1));
}

fn fresnel_schlick_0( cos_theta_0 : f32,  reflectance_0 : vec4<f32>) -> vec3<f32>
{
    var _S10 : vec3<f32> = reflectance_0.xyz;
    return _S10 + (vec3<f32>(reflectance_0.w) - _S10) * vec3<f32>(pow(clamp(1.0f - cos_theta_0, 0.0f, 1.0f), 5.0f));
}

fn film_mirrors_0( base_0 : vec3<f32>,  ior_0 : f32,  thickness_1 : f32,  cosine_0 : f32) -> vec3<f32>
{
    var index_0 : f32 = mix(1.0f, ior_0, smoothstep(0.0f, 0.029999999329447746f, thickness_1));
    var inside_0 : f32 = sqrt(1.0f - (1.0f - cosine_0 * cosine_0) / (index_0 * index_0));
    var face_0 : f32 = (index_0 - 1.0f) / (index_0 + 1.0f);
    var front_0 : f32 = fresnel_schlick_0(cosine_0, vec4<f32>(vec3<f32>((face_0 * face_0)), 1.0f)).x;
    var _S11 : vec3<f32> = vec3<f32>(0.99989998340606689f);
    var root_0 : vec3<f32> = sqrt(clamp(base_0, vec3<f32>(0.0f), _S11));
    var _S12 : vec3<f32> = vec3<f32>(1.0f);
    var below_0 : vec3<f32> = (_S12 + root_0) / (_S12 - root_0);
    var _S13 : vec3<f32> = vec3<f32>(index_0);
    var step_0 : vec3<f32> = (below_0 - _S13) / (below_0 + _S13);
    var back_0 : vec3<f32> = fresnel_schlick_0(inside_0, vec4<f32>(step_0 * step_0, 1.0f));
    var shift_1 : vec3<f32> = vec3<f32>(3.1415927410125732f) * (_S12 + vec3<f32>((below_0 < _S13)));
    var _S14 : vec3<f32> = vec3<f32>(front_0);
    var _S15 : vec3<f32> = min(_S14 * back_0, _S11);
    var _S16 : f32 = 1.0f - front_0;
    var again_0 : vec3<f32> = vec3<f32>((_S16 * _S16)) * back_0 / (_S12 - _S15);
    var way_1 : f32 = 2.0f * index_0 * thickness_1 * inside_0;
    var _S17 : vec3<f32> = vec3<f32>(2.0f);
    var _S18 : vec3<f32> = sqrt(_S15);
    var swing_0 : vec3<f32> = _S17 * (again_0 - vec3<f32>(_S16)) * _S18;
    return saturate(_S14 + again_0 + swing_0 * film_colour_0(way_1, shift_1) + swing_0 * _S18 * film_colour_0(2.0f * way_1, _S17 * shift_1));
}

fn film_toward_0( layers_4 : ptr<function, SurfaceLayers_0>,  reflectance_1 : vec4<f32>,  n_1 : vec3<f32>,  v_1 : vec3<f32>)
{
    if((((*layers_4).film_0) <= 0.0f))
    {
        return;
    }
    var inside_1 : bool;
    if((((*layers_4).transmission_0) > 0.0f))
    {
        inside_1 = (((*layers_4).bend_0) < 1.0f);
    }
    else
    {
        inside_1 = false;
    }
    var cosine_1 : f32;
    if(inside_1)
    {
        cosine_1 = dot(n_1, (*layers_4).through_0);
    }
    else
    {
        cosine_1 = clamp(dot(n_1, v_1), 0.0099999997764825821f, 1.0f);
    }
    var mirrored_0 : vec3<f32>;
    if((cosine_1 > 0.0f))
    {
        mirrored_0 = film_mirrors_0(reflectance_1.xyz, (*layers_4).film_ior_0, (*layers_4).film_thickness_0, cosine_1);
    }
    else
    {
        mirrored_0 = vec3<f32>(1.0f);
    }
    var grazing_0 : f32;
    if(inside_1)
    {
        grazing_0 = 0.0f;
    }
    else
    {
        grazing_0 = pow(1.0f - cosine_1, 5.0f);
    }
    var facing_0 : vec3<f32> = saturate((mirrored_0 - vec3<f32>(grazing_0)) / vec3<f32>((1.0f - grazing_0)));
    if(inside_1)
    {
        cosine_1 = max(facing_0.x, max(facing_0.y, facing_0.z));
    }
    else
    {
        cosine_1 = 1.0f;
    }
    (*layers_4).film_seen_0 = vec4<f32>(facing_0, cosine_1);
    return;
}

fn dielectric_seen_0( dielectric_1 : vec4<f32>,  layers_5 : SurfaceLayers_0,  n_2 : vec3<f32>) -> vec4<f32>
{
    var _S19 : bool;
    if(((layers_5.transmission_0) <= 0.0f))
    {
        _S19 = true;
    }
    else
    {
        _S19 = ((layers_5.bend_0) >= 1.0f);
    }
    if(_S19)
    {
        return dielectric_1;
    }
    var outside_0 : f32 = dot(n_2, layers_5.through_0);
    if((outside_0 <= 0.0f))
    {
        return vec4<f32>(1.0f);
    }
    var mirrored_1 : vec3<f32> = fresnel_schlick_0(outside_0, dielectric_1);
    return vec4<f32>(mirrored_1, max(mirrored_1.x, max(mirrored_1.y, mirrored_1.z)));
}

fn filmed_0( reflectance_2 : vec4<f32>,  layers_6 : SurfaceLayers_0) -> vec4<f32>
{
    return mix(reflectance_2, layers_6.film_seen_0, vec4<f32>(layers_6.film_0));
}

fn reflectance_toward_0( layers_7 : ptr<function, SurfaceLayers_0>,  albedo_1 : vec3<f32>,  metallic_1 : f32,  dielectric_2 : vec4<f32>,  n_3 : vec3<f32>,  v_2 : vec3<f32>) -> vec4<f32>
{
    film_toward_0(&((*layers_7)), surface_reflectance_0(albedo_1, metallic_1, dielectric_2), n_3, v_2);
    return filmed_0(surface_reflectance_0(albedo_1, metallic_1, dielectric_seen_0(dielectric_2, (*layers_7), n_3)), (*layers_7));
}

fn VectorOutputs_put_3( this_7 : ptr<function, VectorOutputs_0>,  value_2 : vec4<f32>)
{
    VectorOutputs_put_2(&((*this_7)), value_2.xyz);
    VectorOutputs_put_1(&((*this_7)), value_2.w);
    return;
}

@compute
@workgroup_size(1, 1, 1)
fn thin_film_test_main(@builtin(global_invocation_id) tid_0 : vec3<u32>)
{
    var _S20 : u32 = tid_0.x;
    var inputs_1 : VectorInputs_0 = vector_inputs_0(_S20);
    var n_4 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var v_3 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var film_2 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_1));
    var glass_1 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_1));
    var _S21 : u32 = VectorInputs_u32_0(&(inputs_1));
    var front_1 : bool = _S21 != u32(0);
    var albedo_2 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var metallic_2 : f32 = VectorInputs_f32_0(&(inputs_1));
    var dielectric_3 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_1));
    var way_2 : f32 = VectorInputs_f32_0(&(inputs_1));
    var shift_2 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var cosine_2 : f32 = VectorInputs_f32_0(&(inputs_1));
    var layers_8 : SurfaceLayers_0 = no_layers_0();
    lay_glass_0(&(layers_8), glass_1, vec4<f32>(0.0f), 0.0f, front_1);
    glass_toward_0(&(layers_8), n_4, v_3);
    lay_film_0(&(layers_8), film_2);
    var bare_0 : vec4<f32> = surface_reflectance_0(albedo_2, metallic_2, dielectric_3);
    var outputs_1 : VectorOutputs_0 = vector_outputs_0(_S20);
    VectorOutputs_put_2(&(outputs_1), vec3<f32>(layers_8.film_0, layers_8.film_ior_0, layers_8.film_thickness_0));
    VectorOutputs_put_2(&(outputs_1), film_colour_0(way_2, shift_2));
    VectorOutputs_put_2(&(outputs_1), film_mirrors_0(bare_0.xyz, film_2.y, film_2.z, cosine_2));
    var reflectance_3 : vec4<f32> = reflectance_toward_0(&(layers_8), albedo_2, metallic_2, dielectric_3, n_4, v_3);
    VectorOutputs_put_3(&(outputs_1), layers_8.film_seen_0);
    VectorOutputs_put_3(&(outputs_1), filmed_0(bare_0, layers_8));
    VectorOutputs_put_3(&(outputs_1), reflectance_3);
    return;
}

