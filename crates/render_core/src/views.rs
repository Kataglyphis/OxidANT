//! Named views of a scene, saved and flown through by both renderers: one JSON file, each camera a place and two angles.

use glam::Vec3;
use serde::{Deserialize, Serialize};

use crate::orbit_camera::OrbitCamera;

/// The version this build writes, and the newest it reads.
pub const VERSION: u32 = 1;

/// Straight up or down has no yaw.
pub(crate) const PITCH_LIMIT_DEG: f32 = 89.0;

/// Views of one scene in the order a flythrough visits them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ViewFile {
    pub version: u32,
    /// The model the views were saved in: a note for the reader, nobody loads it from here.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub scene: String,
    pub views: Vec<View>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct View {
    pub name: String,
    pub camera: ViewCamera,
    /// Without one the scene's own sun, or the editor's, stays.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sun: Option<ViewSun>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<ViewMode>,
    /// How long a flythrough takes to get here from the view before.
    #[serde(default = "default_seconds")]
    pub seconds: f32,
}

fn default_seconds() -> f32 {
    View::SECONDS
}

/// A free camera: it looks along (cos yaw cos pitch, sin pitch, sin yaw cos pitch).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ViewCamera {
    pub eye: [f32; 3],
    pub yaw_deg: f32,
    pub pitch_deg: f32,
    pub fov_y_deg: f32,
    pub near: f32,
    pub far: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ViewSun {
    /// From the scene to the sun, of any length but none.
    pub toward: [f32; 3],
}

/// The four ways either renderer draws a scene.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ViewMode {
    #[default]
    Forward,
    Deferred,
    RayTraced,
    PathTraced,
}

impl ViewMode {
    pub const ALL: [Self; 4] = [
        Self::Forward,
        Self::Deferred,
        Self::RayTraced,
        Self::PathTraced,
    ];

    /// The mode's name in a file and on a command line.
    pub fn name(self) -> &'static str {
        match self {
            Self::Forward => "forward",
            Self::Deferred => "deferred",
            Self::RayTraced => "raytraced",
            Self::PathTraced => "pathtraced",
        }
    }

    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|mode| mode.name() == name)
    }
}

/// What a model's file goes by, in both editors and for its views: its folder and its stem, such as `Dinosaurs/dinosaurs`.
pub fn scene_name(path: &str) -> String {
    // Split by hand: the C++ engine's Windows scans hold both slashes, and `Path` knows only its own system's.
    let mut parts = path
        .rsplit(['/', '\\'])
        .filter(|part| !part.is_empty() && *part != ".");
    let file = parts.next().unwrap_or_default();
    let stem = match file.rfind('.') {
        Some(dot) if dot > 0 => &file[..dot],
        _ => file,
    };
    // A drive and the way up are places, not names.
    match parts.next() {
        Some(folder) if folder != ".." && !folder.ends_with(':') => format!("{folder}/{stem}"),
        _ => stem.to_owned(),
    }
}

/// What a scene's views are filed under: its name in lower case without a model's extension, a dash for what is no
/// letter or digit.
pub fn file_stem(scene: &str) -> String {
    let lower = scene.to_lowercase();
    let stem = [".gltf", ".glb", ".obj"]
        .iter()
        .find_map(|extension| lower.strip_suffix(extension))
        .unwrap_or(&lower);
    let words: Vec<&str> = stem
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .collect();
    match words[..] {
        [] => "scene".to_owned(),
        _ => words.join("-"),
    }
}

impl ViewFile {
    /// A file of this build's version.
    pub fn new(scene: impl Into<String>, views: Vec<View>) -> Self {
        Self {
            version: VERSION,
            scene: scene.into(),
            views,
        }
    }

