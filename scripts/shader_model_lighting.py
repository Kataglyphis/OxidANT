"""The f64 model of the shared shadow, lighting and sky modules, beside shader_model.py and on its rounding Real."""
import math
from collections.abc import Callable, Sequence

import shader_model_shadow as ss
from shader_model import (
    Real,
    Surface,
    Vec,
    aces_tonemap_inverse,
    ambient_split_sum,
    below,
    clamp,
    cos,
    cross,
    dot,
    each,
    f32,
    fullscreen_ndc_to_uv,
    hemisphere_irradiance,
    lerp,
    mul_mat_vec,
    normalize,
    pow_,
    real,
    reflect,
    rmax,
    rmin,
    saturate,
    sin,
    sky_gradient,
    sqrt,
    vec3,
    visit,
)

# ---- common/cascade_visibility.slang (and shadow_pcf.slang's receiver plane) ----


def select_cascade(view_depth: Real, splits: Vec, count: int) -> int:
    selected = 0
    if not below(view_depth, splits.x, "view depth against the first split"):
        visit("past the first split")
        selected = 1
    if not below(view_depth, splits.y, "view depth against the second split"):
        visit("past the second split")
        selected = 2
    if count - 1 < selected:
        visit("fewer cascades")
    return min(selected, count - 1)


def in_unit(x: Real, label: str) -> bool:
    return not below(x, 0.0, f"{label} against 0") and not below(1.0, x, f"{label} against 1")


def cascade_hit(rows: Sequence[Vec], world: Vec) -> tuple[Vec, Real, bool]:
    p = mul_mat_vec(rows, Vec(world.x, world.y, world.z, 1.0))
    proj = p.xyz / p.w
    uv = fullscreen_ndc_to_uv(proj.xy)
    inside = in_unit(uv.x, "uv.x") and in_unit(uv.y, "uv.y") and in_unit(proj.z, "depth")
    visit("inside" if inside else "outside")
    return uv, proj.z, inside


def scaled_cascade_rows(rows: Sequence[Vec], cascade: int) -> list[Vec]:
    """cascade_visibility_test.slang's ScaledSpaces: cascades 1 and 2 scale the x and y rows by 3/8 and 1/8."""
    scale = (1.0, 0.375, 0.125)[cascade]
    return [rows[0] * scale, rows[1] * scale, rows[2], rows[3]]


def find_cascade(rows: Sequence[Vec], world: Vec, view_depth: Real, splits: Vec, count: int) -> int:
    if count <= 0:
        return -1
    selected = select_cascade(view_depth, splits, count)
    for cascade in range(selected, count):
        if cascade_hit(scaled_cascade_rows(rows, cascade), world)[2]:
            if cascade > selected:
                visit("a coarser cascade holds it")
            return cascade
    visit("no cascade holds it")
    return -1


def cascade_bias(n_dot_l: Real, bias_scale: Real) -> Real:
    return rmax(0.002 * (1.0 - n_dot_l), 0.0005) * bias_scale


def receiver_plane_depth_slope(rows: Sequence[Vec], n: Vec, uv_y_sign: float) -> Vec:
    ax, ay, az = rows[0].xyz, rows[1].xyz, rows[2].xyz
    light_axis = cross(ax, ay)
    mx = dot(n, cross(ay, az))
    my = dot(n, cross(az, ax))
    mz = dot(n, light_axis)
    floor_z = 0.1 * sqrt(dot(light_axis, light_axis))
    if below(mz, 0.0, "receiver facing the light"):
        visit("receiver facing away")
        denom = rmin(mz, -floor_z)
    else:
        denom = rmax(mz, floor_z)
    return Vec(mx, my * uv_y_sign) * -2.0 / denom


def cascade_depth_slope(rows: Sequence[Vec], n: Vec) -> Vec:
    """WGSL's: fullscreen_ndc_to_uv here runs y down, so its sign is -1."""
    return receiver_plane_depth_slope(rows, n, -1.0)


def ramp_cascade_tap(uv: Vec, reference: Real) -> Real:
    return saturate(0.5 + 2.0 * (uv.x - 0.5) - 4.0 * (reference - 0.5))


