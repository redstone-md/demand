"""Writes the outer shell of every model to one file the site can load.

Run it from any folder: `python3 export.py`. The file starts with the length of a JSON head, the head, and then
four bytes for every block: x, y, z and the number of its colour.
"""

import json
import struct
from pathlib import Path

import numpy as np

import built
import nature
from parts import PAL, GLOW, WATER

OUTPUT = Path(__file__).parents[2] / "src/assets/models.bin"
NATURE = ("forest", "snow", "desert", "mine", "deep")
BUILT = ("factory", "fjord", "road", "moon", "tower", "cloud", "vault")
SIDES = ((1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1))


def touched(cells):
    """Cells with a neighbour in `cells`."""
    return np.logical_or.reduce([np.roll(cells, side, (0, 1, 2)) for side in SIDES])


def shell(grid):
    """The blocks somebody outside can see: those that touch the air around the model."""
    grid = np.pad(grid, 1)
    air = np.zeros(grid.shape, bool)
    air[0] = True
    while True:
        more = air | touched(air) & (grid == 0)
        if (more == air).all():
            break
        air = more
    return np.argwhere(touched(air) & (grid > 0)), grid


def main():
    colours = [[name, *spec[:2], 0, 0] for name, spec in PAL.items()]
    colours += [[name, spec[0], 0.06, 2, spec[1]] for name, spec in GLOW.items()]
    colours += [[name, spec, 0.02, 1, 0] for name, spec in WATER.items()]
    colours.append(["ice", "#a9d8ee", 0.03, 3, 0])
    models, body = {}, b""
    for name in NATURE + BUILT:
        world = nature.build(name) if name in NATURE else getattr(built, name)()
        blocks, grid = shell(world.g)
        ids = grid[tuple(blocks.T)]
        models[name] = {"size": world.g.shape, "count": len(blocks)}
        body += np.c_[blocks - 1, ids].astype(np.uint8).tobytes()
        print(name, len(blocks))
    head = json.dumps({"colours": [colour[1:] for colour in colours], "models": models}).encode()
    head += b" " * (-len(head) % 4)
    OUTPUT.write_bytes(struct.pack("<I", len(head)) + head + body)


main()
