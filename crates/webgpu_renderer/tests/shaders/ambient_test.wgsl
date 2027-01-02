@binding(0) @group(0) var<storage, read> vectorInputs_0 : array<u32>;

@binding(1) @group(0) var<storage, read_write> vectorOutputs_0 : array<u32>;

struct SkySeen_0
{
     diffuse_0 : vec3<f32>,
     mirror_0 : vec3<f32>,
};

struct SlopedVolume_0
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

fn SlopedVolume_texel_0( this_0 : SlopedVolume_0,  place_0 : vec3<f32>) -> vec4<f32>
{
    return this_0.base_0 + vec4<f32>(0.0f, 0.10000000149011612f, 0.20000000298023224f, -0.10000000149011612f) * vec4<f32>(place_0.z);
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

fn sky_seen_0( volume_0 : SlopedVolume_0,  grid_0 : SkyVisibilityGrid_0,  position_0 : vec3<f32>,  n_0 : vec3<f32>,  v_0 : vec3<f32>,  roughness_0 : f32) -> SkySeen_0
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
    var sky_1 : vec4<f32> = SlopedVolume_texel_0(volume_0, vec3<f32>(place_1.xy, place_1.z / 3.0f));
    var ground_1 : vec4<f32> = SlopedVolume_texel_0(volume_0, vec3<f32>(place_1.xy, (place_1.z + 1.0f) / 3.0f));
    var lit_1 : vec4<f32> = SlopedVolume_texel_0(volume_0, vec3<f32>(place_1.xy, (place_1.z + 2.0f) / 3.0f));
    var seen_1 : SkySeen_0;
    seen_1.diffuse_0 = sky_shares_0(sky_1, ground_1, lit_1, normal_0, sky_mean_height_0(normal_0.y), 0.66666668653488159f);
    var _S5 : f32 = mirror_1.y;
    seen_1.mirror_0 = sky_shares_0(sky_1, ground_1, lit_1, mirror_1, mix(abs(_S5), sky_mean_height_0(_S5), roughness_0), mix(1.0f, 0.66666668653488159f, roughness_0));
    return seen_1;
}

struct SkyLight_0
{
     irradiance_0 : vec3<f32>,
     reflection_0 : vec3<f32>,
     energy_0 : vec2<f32>,
};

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

fn stretched_mirror_normal_0( n_1 : vec3<f32>,  v_1 : vec3<f32>,  stretch_1 : vec3<f32>,  roughness_1 : f32,  strength_0 : f32) -> vec3<f32>
{
    var across_1 : vec3<f32> = cross(n_1, stretch_1);
    var band_0 : vec3<f32> = v_1 - across_1 * vec3<f32>(dot(across_1, v_1));
    if(((dot(band_0, band_0)) < 9.9999997473787516e-05f))
    {
        return n_1;
    }
    var even_0 : f32 = 1.0f - strength_0 * (1.0f - roughness_1);
    var even_1 : f32 = even_0 * even_0;
    return normalize(mix(normalize(band_0), n_1, vec3<f32>((even_1 * even_1))));
}

fn share_below_horizon_0( height_1 : f32,  roughness_2 : f32) -> f32
{
    var sharpness_0 : f32 = 0.5f * (1.0f / max(roughness_2 * roughness_2, 9.9999997473787516e-05f) + sqrt(roughness_2));
    return 0.5f - 0.5f * sharpness_0 * height_1 / sqrt(1.0f + (sharpness_0 * sharpness_0 - 1.0f) * height_1 * height_1);
}

fn EchoMaps_energy_0( nDotV_0 : f32,  roughness_3 : f32) -> vec2<f32>
{
    return vec2<f32>(0.5f * nDotV_0 + 0.25f, 0.10000000149011612f * roughness_3);
}

fn turn_about_up_0( dir_0 : vec3<f32>,  yaw_0 : f32) -> vec3<f32>
{
    var c_0 : f32 = cos(yaw_0);
    var s_0 : f32 = sin(yaw_0);
    var _S6 : f32 = dir_0.x;
    var _S7 : f32 = dir_0.z;
    return vec3<f32>(c_0 * _S6 + s_0 * _S7, dir_0.y, c_0 * _S7 - s_0 * _S6);
}

fn EchoMaps_irradiance_0( n_2 : vec3<f32>) -> vec3<f32>
{
    var _S8 : vec3<f32> = vec3<f32>(0.5f);
    return n_2 * _S8 + _S8;
}

fn EchoMaps_reflection_0( r_0 : vec3<f32>,  roughness_4 : f32) -> vec3<f32>
{
    var _S9 : vec3<f32> = vec3<f32>(0.5f);
    return (r_0 * _S9 + _S9) * vec3<f32>((1.0f - 0.5f * roughness_4));
}

fn hemisphere_irradiance_0( n_3 : vec3<f32>) -> vec3<f32>
{
    var _S10 : f32 = n_3.y;
    return mix(vec3<f32>(0.18000000715255737f, 0.15999999642372131f, 0.15000000596046448f) * vec3<f32>(0.69999998807907104f), mix(vec3<f32>(0.55000001192092896f, 0.62000000476837158f, 0.72000002861022949f), vec3<f32>(0.090000003576278687f, 0.15999999642372131f, 0.34999999403953552f), vec3<f32>(pow(clamp(_S10, 0.0f, 1.0f), 0.69999998807907104f))), vec3<f32>(clamp(_S10 * 0.5f + 0.5f, 0.0f, 1.0f)));
}

fn sky_gradient_0( dir_1 : vec3<f32>) -> vec3<f32>
{
    var _S11 : f32 = dir_1.y;
    if((_S11 >= 0.0f))
    {
        return mix(vec3<f32>(0.55000001192092896f, 0.62000000476837158f, 0.72000002861022949f), vec3<f32>(0.090000003576278687f, 0.15999999642372131f, 0.34999999403953552f), vec3<f32>(pow(clamp(_S11, 0.0f, 1.0f), 0.69999998807907104f)));
    }
    else
    {
        return mix(vec3<f32>(0.55000001192092896f, 0.62000000476837158f, 0.72000002861022949f), vec3<f32>(0.18000000715255737f, 0.15999999642372131f, 0.15000000596046448f), vec3<f32>(clamp(- _S11 * 3.0f, 0.0f, 1.0f)));
    }
}

