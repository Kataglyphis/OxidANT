"""The f64 model of the post chain's shared modules: exposure.slang's histogram and adaptation, bloom_filter.slang,
tonemappers.slang."""
import math

from shader_model import (
    M32,
    Model,
    Real,
    Vec,
    aces_tonemap,
    below,
    clamp,
    dot,
    each,
    f32,
    lerp,
    linear_to_srgb,
    pow_,
    real,
    rmax,
    rmin,
    visit,
)

# ---- common/exposure.slang ----

HISTOGRAM_BINS = 64
MIN_LOG_LUMINANCE = -10.0
MAX_LOG_LUMINANCE = 4.0
BLACK_THRESHOLD = 1e-6
EXPOSURE_KEY = 0.18


def log2(x: Real) -> Real:
    return Real(math.log2(x.v))


def exp2(x: Real) -> Real:
    return Real(math.pow(2.0, x.v))


def exp(x: Real) -> Real:
    return Real(math.exp(x.v))


def exposure_luminance(color: Vec) -> Real:
    return dot(color, Vec(0.2126, 0.7152, 0.0722))


def histogram_bin(lum: Real) -> int:
    if not lum.v > f32(BLACK_THRESHOLD):
        visit("black bin")
        return 0
    span = MAX_LOG_LUMINANCE - MIN_LOG_LUMINANCE
    raw = (log2(lum) - MIN_LOG_LUMINANCE) / span
    if raw.v < 0.0:
        visit("below the range")
    elif raw.v > 1.0:
        visit("above the range")
    scaled = clamp(raw, 0.0, 1.0) * float(HISTOGRAM_BINS - 2)
    # uint() truncates, so a device's log2 must not carry the value across an integer.
    fraction = scaled.v - math.floor(scaled.v)
    if 0.0 < scaled.v < float(HISTOGRAM_BINS - 2):
        Model.margins.append(("bin edge", min(fraction, 1.0 - fraction) / max(1.0, scaled.v)))
    return 1 + min(int(scaled.v), HISTOGRAM_BINS - 2)


def bin_luminance(bin_index: int) -> Real:
    if bin_index == 0:
        visit("bin 0")
        return Real(0.0)
    normalized = (Real(float(bin_index - 1)) + 0.5) / float(HISTOGRAM_BINS - 2)
    return exp2(MIN_LOG_LUMINANCE + normalized * (MAX_LOG_LUMINANCE - MIN_LOG_LUMINANCE))


def exposure_target_ev(log2_mean: Real) -> Real:
    return log2(real(EXPOSURE_KEY) / exp2(log2_mean))


def adapt_exposure_ev(current_ev: Real, target_ev: Real, dt: Real, speed: Real) -> Real:
    if math.isfinite(current_ev.v) and abs(current_ev.v) < f32(1e30):
        current = current_ev
    else:
        visit("current replaced")
        current = target_ev
    if dt.v <= 0.0:
        visit("held")
        return current
    if speed.v <= 0.0:
        visit("snapped")
        return target_ev
    blend = clamp(1.0 - exp(-dt * speed), 0.0, 1.0)
    if blend.v >= 1.0:
        visit("blend saturated")
    return current + (target_ev - current) * blend


def exposure_scale(ev: Real) -> Real:
    return exp2(ev)


# ---- common/bloom_filter.slang ----

BLOOM_THRESHOLD = 1.0
BLOOM_TAP_RADIUS = 4
BLOOM_WEIGHTS = (0.227027, 0.1945946, 0.1216216, 0.054054, 0.016216)
HDR_MAX = 65000.0


def bloom_bright(exposed: Vec) -> Vec:
    out: list[Real] = []
    for x in exposed.c:
        kept = x - BLOOM_THRESHOLD
        if kept.v <= 0.0:
            visit("below the threshold")
        elif kept.v > f32(HDR_MAX):
            visit("capped at HDR_MAX")
        out.append(clamp(kept, 0.0, HDR_MAX))
    return Vec(*out)


def bloom_tap_weight(offset: int) -> Real:
    if abs(offset) > BLOOM_TAP_RADIUS:
        visit("past the kernel")
        return Real(0.0)
    return real(BLOOM_WEIGHTS[abs(offset)])


def bloom_tap_weight_sum() -> Real:
    total = Real(0.0)
    for offset in range(-BLOOM_TAP_RADIUS - 1, BLOOM_TAP_RADIUS + 2):
        total = total + bloom_tap_weight(offset)
    return total


# ---- common/tonemappers.slang ----

TONEMAPPER_ACES, TONEMAPPER_PBR_NEUTRAL, TONEMAPPER_AGX = 0, 1, 2
NEUTRAL_START_COMPRESSION = 0.76
NEUTRAL_DESATURATION = 0.15
AGX_MIN_EV = -12.47393
AGX_MAX_EV = 4.026069
AGX_INSET = ((0.842479062, 0.0784336, 0.0792237451), (0.0423282423, 0.878468637, 0.0791661275),
             (0.0423756549, 0.0784336, 0.879142974))
