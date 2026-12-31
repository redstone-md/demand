"""Isles for games that are not about nature, and the machines the isles live on."""

import math

import numpy as np

from nature import ground
from parts import lantern, world

TOP = 30
SIZE = 64


def factory():
    w = world(SIZE, SIZE, 70, 21)
    H, c = ground(w, 23, TOP, "sand2", "red", "red3", 1, bump=0.4)
    for x, y in np.argwhere(H > 0):
        if abs(x - c) < 17 and abs(y - c) < 15:
            w.g[x, y, TOP : H[x, y] + 1] = w.names["steel2" if (x // 4 + y // 4) % 2 else "asphalt"]
            w.g[x, y, TOP + 1 :] = 0
    z = TOP + 1
    # The hall with a saw-tooth roof.
    w.box((c - 4, c, z), (c + 14, c + 13, z + 7), "steel")
    for x in range(-4, 15):
        for y in range(0, 14):
            w.box((c + x, c + y, z + 8), (c + x, c + y, z + 8 + (x + 4) % 6 // 1), "red3")
            if (x + 4) % 6 == 5:
                w.box((c + x, c + y, z + 9), (c + x, c + y, z + 12), "screen")
    for x in range(-2, 14, 4):
        w.box((c + x, c, z + 3), (c + x + 1, c, z + 5), "window")
    w.box((c + 4, c, z), (c + 8, c, z + 4), "case")
    for x, y, h in [(-9, 9, 22), (-14, 7, 17)]:
        for a in range(-2, 3):
            for b in range(-2, 3):
                if abs(a) + abs(b) < 4:
                    for k in range(h):
                        w.set(c + x + a, c + y + b, z + k, "wool" if k // 4 % 2 == h // 4 % 2 else "red_f")
        w.set(c + x, c + y, z + h, "beacon")
    # A conveyor that carries ore into the hall.
    for y in range(-20, 1):
        for x in range(5, 8):
            if H[c + x, c + y] > 0:
                w.set(c + x, c + y, z + 1, "case2" if y % 3 else "yel")
        if y % 5 == 0 and H[c + 5, c + y] > 0:
            for x in (5, 7):
                w.set(c + x, c + y, z, "steel")
    for y in (-14, -8, -3):
        w.box((c + 5, c + y, z + 2), (c + 7, c + y + 2, z + 4), "gold")
    for x, y in [(-10, -7), (-3, -10)]:
        for a in range(-3, 4):
            for b in range(-3, 4):
                if a * a + b * b < 12:
                    w.box((c + x + a, c + y + b, z), (c + x + a, c + y + b, z + 6), "yel")
                if a * a + b * b < 6:
                    w.set(c + x + a, c + y + b, z + 7, "steel")
        w.box((c + x - 3, c + y - 1, z + 3), (c + x - 3, c + y + 1, z + 3), "case")
    lantern(w, c + 11, c - 6, z)
    return w


def fjord():
    w = world(SIZE, SIZE, 70, 23)
    sea = lambda x, y: y < 2 + 3 * math.sin(x * 0.3)
    H, c = ground(w, 23, TOP, "grass", "stone2", "stone", 1, hole=sea)
    for x, y in np.argwhere(H == TOP - 2):
        if sea(x - c, y - c):
            w.g[x, y, TOP - 2] = w.names["sand"]
            w.g[x, y, TOP - 1 : TOP + 1] = w.names["water"]
    # A longship under a striped sail.
    for x in range(-13, 14):
        width = 3.6 * math.sqrt(max(0, 1 - (x / 14) ** 2))
        lift = int((abs(x) / 13) ** 4 * 6)
        for y in range(-4, 5):
            if abs(y) <= width:
                w.set(c + x, c - 9 + y, TOP + lift, "log2")
                if abs(y) > width - 1:
                    w.box((c + x, c - 9 + y, TOP + 1), (c + x, c - 9 + y, TOP + 2 + lift), "plank2")
                    if x % 3 == 0 and abs(x) < 10:
                        w.set(c + x, c - 9 + y + (1 if y > 0 else -1), TOP + 2, "yel" if x % 2 else "red_f")
    for k in range(5):
        w.set(c - 14 - (k > 3), c - 9, TOP + 7 + k, "log2")
        w.set(c + 14, c - 9, TOP + 6 + k // 2, "log2")
    w.box((c, c - 9, TOP), (c, c - 9, TOP + 21), "log")
    for y in range(-7, 8):
        for k in range(8, 20):
            belly = 1 + round(1.6 * math.sin((k - 8) / 11 * math.pi) * math.cos(y / 9))
            w.set(c + belly, c - 9 + y, TOP + k, "red_f" if (y + 7) // 3 % 2 else "wool")
    # The long house on the shore.
    z = TOP + 2
    w.box((c - 12, c + 8, TOP), (c + 9, c + 17, z - 1), "stone2")
    for k in range(9):
        for y in {8 + k // 2 + k // 3, 17 - k // 2 - k // 3}:
            w.box((c - 13, c + y, z + k), (c + 10, c + y, z + k), "log" if k < 3 else "leaf")
    for x in (-12, 9):
        for k in range(8):
            w.box((c + x, c + 9 + k // 2, z + k), (c + x, c + 16 - k // 2, z + k), "plank2")
    for x in (-9, -5, 4, 7):
        w.box((c + x, c + 8, z + 1), (c + x + 1, c + 8, z + 2), "window")
    w.box((c - 1, c + 8, z), (c + 1, c + 8, z + 3), "log2")
    w.box((c - 1, c - 3, TOP + 1), (c + 1, c + 7, TOP + 1), "plank")
    lantern(w, c + 4, c + 5, w.top(c + 4, c + 5) + 1)
    return w


def road():
    w = world(SIZE, SIZE, 70, 25)
    H, c = ground(w, 23, TOP, "grass2", "dirt", "stone", 1, bump=0.3)
    for x, y in np.argwhere(H > 0):
        d = math.hypot(x - c, y - c)
        w.g[x, y, TOP + 1 :] = 0
        w.g[x, y, TOP] = w.names["grass2"]
        if 9 < d < 18:
            turn = math.atan2(y - c, x - c)
            mark = abs(d - 13.5) < 0.6 and int(turn * 5 + 40) % 2
            edge = d < 9.8 or d > 17.2
            w.g[x, y, TOP] = w.names["wool" if mark or edge else "asphalt"]
    z = TOP + 1
    # A truck on the near lane.
    y = c - 17
    w.box((c - 9, y, z), (c + 9, y + 5, z), "case")
    w.box((c - 9, y, z + 1), (c + 3, y + 5, z + 8), "wool")
    w.box((c - 9, y, z + 3), (c + 3, y + 5, z + 4), "led")
    w.box((c + 5, y, z + 1), (c + 9, y + 5, z + 6), "red_f")
    w.box((c + 9, y + 1, z + 4), (c + 9, y + 4, z + 5), "screen")
    w.box((c + 7, y, z + 4), (c + 8, y, z + 5), "screen")
    for q in (0, 5):
        w.set(c + 10, y + q, z + 1, "lamp")
    for x in (-7, -4, 1, 7):
        w.box((c + x, y - 1, z - 1), (c + x + 1, y - 1, z + 1), "case2")
    # A petrol station inside the loop.
    w.box((c - 5, c - 3, z + 8), (c + 5, c + 5, z + 9), "wool")
    w.box((c - 5, c - 3, z + 8), (c + 5, c - 3, z + 8), "led")
    w.box((c - 5, c - 3, z + 8), (c - 5, c + 5, z + 8), "led")
    for x in (-4, 4):
        w.box((c + x, c - 1, z), (c + x, c - 1, z + 7), "steel")
        w.box((c + x, c + 4, z), (c + x, c + 4, z + 7), "steel")
    for x in (-2, 2):
        w.box((c + x, c, z), (c + x + 1, c + 1, z + 3), "red_f")
        w.set(c + x, c, z + 3, "screen")
    for a in (0.6, 1.5, 2.5, 3.6):
        lantern(w, c + round(20 * math.cos(a)), c + round(20 * math.sin(a)), z, post=8)
    return w


def moon():
    w = world(SIZE, SIZE, 76, 27)
    H, c = ground(w, 23, TOP, "dust", "dust2", "dust2", 1, bump=1.2)
    for x0, y0, r in [(-11, -9, 6), (13, 7, 5), (9, -15, 3), (-15, 7, 4)]:
        for x in range(-r - 1, r + 2):
            for y in range(-r - 1, r + 2):
                d = math.hypot(x, y)
                i, j = c + x0 + x, c + y0 + y
                if H[i, j] < 0:
                    continue
                if d < r - 0.5:
                    w.g[i, j, TOP - 1 :] = 0
                elif d < r + 1:
                    w.set(i, j, w.top(i, j) + 1, "dust")
    z = w.top(c + 1, c + 3) + 1
    for k in range(27):
        r = 3.6 if k < 17 else 3.6 * math.sqrt(max(0, 1 - ((k - 17) / 10) ** 2))
        for x in range(-4, 5):
            for y in range(-4, 5):
                if x * x + y * y <= r * r:
                    band = "red_f" if k > 19 or k in (3, 4) else "wool"
                    w.set(c + 1 + x, c + 3 + y, z + 4 + k, band)
    w.box((c, c - 1, z + 15), (c + 2, c, z + 17), "screen")
    for a, b in ((1, 0), (-1, 0), (0, 1), (0, -1)):
        for k in range(9):
            for q in range(3, 8 - k // 2):
                w.set(c + 1 + a * q, c + 3 + b * q, z + k, "red_f")
    w.box((c, c + 2, z + 2), (c + 2, c + 4, z + 3), "lamp")
    # A greenhouse.
    for x in range(-6, 7):
        for y in range(-6, 7):
            for k in range(7):
                d = math.sqrt(x * x + y * y + k * k)
                if d < 6.4 and H[c - 11 + x, c + 9 + y] > 0:
                    w.set(c - 11 + x, c + 9 + y, TOP + 1 + k, "ice" if d > 5.3 else None)
    for x, y in ((-12, 8), (-9, 10), (-11, 12)):
        w.box((c + x, c + y, TOP), (c + x, c + y, TOP + 3), "leaf")
    lantern(w, c + 11, c - 6, w.top(c + 11, c - 6) + 1)
    return w


def tower():
    """A computer at home."""
    w = world(24, 34, 44, 31)
    w.box((3, 3, 2), (18, 30, 40), "case")
    w.box((2, 2, 1), (19, 31, 2), "case2")
    w.box((2, 2, 41), (19, 31, 41), "case2")
    for z0 in (11, 22, 33):
        for x in range(-5, 6):
            for z in range(-5, 6):
                d = math.hypot(x, z)
                w.set(10.5 + x, 3, z0 + z, "led" if 3.8 < d < 5.2 else "case2" if d < 1.5 else "case")
    # A window in the side with the board behind it.
    for y in range(7, 27):
        for z in range(8, 37):
            edge = y in (7, 26) or z in (8, 36)
            part = "steel2" if edge else "deep2"
            if not edge and z in (17, 18, 19):
                part = "steel"
            if not edge and z == 16:
                part = "led"
            if 12 < y < 19 and 23 < z < 32:
                part = "screen" if y in (13, 18) or z in (24, 31) else "case2"
            w.set(3, y, z, part)
    return w


def cloud():
    """A machine rented by the hour."""
    w = world(60, 34, 44, 33)
    for x, y, z, r in [(30, 17, 15, 12), (18, 17, 12, 9), (43, 17, 13, 10), (10, 16, 9, 6), (52, 17, 9, 6), (36, 20, 21, 9), (25, 20, 20, 8)]:
        for i in range(-r, r + 1):
            for j in range(-r, r + 1):
                for k in range(-r, r + 1):
                    if i * i + (j * 1.15) ** 2 + (k * 1.1) ** 2 < r * r and z + k > 5:
                        w.set(x + i, y + j, z + k, "white")
    w.box((21, 2, 7), (39, 12, 21), "case")
    for q in range(4):
        z = 8 + q * 3 + q // 2
        w.box((22, 2, z), (38, 2, z + 1), "case2")
        w.box((23, 2, z), (24, 2, z), "led")
        w.set(27, 2, z, "lamp")
        w.box((31, 2, z), (37, 2, z), "steel2")
    return w


def vault():
    """Where the backups go."""
    w = world(34, 28, 32, 35)
    w.box((2, 3, 2), (31, 25, 28), "steel2")
    w.box((3, 2, 3), (30, 2, 27), "steel")
    w.box((5, 1, 5), (28, 1, 25), "steel2")
    for x in range(-7, 8):
        for z in range(-7, 8):
            d = math.hypot(x, z)
            if 5 < d < 6.6 or (abs(x) < 1 or abs(z) < 1) and d < 6 or d < 2:
                w.set(16.5 + x, 0, 15 + z, "yel" if d >= 2 else "led")
    for x in (3, 30):
        for z in (4, 15, 26):
            w.box((x - (x == 3), 1, z - 1), (x + (x == 30), 2, z + 1), "case")
    for x in (4, 27):
        w.box((x, 5, 0), (x + 2, 8, 1), "case")
        w.box((x, 20, 0), (x + 2, 23, 1), "case")
    return w
