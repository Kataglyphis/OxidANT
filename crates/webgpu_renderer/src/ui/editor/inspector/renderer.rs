//! The Renderer tab: the C++ mode switch, the quality presets and render scale, raster path, VSync and path-tracing
//! controls, the WebGPU renderer's post and culling settings, the debug views, then the adapter.

use egui::{vec2, Button, ComboBox, Label, Ui};
use kataglyphis_render_core::debug_lines::LineSet;
use kataglyphis_render_core::debug_view::DebugView;
use kataglyphis_render_core::hdr_display::{HdrSettings, PAPER_WHITE_RANGE, PEAK_RANGE};
use kataglyphis_render_core::lod;
use kataglyphis_render_core::picture_settings::{
    ADAPTATION_RANGE, BLOOM_RANGE, COLOR_TABLE_RANGE, EXPOSURE_RANGE, REFLECTION_ROUGHNESS_RANGE,
    SSAO_RADIUS_RANGE, SSAO_STRENGTH_RANGE,
};
use kataglyphis_render_core::traced_occlusion::RAYS_PER_PIXEL;

use super::super::menu_bar::RENDER_MODES;
use super::super::render_mode::{mode_switch, pending_note};
use super::super::{EditorAction, EditorContext, RendererSettings};
use super::traced_occlusion;
use crate::render::forward::RasterPath;
use crate::render::fxaa::FxaaMode;
use crate::render::quality::QualityPreset;
use crate::render::render_scale::{RENDER_SCALE_RANGE, TARGET_FPS_RANGE};
use crate::render::tonemap::Tonemapper;
use crate::render::tracer::modes::{
    CLAMP_SAMPLE, FOCUS_DISTANCE, LENS_RADIUS, MAX_BOUNCES, SAMPLES_PER_PIXEL,
};
use crate::render::tracer::RenderMode;
use crate::ui::widgets::{
    enabled_ui, frame_height, muted, muted_wrapped, property_row, section_header, toggle,
    FillSlider, Segmented,
};

pub(super) fn show(ui: &mut Ui, cx: &mut EditorContext<'_>, actions: &mut Vec<EditorAction>) {
    mode_switch(ui, Segmented::new(&RENDER_MODES), cx);
    let note = pending_note(cx).unwrap_or_else(|| cx.stats.trace.text());
    muted_wrapped(ui, note);
    quality(ui, cx);
    render_scale(ui, cx);
    raster_path(ui, cx);
    anti_aliasing(ui, cx);
    display(ui, cx);
    path_tracing(ui, cx);
    if save_hdr(ui, cx) {
        actions.push(EditorAction::SaveHdr);
    }
    post(ui, cx);
    culling(ui, cx);
    debug_view(ui, cx);
    adapter(ui, cx, actions);
    if shaders(ui, cx) {
        actions.push(EditorAction::ReloadShaders);
    }
}

/// The preset the settings are at, Custom after an edit of one it sets; Custom itself cannot be picked.
fn quality(ui: &mut Ui, cx: &mut EditorContext<'_>) {
    section_header(ui, "QUALITY", None);
    let settings = &mut *cx.settings;
    let custom = QualityPreset::ALL.len();
    let mut picked = settings
        .quality_preset()
        .and_then(|preset| QualityPreset::ALL.iter().position(|p| *p == preset))
        .unwrap_or(custom);
    let labels = QualityPreset::ALL.map(QualityPreset::label);
    let labels = [&labels[..], &["Custom"]].concat();
    let enabled = [true, true, true, true, false];
    let changed = property_row(
        ui,
        "Preset",
        Some("Low and Medium render deferred with FXAA instead of 4x MSAA and steer the render scale; High is the default"),
        |ui| Segmented::new(&labels).enabled(&enabled).show(ui, &mut picked),
    )
    .changed();
    if let Some(preset) = QualityPreset::ALL.get(picked).filter(|_| changed) {
        settings.apply_preset(*preset);
    }
}

