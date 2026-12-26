//! The Studio Pro editor, BeschleunigerBallett's docked C++ editor in egui; one module per dock.

mod chip;
mod compact;
mod docks;
mod host;
mod inspector;
mod keys;
mod layout;
mod library;
mod menu_bar;
mod outliner;
mod preferences;
mod profiler;
mod render_mode;
mod scene_tools;
mod status_bar;
mod windows;

use egui::{Context, Rect, Ui};
use kataglyphis_render_core::layout_settings::LayoutSettings;
use kataglyphis_render_core::ray::Ray;
use kataglyphis_render_core::scene_tools::SceneTools;

pub use compact::Sheet;
pub use host::{
    DeviceInfo, FrameHistory, ModelSource, RendererSettings, SceneStats, SceneStatus,
    FRAME_HISTORY, FRAME_RATE_WINDOW,
};
pub use keys::{KeyBinding, Shortcut, KEY_BINDINGS};
pub use layout::{DockPlan, DockPrefs, DropOrder, SplitterDrag};
pub use library::LibraryState;

use crate::app::HostCaps;
use crate::scene::camera::OrbitCamera;
use crate::scene::viewport::SceneViewport;
use crate::ui::icons::StudioIcon;

/// The brand the C++ editor writes in its menu bar and About.
pub const BRAND: &str = "BeschleunigerBallett";

/// One press of the particles' Step: a frame at 60 Hz.
pub const PARTICLE_STEP_S: f32 = 1.0 / 60.0;

/// The outliner's objects; each opens one inspector tab.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SceneObject {
    Model,
    Sun,
    Camera,
    Skybox,
    Clouds,
    Renderer,
}

impl SceneObject {
    pub const ALL: [Self; 6] = [
        Self::Model,
        Self::Sun,
        Self::Camera,
        Self::Skybox,
        Self::Clouds,
        Self::Renderer,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Model => "Model",
            Self::Sun => "Sun",
            Self::Camera => "Camera",
            Self::Skybox => "Skybox",
            Self::Clouds => "Clouds",
            Self::Renderer => "Renderer",
        }
    }

    pub fn icon(self) -> StudioIcon {
        match self {
            Self::Model => StudioIcon::Cube,
            Self::Sun => StudioIcon::Sun,
            Self::Camera => StudioIcon::Camera,
            Self::Skybox => StudioIcon::Mountain,
            Self::Clouds => StudioIcon::Cloud,
            Self::Renderer => StudioIcon::Layers,
        }
    }

    /// The C++ `inspectorTabFor`: the sky's two objects share one tab.
    pub fn tab(self) -> InspectorTab {
        match self {
            Self::Model => InspectorTab::Model,
            Self::Sun => InspectorTab::Sun,
            Self::Camera => InspectorTab::Camera,
            Self::Skybox | Self::Clouds => InspectorTab::Sky,
            Self::Renderer => InspectorTab::Renderer,
        }
    }
}

/// The inspector's tabs, in the C++ order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum InspectorTab {
    Model,
    Sun,
    Camera,
    Sky,
    Renderer,
}

impl InspectorTab {
    pub const ALL: [Self; 5] = [
        Self::Model,
        Self::Sun,
        Self::Camera,
        Self::Sky,
        Self::Renderer,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Model => "Model",
            Self::Sun => "Sun",
            Self::Camera => "Camera",
            Self::Sky => "Sky",
            Self::Renderer => "Renderer",
        }
    }

    /// The object a click on the tab selects.
    pub fn primary(self) -> SceneObject {
        match self {
            Self::Model => SceneObject::Model,
            Self::Sun => SceneObject::Sun,
            Self::Camera => SceneObject::Camera,
            Self::Sky => SceneObject::Skybox,
            Self::Renderer => SceneObject::Renderer,
        }
    }
}

/// What the editor asks of the host; the expensive or shell-side work happens there, after the pass.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EditorAction {
    Quit,
    Screenshot,
    SaveHdr,
    ReloadShaders,
    /// Load this library row; the scene on screen stays until it is ready.
    LoadModel(usize),
    /// Back to the loaded scene's start view, with clip planes and fly speed for its size.
    FrameScene,
    /// Save the camera, the sun and the mode as another view of the scene.
    SaveView,
    /// Show this row of [`SceneStatus::views`].
    ShowView(usize),
    RemoveView(usize),
    /// Start the flight through the views, or end the one there is.
    ToggleFlight,
    /// Pick the part of the model this ray meets first, or none.
    Pick(Ray),
    /// Take the settings a step back.
    Undo,
    /// Take the step again that [`Self::Undo`] took back.
    Redo,
    /// Begin every emitter's births over, with nobody alive.
    RestartParticles,
    /// Move the particles on by [`PARTICLE_STEP_S`], paused or not.
    StepParticles,
    /// Keep every setting that is no scene's, and the layout, for the next start.
    SavePreferences,
    /// Remove what [`Self::SavePreferences`] kept.
    ForgetPreferences,
    /// Restart the viewer on this row of [`DeviceInfo::adapters`].
    UseAdapter(usize),
}

