"""The f64 model of punctual_light.slang and path_integrator.slang over path_integrator_test.slang's FloorScene."""
from dataclasses import dataclass, replace

import shader_model as sm
import shader_model_denoise as sd
import shader_model_emitters as em
import shader_model_estimator as se
import shader_model_fog as sf
import shader_model_layers as la
import shader_model_ray_cone as rc
import shader_model_shadow as ss
import shader_model_sky_table as st
import shader_model_thin_film as tf
import shader_model_transmission as tr
from shader_model import (
    Real,
    Surface,
    Vec,
    below,
    clamp,
    dot,
    normalize,
    pow_,
    real,
    rmax,
    smoothstep,
    visit,
)
from shader_model_clouds import exp_
from shader_model_lighting import length, surface_reflectance

TRACE_TMIN = 0.001
TRACE_TMAX = 10000.0
TRACE_SURFACE_OFFSET = 0.0001
TRACE_LIGHT_SPAN = 1.0 - 1e-4
PUNCTUAL_AT_INFINITY = 3.0e38
LAMP_HEIGHT = 3.0
LAMP_REACH = 1.5
PANE_HEIGHT = 0.5
PANE_STEP = 0.0625
BLEND_LAYERS = 8
PASSES_CLEAR_PANES, PASSES_CLEAR_GLASS, PASSES_ALL_GLASS = 0, 1, 2
ZERO = (0.0, 0.0, 0.0)
NO_CONE = rc.Cone(Real(0.0), Real(0.0))

# ---- common/punctual_light.slang ----


@dataclass
class PunctualLight:
    position: Vec
    kind: Real
    radiance: Vec
    range: Real
    direction: Vec
    cos_inner: Real
    cos_outer: Real


def unpack_punctual_light(a: Vec, b: Vec, c: Vec, d: Vec) -> PunctualLight:
    return PunctualLight(a.xyz, a.w, b.xyz, b.w, c.xyz, c.w, d.x)


def punctual_incidence(light: PunctualLight, position: Vec) -> tuple[Vec, Real, Real]:
    """The unit direction to the light, its distance and the factor on its radiance."""
    if below(2.5, light.kind, "a directional light's kind"):
        visit("directional light")
        return normalize(-light.direction), Real(PUNCTUAL_AT_INFINITY), Real(1.0)
    to_light = light.position - position
    distance = rmax(length(to_light), 1e-4)
    l = to_light / distance
    attenuation = 1.0 / (distance * distance)
    # An input range of exactly 0 means unbounded, which no rounding moves.
    if light.range.v > 0.0:
        visit("ranged light")
        k = clamp(1.0 - pow_(distance / light.range, 4.0), 0.0, 1.0)
        attenuation = attenuation * (k * k)
    if below(1.5, light.kind, "a spot light's kind"):
        visit("spot light")
        attenuation = attenuation * smoothstep(light.cos_outer, light.cos_inner, dot(normalize(light.direction), -l))
    return l, distance, attenuation


# ---- common/path_integrator.slang ----


@dataclass
class TracedSurface:
    position: Vec
    face_normal: Vec
    normal: Vec
    albedo: Vec
    emissive: Vec
    metallic: Real
    roughness: Real
    dielectric: Vec
    unlit: bool
    layers: la.Layers
    emitter_density: Real


@dataclass
class LightSample:
    radiance: Vec
    l: Vec
    distance: Real
    glass: int = PASSES_CLEAR_GLASS
    panes: int = BLEND_LAYERS


