"""The f64 model of path_estimator.slang: the sampler, Russian roulette and the bounce."""
import math
from dataclasses import dataclass, replace

from shader_model import (
    M32,
    PI,
    Real,
    Surface,
    Vec,
    below,
    brdf_sampled,
    clamp,
    cos,
    cross,
    dot,
    fresnel_schlick,
    normalize,
    real,
    reflect,
    rmax,
    sin,
    sqrt,
    visit,
)


@dataclass(frozen=True)
class PathRng:
    seed: int
    index: int
    dimension: int


def mix_bits(x: int) -> int:
    state = (x * 747796405 + 2891336453) & M32
    word = (((state >> ((state >> 28) + 4)) ^ state) * 277803737) & M32
    return (word >> 22) ^ word


def reversebits(x: int) -> int:
    return int(f"{x:032b}"[::-1], 2)


def owen_scramble(x: int, seed: int) -> int:
    x = reversebits(x)
    x ^= (x * 0x3D20ADEA) & M32
    x = (x + seed) & M32
    x = (x * ((seed >> 16) | 1)) & M32
    x ^= (x * 0x05526C56) & M32
    x ^= (x * 0x53A22864) & M32
    return reversebits(x)


def sobol_second(index: int) -> int:
    """From the direction numbers, not the kernel's matrix steps, so the one checks the other."""
    x, direction = 0, 1 << 31
    while index:
        if index & 1:
            x ^= direction
        index >>= 1
        direction ^= direction >> 1
    return x


def path_rng_seed(pixel_index: int, stream: int) -> PathRng:
    return PathRng(mix_bits(pixel_index), stream, 0)


def rng_next(rng: PathRng) -> tuple[Real, PathRng]:
    pair = mix_bits(rng.seed ^ mix_bits(rng.dimension >> 1))
    index = owen_scramble(rng.index, pair)
    second = rng.dimension & 1 != 0
    bits = sobol_second(index) if second else reversebits(index)
    word = owen_scramble(bits, mix_bits(pair ^ (2 if second else 1)))
    return Real(float(word)) / 4294967295.0, replace(rng, dimension=rng.dimension + 1)


def rng_next_pair(rng: PathRng) -> tuple[Vec, PathRng]:
    if rng.dimension & 1:
        visit("a pair skips a dimension")
        rng = replace(rng, dimension=rng.dimension + 1)
    x, rng = rng_next(rng)
    y, rng = rng_next(rng)
    return Vec(x, y), rng


def russian_roulette_survives(bounce: int, throughput: Vec, rng: PathRng) -> tuple[bool, Vec, PathRng]:
    if bounce < 3:
        visit("roulette not yet")
        return True, throughput, rng
    survival = clamp(rmax(throughput.x, rmax(throughput.y, throughput.z)), 0.05, 0.95)
    drawn, rng = rng_next(rng)
    if below(survival, drawn, "roulette"):
        visit("roulette ends the path")
        return False, throughput, rng
    visit("roulette keeps the path")
    return True, throughput / survival, rng


def orthonormal_basis(n: Vec) -> tuple[Vec, Vec]:
    s = real(1.0 if n.z.v >= 0.0 else -1.0)
    a = -1.0 / (s + n.z)
    c = n.x * n.y * a
    return Vec(1.0 + s * n.x * n.x * a, s * c, -s * n.x), Vec(c, s + n.y * n.y * a, -n.y)


def cosine_direction(n: Vec, u: Vec) -> Vec:
    theta = 2.0 * real(PI) * u.x
    z = 2.0 * u.y - 1.0
    r = sqrt(rmax(1.0 - z * z, 0.0))
    direction = n + Vec(r * cos(theta), r * sin(theta), z)
    return n if below(dot(direction, direction), 1e-8, "lobe tip") else direction


def sample_ggx_visible_normal(v: Vec, alpha: Real, u: Vec) -> Vec:
    vh = normalize(Vec(alpha * v.x, alpha * v.y, v.z))
    length_squared = vh.x * vh.x + vh.y * vh.y
    if length_squared.v > 0.0:
        t1 = Vec(-vh.y, vh.x, 0.0) / sqrt(length_squared)
    else:
        visit("view along the normal")
        t1 = Vec(1.0, 0.0, 0.0)
    t2 = cross(vh, t1)
    r = sqrt(u.x)
    phi = 2.0 * real(PI) * u.y
    p1 = r * cos(phi)
    p2 = r * sin(phi)
    s = 0.5 * (1.0 + vh.z)
    p2 = (1.0 - s) * sqrt(rmax(1.0 - p1 * p1, 0.0)) + s * p2
    nh = t1 * p1 + t2 * p2 + vh * sqrt(rmax(1.0 - p1 * p1 - p2 * p2, 0.0))
    return normalize(Vec(alpha * nh.x, alpha * nh.y, rmax(nh.z, 1e-6)))


