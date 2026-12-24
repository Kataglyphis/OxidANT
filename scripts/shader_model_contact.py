"""The f64 model of contact_shadow.slang: the walk over the depth buffer towards the sun."""
from collections.abc import Callable

from shader_model import Real, below, real, rmax, saturate, visit

STEPS = 12
THICKNESS = 0.25
FADE = 0.3


def hidden(buried: Real, reach: Real, along: Real) -> Real:
    if not below(0.0, buried, "the visible surface"):
        visit("before the surface")
        return real(0.0)
    if not below(buried, THICKNESS * reach, "the caster's far side"):
        visit("behind the caster")
        return real(0.0)
    share = saturate((1.0 - along) / FADE)
    visit("in the caster" if share.v == 1.0 else "fading out")
    return share


def visibility(buried: Callable[[Real], Real], reach: Real, shift: Real) -> Real:
    most = real(0.0)
    for index in range(STEPS):
        along = (real(index + 1) - shift) / STEPS
        most = rmax(most, hidden(buried(along), reach, along))
    return 1.0 - most