@dataclass(frozen=True)
class Panes:
    """Glass over the whole floor, pane over pane; with a thickness every two are the skins of a body."""

    count: int
    surface: TracedSurface
    glass: Vec
    absorption: Vec

    def hit(self, ray: Segment) -> TracedSurface | None:
        ahead = []
        for index in range(self.count):
            t = (PANE_HEIGHT + PANE_STEP * index - ray.origin.y) / ray.direction.y
            # behind_blend steps a hundred roundings past a crossed pane, so the same quotient falls short of it on every renderer.
            if t.v >= ray.tmin.v and not below(ray.tmax, t, "a pane against tmax"):
                ahead.append((t.v, index, t))
        if not ahead:
            return None
        _, index, t = min(ahead)
        rises = below(0.0, ray.direction.y, "the ray along the panes")
        n = Vec(0.0, -1.0 if rises else 1.0, 0.0)
        glass = tr.lay_glass(self.glass, self.absorption, self.surface.roughness, front_face=(index % 2 == 0) == rises)
        return replace(self.surface, position=ray.origin + ray.direction * t, face_normal=n, normal=n,
                       layers=replace(self.surface.layers, glass=glass))


@dataclass
class Segment:
    origin: Vec
    tmin: Real
    direction: Vec
    tmax: Real
    cone: rc.Cone


@dataclass
class FloorScene:
    """path_integrator_test.slang's ITracedScene: a floor at y = 0 under a sky, a wall past l.x 0.5."""

    floor: TracedSurface
    sun_l: Vec
    sun_rad: Vec
    light: PunctualLight
    lights: int
    furnace: Vec
    sun_t: Real
    sun_tan: Real
    fog: sf.Fog
    table: st.SkyTable
    lamp: Vec
    panes: Panes

    @property
    def emitters(self) -> em.Emitters:
        """Two triangles over the floor; the first of two instances hands every draw to the second."""
        near, far, up = real(-LAMP_REACH), real(LAMP_REACH), real(LAMP_HEIGHT)
        one, two = (Vec(near, up, near), Vec(far, up, near), Vec(far, up, far)), (Vec(near, up, near), Vec(far, up, far), Vec(near, up, far))
        cells = [(Real(0.0), 0, Real(0.0), 2), (Real(0.5), 1, Real(0.25), 0), (Real(1.0), 1, Real(0.75), 1)]
        return em.Emitters(2 if any(c.v > 0.0 for c in self.lamp.c) else 0, lambda index: (real(index), 1, real(index), 0),
                           lambda index: cells[index], lambda _, triangle: (one, two)[triangle])

    def lamp_surface(self, ray: Segment, t: Real) -> TracedSurface:
        """It dims with the width of the ray that sees it, as a fine texture would change."""
        return replace(self.floor, position=ray.origin + ray.direction * t, face_normal=Vec(0.0, -1.0, 0.0),
                       normal=-self.floor.normal, emissive=self.lamp / (1.0 + ray.cone.width + ray.cone.spread * t))

    def lamp_hit(self, ray: Segment) -> TracedSurface | None:
        if self.emitters.instances == 0 or not below(0.0, ray.direction.y, "the ray against the lamp's plane"):
            return None
        up = (LAMP_HEIGHT - ray.origin.y) / ray.direction.y
        at = ray.origin + ray.direction * up
        inside = [below(abs(c.v), LAMP_REACH, "the ray against the lamp's edge") for c in (at.x, at.z)]
        if not all(inside) or below(ray.tmax, up, "the lamp against tmax"):
            return None
        visit("lamp hit")
        triangle = 0 if below(at.z, at.x, "the ray against the lamp's diagonal") else 1
        return replace(self.lamp_surface(ray, up), emitter_density=em.emitter_density(self.emitters, 1, triangle))

    def closest(self, ray: Segment) -> tuple[bool, TracedSurface]:
        nearer = self.panes.hit(ray) or self.lamp_hit(ray)
        if nearer is not None:
            return True, nearer
        found = False
        if below(ray.direction.y, 0.0, "the ray against the floor's plane"):
            t = -ray.origin.y / ray.direction.y
            found = not below(t, ray.tmin, "the floor against tmin") and not below(ray.tmax, t, "the floor against tmax")
        visit("floor hit" if found else "floor missed")
        position = ray.origin + ray.direction * t if found else Vec(*ZERO)
        return found, replace(self.floor, position=position)

    def visible(self, l: Vec) -> bool:
        seen = below(l.x, 0.5, "the light against the wall")
        visit("unshadowed" if seen else "shadowed")
        return seen

    def punctual(self, index: int) -> PunctualLight:
        """Each light a step further along z and dimmer than the last, so which one a pick takes shows."""
        moved = self.light.position + Vec(0.0, 0.0, 0.5) * float(index)
        return replace(self.light, position=moved, radiance=self.light.radiance / (1.0 + float(index)))

    def bounce_sky(self, origin: Vec, d: Vec) -> Vec:
        return (d * 0.5 + 0.5) * (0.25 + 0.01 * origin.x)

    def furnace_on(self) -> bool:
        return below(0.5, self.furnace.w, "the furnace switch")


