struct _MatrixStorage_float4x4_ColMajorstd140_0
{
    @align(16) data_0 : array<vec4<f32>, i32(4)>,
};

struct FogParams_std140_0
{
    @align(16) air_0 : vec4<f32>,
    @align(16) sky_0 : vec4<f32>,
    @align(16) eye_0 : vec4<f32>,
    @align(16) axis_0 : vec4<f32>,
    @align(16) corner_0 : vec4<f32>,
    @align(16) across_0 : vec4<f32>,
    @align(16) down_0 : vec4<f32>,
    @align(16) to_sun_0 : vec4<f32>,
    @align(16) sun_0 : vec4<f32>,
    @align(16) far_takes_0 : vec4<f32>,
    @align(16) far_molecules_0 : vec4<f32>,
    @align(16) far_haze_0 : vec4<f32>,
    @align(16) far_glow_0 : vec4<f32>,
};

struct SkyUniforms_std140_0
{
    @align(16) inv_view_proj_0 : _MatrixStorage_float4x4_ColMajorstd140_0,
    @align(16) light_dir_intensity_0 : vec4<f32>,
    @align(16) mode_0 : vec4<f32>,
    @align(16) sun_disk_0 : vec4<f32>,
    @align(16) fog_0 : FogParams_std140_0,
};

@binding(0) @group(0) var<uniform> sky_1 : SkyUniforms_std140_0;
@binding(1) @group(0) var skyboxTex_0 : texture_cube<f32>;

@binding(2) @group(0) var skyboxSampler_0 : sampler;

@binding(3) @group(0) var skyView_0 : texture_2d<f32>;

@binding(4) @group(0) var skyFogVolume_0 : texture_3d<f32>;

fn over_horizon_0( dir_0 : vec3<f32>) -> f32
{
    return atan2(dir_0.y, length(dir_0.xz)) + 0.012538833543658257f;
}

fn sky_view_place_0( dir_1 : vec3<f32>,  sun_1 : vec3<f32>) -> vec2<f32>
{
    var _S1 : vec2<f32> = dir_1.xz;
    var _S2 : vec2<f32> = sun_1.xz;
    var column_0 : f32 = min(0.5f * length(_S1 / vec2<f32>(max(length(_S1), 9.99999997475242708e-07f)) - _S2 / vec2<f32>(max(length(_S2), 9.99999997475242708e-07f))), 1.0f) * 63.0f;
    var over_0 : f32 = over_horizon_0(dir_1);
    if((over_0 < 0.0f))
    {
        return vec2<f32>(column_0, 47.0f - 47.0f * sqrt(min(- over_0 / 1.5582575798034668f, 1.0f)));
    }
    return vec2<f32>(column_0, 48.0f + 47.0f * sqrt(min(over_0 / 1.5833351612091064f, 1.0f)));
}

fn SkyViewTexture_texel_0( at_0 : vec2<i32>) -> vec3<f32>
{
    var _S3 : vec3<i32> = vec3<i32>(at_0, i32(0));
    return (textureLoad((skyView_0), ((_S3)).xy, ((_S3)).z)).xyz;
}

fn sky_view_radiance_0( dir_2 : vec3<f32>,  sun_2 : vec3<f32>) -> vec3<f32>
{
    var place_0 : vec2<f32> = sky_view_place_0(dir_2, sun_2);
    var last_row_0 : i32;
    if(((place_0.y) < 48.0f))
    {
        last_row_0 = i32(46);
    }
    else
    {
        last_row_0 = i32(94);
    }
    var _S4 : vec2<i32> = min(vec2<i32>(place_0), vec2<i32>(i32(62), last_row_0));
    var blend_0 : vec2<f32> = place_0 - vec2<f32>(_S4);
    var _S5 : vec3<f32> = vec3<f32>(blend_0.x);
    return mix(mix(SkyViewTexture_texel_0(_S4), SkyViewTexture_texel_0(_S4 + vec2<i32>(i32(1), i32(0))), _S5), mix(SkyViewTexture_texel_0(_S4 + vec2<i32>(i32(0), i32(1))), SkyViewTexture_texel_0(_S4 + vec2<i32>(i32(1), i32(1))), _S5), vec3<f32>(blend_0.y));
}