fn sky_light_0( baked_0 : bool,  sky_yaw_0 : f32,  ground_2 : vec3<f32>,  n_4 : vec3<f32>,  r_1 : vec3<f32>,  n_dot_v_0 : f32,  roughness_5 : f32,  surfaceEnergy_0 : vec2<f32>,  seen_2 : SkySeen_0) -> SkyLight_0
{
    var down_0 : f32 = share_below_horizon_0(n_4.y, 1.0f);
    var aside_0 : f32 = share_below_horizon_0(r_1.y, roughness_5);
    var lit_2 : vec3<f32>;
    var irradiance_1 : vec3<f32>;
    var reflection_1 : vec3<f32>;
    var energy_1 : vec2<f32>;
    if(baked_0)
    {
        var _S12 : vec2<f32> = EchoMaps_energy_0(max(n_dot_v_0, 0.0f), roughness_5);
        var _S13 : vec3<f32> = EchoMaps_irradiance_0(turn_about_up_0(n_4, sky_yaw_0));
        var _S14 : vec3<f32> = EchoMaps_reflection_0(turn_about_up_0(r_1, sky_yaw_0), roughness_5);
        if((all(((ground_2 <= vec3<f32>(0.0f))))))
        {
            var irradiance_2 : vec3<f32> = _S13 * vec3<f32>(mix(seen_2.diffuse_0.x, seen_2.diffuse_0.y, down_0));
            var reflection_2 : vec3<f32> = _S14 * vec3<f32>(mix(seen_2.mirror_0.x, seen_2.mirror_0.y, aside_0));
            if(((max(seen_2.diffuse_0.z, seen_2.mirror_0.z)) > 0.0f))
            {
                lit_2 = EchoMaps_irradiance_0(vec3<f32>(0.0f, -1.0f, 0.0f));
            }
            else
            {
                lit_2 = ground_2;
            }
            irradiance_1 = irradiance_2;
            reflection_1 = reflection_2;
        }
        else
        {
            var _S15 : vec3<f32> = _S13 * vec3<f32>(seen_2.diffuse_0.x) + ground_2 * vec3<f32>((down_0 * seen_2.diffuse_0.y));
            var _S16 : vec3<f32> = _S14 * vec3<f32>(seen_2.mirror_0.x) + ground_2 * vec3<f32>((aside_0 * seen_2.mirror_0.y));
            lit_2 = ground_2;
            irradiance_1 = _S15;
            reflection_1 = _S16;
        }
        energy_1 = _S12;
    }
    else
    {
        var irradiance_3 : vec3<f32> = hemisphere_irradiance_0(n_4) * vec3<f32>(mix(seen_2.diffuse_0.x, seen_2.diffuse_0.y, down_0));
        var _S17 : vec3<f32> = mix(sky_gradient_0(r_1) * vec3<f32>(mix(seen_2.mirror_0.x, seen_2.mirror_0.y, aside_0)), irradiance_3, vec3<f32>((roughness_5 * roughness_5)));
        lit_2 = hemisphere_irradiance_0(vec3<f32>(0.0f, -1.0f, 0.0f));
        energy_1 = surfaceEnergy_0;
        irradiance_1 = irradiance_3;
        reflection_1 = _S17;
    }
    var light_0 : SkyLight_0;
    light_0.irradiance_0 = irradiance_1 + lit_2 * vec3<f32>(seen_2.diffuse_0.z);
    light_0.reflection_0 = reflection_1 + lit_2 * vec3<f32>(seen_2.mirror_0.z);
    light_0.energy_0 = energy_1;
    return light_0;
}

fn surface_sky_0( baked_1 : bool,  sky_yaw_1 : f32,  ground_3 : vec3<f32>,  volume_1 : SlopedVolume_0,  grid_1 : SkyVisibilityGrid_0,  position_1 : vec3<f32>,  n_5 : vec3<f32>,  v_2 : vec3<f32>,  roughness_6 : f32,  energy_2 : vec2<f32>,  layers_0 : SurfaceLayers_0,  bent_0 : vec3<f32>) -> SkyLight_0
{
    var seen_3 : SkySeen_0 = sky_seen_0(volume_1, grid_1, position_1, n_5, v_2, roughness_6);
    var _S18 : bool = ((layers_0.anisotropy_0) > 0.0f);
    var mirror_2 : vec3<f32>;
    if(_S18)
    {
        var mirror_3 : vec3<f32> = stretched_mirror_normal_0(n_5, v_2, layers_0.stretch_0, roughness_6, layers_0.anisotropy_0);
        seen_3.mirror_0 = sky_seen_0(volume_1, grid_1, position_1, mirror_3, v_2, roughness_6).mirror_0;
        mirror_2 = mirror_3;
    }
    else
    {
        mirror_2 = n_5;
    }
    var sky_2 : SkyLight_0 = sky_light_0(baked_1, sky_yaw_1, ground_3, bent_0, reflect(- v_2, mirror_2), dot(n_5, v_2), roughness_6, energy_2, seen_3);
    if(_S18)
    {
        sky_2.energy_0 = energy_2;
    }
    return sky_2;
}

fn multiscatter_gain_0( energy_3 : vec2<f32>,  reflectance_0 : vec4<f32>) -> vec3<f32>
{
    return vec3<f32>(1.0f) + reflectance_0.xyz * vec3<f32>((1.0f / max(energy_3.x + energy_3.y, 0.0010000000474974513f) - 1.0f));
}

fn specular_albedo_0( energy_4 : vec2<f32>,  reflectance_1 : vec4<f32>) -> vec3<f32>
{
    return multiscatter_gain_0(energy_4, reflectance_1) * (reflectance_1.xyz * vec3<f32>(energy_4.x) + vec3<f32>((reflectance_1.w * energy_4.y)));
}

fn ambient_split_sum_0( irradiance_4 : vec3<f32>,  reflection_3 : vec3<f32>,  albedo_0 : vec3<f32>,  metallic_0 : f32,  reflectance_2 : vec4<f32>,  energy_5 : vec2<f32>) -> vec3<f32>
{
    var specularAlbedo_0 : vec3<f32> = specular_albedo_0(energy_5, reflectance_2);
    return saturate(vec3<f32>(1.0f) - specularAlbedo_0) * vec3<f32>((1.0f - metallic_0)) * albedo_0 * irradiance_4 + reflection_3 * specularAlbedo_0;
}

fn has_sheen_0( layers_1 : SurfaceLayers_0) -> bool
{
    return ((max(layers_1.sheen_0.x, max(layers_1.sheen_0.y, layers_1.sheen_0.z))) > 0.0f);
}

fn sheen_albedo_0( layers_2 : SurfaceLayers_0) -> vec3<f32>
{
    return layers_2.sheen_0 * vec3<f32>(min(layers_2.sheen_seen_0, 1.0f));
}

fn sheen_transmission_0( layers_3 : SurfaceLayers_0) -> f32
{
    var kept_0 : vec3<f32> = sheen_albedo_0(layers_3);
    return 1.0f - max(kept_0.x, max(kept_0.y, kept_0.z));
}

fn sky_ambient_0( baked_2 : bool,  sky_yaw_2 : f32,  ground_4 : vec3<f32>,  n_6 : vec3<f32>,  v_3 : vec3<f32>,  albedo_1 : vec3<f32>,  metallic_1 : f32,  roughness_7 : f32,  reflectance_3 : vec4<f32>,  surfaceEnergy_1 : vec2<f32>,  seen_4 : SkySeen_0) -> vec3<f32>
{
    var _S19 : SkyLight_0 = sky_light_0(baked_2, sky_yaw_2, ground_4, n_6, reflect(- v_3, n_6), dot(n_6, v_3), roughness_7, surfaceEnergy_1, seen_4);
    return ambient_split_sum_0(_S19.irradiance_0, _S19.reflection_0, albedo_1, metallic_1, reflectance_3, _S19.energy_0);
}

fn coat_albedo_0( layers_4 : SurfaceLayers_0) -> f32
{
    return layers_4.coat_0 * specular_albedo_0(layers_4.coat_energy_0, vec4<f32>(0.039999999105930328f, 0.039999999105930328f, 0.039999999105930328f, 1.0f)).x;
}