def hit_reflectance(s: TracedSurface, v: Vec) -> Vec:
    return tf.filmed_toward(surface_reflectance(s.albedo, s.metallic, s.dielectric), s.layers.film, s.normal, v)


def ray_start(s: TracedSurface, l: Vec) -> Vec:
    side = -1.0 if tr.goes_through(s.layers.glass, s.normal, l) else 1.0
    return s.position + s.face_normal * (TRACE_SURFACE_OFFSET * side)


def brdf_at(s: TracedSurface, v: Vec, l: Vec, radiance: Vec) -> Vec:
    layers, energy = la.layers_toward(s.layers, s.normal, v, s.roughness)
    return la.layered_direct(Surface(s.normal, v, l, s.albedo, s.metallic, s.roughness, hit_reflectance(s, v)), radiance,
                             energy, layers)


def faces(s: TracedSurface, v: Vec, l: Vec) -> bool:
    """Whether light from `l` falls on the surface or on a layer of it."""
    layers, _ = la.layers_toward(s.layers, s.normal, v, s.roughness)
    return la.layers_face(layers, s.normal, l)


def sun_sample(s: TracedSurface, v: Vec, l: Vec, radiance: Vec) -> LightSample:
    o = LightSample(Vec(*ZERO), l, Real(TRACE_TMAX))
    if not faces(s, v, l):
        visit("sun below the surface")
        return o
    o.radiance = brdf_at(s, v, l, radiance)
    return o


def sun_light_sample(scene: FloorScene, s: TracedSurface, v: Vec, l: Vec) -> LightSample:
    return sun_sample(s, v, l, scene.sun_rad * scene.sun_t)


def drawn_sun_direction(scene: FloorScene, rng: se.PathRng) -> tuple[Vec, se.PathRng]:
    if not scene.sun_tan.v > 0.0:
        visit("a hard sun draws no number")
        return scene.sun_l, rng
    visit("a point of the sun's disk")
    u, rng = se.rng_next_pair(rng)
    return ss.sun_disk_direction(scene.sun_l, scene.sun_tan, ss.unit_disk_point(u)), rng


def punctual_sample(s: TracedSurface, v: Vec, light: PunctualLight) -> LightSample:
    l, distance, attenuation = punctual_incidence(light, s.position)
    o = LightSample(Vec(*ZERO), l, distance * TRACE_LIGHT_SPAN)
    # A clamp or the cone's smoothstep pins a zero attenuation, and the light is continuous across either edge.
    if not attenuation.v > 0.0 or not faces(s, v, l):
        visit("light unlit")
        return o
    o.radiance = brdf_at(s, v, l, light.radiance * attenuation)
    return o


def passes_glass(glass: tr.Glass, choice: int) -> bool:
    if choice == PASSES_ALL_GLASS:
        return True
    clear = not glass.through_alpha.v > 0.0
    return clear and (choice == PASSES_CLEAR_GLASS or glass.bend.v == 1.0)


def straight_share(s: TracedSurface, l: Vec) -> Vec:
    """What a glass surface lets through of the light from along `l`, seen from the air on either side of a body."""
    v, glass = -l, s.layers.glass
    outside = replace(glass, bend=glass.bend if glass.bend.v >= 1.0 else 1.0 / glass.bend)
    s = replace(s, normal=facing_normal(s, v), layers=replace(s.layers, glass=outside))
    layers, energy = la.layers_toward(s.layers, s.normal, v, s.roughness)
    return tr.through_share(s.albedo, s.metallic, hit_reflectance(s, v), energy, layers.glass) * la.layers_transmission(layers)


