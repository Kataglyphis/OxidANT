#!/usr/bin/env python3
"""Fail on a Slang file that keeps a private copy of a constant or function a shared module owns."""
import argparse
import re
import sys
from pathlib import Path

COMMENT = re.compile(r"//[^\n]*|/\*.*?\*/", re.DOTALL)


def declares(names):
    return rf"\bstatic\s+const\s+\w+\s+(?:{names})\s*="


def defines(names):
    return rf"^[ \t]*(?!return\b)\w+\s+(?:{names})\s*(?:<[^>(]*>)?\s*\("


# (owner, pattern, what a match copies); the owner alone may match.
RULES = [
    ("common/constants.slang", declares(r"\w*PI|MIN_\w*ROUGHNESS"), "a PI or roughness-floor constant"),
    ("common/constants.slang", r"\b3\.14159|\b6\.28318|\b0\.31830|\b1\.57079", "a PI literal"),
    ("common/constants.slang", r"(?<![\d.])0\.045(?!\d)", "the 0.045 roughness floor"),
    ("common/hdr_safe.slang", declares(r"\w*HDR_MAX"), "an HDR maximum"),
    ("common/hdr_safe.slang", r"\b65(?:000|504)\b", "the HDR maximum literal"),
    ("common/hdr_safe.slang", r"\bisnan\s*\(|0x7[fF]800000|(?<![\w.])([A-Za-z_]\w*(?:\.\w+|\[\w+\])*)\s*[!=]=\s*\1(?![\w.\[(])",
     "a NaN check"),
    ("common/hdr_safe.slang", defines("hdr_safe"), "hdr_safe"),
    ("common/aces.slang", r"\b2\.51\b|\b2\.43\b", "an ACES coefficient"),
    ("common/exposure.slang", declares(r"HISTOGRAM_BINS|\w*LOG_LUMINANCE|BLACK_THRESHOLD|EXPOSURE_KEY"),
     "an exposure constant"),
    ("common/exposure.slang", defines(
        "exposure_luminance|histogram_bin|bin_luminance|exposure_target_ev|adapt_exposure_ev|exposure_scale"),
     "an exposure rule"),
    ("common/exposure.slang", r"\bexp2\(\s*exposureState\b", "an exposure scale"),
    ("common/bloom_filter.slang", declares(r"BLOOM_\w+"), "a bloom constant"),
    ("common/bloom_filter.slang", defines("bloom_bright|bloom_tap_weight"), "a bloom rule"),
    ("common/bloom_filter.slang", r"\b0\.227027\b|\b0\.1945946\b", "a bloom tap weight"),
    ("common/color_lut.slang", defines("lut_color|graded"), "a colour table's lookup"),
    ("common/aces.slang", defines("aces_tonemap|aces_tonemap_inverse|untonemapped|linear_to_srgb"), "an ACES or sRGB curve"),
    ("common/tonemappers.slang", declares(r"TONEMAPPER_\w+|NEUTRAL_\w+|AGX_\w+"), "a tonemapper constant"),
    ("common/tonemappers.slang",
     defines("pbr_neutral_tonemap|agx_tonemap|apply_tonemapper|dither_offset|encode_display|srgb_to_linear"),
     "a tonemapper, the dither or the sRGB decode"),
    ("common/tonemappers.slang", r"\b40\.14\b|\b0\.842479\d*", "an AgX coefficient"),
    ("common/debug_view.slang", declares(r"DEBUG_(?:VIEW|WIRE)_\w+"), "a debug-view constant"),
    ("common/debug_view.slang", defines("debug_code|debug_nearness|debug_cascade_code|debug_view_color"), "a debug view's colour"),
    ("common/trace_constants.slang", declares(r"\w*TMIN|\w*TMAX|\w*SURFACE_OFFSET|\w*LIGHT_SPAN"), "a ray bound"),
    ("common/trace_constants.slang", r"(?i)\btm(?:in|ax)\s*=\s*[\d.]*[1-9]", "a literal ray bound"),
    ("common/trace_constants.slang", r"\b10000\.0\b|\b0\.0001\s*\*|\*\s*0\.0001\b|\b1\.0\s*-\s*1e-4\b", "a ray-bound literal"),
    ("common/fullscreen.slang", defines("fullscreen_vs|fullscreen_uv_to_ndc|fullscreen_ndc_to_uv|fullscreen_ndc_uv_y_sign"),
     "a fullscreen mapping"),
    ("common/fullscreen.slang", r"\b0\.5\s*-\s*[\w.\[\]]+\.y\s*\*\s*0\.5\b|\.xy\s*\*\s*0\.5\s*\+\s*0\.5\b",
     "an NDC-to-uv conversion"),
    ("common/camera_ray.slang", defines("camera_ray|camera_ray_through_pixel"), "a camera ray"),
    ("common/camera_ray.slang",
     (r"mul\(\s*[\w.]*(?:inv_view_proj|inv_projection|clip_to_world)\s*,\s*float4\([^;]*,"
      r"\s*(?:[01](?:\.0)?|(?:NEAR|FAR)_DEPTH)\s*,\s*1(?:\.0)?\s*\)\s*\)"),
     "a near- or far-plane unprojection"),
    ("common/camera_ray.slang",
     r"float4\s+\w+\s*=\s*float4\(\s*(?![-\d.]+\s*,)[^;]*,\s*(?:[01](?:\.0)?|(?:NEAR|FAR)_DEPTH)\s*,\s*1(?:\.0)?\s*\)\s*;",
     "a clip-space point on the near or far plane, unprojected a statement later"),
    ("common/camera_ray.slang",
     r"\binv_view\s*,\s*float4\(\s*0(?:\.0)?\s*,\s*0(?:\.0)?\s*,\s*0(?:\.0)?\s*,\s*1(?:\.0)?\s*\)|\binv_view\s*\[\s*3\s*\]",
     "the eye as a ray origin"),
    ("common/scene_depth.slang", declares("(?:NEAR|FAR)_DEPTH"), "the near or the far plane's depth"),
    ("common/scene_depth.slang", r"\b\w*[dD]epth\w*\s*(?:[<>]=?|[!=]=)\s*[01]\.0\b",
     "a comparison with a plane's literal depth"),
    ("common/sky_visibility.slang", defines("sky_all_seen|sky_grid|sky_mean_height|sky_shares|sky_seen"), "the sky's shares"),
    ("common/ambient.slang", defines("ambient_split_sum|analytic_ambient|sky_light|sky_ambient|layered_ambient|share_below_horizon|"
                                     "bent_normal|surface_sky"),
     "an ambient term"),
    ("common/limits.slang", declares(r"CASCADE_COUNT|CASCADE_FADE_PERCENT|MAX_PCF_RADIUS"), "a cascade or PCF limit"),
    ("common/limits.slang", declares(r"\w*TILE_SIZE|MAX_LIGHTS_PER_TILE|MAX_PUNCTUAL_LIGHTS"), "a light tile or light count limit"),
    ("common/limits.slang", declares(r"FOG_(?:COLUMNS|ROWS|SLICES|WORKGROUP)"), "a size of the fog's volume"),
    ("common/light_tiles.slang", defines("tile_lights|tile_light_index"), "a light tile lookup"),
    ("common/alpha_mode.slang", declares(r"ALPHA_OPAQUE|ALPHA_MASK|ALPHA_BLEND"), "an alpha mode"),
    ("common/gltf_material.slang", defines(
        "transform_uv|normalize_or|tangent_space_normal|apply_normal_map|mirror_sign|normal_transform"
        "|material_metallic|material_roughness|alpha_masked_out|material_occlusion"), "a glTF material rule"),
    ("common/gltf_material.slang", r"\blerp\(\s*1\.0\s*,\s*[\w.]+\.r\s*,", "an occlusion rule"),
    ("common/gltf_material.slang", r"\bsqrt\(\s*saturate\(\s*1\.0\s*-\s*dot\(", "a BC5 z rebuild"),
    ("common/gltf_material.slang",
     r"\bdot\(\s*float3\(\s*[\w.]+\s*,\s*1\.0\s*\)|\.x\s*\*\s*\w+\.x\s*\+\s*\w+\.y\s*\*\s*\w+\.y\s*\+\s*\w+\.z\b",
     "a texture transform"),
    ("common/gltf_material.slang", r"\bfloat3x3\(\s*t\s*,\s*b\s*,", "a tangent frame"),
    ("common/vertex_pose.slang", defines("is_weighted|blend_joints|posed_normal|posed_tangent"), "a vertex pose"),
    ("common/vertex_pose.slang", declares(r"UNWEIGHTED"), "the weight sum no joint moves a vertex under"),
    ("common/cascade_visibility.slang",
     defines("select_cascade|cascade_hit|find_cascade|cascade_bias|cascade_depth_slope|cascade_cone_reach|cascade_visibility"
             "|cascade_fade|cascaded_visibility|light_rows"),
     "a cascade lookup"),
    ("common/cascade_visibility.slang", r"\bmax\(\s*0\.002\s*\*", "the cascades' depth bias"),
    ("common/soft_shadow.slang", defines("golden_turn|pcf_disk_radius|soft_visibility"), "the soft-shadow filter"),
    ("common/soft_shadow.slang", declares(r"SOFT_\w+"), "a soft-shadow constant"),
    ("common/sun_disk.slang", defines("unit_disk_point|sun_disk_direction|sun_ray_count|sun_ray_point|sun_rays_agree"),
     "a point of the sun's disk"),
    ("common/thin_lens.slang", defines("thin_lens_ray"), "a lens ray"),
    ("common/blend_chance.slang", defines("blend_choice|passes_blend|behind_blend"), "a ray's choice among blended surfaces"),
    ("common/ray_cone.slang", defines("camera_cone|bounced_cone|uv_step|cone_footprint"), "a traced ray's width"),
    ("common/sun_disk.slang", declares(r"SUN_(?:RIM_)?RAYS"), "the sun's shadow-ray count"),
    ("common/punctual_shadow.slang", defines(
        "unpack_punctual_shadow|fetch_punctual_shadow|punctual_shadow_depth|punctual_shadow_face"
        "|punctual_shadow_face_coord|punctual_shadow_visibility"), "a punctual shadow lookup"),
    ("common/punctual_shadow.slang", r"\bstruct\s+PunctualShadow\b", "the punctual shadow record"),
    ("common/surface_lighting.slang", defines("surface_reflectance|surface_lighting|screen_space_occlusion"), "a surface lighting rule"),
    ("common/surface_lighting.slang", defines("no_layers|has_layers|has_sheen|material_layers"), "a rule of a surface's layers"),
    ("common/surface_lighting.slang", r"\bstruct\s+SurfaceLayers\b", "a surface's layers"),
    ("common/sheen.slang", defines("sheen_(?:distribution|hiding|lobe|energy)"), "a cloth's sheen"),
    ("common/anisotropy.slang", defines(
        "stretched_(?:alpha|frame|distribution|roughness|masking|normal|pdf|energy|brdf|mirror_normal)"), "a stretched highlight"),
    ("common/transmission.slang", defines("lay_glass|take_color|only_color|drawn_color|glass_toward|goes_through|medium_along|dielectric_seen|narrow_mirror_density|body_left|behind_level"
                                          "|through_(?:share|density)"), "light through a surface"),
    ("common/glass_view.slang", defines("behind_at|behind_bent|seen_through_glass"), "the picture behind glass"),
    ("common/glass_rays.slang", defines("looks_through|glass_colors|glass_draw|toward_eye|behind_glass"), "a traced ray's way through glass"),
    ("common/glass_rays.slang", declares("GLASS_RAYS"), "the rays of frosted glass"),
    ("common/thin_film.slang", defines("lay_film|film_(?:colour|mirrors|toward)|filmed|reflectance_toward"), "a thin film's function"),
    ("common/thin_film.slang", declares("FILM_(?:RED|GREEN|BLUE|BRIGHTEST_BASE)"), "a thin film's constant"),
    ("common/transmission.slang", declares(r"CLEAR_(?:DENSITY|ALPHA)"), "a clear glass constant"),
    ("common/layered_brdf.slang", defines(r"base_brdf|layered_(?:brdf|direct|sampled|view_through)|layers_(?:toward|face)|coat_toward|(?:coat|sheen)_(?:albedo|transmission)"),
     "a layered surface's BRDF"),
    ("common/layered_bounce.slang", defines("layered_(?:bounce|towards|pdf|chances)|base_pdf|through_chance|(?:base|mirrored|scattered|even|through)_direction"),
     "a layered surface's bounce"),
    ("common/surface_lighting.slang", r"\bstruct\s+SurfacePoint\b", "the surface point"),
    ("common/surface_lighting.slang", r"\bfloat[34]\(\s*0\.04\b", "a dielectric f0"),
    ("common/gbuffer.slang", defines("gbuffer_pack|gbuffer_unlit|gbuffer_unpack"), "a G-buffer packing"),
    ("common/gbuffer.slang", r"\.w\s*<\s*-0\.5\b", "the G-buffer's unlit sign"),
    ("common/cloud_upsample.slang", defines("half_texel_depth|cloud_upsample"), "a cloud upsample"),
    ("common/gtao.slang", declares(r"GTAO_\w+"), "an ambient-occlusion constant"),
    ("common/gtao.slang", defines(r"gtao_(?!test_main\b)\w+"), "an ambient-occlusion rule"),
    ("common/gtao.slang", r"\bstruct\s+GtaoSlice\b", "an ambient-occlusion slice"),
    ("common/temporal.slang", declares(r"TEMPORAL_\w+"), "a temporal anti-aliasing constant"),
    ("common/temporal.slang", defines(r"temporal_(?!test_main\b)\w+"), "a temporal anti-aliasing rule"),
    ("common/temporal.slang", r"\bstruct\s+TemporalFrame\b", "the temporal resolve's frame"),
    ("common/particles.slang", declares(r"PARTICLE_(?:SERIES_DRAG|FADE_\w+|DEAD_KEY)"), "a particle constant"),
    ("common/particles.slang", defines(
        "particle_(?:random|cone_direction|birth|step|birth_offset|envelope|disk|surface_depth|fade|scattered|sort_key|sorts_before|sort_pair)"),
     "a rule of the particles"),
    ("common/fog.slang", declares(r"FOG_(?:SLICE_\w+|SKY_HEIGHTS)"), "a fog constant"),
    ("common/fog.slang", defines(r"fog_(?!test_main\b)\w+|fogged"), "a rule of the fog"),
    ("common/fog.slang", r"\bstruct\s+Fog(?:Params)?\b", "the fog's record"),
    ("common/noise.slang", defines("bayer_rank"), "the 8x8 Bayer tile"),
    ("common/drawn_sky.slang", defines("drawn_sky|sky_is_computed"), "the drawn sky"),
    ("common/sky_view.slang", defines("over_horizon|sky_view_place|sky_view_radiance|sky_view_sun|computed_sky"),
     "the computed sky's table lookup"),
    ("common/sky_view.slang", declares(r"SKY_VIEW_SIZE|HORIZON_DIP|SUN_DISK_GAIN"), "a computed sky constant"),
    ("common/path_estimator.slang", defines("power_heuristic|drawn_index|bounce_towards|sample_bounce"), "a bounce, a draw or its weight"),
    ("common/emitters.slang", defines("emitter_(?:span|density|pdf)|density_over|triangle_point|draw_emitter"),
     "a draw from the glowing triangles"),
    ("common/sky_table.slang", defines("cube_direction|cube_place|sky_cell_density|sky_table_pdf|draw_sky"),
     "a cube map's direction or a draw from the sky's table"),
    ("common/drawn_sky.slang", declares(r"SKYBOX_DISABLED\w*"), "the switched-off sky's navy"),
    ("common/path_integrator.slang", defines(
        "trace_path|next_event|path_miss|(?:no_)?path_fog|furnace_surface|sun_sample|sun_light_sample"
        "|drawn_sun_direction|punctual_sample"
        "|picked_punctual_sample|sky_light_sample|shadowed|ray_start|passes_glass|straight_share|light_left"),
     "a path tracer step"),
    ("common/path_integrator.slang", declares(r"PASSES_\w+|BLOCKED_BY_\w+"), "a shadow ray's choice of glass or what it meets"),
    ("common/path_integrator.slang", r"\bstruct\s+(?:TracedSurface|TracedSegment|LightSample|PathFog|PathDepth)\b",
     "the path tracer's surface, segment, light, fog or depth record"),
    ("common/denoise.slang", declares(r"DENOISE_\w+"), "a denoiser constant"),
    ("common/denoise.slang", defines(r"denoise_(?!test_main\b)\w+"), "a denoiser rule"),
    ("common/denoise.slang", r"\bstruct\s+Denoise(?:Surface|Light|Guide|Frame)\b", "the denoiser's surface, light, guide or frame"),
    ("common/box_cull.slang", declares(r"PLANE_TOLERANCE|HI_Z_\w+"), "a culling tolerance"),
    ("common/box_cull.slang", defines(r"box_known|box_outside_plane|hi_z_\w+"), "a box's culling test"),
    ("common/box_cull.slang", r"\bstruct\s+HiZFootprint\b", "a box's footprint in the depth pyramid"),
    ("common/screen_reflection.slang", declares(r"SSR_\w+"), "a reflection's threshold"),
    ("common/screen_reflection.slang", defines(r"ssr_\w+"), "a reflection's walk over the picture"),
    ("common/traced_occlusion.slang", declares(r"OCCLUSION_\w+"), "a traced occlusion constant"),
    ("common/traced_occlusion.slang", defines(r"occlusion_(?:noisy|sample|(?:un)?pack(?:_share)?|found|kept|joined)"), "a rule of the traced occlusion"),
    ("common/traced_occlusion.slang", r"\bstruct\s+OcclusionFrame\b", "the traced occlusion's frame"),
    ("common/sun_mask.slang", defines("find_sun|sun_masked"), "the IBL bake's sun search or mask"),
    ("common/sun_mask.slang", r"\bstruct\s+SunMask\b", "the IBL bake's sun mask"),
]
# A fullscreen_vs importer converts between uv and NDC through fullscreen.slang only.
FULLSCREEN_COPIES = re.compile(
    r"\(y \+ 1\.0\) \* 0\.5|\buv \* 2\.0 - 1\.0|\buv\.y \* 2\.0|\b0\.5\s*-\s*[^;,]*\*\s*0\.5\b|\.svPosition\s*=\s*float4\(")
IMPORTS_FULLSCREEN = re.compile(r"^\s*import\s+fullscreen\s*;", re.MULTILINE)


def copies(root):
    found = []
    for path in sorted(root.rglob("*.slang")):
        relative = path.relative_to(root).as_posix()
        text = COMMENT.sub(lambda m: re.sub(r"[^\n]", " ", m.group()), path.read_text(encoding="utf-8"))
        rules = [(re.compile(p, re.MULTILINE), what) for owner, p, what in RULES if owner != relative]
        if IMPORTS_FULLSCREEN.search(text):
            rules.append((FULLSCREEN_COPIES, "a uv/NDC conversion or a triangle fullscreen.slang owns"))
        for pattern, what in rules:
            for match in pattern.finditer(text):
                line = text.count("\n", 0, match.start()) + 1
                found.append(f"{relative}:{line}: {what}: {match.group().strip()}")
    return found


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", type=Path, nargs="?", default=Path(__file__).resolve().parents[1] / "shaders")
    root = parser.parse_args().root.resolve()
    found = copies(root)
    if found:
        sys.exit("Import the shared module instead of copying it:\n  " + "\n  ".join(found))
    print(f"No Slang file under {root} copies a shared module")


if __name__ == "__main__":
    main()