fn coat_transmission_0( layers_5 : SurfaceLayers_0) -> f32
{
    return 1.0f - coat_albedo_0(layers_5);
}

fn layered_ambient_0( baked_3 : bool,  sky_yaw_3 : f32,  ground_5 : vec3<f32>,  volume_2 : SlopedVolume_0,  grid_2 : SkyVisibilityGrid_0,  position_2 : vec3<f32>,  n_7 : vec3<f32>,  v_4 : vec3<f32>,  albedo_2 : vec3<f32>,  metallic_2 : f32,  roughness_8 : f32,  reflectance_4 : vec4<f32>,  energy_6 : vec2<f32>,  layers_6 : SurfaceLayers_0,  bent_1 : vec3<f32>) -> vec3<f32>
{
    var _S20 : SkyLight_0 = surface_sky_0(baked_3, sky_yaw_3, ground_5, volume_2, grid_2, position_2, n_7, v_4, roughness_8, energy_6, layers_6, bent_1);
    var below_0 : vec3<f32> = ambient_split_sum_0(_S20.irradiance_0, _S20.reflection_0, albedo_2 * vec3<f32>((1.0f - layers_6.transmission_0)), metallic_2, reflectance_4, _S20.energy_0);
    var below_1 : vec3<f32>;
    if(has_sheen_0(layers_6))
    {
        below_1 = below_0 * vec3<f32>(sheen_transmission_0(layers_6)) + sheen_albedo_0(layers_6) * _S20.irradiance_0;
    }
    else
    {
        below_1 = below_0;
    }
    if(((layers_6.coat_0) <= 0.0f))
    {
        return below_1;
    }
    return below_1 * vec3<f32>(coat_transmission_0(layers_6)) + sky_ambient_0(baked_3, sky_yaw_3, ground_5, layers_6.coat_normal_0, v_4, vec3<f32>(0.0f), 0.0f, layers_6.coat_roughness_0, vec4<f32>(0.039999999105930328f, 0.039999999105930328f, 0.039999999105930328f, 1.0f), layers_6.coat_energy_0, sky_seen_0(volume_2, grid_2, position_2, layers_6.coat_normal_0, v_4, layers_6.coat_roughness_0)) * vec3<f32>(layers_6.coat_0);
}

fn layered_ambient_1( baked_4 : bool,  sky_yaw_4 : f32,  ground_6 : vec3<f32>,  volume_3 : SlopedVolume_0,  grid_3 : SkyVisibilityGrid_0,  position_3 : vec3<f32>,  n_8 : vec3<f32>,  v_5 : vec3<f32>,  albedo_3 : vec3<f32>,  metallic_3 : f32,  roughness_9 : f32,  reflectance_5 : vec4<f32>,  energy_7 : vec2<f32>,  layers_7 : SurfaceLayers_0) -> vec3<f32>
{
    return layered_ambient_0(baked_4, sky_yaw_4, ground_6, volume_3, grid_3, position_3, n_8, v_5, albedo_3, metallic_3, roughness_9, reflectance_5, energy_7, layers_7, n_8);
}

fn sky_ambient_1( baked_5 : bool,  sky_yaw_5 : f32,  ground_7 : vec3<f32>,  n_9 : vec3<f32>,  v_6 : vec3<f32>,  albedo_4 : vec3<f32>,  metallic_4 : f32,  roughness_10 : f32,  reflectance_6 : vec4<f32>,  surfaceEnergy_2 : vec2<f32>) -> vec3<f32>
{
    return sky_ambient_0(baked_5, sky_yaw_5, ground_7, n_9, v_6, albedo_4, metallic_4, roughness_10, reflectance_6, surfaceEnergy_2, sky_all_seen_0());
}