def light_left(scene: FloorScene, s: TracedSurface, light: LightSample, medium: Vec) -> Vec:
    """The product over the glass on the way and over the ways inside bodies."""
    origin, crossed, walked, left = ray_start(s, light.l), 0, Real(0.0), Vec(1.0, 1.0, 1.0)
    medium = tr.medium_along(s.layers.glass, s.normal, light.l, medium)
    ray = Segment(origin, Real(TRACE_TMIN), light.l, min(light.distance, Real(TRACE_TMAX), key=sm.val), NO_CONE)
    while (pane := scene.panes.hit(ray)) is not None:
        if crossed == light.panes or not passes_glass(pane.layers.glass, light.glass):
            visit("shadowed by glass")
            return Vec(*ZERO)
        visit("through glass")
        t = length(pane.position - origin)
        left = left * straight_share(pane, light.l) * tr.body_left(medium, t - walked)
        medium = tr.medium_along(pane.layers.glass, pane.face_normal, light.l, medium)
        walked, crossed = t, crossed + 1
        ray = replace(ray, tmin=t * 1.00001 + 1e-6)
    if not scene.visible(light.l):
        return Vec(*ZERO)
    return left if light.distance.v >= TRACE_TMAX else left * tr.body_left(medium, light.distance - walked)


def shadowed(scene: FloorScene, s: TracedSurface, light: LightSample, medium: Vec) -> Vec:
    if not any(c.v > 0.0 for c in light.radiance.c):
        visit("no radiance, no shadow ray")
        return Vec(*ZERO)
    return light.radiance * light_left(scene, s, light, medium)


LIGHT_CANDIDATES = 16


def picked_punctual_sample(scene: FloorScene, s: TracedSurface, v: Vec,
                           rng: se.PathRng) -> tuple[LightSample, se.PathRng]:
    picked = LightSample(Vec(*ZERO), Vec(0.0, 1.0, 0.0), Real(0.0))
    count = scene.lights
    if count == 0:
        visit("no punctual light")
        return picked, rng
    candidates = min(count, LIGHT_CANDIDATES)
    if count > candidates:
        visit("one light stands for a stretch")
    u, rng = se.rng_next_pair(rng)
    pick, total, chosen = u.x, Real(0.0), Real(1.0)
    for i in range(candidates):
        first = i * count // candidates
        stretch = (i + 1) * count // candidates - first
        light = punctual_sample(s, v, scene.punctual(first + se.drawn_index(u.y, stretch)))
        light.radiance = light.radiance * float(stretch)
        weight = dot(light.radiance, Vec(0.2126, 0.7152, 0.0722))
        if not weight.v > 0.0:
            continue
        total = total + weight
        share = weight / total
        # The first light's share is exactly 1, which no number exceeds.
        if share.v == 1.0 or not below(share, pick, "the pick against a light's share"):
            if total.v > weight.v:
                visit("a later light picked")
            picked, chosen, pick = light, weight, pick / share
        else:
            visit("an earlier light kept")
            pick = (pick - share) / (1.0 - share)
    picked.radiance = picked.radiance * (total / chosen)
    return picked, rng


@dataclass
class PathFog:
    left: Vec
    sky: Vec
    position: Vec
    sun: LightSample


def no_path_fog() -> PathFog:
    return PathFog(Vec(1.0, 1.0, 1.0), Vec(*ZERO), Vec(*ZERO), LightSample(Vec(*ZERO), Vec(0.0, 1.0, 0.0), Real(0.0)))


