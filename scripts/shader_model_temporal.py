"""The f64 model of temporal.slang: a pixel's mean over the frames, reprojected and held to what this frame shows."""
import math
from collections.abc import Callable, Sequence
from dataclasses import dataclass

from shader_model import (
    Num,
    Real,
    Vec,
    below,
    clamp,
    dot,
    each,
    floor,
    fullscreen_ndc_to_uv,
    fullscreen_uv_to_ndc,
    lerp,
    mul_mat_vec,
    real,
    rmax,
    rmin,
    saturate,
    sqrt,
    visit,
)
from shader_model_post import exp, exposure_luminance

DEVIATIONS = 1.25
REFUSED = 0.1
TENSION = 0.6
UNMOVED = 64.0
RIM = 0.05
FALLOFF = 2.29
LEAST = 0.01
SAMPLES = ((-0.125, -0.375), (0.375, -0.125), (-0.375, 0.125), (0.125, 0.375))
HDR_MAX = 65000.0


@dataclass
class Frame:
    reprojection: Sequence[Vec]
    jitter: Vec
    sky_depth: Real
    frames: Real
    held: bool
    exposure: Real
    moves: bool = False


@dataclass
class Texels:
    """ITemporalTexels: this frame's radiance, depth, samples and motion, and the last picture with its frames in w."""

    color: Callable[[int, int], Vec]
    depth: Callable[[int, int], Real]
    samples: int
    sampled: Callable[[int, int, int], Vec]
    motion: Callable[[int, int], Vec]
    last: Callable[[int, int], Vec]


def magnitude(x: Real) -> Real:
    return Real(abs(x.v))


def length(v: Vec) -> Real:
    return sqrt(dot(v, v))


def shown(radiance: Vec, exposure: Real) -> Vec:
    exposed = radiance * exposure
    return exposed / (1.0 + exposure_luminance(exposed))


def radiance(display: Vec, exposure: Real) -> Vec:
    left = 1.0 - exposure_luminance(display)
    visit("no radiance shows so" if left.v < 1e-5 else "a shown radiance")
    return display / (rmax(left, 1e-5) * exposure)


def stored(radiance: Vec) -> Vec:
    """Each channel rounded to a half's eleven significant bits."""
    def half(channel: Real) -> Real:
        step = 2.0 ** (math.frexp(channel.v)[1] - 11)
        return Real(math.floor(channel.v / step + 0.5) * step)

    return each(half, radiance)


def ycocg(rgb: Vec) -> Vec:
    return Vec(dot(rgb, Vec(0.25, 0.5, 0.25)), 0.5 * (rgb.x - rgb.z), dot(rgb, Vec(-0.25, 0.5, -0.25)))


def rgb(c: Vec) -> Vec:
    magenta = c.x - c.z
    return Vec(magenta + c.y, c.x + c.z, magenta - c.y)


def place(frame: Frame, ndc: Vec, depth: Real) -> Vec:
    seen = ndc - frame.jitter
    # The sky's depth is exactly the far plane's: no branch margin.
    sky = depth.v <= 0.0
    visit("the sky" if sky else "a surface")
    clip = mul_mat_vec(frame.reprojection, Vec(seen.x, seen.y, frame.sky_depth if sky else depth, 1.0))
    if not below(0.0, clip.w, "behind the last camera"):
        visit("behind the last camera")
        return Vec(2.0, 0.0)
    return ndc + (clip.xy / clip.w - seen)


def motion(now: Vec, last: Vec, jitter: Vec) -> Vec:
    if not below(0.0, last.w, "a surface behind the last camera"):
        visit("a surface behind the last camera")
        return Vec(4.0, 0.0)
    visit("a surface that moved")
    return each(lambda c: clamp(c, -4.0, 4.0), last.xy / last.w - (now.xy / now.w - jitter))


def drawn(depth: Real, slope: Real, seen: Real) -> bool:
    hidden = below(slope + 2e-4 * depth, magnitude(seen - depth), "a hidden surface")
    visit("a hidden surface" if hidden else "a drawn surface")
    return not hidden


