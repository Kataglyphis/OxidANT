"""The f64 model of hdr_display.slang: highlights above paper white, and the editor over the picture."""
from shader_model import Real, Vec, real, rmax, rmin, visit
from shader_model_post import srgb_to_linear

HDR_KNEE = 0.5


def hdr_highlights(mapped: Vec, peak: Real) -> Vec:
    brightest = rmax(mapped.x, rmax(mapped.y, mapped.z))
    if peak.v <= 1.0 or brightest.v <= HDR_KNEE:
        visit("the SDR picture")
        return mapped
    visit("a highlight")
    room = (peak - HDR_KNEE) / (1.0 - HDR_KNEE)
    t = rmin((brightest - HDR_KNEE) / (1.0 - HDR_KNEE), real(1.0))
    if t.v >= 1.0:
        visit("the peak")
    shown = HDR_KNEE + (1.0 - HDR_KNEE) * t * room / (room - (room - 1.0) * t)
    return mapped * (shown / brightest)


def hdr_surface(scene: Vec, ui: Vec, coverage: Real, white: Real) -> Vec:
    encoded = ui + scene * (1.0 - coverage)
    if white.v <= 0.0:
        visit("a surface of codes")
        return encoded
    visit("a linear surface")
    return srgb_to_linear(encoded) * white
