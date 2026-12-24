"""The islands of the waiting room, as console commands every version since 1.20.5 knows."""

import math
from dataclasses import dataclass, field

CENTER = 8
GROUND = 64
TOP = GROUND + 1
RADIUS = 6.4


@dataclass
class Island:
    """What an island is made of. Positions of `details` are x, y, z."""

    surface: str
    under: str
    core: str
    # Strewn in the ground: near the surface, and deep below.
    specks: tuple
    details: list = field(default_factory=list)
    tree: object = None
    time: int = 12200
    # Where a player appears, and where they look.
    view: tuple = (10.5, TOP, 12.5, 155.0, 2.0)


def noise(x, z):
    """A steady ragged edge, the same on every run."""
    return math.sin(x * 1.7 + z * 0.6) * 0.5 + math.cos(z * 1.3 - x * 0.8) * 0.5


def ground(island):
    for x in range(1, 16):
        for z in range(1, 16):
            depth = RADIUS + noise(x, z) * 0.7 - math.hypot(x - CENTER, z - CENTER)
            if depth <= 0:
                # An invisible floor one step down, so nobody falls off.
                yield x, GROUND - 1, z, "barrier"
                continue
            thick = 1 + round(depth * 1.1 + noise(z, x))
            for down in range(max(1, thick)):
                block = island.surface if down == 0 else island.under if down < 3 else island.core
                if down and (x * 7 + z * 13 + down * 5) % 17 == 0:
                    block = island.specks[down > 3]
                yield x, GROUND - down, z, block


def round_tree(x, z, log, leaves):
    """A trunk with one branch and a wide flat crown."""
    for up in range(1, 6):
        yield x, GROUND + up, z, log
    yield x + 1, GROUND + 4, z, f"{log}[axis=x]"
    for dx in range(-3, 5):
        for dz in range(-3, 4):
            for up in range(4, 8):
                away = math.hypot(dx - 0.5, dz, (up - 5.2) * 1.7)
                trunk = dx == 0 and dz == 0 and up < 6 or dx == 1 and dz == 0 and up == 4
                if away < 3.3 + noise(dx, dz) * 0.4 and not trunk:
                    yield x + dx, GROUND + up, z + dz, leaves


def spruce(x, z, height):
    """A fir with snow on its branches."""
    for up in range(1, height):
        yield x, GROUND + up, z, "spruce_log"
    for up in range(2, height + 1):
        reach = 0 if up == height else 1 + (height - up) // 3 if (height - up) % 2 else (height - up) // 3
        for dx in range(-reach, reach + 1):
            for dz in range(-reach, reach + 1):
                if abs(dx) + abs(dz) <= reach + 0.5 and (dx or dz or up == height):
                    yield x + dx, GROUND + up, z + dz, "spruce_leaves[persistent=true]"
                    if abs(dx) + abs(dz) == reach:
                        yield x + dx, GROUND + up + 1, z + dz, "snow"


def fungus(x, z):
    """A huge crimson fungus."""
    for up in range(1, 6):
        yield x, GROUND + up, z, "crimson_stem"
    for dx in range(-2, 3):
        for dz in range(-2, 3):
            if abs(dx) == 2 and abs(dz) == 2:
                continue
            edge = max(abs(dx), abs(dz)) == 2
            block = "shroomlight" if (dx, dz) in ((1, 1), (-1, 2)) else "nether_wart_block"
            yield x + dx, GROUND + (5 if edge else 6), z + dz, block
            if (dx, dz) in ((2, 0), (-2, 1), (0, 2)):
                yield x + dx, GROUND + 4, z + dz, "weeping_vines"


def chorus(x, z):
    """Branches leave from the top of a stem only: a plant with others beside, above and below it breaks."""
    for dx, dz, heights in ((0, 0, range(1, 5)), (1, 0, range(4, 7)), (-1, 0, (4, 5)), (0, 1, (4,))):
        for up in heights:
            yield x + dx, GROUND + up, z + dz, "chorus_plant"
    for dx, up, dz in ((1, 7, 0), (-1, 6, 0), (0, 5, 1)):
        yield x + dx, GROUND + up, z + dz, "chorus_flower"


def at(block, *places):
    return [(x, TOP, z, block) for x, z in places]