/// The scene's share of the viewport, by hand or steered toward a frame rate.
fn render_scale(ui: &mut Ui, cx: &mut EditorContext<'_>) {
    let scale = &mut cx.settings.render_scale;
    enabled_ui(ui, !scale.auto, |ui| {
        property_row(
            ui,
            "Render scale",
            Some("The scene's resolution against the viewport; temporal AA fills it up, else the tonemap does"),
            |ui| ui.add(FillSlider::new(&mut scale.scale, RENDER_SCALE_RANGE).decimals(2)),
        );
    });
    property_row(
        ui,
        "Auto scale",
        Some("Lowers the scale while frames miss the target and raises it while they have room"),
        |ui| toggle(ui, &mut scale.auto),
    );
    enabled_ui(ui, scale.auto, |ui| {
        property_row(ui, "Target", Some("The frame rate Auto aims at"), |ui| {
            ui.add(
                FillSlider::new(&mut scale.target_fps, TARGET_FPS_RANGE)
                    .decimals(0)
                    .suffix(" FPS"),
            )
        });
    });
    let [width, height] = cx.surface_px;
    let (inner_w, inner_h) = scale.extent((width, height));
    muted_wrapped(
        ui,
        format!("Renders {inner_w} × {inner_h} of {width} × {height}."),
    );
}

/// Forward or deferred, live while the frame rasters; a traced frame shades neither way.
fn raster_path(ui: &mut Ui, cx: &mut EditorContext<'_>) {
    let settings = &mut *cx.settings;
    let mut path = RasterPath::ALL
        .iter()
        .position(|path| *path == settings.raster_path)
        .unwrap_or(0);
    enabled_ui(ui, cx.stats.drawn_mode == RenderMode::Raster, |ui| {
        property_row(
            ui,
            "Raster path",
            Some("Forward shades while drawing; deferred shades a G-buffer afterwards"),
            |ui| Segmented::new(&RasterPath::ALL.map(RasterPath::label)).show(ui, &mut path),
        );
    });
    settings.raster_path = RasterPath::ALL[path];
}

/// Temporal anti-aliasing, idle while the path tracer averages by itself, and FXAA after the tonemap, idle while the
/// temporal one runs; Always filters traced frames too.
fn anti_aliasing(ui: &mut Ui, cx: &mut EditorContext<'_>) {
    let settings = &mut *cx.settings;
    let averages = cx.stats.drawn_mode != RenderMode::PathTraced;
    enabled_ui(ui, averages, |ui| {
        property_row(
            ui,
            "Temporal AA",
            Some("Averages the last frames, each sampled at another place in its pixels, in place of FXAA"),
            |ui| toggle(ui, &mut settings.temporal),
        );
    });
    let mut mode = FxaaMode::ALL
        .iter()
        .position(|mode| *mode == settings.fxaa)
        .unwrap_or(0);
    enabled_ui(ui, !(averages && settings.temporal), |ui| {
        property_row(
            ui,
            "FXAA",
            Some("Smooths edges after the tonemap: deferred frames only, which have no MSAA, or every frame"),
            |ui| Segmented::new(&FxaaMode::ALL.map(FxaaMode::label)).show(ui, &mut mode),
        );
    });
    settings.fxaa = FxaaMode::ALL[mode];
}

/// The C++ DISPLAY section; a browser canvas presents with the display, so its switch stays on.
fn display(ui: &mut Ui, cx: &mut EditorContext<'_>) {
    section_header(ui, "DISPLAY", None);
    let settings = &mut *cx.settings;
    let row = enabled_ui(ui, cx.caps.vsync, |ui| {
        property_row(
            ui,
            "VSync",
            Some("On waits for the display's refresh; off presents each frame as it finishes"),
            |ui| toggle(ui, &mut settings.vsync),
        )
    })
    .inner;
    row.on_disabled_hover_text("A browser presents in step with the display");
}