def ramp_cascade_depth(uv: Vec) -> Real:
    return saturate(0.3 + 0.4 * uv.x)


def light_rows(uv: Vec) -> Vec:
    """WGSL's, as cascade_depth_slope's: the ramps read only x, which both targets share."""
    return Vec(uv.x, -uv.y)


def cascade_cone_reach(rows: Sequence[Vec]) -> Real:
    return 0.5 * length(rows[0].xyz) / length(rows[2].xyz)


def cascade_visibility(rows: Sequence[Vec], uv: Vec, depth: Real, n: Vec, n_dot_l: Real, bias_scale: Real,
                       texel: Vec, radius: int, sun_tan: Real, layer: int = 0) -> Real:
    """`layer` is ScaledMap's: each coarser one half as lit."""
    reference = depth - cascade_bias(n_dot_l, bias_scale)
    slope = cascade_depth_slope(rows, n)
    if sun_tan.v > 0.0:
        visit("a sun with a size")
        taps = ss.Taps(lambda at, ref: ramp_cascade_tap(at, ref) / float(1 << layer), ramp_cascade_depth)
        return ss.soft_visibility(taps, light_rows(uv), texel.x, reference, light_rows(slope),
                                  sun_tan * cascade_cone_reach(rows), ss.pcf_disk_radius(radius) * texel.x)
    total = Real(0.0)
    for y in range(-radius, radius + 1):
        for x in range(-radius, radius + 1):
            offset = Vec(float(x), float(y)) * texel
            total = total + ramp_cascade_tap(uv + offset, reference + dot(slope, offset)) / float(1 << layer)
    return total / float((2 * radius + 1) * (2 * radius + 1))


CASCADE_FADE_PERCENT = 10


def cascade_fade(view_depth: Real, splits: Vec, cascade: int, count: int) -> Real:
    if cascade + 1 >= count:
        visit("the last cascade fades into nothing")
        return Real(0.0)
    start, end = (Real(0.0), splits.x) if cascade == 0 else (splits.x, splits.y)
    band = rmax((end - start) * (Real(float(CASCADE_FADE_PERCENT)) / 100.0), 1e-6)
    return saturate((view_depth - (end - band)) / band)


def cascaded_visibility(rows: Sequence[Vec], world: Vec, view_depth: Real, splits: Vec, count: int, n: Vec,
                        n_dot_l: Real, bias_scale: Real, texel: Vec, radius: int, sun_tan: Real) -> Real:
    found = find_cascade(rows, world, view_depth, splits, count)
    if found < 0:
        return Real(1.0)

    def layer(cascade: int) -> Real | None:
        scaled = scaled_cascade_rows(rows, cascade)
        uv, depth, inside = cascade_hit(scaled, world)
        return cascade_visibility(scaled, uv, depth, n, n_dot_l, bias_scale * float(cascade + 1), texel, radius,
                                  sun_tan, cascade) if inside else None

    own = layer(found)
    assert own is not None
    fade = cascade_fade(view_depth, splits, found, count)
    # A clamp pins both ends of the fade, and the visibility is continuous across either.
    coarser = layer(found + 1) if fade.v > 0.0 else None
    if coarser is None:
        return own
    visit("fading into the next cascade")
    return own * (1.0 - fade) + coarser * fade


# ---- common/punctual_shadow.slang ----


def unpack_punctual_shadow(d: Vec) -> tuple[int, Real, Real]:
    slot = int((d.y + 0.5).v) - 1
    visit("unshadowed" if slot < 0 else "shadowed")
    return slot, d.z, d.w


def punctual_shadow_depth(major: Real, near: Real, far: Real) -> Real:
    return far * (major - near) / ((far - near) * major)