const GGX_ENERGY_COEFFICIENTS_0 : array<vec2<f32>, i32(196)> = array<vec2<f32>, i32(196)>( vec2<f32>(0.037553600966930389f, 3.0516560077667236f), vec2<f32>(0.039639599621295929f, 0.65487277507781982f), vec2<f32>(0.072967797517776489f, 0.51261270046234131f), vec2<f32>(0.17118540406227112f, 0.62788808345794678f), vec2<f32>(0.30981320142745972f, 0.50604218244552612f), vec2<f32>(0.44191190600395203f, 0.40881091356277466f), vec2<f32>(0.55946820974349976f, 0.28783369064331055f), vec2<f32>(0.65159928798675537f, 0.20042069256305695f), vec2<f32>(0.70950692892074585f, 0.12844389677047729f), vec2<f32>(0.73192507028579712f, 0.082023896276950836f), vec2<f32>(0.7161983847618103f, 0.050054199993610382f), vec2<f32>(0.66943138837814331f, 0.031127000227570534f), vec2<f32>(0.59648841619491577f, 0.01862730085849762f), vec2<f32>(0.50741302967071533f, 0.012810300104320049f), vec2<f32>(-0.0093083996325731277f, -0.050965100526809692f), vec2<f32>(0.032676901668310165f, 0.88316977024078369f), vec2<f32>(0.11045809835195541f, 0.81648111343383789f), vec2<f32>(0.20676289498806f, 0.65160852670669556f), vec2<f32>(0.32054820656776428f, 0.53221142292022705f), vec2<f32>(0.4455254077911377f, 0.40326109528541565f), vec2<f32>(0.56171208620071411f, 0.2928445041179657f), vec2<f32>(0.65319478511810303f, 0.19869279861450195f), vec2<f32>(0.71095079183578491f, 0.12985430657863617f), vec2<f32>(0.7316511869430542f, 0.081501200795173645f), vec2<f32>(0.71713531017303467f, 0.050520800054073334f), vec2<f32>(0.66998302936553955f, 0.030874399468302727f), vec2<f32>(0.59695768356323242f, 0.01905369944870472f), vec2<f32>(0.50688481330871582f, 0.011363600380718708f), vec2<f32>(0.010585299693048f, 0.99188041687011719f), vec2<f32>(0.0020731999538838863f, 0.40556570887565613f), vec2<f32>(0.058628499507904053f, 0.55259382724761963f), vec2<f32>(0.16572730243206024f, 0.58792608976364136f), vec2<f32>(0.29784908890724182f, 0.50322818756103516f), vec2<f32>(0.4318917989730835f, 0.39728268980979919f), vec2<f32>(0.55288940668106079f, 0.2878929078578949f), vec2<f32>(0.64753270149230957f, 0.19779230654239655f), vec2<f32>(0.70724570751190186f, 0.12865540385246277f), vec2<f32>(0.72979277372360229f, 0.081281803548336029f), vec2<f32>(0.71553927659988403f, 0.050132200121879578f), vec2<f32>(0.66890257596969604f, 0.030810099095106125f), vec2<f32>(0.59605568647384644f, 0.018810199573636055f), vec2<f32>(0.50637918710708618f, 0.011774799786508083f), vec2<f32>(0.045746300369501114f, 1.025954008102417f), vec2<f32>(0.037434399127960205f, 0.88119810819625854f), vec2<f32>(0.044262498617172241f, 0.52496278285980225f), vec2<f32>(0.11310549825429916f, 0.46600010991096497f), vec2<f32>(0.23485749959945679f, 0.4375700056552887f), vec2<f32>(0.37963598966598511f, 0.36149460077285767f), vec2<f32>(0.51556599140167236f, 0.27323558926582336f), vec2<f32>(0.622580885887146f, 0.18986819684505463f), vec2<f32>(0.69136160612106323f, 0.12518900632858276f), vec2<f32>(0.71929609775543213f, 0.079071700572967529f), vec2<f32>(0.70917361974716187f, 0.049000799655914307f), vec2<f32>(0.66434282064437866f, 0.029954699799418449f), vec2<f32>(0.59224581718444824f, 0.018370399251580238f), vec2<f32>(0.5022997260093689f, 0.0110470000654459f), vec2<f32>(0.1206125020980835f, 0.77379542589187622f), vec2<f32>(0.12222660332918167f, 0.83616697788238525f), vec2<f32>(0.11106769740581512f, 0.74211102724075317f), vec2<f32>(0.12635010480880737f, 0.50614690780639648f), vec2<f32>(0.20402370393276215f, 0.39524701237678528f), vec2<f32>(0.32609659433364868f, 0.32315808534622192f), vec2<f32>(0.46191799640655518f, 0.24740250408649445f), vec2<f32>(0.57957160472869873f, 0.17592360079288483f), vec2<f32>(0.66025441884994507f, 0.11711639910936356f), vec2<f32>(0.69881141185760498f, 0.074622303247451782f), vec2<f32>(0.69453942775726318f, 0.046205401420593262f), vec2<f32>(0.65352827310562134f, 0.028243200853466988f), vec2<f32>(0.582955002784729f, 0.017136299982666969f), vec2<f32>(0.49382159113883972f, 0.010423099622130394f), vec2<f32>(0.26457729935646057f, 0.79617220163345337f), vec2<f32>(0.25447279214859009f, 0.71848297119140625f), vec2<f32>(0.24372699856758118f, 0.67536389827728271f), vec2<f32>(0.22911170125007629f, 0.58072292804718018f), vec2<f32>(0.24631629884243011f, 0.4128555953502655f), vec2<f32>(0.32152768969535828f, 0.3022313117980957f), vec2<f32>(0.42885839939117432f, 0.22238540649414062f), vec2<f32>(0.53810352087020874f, 0.157231405377388f), vec2<f32>(0.6227080225944519f, 0.10510919988155365f), vec2<f32>(0.66763401031494141f, 0.067231200635433197f), vec2<f32>(0.67200499773025513f, 0.041613798588514328f), vec2<f32>(0.63588422536849976f, 0.025304500013589859f), vec2<f32>(0.56762188673019409f, 0.015184500254690647f), vec2<f32>(0.47794249653816223f, 0.0090939002111554146f), vec2<f32>(0.43767940998077393f, 0.52778768539428711f), vec2<f32>(0.43497830629348755f, 0.55565857887268066f), vec2<f32>(0.42141589522361755f, 0.53836488723754883f), vec2<f32>(0.4008432924747467f, 0.49193951487541199f), vec2<f32>(0.37870550155639648f, 0.40763860940933228f), vec2<f32>(0.38813981413841248f, 0.28910300135612488f), vec2<f32>(0.44539439678192139f, 0.20043960213661194f), vec2<f32>(0.52257758378982544f, 0.13623130321502686f), vec2<f32>(0.59163397550582886f, 0.08995489776134491f), vec2<f32>(0.63798898458480835f, 0.057067699730396271f), vec2<f32>(0.64467430114746094f, 0.035208698362112045f), vec2<f32>(0.61179417371749878f, 0.021161999553442001f), vec2<f32>(0.5443912148475647f, 0.01255400013178587f), vec2<f32>(0.45556539297103882f, 0.0071943001821637154f), vec2<f32>(0.63681560754776001f, 0.37943580746650696f), vec2<f32>(0.63195270299911499f, 0.36018449068069458f), vec2<f32>(0.62122827768325806f, 0.35363009572029114f), vec2<f32>(0.59902858734130859f, 0.34027791023254395f), vec2<f32>(0.56643378734588623f, 0.30496558547019958f), vec2<f32>(0.5314096212387085f, 0.24438419938087463f), vec2<f32>(0.52357661724090576f, 0.16980840265750885f), vec2<f32>(0.5474010705947876f, 0.11221110075712204f), vec2<f32>(0.58856910467147827f, 0.071839697659015656f), vec2<f32>(0.61636549234390259f, 0.044951301068067551f), vec2<f32>(0.61752068996429443f, 0.027303200215101242f), vec2<f32>(0.58241552114486694f, 0.016233699396252632f), vec2<f32>(0.51425069570541382f, 0.0093830004334449768f), vec2<f32>(0.42317068576812744f, 0.0054049999453127384f), vec2<f32>(0.81267541646957397f, 0.17737489938735962f), vec2<f32>(0.81089460849761963f, 0.18592619895935059f), vec2<f32>(0.80203372240066528f, 0.18450069427490234f), vec2<f32>(0.78451091051101685f, 0.17923450469970703f), vec2<f32>(0.75236481428146362f, 0.17097190022468567f), vec2<f32>(0.70702672004699707f, 0.15113990008831024f), vec2<f32>(0.65327489376068115f, 0.11831910163164139f), vec2<f32>(0.62291878461837769f, 0.080542996525764465f), vec2<f32>(0.61463671922683716f, 0.051355399191379547f), vec2<f32>(0.61291992664337158f, 0.031513098627328873f), vec2<f32>(0.59584552049636841f, 0.018898999318480492f), vec2<f32>(0.5510483980178833f, 0.011001300066709518f), vec2<f32>(0.4772191047668457f, 0.0062648002058267593f), vec2<f32>(0.38401719927787781f, 0.0033825000282377005f), vec2<f32>(0.93769299983978271f, 0.067987002432346344f), vec2<f32>(0.93442130088806152f, 0.062844499945640564f), vec2<f32>(0.92932981252670288f, 0.062490198761224747f), vec2<f32>(0.91649138927459717f, 0.062854699790477753f), vec2<f32>(0.89388298988342285f, 0.061788100749254227f), vec2<f32>(0.85349130630493164f, 0.060242399573326111f), vec2<f32>(0.79553717374801636f, 0.054342899471521378f), vec2<f32>(0.72840338945388794f, 0.042959801852703094f), vec2<f32>(0.67323261499404907f, 0.029264500364661217f), vec2<f32>(0.63030177354812622f, 0.01836870051920414f), vec2<f32>(0.58399122953414917f, 0.010949400253593922f), vec2<f32>(0.5202292799949646f, 0.0063193999230861664f), vec2<f32>(0.43539279699325562f, 0.0035077000502496958f), vec2<f32>(0.33793559670448303f, 0.0019296000245958567f), vec2<f32>(0.99163192510604858f, 0.0048468997702002525f), vec2<f32>(0.99116522073745728f, 0.0079667996615171432f), vec2<f32>(0.98792862892150879f, 0.0080693000927567482f), vec2<f32>(0.98114508390426636f, 0.0078320000320672989f), vec2<f32>(0.96755552291870117f, 0.0086650997400283813f), vec2<f32>(0.94221091270446777f, 0.0096126003190875053f), vec2<f32>(0.89904522895812988f, 0.011190500110387802f), vec2<f32>(0.83300900459289551f, 0.011757499538362026f), vec2<f32>(0.75132989883422852f, 0.010313199833035469f), vec2<f32>(0.66817468404769897f, 0.0073938998393714428f), vec2<f32>(0.58449500799179077f, 0.0046966997906565666f), vec2<f32>(0.49239379167556763f, 0.0027479999698698521f), vec2<f32>(0.39069679379463196f, 0.0015397999668493867f), vec2<f32>(0.28739228844642639f, 0.00080069998512044549f), vec2<f32>(1.0003083944320679f, 0.001324899960309267f), vec2<f32>(1.0005995035171509f, -0.0010415000142529607f), vec2<f32>(0.99918842315673828f, -0.001095099956728518f), vec2<f32>(0.99662727117538452f, -0.00078689999645575881f), vec2<f32>(0.99067902565002441f, -0.00099460000637918711f), vec2<f32>(0.9789891242980957f, -0.00078649999340996146f), vec2<f32>(0.95506691932678223f, -0.00063089997274801135f), vec2<f32>(0.90853261947631836f, -4.8499998229090124e-05f), vec2<f32>(0.83005660772323608f, 0.00064739998197183013f), vec2<f32>(0.72199207544326782f, 0.0010636999504640698f), vec2<f32>(0.59814202785491943f, 0.00094429997261613607f), vec2<f32>(0.46943360567092896f, 0.00065719999838620424f), vec2<f32>(0.34491020441055298f, 0.00038939999649301171f), vec2<f32>(0.23603999614715576f, 0.00023839999630581588f), vec2<f32>(0.99982082843780518f, -0.0022625999990850687f), vec2<f32>(0.99921691417694092f, 0.00083259999519214034f), vec2<f32>(0.99951702356338501f, 0.00091000000247731805f), vec2<f32>(0.99938511848449707f, 0.00050560000818222761f), vec2<f32>(0.9986388087272644f, 0.00080109998816624284f), vec2<f32>(0.99591022729873657f, 0.00060789997223764658f), vec2<f32>(0.98590642213821411f, 0.00062870001420378685f), vec2<f32>(0.95896798372268677f, 0.00030819998937658966f), vec2<f32>(0.89731162786483765f, -5.1099999836878851e-05f), vec2<f32>(0.78470510244369507f, -0.00027940000290982425f), vec2<f32>(0.62571001052856445f, -0.00019700000120792538f), vec2<f32>(0.45251798629760742f, -0.00010209999891230837f), vec2<f32>(0.29973480105400085f, -3.3299998904112726e-05f), vec2<f32>(0.18639770150184631f, -3.4600001526996493e-05f), vec2<f32>(1.0049622058868408f, 0.0091308001428842545f), vec2<f32>(1.0013868808746338f, -0.0024170998949557543f), vec2<f32>(1.0036776065826416f, -0.0027135000564157963f), vec2<f32>(1.0048162937164307f, -0.0012006999459117651f), vec2<f32>(1.008644700050354f, -0.0023252000100910664f), vec2<f32>(1.0113898515701294f, -0.0016758999554440379f), vec2<f32>(1.0123437643051147f, -0.0019672000780701637f), vec2<f32>(0.99929207563400269f, -0.0011944000143557787f), vec2<f32>(0.95524948835372925f, -0.00035449999268166721f), vec2<f32>(0.85058838129043579f, 0.00027970000519417226f), vec2<f32>(0.6671786904335022f, 0.00011629999789875001f), vec2<f32>(0.44304949045181274f, 1.5300000086426735e-05f), vec2<f32>(0.25579911470413208f, -5.6400000175926834e-05f), vec2<f32>(0.14276920258998871f, 4.659999831346795e-05f) );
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
    var _S21 : u32 = VectorInputs_u32_0(&((*this_2)));
    return (bitcast<f32>((_S21)));
}