/// The C++ PATH TRACING rows, live while the path tracer draws, then the white furnace and the accumulation.
fn path_tracing(ui: &mut Ui, cx: &mut EditorContext<'_>) {
    section_header(ui, "PATH TRACING", None);
    let samples = cx.stats.accumulated_samples;
    let target = cx.settings.trace.target_samples;
    let settings = &mut *cx.settings;
    enabled_ui(ui, cx.stats.drawn_mode == RenderMode::PathTraced, |ui| {
        property_row(
            ui,
            "Samples / pixel",
            Some("Paths per pixel and frame; a change restarts the accumulation"),
            |ui| {
                ui.add(FillSlider::new(
                    &mut settings.trace.samples_per_pixel,
                    SAMPLES_PER_PIXEL,
                ))
            },
        );
        property_row(
            ui,
            "Max bounces",
            Some("Segments per path; a change restarts the accumulation"),
            |ui| {
                ui.add(FillSlider::new(
                    &mut settings.trace.max_bounces,
                    MAX_BOUNCES,
                ))
            },
        );
        property_row(
            ui,
            "Stop at",
            Some("Samples per pixel after which the picture is done and the GPU rests; 0 goes on"),
            |ui| {
                ui.add(FillSlider::new(
                    &mut settings.trace.target_samples,
                    0..=4096,
                ))
            },
        );
        property_row(
            ui,
            "Firefly clamp",
            Some("The brightest a sample may be: less noise, but a darker picture; 0 turns it off"),
            |ui| {
                ui.add(FillSlider::new(&mut settings.trace.clamp_sample, CLAMP_SAMPLE).decimals(1))
            },
        );
        property_row(
            ui,
            "Denoise",
            Some("Filters the picture along its surfaces while it holds few samples; a grown mean stays as it is"),
            |ui| toggle(ui, &mut settings.trace.denoise),
        );
        lens(ui, settings);
        light_sampling(ui, settings);
        let mut furnace = settings.trace.furnace.is_some();
        property_row(
            ui,
            "White furnace",
            Some("A white surface everywhere under a uniform sky of radiance 1, without the sun"),
            |ui| toggle(ui, &mut furnace),
        );
        settings.trace.furnace = furnace.then(|| settings.trace.furnace.unwrap_or_default());
        property_row(
            ui,
            "Accumulated",
            Some("Samples per pixel in the running mean"),
            |ui| muted(ui, accumulated_text(samples, target)),
        );
        let size = vec2(ui.available_width(), frame_height(ui));
        if ui
            .add_sized(size, Button::new("Restart accumulation"))
            .clicked()
        {
            settings.reset_accumulation = true;
        }
    });
}

fn light_sampling(ui: &mut Ui, settings: &mut RendererSettings) {
    property_row(
        ui,
        "Sample the sky",
        Some("Light from the bright parts of the sky: the same picture with less noise"),
        |ui| toggle(ui, &mut settings.trace.sample_sky),
    );
    property_row(
        ui,
        "Sample glowing surfaces",
        Some("Light from lamps and other glowing surfaces: the same picture with less noise"),
        |ui| toggle(ui, &mut settings.trace.sample_emitters),
    );
}

/// The thin lens of the traced camera: how wide it is and what it is focused on.
fn lens(ui: &mut Ui, settings: &mut RendererSettings) {
    property_row(
        ui,
        "Lens radius",
        Some(
            "Depth of field, in scene units: a wider lens blurs more off the focus; 0 is a pinhole",
        ),
        |ui| ui.add(FillSlider::new(&mut settings.trace.lens_radius, LENS_RADIUS).decimals(3)),
    );
    property_row(
        ui,
        "Focus distance",
        Some("From the camera to what stays sharp, in scene units; it needs a lens radius"),
        |ui| {
            ui.add(FillSlider::new(&mut settings.trace.focus_distance, FOCUS_DISTANCE).decimals(2))
        },
    );
}

/// The scene view as an `.hdr` file, live only where the shell can write one; true on a click.
fn save_hdr(ui: &mut Ui, cx: &EditorContext<'_>) -> bool {
    let size = vec2(ui.available_width(), frame_height(ui));
    enabled_ui(ui, cx.caps.screenshot, |ui| {
        ui.add_sized(size, Button::new("Save as .hdr"))
    })
    .inner
    .on_hover_text("The view's light before exposure and tonemap, into screenshots/")
    .on_disabled_hover_text("Needs the native viewer")
    .clicked()
}