    /// Reads a file; the error names the view and the field that no renderer could draw.
    pub fn parse(text: &str) -> Result<Self, String> {
        #[derive(Deserialize)]
        struct Header {
            version: u32,
        }
        // The version first: a newer file's unknown field would hide the reason.
        let Header { version } = serde_json::from_str(text).map_err(|err| err.to_string())?;
        if version == 0 || version > VERSION {
            return Err(format!(
                "version {version}, and this build reads up to {VERSION}"
            ));
        }
        let file: Self = serde_json::from_str(text).map_err(|err| err.to_string())?;
        for (i, view) in file.views.iter().enumerate() {
            view.check().map_err(|problem| match view.name.as_str() {
                "" => format!("view {i}: {problem}"),
                name => format!("view {name:?}: {problem}"),
            })?;
            if file.views[..i].iter().any(|other| other.name == view.name) {
                return Err(format!("two views are named {:?}", view.name));
            }
        }
        Ok(file)
    }

    /// The file's text, or why it has none: a value that is not finite has no JSON.
    pub fn to_json(&self) -> Result<String, String> {
        for view in &self.views {
            view.check()
                .map_err(|problem| format!("view {:?}: {problem}", view.name))?;
        }
        let text = serde_json::to_string_pretty(self).map_err(|err| err.to_string())?;
        Ok(text + "\n")
    }

    /// The view `name`, or the first one for an empty name; the error lists the names there are.
    pub fn find(&self, name: &str) -> Result<&View, String> {
        let found = if name.is_empty() {
            self.views.first()
        } else {
            self.views.iter().find(|view| view.name == name)
        };
        found.ok_or_else(|| {
            let names: Vec<&str> = self.views.iter().map(|view| view.name.as_str()).collect();
            match names[..] {
                [] => "the file holds no view".to_owned(),
                _ => format!("no view {name:?}, only {}", names.join(", ")),
            }
        })
    }

    /// `stem`, or `stem 2`, `stem 3` and on: the first of them no view has.
    pub fn free_name(&self, stem: &str) -> String {
        let taken = |name: &str| self.views.iter().any(|view| view.name == name);
        let mut name = stem.to_owned();
        let mut n = 2;
        while taken(&name) {
            name = format!("{stem} {n}");
            n += 1;
        }
        name
    }
}

impl View {
    /// What a flythrough takes to reach a view that names no time.
    pub const SECONDS: f32 = 3.0;

    /// The view at `address`, a file or `file#name`; without a name the file's first.
    pub fn load(address: &str) -> Result<Self, String> {
        let (file, name) = address.rsplit_once('#').unwrap_or((address, ""));
        let text = std::fs::read_to_string(file).map_err(|err| format!("{file}: {err}"))?;
        ViewFile::parse(&text)
            .and_then(|views| views.find(name).cloned())
            .map_err(|problem| format!("{file}: {problem}"))
    }

    /// What keeps the view from being drawn, if anything does.
    fn check(&self) -> Result<(), String> {
        let camera = &self.camera;
        let numbers = [
            ("camera.yaw_deg", camera.yaw_deg),
            ("camera.pitch_deg", camera.pitch_deg),
            ("camera.fov_y_deg", camera.fov_y_deg),
            ("camera.near", camera.near),
            ("camera.far", camera.far),
            ("seconds", self.seconds),
        ];
        let sun = self.sun.map_or([0.0; 3], |sun| sun.toward);
        let triples = [("camera.eye", camera.eye), ("sun.toward", sun)];
        let triples = triples
            .iter()
            .flat_map(|(name, xyz)| xyz.map(|v| (*name, v)));
        if let Some((name, _)) = numbers
            .into_iter()
            .chain(triples)
            .find(|(_, v)| !v.is_finite())
        {
            return Err(format!("{name} is not a finite number"));
        }
        let rules = [
            (!self.name.is_empty(), "it has no name"),
            (
                camera.pitch_deg.abs() <= 90.0,
                "camera.pitch_deg is past straight up or down",
            ),
            (
                (1.0..=170.0).contains(&camera.fov_y_deg),
                "camera.fov_y_deg is not within 1 to 170",
            ),
            (camera.near > 0.0, "camera.near is not above 0"),
            (
                camera.far > camera.near,
                "camera.far is not past camera.near",
            ),
            (self.seconds > 0.0, "seconds is not above 0"),
            (
                self.sun.is_none() || Vec3::from(sun).length_squared() > 0.0,
                "sun.toward points nowhere",
            ),
        ];
        match rules.iter().find(|(holds, _)| !holds) {
            Some((_, problem)) => Err((*problem).to_owned()),
            None => Ok(()),
        }
    }
}

