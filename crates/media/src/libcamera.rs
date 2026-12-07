//! The Pi's CSI cameras through `libcamerasrc`, shared by the webcam engine and ObservANT (TP-W5.4).

use anyhow::{Context, Result};
use gstreamer as gst;
use gstreamer::prelude::*;

/// The element libcamera's GStreamer plugin registers.
pub const LIBCAMERA_SOURCE: &str = "libcamerasrc";

/// What `libcamerasrc` is asked for: the ISP scales cheaper than videoscale, and without `RGB` libcamera hands back raw
/// Bayer. A size or rate of 0 leaves that field to the camera.
pub fn libcamera_caps(width: u32, height: u32, fps: u32) -> gst::Caps {
    let mut caps = gst::Structure::builder("video/x-raw")
        .field("format", "RGB")
        .build();
    if width > 0 && height > 0 {
        caps.set("width", width as i32);
        caps.set("height", height as i32);
    }
    if fps > 0 {
        caps.set("framerate", gst::Fraction::new(fps as i32, 1));
    }
    gst::Caps::builder_full().structure(caps).build()
}

/// Whether `element` is a libcamera source, so it needs [`libcamera_caps`] after it.
pub fn is_libcamera(element: &gst::Element) -> bool {
    element
        .factory()
        .is_some_and(|factory| factory.name() == LIBCAMERA_SOURCE)
}

/// `source` and a capsfilter on [`libcamera_caps`] as one bin with a `src` pad, so a pipeline takes it as one source.
pub fn with_libcamera_caps(
    source: gst::Element,
    width: u32,
    height: u32,
    fps: u32,
) -> Result<gst::Element> {
    let filter = gst::ElementFactory::make("capsfilter")
        .property("caps", libcamera_caps(width, height, fps))
        .build()
        .context("capsfilter")?;
    let bin = gst::Bin::new();
    bin.add_many([&source, &filter])
        .context("the libcamera bin")?;
    source.link(&filter).context("libcamerasrc to its caps")?;
    let pad = filter
        .static_pad("src")
        .context("the capsfilter's src pad")?;
    let ghost = gst::GhostPad::with_target(&pad).context("the libcamera bin's src pad")?;
    bin.add_pad(&ghost).context("the libcamera bin's src pad")?;
    Ok(bin.upcast())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_caps_ask_the_isp_for_rgb_at_the_size_and_rate() {
        crate::ensure_gst_initialized().unwrap();
        let caps = libcamera_caps(640, 480, 15);
        let s = caps.structure(0).unwrap();
        assert_eq!(s.get::<&str>("format").unwrap(), "RGB");
        assert_eq!(
            (
                s.get::<i32>("width").unwrap(),
                s.get::<i32>("height").unwrap()
            ),
            (640, 480)
        );
        assert_eq!(
            s.get::<gst::Fraction>("framerate").unwrap(),
            gst::Fraction::new(15, 1)
        );
        let own = libcamera_caps(0, 0, 0);
        let s = own.structure(0).unwrap();
        assert!(!s.has_field("width") && !s.has_field("framerate"), "{own}");
    }

    #[test]
    fn a_stand_in_source_in_the_bin_is_one_source_with_its_caps() {
        crate::ensure_gst_initialized().unwrap();
        let source = gst::ElementFactory::make("videotestsrc").build().unwrap();
        assert!(!is_libcamera(&source));
        let bin = with_libcamera_caps(source, 320, 240, 10).unwrap();
        let caps = bin.static_pad("src").unwrap().query_caps(None);
        assert!(caps.is_fixed() || !caps.is_empty(), "{caps}");
        let s = caps.structure(0).unwrap();
        assert_eq!(
            (
                s.get::<&str>("format").unwrap(),
                s.get::<i32>("width").unwrap()
            ),
            ("RGB", 320)
        );
    }
}