def clip(history: Vec, mean: Vec, reach: Vec) -> Vec:
    offset = history - mean
    units = [magnitude(o) / rmax(r, 1e-4) for o, r in zip(offset.c, reach.c, strict=True)]
    most = rmax(units[0], rmax(units[1], units[2]))
    # Both sides meet at 1, so a device may take either there: no branch margin.
    if most.v > 1.0:
        visit("a history out of reach")
        return mean + offset / most
    visit("a history within reach")
    return history


def frames(before: Real, moved: Real, share: Num, most: Real) -> Real:
    kept = saturate(1.0 - moved / REFUSED)
    visit("a refused history" if kept.v == 0.0 else "all its frames" if kept.v == 1.0 else "some of its frames")
    return rmin(before * kept + share, most)


def in_scene(texel: Sequence[int], size: Sequence[int], scene: Sequence[int], jitter: Vec) -> tuple[Vec, Vec]:
    """A pixel's middle in the scene's texels, and how far the jitter moved the scene's samples."""
    at = Vec(*((float(t) + 0.5) / s * c for t, s, c in zip(texel, size, scene, strict=True)))
    turned = fullscreen_ndc_to_uv(jitter) - fullscreen_ndc_to_uv(Vec(0.0, 0.0))
    return at, turned * Vec(*(float(c) for c in scene))


def nearest_texel(texel: Sequence[int], size: Sequence[int], scene: Sequence[int], jitter: Vec) -> list[int]:
    at, moved = in_scene(texel, size, scene, jitter)
    return [min(max(int(floor(c).v), 0), s - 1) for c, s in zip((at + moved).c, scene, strict=True)]


def sample_place(index: int, samples: int) -> Vec:
    visit("a pixel of four samples" if samples == 4 else "a pixel read in its middle")
    return Vec(*(SAMPLES[index & 3] if samples == 4 else (0.0, 0.0)))


def pixel_samples(texels: Texels, texel: Sequence[int], exposure: Real) -> tuple[list[Vec], bool]:
    """What a pixel's samples show, black for those it has not, and whether any differs from the first."""
    found = [shown(texels.sampled(*texel, index), exposure) for index in range(texels.samples)]
    apart = any(f.v != g.v for one in found for f, g in zip(one.c, found[0].c, strict=True))
    return found + [Vec(0.0, 0.0, 0.0)] * (4 - len(found)), apart


def reading(texels: Texels, texel: Sequence[int], size: Sequence[int], scene: Sequence[int], center: Sequence[int],
            frame: Frame) -> Vec:
    at, moved = in_scene(texel, size, scene, frame.jitter)
    total, everything = Vec(0.0, 0.0, 0.0), real(0.0)
    for y in range(-1, 2):
        for x in range(-1, 2):
            other = [min(max(c + o, 0), s - 1) for c, o, s in zip(center, (x, y), scene, strict=True)]
            ratio = Vec(*(float(p) / float(s) for p, s in zip(size, scene, strict=True)))
            found, apart = pixel_samples(texels, other, frame.exposure)
            places = texels.samples if apart else 1
            for index in range(places):
                at_sample = Vec(*(float(o) + 0.5 for o in other)) + sample_place(index, places)
                off = (at_sample - moved - at) * ratio
                weight = exp(-FALLOFF * dot(off, off)) / float(places)
                total = total + found[index] * weight
                everything = everything + weight
    visit("no sample near the pixel" if everything.v < LEAST else "a sample near the pixel")
    return Vec(*(total / everything).c, rmax(everything, LEAST))


def history(texels: Texels, at: Vec, size: Sequence[int], exposure: Real) -> Vec:
    first = each(floor, at - 0.5)
    f = at - 0.5 - first
    c = TENSION
    weights = [c * f * (f * (2.0 - f) - 1.0), 1.0 + f * f * ((2.0 - c) * f - (3.0 - c)),
               f * (c + f * (3.0 - 2.0 * c - (2.0 - c) * f)), c * f * f * (f - 1.0)]
    total, spanned, everything, counted = Vec(0.0, 0.0, 0.0), real(0.0), real(0.0), real(0.0)
    for y in range(4):
        for x in range(4):
            middle = (x in (1, 2), y in (1, 2))
            if not any(middle):
                continue
            weight = weights[x].x * weights[y].y
            texel = [min(max(int(b.v) + o - 1, 0), s - 1) for b, o, s in zip(first.c, (x, y), size, strict=True)]
            last = texels.last(*texel)
            total, everything = total + shown(last.xyz, exposure) * weight, everything + weight
            if all(middle):
                spanned, counted = spanned + last.w * weight, counted + weight
    return Vec(*(total / everything).c, spanned / counted)