impl ViewCamera {
    /// Where `camera` stands and looks; its dock rectangle is the window's and not the view's.
    pub fn of_orbit(camera: &OrbitCamera) -> Self {
        Self {
            eye: camera.eye().to_array(),
            yaw_deg: wrapped(camera.yaw_deg + 180.0),
            pitch_deg: -camera.pitch_deg.clamp(-PITCH_LIMIT_DEG, PITCH_LIMIT_DEG),
            fov_y_deg: camera.fov_y_deg,
            near: camera.near,
            far: camera.far,
        }
    }

    /// The direction it looks in.
    pub fn front(&self) -> Vec3 {
        let (yaw, pitch) = (self.yaw_deg.to_radians(), self.pitch().to_radians());
        Vec3::new(
            yaw.cos() * pitch.cos(),
            pitch.sin(),
            yaw.sin() * pitch.cos(),
        )
    }

    pub(crate) fn pitch(&self) -> f32 {
        self.pitch_deg.clamp(-PITCH_LIMIT_DEG, PITCH_LIMIT_DEG)
    }

    /// The orbit that sees the same, its target `radius` ahead; `like` keeps what a view does not hold.
    pub fn orbit(&self, radius: f32, like: &OrbitCamera) -> OrbitCamera {
        OrbitCamera {
            target: Vec3::from(self.eye) + radius * self.front(),
            radius,
            yaw_deg: self.yaw_deg + 180.0,
            pitch_deg: -self.pitch(),
            fov_y_deg: self.fov_y_deg,
            near: self.near,
            far: self.far,
            ..like.clone()
        }
    }
}