fn VectorInputs_f32x3_0( this_3 : ptr<function, VectorInputs_0>) -> vec3<f32>
{
    var x_0 : f32 = VectorInputs_f32_0(&((*this_3)));
    var y_0 : f32 = VectorInputs_f32_0(&((*this_3)));
    var z_0 : f32 = VectorInputs_f32_0(&((*this_3)));
    return vec3<f32>(x_0, y_0, z_0);
}

fn VectorInputs_f32x2_0( this_4 : ptr<function, VectorInputs_0>) -> vec2<f32>
{
    var x_1 : f32 = VectorInputs_f32_0(&((*this_4)));
    var y_1 : f32 = VectorInputs_f32_0(&((*this_4)));
    return vec2<f32>(x_1, y_1);
}

fn VectorInputs_f32x4_0( this_5 : ptr<function, VectorInputs_0>) -> vec4<f32>
{
    var xyz_0 : vec3<f32> = VectorInputs_f32x3_0(&((*this_5)));
    var w_0 : f32 = VectorInputs_f32_0(&((*this_5)));
    return vec4<f32>(xyz_0, w_0);
}

fn no_layers_0() -> SurfaceLayers_0
{
    var layers_8 : SurfaceLayers_0;
    layers_8.coat_0 = 0.0f;
    layers_8.coat_roughness_0 = 0.0f;
    var _S22 : vec3<f32> = vec3<f32>(0.0f);
    layers_8.coat_normal_0 = _S22;
    var _S23 : vec2<f32> = vec2<f32>(0.0f);
    layers_8.coat_energy_0 = _S23;
    layers_8.sheen_0 = _S22;
    layers_8.sheen_roughness_0 = 0.0f;
    layers_8.sheen_seen_0 = 0.0f;
    layers_8.anisotropy_0 = 0.0f;
    layers_8.stretch_0 = _S22;
    layers_8.stretch_alpha_0 = _S23;
    layers_8.transmission_0 = 0.0f;
    layers_8.through_alpha_0 = 0.0f;
    layers_8.thickness_0 = 0.0f;
    layers_8.dispersion_0 = 0.0f;
    layers_8.bend_0 = 1.0f;
    layers_8.absorption_0 = _S22;
    layers_8.through_0 = _S22;
    layers_8.film_0 = 0.0f;
    layers_8.film_ior_0 = 1.0f;
    layers_8.film_thickness_0 = 0.0f;
    layers_8.film_seen_0 = vec4<f32>(0.0f);
    return layers_8;
}

fn normalize_or_0( v_7 : vec3<f32>,  fallback_0 : vec3<f32>) -> vec3<f32>
{
    var _S24 : vec3<f32>;
    if(((dot(v_7, v_7)) > 1.00000000317107685e-30f))
    {
        _S24 = normalize(v_7);
    }
    else
    {
        _S24 = fallback_0;
    }
    return _S24;
}

fn material_layers_0( lobes_0 : vec4<f32>,  sheen_1 : vec4<f32>,  normal_1 : vec3<f32>,  tangent_0 : vec4<f32>,  front_face_0 : bool) -> SurfaceLayers_0
{
    var layers_9 : SurfaceLayers_0 = no_layers_0();
    layers_9.coat_0 = lobes_0.x;
    layers_9.coat_roughness_0 = max(lobes_0.y, 0.045000001788139343f);
    var _S25 : vec3<f32>;
    if(front_face_0)
    {
        _S25 = normal_1;
    }
    else
    {
        _S25 = - normal_1;
    }
    layers_9.coat_normal_0 = _S25;
    layers_9.sheen_0 = sheen_1.xyz;
    layers_9.sheen_roughness_0 = max(sheen_1.w, 0.070000000298023224f);
    layers_9.anisotropy_0 = lobes_0.z;
    var _S26 : vec3<f32> = tangent_0.xyz;
    var t_0 : vec3<f32> = normalize_or_0(_S26 - normal_1 * vec3<f32>(dot(normal_1, _S26)), vec3<f32>(0.0f));
    var _S27 : f32 = lobes_0.w;
    layers_9.stretch_0 = vec3<f32>(cos(_S27)) * t_0 + vec3<f32>((sin(_S27) * tangent_0.w)) * cross(normal_1, t_0);
    return layers_9;
}

