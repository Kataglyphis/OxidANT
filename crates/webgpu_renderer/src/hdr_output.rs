//! How the window's surface takes colours above white. It is asked again before every configure: a window moves to
//! another display, the system's HDR mode goes on and off, and a driver refuses a format that it no longer offers.

use kataglyphis_render_core::hdr_display::HdrSurface;

use crate::render::hdr_present::HDR_FORMAT;

/// A surface format with the formats that it is viewed in.
type Format = (wgpu::TextureFormat, Vec<wgpu::TextureFormat>);

pub struct HdrOutput {
    adapter: wgpu::Adapter,
    /// What the surface presents without HDR.
    sdr: Format,
    offered: Option<HdrSurface>,
}

impl HdrOutput {
    /// For the surface that `config`, an SDR one, was made for.
    pub fn new(adapter: wgpu::Adapter, config: &wgpu::SurfaceConfiguration) -> Self {
        Self {
            adapter,
            sdr: (config.format, config.view_formats.clone()),
            offered: None,
        }
    }

    /// `None` where the display, the driver or the browser shows nothing above white.
    pub fn offered(&self) -> Option<HdrSurface> {
        self.offered
    }

    /// Asks the display again and makes `config` HDR if it is `wanted` and offered, else SDR; true if that changed it.
    pub fn fit(
        &mut self,
        surface: &wgpu::Surface<'_>,
        config: &mut wgpu::SurfaceConfiguration,
        wanted: bool,
    ) -> bool {
        let spaces = surface
            .get_capabilities(&self.adapter)
            .color_spaces(HDR_FORMAT);
        let shown = editor_keeps_codes(&self.sdr)
            && !is_sdr_display(&surface.display_hdr_info(&self.adapter));
        self.offered = hdr_surface(spaces, self.adapter.get_info().backend).filter(|_| shown);
        present(config, &self.sdr, self.offered.filter(|_| wanted))
    }
}

/// The last pass reads the editor's sRGB codes; an sRGB format without its linear twin gives it decoded colours.
fn editor_keeps_codes((format, views): &Format) -> bool {
    !format.is_srgb() || !views.is_empty()
}

/// Windows and browsers offer HDR colour spaces on SDR displays too, and clip them there. macOS answers with the
/// potential headroom: its current one is 1 until a window asks for more.
fn is_sdr_display(display: &wgpu::DisplayHdrInfo) -> bool {
    match display.headroom.and_then(|headroom| headroom.potential) {
        Some(potential) => potential <= 1.0,
        None => display.coarse.and_then(|coarse| coarse.high_dynamic_range) == Some(false),
    }
}

/// Linear scRGB before a browser's codes; a surface that has HDR10 alone counts as SDR.
fn hdr_surface(offered: wgpu::SurfaceColorSpaces, backend: wgpu::Backend) -> Option<HdrSurface> {
    if offered.contains(wgpu::SurfaceColorSpaces::EXTENDED_SRGB_LINEAR) {
        return Some(if backend == wgpu::Backend::Metal {
            HdrSurface::LinearPaperWhite
        } else {
            HdrSurface::Scrgb
        });
    }
    offered
        .contains(wgpu::SurfaceColorSpaces::EXTENDED_SRGB)
        .then_some(HdrSurface::Codes)
}

fn color_space(surface: HdrSurface) -> wgpu::SurfaceColorSpace {
    match surface {
        HdrSurface::Scrgb | HdrSurface::LinearPaperWhite => {
            wgpu::SurfaceColorSpace::ExtendedSrgbLinear
        }
        HdrSurface::Codes => wgpu::SurfaceColorSpace::ExtendedSrgb,
    }
}

