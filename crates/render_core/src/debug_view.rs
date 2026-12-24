//! The debug views both renderers draw in place of the lit picture: a value lighting reads of a surface, or its edges.

use glam::Vec3;

/// What a frame shows. The values are `debug_view.slang`'s `DEBUG_VIEW_*` and the bridge's: a new view takes the next.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum DebugView {
    /// The lit picture.
    #[default]
    Off = 0,
    BaseColor = 1,
    Normal = 2,
    Roughness = 3,
    Metallic = 4,
    Emissive = 5,
    Occlusion = 6,
    DielectricReflectance = 7,
    Depth = 8,
    ShadowCascades = 9,
    Wireframe = 10,
}

impl DebugView {
    /// The editor's order, which is the values'.
    pub const ALL: [Self; 11] = [
        Self::Off,
        Self::BaseColor,
        Self::Normal,
        Self::Roughness,
        Self::Metallic,
        Self::Emissive,
        Self::Occlusion,
        Self::DielectricReflectance,
        Self::Depth,
        Self::ShadowCascades,
        Self::Wireframe,
    ];

    /// The editor's label, the name a command line takes, and what the view shows.
    fn texts(self) -> [&'static str; 3] {
        match self {
            Self::Off => ["Off", "off", "The lit picture"],
            Self::BaseColor => [
                "Base colour",
                "base-color",
                "Texture times factor times vertex colour, unlit",
            ],
            Self::Normal => [
                "Normal",
                "normal",
                "The shading normal in world space: X, Y and Z as red, green and blue, 0 at half",
            ],
            Self::Roughness => [
                "Roughness",
                "roughness",
                "Black is a mirror, white is matte; raised where a pixel spans several normals",
            ],
            Self::Metallic => ["Metallic", "metallic", "White is a metal"],
            Self::Emissive => [
                "Emissive",
                "emissive",
                "The light a surface gives off; what is brighter than 1 shows as 1",
            ],
            Self::Occlusion => [
                "Occlusion",
                "occlusion",
                "The material's own occlusion map, not SSAO; white is open",
            ],
            Self::DielectricReflectance => [
                "Dielectric reflectance",
                "dielectric-reflectance",
                "What a non-metal reflects head on; plain glTF is 4 %, nearly black",
            ],
            Self::Depth => [
                "Depth",
                "depth",
                "White at the camera, black at the scene's far end",
            ],
            Self::ShadowCascades => [
                "Shadow cascades",
                "shadow-cascades",
                "The Sun's shadow map that covers a point: red, green, blue; grey for none",
            ],
            Self::Wireframe => [
                "Wireframe",
                "wireframe",
                "The triangles' edges over dark faces, of the level of detail that is drawn; glass has no faces",
            ],
        }
    }

    pub fn label(self) -> &'static str {
        self.texts()[0]
    }

    /// Lower case with dashes, which [`Self::named`] reads.
    pub fn name(self) -> &'static str {
        self.texts()[1]
    }

    /// One line on what the view shows, for a hover text.
    pub fn hint(self) -> &'static str {
        self.texts()[2]
    }

    /// The number the shaders and the C++ engine know the view by.
    pub fn value(self) -> u8 {
        self as u8
    }

    pub fn from_value(value: u8) -> Option<Self> {
        Self::ALL.into_iter().find(|view| view.value() == value)
    }

    /// The view called `name`, in either case.
    pub fn named(name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|view| view.name().eq_ignore_ascii_case(name))
    }

    /// Whether the frame shows something else than the lit picture.
    pub fn is_on(self) -> bool {
        self != Self::Off
    }
}

/// How far along `forward` the depth view reaches: to the far corner of the scene's box, and 1 without one ahead.
pub fn depth_reach(eye: Vec3, forward: Vec3, bounds: Option<(Vec3, Vec3)>) -> f32 {
    let reach = bounds.map_or(0.0, |(min, max)| {
        let far = Vec3::select(forward.cmpge(Vec3::ZERO), max, min);
        (far - eye).dot(forward)
    });
    if reach.is_finite() && reach > 0.0 {
        reach
    } else {
        1.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_values_are_the_order_and_stay_as_they_are() {
        for (index, view) in DebugView::ALL.into_iter().enumerate() {
            assert_eq!(usize::from(view.value()), index, "{view:?}");
            assert_eq!(DebugView::from_value(view.value()), Some(view));
        }
        assert_eq!(DebugView::from_value(11), None);
        assert_eq!(DebugView::BaseColor.value(), 1);
        assert_eq!(DebugView::Wireframe.value(), 10);
        assert_eq!(DebugView::default(), DebugView::Off);
    }

    #[test]
    fn every_view_has_its_own_texts_and_is_found_by_its_name() {
        let mut texts: Vec<&str> = Vec::new();
        for view in DebugView::ALL {
            assert_eq!(DebugView::named(view.name()), Some(view));
            assert_eq!(view.is_on(), view != DebugView::Off);
            texts.extend([view.label(), view.name(), view.hint()]);
        }
        texts.sort_unstable();
        texts.dedup();
        assert_eq!(texts.len(), 3 * DebugView::ALL.len());
        assert_eq!(DebugView::named("BASE-COLOR"), Some(DebugView::BaseColor));
        assert_eq!(DebugView::named("Base colour"), None, "a label is no name");
    }

    #[test]
    fn the_depth_view_reaches_the_far_corner_along_the_view() {
        let bounds = Some((Vec3::splat(-1.0), Vec3::new(1.0, 2.0, 3.0)));
        let eye = Vec3::new(0.0, 0.0, 5.0);
        assert_eq!(depth_reach(eye, Vec3::NEG_Z, bounds), 6.0);
        assert_eq!(depth_reach(eye, Vec3::Y, bounds), 2.0);
        let slanted = Vec3::new(0.6, 0.0, -0.8);
        assert!((depth_reach(eye, slanted, bounds) - 5.4).abs() < 1e-6);
        assert_eq!(
            depth_reach(eye, Vec3::Z, bounds),
            1.0,
            "all of it is behind"
        );
        assert_eq!(depth_reach(eye, Vec3::NEG_Z, None), 1.0);
        let endless = Some((Vec3::splat(f32::NEG_INFINITY), Vec3::ZERO));
        assert_eq!(depth_reach(eye, Vec3::NEG_Z, endless), 1.0);
    }
}