def punctual_shadow_face(r: Vec) -> tuple[int, Vec]:
    a = Vec(*(Real(abs(c.v)) for c in r.c))
    if not below(a.x, a.y, "|x| against |y|") and not below(a.x, a.z, "|x| against |z|"):
        visit("x face")
        ma = a.x
        positive = below(0.0, r.x, "x sign")
        face = 0 if positive else 1
        ndc = Vec(-r.z if positive else r.z, -r.y)
    elif not below(a.y, a.z, "|y| against |z|"):
        visit("y face")
        ma = a.y
        positive = below(0.0, r.y, "y sign")
        face = 2 if positive else 3
        ndc = Vec(r.x, r.z if positive else -r.z)
    else:
        visit("z face")
        ma = a.z
        positive = below(0.0, r.z, "z sign")
        face = 4 if positive else 5
        ndc = Vec(r.x if positive else -r.x, -r.y)
    return face, ndc / rmax(ma, 1e-20)


def ramp_punctual_tap(d: Vec, reference: Real) -> Real:
    return saturate(0.5 + 0.1 * (d.x + 0.5 * d.y - 0.25 * d.z) - 4.0 * (reference - 0.9))


def length(v: Vec) -> Real:
    return sqrt(dot(v, v))


def punctual_shadow_visibility(near: Real, far: Real, light: Vec, world: Vec, n: Vec, l: Vec, width: Real) -> Real:
    texel = 2.0 * length(world - light) / width
    d = world + n * (1.5 * texel) + l * texel - light
    major = rmax(Real(abs(d.x.v)), rmax(Real(abs(d.y.v)), Real(abs(d.z.v))))
    if not below(major, far, "major axis against the far plane"):
        visit("beyond the far plane")
        return Real(1.0)
    reference = punctual_shadow_depth(rmax(major, near), near, far)
    axis = normalize(d)
    if below(Real(abs(axis.y.v)), 0.99, "axis against the pole"):
        up = Vec(0.0, 1.0, 0.0)
    else:
        visit("near the pole")
        up = Vec(1.0, 0.0, 0.0)
    tangent = normalize(cross(up, axis))
    bitangent = cross(axis, tangent)
    spread = 3.0 * major / width
    lit = ramp_punctual_tap(d, reference)
    lit = lit + ramp_punctual_tap(d + tangent * spread, reference)
    lit = lit + ramp_punctual_tap(d - tangent * spread, reference)
    lit = lit + ramp_punctual_tap(d + bitangent * spread, reference)
    lit = lit + ramp_punctual_tap(d - bitangent * spread, reference)
    return lit * 0.2


# ---- common/surface_lighting.slang ----

HDR_MAX = 65000.0


def surface_reflectance(albedo: Vec, metallic: Real, dielectric: Vec) -> Vec:
    return lerp(dielectric, Vec(albedo.x, albedo.y, albedo.z, 1.0), metallic)


def screen_space_occlusion(occlusion: Real, strength: Real, blended: bool) -> Real:
    if blended:
        visit("blended")
        return Real(1.0)
    kept = clamp(occlusion, 0.0, 1.0)
    weight = clamp(strength, 0.0, 1.0)
    if occlusion.v > 1.0 or occlusion.v < 0.0 or strength.v > 1.0 or strength.v < 0.0:
        visit("saturated")
    return Real(1.0) * (1.0 - weight) + kept * weight


def surface_lighting(sun: Vec, visibility: Real, strength: Real, punctual: Vec, ambient: Vec, emissive: Vec) -> Vec:
    shadowed = Real(1.0) * (1.0 - strength) + visibility * strength
    total = sun * shadowed + punctual + ambient + emissive
    if any(c.v > f32(HDR_MAX) for c in total.c):
        visit("capped at HDR_MAX")
    return Vec(*(clamp(c, 0.0, HDR_MAX) for c in total.c))


# ---- common/gbuffer.slang ----


def gbuffer_unlit(normal_metallic: Vec) -> bool:
    unlit = below(normal_metallic.w, -0.5, "metallic against the unlit sign")
    visit("unlit" if unlit else "lit")
    return unlit


def pack_dielectric(dielectric: Vec) -> Vec:
    r = each(lambda c: sqrt(saturate(c)), dielectric.xyz)
    return Vec(r.x, r.y, r.z, dielectric.w)