/// One pass's result: where the scene shows through, and what to do.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EditorOutput {
    /// The free rect between the docks; the whole frame while the editor is hidden.
    pub viewport: SceneViewport,
    pub actions: Vec<EditorAction>,
    /// A handle over the scene has the pointer, so the camera lets go of it.
    pub holds_pointer: bool,
}

/// What the editor reads and edits in one pass.
pub struct EditorContext<'a> {
    pub settings: &'a mut RendererSettings,
    pub camera: &'a mut OrbitCamera,
    /// The fly camera's world units per second.
    pub fly_speed: &'a mut f32,
    pub stats: &'a SceneStats,
    pub frames: &'a FrameHistory,
    pub device: &'a DeviceInfo,
    pub model: Option<&'a ModelSource>,
    pub scene: SceneStatus<'a>,
    pub caps: HostCaps,
    /// The output's size in physical pixels.
    pub surface_px: [u32; 2],
}

/// The floating windows' open flags.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Windows {
    about: bool,
    style: bool,
    inspection: bool,
}

/// The editor's own state; everything it edits lives in the [`EditorContext`].
#[derive(Debug)]
pub struct Editor {
    visible: bool,
    pub prefs: DockPrefs,
    /// The scene, inspector and profiler splitters.
    drags: [SplitterDrag; 3],
    selection: SceneObject,
    windows: Windows,
    profiler_tab: usize,
    library: LibraryState,
    /// The layout Reset layout returns to: the C++ one natively, [`DockPrefs::web`] in a browser.
    default_prefs: DockPrefs,
    /// What this pass asks of the host, handed out with its output.
    actions: Vec<EditorAction>,
    /// The last pass folded the bar into one menu and the docks into [`Self::sheet`].
    compact: bool,
    /// The dock a compact editor shows over the scene, if any.
    sheet: Option<Sheet>,
    /// The context carries [`theme::touch_style`]; set from the host's pointer, once.
    ///
    /// [`theme::touch_style`]: crate::ui::theme::touch_style
    touch_sized: bool,
    /// The compact bar's Menu button as the last pass laid it out, in points; 0 when docked.
    menu_height: f32,
    tools: SceneTools,
    /// The row of the scene's lights whose values the Model tab shows.
    light: usize,
    /// The emitter whose values the Model tab shows.
    emitter: usize,
}

impl Default for Editor {
    fn default() -> Self {
        Self {
            visible: true,
            prefs: DockPrefs::default(),
            drags: [SplitterDrag::default(); 3],
            selection: SceneObject::Model,
            windows: Windows::default(),
            profiler_tab: 0,
            library: LibraryState::default(),
            default_prefs: DockPrefs::default(),
            actions: Vec::new(),
            compact: false,
            sheet: None,
            touch_sized: false,
            menu_height: 0.0,
            tools: SceneTools::default(),
            light: 0,
            emitter: 0,
        }
    }
}

impl Editor {
    pub fn is_visible(&self) -> bool {
        self.visible
    }

    pub fn set_visible(&mut self, visible: bool) {
        if visible && !self.visible {
            self.library.scroll_to_loaded();
        }
        self.visible = visible;
    }

    /// Makes `prefs` the layout and what Reset layout returns to.
    pub fn set_layout(&mut self, prefs: DockPrefs) {
        self.default_prefs = prefs.clone();
        self.prefs = prefs;
    }

    /// The profiler shows its Memory tab, whose report the host reads only then.
    pub fn shows_memory(&self) -> bool {
        let docked = !self.compact && self.prefs.show_profiler;
        let open = docked || self.sheet == Some(Sheet::Profiler);
        self.visible && open && self.profiler_tab == profiler::MEMORY_TAB
    }

    pub fn selection(&self) -> SceneObject {
        self.selection
    }

    /// Selects `object` in the outliner, which opens its inspector tab, on a phone as the sheet.
    pub fn select(&mut self, object: SceneObject) {
        self.selection = object;
        self.prefs.show_inspector = true;
        if self.compact {
            self.sheet = Some(Sheet::Inspector);
        }
    }

    /// The last pass laid out for a phone: one menu, the docks as a sheet over the scene.
    pub fn is_compact(&self) -> bool {
        self.compact
    }

    /// The dock a compact editor shows over the scene.
    pub fn sheet(&self) -> Option<Sheet> {
        self.sheet
    }

    pub fn open_sheet(&mut self, sheet: Option<Sheet>) {
        self.sheet = sheet;
    }

    /// The rows and buttons are finger-sized.
    pub fn is_touch_sized(&self) -> bool {
        self.touch_sized
    }

    /// How high the last pass laid out the compact bar's Menu button, in points; 0 when docked.
    pub fn menu_height(&self) -> f32 {
        self.menu_height
    }

