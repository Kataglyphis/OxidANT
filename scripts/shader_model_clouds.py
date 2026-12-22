"""The f64 model of volumetric_clouds.slang's box and light march and of cloud_shadow.slang, over constant noise."""
import math
import struct
from dataclasses import dataclass

from shader_model import (
    Model,
    Real,
    Vec,
    below,
    clamp,
    cross,
    dot,
    each,
    normalize,
    rmax,
    rmin,
    saturate,
    sqrt,
    visit,
)

CLOUD_MAX_STEP_FACTOR = 4
CLOUD_SHADOW_EXTENT = 512
CLOUD_SHADOW_MAX_STEPS = 16
CLOUD_SKY_LOSS = 0.375
CLOUD_SKY_RAYS = 3


def exp_(x: Real) -> Real:
    return Real(math.exp(x.v))


def abs_(x: Real) -> Real:
    return Real(abs(x.v))


def floor_with_margin(x: Real, label: str) -> Real:
    """floor, recording how far rounding would have to move x to cross a whole number."""
    Model.margins.append((label, abs(x.v - round(x.v)) / max(1.0, abs(x.v))))
    return Real(math.floor(x.v))


@dataclass
class Clouds:
    """The fields of volumetric_clouds.slang's Clouds the box, the density and the step counts read."""

    radius: Vec
    offset: Vec
    noise: Vec
    scale: Real
    threshold: Real
    pillowness: Real
    cirrus: Real
    num_march_steps: int


# ---- common/volumetric_clouds.slang ----


def sample_density(cloud: Clouds) -> Real:
    """Constant noise reads the same texel at every position, so the density is one number."""
    c, t, s = cloud.noise, cloud.threshold, cloud.scale
    base = ((cloud.pillowness * 0.25) * rmax(0.0, c.x - t) * s
            + ((1.0 - cloud.pillowness) * 0.125) * rmax(0.0, c.y - t) * s
            + ((1.0 - cloud.pillowness) * 0.125) * rmax(0.0, c.z - t) * s)
    base = base * (1.0 - cloud.cirrus) + rmax(0.0, c.w - t) * s * cloud.cirrus
    fine = 0.6 * rmax(0.0, c.x - t) * s + 0.15 * rmax(0.0, c.y - t) * s + 0.15 * rmax(0.0, c.z - t) * s
    return base + fine * 0.3


def box_intersect(ro: Vec, rd: Vec, cloud: Clouds) -> tuple[bool, Real, Real]:
    m = Vec(*(1.0 / (Real(1e-30) if d.v == 0.0 else d) for d in rd.c))
    n = m * (ro - cloud.offset)
    k = each(abs_, m) * cloud.radius
    t1, t2 = -n - k, -n + k
    t_near = rmax(rmax(t1.x, t1.y), t1.z)
    t_far = rmin(rmin(t2.x, t2.y), t2.z)
    if below(t_far, t_near, "the slabs' near against far") or below(t_far, 0.0, "the box behind the ray"):
        visit("box missed")
        return False, Real(0.0), Real(0.0)
    visit("box hit")
    return True, t_near, t_far


def cloud_march_steps(cloud: Clouds, march_length: Real) -> int:
    thinnest = 2.0 * rmin(rmin(cloud.radius.x, cloud.radius.y), cloud.radius.z)
    wanted = float(cloud.num_march_steps) * march_length / thinnest
    Model.margins.append(("the step count's ceil", abs(wanted.v - round(wanted.v)) / max(1.0, abs(wanted.v))))
    most = min(float(cloud.num_march_steps * CLOUD_MAX_STEP_FACTOR), 128.0)
    return int(min(max(math.ceil(wanted.v), float(cloud.num_march_steps)), most))


def light_optical_depth(cloud: Clouds, sample_pos: Vec, direction: Vec, steps: int) -> Real:
    hit, t_near, t_far = box_intersect(sample_pos, direction, cloud)
    if not hit:
        return Real(0.0)
    t0 = rmax(t_near, 0.0)
    dt = (t_far - t0) / float(steps)
    total = Real(0.0)
    density = sample_density(cloud)
    for _ in range(steps):
        total = total + density * dt
    return total


# ---- common/cloud_shadow.slang ----


@dataclass
class CloudShadowSpace:
    u: Vec
    v: Vec
    centre: Vec
    half_extent: Vec