def unpack_dielectric(texel: Vec) -> Vec:
    return Vec(texel.x * texel.x, texel.y * texel.y, texel.z * texel.z, texel.w)


# ---- common/cloud_upsample.slang ----

CLOUD_UPSAMPLE_DEPTH_SHARPNESS = 16.0


def cloud_upsample_depth_weight(pixel_distance: Real, texel_distance: Real) -> Real:
    relative = Real(abs((pixel_distance - texel_distance).v)) / rmax(rmin(pixel_distance, texel_distance), 1e-4)
    return Real(math.exp((-rmin(relative, 100.0) * CLOUD_UPSAMPLE_DEPTH_SHARPNESS).v))


def half_texel_depth(depth: Callable[[int, int], Real], texel: tuple[int, int], size: tuple[int, int]) -> Real:
    nearest = Real(0.0)
    for i in range(4):
        x = min(texel[0] * 2 + (i & 1), size[0] - 1)
        y = min(texel[1] * 2 + (i >> 1), size[1] - 1)
        nearest = rmax(nearest, depth(x, y))
    return nearest


def cloud_upsample(depth: Callable[[int, int], Real], half: Callable[[int, int], Vec],
                   distance: Callable[[Real], Real], pixel: tuple[int, int], half_size: tuple[int, int],
                   depth_size: tuple[int, int]) -> Vec:
    pixel_distance = distance(depth(*pixel))
    position = Vec(float(pixel[0]), float(pixel[1])) + 0.5
    position = position * 0.5 - 0.5
    base = (math.floor(position.x.v), math.floor(position.y.v))
    f = Vec(position.x - float(base[0]), position.y - float(base[1]))
    weighted, bilinear, weight_sum = Vec(0.0, 0.0, 0.0, 0.0), Vec(0.0, 0.0, 0.0, 0.0), Real(0.0)
    for i in range(4):
        corner = (i & 1, i >> 1)
        texel = (min(max(base[0] + corner[0], 0), half_size[0] - 1), min(max(base[1] + corner[1], 0), half_size[1] - 1))
        axis = Vec(*((1.0 - f.c[k]) * (1.0 - float(corner[k])) + f.c[k] * float(corner[k]) for k in range(2)))
        w = axis.x * axis.y
        value = half(*texel)
        texel_distance = distance(half_texel_depth(depth, texel, depth_size))
        depth_weight = w * cloud_upsample_depth_weight(pixel_distance, texel_distance)
        weighted = weighted + value * depth_weight
        weight_sum = weight_sum + depth_weight
        bilinear = bilinear + value * w
    if below(1e-4, weight_sum, "the depth weights' sum against 1e-4"):
        visit("depth weighted")
        return weighted / weight_sum
    visit("lone sliver")
    return bilinear


# ---- common/ambient.slang's sky_ambient, over ambient_test.slang's EchoMaps ----


def turn_about_up(d: Vec, yaw: Real) -> Vec:
    c, t = cos(yaw), sin(yaw)
    return Vec(c * d.x + t * d.z, d.y, c * d.z - t * d.x)


def share_below_horizon(height: Real, roughness: Real) -> Real:
    sharpness = 0.5 * (1.0 / rmax(roughness * roughness, 1e-4) + sqrt(roughness))
    return 0.5 - 0.5 * sharpness * height / sqrt(1.0 + (sharpness * sharpness - 1.0) * height * height)


def lobe_below_horizon(height: float, roughness: float, steps: int = 4000) -> float:
    """What share_below_horizon stands for: the integral over the lobe the prefilter takes, N = V = R, by N.L."""
    flat, spread = math.sqrt(max(1.0 - height * height, 0.0)), max(roughness, 1e-3) ** 4
    below = whole = 0.0
    for step in range(steps):
        share = (step + 0.5) / steps
        along = 2.0 * (1.0 - share) / (1.0 + (spread - 1.0) * share) - 1.0
        if along <= 0.0:
            continue
        across = math.sqrt(max(1.0 - along * along, 0.0)) * flat
        # The ring of directions this far from R leaves the sky where its cosine about R falls under -along * height.
        edge = along * height / max(across, 1e-12)
        below += along * math.acos(min(max(edge, -1.0), 1.0)) / math.pi
        whole += along
    return below / whole