def hdr_safe(color: Vec) -> Vec:
    return each(lambda c: clamp(c, 0.0, HDR_MAX), color)


def carried(texels: Texels, texel: Sequence[int], size: Sequence[int], nearest: Real) -> Vec | None:
    """The motion of the nearest moved surface around a texel, unless another one lies well before it."""
    moved, found = real(0.0), None
    for y in range(-1, 2):
        for x in range(-1, 2):
            other = [min(max(t + o, 0), s - 1) for t, o, s in zip(texel, (x, y), size, strict=True)]
            own, depth = texels.motion(*other), texels.depth(*other)
            if own.x.v < UNMOVED and depth.v > moved.v:
                moved, found = depth, own
    if found is None:
        visit("nothing moved around the pixel")
        return None
    if below(moved, (1.0 - RIM) * nearest, "a rim's distance"):
        visit("a surface before the moved one")
        return None
    visit("a moved surface carries the pixel")
    return found


def neighbourhood(texels: Texels, texel: Sequence[int], size: Sequence[int], exposure: Real) -> tuple[Vec, Vec, Real]:
    """The mean and the reach of the 3x3 colours around a texel, and the nearest depth."""
    total, squares, nearest = Vec(0.0, 0.0, 0.0), Vec(0.0, 0.0, 0.0), real(0.0)
    for y in range(-1, 2):
        for x in range(-1, 2):
            other = [min(max(t + o, 0), s - 1) for t, o, s in zip(texel, (x, y), size, strict=True)]
            around = ycocg(shown(texels.color(*other), exposure))
            total = total + around
            squares = squares + around * around
            nearest = rmax(nearest, texels.depth(*other))
    mean = total / 9.0
    spread = squares / 9.0 - mean * mean
    return mean, each(lambda c: sqrt(rmax(c, 0.0)), spread) * DEVIATIONS, nearest


def resolve(texels: Texels, texel: Sequence[int], size: Sequence[int], scene: Sequence[int], frame: Frame) -> Vec:
    center, color, share = texel, texels.color(*texel), real(1.0)
    now = shown(color, frame.exposure)
    if list(size) != list(scene):
        visit("a scene smaller than the picture")
        center = nearest_texel(texel, size, scene, frame.jitter)
        found_here = reading(texels, texel, size, scene, center, frame)
        now, share = found_here.xyz, found_here.w
        color = radiance(now, frame.exposure)
    if frame.frames.v < 1.0:
        visit("no history")
        return Vec(*color.c, share)
    if frame.held:
        visit("a held picture")
        last = texels.last(*texel)
        count = rmin(last.w + share, frame.frames)
        kept = shown(last.xyz, frame.exposure)
    else:
        mean, reach, nearest = neighbourhood(texels, center, scene, frame.exposure)
        pixels = Vec(*(float(s) for s in size))
        ndc = fullscreen_uv_to_ndc(Vec(*(float(t) + 0.5 for t in texel)) / pixels)
        own = carried(texels, center, scene, nearest) if frame.moves else None
        found = place(frame, ndc, nearest) if own is None else ndc + own
        if below(1.0, rmax(magnitude(found.x), magnitude(found.y)), "the last picture's edge"):
            visit("off the last picture")
            return Vec(*color.c, share)
        last = history(texels, fullscreen_ndc_to_uv(found) * pixels, size, frame.exposure)
        before = ycocg(last.xyz)
        within = clip(before, mean, reach)
        count = frames(last.w, length(within - before), share, frame.frames)
        kept = rgb(within)
    resolved = lerp(kept, now, share / count)
    return Vec(*hdr_safe(radiance(resolved, frame.exposure)).c, count)


def of(values: Sequence[Num]) -> Vec:
    return Vec(*values)