SEATS = [*at("spruce_stairs[facing=west]", (6, 8)), *at("spruce_stairs[facing=east]", (10, 8))]
STONES = ((4, 7), (7, 4), (10, 5), (9, 11), (6, 11), (12, 8), (5, 5))

# In the order the agent knows them; the first is what a server gets unless its owner picks another.
ISLANDS = {
    "cherry": Island("grass_block", "dirt", "stone", ("rooted_dirt", "amethyst_block"), [
        *at("campfire", (8, 8)), *SEATS, *at("lantern", (11, 10), (4, 10)), (5, GROUND + 3, 6, "lantern[hanging=true]"),
        *at("pink_petals[flower_amount=4]", *STONES), *at("short_grass", (11, 6), (3, 8), (10, 12)),
        *at("azalea", (12, 9)), *at("fern", (7, 13)),
    ], lambda: round_tree(6, 5, "cherry_log", "cherry_leaves[persistent=true]")),
    "winter": Island("snow_block", "packed_ice", "stone", ("blue_ice", "blue_ice"), [
        *at("campfire", (8, 8)), *SEATS, *at("lantern", (11, 10), (4, 10), (11, 5)),
        *at("snow[layers=2]", *STONES), *at("snow[layers=3]", (11, 6), (3, 8), (10, 12)),
        *at("spruce_log[axis=x]", (12, 9)), *at("sweet_berry_bush[age=3]", (7, 13), (4, 11)),
    ], lambda: [*spruce(5, 5, 8), *spruce(9, 4, 5)], time=13200),
    "nether": Island("crimson_nylium", "netherrack", "blackstone", ("magma_block", "gilded_blackstone"), [
        *at("soul_campfire", (8, 8)), *at("polished_blackstone_stairs[facing=west]", (6, 8)),
        *at("polished_blackstone_stairs[facing=east]", (10, 8)), *at("soul_lantern", (11, 10), (4, 10)),
        *at("crimson_roots", *STONES), *at("crimson_fungus", (11, 6), (3, 8), (10, 12)),
        *at("polished_blackstone_wall", (12, 9)), (12, TOP + 1, 9, "soul_lantern"),
    ], lambda: fungus(6, 5), time=18000),
    "end": Island("end_stone", "end_stone", "obsidian", ("end_stone", "crying_obsidian"), [
        *at("soul_campfire", (8, 8)), *at("purpur_stairs[facing=west]", (6, 8)),
        *at("purpur_stairs[facing=east]", (10, 8)), *at("end_rod", (11, 10), (4, 10), (12, 6)),
        *at("purpur_pillar", (10, 4)), (10, TOP + 1, 4, "purpur_pillar"), (10, TOP + 2, 4, "end_rod"),
        *at("purple_carpet", (9, 11), (6, 11)),
    ], lambda: chorus(6, 5), time=18000),
}


def rules():
    """Stops everything that would change the scene."""
    yield "forceload add -32 -32 47 47"
    # Rules were renamed in 1.21.11; a version answers the names it does not know with an error.
    for old, new, value in (("doDaylightCycle", "advance_time", "false"), ("doWeatherCycle", "advance_weather", "false"),
                            ("randomTickSpeed", "random_tick_speed", "0"), ("spawnRadius", "respawn_radius", "0"),
                            ("doTileDrops", "block_drops", "false")):
        yield f"gamerule {old} {value}"
        yield f"gamerule {new} {value}"


def commands(island):
    """Sets the scene: the light, the island in place of the last one, and invisible walls around it."""
    yield f"fill 0 {GROUND - 14} 0 16 {GROUND + 16} 16 minecraft:air"
    yield f"time set {island.time}"
    for x, y, z, block in (*ground(island), *island.tree(), *island.details):
        yield f"setblock {x} {y} {z} minecraft:{block}"
    top = GROUND + 12
    for box in (f"0 {GROUND - 1} 0 0 {top} 16", f"16 {GROUND - 1} 0 16 {top} 16", f"0 {GROUND - 1} 0 16 {top} 0",
                f"0 {GROUND - 1} 16 16 {top} 16"):
        yield f"fill {box} minecraft:barrier"
    yield f"setworldspawn 10 {TOP} 12"