ALL_SEEN = (Vec(1.0, 1.0, 0.0), Vec(1.0, 1.0, 0.0))


def sky_light(s: Surface, r: Vec, baked: bool, sky_yaw: Real, ground: Vec, energy: Vec,
              seen: tuple[Vec, Vec], around: Vec | None = None) -> tuple[Vec, Vec, Vec]:
    """`seen` is the shares of the sky, the ground and lit surfaces, about the normal and about `r`; the diffuse light comes
    from about `around`, the normal without one."""
    around = s.n if around is None else around
    down, aside = share_below_horizon(around.y, real(1.0)), share_below_horizon(r.y, s.roughness)

    def open_share(shares: Vec, below_horizon: Real) -> Real:
        return shares.x + (shares.y - shares.x) * below_horizon

    if not baked:
        visit("analytic sky")
        irradiance = hemisphere_irradiance(around) * open_share(seen[0], down)
        reflection = lerp(sky_gradient(r) * open_share(seen[1], aside), irradiance, s.roughness * s.roughness)
        lit = hemisphere_irradiance(Vec(0.0, -1.0, 0.0))
    else:
        visit("baked maps")
        energy = Vec(0.5 * rmax(dot(s.n, s.v), 0.0) + 0.25, 0.1 * s.roughness)
        irradiance = turn_about_up(around, sky_yaw) * 0.5 + 0.5
        reflection = (turn_about_up(r, sky_yaw) * 0.5 + 0.5) * (1.0 - 0.5 * s.roughness)
        if all(c.v <= 0.0 for c in ground.c):
            visit("the maps' own ground")
            irradiance, reflection = irradiance * open_share(seen[0], down), reflection * open_share(seen[1], aside)
            lit = Vec(0.5, 0.0, 0.5)
        else:
            irradiance = irradiance * seen[0].x + ground * (down * seen[0].y)
            reflection = reflection * seen[1].x + ground * (aside * seen[1].y)
            lit = ground
    return irradiance + lit * seen[0].z, reflection + lit * seen[1].z, energy


def sky_ambient(s: Surface, baked: bool, sky_yaw: Real, ground: Vec, energy: Vec,
                seen: tuple[Vec, Vec] = ALL_SEEN) -> Vec:
    irradiance, reflection, energy = sky_light(s, reflect(-s.v, s.n), baked, sky_yaw, ground, energy, seen)
    return ambient_split_sum(irradiance, reflection, s.albedo, s.metallic, s.reflectance, energy)


# ---- common/sky_model.slang's sun_disk ----


def sun_disk(d: Vec, light_dir: Vec, intensity: Real) -> Vec:
    cos_sun = rmax(dot(d, normalize(light_dir)), 0.0)
    sun = pow_(cos_sun, 1200.0) * 24.0 + pow_(cos_sun, 48.0) * 0.5
    return vec3((1.0, 0.95, 0.85)) * sun * (intensity * 0.4)


# ---- common/drawn_sky.slang ----

SKYBOX_DISABLED = (0.0, 0.0, 0.5)


def sky_is_computed(mode: Real) -> bool:
    return below(2.5, mode, "the computed mode's edge")


def drawn_sky(mode: Real, image: Vec, d: Vec, light_dir: Vec, sun_intensity: Real) -> Vec:
    if sky_is_computed(mode):
        visit("computed")
        return each(lambda a: clamp(a, 0.0, HDR_MAX), image)
    if below(1.5, mode, "the switched-off mode's edge"):
        visit("switched off")
        return aces_tonemap_inverse(vec3(SKYBOX_DISABLED))
    if below(0.5, mode, "the cube map mode's edge"):
        visit("cube map")
        return aces_tonemap_inverse(image)
    visit("procedural")
    # hdr_safe on a finite radiance is its clamp.
    return each(lambda a: clamp(a, 0.0, HDR_MAX), sky_gradient(d) + sun_disk(d, light_dir, sun_intensity))