def path_fog(scene: FloorScene, d: Vec, position: Vec | None, rng: se.PathRng) -> tuple[PathFog, se.PathRng]:
    """The fog before the surface at `position`, or before the sky for none."""
    fog = scene.fog
    if scene.furnace_on():
        return no_path_fog(), rng
    clear = no_path_fog()
    if position is not None and fog.far_takes.x.v > 0.0:
        visit("far air before a surface")
        far = sf.far_left(fog, dot(position - fog.eye, d))
        clear = replace(clear, left=far, sky=sf.far_light(fog, d) * (Vec(1.0, 1.0, 1.0) - far))
    if fog.density.v <= 0.0:
        return clear, rng
    visit("fog before the sky" if position is None else "fog before a surface")
    distance = sf.sky_distance(fog) if position is None else dot(position - fog.eye, d)
    left = exp_(-sf.optical_depth(fog, d.y, distance))
    u, rng = se.rng_next(rng)
    at = fog.eye + d * sf.drawn_distance(fog, d.y, distance, u)
    l, rng = drawn_sun_direction(scene, rng)
    sun = LightSample(sf.glow(fog, d) * ((1.0 - left) * scene.sun_t), l, Real(TRACE_TMAX))
    return PathFog(clear.left * left, clear.sky * left + fog.sky * (1.0 - left), at, sun), rng


def crossed_fog(scene: FloorScene, ray: Segment, position: Vec | None, bounce: int,
                rng: se.PathRng) -> tuple[PathFog, se.PathRng]:
    """What a path meets before `position`: only the camera's ray sees fog."""
    if bounce > 0:
        return no_path_fog(), rng
    return path_fog(scene, ray.direction, position, rng)


def scattering(s: TracedSurface, v: Vec) -> Surface:
    return Surface(s.normal, v, Vec(*ZERO), s.albedo, s.metallic, s.roughness, hit_reflectance(s, v))


def sky_light_sample(scene: FloorScene, s: TracedSurface, v: Vec, rng: se.PathRng) -> tuple[LightSample, se.PathRng]:
    o = LightSample(Vec(*ZERO), Vec(0.0, 1.0, 0.0), Real(0.0))
    if scene.table.edge == 0:
        return o, rng
    pick, rng = se.rng_next_pair(rng)
    within, rng = se.rng_next_pair(rng)
    drawn, density = st.draw_sky(scene.table, pick, within)
    layers, energy = la.layers_toward(s.layers, s.normal, v, s.roughness)
    o.l, weight, pdf = la.layered_towards(scattering(s, v), drawn, s.face_normal, energy, layers)
    o.distance = Real(TRACE_TMAX)
    if not pdf.v > 0.0:
        visit("the drawn sky lies below the surface")
        return o, rng
    visit("the drawn sky lights the surface")
    o.radiance = weight * (pdf / density * se.power_heuristic(density, pdf)) * scene.bounce_sky(s.position, o.l)
    return o, rng


def facing_normal(s: TracedSurface, v: Vec) -> Vec:
    if below(dot(s.normal, v), 1e-4, "the shading normal against the viewer"):
        visit("the face normal shades")
        return s.face_normal
    return s.normal


def emission_towards(s: TracedSurface, v: Vec) -> Vec:
    return s.emissive * la.coat_transmission(la.coat_toward(s.layers, facing_normal(s, v), v))


def emitter_light_sample(scene: FloorScene, s: TracedSurface, arrived: Segment,
                         rng: se.PathRng) -> tuple[LightSample, se.PathRng]:
    o = LightSample(Vec(*ZERO), Vec(0.0, 1.0, 0.0), Real(0.0))
    if scene.emitters.instances == 0:
        return o, rng
    which, rng = se.rng_next_pair(rng)
    part, rng = se.rng_next_pair(rng)
    place, rng = se.rng_next_pair(rng)
    drawn = em.draw_emitter(scene.emitters, which, part, place)
    origin, v = ray_start(s, drawn.position - s.position), -arrived.direction
    towards = drawn.position - origin
    away = length(towards)
    layers, energy = la.layers_toward(s.layers, s.normal, v, s.roughness)
    o.l, weight, density = la.layered_towards(scattering(s, v), towards, s.face_normal, energy, layers)
    o.distance = away * TRACE_LIGHT_SPAN
    if not density.v > 0.0:
        visit("the drawn emitter lies below the surface")
        return o, rng
    visit("the drawn emitter lights the surface")
    pdf = em.emitter_pdf(drawn.density, drawn.normal, o.l, away)
    ray = Segment(origin, Real(TRACE_TMIN), o.l, away, bounced(arrived, s, density))
    o.radiance = weight * (density / pdf * se.power_heuristic(pdf, density)) * emission_towards(
        scene.lamp_surface(ray, away), -o.l)
    return o, rng