def cloud_shadow_space(cloud: Clouds, to_light: Vec) -> CloudShadowSpace:
    overhead = below(0.999, abs_(to_light.y), "the sun against overhead")
    if overhead:
        visit("overhead sun")
    reference = Vec(1.0, 0.0, 0.0) if overhead else Vec(0.0, 1.0, 0.0)
    u = normalize(cross(reference, to_light))
    v = cross(to_light, u)
    return CloudShadowSpace(u, v, Vec(dot(u, cloud.offset), dot(v, cloud.offset)),
                            Vec(dot(each(abs_, u), cloud.radius), dot(each(abs_, v), cloud.radius)))


def cloud_shadow_texel_position(space: CloudShadowSpace, position: Vec) -> Vec:
    planar = Vec(dot(space.u, position), dot(space.v, position))
    unit = (planar - space.centre) / space.half_extent
    return (unit * 0.5 + 0.5) * float(CLOUD_SHADOW_EXTENT) - 0.5


def cloud_shadow_bake(cloud: Clouds, to_light: Vec, texel: tuple[int, int]) -> Real:
    space = cloud_shadow_space(cloud, to_light)
    unit = (Vec(float(texel[0]), float(texel[1])) + 0.5) / float(CLOUD_SHADOW_EXTENT) * 2.0 - 1.0
    planar = space.centre + unit * space.half_extent
    beyond = dot(to_light, cloud.offset) - 2.0 * sqrt(dot(cloud.radius, cloud.radius))
    origin = space.u * planar.x + space.v * planar.y + to_light * beyond
    hit, t_near, t_far = box_intersect(origin, to_light, cloud)
    if not hit:
        visit("the texel's line misses the box")
        return Real(0.0)
    steps = cloud_march_steps(cloud, t_far - rmax(t_near, 0.0))
    if steps > CLOUD_SHADOW_MAX_STEPS:
        visit("the bake's step cap")
    return light_optical_depth(cloud, origin, to_light, min(steps, CLOUD_SHADOW_MAX_STEPS))


def bits_or_ramp(ramp: Vec, broken: int, texel: tuple[int, int]) -> float:
    if broken:
        return struct.unpack("<f", struct.pack("<I", broken))[0]
    return (ramp.x + ramp.y * float(texel[0]) + ramp.z * float(texel[1])).v


def cloud_shadow_bilinear(ramp: Vec, broken: int, position: Vec) -> float:
    base_x, base_y = floor_with_margin(position.x, "the map's x texel"), floor_with_margin(position.y, "the map's y texel")
    fx, fy = position.x - base_x, position.y - base_y
    top_edge = CLOUD_SHADOW_EXTENT - 1
    if not (0 <= base_x.v and base_x.v + 1 <= top_edge and 0 <= base_y.v and base_y.v + 1 <= top_edge):
        visit("clamped to the map")
    lo = [min(max(int(b.v), 0), top_edge) for b in (base_x, base_y)]
    hi = [min(max(int(b.v) + 1, 0), top_edge) for b in (base_x, base_y)]
    taps = [bits_or_ramp(ramp, broken, t) for t in ((lo[0], lo[1]), (hi[0], lo[1]), (lo[0], hi[1]), (hi[0], hi[1]))]
    if broken:
        # The kernel's lerps of a non-finite tap give a non-finite tau, which the transmittance drops alike.
        return math.nan
    a, b, c, d = (Real(t) for t in taps)
    top = a + (b - a) * fx
    bottom = c + (d - c) * fx
    return (top + (bottom - top) * fy).v


def cloud_sunward_depth(cloud: Clouds, to_light: Vec, position: Vec, ramp: Vec, broken: int) -> Real:
    tau = cloud_shadow_bilinear(ramp, broken, cloud_shadow_texel_position(cloud_shadow_space(cloud, to_light), position))
    if not (math.isfinite(tau) and tau > 0.0):
        visit("a broken or negative texel lights")
        tau = 0.0
    return Real(tau)


def cloud_sun_transmittance(cloud: Clouds, to_light: Vec, position: Vec, ramp: Vec, broken: int) -> Real:
    hit, t_near, t_far = box_intersect(position, to_light, cloud)
    if not hit:
        return Real(1.0)
    chord = t_far - t_near
    ahead = clamp((t_far - rmax(t_near, 0.0)) / chord, 0.0, 1.0)
    if below(t_near, 0.0, "the point against the box's sunward face"):
        visit("inside the box")
    return exp_(-cloud_sunward_depth(cloud, to_light, position, ramp, broken) * ahead)