fn ggx_energy_coordinates_0( n_dot_v_1 : f32,  roughness_11 : f32) -> vec2<f32>
{
    var low_0 : vec2<f32> = vec2<f32>(pow(9.9999997473787516e-05f, 0.3333333432674408f), sqrt(0.045000001788139343f));
    return (vec2<f32>(pow(clamp(n_dot_v_1, 9.9999997473787516e-05f, 1.0f), 0.3333333432674408f), sqrt(clamp(roughness_11, 0.045000001788139343f, 1.0f))) - low_0) / (vec2<f32>(1.0f) - low_0);
}

fn ggx_energy_weights_0( f_0 : f32) -> vec4<f32>
{
    var g_0 : f32 = 1.0f - f_0;
    return vec4<f32>(g_0 * g_0 * g_0, 4.0f - 6.0f * f_0 * f_0 + 3.0f * f_0 * f_0 * f_0, 4.0f - 6.0f * g_0 * g_0 + 3.0f * g_0 * g_0 * g_0, f_0 * f_0 * f_0) / vec4<f32>(6.0f);
}

fn ggx_energy_fit_0( t_1 : vec2<f32>) -> vec2<f32>
{
    var x_2 : vec2<f32> = t_1 * vec2<f32>(11.0f) + vec2<f32>(1.0f);
    var cell_1 : vec2<f32> = clamp(floor(x_2), vec2<f32>(1.0f), vec2<f32>(11.0f));
    var _S28 : f32 = cell_1.x;
    var _S29 : vec4<f32> = ggx_energy_weights_0(x_2.x - _S28);
    var _S30 : f32 = cell_1.y;
    var _S31 : vec4<f32> = ggx_energy_weights_0(x_2.y - _S30);
    var _S32 : i32 = i32(_S28 - 1.0f) * i32(14) + i32(_S30 - 1.0f);
    var _S33 : vec2<f32> = vec2<f32>(0.0f);
    var i_0 : i32 = i32(0);
    var e_0 : vec2<f32> = _S33;
    loop
    {
        if((i_0 < i32(4)))
        {
        }
        else
        {
            break;
        }
        var j_0 : i32 = i32(0);
        var row_0 : vec2<f32> = _S33;
        loop
        {
            if((j_0 < i32(4)))
            {
            }
            else
            {
                break;
            }
            var row_1 : vec2<f32> = row_0 + GGX_ENERGY_COEFFICIENTS_0[_S32 + i_0 * i32(14) + j_0] * vec2<f32>(_S31[j_0]);
            j_0 = j_0 + i32(1);
            row_0 = row_1;
        }
        var e_1 : vec2<f32> = e_0 + row_0 * vec2<f32>(_S29[i_0]);
        i_0 = i_0 + i32(1);
        e_0 = e_1;
    }
    return e_0;
}

fn ggx_energy_0( n_dot_v_2 : f32,  roughness_12 : f32) -> vec2<f32>
{
    return ggx_energy_fit_0(ggx_energy_coordinates_0(n_dot_v_2, roughness_12));
}

fn coat_toward_0( layers_10 : ptr<function, SurfaceLayers_0>,  n_10 : vec3<f32>,  v_8 : vec3<f32>)
{
    if((((*layers_10).coat_0) <= 0.0f))
    {
        return;
    }
    if(((dot((*layers_10).coat_normal_0, v_8)) < 9.9999997473787516e-05f))
    {
        (*layers_10).coat_normal_0 = n_10;
    }
    (*layers_10).coat_energy_0 = ggx_energy_0(dot((*layers_10).coat_normal_0, v_8), (*layers_10).coat_roughness_0);
    return;
}

fn sheen_energy_0( n_dot_v_3 : f32,  roughness_13 : f32) -> f32
{
    var u_0 : f32 = 2.0f * sqrt(clamp(n_dot_v_3, 9.9999997473787516e-05f, 1.0f)) - 1.0f;
    var _S34 : vec4<f32> = vec4<f32>((2.7000000476837158f * sqrt(clamp(roughness_13, 0.070000000298023224f, 1.0f)) - 1.7000000476837158f));
    var _S35 : f32 = u_0 * u_0;
    return exp(dot(((((vec4<f32>(0.62050002813339233f, 1.2259500026702881f, 0.1979299932718277f, -0.2125999927520752f) * _S34 + vec4<f32>(-1.1440900564193726f, -2.0266199111938477f, -1.0843700170516968f, -0.11653999984264374f)) * _S34 + vec4<f32>(0.33842000365257263f, 1.5206600427627563f, 1.5649000406265259f, 0.45194000005722046f)) * _S34 + vec4<f32>(0.027739999815821648f, -1.8876199722290039f, -1.3797199726104736f, -0.24627000093460083f)) * _S34 + vec4<f32>(0.67765998840332031f, 2.0054600238800049f, 1.4270700216293335f, 0.49434998631477356f)) * _S34 + vec4<f32>(-1.1346999406814575f, -1.7041300535202026f, -0.94463998079299927f, -0.4380899965763092f), vec4<f32>(1.0f, u_0, _S35, _S35 * u_0)));
}

fn glass_toward_0( layers_11 : ptr<function, SurfaceLayers_0>,  n_11 : vec3<f32>,  v_9 : vec3<f32>)
{
    var _S36 : f32 = max(dot(n_11, v_9), 9.9999997473787516e-05f);
    var eta_0 : f32 = 1.0f / (*layers_11).bend_0;
    var _S37 : f32 = eta_0 * eta_0;
    var beyond_0 : f32 = 1.0f - _S37 + _S37 * _S36 * _S36;
    var _S38 : vec3<f32>;
    if((beyond_0 > 0.0f))
    {
        _S38 = normalize(v_9 * vec3<f32>(eta_0) + n_11 * vec3<f32>((sqrt(beyond_0) - eta_0 * _S36)));
    }
    else
    {
        _S38 = vec3<f32>(0.0f);
    }
    (*layers_11).through_0 = _S38;
    return;
}

fn stretched_alpha_0( roughness_14 : f32,  strength_1 : f32) -> vec2<f32>
{
    var _S39 : f32 = max(roughness_14, 0.045000001788139343f);
    var across_2 : f32 = _S39 * _S39;
    return vec2<f32>(mix(across_2, 1.0f, strength_1 * strength_1), across_2);
}

fn stretched_frame_0( n_12 : vec3<f32>,  stretch_2 : vec3<f32>,  direction_0 : vec3<f32>) -> vec3<f32>
{
    return vec3<f32>(dot(direction_0, stretch_2), dot(direction_0, cross(n_12, stretch_2)), dot(direction_0, n_12));
}