/// `config` for `hdr`, or for `sdr` without it; true if that changed it.
fn present(
    config: &mut wgpu::SurfaceConfiguration,
    sdr: &Format,
    hdr: Option<HdrSurface>,
) -> bool {
    let ((format, views), space) = match hdr {
        Some(surface) => ((HDR_FORMAT, Vec::new()), color_space(surface)),
        None => (sdr.clone(), wgpu::SurfaceColorSpace::Auto),
    };
    if (config.format, config.color_space) == (format, space) {
        return false;
    }
    log::info!("Presenting {format:?} as {space:?}");
    (config.format, config.view_formats, config.color_space) = (format, views, space);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use wgpu::{Backend, SurfaceColorSpaces as Spaces, TextureFormat};

    #[test]
    fn a_surface_is_hdr_by_the_colour_spaces_it_offers() {
        let linear = Spaces::SRGB | Spaces::EXTENDED_SRGB_LINEAR;
        let scrgb = Some(HdrSurface::Scrgb);
        assert_eq!(hdr_surface(linear, Backend::Vulkan), scrgb);
        assert_eq!(hdr_surface(linear, Backend::Dx12), scrgb);
        assert_eq!(
            hdr_surface(linear, Backend::Metal),
            Some(HdrSurface::LinearPaperWhite)
        );
        let canvas = Spaces::SRGB | Spaces::EXTENDED_SRGB;
        assert_eq!(
            hdr_surface(canvas, Backend::BrowserWebGpu),
            Some(HdrSurface::Codes)
        );
        let sdr = Spaces::SRGB | Spaces::DISPLAY_P3 | Spaces::BT2100_PQ;
        assert_eq!(hdr_surface(sdr, Backend::Vulkan), None);
    }

    #[test]
    fn an_sdr_display_is_one_that_says_so() {
        let coarse = |high_dynamic_range| wgpu::DisplayHdrInfo {
            coarse: Some(wgpu::DisplayCoarseRange {
                high_dynamic_range,
                gamut: None,
            }),
            ..Default::default()
        };
        assert!(is_sdr_display(&coarse(Some(false))));
        assert!(!is_sdr_display(&coarse(Some(true))));
        assert!(!is_sdr_display(&coarse(None)), "no answer is no refusal");
        assert!(!is_sdr_display(&wgpu::DisplayHdrInfo::default()));
        // A Mac at rest: no headroom at this moment, but the panel has some.
        let mac = |potential| wgpu::DisplayHdrInfo {
            headroom: Some(wgpu::DisplayHeadroom {
                current: Some(1.0),
                potential: Some(potential),
                reference: None,
            }),
            ..coarse(Some(false))
        };
        assert!(!is_sdr_display(&mac(16.0)));
        assert!(is_sdr_display(&mac(1.0)));
    }

    #[test]
    fn the_editor_keeps_its_codes_where_a_linear_view_or_format_holds_them() {
        let (srgb, linear) = (TextureFormat::Bgra8UnormSrgb, TextureFormat::Bgra8Unorm);
        assert!(editor_keeps_codes(&(srgb, vec![linear])));
        assert!(editor_keeps_codes(&(linear, Vec::new())));
        assert!(!editor_keeps_codes(&(srgb, Vec::new())));
    }

    #[test]
    fn a_display_that_loses_hdr_gets_its_sdr_format_back() {
        let sdr: Format = (
            TextureFormat::Bgra8UnormSrgb,
            vec![TextureFormat::Bgra8Unorm],
        );
        let mut config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: sdr.0,
            color_space: wgpu::SurfaceColorSpace::Auto,
            width: 8,
            height: 8,
            present_mode: wgpu::PresentMode::Fifo,
            desired_maximum_frame_latency: 2,
            alpha_mode: wgpu::CompositeAlphaMode::Auto,
            view_formats: sdr.1.clone(),
        };
        let before = config.clone();
        assert!(!present(&mut config, &sdr, None), "SDR already");
        for (surface, space) in [
            (
                HdrSurface::Scrgb,
                wgpu::SurfaceColorSpace::ExtendedSrgbLinear,
            ),
            (HdrSurface::Codes, wgpu::SurfaceColorSpace::ExtendedSrgb),
        ] {
            assert!(present(&mut config, &sdr, Some(surface)));
            assert_eq!((config.format, config.color_space), (HDR_FORMAT, space));
            assert!(config.view_formats.is_empty());
            assert!(!present(&mut config, &sdr, Some(surface)), "HDR already");
        }
        assert!(present(&mut config, &sdr, None));
        assert_eq!(config, before);
    }
}