struct Fog_0
{
     density_0 : f32,
     eye_height_0 : f32,
     inverse_height_0 : f32,
     reach_0 : f32,
     sky_2 : vec3<f32>,
     anisotropy_0 : f32,
     eye_1 : vec3<f32>,
     shade_0 : f32,
     axis_1 : vec3<f32>,
     corner_1 : vec3<f32>,
     across_1 : vec4<f32>,
     down_1 : vec4<f32>,
     to_sun_1 : vec3<f32>,
     sun_3 : vec3<f32>,
     far_takes_1 : vec3<f32>,
     far_molecules_1 : vec3<f32>,
     far_haze_1 : vec3<f32>,
     far_glow_1 : vec3<f32>,
};

fn fog_air_0( height_0 : f32) -> f32
{
    return exp(- max(height_0, 0.0f));
}

fn fog_air_below_0( height_1 : f32) -> f32
{
    return min(height_1, 0.0f) - fog_air_0(height_1);
}

fn fog_optical_depth_0( fog_1 : Fog_0,  rise_0 : f32,  distance_0 : f32) -> f32
{
    var climb_0 : f32 = rise_0 * distance_0 * fog_1.inverse_height_0;
    var mean_0 : f32;
    if(((abs(climb_0)) < 0.0099999997764825821f))
    {
        mean_0 = fog_air_0(fog_1.eye_height_0 + 0.5f * climb_0);
    }
    else
    {
        mean_0 = (fog_air_below_0(fog_1.eye_height_0 + climb_0) - fog_air_below_0(fog_1.eye_height_0)) / climb_0;
    }
    return fog_1.density_0 * distance_0 * mean_0;
}

fn fog_place_0( fog_2 : Fog_0,  position_0 : vec3<f32>) -> vec3<f32>
{
    var way_0 : vec3<f32> = position_0 - fog_2.eye_1;
    var depth_0 : f32 = dot(way_0, fog_2.axis_1);
    var aside_0 : vec3<f32> = way_0 / vec3<f32>(depth_0) - fog_2.corner_1;
    return vec3<f32>(dot(aside_0, fog_2.across_1.xyz) * fog_2.across_1.w, dot(aside_0, fog_2.down_1.xyz) * fog_2.down_1.w, log(1.0f + (exp(3.0f) - 1.0f) * saturate(depth_0 / max(fog_2.reach_0, 9.99999997475242708e-07f))) / 3.0f * 0.9921875f);
}

fn SkyFogVolume_sunlit_0( place_1 : vec3<f32>) -> f32
{
    return (textureSampleLevel((skyFogVolume_0), (skyboxSampler_0), (place_1), (0.0f))).x;
}

fn phase_HG_0( cosTheta_0 : f32,  g_0 : f32) -> f32
{
    var _S6 : f32 = g_0 * g_0;
    var denom_0 : f32 = 1.0f + _S6 - 2.0f * g_0 * cosTheta_0;
    return 0.07957746833562851f * ((1.0f - _S6) / (denom_0 * sqrt(denom_0)));
}

fn fog_glow_0( fog_3 : Fog_0,  dir_3 : vec3<f32>) -> vec3<f32>
{
    return fog_3.sun_3 * vec3<f32>(phase_HG_0(dot(dir_3, fog_3.to_sun_1), fog_3.anisotropy_0));
}

fn hdr_safe_0( radiance_0 : vec3<f32>) -> vec3<f32>
{
    var _S7 : vec3<f32> = vec3<f32>(0.0f);
    return clamp(select(radiance_0, _S7, ((((bitcast<vec3<u32>>((radiance_0))) & (vec3<u32>(u32(2147483647))))) > vec3<u32>(u32(2139095040)))), _S7, vec3<f32>(65000.0f));
}

