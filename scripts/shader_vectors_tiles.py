"""light_tiles' cases and evaluation for generate-shader-vectors.py, over light_tiles_test.slang's PatternGrid."""
import shader_model as sm
from shader_vector_format import Module, Values, out, ports, word

# limits.slang's, which the kernel's module reads.
LIGHT_TILE_SIZE = 16
MAX_LIGHTS_PER_TILE = 32


def tile_lights(i: Values) -> tuple[int, int, bool]:
    """The PatternGrid lookup: its every tile counts `entry_count` and offsets at tile * 64 + 5."""
    tile_w, tile_h, light_count = word(i, "tile_w"), word(i, "tile_h"), word(i, "light_count")
    if tile_w == 0 or tile_h == 0:
        sm.visit("no grid")
        return light_count, 0, False
    column, row = int(i["frag"][0]) // LIGHT_TILE_SIZE, int(i["frag"][1]) // LIGHT_TILE_SIZE
    if column > tile_w - 1 or row > tile_h - 1:
        sm.visit("edge clamp")
    tile = min(row, tile_h - 1) * tile_w + min(column, tile_w - 1)
    count = word(i, "entry_count")
    if count > MAX_LIGHTS_PER_TILE:
        sm.visit("overflow")
        return light_count, 0, False
    sm.visit("listed")
    return count, tile * 64 + 5, True


def evaluate_light_tiles(i: Values) -> dict[str, list[float]]:
    count, offset, listed = tile_lights(i)
    j = word(i, "j")
    return {
        "tile_lights.count": [count],
        "tile_lights.offset": [offset],
        "tile_lights.listed": [int(listed)],
        "tile_light_index": [(offset + j) * 3 + 1 if listed else j],
    }


def light_tiles_cases() -> list[tuple[str, Values]]:
    base: Values = {"frag": [40.5, 20.5], "tile_w": [8], "tile_h": [5], "light_count": [100], "entry_count": [3],
                    "j": [1]}
    rows: list[tuple[str, Values]] = [
        ("an interior fragment reads its own tile", {}),
        ("the first fragment of a tile", {"frag": [32.0, 16.0]}),
        ("the last fragment of a tile", {"frag": [47.5, 31.5]}),
        ("the top-left tile", {"frag": [0.5, 0.5]}),
        ("a fragment past the right edge clamps to the last column", {"frag": [200.5, 20.5]}),
        ("a fragment past the bottom edge clamps to the last row", {"frag": [40.5, 90.5]}),
        ("a fragment past both edges clamps to the last tile", {"frag": [500.5, 500.5]}),
        ("an empty tile shades no light", {"entry_count": [0], "j": [0]}),
        ("a tile at the cap lists its lights", {"entry_count": [MAX_LIGHTS_PER_TILE], "j": [31]}),
        ("a tile one over the cap shades every light", {"entry_count": [MAX_LIGHTS_PER_TILE + 1], "j": [57]}),
        ("a tile far over the cap shades every light", {"entry_count": [256], "j": [99]}),
        ("no tiles across shade every light", {"tile_w": [0], "j": [7]}),
        ("no tiles down shade every light", {"tile_h": [0], "j": [7]}),
        ("the first index of a listed tile", {"j": [0]}),
        ("a single-tile grid", {"tile_w": [1], "tile_h": [1], "frag": [9.5, 3.5], "j": [2]}),
        ("a wide grid's far column", {"tile_w": [120], "tile_h": [68], "frag": [1919.5, 1079.5], "j": [4]}),
    ]
    return [(name, base | row) for name, row in rows]


MODULES = [
    Module("light_tiles", ports("frag:2 tile_w/u32 tile_h/u32 light_count/u32 entry_count/u32 j/u32"), [
        out("tile_lights.count", 1), out("tile_lights.offset", 1), out("tile_lights.listed", 1),
        out("tile_light_index", 1),
    ], evaluate_light_tiles, light_tiles_cases(), {"no grid", "edge clamp", "listed", "overflow"}),
]