def bounced(arrived: Segment, s: TracedSurface, pdf: Real) -> rc.Cone:
    return rc.bounced_cone(arrived.cone, length(s.position - arrived.origin), pdf)


def emission_share(s: TracedSurface, start: Vec, d: Vec, bounce: int, pdf: Real) -> Real:
    if bounce == 0:
        return Real(1.0)
    return se.power_heuristic(pdf, em.emitter_pdf(s.emitter_density, s.face_normal, d, length(s.position - start)))


def next_event(scene: FloorScene, s: TracedSurface | None, arrived: Segment, throughput: Vec, medium: Vec, fog: PathFog,
               rng: se.PathRng, bounces: int) -> tuple[Vec, se.PathRng]:
    """The lights on `s`, or for None a surface that takes none, and the sun in the fog before it."""
    if scene.furnace_on():
        visit("the furnace has no lights")
        return Vec(*ZERO), rng
    lit = Vec(*ZERO)
    if s is not None:
        v = -arrived.direction
        to_sun, rng = drawn_sun_direction(scene, rng)
        sun = sun_light_sample(scene, s, v, to_sun)
        picked, rng = picked_punctual_sample(scene, s, v, rng)
        lit = lit + throughput * (shadowed(scene, s, sun, medium) + shadowed(scene, s, picked, medium))
        if bounces > 0:
            panes = min(bounces - 1, BLEND_LAYERS)
            sky, rng = sky_light_sample(scene, s, v, rng)
            glow, rng = emitter_light_sample(scene, s, arrived, rng)
            for drawn in (sky, glow):
                shared = replace(drawn, glass=PASSES_CLEAR_PANES, panes=panes)
                lit = lit + throughput * shadowed(scene, s, shared, medium)
    point = replace(scene.floor, position=fog.position, face_normal=Vec(*ZERO), layers=la.no_layers())
    return lit + shadowed(scene, point, fog.sun, Vec(*ZERO)), rng


def furnace_surface(scene: FloorScene, s: TracedSurface) -> TracedSurface:
    return replace(s, albedo=Vec(1.0, 1.0, 1.0), emissive=Vec(*ZERO), unlit=False, metallic=scene.furnace.y,
                   layers=la.no_layers(), roughness=clamp(scene.furnace.z, sm.MIN_ROUGHNESS, 1.0))


def path_miss(scene: FloorScene, origin: Vec, d: Vec, bounce: int, pdf: Real) -> Vec:
    if scene.furnace_on():
        visit("furnace sky")
        return Vec(scene.furnace.x, scene.furnace.x, scene.furnace.x)
    if bounce == 0:
        visit("camera sky")
        return d * 0.5 + 0.5
    visit("bounce sky")
    return scene.bounce_sky(origin, d) * se.power_heuristic(pdf, st.sky_table_pdf(scene.table, d))


def probed_depth(scene: FloorScene, ray: Segment) -> tuple[bool, Vec]:
    """The first surface along `ray` that is no glass, or the miss behind it."""
    hit, s = scene.closest(ray)
    while hit and s.layers.glass.transmission.v > 0.0:
        visit("the depth behind glass")
        way = s.position - ray.origin
        ray = replace(ray, tmin=sm.sqrt(dot(way, way)) * 1.00001 + 1e-6)
        hit, s = scene.closest(ray)
    visit("depth probed")
    return hit, s.position


def shaded_surface(scene: FloorScene, s: TracedSurface, v: Vec) -> TracedSurface:
    """The surface as the lobes take it: the furnace's own, and turned to the viewer."""
    if scene.furnace_on():
        s = furnace_surface(scene, s)
    return replace(s, normal=facing_normal(s, v))


