//! The bridge contract, read from the source: each file in its area's namespace, every bridged function one `guarded`
//! call with errors as values, text from C++ as bytes, no call into C++, the profile `guarded` needs to catch, and
//! no unsafe code or explicit panic in the workspace crates the bridge links. The checks are
//! `kataglyphis_bridge_support::contract`'s, which AccelerANTgine's bridge runs too.

use kataglyphis_bridge_support::contract::{
    bridge_files, bridged, linked_workspace_crates, lint_policy_violations, manifest_section,
    source_dir, violations,
};

/// This crate's directory, or `None` on a device without the sources.
fn crate_dir() -> Option<&'static std::path::Path> {
    source_dir(env!("CARGO_MANIFEST_DIR"))
}

/// `BeschleunigerBallett` lists each in `corrosion_add_cxxbridge`.
const BRIDGE_FILES: [&str; 29] = [
    "adapters",
    "animation",
    "atmosphere",
    "camera",
    "cascades",
    "cloud_ambient",
    "color_lut",
    "debug_lines",
    "debug_view",
    "denoise",
    "diagnostics",
    "edits",
    "emitters",
    "frame_math",
    "gltf",
    "hdr_display",
    "light_tiles",
    "lod",
    "occlusion",
    "particles",
    "quality",
    "reference",
    "render_scale",
    "scene_tools",
    "settings",
    "skybox",
    "temporal",
    "trace_scene",
    "views",
];

/// Everything C++ can call, over every file.
const BRIDGED_FUNCTIONS: [&str; 178] = [
    "adapter_rows",
    "add_adapter",
    "add_view",
    "advanced",
    "another",
    "another_edits",
    "another_mesh",
    "bake_sky_visibility",
    "begin",
    "bin",
    "box_corners",
    "build_top_level",
    "can_redo_settings",
    "can_undo_settings",
    "changed_materials",
    "choose_adapter",
    "cloud_wind_offset",
    "culling_view",
    "debug_view_named",
    "debug_views",
    "default_playback",
    "default_render_scale",
    "default_scene_settings",
    "denoise_passes",
    "denoise_pictures",
    "depth_reach",
    "edge_indices",
    "end_flight",
    "far_air",
    "first_range",
    "fit_cascades",
    "fly",
    "fog_params",
    "follow",
    "follow_pose",
    "forget_defaults",
    "forget_scene",
    "forget_steps",
    "frame",
    "frame_samples",
    "frame_scene",
    "grid_rows",
    "hdr_defaults",
    "hdr_shown",
    "hi_z_levels",
    "is_flying",
    "is_light_edited",
    "is_light_on",
    "is_material_edited",
    "is_sun_on",
    "keep_particle_step",
    "kept_defaults",
    "lens_projection",
    "let_go",
    "light",
    "light_count",
    "light_kind",
    "light_numbers",
    "light_rows",
    "light_title",
    "line_ends",
    "line_sets",
    "load_color_table",
    "load_faces",
    "load_failed_text",
    "load_gltf_flat",
    "load_gltf_flat_with",
    "load_progress_text",
    "load_view",
    "lod_row",
    "lod_view",
    "matching_preset",
    "material_notes",
    "material_numbers",
    "material_of_part",
    "material_rows",
    "material_title",
    "matrix_count",
    "mip_bias",
    "model_credit",
    "model_transform",
    "native_startup_preset",
    "new_adapter_list",
    "new_auto_scaler",
    "new_culling_view",
    "new_denoise_view",
    "new_particle_clock",
    "new_preference_book",
    "new_scene_edits",
    "new_scene_tools",
    "new_settings_history",
    "new_sky_baker",
    "new_temporal_view",
    "new_tile_light_binner",
    "new_view_book",
    "node_bytes",
    "observe_settings",
    "of_cubemap",
    "open_scene",
    "orbit_controls",
    "orbit_reach",
    "outline_pixels",
    "outline_width",
    "oxidant_version",
    "part_poses",
    "particle_clock_step",
    "particle_drawn_rate",
    "particle_frame",
    "particle_frame_bytes",
    "particle_ranges",
    "particle_smoke",
    "particle_sort",
    "particle_sparks",
    "pass_frame",
    "photo_sky_ground",
    "photo_sky_yaw",
    "pick",
    "pick_level",
    "place_emitters",
    "place_of",
    "plan_draws",
    "poll",
    "pose",
    "posed_lights",
    "quality_presets",
    "radiance",
    "read_defaults",
    "read_photo",
    "redo_settings",
    "remove_view",
    "render_scale_extent",
    "render_scale_ranges",
    "reset_light",
    "reset_material",
    "resolve",
    "restart",
    "restart_particles",
    "same_air",
    "same_edits",
    "same_lights",
    "sanitize",
    "save_defaults",
    "save_hdr",
    "saved_views",
    "scene_name",
    "set_light_row",
    "set_material_row",
    "setting_ranges",
    "shot",
    "skip",
    "sky_cells",
    "sky_cells",
    "sky_cells_edge",
    "sky_off",
    "sky_table_size",
    "speed_range",
    "start",
    "stream",
    "sun",
    "sun_tan_radius",
    "switch_light",
    "switch_sun",
    "take_log_records",
    "take_particle_step",
    "texels",
    "toggle_flight",
    "traced_bounds",
    "triangle_bytes",
    "undo_settings",
    "update",
    "user_folder",
    "viewport_remap",
    "weight_capacity",
    "write_grid",
    "write_matrices",
    "write_weights",
    "written",
    "zoomed_radius",
];

#[test]
fn every_bridge_file_keeps_the_contract() {
    let Some(dir) = crate_dir() else { return };
    let files = bridge_files(dir).unwrap();
    let stems: Vec<&str> = files.iter().map(|(stem, _)| stem.as_str()).collect();
    assert_eq!(stems, BRIDGE_FILES);
    let mut all = Vec::new();
    for (stem, text) in &files {
        assert_eq!(
            violations("kataglyphis::oxidant", stem, text),
            Vec::<String>::new()
        );
        all.extend(bridged(text));
    }
    all.sort();
    assert_eq!(all, BRIDGED_FUNCTIONS);
}

#[test]
fn the_bridge_profile_unwinds_so_guarded_catches() {
    let Some(dir) = crate_dir() else { return };
    let manifest = std::fs::read_to_string(dir.join("../../Cargo.toml")).unwrap();
    let section = manifest_section(&manifest, "profile.bridge");
    assert!(section.contains(&r#"inherits = "release""#), "{section:?}");
    assert!(section.contains(&r#"panic = "unwind""#), "{section:?}");
}

#[test]
fn the_linked_crates_forbid_unsafe_code_and_panics() {
    let Some(dir) = crate_dir() else { return };
    let crates = linked_workspace_crates(&std::fs::read_to_string(dir.join("Cargo.toml")).unwrap());
    assert!(crates.contains(&"assets".to_owned()), "{crates:?}");
    assert!(crates.contains(&"bridge_support".to_owned()), "{crates:?}");
    let root = dir.join("..");
    for dir in crates {
        let lib_rs = std::fs::read_to_string(root.join(&dir).join("src/lib.rs")).unwrap();
        assert_eq!(
            lint_policy_violations(&dir, &lib_rs, "#![forbid(unsafe_code)]"),
            Vec::<String>::new()
        );
    }
}