fn fogged_0( fog_4 : Fog_0,  color_0 : vec3<f32>,  position_1 : vec3<f32>) -> vec3<f32>
{
    if(((fog_4.density_0) <= 0.0f))
    {
        return color_0;
    }
    var way_1 : vec3<f32> = position_1 - fog_4.eye_1;
    var distance_1 : f32 = length(way_1);
    var dir_4 : vec3<f32> = way_1 / vec3<f32>(distance_1);
    var _S8 : f32 = dir_4.y;
    var left_0 : f32 = exp(- fog_optical_depth_0(fog_4, _S8, distance_1));
    var sunlit_0 : f32;
    var left_within_0 : f32;
    if(((fog_4.reach_0) > 0.0f))
    {
        var _S9 : f32 = exp(- fog_optical_depth_0(fog_4, _S8, distance_1 * min(fog_4.reach_0 / dot(way_1, fog_4.axis_1), 1.0f)));
        sunlit_0 = SkyFogVolume_sunlit_0(fog_place_0(fog_4, position_1));
        left_within_0 = _S9;
    }
    else
    {
        sunlit_0 = 1.0f;
        left_within_0 = 1.0f;
    }
    return hdr_safe_0(color_0 * vec3<f32>(left_0) + fog_4.sky_2 * vec3<f32>((1.0f - left_0)) + fog_glow_0(fog_4, dir_4) * vec3<f32>((sunlit_0 * (1.0f - left_within_0) + left_within_0 - left_0)));
}

fn sky_view_sun_0( dir_5 : vec3<f32>,  sun_4 : vec3<f32>,  light_0 : vec3<f32>,  tan_radius_0 : f32) -> vec3<f32>
{
    var along_0 : f32 = dot(dir_5, sun_4);
    var _S10 : bool;
    if((tan_radius_0 <= 0.0f))
    {
        _S10 = true;
    }
    else
    {
        _S10 = (along_0 <= 0.0f);
    }
    if(_S10)
    {
        _S10 = true;
    }
    else
    {
        _S10 = ((over_horizon_0(dir_5)) < 0.0f);
    }
    if(_S10)
    {
        return vec3<f32>(0.0f);
    }
    return light_0 * vec3<f32>((10.0f * (1.0f - smoothstep(0.89999997615814209f, 1.1000000238418579f, length(cross(dir_5, sun_4)) / (along_0 * tan_radius_0)))));
}

fn computed_sky_0( dir_6 : vec3<f32>,  sun_5 : vec3<f32>,  light_1 : vec3<f32>,  tan_radius_1 : f32) -> vec3<f32>
{
    return sky_view_radiance_0(dir_6, sun_5) + sky_view_sun_0(dir_6, sun_5, light_1, tan_radius_1);
}

struct SkyVsOut_0
{
    @builtin(position) svPosition_0 : vec4<f32>,
    @location(0) ndc_0 : vec2<f32>,
};

fn sky_vs_0( vid_0 : u32) -> SkyVsOut_0
{
    var x_0 : f32 = f32(vid_0 / u32(2)) * 4.0f - 1.0f;
    var y_0 : f32 = f32(vid_0 % u32(2)) * 4.0f - 1.0f;
    var o_0 : SkyVsOut_0;
    o_0.svPosition_0 = vec4<f32>(x_0, y_0, 0.0f, 1.0f);
    o_0.ndc_0 = vec2<f32>(x_0, y_0);
    return o_0;
}

@vertex
fn vs_main(@builtin(vertex_index) vid_1 : u32) -> SkyVsOut_0
{
    return sky_vs_0(vid_1);
}

@vertex
fn vs_vulkan_main(@builtin(vertex_index) vid_2 : u32) -> SkyVsOut_0
{
    return sky_vs_0(vid_2);
}

struct CameraRay_0
{
     origin_0 : vec3<f32>,
     direction_0 : vec3<f32>,
     length_0 : f32,
};

fn camera_ray_0( clip_to_world_0 : mat4x4<f32>,  ndc_1 : vec2<f32>) -> CameraRay_0
{
    var near_0 : vec4<f32> = (((vec4<f32>(ndc_1, 1.0f, 1.0f)) * (clip_to_world_0)));
    var far_0 : vec4<f32> = (((vec4<f32>(ndc_1, 0.0f, 1.0f)) * (clip_to_world_0)));
    var ray_0 : CameraRay_0;
    var _S11 : vec3<f32> = near_0.xyz / vec3<f32>(near_0.w);
    ray_0.origin_0 = _S11;
    var span_0 : vec3<f32> = far_0.xyz / vec3<f32>(far_0.w) - _S11;
    ray_0.direction_0 = normalize(span_0);
    ray_0.length_0 = length(span_0);
    return ray_0;
}