/// The deferred path's own: the forward path keeps no picture of its surfaces that a mirror could ask.
fn reflections(ui: &mut Ui, settings: &mut RendererSettings) {
    enabled_ui(ui, settings.raster_path == RasterPath::Deferred, |ui| {
        property_row(
            ui,
            "Reflections",
            Some("Smooth surfaces mirror what the picture shows, on the deferred path; the sky fills the rest"),
            |ui| toggle(ui, &mut settings.reflections.enabled),
        );
        enabled_ui(ui, settings.reflections.enabled, |ui| {
            let roughness = &mut settings.reflections.roughness;
            property_row(
                ui,
                "Mirror roughness",
                Some("Surfaces rougher than this mirror the sky alone"),
                |ui| ui.add(FillSlider::new(roughness, REFLECTION_ROUGHNESS_RANGE).decimals(2)),
            );
        });
    });
}

/// `adapted` is the EV auto exposure settled on, once a frame came back with it.
fn exposure(ui: &mut Ui, settings: &mut RendererSettings, adapted: Option<f32>) {
    let auto = settings.auto_exposure;
    enabled_ui(ui, !auto, |ui| {
        property_row(
            ui,
            "Exposure",
            Some("In stops; auto exposure overrides it"),
            |ui| {
                ui.add(
                    FillSlider::new(&mut settings.exposure_ev, EXPOSURE_RANGE)
                        .decimals(1)
                        .suffix(" EV"),
                )
            },
        );
    });
    property_row(
        ui,
        "Auto exposure",
        Some("Meters the frame's histogram"),
        |ui| toggle(ui, &mut settings.auto_exposure),
    );
    enabled_ui(ui, settings.auto_exposure, |ui| {
        property_row(ui, "Adaptation", Some("Higher settles faster"), |ui| {
            ui.add(FillSlider::new(&mut settings.auto_exposure_speed, ADAPTATION_RANGE).decimals(1))
        });
        property_row(
            ui,
            "Adapted",
            Some("The EV auto exposure settled on, a few frames late"),
            |ui| {
                muted(
                    ui,
                    adapted.map_or_else(|| "-".to_owned(), |ev| format!("{ev:+.2} EV")),
                )
            },
        );
    });
}

/// SSAO's strength and reach, which the rays share, what finds the occlusion, and how many rays the traced picks cast.
fn ambient_occlusion(ui: &mut Ui, cx: &mut EditorContext<'_>) {
    let hint = traced_occlusion::hint(cx.settings, cx.stats);
    let settings = &mut *cx.settings;
    property_row(
        ui,
        "SSAO",
        Some("Ambient occlusion strength; 0 turns it off"),
        |ui| ui.add(FillSlider::new(&mut settings.ssao_strength, SSAO_STRENGTH_RANGE).decimals(2)),
    );
    enabled_ui(ui, settings.ssao_strength > 0.0, |ui| {
        property_row(
            ui,
            "SSAO radius",
            Some("How far away an occluder still darkens a surface, in scene units"),
            |ui| ui.add(FillSlider::new(&mut settings.ssao_radius, SSAO_RADIUS_RANGE).decimals(2)),
        );
        enabled_ui(ui, hint.is_none(), |ui| {
            let tooltip = "From the depth buffer, or by rays into the scene";
            property_row(ui, "AO", Some(hint.as_deref().unwrap_or(tooltip)), |ui| {
                let traced = &mut settings.traced_occlusion.ambient;
                traced_occlusion::pick(ui, &OCCLUSION_SOURCES, traced)
            });
        });
        let traced = hint.is_none() && settings.traced_occlusion.ambient;
        enabled_ui(ui, !traced, |ui| {
            let tooltip = if traced {
                "Traced AO tells how much of the sky is hidden, not where; pick GTAO for bent normals"
            } else {
                "Takes the sky's diffuse light from where SSAO finds it open, not from about the normal"
            };
            property_row(ui, "Bent normals", Some(tooltip), |ui| {
                toggle(ui, &mut settings.bent_normals)
            });
        });
    });
    let casts = hint.is_none() && settings.traced_occlusion.is_on();
    enabled_ui(ui, casts, |ui| {
        property_row(
            ui,
            "Rays",
            Some("What a pixel casts a frame for traced shadows, and again for traced AO"),
            |ui| {
                let rays = &mut settings.traced_occlusion.rays_per_pixel;
                ui.add(FillSlider::new(rays, RAYS_PER_PIXEL))
            },
        );
    });
    if let Some(wait) = &cx.stats.traced_shares_wait {
        muted_wrapped(ui, wait);
    }
}

