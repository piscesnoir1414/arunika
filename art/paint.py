"""Original low-resolution scenery for Arunika. Run with Pillow and NumPy."""

from PIL import Image, ImageDraw
import math as m, random as r
import numpy as np
from pathlib import Path

OUT = Path(__file__).resolve().parents[1] / "assets"


def col(c):
    if isinstance(c, str):
        return tuple(bytes.fromhex(c))
    return c


def mix(c, d, t):
    return tuple(round(x + (y - x) * t) for x, y in zip(col(c), col(d)))


def new(w=640, h=360, bg=(0, 0, 0, 0)):
    global im, p
    im = Image.new("RGBA", (w, h), col(bg))
    p = ImageDraw.Draw(im)


def line(x, y, u, v, c, w=1):
    p.line((round(x), round(y), round(u), round(v)), col(c), w)


def dot(x, y, c):
    p.point((round(x), round(y)), col(c))


def rect(x, y, w, h, c):
    if w > 0 and h > 0:
        p.rectangle((int(x), int(y), int(x + w - 1), int(y + h - 1)), col(c))


def poly(c, *ps):
    p.polygon(ps, col(c))


def oval(x, y, w, h, c):
    p.ellipse((int(x - w), int(y - h), int(x + w), int(y + h)), col(c))


def path(c, w, ps):
    p.line(ps, col(c), w, joint="curve")
    for x, y in ps[1:-1]:
        oval(x, y, w // 2, w // 2, c)


def grad(ya, yb, c, d, w=640):
    for y in range(ya, yb):
        line(0, y, w, y, mix(c, d, (y - ya) / (yb - ya)))


def save(n):
    im.save(OUT / (n + ".png"), optimize=True)


def rng(a, b):
    return r.randint(a, b)


def noise(x, step, seed):
    g = np.random.default_rng(seed)
    return np.interp(
        x, np.arange(0, 700, step), g.uniform(-1, 1, len(np.arange(0, 700, step)))
    )


def skyline(base, amp, seed):
    x = np.arange(640)
    return (
        base
        + amp
        * sum(
            noise(x, n, seed + n) * a
            for n, a in [(65, 1), (21, 0.37), (9, 0.14), (3, 0.07), (1, 0.024)]
        )
    ).astype(int)


def ridge(base, amp, seed, top, bot, light, snow=None):
    h = skyline(base, amp, seed)
    for x, y in enumerate(h):
        slope = (h[min(x + 6, 639)] - h[max(x - 6, 0)]) / 10
        c = mix(top, light, max(0, min(1, -slope * 0.8)))
        line(x, y, x, base + amp * 2, c)
        if snow and y < base - amp * 0.35:
            line(x, y, x, y + rng(1, 4) + abs(int((base - y) * 0.13)), snow)
    for _ in range(340):
        x = r.randrange(640)
        y = h[x] + rng(1, 6)
        d = rng(1, max(2, int(amp)))
        c = r.choice([light, top, top, bot])
        u = x + rng(-3, 4) - int(d * 0.48)
        poly(c, x, y, x - 1, y + 5, u, y + d, x + 1, y + 1)
    for y in range(max(0, base - amp * 2), min(360, base + amp * 2)):
        alpha = min(0.98, max(0, (y - base + amp * 0.8) / (amp * 2.15)))
        for x in range(640):
            if y > h[x]:
                dot(x, y, mix(im.getpixel((x, y)), bot, alpha))


def cloud(x, y, w, h, c, shade):
    for i in range(16):
        u = x + rng(-w, w)
        t = int(h * max(0.1, 1 - abs(u - x) / w) ** 0.65 * r.uniform(0.3, 1))
        s = rng(3, 9)
        oval(u, y - t * 0.5, s + t, t * 0.67, c)
        oval(u + 3, y - t * 0.35, s + t, t * 0.55, shade)
    for i in range(6):
        u = x + rng(-w - 20, w)
        line(u, y + rng(0, 3), u + rng(9, 39), y + 1, shade)


def sky(colors, sy, sx=296, stage=0):
    a, b, c, d = colors
    grad(0, sy, a, b)
    grad(sy, sy + 95, b, d)
    for x in range(sx - 105, sx + 106):
        for y in range(max(0, sy - 105), sy + 95):
            s = m.hypot(x - sx, y - sy)
            if s < 105:
                dot(
                    x,
                    y,
                    mix(
                        im.getpixel((x, y)), c, min(0.96, ((105 - s) / 82) ** 1.8 * 0.9)
                    ),
                )
    oval(sx, sy, 27, 27, c)
    for _ in range(26):
        x = rng(0, 639)
        y = rng(6, sy + 25)
        t = y / (sy + 30)
        cloud(
            x,
            y,
            rng(13, 60),
            rng(3, 16),
            mix(c, b, 0.04 + t * 0.15),
            mix(b, d, 0.3 + t * 0.45),
        )
    for i in range(250):
        y = rng(3, sy + 14)
        x = rng(0, 639)
        line(x, y, x + rng(1, 35), y, mix(im.getpixel((x, y)), c, 0.22))


def pine(x, y, h, c, d=None):
    line(x, y, x, y - h, c, max(1, h // 19))
    for j in range(1, h - 1):
        w = int(j * 0.28 * r.uniform(0.47, 1.08))
        yy = y - h + j
        line(x - w, yy, x + w, yy, c)
        if d and r.random() < 0.62:
            line(x - w, yy, x - w // 2, yy, d)


def tree(x, y, s, pal=None):
    if pal is None:
        pal = r.choice(
            [
                ["154a42", "236f49", "439545", "81bb4c", "c8da68"],
                ["133e40", "19624d", "348453", "69a94b", "a4cd50"],
                ["1d5042", "37804b", "71a842", "acca52", "e9e37c"],
            ]
        )
    a, b, c, d, e = pal
    oval(x + 2, y, s * 0.9, s * 0.38, a)
    line(x, y - s, x, y, "583c31", max(1, int(s * 0.4)))
    line(x - 1, y - s, x - 1, y, "a7693d")
    y -= int(1.23 * s)
    for dx, dy, rad in [
        (0, 0, 1),
        (-0.55, 0, 0.7),
        (0.58, -0.1, 0.6),
        (0, -0.55, 0.75),
    ]:
        u = x + dx * s
        v = y + dy * s
        w = rad * s * 0.88
        oval(u, v, w, w, a)
        oval(u, v - 1, w - 1, w - 1, b)
        oval(u - 1, v - w * 0.3, w * 0.75, w * 0.6, c)
        for _ in range(int(w * 1.8)):
            z = r.uniform(-1, 1)
            f = r.uniform(-1, 0) * m.sqrt(1 - z * z)
            k = rng(1, max(1, int(w * 0.29)))
            oval(
                u + z * w,
                v + f * w,
                k,
                k * 0.74,
                r.choice([c, d, d, e])
                if f < -0.55 and z < 0.35
                else r.choice([b, c, c, d]),
            )


def rock(x, y, w, h, pal):
    a, b, c, d = pal
    poly(
        a,
        x - w,
        y,
        x - w * 0.7,
        y - h * 0.72,
        x,
        y - h,
        x + w * 0.72,
        y - h * 0.9,
        x + w,
        y - 1,
        x + w * 0.3,
        y + h * 0.18,
    )
    poly(
        b,
        x - w + 1,
        y - 1,
        x - w * 0.7,
        y - h * 0.72,
        x,
        y - h,
        x + w * 0.6,
        y - h * 0.85,
        x + w * 0.23,
        y - 1,
    )
    poly(
        c,
        x - w + 1,
        y - 1,
        x - w * 0.7,
        y - h * 0.72,
        x,
        y - h,
        x + w * 0.24,
        y - h * 0.7,
        x - w * 0.33,
        y - h * 0.48,
        x - w * 0.36,
        y - 2,
    )
    line(x - w * 0.71, y - h * 0.75, x, y - h, d)


ROCK = ["283a48", "495668", "778595", "bbc1bd"]


def cliff(points, bottom, pal, grass):
    a, b, c, d = pal
    for x in range(points[0][0], points[-1][0] + 1):
        y = int(np.interp(x, *zip(*points))) + rng(-1, 1)
        if (x - points[0][0]) % 9 == 0:
            shade = r.choice([b, b, c, a])
            length = rng(13, 94)
        line(x, y, x, bottom, a)
        line(x, y, x, min(bottom, y + length + rng(-7, 7)), shade)
        if x % 9 < 2:
            line(x, y, x, min(bottom, y + length // 2), c)
        line(x, y, x, y + rng(2, 9), b)
        line(x, y, x, y + rng(0, 4), grass)
    for x, y in points:
        for i in range(8):
            rock(x + rng(-14, 14), y + rng(5, 16), rng(3, 7), rng(4, 11), pal)


def falls(x, y, w, h):
    for i in range(w):
        line(x + i, y, x + i, y + h, r.choice(["3aaac1", "9eeae8", "56c8d4", "a5f0e4"]))
        line(x + i, y - 2, x + i, y + rng(0, h // 4), "dbfff4")
    for j in range(w):
        u = x + rng(-6, w + 5)
        v = y + h + rng(-2, 4)
        oval(u, v, rng(1, 7), rng(1, 3), r.choice(["9ce8e8", "edfff8"]))


INK = "252d46"
STONE = ["4b5262", "908b8d", "d6b895", "ffebbf"]
BLUE = ["102d4e", "16527a", "1c91aa", "56d4cf"]
RED = ["552a3d", "a83838", "e16537", "ffb952"]
VIOLET = ["3a2751", "68396f", "aa5892", "f499b0"]
GOLD = ["64393a", "ab6a39", "f5b942", "fff4a0"]
GREEN = ["183e43", "19756e", "3ca772", "a9da73"]


def flag(x, y, n=12, c=RED):
    line(x, y, x, y - n, INK)
    dot(x, y - n - 1, "ffdf65")
    poly(
        c[1],
        x + 1,
        y - n,
        x + n,
        y - n + 2,
        x + n - 4,
        y - n + 4,
        x + n - 1,
        y - n + 6,
        x + 1,
        y - n + 6,
    )
    line(x + 1, y - n, x + n - 2, y - n + 2, c[3])
    rect(x + 2, y - n + 1, 3, 4, c[2])


def wall(x, y, w, h, c=STONE):
    a, b, d, e = c
    rect(x, y, w, h, INK)
    rect(x + 1, y + 1, w - 2, h - 2, b)
    rect(x + 1, y + 1, int(w * 0.65), h - 2, d)
    line(x + 1, y + 1, x + 1, y + h - 2, e)
    line(x + int(w * 0.65), y + 1, x + int(w * 0.65), y + h - 1, a)
    for _ in range(w * h // 27):
        u = rng(2, w - 3)
        v = rng(2, h - 2)
        rect(x + u, y + v, 2, 1, b if u < w * 0.65 else a)
    rect(x, y + h - 4, w, 2, a)
    rect(x + 1, y + h - 4, w // 2, 1, e)
    rect(x + 1, y + 1, w - 2, 2, a)


def roof(x, y, w, h, c=BLUE, peak=0):
    a, b, d, e = c
    mid = x + w // 2
    left = mid - peak // 2
    right = left + peak
    poly(
        INK,
        x - 2,
        y,
        x,
        y - 2,
        left,
        y - h - 1,
        right,
        y - h - 1,
        x + w - 1,
        y - 2,
        x + w + 1,
        y,
        x + w,
        y + 1,
        x - 2,
        y + 1,
    )
    for k in range(h):
        t = (k / h) ** 1.33
        dx = int(t * (w - peak) * 0.5)
        v = y - h + 1 + k
        line(left - dx, v, right + dx, v, b if k % 4 else a)
        line(left - dx, v, right + int(dx * 0.33), v, d if k % 4 else b)
        if k % 4 != 0:
            dot(left - dx, v, e)
        if k % 4 == 2:
            for u in range(left - dx + 2, right + int(dx * 0.3), 5):
                dot(u, v, e)
    line(x - 2, y - 1, x + w + 1, y - 1, a)
    line(x - 1, y, x + w, y, e)
    line(x - 2, y - 2, x, y, GOLD[2])
    line(x + w - 1, y, x + w + 1, y - 2, GOLD[2])
    line(left, y - h, right, y - h, GOLD[2])


def window(x, y, w=3, h=5):
    rect(x - 1, y + 1, w + 2, h, STONE[1])
    rect(x, y, w, h, INK)
    rect(x + 1, y + 1, w - 2, h - 2, "f7ae49")
    dot(x + 1, y, "fff29c")
    rect(x - 1, y + h, w + 2, 1, "feebbe")


def gate(x, y, w, h):
    for d, c in [(2, STONE[3]), (1, INK), (0, "693939")]:
        oval(x, y - h + w // 2, w // 2 + d, w // 2 + d, c)
        rect(x - w // 2 - d, y - h + w // 2, w + 1 + 2 * d, h - w // 2, c)
    for i in range(-w // 2 + 2, w // 2, 3):
        line(x + i, y - h + 3, x + i, y - 1, "b56a39")
    line(x - w // 2, y - 4, x + w // 2, y - 4, INK)
    dot(x + 1, y - 5, "ffe780")


def tower(x, y, w, h, c=BLUE, f=1, top=None):
    u = x - w // 2
    v = y - h
    wall(u, v, w, h)
    rect(u - 1, v, w + 2, 6, INK)
    rect(u, v + 1, w, 4, STONE[1])
    rect(u, v + 1, w * 2 // 3, 3, STONE[3])
    rect(u, v + 5, w, 1, GOLD[1])
    for j in range(8, h - 4, 11):
        window(x - w // 6 - 1, v + j)
    if top == 0:
        for j in range(-1, w, 4):
            rect(u + j, v - 2, 3, 4, INK)
            rect(u + j, v - 2, 2, 3, STONE[3])
        if f:
            flag(x, v - 1, 12)
    else:
        top = top or int(w * 1.08)
        roof(u - 2, v, w + 3, top, c)
        rect(x - 1, v - top - 2, 3, 3, GOLD[2])
        dot(x - 1, v - top - 2, GOLD[3])
        if f:
            flag(x, v - top - 3, 11)


def castle(x, y, n=1, c=BLUE):
    for d in [-1, 1]:
        tower(x + d * 30, y - 14, 15, 29 + 5 * n, c, 0, 19)
    tower(x, y - 21, 23, 37 + n * 5, c, 1, 25 + n * 2)
    for d in [-1, 1]:
        tower(x + d * 15, y - 17, 12, 30 + n * 7, c, 0)
    wall(x - 31, y - 33, 62, 29)
    roof(x - 35, y - 32, 69, 19, c, 28)
    for i in [-26, -19, -12, -4, 3, 11, 18, 25]:
        window(x + i, y - 27, 4, 8)
    for d in [-1, 1]:
        tower(x + d * 39, y - 3, 18, 27 + 2 * n, c, 1, 20)
        tower(x + d * 23, y - 4, 13, 18, c, 0, 0)
    wall(x - 15, y - 28, 31, 28)
    roof(x - 18, y - 27, 35, 16, c, 1)
    gate(x, y, 13, 16)
    for d in [-1, 1]:
        u = x + d * 11
        rect(u - 2, y - 24, 5, 14, RED[1])
        rect(u - 1, y - 24, 2, 12, RED[2])
        poly(GOLD[2], u - 2, y - 20, u, y - 23, u + 2, y - 20, u, y - 17)
    oval(x, y - 22, 4, 4, INK)
    oval(x, y - 22, 3, 3, GOLD[2])
    dot(x, y - 22, GOLD[3])


def house(x, y, w, h, c=RED):
    u = x - w // 2
    wall(u, y - h, w, h)
    roof(u - 2, y - h, w + 4, int(w * 0.48), c, w // 3)
    for a in [u + 3, u + w - 7]:
        window(a, y - h + 4, 3, 5)
    gate(x, y, max(4, w // 5), int(h * 0.64))


def water(y1, y2, c, d):
    grad(y1, y2, c, d)
    for i in range(2200):
        y = rng(y1, y2 - 1)
        x = rng(0, 639)
        base = im.getpixel((x, y))
        line(
            x,
            y,
            x + rng(2, 18),
            y,
            mix(base, r.choice(["fbffeb", "146277"]), r.uniform(0.05, 0.42)),
        )


def title():
    new()
    sky(["1e5177", "ff9757", "fff9bc", "f87955"], 139, 372)
    ridge(172, 67, 2, "b76770", "ffb469", "f69b6c", "ffcf8a")
    ridge(193, 53, 25, "71466a", "df7764", "bb5960", "ffae68")
    ridge(213, 49, 92, "323761", "ac5b6c", "814867")
    water(229, 360, "f1a374", "294063")
    for i in range(360):
        y = rng(229, 340)
        x = 372 + rng(-1, 1) * rng(0, 13 + (y - 229) // 3)
        line(x, y, x + rng(1, 14), y, mix("fff597", "ee985b", min(1, (y - 220) / 120)))
    for x in range(380, 641, 20):
        y = 225 + rng(0, 9)
        pine(x, y, rng(6, 24), "5b4362")
        house(x, y, rng(12, 20), rng(8, 14), RED)
    cliff(
        [(402, 211), (455, 174), (516, 183), (561, 207), (640, 166)],
        253,
        ["1c2a4a", "35315a", "544067", "96596d"],
        "565955",
    )
    for x in range(392, 615, 12):
        pine(x, 216, rng(9, 36), "223152", "634362")
    for x in [418, 434, 538, 561]:
        tower(x, 199, 12, rng(27, 53), BLUE, 1)
    for x in [468, 501]:
        tower(x, 168, 21, rng(47, 68), BLUE, 1, 33)
    tower(485, 146, 23, 73, BLUE, 1, 40)
    castle(484, 189, 4)
    for x in range(438, 552, 23):
        tower(x, 205, 14, 22, BLUE, 0, 0)
    for x in range(414, 568, 3):
        tree(
            x,
            rng(208, 218),
            rng(3, 12),
            ["172440", "263354", "504267", "9b5167", "ff8652"],
        )
    falls(453, 216, 15, 42)
    falls(477, 215, 6, 45)
    for i in range(24):
        rock(
            rng(491, 636),
            rng(247, 266),
            rng(7, 17),
            rng(14, 31),
            ["1b2b43", "293754", "533e61", "965568"],
        )
    for x in range(640):
        y = int(254 - 33 * m.cos(x * 0.008) + 9 * m.cos(x * 0.024))
        if x < 265 or x > 531:
            if x > 531:
                y = 302 - int((x - 531) * 0.81)
            line(x, y, x, 360, "192941")
            pine(x, y, rng(4, 29), "192941", "373050")
    for x in list(range(-7, 73, 6)) + list(range(600, 655, 8)):
        pine(x, 322, rng(67, 175), "101d32", "19233a")
    cliff(
        [
            (0, 298),
            (115, 319),
            (218, 300),
            (301, 301),
            (355, 289),
            (395, 291),
            (382, 313),
            (418, 360),
        ],
        359,
        ["101725", "151d31", "20243a", "433151"],
        "684053",
    )
    for x in range(420, 656, 3):
        pine(x, 389, rng(12, 36) + int((x - 420) * 0.25), "101725")
    for x in range(381):
        y = int(314 + 12 * m.sin(x * 0.013) - x * 0.055)
        line(x, y, x, 360, "111729")
        line(x, y, x + rng(0, 3), y - rng(0, 6), "171e30")
        if r.random() < 0.33:
            dot(x, y - rng(0, 6), "aa5656")
    # Lone standard-bearer above the lake.
    for x in [349, 355]:
        line(x, 300, x + 1, 286, "121729", 3)
    poly("161a31", 342, 292, 347, 275, 356, 276, 361, 292)
    oval(352, 272, 4, 5, "161a31")
    line(356, 269, 356, 274, "ffcc67")
    line(342, 300, 361, 280, "0d1225", 2)
    poly(
        "962940",
        355,
        276,
        348,
        275,
        335,
        279,
        324,
        275,
        319,
        278,
        329,
        280,
        318,
        286,
        334,
        285,
        328,
        291,
        340,
        288,
        349,
        292,
    )
    line(324, 275, 337, 279, "eb6043")
    line(337, 279, 350, 275, "ff8b43")
    for x in [22, 34, 609, 632]:
        pine(x, 355, rng(82, 210), "0b1425")
    a = np.asarray(im).astype(float)
    xx = np.arange(640)
    k = 0.72 * np.exp(-(((xx - 163) / 168) ** 4))
    a[:, :, :3] = (
        a[:, :, :3] * (1 - k[None, :, None]) + np.array([7, 19, 37]) * k[None, :, None]
    )
    im.paste(Image.fromarray(a.astype("uint8")))
    save("sunset")


def field(y, base, lit, sh, flower):
    grad(y, 360, lit, base)
    for i in range(1800):
        x = rng(0, 639)
        v = rng(y, 359)
        c = mix(im.getpixel((x, v)), r.choice([sh, lit, base]), r.uniform(0.1, 0.6))
        oval(x, v, rng(2, 20), rng(1, 5), c)
    for i in range(4900):
        x = rng(0, 639)
        v = rng(y, 359)
        c = r.choice([base, lit, sh])
        line(x, v, x + rng(0, 3), v, c)
        if i % 5 == 0:
            line(x, v, x - 1, v - 2, sh)
            line(x, v, x + 1, v - 2, lit)
        if i % 13 == 0:
            dot(x, v - 2, flower)


def pathroad(ps, w=8):
    for sz, c in [(w + 5, "8e994d"), (w + 2, "cdad62"), (w, "edc97c")]:
        path(c, sz, ps)
    for (x, y), (u, v) in zip(ps, ps[1:]):
        for i in range(int(m.hypot(u - x, v - y))):
            t = r.random()
            a = x + (u - x) * t + rng(-3, 3)
            b = y + (v - y) * t + rng(-3, 3)
            line(a, b, a + rng(1, 3), b, r.choice(["fddf91", "cfa96b"]))


def river(ps, w):
    for sz, c in [
        (w + 12, "4f783e"),
        (w + 8, "c6b775"),
        (w + 4, "cdedd0"),
        (w, "5ed6ce"),
        (w - 6, "32bbcb"),
        (w - 15, "1e99bf"),
    ]:
        path(c, sz, ps)
    for (x, y), (u, v) in zip(ps, ps[1:]):
        for i in range(int(m.hypot(u - x, v - y)) * 2):
            t = r.random()
            a = x + (u - x) * t + rng(-9, 9)
            b = y + (v - y) * t + rng(-8, 8)
            line(a, b, a + rng(1, 6), b, r.choice(["46b9d2", "3aaacc", "a6f6df"]))


def bridge(x, y):
    for i in range(-23, 24):
        h = abs(i) // 6
        line(x + i, y + h - 6, x + i, y + h + 9, "633e30")
        line(
            x + i,
            y + h - 5,
            x + i,
            y + h + 6,
            ["e5b45e", "ca844c", "efc171", "935938"][i % 4],
        )
    for j in [-5, 8]:
        for i in range(-20, 21, 10):
            rect(x + i, y + j - 5, 3, 7, "794733")
            rect(x + i, y + j - 5, 3, 2, "ffd881")
        line(x - 21, y + j - 3, x + 21, y + j - 3, "a3653c")


def city():
    new()
    sky(["449fd2", "c0e2dd", "fff8cc", "85d6e9"], 54, 388)
    ridge(67, 36, 4, "548bb1", "a2d7dd", "79b7cc", "f8ffe8")
    ridge(85, 24, 3, "2b7985", "72b999", "499f98")
    field(94, "519c4a", "b2d662", "72b34b", "fff4ac")
    for i in range(500):
        x = rng(0, 640)
        y = rng(80, 109)
        pine(x, y, rng(6, 19), "296b58", "56a25f")
    river(
        [
            (401, 72),
            (414, 100),
            (395, 136),
            (391, 175),
            (360, 207),
            (386, 251),
            (422, 285),
            (426, 364),
        ],
        28,
    )
    river([(635, 124), (591, 156), (596, 210), (548, 230), (495, 265), (421, 286)], 22)
    for x, y in [
        (20, 143),
        (68, 116),
        (270, 111),
        (442, 97),
        (572, 104),
        (607, 161),
        (610, 292),
        (163, 288),
        (257, 338),
        (511, 309),
    ]:
        for i in range(14):
            tree(x + rng(-27, 27), y + rng(-6, 11), rng(4, 12))
    for i in range(140):
        x = r.choice([rng(0, 45), rng(603, 639)])
        y = rng(70, 360)
        tree(x, y, rng(7, 15))
    for x, y in [
        (160, 106),
        (127, 114),
        (452, 135),
        (478, 112),
        (264, 199),
        (297, 209),
        (331, 190),
        (479, 184),
        (100, 300),
        (188, 280),
        (210, 294),
        (493, 287),
        (529, 327),
        (252, 321),
    ]:
        house(x, y, rng(15, 25), rng(11, 18), r.choice([RED, RED, BLUE, GREEN]))
    for ps in [
        [(318, 144), (318, 166), (287, 184), (216, 185), (118, 198), (67, 247)],
        [(318, 168), (384, 161), (460, 152), (521, 151)],
        [(219, 127), (219, 222), (257, 251), (317, 263), (326, 310), (250, 364)],
        [(109, 160), (114, 220), (166, 237), (228, 239)],
        [(283, 185), (280, 228), (345, 228), (436, 229), (498, 210), (555, 253)],
        [(345, 228), (324, 282)],
        [(363, 316), (420, 312), (477, 310)],
        [(447, 147), (448, 223)],
        [(318, 278), (318, 328)],
    ]:
        pathroad(ps, 9)
    for x, y in [(392, 160), (373, 228), (426, 310)]:
        bridge(x, y)
    for i in range(100):
        x, y = r.choice(
            [
                (3, 293),
                (635, 107),
                (144, 240),
                (482, 202),
                (248, 267),
                (268, 143),
                (95, 322),
                (345, 89),
                (358, 340),
            ]
        )
        tree(x + rng(-13, 13), y + rng(-8, 8), rng(4, 9))
    for i in range(3):
        for j in range(2):
            x = 65 + i * 35 - j * 6
            y = 135 + j * 13
            for k in range(11):
                line(
                    x - k * 0.65,
                    y + k,
                    x + 32 - k * 0.65,
                    y + k,
                    ["b18235", "ffd34c", "ffe977"][k % 3],
                )
            for _ in range(22):
                dot(x + rng(0, 29), y + rng(0, 9), "fff6a6")
    for i in range(35):
        rock(rng(480, 569), rng(99, 144), rng(4, 16), rng(8, 25), ROCK)
    for x in range(0, 650, 12):
        tree(x, rng(356, 386), rng(10, 22))
    for x in list(range(0, 59, 6)) + list(range(591, 640, 7)):
        pine(x, 360, rng(33, 88), "143f41", "175249")
    save("valley")


def buildings():
    sheet = Image.new("RGBA", (128 * 5, 128 * 6))
    for stage in range(3):
        for bld in range(10):
            new(128, 128)
            x = 64
            y = 117
            oval(x + 3, y - 3, 54 if bld == 0 else 33, 10, (24, 58, 46, 133))
            if stage:
                for d in [-1, 1]:
                    u = x + 29 * d
                    line(u, y - 4, u, y - 27, INK, 2)
                    flag(u, y - 26, 10, BLUE if stage == 1 else GOLD)
                    if stage > 1:
                        tree(
                            u, y, 7, ["4f3a40", "b05332", "d78133", "f3b937", "ffed6a"]
                        )
            if bld == 0:
                castle(x, y, stage + 1)
            if bld == 1:
                house(x + 15, y - 4, 25, 17, RED)
                tower(x - 8, y, 22, 32, RED, 0, 16)
                gate(x - 9, y, 6, 10)
                for i in range(3):
                    oval(78 + 6 * i, 115, 4, 3, "be7139")
                    oval(77 + 6 * i, 113, 4, 2, "ffca53")
            if bld == 2:
                for i in range(6):
                    pine(x + rng(-25, 24), y - 3, rng(30, 60), "215043", "36844c")
                house(x, y - 8, 35, 19, GREEN)
                for i in range(3):
                    for j in range(3 - i):
                        a = x - 23 + i * 4 + j * 8
                        v = y - i * 6
                        rect(a, v - 3, 23, 7, "5c3834")
                        rect(a, v - 2, 20, 3, "99563a")
                        oval(a, v, 4, 4, INK)
                        oval(a, v, 3, 3, "ebb165")
                        dot(a, v, "863f30")
                line(74, 114, 85, 92, INK, 3)
                poly("d4e7e6", 78, 92, 85, 95, 90, 99, 94, 89)
            if bld == 3:
                for i in range(22):
                    rock(rng(43, 85), rng(102, 116), rng(5, 16), rng(6, 34), ROCK)
                gate(x, y, 17, 20)
                rect(x - 9, y - 13, 19, 13, INK)
                oval(x, y - 12, 8, 7, INK)
                line(45, 109, 45, 66, "663835", 4)
                line(42, 65, 78, 65, "563337", 4)
                line(44, 82, 63, 65, "91502e", 4)
                line(45, 64, 78, 64, "e59f4a")
                line(74, 66, 74, 78, INK)
                rect(70, 78, 10, 7, "a06039")
                rect(70, 78, 10, 2, "eeaf5e")
                rect(x - 14, y - 22, 29, 5, "8e4a2f")
                rect(x - 14, y - 22, 29, 1, "eaa054")
            if bld == 4:
                house(x, y - 8, 39, 23, RED)
                oval(x, 91, 6, 6, GOLD[0])
                oval(x, 91, 5, 5, GOLD[2])
                rect(x - 1, 87, 2, 8, GOLD[3])
                for u in (36, 69):
                    rect(u, 106, 24, 11, "704032")
                    rect(u + 1, 106, 22, 4, "fcbe54")
                    for j in range(5):
                        a = u + j * 5
                        line(a, 98, a, 111, INK)
                        rect(a, 96, 5, 7, ["ffdb90", "ba3543"][j % 2])
                        oval(a + 2, 103, 2, 2, ["ffebbc", "e45240"][j % 2])
            if bld == 5:
                house(x, y - 4, 40, 24, RED)
                for d in [-1, 1]:
                    tower(x + d * 21, y, 13, 22, RED, 1, 0)
                poly(INK, 54, 82, 74, 82, 72, 95, 64, 101, 56, 95)
                poly(GOLD[2], 55, 83, 73, 83, 71, 95, 64, 100, 57, 95)
                poly("bb3942", 57, 85, 71, 85, 69, 94, 64, 98, 59, 94)
                line(64, 86, 64, 95, "fff6cc", 2)
            if bld == 6:
                tower(x + 12, y - 2, 18, 40, VIOLET, 0, 25)
                tower(x - 17, y - 1, 13, 29, VIOLET, 0, 17)
                house(x, y, 36, 20, VIOLET)
                oval(x + 12, 60, 4, 4, "5b4198")
                oval(x + 11, 59, 3, 3, "ecb4ff")
                dot(x + 10, 58, "ffffff")
            if bld == 7:
                for j in range(4):
                    oval(x, y - j * 3, 39 - 3 * j, 10, INK)
                    oval(
                        x, y - j * 3 - 2, 39 - 3 * j, 10, GOLD[2] if j % 2 else "556676"
                    )
                oval(x, 106, 25, 7, "1d3045")
                oval(x, 105, 22, 6, "ca492e")
                oval(x, 105, 17, 5, "ffae32")
                for d in [-1, 1]:
                    u = x + d * 26
                    tower(u, 108, 11, 25, RED, 0, 0)
                    poly(
                        "fc6f33",
                        u - 4,
                        80,
                        u - 5,
                        73,
                        u - 1,
                        76,
                        u + 3,
                        65,
                        u + 5,
                        76,
                        u + 2,
                        80,
                    )
                    oval(u, 77, 2, 3, "fff088")
            if bld == 8:
                wall(x + 6, y - 52, 10, 45)
                rect(x + 4, y - 54, 14, 5, INK)
                house(x, y - 2, 36, 20, BLUE)
                gate(x, y, 15, 18)
                oval(x, y - 8, 5, 6, "ff4d2f")
                oval(x, y - 6, 4, 5, "ffc342")
                poly(INK, 70, 105, 95, 105, 91, 110, 84, 112, 87, 118, 76, 118, 78, 112)
                rect(70, 105, 24, 3, "738899")
                rect(70, 105, 24, 1, "dae4db")
            if bld == 9:
                house(x, y - 2, 38, 21, BLUE)
                tower(x - 18, y, 12, 25, BLUE, 0, 0)
                flag(x + 8, 82, 17, GREEN)
                for i in range(3):
                    rect(75 + (i % 2) * 10, 111 - (i // 2) * 10, 11, 10, INK)
                    rect(76 + (i % 2) * 10, 112 - (i // 2) * 10, 9, 8, "d09453")
                    line(
                        76 + (i % 2) * 10,
                        112 - (i // 2) * 10,
                        84 + (i % 2) * 10,
                        119 - (i // 2) * 10,
                        "784433",
                    )
            sheet.alpha_composite(im, ((bld % 5) * 128, (bld // 5 + stage * 2) * 128))
    sheet.save(OUT / "build.png")


if __name__ == "__main__":
    r.seed(19)
    title()
    city()
    buildings()