fn sky_is_computed_0( mode_1 : f32) -> bool
{
    return (mode_1 > 2.5f);
}

fn turn_about_up_0( dir_7 : vec3<f32>,  yaw_0 : f32) -> vec3<f32>
{
    var c_0 : f32 = cos(yaw_0);
    var s_0 : f32 = sin(yaw_0);
    var _S12 : f32 = dir_7.x;
    var _S13 : f32 = dir_7.z;
    return vec3<f32>(c_0 * _S12 + s_0 * _S13, dir_7.y, c_0 * _S13 - s_0 * _S12);
}

fn sky_image_0( dir_8 : vec3<f32>) -> vec3<f32>
{
    if(!sky_is_computed_0(sky_1.mode_0.x))
    {
        return (textureSampleLevel((skyboxTex_0), (skyboxSampler_0), (turn_about_up_0(dir_8, sky_1.mode_0.y)), (0.0f))).xyz;
    }
    return computed_sky_0(dir_8, normalize(sky_1.light_dir_intensity_0.xyz), sky_1.sun_disk_0.xyz, sky_1.sun_disk_0.w);
}

fn aces_tonemap_inverse_0( display_0 : vec3<f32>) -> vec3<f32>
{
    var y_1 : vec3<f32> = clamp(display_0, vec3<f32>(0.0f), vec3<f32>(1.0f));
    var qa_0 : vec3<f32> = vec3<f32>(2.5099999904632568f) - vec3<f32>(2.4300000667572021f) * y_1;
    var qb_0 : vec3<f32> = vec3<f32>(0.029999999329447746f) - vec3<f32>(0.5899999737739563f) * y_1;
    return (- qb_0 + sqrt(qb_0 * qb_0 + vec3<f32>(4.0f) * qa_0 * vec3<f32>(0.14000000059604645f) * y_1)) / (vec3<f32>(2.0f) * qa_0);
}

fn sky_gradient_0( dir_9 : vec3<f32>) -> vec3<f32>
{
    var _S14 : f32 = dir_9.y;
    if((_S14 >= 0.0f))
    {
        return mix(vec3<f32>(0.55000001192092896f, 0.62000000476837158f, 0.72000002861022949f), vec3<f32>(0.090000003576278687f, 0.15999999642372131f, 0.34999999403953552f), vec3<f32>(pow(clamp(_S14, 0.0f, 1.0f), 0.69999998807907104f)));
    }
    else
    {
        return mix(vec3<f32>(0.55000001192092896f, 0.62000000476837158f, 0.72000002861022949f), vec3<f32>(0.18000000715255737f, 0.15999999642372131f, 0.15000000596046448f), vec3<f32>(clamp(- _S14 * 3.0f, 0.0f, 1.0f)));
    }
}

fn sun_disk_1( dir_10 : vec3<f32>,  lightDir_0 : vec3<f32>,  intensity_0 : f32) -> vec3<f32>
{
    var _S15 : f32 = max(dot(dir_10, normalize(lightDir_0)), 0.0f);
    return vec3<f32>(1.0f, 0.94999998807907104f, 0.85000002384185791f) * vec3<f32>((pow(_S15, 1200.0f) * 24.0f + pow(_S15, 48.0f) * 0.5f)) * vec3<f32>((intensity_0 * 0.40000000596046448f));
}

fn drawn_sky_0( mode_2 : f32,  image_0 : vec3<f32>,  dir_11 : vec3<f32>,  light_dir_0 : vec3<f32>,  sun_intensity_0 : f32) -> vec3<f32>
{
    if(sky_is_computed_0(mode_2))
    {
        return hdr_safe_0(image_0);
    }
    if((mode_2 > 1.5f))
    {
        return aces_tonemap_inverse_0(vec3<f32>(0.0f, 0.0f, 0.5f));
    }
    if((mode_2 > 0.5f))
    {
        return aces_tonemap_inverse_0(image_0);
    }
    return hdr_safe_0(sky_gradient_0(dir_11) + sun_disk_1(dir_11, light_dir_0, sun_intensity_0));
}