    pub fn show_about(&mut self) {
        self.windows.about = true;
    }

    pub fn hide_about(&mut self) {
        self.windows.about = false;
    }

    pub fn about_open(&self) -> bool {
        self.windows.about
    }

    /// Read before the pass: Esc quits only when nothing had focus and no menu or modal was open.
    pub fn esc_armed(&self, ctx: &Context) -> bool {
        !ctx.egui_wants_keyboard_input() && !egui::Popup::is_any_open(ctx) && !self.windows.about
    }

    /// The default dock sizes, every dock shown, the UI at 100 %.
    pub fn reset_layout(&mut self, ctx: &Context) {
        self.prefs = self.default_prefs.clone();
        ctx.set_zoom_factor(1.0);
    }

    /// The docks and the UI's scale as the user has them.
    pub fn layout(&self, ctx: &Context) -> LayoutSettings {
        self.prefs.kept(ctx.zoom_factor())
    }

    /// Lays the docks out as the user keeps them; Reset layout still returns to the program's own.
    pub fn restore_layout(&mut self, layout: &LayoutSettings, ctx: &Context) {
        self.prefs = DockPrefs::of(layout, self.prefs.drop_order);
        ctx.set_zoom_factor(layout.ui_scale);
    }

    /// One pass: keys, bars, docks, splitters, the chip and the floating windows; the root's leftover rect is the scene.
    pub fn show(
        &mut self,
        ui: &mut Ui,
        cx: &mut EditorContext<'_>,
        esc_armed: bool,
    ) -> EditorOutput {
        let was_visible = self.visible;
        self.size_for(ui, cx.caps.touch);
        self.actions = keys::shortcuts(ui.ctx(), esc_armed, cx.caps, &mut self.visible);
        if self.visible && !was_visible {
            self.library.scroll_to_loaded();
        }
        let frame = ui.ctx().viewport_rect();
        if !self.visible || ui.available_rect_before_wrap().area() <= 0.0 {
            self.hidden(ui.ctx());
            return EditorOutput {
                viewport: SceneViewport::FULL,
                actions: std::mem::take(&mut self.actions),
                holds_pointer: false,
            };
        }
        self.compact = layout::is_compact(frame.size(), cx.caps.touch);
        self.menu_height = 0.0;
        if self.compact {
            compact::menu_bar(ui, self, cx);
        } else {
            menu_bar::show(ui, self, cx);
        }
        status_bar::show(ui, cx);
        let scene = if self.compact {
            // No splitter shows, so none may keep a drag for the docked layout to resume.
            self.drags = [SplitterDrag::default(); 3];
            let scene = ui.available_rect_before_wrap();
            compact::sheet(ui, self, cx, scene);
            scene
        } else {
            self.docks(ui, cx)
        };
        let holds_pointer = scene_tools::show(ui, self, cx, scene);
        chip::paint(ui, scene, cx);
        windows::show(ui.ctx(), self, cx);
        EditorOutput {
            viewport: layout::viewport_of(scene, frame),
            actions: std::mem::take(&mut self.actions),
            holds_pointer,
        }
    }

    /// A finger's style once the host says its pointer is one; egui's areas and menus read the context's, the bars this pass's.
    fn size_for(&mut self, ui: &mut Ui, touch: bool) {
        if touch == self.touch_sized {
            return;
        }
        self.touch_sized = touch;
        let style = crate::ui::theme::style_for(touch);
        ui.ctx().set_style_of(egui::Theme::Dark, style.clone());
        ui.set_style(style);
    }

    /// A hidden editor holds no focus and no drag, so neither resumes when it comes back.
    fn hidden(&mut self, ctx: &Context) {
        self.drags = [SplitterDrag::default(); 3];
        self.windows.about = false;
        self.tools.let_go();
        ctx.memory_mut(|memory| {
            if let Some(focused) = memory.focused() {
                memory.surrender_focus(focused);
            }
        });
    }

    /// The docks in the C++ order, then their splitters; returns the scene rect they leave.
    fn docks(&mut self, ui: &mut Ui, cx: &mut EditorContext<'_>) -> Rect {
        let inner = ui.available_rect_before_wrap();
        let plan = DockPlan::new(inner.size(), &self.prefs, ui.ctx().pixels_per_point());
        if let Some(width) = plan.scene {
            docks::dock(ui, docks::Side::Left, width, |ui| {
                outliner::show(ui, self, cx)
            });
        }
        if let Some(width) = plan.inspector {
            docks::dock(ui, docks::Side::Right, width, |ui| {
                inspector::show(ui, self, cx)
            });
        }
        if let Some(height) = plan.profiler {
            docks::dock(ui, docks::Side::Bottom, height, |ui| {
                profiler::show(ui, self, cx)
            });
        }
        let scene = plan.scene_in(inner);
        docks::splitters(ui.ctx(), self, &plan, scene);
        scene
    }
}

#[cfg(test)]
mod tests;
