"""The reference model of common/blend_chance.slang."""
from shader_model import Real, visit
from shader_model_estimator import PathRng, mix_bits

EVERY, MOST, SEEN = 0, 1, 2
M32 = 0xFFFFFFFF


def blend_choice(rng: PathRng, ray: int) -> int:
    return mix_bits(rng.seed ^ mix_bits(rng.index ^ mix_bits((rng.dimension * 4 + ray) & M32))) | 4


def passes_blend(choice: int, mesh: int, primitive: int, alpha: float) -> bool:
    if choice == EVERY:
        visit("every one")
        return False
    if choice == MOST:
        visit("most")
        return alpha <= 0.5
    if choice == SEEN:
        visit("all that is seen")
        return alpha <= 0.0
    drawn = (mix_bits(choice ^ mix_bits(primitive ^ mix_bits(mesh))) >> 8) / float(1 << 24)
    visit("passed by chance" if drawn >= alpha else "met by chance")
    return drawn >= alpha


def behind_blend(t: Real) -> Real:
    return t * 1.00001 + 1e-6