fn sample_ggx_visible_normal_0( v_10 : vec3<f32>,  alpha_0 : f32,  u_1 : vec2<f32>) -> vec3<f32>
{
    var vh_0 : vec3<f32> = normalize(vec3<f32>(alpha_0 * v_10.x, alpha_0 * v_10.y, v_10.z));
    var _S40 : f32 = vh_0.x;
    var _S41 : f32 = vh_0.y;
    var length_squared_0 : f32 = _S40 * _S40 + _S41 * _S41;
    var t1_0 : vec3<f32>;
    if((length_squared_0 > 0.0f))
    {
        t1_0 = vec3<f32>(- _S41, _S40, 0.0f) / vec3<f32>(sqrt(length_squared_0));
    }
    else
    {
        t1_0 = vec3<f32>(1.0f, 0.0f, 0.0f);
    }
    var r_2 : f32 = sqrt(u_1.x);
    var phi_0 : f32 = 6.2831854820251465f * u_1.y;
    var p1_0 : f32 = r_2 * cos(phi_0);
    var s_1 : f32 = 0.5f * (1.0f + vh_0.z);
    var _S42 : f32 = 1.0f - p1_0 * p1_0;
    var p2_0 : f32 = (1.0f - s_1) * sqrt(max(_S42, 0.0f)) + s_1 * (r_2 * sin(phi_0));
    var nh_0 : vec3<f32> = vec3<f32>(p1_0) * t1_0 + vec3<f32>(p2_0) * cross(vh_0, t1_0) + vec3<f32>(sqrt(max(_S42 - p2_0 * p2_0, 0.0f))) * vh_0;
    return normalize(vec3<f32>(alpha_0 * nh_0.x, alpha_0 * nh_0.y, max(nh_0.z, 9.99999997475242708e-07f)));
}

fn stretched_normal_0( v_11 : vec3<f32>,  alpha_1 : vec2<f32>,  u_2 : vec2<f32>) -> vec3<f32>
{
    var h_0 : vec3<f32> = sample_ggx_visible_normal_0(normalize(vec3<f32>(alpha_1 * v_11.xy, v_11.z)), 1.0f, u_2);
    return normalize(vec3<f32>(alpha_1 * h_0.xy, h_0.z));
}

fn stretched_roughness_0( direction_1 : vec3<f32>,  alpha_2 : vec2<f32>) -> f32
{
    var _S43 : vec2<f32> = direction_1.xy;
    var squares_0 : vec2<f32> = _S43 * _S43;
    var aside_1 : f32 = squares_0.x + squares_0.y;
    var wide_0 : f32;
    if((aside_1 > 9.999999960041972e-13f))
    {
        wide_0 = dot(alpha_2 * alpha_2, squares_0) / aside_1;
    }
    else
    {
        wide_0 = alpha_2.x * alpha_2.y;
    }
    return sqrt(sqrt(wide_0));
}

fn smith_k_sampled_0( roughness_15 : f32) -> f32
{
    var _S44 : f32 = max(roughness_15, 0.045000001788139343f);
    return _S44 * _S44 / 2.0f;
}

fn smith_k_analytic_0( roughness_16 : f32) -> f32
{
    var r_3 : f32 = max(roughness_16, 0.045000001788139343f) + 1.0f;
    return r_3 * r_3 / 8.0f;
}

fn stretched_masking_0( direction_2 : vec3<f32>,  alpha_3 : vec2<f32>,  sampled_0 : bool) -> f32
{
    var roughness_17 : f32 = stretched_roughness_0(direction_2, alpha_3);
    var k_0 : f32;
    if(sampled_0)
    {
        k_0 = smith_k_sampled_0(roughness_17);
    }
    else
    {
        k_0 = smith_k_analytic_0(roughness_17);
    }
    var _S45 : f32 = max(direction_2.z, 9.9999997473787516e-05f);
    return _S45 / (_S45 * (1.0f - k_0) + k_0);
}

fn stretched_energy_0( v_12 : vec3<f32>,  alpha_4 : vec2<f32>) -> vec2<f32>
{
    var view_0 : vec3<f32> = vec3<f32>(v_12.xy, max(v_12.z, 9.9999997473787516e-05f));
    var _S46 : vec2<f32> = vec2<f32>(0.0f);
    var i_1 : u32 = u32(0);
    var kept_1 : vec2<f32> = _S46;
    loop
    {
        if((i_1 < u32(32)))
        {
        }
        else
        {
            break;
        }
        var _S47 : f32 = f32(i_1);
        var h_1 : vec3<f32> = stretched_normal_0(view_0, alpha_4, vec2<f32>((_S47 + 0.5f) / 32.0f, fract(_S47 * 0.6180340051651001f + 0.90625f)));
        var v_dot_h_0 : f32 = dot(view_0, h_1);
        var l_0 : vec3<f32> = vec3<f32>((2.0f * v_dot_h_0)) * h_1 - view_0;
        if(((l_0.z) <= 0.0f))
        {
            i_1 = i_1 + u32(1);
            continue;
        }
        var grazing_0 : f32 = pow(clamp(1.0f - v_dot_h_0, 0.0f, 1.0f), 5.0f);
        kept_1 = kept_1 + vec2<f32>(stretched_masking_0(l_0, alpha_4, true)) * vec2<f32>(1.0f - grazing_0, grazing_0);
        i_1 = i_1 + u32(1);
    }
    var aside_2 : vec2<f32> = alpha_4 * view_0.xy;
    var _S48 : f32 = view_0.z;
    return kept_1 * vec2<f32>((stretched_masking_0(view_0, alpha_4, true) / (2.0f * _S48 / (_S48 + sqrt(dot(aside_2, aside_2) + _S48 * _S48)) * 32.0f)));
}