fn post(ui: &mut Ui, cx: &mut EditorContext<'_>) {
    section_header(ui, "POST", None);
    let settings = &mut *cx.settings;
    property_row(ui, "Bloom", None, |ui| {
        ui.add(FillSlider::new(&mut settings.bloom_strength, BLOOM_RANGE).decimals(2))
    });
    ambient_occlusion(ui, cx);
    let settings = &mut *cx.settings;
    reflections(ui, settings);
    exposure(ui, settings, cx.stats.adapted_ev);
    let mut tonemapper = Tonemapper::ALL
        .iter()
        .position(|pick| *pick == settings.tonemapper)
        .unwrap_or(0);
    property_row(
        ui,
        "Tonemapper",
        Some("ACES keeps the photo sky as shot; PBR Neutral keeps base colours; AgX desaturates highlights"),
        |ui| Segmented::new(&Tonemapper::ALL.map(Tonemapper::label)).show(ui, &mut tonemapper),
    );
    settings.tonemapper = Tonemapper::ALL[tonemapper];
    property_row(
        ui,
        "Dither",
        Some("Breaks the bands of an 8-bit gradient with under half a code of noise"),
        |ui| toggle(ui, &mut settings.dither),
    );
    enabled_ui(ui, cx.stats.color_table, |ui| {
        property_row(
            ui,
            "Grade",
            Some("How much of the colour table's grade shows; KATAGLYPHIS_COLOR_LUT names its .cube file"),
            |ui| ui.add(FillSlider::new(&mut settings.color_table_strength, COLOR_TABLE_RANGE).decimals(2)),
        )
    });
    hdr(ui, &mut settings.hdr, cx.device.hdr);
}

/// Shown on a surface without HDR too, greyed, so the rows' places do not depend on the display.
fn hdr(ui: &mut Ui, hdr: &mut HdrSettings, offered: bool) {
    enabled_ui(ui, offered, |ui| {
        property_row(
            ui,
            "HDR",
            Some("Shows highlights brighter than white, where the display and the system's HDR mode offer it"),
            |ui| toggle(ui, &mut hdr.enabled),
        );
    });
    enabled_ui(ui, offered && hdr.enabled, |ui| {
        property_row(
            ui,
            "Paper white",
            Some("How bright white and the editor show, in nits"),
            |ui| ui.add(FillSlider::new(&mut hdr.paper_white, PAPER_WHITE_RANGE).decimals(0)),
        );
        property_row(
            ui,
            "Peak",
            Some("The brightest the display shows, in nits"),
            |ui| ui.add(FillSlider::new(&mut hdr.peak, PEAK_RANGE).decimals(0)),
        );
    });
}

fn culling(ui: &mut Ui, cx: &mut EditorContext<'_>) {
    let settings = &mut *cx.settings;
    section_header(ui, "FRUSTUM CULLING", Some(&mut settings.frustum_culling));
    muted_wrapped(
        ui,
        "Off draws every mesh and shadow caster. The profiler's Visibility tab counts both.",
    );
    section_header(ui, "OCCLUSION CULLING", None);
    property_row(
        ui,
        "Occlusion",
        Some("Skips what nearer surfaces hide"),
        |ui| toggle(ui, &mut settings.occlusion_queries_enabled),
    );
    enabled_ui(ui, settings.occlusion_queries_enabled, |ui| {
        property_row(
            ui,
            "GPU culling",
            Some("A compute pass instead of occlusion queries"),
            |ui| toggle(ui, &mut settings.gpu_culling_enabled),
        );
    });
    let (drawn, considered) = cx.stats.occlusion;
    let culled = considered.saturating_sub(drawn);
    let text = if settings.occlusion_queries_enabled {
        format!("Drew {drawn} of {considered} primitives in the frustum, {culled} occluded.")
    } else {
        "Off: every primitive in the frustum is drawn.".to_owned()
    };
    muted_wrapped(ui, text);
    section_header(ui, lod::LABEL, Some(&mut settings.lod_enabled));
    muted_wrapped(ui, lod::HINT);
}