def ggx_visible_normal_pdf(n_dot_v: Real, n_dot_h: Real, alpha: Real) -> Real:
    a2 = alpha * alpha
    d = n_dot_h * n_dot_h * (a2 - 1.0) + 1.0
    ndf = a2 / (PI * d * d)
    g1 = 2.0 * n_dot_v / (n_dot_v + sqrt(a2 + (1.0 - a2) * n_dot_v * n_dot_v))
    return ndf * g1 / (4.0 * n_dot_v)


def specular_lobe_probability(albedo: Vec, metallic: Real, reflectance: Vec, n_dot_v: Real) -> Real:
    luma = Vec(0.2126, 0.7152, 0.0722)
    fresnel = fresnel_schlick(n_dot_v, reflectance)
    specular = dot(fresnel, luma)
    diffuse = dot((1.0 - fresnel) * (1.0 - metallic) * albedo, luma)
    return clamp(specular / rmax(specular + diffuse, 1e-6), 0.1, 1.0)


def bounce_direction(s: Surface, specular: Real, rng: PathRng) -> tuple[Vec, PathRng]:
    t, b = orthonormal_basis(s.n)
    u, rng = rng_next_pair(rng)
    if below(u.x, specular, "lobe"):
        visit("specular lobe")
        u = Vec(u.x / specular, u.y)
        local = Vec(dot(s.v, t), dot(s.v, b), dot(s.v, s.n))
        h = sample_ggx_visible_normal(local, s.roughness * s.roughness, u)
        return reflect(-s.v, t * h.x + b * h.y + s.n * h.z), rng
    visit("diffuse lobe")
    return cosine_direction(s.n, Vec((u.x - specular) / (1.0 - specular), u.y)), rng


def drawn_index(u: Real, count: int) -> int:
    """One of `count` things by a uniform number, kept off the steps between them."""
    scaled = u * float(count)
    index = min(math.floor(scaled.v), count - 1)
    if index > 0:
        below(float(index), scaled, "the draw against its thing's near side")
    if index + 1 < count:
        below(scaled, float(index + 1), "the draw against its thing's far side")
    return index


def power_heuristic(pdf: Real, other: Real) -> Real:
    if not other.v > 0.0:
        visit("no other technique")
        return Real(1.0)
    largest = rmax(pdf, other)
    a, b = pdf / largest, other / largest
    return a * a / (a * a + b * b)


def bounce_towards(s: Surface, direction: Vec, face_normal: Vec) -> tuple[Vec, Vec, Real]:
    """The unit direction, its weight f n.l / pdf and that density; sets `s.l`."""
    s.l = normalize(direction)
    n_dot_l = dot(s.n, s.l)
    if not below(0.0, n_dot_l, "below the surface") or not below(0.0, dot(face_normal, s.l), "below the face"):
        visit("the path ends below a surface")
        return s.l, Vec(0.0, 0.0, 0.0), Real(0.0)
    n_dot_v = rmax(dot(s.n, s.v), 1e-4)
    specular = specular_lobe_probability(s.albedo, s.metallic, s.reflectance, n_dot_v)
    n_dot_h = rmax(dot(s.n, normalize(s.v + s.l)), 0.0)
    pdf = specular * ggx_visible_normal_pdf(n_dot_v, n_dot_h, s.roughness * s.roughness)
    pdf = pdf + (1.0 - specular) * n_dot_l / PI
    return s.l, brdf_sampled(s) / rmax(pdf, 1e-6), pdf


def sample_bounce(s: Surface, face_normal: Vec, rng: PathRng) -> tuple[Vec, Vec, Real, PathRng]:
    """`s.l` is unused."""
    specular = specular_lobe_probability(s.albedo, s.metallic, s.reflectance, rmax(dot(s.n, s.v), 1e-4))
    direction, rng = bounce_direction(s, specular, rng)
    return *bounce_towards(s, direction, face_normal), rng