def cloud_sky_transmittance(cloud: Clouds, to_light: Vec, position: Vec, ramp: Vec, broken: int, d: Vec) -> Real:
    hit, t_near, t_far = box_intersect(position, d, cloud)
    if not hit:
        visit("the sky beside the box")
        return Real(1.0)
    start = rmax(t_near, 0.0)
    ahead = t_far - start
    middle = position + d * (start + 0.5 * ahead)
    held, sun_near, sun_far = box_intersect(middle, to_light, cloud)
    # A chord's middle lies in the box, so the sun's line through it always meets the box.
    assert held
    tau = cloud_sunward_depth(cloud, to_light, middle, ramp, broken) * ahead / rmax(sun_far - sun_near, 1e-6)
    return 1.0 / (1.0 + CLOUD_SKY_LOSS * tau)


def atan(x: Real) -> Real:
    return Real(math.atan(x.v))


def tan(x: Real) -> Real:
    return Real(math.tan(x.v))


def cloud_corner_share(corner: Vec, height: Real) -> Real:
    reach = each(sqrt, corner * corner + height * height)
    slope = corner / reach
    return (slope.x * atan(corner.y / reach.x) + slope.y * atan(corner.x / reach.y)) / (2.0 * Real(math.pi))


def cloud_face_loss(cloud: Clouds, to_light: Vec, position: Vec, ramp: Vec, broken: int, n: Vec, axis: int,
                    side: float, distance: Real) -> Real:
    """The share of n's sky the clouds take through one face of the box, `distance` along the axis."""
    across, along = (axis + 1) % 3, (axis + 2) % 3
    centre, radius = cloud.offset - position, cloud.radius
    middle, half = Vec(centre.c[across], centre.c[along]), Vec(radius.c[across], radius.c[along])
    lo, hi = middle - half, middle + half
    share = (cloud_corner_share(hi, distance) - cloud_corner_share(Vec(lo.x, hi.y), distance)
             - cloud_corner_share(Vec(hi.x, lo.y), distance) + cloud_corner_share(lo, distance))
    first, last = (each(atan, corner / distance) for corner in (lo, hi))
    seen, lost = Real(0.0), Real(0.0)
    for index in range(CLOUD_SKY_RAYS * CLOUD_SKY_RAYS):
        cell = (Vec(float(index % CLOUD_SKY_RAYS), float(index // CLOUD_SKY_RAYS)) + 0.5) / float(CLOUD_SKY_RAYS)
        slope = each(tan, first + (last - first) * cell)
        towards = Vec(*(side if i == axis else slope.x if i == across else slope.y for i in range(3)))
        stretch = slope * slope + 1.0
        reach = dot(towards, towards)
        weight = stretch.x * stretch.y / (reach * reach)
        seen = seen + weight
        facing = rmax(dot(n, towards), 0.0)
        if facing.v == 0.0:
            visit("behind the surface")
            continue
        loss = 1.0 - cloud_sky_transmittance(cloud, to_light, position, ramp, broken, normalize(towards))
        lost = lost + weight * facing * loss
    return share * lost / seen


def cloud_ambient_transmittance(cloud: Clouds, to_light: Vec, position: Vec, ramp: Vec, broken: int, n: Vec) -> Real:
    centre, radius = cloud.offset - position, cloud.radius
    # A list, so every axis records its rounding margin.
    within = [below(abs_(c), r, "the point against the box's faces") for c, r in zip(centre.c, radius.c, strict=True)]
    inside = all(within)
    nearest = 0.01 * rmin(rmin(radius.x, radius.y), radius.z)
    lost, faces = Real(0.0), 0
    for face in range(6):
        axis, side = face // 2, 1.0 if face % 2 == 0 else -1.0
        distance = side * centre.c[axis] + (radius.c[axis] if inside else -radius.c[axis])
        if not below(0.0, distance, "the face's side"):
            continue
        faces += 1
        lost = lost + cloud_face_loss(cloud, to_light, position, ramp, broken, n, axis, side, rmax(distance, nearest))
    visit("the sky from inside the box" if inside else f"faces seen: {faces}")
    return 1.0 - saturate(lost)
