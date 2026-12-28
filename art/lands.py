import paint as a
from paint import *

lands = [
    (
        "397a45",
        "9cc959",
        "58a149",
        "ffe688",
        ["224240", "226648", "388c49", "7aae43", "badb54"],
        ["2897c2", "ffe9b2", "fffae4", "8ddce7"],
        ["4881a2", "c4e3ce", "76b7b7", "f5ffeb"],
    ),
    (
        "a05538",
        "eeb15b",
        "d88343",
        "fff1a6",
        ["532946", "974037", "bd5432", "ea8333", "ffd164"],
        ["745597", "ffad54", "fffcb9", "ed8045"],
        ["9e5860", "ffbf75", "d8865e", "ffcf82"],
    ),
    (
        "5885ac",
        "e5fffc",
        "9dcedf",
        "ffffff",
        ["2a4268", "3d6c91", "83a8ce", "cbe2f7", "fffdea"],
        ["4063ab", "77e3ef", "edfffe", "9faee2"],
        ["4d75ac", "acd6e5", "7499ca", "effeff"],
    ),
    (
        "39234a",
        "956084",
        "583460",
        "ff705e",
        ["241932", "443053", "733763", "a6466a", "ee6c66"],
        ["1a1735", "e64846", "ffce7a", "852349"],
        ["442447", "a0314b", "843453", "dd624c"],
    ),
]
regions = [
    [(91, 192), (196, 119), (207, 246), (313, 177), (405, 249), (434, 117), (548, 185)],
    [(79, 231), (135, 132), (193, 251), (265, 165), (369, 244), (402, 125), (536, 208)],
    [(551, 212), (438, 257), (465, 123), (328, 190), (207, 124), (197, 251), (81, 184)],
    [(72, 157), (173, 111), (154, 240), (277, 191), (381, 118), (418, 248), (538, 172)],
]


def isle(o):
    nodes = regions[o]
    base, lit, sh, f, trees, skycols, peaks = lands[o]
    new()
    water(0, 360, "19466e", "297f9f")
    sea = a.im.copy()
    new()
    field(0, base, lit, sh, f)
    for _ in range(19):
        x = rng(44, 600)
        y = rng(65, 300)
        for i in range(10):
            u = x + rng(-25, 25)
            v = y + rng(-11, 11)
            rock(u, v, rng(5, 18), rng(9, 36), peaks if o != 2 else ROCK)
    for _ in range(130):
        x = rng(16, 625)
        y = rng(60, 311)
        for j in range(10):
            u = x + rng(-20, 20)
            v = y + rng(-12, 12)
            pine(u, v, rng(6, 21), trees[0], trees[3]) if o == 2 else tree(
                u, v, rng(2, 7), trees
            )
    for i, (x, y) in enumerate(nodes):
        if i == 6:
            castle(x, y, 1, [RED, BLUE, VIOLET, RED][o])
        elif i in (1, 4):
            house(x, y - 3, 24, 15, BLUE)
            house(x - 20, y - 2, 15, 11, RED)
        else:
            tower(x, y - 4, 18, 26, RED, 1, 0)
            tower(x + 14, y, 12, 18, RED, 0, 0)
    ground = a.im.copy()
    new()
    a.im.paste(sea)
    for i in range(3300):
        x = rng(0, 639)
        y = rng(0, 359)
        line(x, y, x + rng(1, 7), y, r.choice(["447d9a", "339db0", "20577e"]))
    for x, y in [(55, 101), (580, 281), (334, 56), (66, 281), (511, 312)]:
        for _ in range(9):
            rock(x + rng(-14, 12), y + rng(-6, 6), rng(3, 8), rng(3, 13), ROCK)
    for off, c in [
        (18, "267d99"),
        (11, "349fad"),
        (6, "6dcac5"),
        (3, "bdefd5"),
        (1, "edca85"),
        (-2, None),
    ]:
        mask = Image.new("L", (640, 360))
        p = ImageDraw.Draw(mask)
        for i, (x, y) in enumerate(
            nodes + [(150, 193), (398, 193), (283, 124), (480, 180), (299, 208)]
        ):
            if i == 6:
                y -= 21
            ps = []
            for j in range(90):
                b = j * m.pi / 45
                d = (
                    off
                    + 67
                    + 8 * m.sin(b * 5 + o + i)
                    + m.cos(11 * b + i * 6) * 5
                    + 2 * m.sin(22 * b)
                )
                ps.append(
                    (
                        int(x + d * m.cos(b) * 1.24),
                        int(y + d * m.sin(b) * (0.99 if i == 6 else 0.83)),
                    )
                )
            p.polygon(ps, 255)
        if off == 1:
            a.im.paste(col("734c43"), (0, 5, 640, 365), mask)
        a.im.paste(ground if c is None else col(c), (0, 0, 640, 360), mask)
    save("map" + str(o))


def battle(o):
    base, lit, sh, f, trees, skycols, peaks = lands[o]
    new()
    sky(skycols, 73, 404)
    ridge(99, 38, 6 + o, *peaks)
    ridge(123, 30, 17 + o, trees[0], trees[2], trees[1])
    field(135, base, lit, sh, f)
    for i in range(600):
        x = rng(0, 639)
        y = rng(124, 145)
        pine(x, y, rng(7, 35), trees[1], trees[2])
    if o == 1:
        for x in [26, 49, 64, 101, 557, 592, 622]:
            wall(x, 68 + rng(0, 13), 13, 63)
            rect(x - 2, 86, 17, 5, "e6a765")
    elif o == 3:
        castle(331, 136, 1, VIOLET)
    else:
        for x in [111, 475]:
            tower(x, 138, 18, 38, BLUE, 1)
    for i in range(250):
        x = rng(0, 639)
        y = rng(137, 154)
        tree(x, y, rng(3, 10), trees)
    for y in range(169, 280, 46):
        for j in range(280):
            x = rng(0, 639)
            v = y + rng(-10, 11)
            oval(x, v, rng(3, 11), rng(1, 3), mix(lit, sh, r.uniform(0.1, 0.7)))
    for i in range(150):
        x = rng(0, 639)
        y = rng(310, 385)
        tree(x, y, rng(6, 17), trees)
    for x in [0, 26, 586, 620]:
        pine(x, 169, rng(60, 121), trees[0], trees[1])
        pine(x, 310, rng(36, 90), trees[0], trees[1])
        tree(x, 307, 18, trees)
    save("battle" + str(o))


for o in range(4):
    r.seed(304 + o)
    isle(o)
    battle(o)