AGX_OUTSET = ((1.19687901, -0.0980208811, -0.0990297441), (-0.0528968518, 1.15190313, -0.0989611768),
              (-0.0529716355, -0.0980434501, 1.15107367))


def pbr_neutral_tonemap(radiance: Vec) -> Vec:
    color = each(lambda a: rmax(a, 0.0), radiance)
    low = rmin(color.x, rmin(color.y, color.z))
    if below(low, 0.08, "neutral toe"):
        visit("neutral toe")
        offset = low - 6.25 * low * low
    else:
        visit("neutral flat offset")
        offset = real(0.04)
    color = color - offset
    peak = rmax(color.x, rmax(color.y, color.z))
    if below(peak, NEUTRAL_START_COMPRESSION, "neutral compression"):
        visit("below the compression")
        return color
    visit("compressed")
    d = 1.0 - real(NEUTRAL_START_COMPRESSION)
    new_peak = 1.0 - d * d / (peak + d - NEUTRAL_START_COMPRESSION)
    color = color * (new_peak / peak)
    g = 1.0 - 1.0 / (NEUTRAL_DESATURATION * (peak - new_peak) + 1.0)
    return lerp(color, Vec(new_peak, new_peak, new_peak), g)


def agx_window(inset: Real) -> Real:
    ev = log2(rmax(inset, 1e-10))
    if ev.v <= f32(AGX_MIN_EV):
        visit("agx black clamp")
    elif ev.v >= f32(AGX_MAX_EV):
        visit("agx white clamp")
    return clamp(ev, AGX_MIN_EV, AGX_MAX_EV)


def mat_mul(rows: tuple[tuple[float, float, float], ...], v: Vec) -> Vec:
    return Vec(*(r[0] * v.x + r[1] * v.y + r[2] * v.z for r in rows))


def agx_tonemap(radiance: Vec) -> Vec:
    ev = each(agx_window, mat_mul(AGX_INSET, radiance))
    x = (ev - AGX_MIN_EV) / (real(AGX_MAX_EV) - AGX_MIN_EV)
    curve = x * (x * (x * (x * (x * (15.5 * x - 40.14) + 31.96) - 6.868) + 0.4298) + 0.1191) - 0.00232
    outset = mat_mul(AGX_OUTSET, curve)
    return each(lambda a: clamp(pow_(rmax(a, 0.0), 2.2), 0.0, 1.0), outset)


def apply_tonemapper(tonemapper: int, radiance: Vec) -> Vec:
    if tonemapper == TONEMAPPER_PBR_NEUTRAL:
        visit("PBR Neutral")
        return pbr_neutral_tonemap(radiance)
    if tonemapper == TONEMAPPER_AGX:
        visit("AgX")
        return agx_tonemap(radiance)
    visit("ACES" if tonemapper == TONEMAPPER_ACES else "an unknown pick draws ACES")
    return aces_tonemap(radiance)


def dither_offset(x: int, y: int) -> Real:
    y &= 7
    v = (x & 7) ^ y
    rank = ((v & 1) << 5) | ((y & 1) << 4) | ((v & 2) << 2) | ((y & 2) << 1) | ((v & 4) >> 1) | ((y & 4) >> 2)
    return (Real(float(rank)) + 0.5) / 64.0 - 0.5


def dither_tile_sum(x: int, y: int) -> Real:
    total = Real(0.0)
    for k in range(64):
        total = total + dither_offset(((x & M32) & ~7) + (k & 7), ((y & M32) & ~7) + (k >> 3))
    return total


def whole_code(c: Real) -> Real:
    """floor(255 c + 1/2) / 255; its edges are branch margins, so a device that could flip one refuses it."""
    scaled = c * 255.0 + 0.5
    code = Real(math.floor(scaled.v))
    edge = min(scaled.v - code.v, code.v + 1.0 - scaled.v)
    Model.margins.append(("whole-code rounding edge", edge / max(1.0, abs(scaled.v))))
    return code / 255.0


def encode_display(display: Vec, x: int, y: int, dither: bool) -> Vec:
    encoded = linear_to_srgb(display)
    if dither:
        visit("dithered")
        encoded = encoded + dither_offset(x, y) / 255.0
    return each(whole_code, encoded)


def srgb_to_linear(encoded: Vec) -> Vec:
    out: list[Real] = []
    for c in encoded.c:
        if below(c, 0.04045, "srgb decode segment"):
            visit("decodes the linear segment")
            out.append(c / 12.92)
        else:
            visit("decodes the power segment")
            out.append(pow_((rmax(c, 0.0) + 0.055) / 1.055, 2.4))
    return Vec(*out)