def path_end(scene: FloorScene, start: Vec, ray: Segment, s: TracedSurface | None, bounce: int, pdf: Real) -> Vec | None:
    """The light a path ends at, an unlit surface's or for None the sky's; None where it goes on."""
    if s is None:
        return path_miss(scene, start, ray.direction, bounce, pdf)
    if s.unlit and not scene.furnace_on():
        visit("unlit surface")
        return s.albedo
    return None


def carried_bounce(straight: bool, held: tuple[Vec, Real, int], drawn: tuple[Vec, Real, int]) -> tuple[Vec, Real, int]:
    """Where the bounce that a draw shares its light with left, its density and the panes it passed since."""
    if not straight or held[2] == BLEND_LAYERS:
        return drawn
    visit("straight through a pane")
    return held[0], held[1], held[2] + 1


def trace_path(scene: FloorScene, camera: Segment, max_bounces: int, rng: se.PathRng,
               probe: bool) -> tuple[Vec, se.PathRng, bool, Vec, Vec]:
    """The radiance, the rng after it, the depth probe's hit and position, and what the first surface reflects."""
    ray = camera
    depth_hit, depth_position = probed_depth(scene, camera) if probe else (False, Vec(*ZERO))
    reflected: list[Vec] = []
    throughput, radiance, bounce, pdf = Vec(1.0, 1.0, 1.0), Vec(*ZERO), 0, Real(tr.CLEAR_DENSITY)
    looking, medium, start, panes = True, Vec(*ZERO), ray.origin, 0
    while bounce < max_bounces:
        alive, throughput, rng = se.russian_roulette_survives(bounce, throughput, rng)
        if not alive:
            break
        hit, s = scene.closest(ray)
        fog, rng = crossed_fog(scene, ray, s.position if hit else None, bounce, rng)
        radiance = radiance + fog.sky
        throughput = throughput * fog.left
        if hit:
            way = s.position - ray.origin
            throughput = throughput * tr.body_left(medium, sm.sqrt(dot(way, way)))
        v = -ray.direction
        own = path_end(scene, start, ray, s if hit else None, 0 if looking else bounce, pdf)
        if own is not None:
            lit, rng = next_event(scene, None, ray, throughput, medium, fog, rng, 0)
            radiance = radiance + throughput * own + lit
            break
        s = shaded_surface(scene, s, v)
        layers, energy = la.layers_toward(s.layers, s.normal, v, s.roughness)
        s = replace(s, dielectric=tr.dielectric_seen(s.dielectric, layers.glass, s.normal))
        lit, rng = next_event(scene, s, ray, throughput, medium, fog, rng, max_bounces - bounce - 1)
        mirrored = la.layered_albedo(hit_reflectance(s, v).xyz, layers)
        reflected.append(sd.albedo(s.albedo * la.layers_transmission(layers), s.metallic, mirrored, fog.left))
        own = la.coat_transmission(layers) * emission_share(s, start, ray.direction, bounce, pdf)
        radiance = radiance + throughput * (s.emissive * own) + lit
        direction, weight, density, rng = la.layered_bounce(scattering(s, v), s.face_normal, energy, layers, rng)
        if all(c.v == 0.0 for c in weight.c):
            break
        throughput = throughput * weight
        through = tr.goes_through(layers.glass, s.normal, direction)
        medium = tr.medium_along(layers.glass, s.normal, direction, medium)
        clear = through and density.v >= sm.val(tr.CLEAR_DENSITY)
        looking = looking and clear
        if looking:
            visit("looking through clear glass")
        ray = Segment(ray_start(s, direction), Real(TRACE_TMIN), direction, Real(TRACE_TMAX), bounced(ray, s, density))
        start, pdf, panes = carried_bounce(clear and layers.glass.bend.v == 1.0, (start, pdf, panes), (ray.origin, density, 0))
        bounce += 1
    # A path that ends at once met light of its own.
    return radiance, rng, depth_hit, depth_position, [*reflected, Vec(1.0, 1.0, 1.0)][0]