/// The debug view in place of the lit picture; too many to stand beside each other, so they drop down.
fn debug_view(ui: &mut Ui, cx: &mut EditorContext<'_>) {
    section_header(ui, "DEBUG", None);
    let picked = &mut cx.settings.debug_view;
    property_row(
        ui,
        "Debug view",
        Some("One value of the surfaces, as stored, in place of the lit picture; the traced modes raster meanwhile"),
        |ui| {
            ComboBox::from_id_salt("debug_view")
                .width(ui.available_width())
                .height(DEBUG_VIEW_LIST_HEIGHT)
                .selected_text(picked.label())
                .show_ui(ui, |ui| {
                    for view in DebugView::ALL {
                        ui.selectable_value(picked, view, view.label())
                            .on_hover_text(view.hint());
                    }
                });
        },
    );
    if picked.is_on() {
        muted_wrapped(ui, format!("{}.", picked.hint()));
        muted_wrapped(
            ui,
            "Without light, sky, clouds, fog, bloom, exposure, tonemapper and temporal AA or FXAA.",
        );
    }
    debug_lines(ui, cx);
}

/// Lines over whatever the scene shows, each kind with its own switch.
fn debug_lines(ui: &mut Ui, cx: &mut EditorContext<'_>) {
    let sets = &mut cx.settings.debug_lines;
    for set in LineSet::ALL {
        let mut on = sets.has(set);
        property_row(ui, set.label(), Some(set.hint()), |ui| toggle(ui, &mut on));
        *sets = sets.with(set, on);
    }
    if sets.has(LineSet::CullingFrustum) && cx.stats.drawn_mode.is_traced() {
        muted_wrapped(ui, "The traced modes cull nothing, so nothing is left out.");
    }
}

/// What finds the ambient occlusion.
const OCCLUSION_SOURCES: [&str; 2] = ["GTAO", "Traced"];
/// Room for every view without a scroll bar, also at a finger's size.
const DEBUG_VIEW_LIST_HEIGHT: f32 = 600.0;

/// The adapter and its hint; natively every adapter the viewer can restart on, the one in use marked.
fn adapter(ui: &mut Ui, cx: &EditorContext<'_>, actions: &mut Vec<EditorAction>) {
    section_header(ui, "ADAPTER", None);
    let device = cx.device;
    muted_wrapped(ui, format!("{}  ·  {}", device.api, device.name));
    if let Some(hint) = device.hint {
        muted_wrapped(ui, hint.tooltip);
    }
    for (row, label) in device.adapters.iter().enumerate() {
        ui.horizontal(|ui| {
            if device.current == Some(row) {
                muted(ui, "In use");
            } else {
                let button = enabled_ui(ui, cx.caps.relaunch, |ui| ui.button("Use")).inner;
                let button = button
                    .on_hover_text("Restarts the viewer on this adapter")
                    .on_disabled_hover_text("Needs the native viewer");
                if button.clicked() {
                    actions.push(EditorAction::UseAdapter(row));
                }
            }
            // A name longer than the dock would push the dock's edge over the scene.
            ui.add(Label::new(label).truncate());
        });
    }
}

/// The mean's samples, beside those it stops at.
fn accumulated_text(samples: u64, target: u32) -> String {
    match target {
        0 => format!("{samples} samples"),
        target if samples >= u64::from(target) => format!("{samples} samples, done"),
        target => format!("{samples} of {target} samples"),
    }
}

/// The reload button, live only where the shell can read shader files; true on a click.
fn shaders(ui: &mut Ui, cx: &EditorContext<'_>) -> bool {
    section_header(ui, "SHADERS", None);
    let size = vec2(ui.available_width(), frame_height(ui));
    let reload = enabled_ui(ui, cx.caps.hot_reload, |ui| {
        ui.add_sized(size, Button::new("Reload all shaders"))
    })
    .inner;
    let reload = if cx.caps.hot_reload {
        reload.on_hover_text("F5")
    } else {
        reload.on_disabled_hover_text("Needs the native viewer")
    };
    reload.clicked()
}