fn fog_sky_distance_0( fog_5 : Fog_0) -> f32
{
    return 1.0e+06f / fog_5.inverse_height_0;
}

struct pixelOutput_0
{
    @location(0) output_0 : vec4<f32>,
};

struct pixelInput_0
{
    @location(0) ndc_2 : vec2<f32>,
};

fn fog_unpack_0() -> Fog_0
{
    var fog_6 : Fog_0;
    fog_6.density_0 = sky_1.fog_0.air_0.x;
    fog_6.eye_height_0 = sky_1.fog_0.air_0.y;
    fog_6.inverse_height_0 = sky_1.fog_0.air_0.z;
    fog_6.reach_0 = sky_1.fog_0.air_0.w;
    fog_6.sky_2 = sky_1.fog_0.sky_0.xyz;
    fog_6.anisotropy_0 = sky_1.fog_0.sky_0.w;
    fog_6.eye_1 = sky_1.fog_0.eye_0.xyz;
    fog_6.shade_0 = sky_1.fog_0.eye_0.w;
    fog_6.axis_1 = sky_1.fog_0.axis_0.xyz;
    fog_6.corner_1 = sky_1.fog_0.corner_0.xyz;
    fog_6.across_1 = sky_1.fog_0.across_0;
    fog_6.down_1 = sky_1.fog_0.down_0;
    fog_6.to_sun_1 = sky_1.fog_0.to_sun_0.xyz;
    fog_6.sun_3 = sky_1.fog_0.sun_0.xyz;
    fog_6.far_takes_1 = sky_1.fog_0.far_takes_0.xyz;
    fog_6.far_molecules_1 = sky_1.fog_0.far_molecules_0.xyz;
    fog_6.far_haze_1 = sky_1.fog_0.far_haze_0.xyz;
    fog_6.far_glow_1 = sky_1.fog_0.far_glow_0.xyz;
    return fog_6;
}

@fragment
fn fs_main( _S16 : pixelInput_0, @builtin(position) svPosition_1 : vec4<f32>) -> pixelOutput_0
{
    var _S17 : CameraRay_0 = camera_ray_0(mat4x4<f32>(sky_1.inv_view_proj_0.data_0[i32(0)][i32(0)], sky_1.inv_view_proj_0.data_0[i32(1)][i32(0)], sky_1.inv_view_proj_0.data_0[i32(2)][i32(0)], sky_1.inv_view_proj_0.data_0[i32(3)][i32(0)], sky_1.inv_view_proj_0.data_0[i32(0)][i32(1)], sky_1.inv_view_proj_0.data_0[i32(1)][i32(1)], sky_1.inv_view_proj_0.data_0[i32(2)][i32(1)], sky_1.inv_view_proj_0.data_0[i32(3)][i32(1)], sky_1.inv_view_proj_0.data_0[i32(0)][i32(2)], sky_1.inv_view_proj_0.data_0[i32(1)][i32(2)], sky_1.inv_view_proj_0.data_0[i32(2)][i32(2)], sky_1.inv_view_proj_0.data_0[i32(3)][i32(2)], sky_1.inv_view_proj_0.data_0[i32(0)][i32(3)], sky_1.inv_view_proj_0.data_0[i32(1)][i32(3)], sky_1.inv_view_proj_0.data_0[i32(2)][i32(3)], sky_1.inv_view_proj_0.data_0[i32(3)][i32(3)]), _S16.ndc_2);
    var _S18 : Fog_0 = fog_unpack_0();
    var _S19 : pixelOutput_0 = pixelOutput_0( vec4<f32>(fogged_0(_S18, drawn_sky_0(sky_1.mode_0.x, sky_image_0(_S17.direction_0), _S17.direction_0, sky_1.light_dir_intensity_0.xyz, sky_1.light_dir_intensity_0.w), _S18.eye_1 + _S17.direction_0 * vec3<f32>(fog_sky_distance_0(_S18))), 1.0f) );
    return _S19;
}