/// `degrees` within half a turn of 0.
pub(crate) fn wrapped(degrees: f32) -> f32 {
    let turned = (degrees + 180.0).rem_euclid(360.0) - 180.0;
    if turned == -180.0 {
        180.0
    } else {
        turned
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) fn view(name: &str, eye: [f32; 3], yaw_deg: f32) -> View {
        View {
            name: name.to_owned(),
            camera: ViewCamera {
                eye,
                yaw_deg,
                pitch_deg: -10.0,
                fov_y_deg: 45.0,
                near: 0.1,
                far: 500.0,
            },
            sun: None,
            mode: None,
            seconds: 2.0,
        }
    }

    fn gate() -> View {
        View {
            sun: Some(ViewSun {
                toward: [0.5, 1.0, 0.0],
            }),
            mode: Some(ViewMode::PathTraced),
            ..view("the gate", [0.0, 6.0, 26.0], -90.0)
        }
    }

    #[test]
    fn a_file_reads_back_as_it_was_written() {
        let file = ViewFile::new(
            "Colosseum",
            vec![gate(), view("above", [1.5, 90.0, 0.0], 0.0)],
        );
        let text = file.to_json().unwrap();
        assert_eq!(ViewFile::parse(&text).unwrap(), file);
        assert!(text.contains(r#""mode": "pathtraced""#) && text.ends_with("}\n"));
        assert_eq!(
            text.matches("sun").count(),
            1,
            "what a view leaves open is not written"
        );
    }

    #[test]
    fn a_short_file_takes_the_defaults() {
        let text = r#"{"version":1,"views":[{"name":"a","camera":
            {"eye":[0,1,2],"yaw_deg":3,"pitch_deg":4,"fov_y_deg":50,"near":0.1,"far":9}}]}"#;
        let file = ViewFile::parse(text).unwrap();
        assert_eq!((file.scene.as_str(), file.views[0].seconds), ("", 3.0));
        assert_eq!((file.views[0].sun, file.views[0].mode), (None, None));
    }

    #[test]
    fn a_file_no_renderer_could_draw_names_the_view_and_the_field() {
        let broken = |change: &dyn Fn(&mut View)| {
            let mut file =
                ViewFile::new("", vec![view("a", [0.0; 3], 0.0), view("b", [1.0; 3], 0.0)]);
            change(&mut file.views[1]);
            // Written without the check, as a person's editor would.
            let text = serde_json::to_string(&file).unwrap();
            ViewFile::parse(&text).unwrap_err()
        };
        type Change = fn(&mut View);
        let cases: [(Change, &str); 9] = [
            (
                |v| v.camera.near = 0.0,
                r#"view "b": camera.near is not above 0"#,
            ),
            (
                |v| v.camera.far = 0.1,
                r#"view "b": camera.far is not past"#,
            ),
            (
                |v| v.camera.fov_y_deg = 180.0,
                r#"view "b": camera.fov_y_deg"#,
            ),
            (
                |v| v.camera.pitch_deg = -91.0,
                r#"view "b": camera.pitch_deg"#,
            ),
            (|v| v.seconds = 0.0, r#"view "b": seconds"#),
            (
                |v| v.sun = Some(ViewSun { toward: [0.0; 3] }),
                r#"view "b": sun.toward"#,
            ),
            (|v| v.name = String::new(), "view 1: it has no name"),
            (|v| v.name = "a".to_owned(), r#"two views are named "a""#),
            (|v| v.camera.eye[1] = f32::NAN, "null"),
        ];
        for (change, want) in cases {
            let problem = broken(&change);
            assert!(problem.contains(want), "{problem} is not {want}");
        }
    }

    #[test]
    fn text_that_is_no_view_file_is_refused_with_its_reason() {
        for (text, want) in [
            ("", "EOF"),
            ("[]", "invalid length 0"),
            (r#"{"views":[]}"#, "missing field `version`"),
            (r#"{"version":0,"views":[]}"#, "version 0"),
            (
                r#"{"version":2,"views":[],"look":3}"#,
                "version 2, and this build reads up to 1",
            ),
            (
                r#"{"version":1,"views":[],"look":3}"#,
                "unknown field `look`",
            ),
            (r#"{"version":1}"#, "missing field `views`"),
        ] {
            let problem = ViewFile::parse(text).unwrap_err();
            assert!(problem.contains(want), "{text}: {problem}");
        }
    }

    #[test]
    fn a_view_that_is_not_finite_is_not_written() {
        for change in [
            (|v: &mut View| v.camera.far = f32::INFINITY) as fn(&mut View),
            |v| v.camera.eye[2] = f32::NAN,
            |v| {
                v.sun = Some(ViewSun {
                    toward: [f32::NAN, 0.0, 0.0],
                })
            },
        ] {
            let mut file = ViewFile::new("", vec![view("a", [0.0; 3], 0.0)]);
            change(&mut file.views[0]);
            let problem = file.to_json().unwrap_err();
            assert!(problem.contains("is not a finite number"), "{problem}");
        }
    }

    #[test]
    fn a_view_is_found_by_its_name_and_a_free_name_is_taken_by_none() {
        let file = ViewFile::new(
            "",
            vec![view("a", [0.0; 3], 0.0), view("a 2", [1.0; 3], 0.0)],
        );
        assert_eq!(file.find("").unwrap().name, "a");
        assert_eq!(file.find("a 2").unwrap().camera.eye, [1.0; 3]);
        assert_eq!(file.find("c").unwrap_err(), r#"no view "c", only a, a 2"#);
        let empty = ViewFile::new("", Vec::new());
        assert_eq!(empty.find("").unwrap_err(), "the file holds no view");
        assert_eq!(file.free_name("a"), "a 3");
        assert_eq!(file.free_name("b"), "b");
    }

    #[test]
    fn a_mode_is_named_as_its_file_names_it() {
        for mode in ViewMode::ALL {
            let written = serde_json::to_string(&mode).unwrap();
            assert_eq!(written, format!("{:?}", mode.name()));
            assert_eq!(ViewMode::named(mode.name()), Some(mode));
        }
        assert_eq!(ViewMode::named("Forward"), None);
    }

    #[test]
    fn a_scene_goes_by_its_files_folder_and_stem_wherever_the_file_lies() {
        for (path, name) in [
            ("Models/Dinosaurs/dinosaurs.obj", "Dinosaurs/dinosaurs"),
            ("Models/plane.obj", "Models/plane"),
            ("Models/A/B/c.gltf", "B/c"),
            (
                "/tmp/some folder/The Arena.v2.glb",
                "some folder/The Arena.v2",
            ),
            // Windows' own, and a scan that mixes both slashes.
            ("C:\\scenes\\arena.obj", "scenes/arena"),
            ("Models\\Dinosaurs/dinosaurs.obj", "Dinosaurs/dinosaurs"),
            ("Models//.//plane.obj", "Models/plane"),
            // No folder to name.
            ("cube.glb", "cube"),
            ("./cube.glb", "cube"),
            ("../cube.glb", "cube"),
            ("/cube.glb", "cube"),
            ("C:\\cube.glb", "cube"),
            // No extension, and nothing at all.
            ("Models/.hidden", "Models/.hidden"),
            ("", ""),
        ] {
            assert_eq!(scene_name(path), name, "{path}");
        }
    }

    #[test]
    fn a_scene_is_filed_under_a_name_every_system_can_store() {
        for (scene, stem) in [
            ("Colosseum", "colosseum"),
            ("cube_on_plane.GLTF", "cube-on-plane"),
            ("Résidence / Haus 2.obj", "résidence-haus-2"),
            ("../../etc", "etc"),
            ("..", "scene"),
            ("", "scene"),
        ] {
            assert_eq!(file_stem(scene), stem);
        }
    }

    #[test]
    fn an_address_picks_a_view_of_a_file() {
        let dir = std::env::temp_dir().join(format!("kataglyphis-views-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("two.json");
        let file = ViewFile::new("", vec![gate(), view("above", [1.0; 3], 0.0)]);
        std::fs::write(&path, file.to_json().unwrap()).unwrap();
        let path = path.to_str().unwrap();
        assert_eq!(View::load(path).unwrap(), file.views[0]);
        assert_eq!(View::load(&format!("{path}#above")).unwrap(), file.views[1]);
        let unknown = View::load(&format!("{path}#below")).unwrap_err();
        assert!(unknown.starts_with(path) && unknown.contains("only the gate, above"));
        std::fs::write(path, "{").unwrap();
        assert!(View::load(path).unwrap_err().contains("EOF"));
        std::fs::remove_dir_all(&dir).unwrap();
        assert!(View::load(path).unwrap_err().starts_with(path));
    }

    #[test]
    fn an_orbit_and_its_view_see_the_same() {
        for (yaw_deg, pitch_deg) in [(45.0, 25.0), (-170.0, -40.0), (400.0, 95.0), (0.0, 0.0)] {
            let orbit = OrbitCamera {
                target: Vec3::new(1.0, 2.0, 3.0),
                radius: 7.0,
                yaw_deg,
                pitch_deg,
                ..OrbitCamera::default()
            };
            let view = ViewCamera::of_orbit(&orbit);
            assert!(view.yaw_deg.abs() <= 180.0 && view.pitch_deg.abs() <= 89.0);
            let back = view.orbit(3.0, &orbit);
            assert!(back.eye().abs_diff_eq(orbit.eye(), 1e-4));
            assert!(back
                .view_projection(1.5)
                .abs_diff_eq(orbit.view_projection(1.5), 1e-3));
        }
    }
}
