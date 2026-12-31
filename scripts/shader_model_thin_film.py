"""The f64 model of thin_film.slang: the colours of a film's two reflections, and the reflectance the lobes take them as."""
import shader_model as sm
from shader_model import Real, Vec, below, clamp, dot, real, rmax, rmin, visit
from shader_model_clouds import exp_

NANOMETRES = 1e-9
RED = (2.689655, -1.275862, -0.413793)
GREEN = (-1.022108, 1.978287, 0.043821)
BLUE = (0.061224, -0.224490, 1.163266)
BRIGHTEST_BASE = 0.9999


def film_colour(way: Real, shift: Vec) -> Vec:
    """The mean of cos(turn + shift) over the CIE curves, each a Gaussian (red's two) of area 1."""
    turn = 2.0 * real(sm.PI) * NANOMETRES * way

    def hump(place: float, spread: float, by: Real) -> Real:
        return sm.cos(place * turn + by) * exp_(-spread * (turn * turn))

    x = 0.846202 * hump(1.6810e6, 4.3278e9, shift.x) + 0.153798 * hump(2.2399e6, 4.5282e9, shift.x)
    xyz = Vec(x, hump(1.7953e6, 9.3046e9, shift.y), hump(2.2084e6, 6.6121e9, shift.z))
    return Vec(dot(Vec(*RED), xyz), dot(Vec(*GREEN), xyz), dot(Vec(*BLUE), xyz))


def schlick(cosine: Real, facing: Real) -> Real:
    return sm.fresnel_schlick(cosine, Vec(facing, facing, facing, 1.0)).x


def film_mirrors(base: Vec, ior: Real, thickness: Real, cosine: Real) -> Vec:
    faded = clamp(thickness / 0.03, 0.0, 1.0)
    if faded.v < 1.0:
        visit("no film")
    index = 1.0 + (ior - 1.0) * faded * faded * (3.0 - 2.0 * faded)
    inside = sm.sqrt(1.0 - (1.0 - cosine * cosine) / (index * index))
    face = (index - 1.0) / (index + 1.0)
    front = schlick(cosine, face * face)
    way = 2.0 * index * thickness * inside

    def waves(facing: Real) -> tuple[Real, Real, Real, Real]:
        """The two waves' mean, how far their first order swings about it, and their turn against each other."""
        root = sm.sqrt(clamp(facing, 0.0, BRIGHTEST_BASE))
        below_it = (1.0 + root) / (1.0 - root)
        step = (below_it - index) / (below_it + index)
        back = schlick(inside, step * step)
        denser = not below(below_it, index, "the base's index against the film's")
        visit("over a denser base" if denser else "over a thinner base")
        echo = rmin(front * back, BRIGHTEST_BASE)
        again = (1.0 - front) * (1.0 - front) * back / (1.0 - echo)
        root_echo = sm.sqrt(echo)
        return front + again, 2.0 * (again - (1.0 - front)) * root_echo, root_echo, real(sm.PI) * (1.0 if denser else 2.0)

    each = [waves(channel) for channel in base.xyz.c]
    shift = Vec(*(turn for *_, turn in each))
    first, second = film_colour(way, shift), film_colour(2.0 * way, shift * 2.0)
    return Vec(*(sm.saturate(mean + swing * a + swing * echo * b)
                 for (mean, swing, echo, _), a, b in zip(each, first.c, second.c, strict=True)))


def film_seen(reflectance: Vec, film: Vec, cosine: Real, inside: bool = False) -> Vec:
    """film_toward's row; `cosine` is the one outside, seen from inside a body or not."""
    if inside:
        visit("a film seen from inside")
        mirrored = film_mirrors(reflectance.xyz, film.y, film.z, cosine)
        return Vec(mirrored.x, mirrored.y, mirrored.z, rmax(mirrored.x, rmax(mirrored.y, mirrored.z)))
    cosine = clamp(cosine, 0.01, 1.0)
    grazing = sm.pow_(1.0 - cosine, 5.0)
    mirrored = film_mirrors(reflectance.xyz, film.y, film.z, cosine)
    facing = sm.each(lambda channel: sm.saturate((channel - grazing) / (1.0 - grazing)), mirrored)
    return Vec(facing.x, facing.y, facing.z, 1.0)


def filmed(reflectance: Vec, film: Vec, seen: Vec) -> Vec:
    return reflectance + (seen - reflectance) * film.x


def filmed_toward(reflectance: Vec, film: Vec, n: Vec, v: Vec) -> Vec:
    """What a surface seen from outside reflects."""
    if not film.x.v > 0.0:
        return reflectance
    visit("a film")
    return filmed(reflectance, film, film_seen(reflectance, film, dot(n, v)))