fn layers_toward_0( layers_12 : ptr<function, SurfaceLayers_0>,  n_13 : vec3<f32>,  v_13 : vec3<f32>,  roughness_18 : f32) -> vec2<f32>
{
    coat_toward_0(&((*layers_12)), n_13, v_13);
    if(has_sheen_0((*layers_12)))
    {
        (*layers_12).sheen_seen_0 = sheen_energy_0(dot(n_13, v_13), (*layers_12).sheen_roughness_0);
    }
    if((((*layers_12).transmission_0) > 0.0f))
    {
        glass_toward_0(&((*layers_12)), n_13, v_13);
    }
    if((((*layers_12).anisotropy_0) > 0.0f))
    {
        var stretch_3 : vec3<f32> = (*layers_12).stretch_0 - n_13 * vec3<f32>(dot(n_13, (*layers_12).stretch_0));
        if(((dot(stretch_3, stretch_3)) < 9.9999997473787516e-05f))
        {
            (*layers_12).anisotropy_0 = 0.0f;
        }
        else
        {
            var _S49 : vec3<f32> = normalize(stretch_3);
            (*layers_12).stretch_0 = _S49;
            var _S50 : vec2<f32> = stretched_alpha_0(roughness_18, (*layers_12).anisotropy_0);
            (*layers_12).stretch_alpha_0 = _S50;
            return stretched_energy_0(stretched_frame_0(n_13, _S49, v_13), _S50);
        }
    }
    return ggx_energy_0(dot(n_13, v_13), roughness_18);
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

fn VectorOutputs_put_0( this_6 : ptr<function, VectorOutputs_0>,  word_1 : u32)
{
    vectorOutputs_0[(*this_6).at_2] = word_1;
    (*this_6).at_2 = (*this_6).at_2 + u32(1);
    return;
}

fn VectorOutputs_put_1( this_7 : ptr<function, VectorOutputs_0>,  value_0 : f32)
{
    VectorOutputs_put_0(&((*this_7)), (bitcast<u32>((value_0))));
    return;
}

fn VectorOutputs_put_2( this_8 : ptr<function, VectorOutputs_0>,  value_1 : vec3<f32>)
{
    VectorOutputs_put_1(&((*this_8)), value_1.x);
    VectorOutputs_put_1(&((*this_8)), value_1.y);
    VectorOutputs_put_1(&((*this_8)), value_1.z);
    return;
}

fn analytic_ambient_0( n_14 : vec3<f32>,  v_14 : vec3<f32>,  albedo_5 : vec3<f32>,  metallic_5 : f32,  roughness_19 : f32,  reflectance_7 : vec4<f32>,  energy_8 : vec2<f32>) -> vec3<f32>
{
    var irradiance_5 : vec3<f32> = hemisphere_irradiance_0(n_14);
    return ambient_split_sum_0(irradiance_5, mix(sky_gradient_0(reflect(- v_14, n_14)), irradiance_5, vec3<f32>((roughness_19 * roughness_19))), albedo_5, metallic_5, reflectance_7, energy_8);
}

fn VectorOutputs_put_3( this_9 : ptr<function, VectorOutputs_0>,  value_2 : vec2<f32>)
{
    VectorOutputs_put_1(&((*this_9)), value_2.x);
    VectorOutputs_put_1(&((*this_9)), value_2.y);
    return;
}

fn bent_normal_0( n_15 : vec3<f32>,  way_0 : vec3<f32>) -> vec3<f32>
{
    var left_0 : vec3<f32> = n_15 * vec3<f32>(0.66666668653488159f) - way_0;
    return normalize(left_0 + n_15 * vec3<f32>(max(0.05000000074505806f - dot(left_0, n_15), 0.0f)));
}

@compute
@workgroup_size(1, 1, 1)
fn ambient_test_main(@builtin(global_invocation_id) tid_0 : vec3<u32>)
{
    var _S51 : u32 = tid_0.x;
    var inputs_1 : VectorInputs_0 = vector_inputs_0(_S51);
    var n_16 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var v_15 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var albedo_6 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var metallic_6 : f32 = VectorInputs_f32_0(&(inputs_1));
    var roughness_20 : f32 = VectorInputs_f32_0(&(inputs_1));
    var f0_0 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var _S52 : f32 = VectorInputs_f32_0(&(inputs_1));
    var reflectance_8 : vec4<f32> = vec4<f32>(f0_0, _S52);
    var energy_9 : vec2<f32> = VectorInputs_f32x2_0(&(inputs_1));
    var irradiance_6 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var reflection_4 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var _S53 : u32 = VectorInputs_u32_0(&(inputs_1));
    var baked_6 : bool = _S53 != u32(0);
    var sky_yaw_6 : f32 = VectorInputs_f32_0(&(inputs_1));
    var ground_8 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var seen_5 : SkySeen_0;
    var _S54 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    seen_5.diffuse_0 = _S54;
    var _S55 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    seen_5.mirror_0 = _S55;
    var volume_4 : SlopedVolume_0;
    var _S56 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_1));
    volume_4.base_0 = _S56;
    var lobes_1 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_1));
    var sheen_2 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_1));
    var vertex_normal_0 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var tangent_1 : vec4<f32> = VectorInputs_f32x4_0(&(inputs_1));
    var way_1 : vec3<f32> = VectorInputs_f32x3_0(&(inputs_1));
    var grid_4 : SkyVisibilityGrid_0;
    grid_4.across_0 = vec4<f32>(0.10000000149011612f, 0.0f, 0.0f, 0.5f);
    grid_4.up_0 = vec4<f32>(0.0f, 0.10000000149011612f, 0.0f, 0.5f);
    grid_4.along_0 = vec4<f32>(0.0f, 0.0f, 0.10000000149011612f, 0.5f);
    grid_4.extent_cell_0 = vec4<f32>(10.0f, 10.0f, 10.0f, 0.5f);
    var layers_13 : SurfaceLayers_0 = material_layers_0(lobes_1, sheen_2, vertex_normal_0, tangent_1, true);
    var toward_1 : vec2<f32> = layers_toward_0(&(layers_13), n_16, v_15, roughness_20);
    var outputs_1 : VectorOutputs_0 = vector_outputs_0(_S51);
    VectorOutputs_put_2(&(outputs_1), ambient_split_sum_0(irradiance_6, reflection_4, albedo_6, metallic_6, reflectance_8, energy_9));
    VectorOutputs_put_2(&(outputs_1), analytic_ambient_0(n_16, v_15, albedo_6, metallic_6, roughness_20, reflectance_8, energy_9));
    VectorOutputs_put_2(&(outputs_1), sky_ambient_1(baked_6, sky_yaw_6, ground_8, n_16, v_15, albedo_6, metallic_6, roughness_20, reflectance_8, energy_9));
    VectorOutputs_put_2(&(outputs_1), sky_ambient_0(baked_6, sky_yaw_6, ground_8, n_16, v_15, albedo_6, metallic_6, roughness_20, reflectance_8, energy_9, seen_5));
    VectorOutputs_put_1(&(outputs_1), share_below_horizon_0(n_16.y, roughness_20));
    var _S57 : SkyLight_0 = sky_light_0(baked_6, sky_yaw_6, ground_8, n_16, normalize(vec3<f32>(v_15.z, v_15.y, v_15.x)), dot(n_16, v_15), roughness_20, energy_9, seen_5);
    VectorOutputs_put_2(&(outputs_1), _S57.irradiance_0);
    VectorOutputs_put_2(&(outputs_1), _S57.reflection_0);
    VectorOutputs_put_3(&(outputs_1), _S57.energy_0);
    const _S58 : vec3<f32> = vec3<f32>(1.0f, 0.5f, -2.0f);
    VectorOutputs_put_2(&(outputs_1), layered_ambient_1(baked_6, sky_yaw_6, ground_8, volume_4, grid_4, _S58, n_16, v_15, albedo_6, metallic_6, roughness_20, reflectance_8, toward_1, layers_13));
    var bent_2 : vec3<f32> = bent_normal_0(n_16, way_1);
    VectorOutputs_put_2(&(outputs_1), bent_2);
    VectorOutputs_put_2(&(outputs_1), layered_ambient_0(baked_6, sky_yaw_6, ground_8, volume_4, grid_4, _S58, n_16, v_15, albedo_6, metallic_6, roughness_20, reflectance_8, toward_1, layers_13, bent_2));
    var _S59 : SkyLight_0 = surface_sky_0(baked_6, sky_yaw_6, ground_8, volume_4, grid_4, _S58, n_16, v_15, roughness_20, toward_1, layers_13, bent_2);
    VectorOutputs_put_2(&(outputs_1), _S59.irradiance_0);
    VectorOutputs_put_2(&(outputs_1), _S59.reflection_0);
    VectorOutputs_put_3(&(outputs_1), _S59.energy_0);
    return;
}

