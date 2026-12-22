"""The island of the waiting room, as console commands every version since 1.20.5 knows."""

import math

CENTER = 8
GROUND = 64
RADIUS = 6.4
# Where a player appears, and where they look: at the fire and the tree behind it.
VIEW = (10.5, GROUND + 1, 12.5, 155.0, 2.0)


def noise(x, z):
    """A steady ragged edge, the same on every run."""
    return math.sin(x * 1.7 + z * 0.6) * 0.5 + math.cos(z * 1.3 - x * 0.8) * 0.5


def island():
    for x in range(1, 16):
        for z in range(1, 16):
            depth = RADIUS + noise(x, z) * 0.7 - math.hypot(x - CENTER, z - CENTER)
            if depth <= 0:
                # An invisible floor one step down, so nobody falls off.
                yield x, GROUND - 1, z, "barrier"
                continue
            thick = 1 + round(depth * 1.1 + noise(z, x))
            for down in range(max(1, thick)):
                block = "grass_block" if down == 0 else "dirt" if down < 3 else "stone"
                if down and (x * 7 + z * 13 + down * 5) % 17 == 0:
                    block = "amethyst_block" if down > 3 else "rooted_dirt"
                yield x, GROUND - down, z, block


def cherry_tree(x, z):
    for up in range(1, 6):
        yield x, GROUND + up, z, "cherry_log"
    yield x + 1, GROUND + 4, z, "cherry_log[axis=x]"
    for dx in range(-3, 5):
        for dz in range(-3, 4):
            for up in range(4, 8):
                away = math.hypot(dx - 0.5, dz, (up - 5.2) * 1.7)
                trunk = dx == 0 and dz == 0 and up < 6 or dx == 1 and dz == 0 and up == 4
                if away < 3.3 + noise(dx, dz) * 0.4 and not trunk:
                    yield x + dx, GROUND + up, z + dz, "cherry_leaves[persistent=true]"


def details():
    top = GROUND + 1
    yield 8, top, 8, "campfire"
    yield 6, top, 8, "spruce_stairs[facing=west]"
    yield 10, top, 8, "spruce_stairs[facing=east]"
    yield 11, top, 10, "lantern"
    yield 4, top, 10, "lantern"
    yield 5, GROUND + 3, 6, "lantern[hanging=true]"
    for x, z in ((4, 7), (7, 4), (10, 5), (9, 11), (6, 11), (12, 8), (5, 5)):
        yield x, top, z, "pink_petals[flower_amount=4]"
    for x, z in ((11, 6), (3, 8), (10, 12)):
        yield x, top, z, "short_grass"
    yield 12, top, 9, "azalea"
    yield 7, top, 13, "fern"


def commands():
    """Sets the scene: a still evening, the island, and invisible walls around it."""
    yield "forceload add -32 -32 47 47"
    # Rules were renamed in 1.21.11; a version answers the names it does not know with an error.
    for old, new, value in (("doDaylightCycle", "advance_time", "false"), ("doWeatherCycle", "advance_weather", "false"),
                            ("randomTickSpeed", "random_tick_speed", "0"), ("spawnRadius", "respawn_radius", "0")):
        yield f"gamerule {old} {value}"
        yield f"gamerule {new} {value}"
    yield "time set 12200"
    for x, y, z, block in (*island(), *cherry_tree(6, 5), *details()):
        yield f"setblock {x} {y} {z} minecraft:{block}"
    top = GROUND + 12
    for box in (f"0 {GROUND - 1} 0 0 {top} 16", f"16 {GROUND - 1} 0 16 {top} 16", f"0 {GROUND - 1} 0 16 {top} 0",
                f"0 {GROUND - 1} 16 16 {top} 16"):
        yield f"fill {box} minecraft:barrier"
    yield f"setworldspawn 10 {GROUND + 1} 12"
