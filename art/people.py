import paint as a
from paint import *

N = "13182c"
C = "fff8dd"
SILVER = ["303754", "607394", "aec7d2", "f4fffc"]
BLACK = ["14162c", "2b2642", "423859", "796177"]
WHITE = ["484969", "8e89ae", "d4cfdd", "fff8e6"]
FLAME = ["802733", "da3a27", "ff8723", "ffe762"]
MINT = ["0f4457", "118895", "2ecfc6", "abffdb"]
SKIN = ["844348", "c77a57", "f4ad73", "ffda90"]
TAN = ["54263a", "9d4338", "ce7554", "f19760"]
pal = [BLUE, GREEN, VIOLET, RED, MINT, GOLD, BLACK, FLAME, SILVER, VIOLET, RED, BLACK]
hairs = [BLACK, RED, WHITE, GOLD, BLACK, WHITE, WHITE, BLACK, BLUE, GREEN, RED, VIOLET]


def face(i):
    new(56, 56)
    c = pal[i]
    h = hairs[i]
    s = SKIN if i in [1, 2, 3, 5, 6, 8] else TAN
    grad(0, 56, c[0], c[2])
    for x in range(0, 55, 5):
        line(x, 0, x + 32, 55, mix(c[0], c[2], 0.4))
    for _ in range(40):
        dot(rng(0, 55), rng(0, 55), c[3])
    long = i in [1, 2, 4, 6, 8]
    if long:
        oval(27, 30, 20, 24, N)
        oval(27, 29, 19, 22, h[0])
        oval(29, 29, 16, 20, h[1])
    poly(N, 0, 56, 5, 46, 20, 39, 36, 39, 52, 46, 55, 55)
    poly(c[1], 1, 56, 6, 47, 26, 40, 36, 40, 52, 47, 54, 55)
    poly(c[2], 4, 55, 9, 47, 23, 42, 40, 44, 48, 55)
    for d in [-1, 1]:
        x = 28 + 17 * d
        oval(x, 53, 10, 8, N)
        oval(x, 54, 10, 8, c[0])
        oval(x - 1, 52, 8, 5, c[2])
        line(x - 8, 50, x, 45, GOLD[3], 2)
        line(x, 45, x + 8, 48, GOLD[2], 2)
    poly(N, 13, 39, 27, 42, 44, 38, 39, 48, 31, 55, 21, 52)
    poly(c[2], 14, 40, 26, 44, 43, 39, 38, 48, 31, 54, 22, 51)
    line(16, 42, 29, 51, GOLD[2], 2)
    line(30, 52, 42, 42, GOLD[3], 2)
    oval(30, 51, 3, 3, GOLD[1])
    oval(30, 50, 2, 2, c[3])
    dot(30, 49, C)
    oval(28, 23, 17, 21, N)
    oval(28, 24, 16, 19, h[1])
    oval(13, 30, 4, 5, N)
    oval(13, 30, 3, 4, s[2])
    dot(12, 30, s[0])
    poly(N, 14, 15, 42, 15, 44, 32, 40, 40, 32, 45, 25, 43, 15, 36)
    poly(s[1], 15, 16, 41, 16, 43, 32, 39, 39, 32, 44, 26, 42, 16, 36)
    poly(s[2], 20, 18, 40, 16, 43, 31, 39, 39, 32, 43, 25, 40, 21, 35)
    poly(s[3], 34, 18, 41, 20, 42, 32, 37, 38, 33, 36)
    for j in [22, 36]:
        rect(j, 27, 6, 5, C)
        rect(j + 2, 27, 4, 5, N)
        rect(j + 3, 30, 2, 2, c[2])
        dot(j + 2, 28, C)
        line(j - 1, 27, j + 5, 27, N, 2)
        line(j, 24 if j == 22 else 25, j + 5, 25 if j == 22 else 23, h[0], 2)
        line(j, 34, j + 2, 34, s[1])
    line(30, 38, 35, 38, s[0])
    dot(34, 37, s[0])
    dot(33, 34, s[0])
    line(33, 31, 34, 33, s[3])
    dot(13, 35, "ffdb7a")
    poly(
        N,
        9,
        30,
        8,
        16,
        13,
        9,
        10,
        7,
        23,
        6,
        31,
        1,
        40,
        7,
        47,
        8,
        44,
        11,
        48,
        21,
        44,
        27,
        38,
        18,
        28,
        25,
        29,
        21,
        18,
        29,
        17,
        37,
        13,
        26,
    )
    poly(
        h[1],
        10,
        27,
        9,
        16,
        15,
        9,
        13,
        8,
        24,
        7,
        31,
        2,
        39,
        8,
        45,
        9,
        42,
        11,
        46,
        20,
        44,
        24,
        38,
        16,
        30,
        23,
        31,
        18,
        17,
        27,
        16,
        33,
        13,
        23,
    )
    for j in range(4):
        x = 11 + j * 7
        y = [21, 23, 19, 16][j]
        poly(h[2], x, y, x + 3, y - 10, x + 11, y - 14, x + 7, y - 7)
        line(x + 3, y - 8, x + 7, y - 10, h[3])
    if i in [0, 3, 7, 9, 10, 11]:
        z = SILVER if i in [0, 3] else c
        poly(
            N,
            6,
            27,
            9,
            12,
            19,
            4,
            31,
            3,
            42,
            8,
            47,
            20,
            35,
            24,
            31,
            22,
            17,
            25,
            16,
            38,
            10,
            35,
        )
        poly(
            z[1],
            7,
            27,
            10,
            12,
            19,
            5,
            31,
            4,
            41,
            9,
            46,
            19,
            35,
            23,
            31,
            21,
            16,
            24,
            15,
            36,
            11,
            34,
        )
        poly(z[2], 12, 17, 14, 10, 22, 6, 32, 6, 40, 11, 44, 18, 32, 15)
        line(19, 9, 29, 6, z[3], 2)
        line(12, 21, 30, 17, GOLD[2], 2)
        line(30, 17, 45, 19, GOLD[3], 2)
        poly(GOLD[2], 26, 4, 36, 2, 32, 13, 35, 21, 31, 25, 27, 18, 29, 11)
        oval(31, 16, 2, 4, c[0])
        oval(31, 15, 1, 3, c[3])
        if i in [0, 9, 11]:
            for x, d in [(13, -1), (41, 1)]:
                poly(GOLD[0], x, 25, x + 10 * d, 14, x + 12 * d, 2, x, 14)
                poly(GOLD[2], x, 23, x + 9 * d, 13, x + 11 * d, 5, x, 16)
                line(x + 2 * d, 17, x + 8 * d, 11, GOLD[3], 2)
        else:
            poly(RED[2], 13, 10, 4, 5, 17, 1, 30, 1, 27, 6, 20, 5)
    elif i in [2, 6, 8]:
        poly(GOLD[0], 11, 12, 24, 17, 31, 6, 37, 15, 45, 8, 41, 19, 30, 23, 15, 21)
        poly(GOLD[2], 12, 13, 24, 18, 31, 8, 37, 16, 44, 10, 40, 18, 30, 22, 15, 20)
        line(16, 20, 30, 21, GOLD[3])
        oval(31, 17, 3, 4, c[0])
        oval(31, 17, 2, 3, c[2])
        dot(30, 16, C)
    elif i == 1:
        poly(
            GREEN[0],
            12,
            45,
            5,
            38,
            6,
            17,
            17,
            3,
            29,
            1,
            45,
            9,
            48,
            21,
            40,
            12,
            27,
            9,
            17,
            15,
            12,
            29,
        )
        line(13, 12, 27, 4, GREEN[2], 3)
        line(27, 4, 42, 10, GREEN[3])
        line(5, 27, 10, 17, GREEN[1], 2)
    else:
        line(12, 19, 43, 16, RED[1], 4)
        line(12, 17, 42, 14, RED[3])
    if i in [4, 5, 7]:
        poly(h[1], 18, 34, 26, 39, 29, 36, 36, 36, 41, 33, 39, 43, 32, 49, 24, 45)
        line(30, 40, 36, 39, h[0])
        line(26, 43, 31, 46, h[2])
    if i >= 9:
        poly(N, 16, 26, 44, 24, 43, 36, 32, 46, 20, 39)
        poly(c[1], 17, 31, 32, 34, 43, 30, 41, 38, 32, 45, 21, 39)
        line(21, 27, 29, 29, "ff4e34", 2)
        line(36, 29, 42, 26, "ff6332", 2)
        line(32, 35, 32, 43, c[3])
    if i in [1, 2, 5, 6, 8]:
        line(12, 34, 12, 39, GOLD[2])
        oval(12, 40, 1, 2, GOLD[3])


def knight(i, enemy, pose):
    new(36, 34)
    c = RED if enemy else BLUE
    z = BLACK if enemy else SILVER
    if i == 2:
        h = BLACK if enemy else GOLD
        poly(
            N,
            1,
            26,
            5,
            18,
            18,
            19,
            25,
            11,
            32,
            16,
            32,
            21,
            26,
            20,
            23,
            29,
            5,
            28,
            4,
            23,
        )
        poly(
            h[1],
            2,
            24,
            6,
            19,
            17,
            20,
            25,
            12,
            31,
            16,
            31,
            20,
            26,
            19,
            22,
            28,
            6,
            27,
            5,
            21,
        )
        line(25, 14, 30, 17, h[3])
        dot(27, 16, N)
        for j in [6, 9, 18, 22]:
            line(j, 26, j + (pose * 3 - 2) * (1 if j % 2 else -1), 32, N, 2)
    else:
        for j in [11, 17]:
            rect(j + pose * (2 if j == 17 else -2), 26, 4, 6, N)
            rect(j + pose * (2 if j == 17 else -2), 26, 3, 4, z[1])
    dy = 0 if i == 2 else 4
    poly(c[0], 4, 13 + dy, 14, 12 + dy, 15, 23 + dy, 1, 25 + dy, 5, 19 + dy, 1, 20 + dy)
    poly(c[2], 6, 14 + dy, 13, 13 + dy, 8, 21 + dy, 2, 23 + dy)
    rect(9, 12 + dy, 13, 12, N)
    rect(10, 13 + dy, 11, 9, c[1])
    rect(14, 14 + dy, 5, 6, c[2])
    rect(11, 20 + dy, 10, 2, GOLD[2])
    oval(15, 9 + dy, 7, 7, N)
    oval(15, 9 + dy, 6, 6, z[1] if i != 1 else c[1])
    rect(13, 9 + dy, 9, 5, N)
    rect(16, 10 + dy, 3, 2, "ff7036" if enemy else "fff4a3")
    rect(10, 6 + dy, 11, 3, c[2] if i == 1 else z[2])
    rect(12, 5 + dy, 6, 1, z[3])
    rect(18, 8 + dy, 2, 5, GOLD[2])
    rect(16, 14 + dy, 6, 1, z[2])
    if i != 1:
        line(7, 4 + dy, 12, 1 + dy, c[2], 2)
        line(12, 1 + dy, 16, 3 + dy, c[1], 2)
    if i == 1:
        u = 25 + pose
        line(u - 3, 8 + dy, u + 2, 16 + dy, GOLD[1], 2)
        line(u + 2, 16 + dy, u - 3, 24 + dy, GOLD[1], 2)
        line(u - 3, 8 + dy, u - 4 - pose * 6, 16 + dy, C)
        line(u - 4 - pose * 6, 16 + dy, u - 3, 24 + dy, C)
        line(14, 16 + dy, 30, 16 + dy, N)
        dot(31, 16 + dy, C)
    elif i == 0:
        line(21, 20 + dy, 33 if pose else 27, 15 + dy if pose else 3 + dy, N, 4)
        line(21, 20 + dy, 33 if pose else 27, 15 + dy if pose else 3 + dy, "d4edf8", 2)
        oval(15, 19 + dy, 6, 6, N)
        oval(15, 19 + dy, 5, 5, GOLD[2])
        oval(15, 19 + dy, 4, 4, c[1])
        rect(14, 16 + dy, 2, 6, c[3])
    else:
        line(14, 18, 32, 15 if pose else 1, "8d4a39", 2)
        oval(32, 15 if pose else 2, 2, 2, C)


def dragon(c, pose):
    new(88, 64)
    b = GOLD
    for d in [1, -1]:
        x = 44
        h = pose * 12

        def wing(color, *data):
            poly(color, *[v if j % 2 else x + v * d for j, v in enumerate(data)])

        wing(
            N,
            1,
            33,
            11,
            10 + h,
            33,
            2 + h,
            42,
            5 + h,
            36,
            10 + h,
            42,
            29 + h,
            32,
            26 + h,
            26,
            36 + h,
            16,
            32 + h,
            8,
            41,
            0,
            41,
        )
        wing(
            c[0],
            2,
            33,
            12,
            11 + h,
            33,
            3 + h,
            38,
            5 + h,
            34,
            9 + h,
            40,
            27 + h,
            32,
            24 + h,
            26,
            34 + h,
            17,
            31 + h,
            7,
            40,
        )
        wing(
            c[2],
            5,
            32,
            14,
            11 + h,
            34,
            4 + h,
            30,
            8 + h,
            37,
            24 + h,
            24,
            14 + h,
            25,
            31 + h,
            15,
            21 + h,
            11,
            33 + h,
        )
        line(x + d * 4, 32, x + d * 14, 12 + h, c[3], 2)
        line(x + d * 14, 12 + h, x + d * 31, 5 + h, c[3], 2)
    for j in range(38):
        x = 23 + j
        y = 45 + int(m.sin(j * 0.18) * 8) + pose * 2
        oval(x, y, j * 0.12 + 1, j * 0.12 + 1, c[0])
        oval(x, y - 1, j * 0.1, j * 0.1, c[2])
    for j in [-1, 1]:
        x = 44 + j * 9
        oval(x, 47, 5, 4, N)
        oval(x, 46, 4, 3, c[1])
        rect(x - 2, 49, 2, 3, b[3])
        rect(x + 1, 49, 2, 2, b[3])
    oval(44, 36, 12, 16, N)
    oval(44, 36, 11, 15, c[1])
    oval(44, 39, 7, 11, b[2])
    for y in [37, 41, 45]:
        line(39, y, 49, y, b[1])
        line(40, y + 1, 48, y + 1, b[3])
    for d in [-1, 1]:
        x = 44 + d * 11
        line(x, 24, x + d * 7, 9, N, 6)
        line(x, 24, x + d * 7, 9, b[2], 4)
        line(x + 2, 22, x + d * 7 + 1, 8, b[3])
        line(x, 26, x + d * 9, 21, c[0], 5)
    oval(44, 24, 14, 12, N)
    oval(44, 23, 13, 11, c[1])
    oval(44, 19, 10, 7, c[2])
    poly(b[2], 39, 13, 44, 5, 49, 13, 44, 22)
    line(44, 10, 44, 17, b[3], 2)
    for x, d in [(33, 1), (55, -1)]:
        line(x, 21, x + d * 8, 25, N, 5)
        line(x + d, 22, x + d * 6, 24, "ffde52", 2)
        dot(x + d * 4, 23, C)
    oval(44, 30, 8, 5, c[0])
    oval(44, 29, 8, 4, c[2])
    rect(40, 28, 2, 2, N)
    rect(46, 28, 2, 2, N)
    dot(39, 33, C)
    dot(49, 33, C)


def crest():
    new(64, 64)
    oval(32, 32, 30, 30, N)
    oval(32, 32, 28, 28, GOLD[2])
    oval(32, 32, 26, 26, BLUE[0])
    oval(32, 32, 23, 23, BLUE[1])
    for j in range(16):
        t = j * m.pi / 8
        x = 32 + m.cos(t) * 23
        y = 32 + m.sin(t) * 23
        line(32, 32, x, y, GOLD[1], 2)
    oval(32, 32, 15, 15, "ed6d34")
    oval(32, 32, 12, 12, GOLD[2])
    for d in [1, -1]:
        for j in range(3):
            x = 32 + d * (28 - j * 4)
            y = 19 + j * 9
            poly(
                GOLD[3],
                x,
                y,
                x - 6 * d,
                y + 13,
                32 + 6 * d,
                45 + j * 4,
                32 + d * 6,
                37 + j * 4,
            )
    poly(N, 32, 9, 41, 33, 32, 56, 23, 33)
    poly(GOLD[2], 32, 13, 39, 33, 32, 52, 25, 33)
    poly(C, 32, 13, 32, 51, 25, 33)
    poly(RED[2], 32, 23, 36, 33, 32, 41, 28, 33)
    a.im.resize((256, 256), Image.Resampling.NEAREST).save(
        OUT / "arunika.ico",
        sizes=[(16, 16), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)],
    )
    save("crest")


def icons(i):
    new(24, 24)
    g = GOLD
    w = SILVER

    def sword(reverse=False):
        t = lambda x: 23 - x if reverse else x
        line(t(3), 21, t(20), 4, N, 5)
        line(t(3), 21, t(16), 8, "a45135", 3)
        line(t(8), 16, t(20), 4, w[2], 3)
        line(t(8), 15, t(20), 3, C)
        line(t(4), 13, t(11), 20, N, 4)
        line(t(4), 13, t(11), 20, g[2], 2)
        dot(t(3), 21, g[3])

    if i == 0:
        for x, y in [(8, 8), (14, 4), (19, 10)]:
            line(9, 22, x, y, g[0], 3)
            line(9, 22, x, y, g[2])
            for j in range(3):
                oval(x - j - 2, y + 4 * j, 2, 2, g[2])
                oval(x - j + 1, y + 4 * j - 2, 2, 2, g[3])
                dot(x - j - 1, y + 4 * j + 2, g[1])
    elif i == 1:
        for x, y in [(5, 15), (9, 19), (6, 10)]:
            line(x, y, x + 11, y - 6, N, 8)
            line(x, y, x + 11, y - 6, "a65734", 6)
            line(x, y - 2, x + 11, y - 8, "dc8642")
            oval(x, y, 4, 4, g[0])
            oval(x, y, 3, 3, "ffce80")
            oval(x, y, 1, 1, g[1])
    elif i == 2:
        rock(10, 17, 9, 13, w)
        rock(16, 20, 7, 9, w)
    elif i == 3:
        for x, y in [(9, 14), (16, 10)]:
            oval(x, y, 7, 8, g[0])
            oval(x, y - 1, 6, 7, g[2])
            oval(x, y - 1, 5, 6, g[3])
            oval(x, y - 1, 4, 5, "ef9929")
            poly("ffef78", x, y - 5, x + 2, y - 1, x, y + 3, x - 2, y - 1)
    elif i in [4, 26, 27]:
        z = [VIOLET, FLAME, MINT][[4, 26, 27].index(i)]
        poly(z[0], 3, 15, 7, 6, 10, 9, 14, 0, 21, 14, 18, 20, 10, 23)
        poly(z[2], 5, 15, 8, 9, 10, 12, 14, 2, 19, 14, 17, 19, 10, 21)
        poly(z[3], 8, 17, 13, 9, 16, 15, 12, 21)
    elif i in [5, 16]:
        poly(N, 1, 5, 12, 2, 22, 5, 22, 20, 13, 23, 1, 19)
        poly("fff3c5", 2, 5, 12, 3, 21, 5, 21, 19, 13, 21, 2, 18)
        poly(RED[1] if i == 5 else BLUE[2], 2, 5, 11, 3, 20, 5, 20, 16, 11, 19, 2, 16)
        rect(4, 5, 2, 11, g[2])
        poly(g[3], 13, 6, 16, 11, 12, 16, 9, 11)
    elif i == 6:
        for dx, dy in [(2, 1), (-2, 7)]:
            poly(
                w[0], 4 + dx, 6 + dy, 15 + dx, 3 + dy, 20 + dx, 11 + dy, 6 + dx, 15 + dy
            )
            poly(
                w[2], 4 + dx, 6 + dy, 15 + dx, 3 + dy, 18 + dx, 7 + dy, 7 + dx, 10 + dy
            )
            line(5 + dx, 6 + dy, 14 + dx, 4 + dy, C)
    elif i == 7:
        poly(
            w[2], 6, 5, 18, 5, 16, 9, 13, 12, 17, 16, 18, 20, 6, 20, 7, 16, 11, 12, 7, 9
        )
        rect(5, 3, 15, 3, g[2])
        rect(5, 19, 15, 3, g[2])
        poly(g[3], 8, 18, 12, 13, 16, 18)
        poly(g[2], 8, 8, 16, 8, 12, 12)
    elif i == 8:
        tower(12, 18, 9, 10, BLUE, 0, 6)
        tower(5, 21, 7, 8, RED, 0, 0)
        tower(19, 21, 7, 8, RED, 0, 0)
        gate(12, 21, 5, 6)
    elif i == 9:
        poly(g[2], 1, 6, 8, 2, 15, 5, 21, 2, 23, 17, 16, 21, 9, 19, 2, 22)
        poly("ffecae", 3, 7, 8, 3, 15, 6, 20, 4, 21, 16, 16, 19, 9, 17, 4, 20)
        line(9, 5, 10, 17, g[1])
        line(15, 6, 16, 18, g[1])
        line(6, 15, 17, 8, "4f9c81", 2)
        line(12, 9, 18, 14, "ad3135", 2)
        line(12, 14, 18, 9, "ad3135", 2)
    elif i == 10:
        oval(10, 9, 8, 7, RED[1])
        oval(11, 10, 6, 6, RED[2])
        oval(13, 13, 8, 7, w[2])
        rect(6, 12, 14, 10, w[1])
        rect(11, 13, 10, 3, N)
        rect(14, 16, 5, 6, N)
        rect(6, 11, 16, 2, g[2])
        rect(15, 12, 2, 6, g[3])
        rect(7, 15, 2, 5, w[3])
        line(10, 9, 16, 8, C)
    elif i == 11:
        sword(True)
        sword()
    elif i == 12:
        dragon(RED, 0)
        pic = a.im.crop((20, 4, 68, 52)).resize((24, 24), 0)
        new(24, 24)
        a.im.paste(pic)
    elif i == 13:
        rect(5, 5, 13, 15, "ffe5a0")
        rect(4, 3, 16, 4, g[1])
        rect(3, 17, 16, 4, g[1])
        rect(5, 3, 14, 2, g[3])
        rect(4, 17, 13, 2, g[3])
        for j in range(3):
            line(7, 8 + j * 3, 14, 8 + j * 3, g[1])
        oval(17, 15, 4, 4, RED[1])
        oval(17, 14, 3, 3, RED[2])
        dot(17, 14, g[3])
    elif i == 14:
        rect(2, 5, 20, 16, g[0])
        rect(3, 6, 18, 13, "a7482b")
        rect(3, 6, 18, 4, "e97937")
        rect(3, 11, 18, 2, g[2])
        rect(4, 6, 2, 13, g[2])
        rect(18, 6, 2, 13, g[2])
        rect(10, 10, 5, 6, g[3])
        dot(12, 13, N)
    elif i == 20:
        poly(
            "ab492a",
            12,
            0,
            15,
            7,
            23,
            8,
            18,
            15,
            19,
            23,
            12,
            19,
            4,
            23,
            6,
            15,
            0,
            8,
            8,
            7,
        )
        poly(
            "ffb428",
            12,
            1,
            15,
            8,
            22,
            9,
            17,
            14,
            18,
            21,
            12,
            17,
            6,
            21,
            7,
            14,
            2,
            9,
            9,
            8,
        )
        poly("ffef80", 12, 1, 12, 12, 6, 20, 7, 14, 2, 9, 9, 8)
        line(12, 12, 21, 9, g[3])
        line(8, 9, 10, 8, C)
    elif i in [15, 23]:
        for j in range(8):
            t = j * m.pi / 4
            line(
                12, 12, 12 + 9 * m.sin(t), 12 + 9 * m.cos(t), g[2], 4 if i == 15 else 2
            )
        oval(12, 12, 8, 8, g[3])
        oval(12, 12, 7, 7, g[2])
        oval(12, 12, 4, 4, N if i == 15 else g[3])
    elif i == 17:
        poly(g[2], 2, 4, 12, 1, 22, 4, 20, 16, 12, 22, 4, 16)
        poly(BLUE[1], 4, 5, 12, 3, 20, 5, 18, 15, 12, 20, 6, 15)
        poly(BLUE[3], 5, 6, 12, 4, 12, 19, 7, 15)
    elif i == 18:
        line(3, 3, 21, 21, C)
        line(3, 3, 3, 12, g[2], 3)
        line(3, 12, 11, 20, g[2], 3)
        line(11, 20, 21, 21, g[2], 3)
        line(5, 18, 20, 3, RED[2], 2)
        poly(C, 13, 4, 21, 2, 19, 10)
    elif i == 19:
        poly(w[1], 2, 21, 5, 11, 9, 4, 8, 1, 17, 4, 22, 12, 17, 16, 13, 12, 17, 22)
        poly(w[3], 6, 21, 7, 12, 12, 6, 16, 5, 21, 12, 17, 14, 12, 10, 14, 20)
        dot(15, 8, N)
        line(9, 5, 7, 15, g[2], 2)
    elif i == 21:
        oval(12, 9, 10, 5, g[2])
        oval(12, 9, 9, 3, N)
        oval(12, 9, 6, 6, g[2])
        rect(5, 3, 14, 5, g[2])
        rect(11, 14, 3, 5, g[2])
        rect(6, 18, 12, 3, g[1])
        line(6, 4, 18, 4, C)
        line(8, 5, 9, 11, g[3], 2)
    elif i == 22:
        oval(12, 9, 6, 7, w[2])
        oval(12, 9, 3, 5, N)
        rect(4, 10, 17, 11, g[2])
        rect(4, 10, 17, 2, g[3])
        rect(11, 14, 3, 4, N)
    elif i == 24:
        poly(g[2], 11, 2, 19, 2, 13, 10, 21, 9, 7, 23, 10, 14, 3, 15)
        line(12, 3, 6, 13, g[3], 2)
    elif i == 25:
        flag(4, 21, 18)
    elif i == 28:
        line(3, 21, 16, 7, g[1], 4)
        line(9, 3, 21, 15, w[1], 7)
        line(9, 1, 21, 13, w[3], 2)
    elif i == 29:
        oval(8, 9, 6, 6, RED[2])
        oval(16, 9, 6, 6, RED[2])
        poly(RED[2], 2, 10, 22, 10, 12, 21)
        rect(6, 6, 4, 2, C)
    elif i == 30:
        poly(GREEN[3], 1, 13, 12, 2, 23, 13, 16, 13, 16, 22, 8, 22, 8, 13)
    elif i == 31:
        sword()


def sheet(n, w, h, cols, rows, fn):
    pic = Image.new("RGBA", (w * cols, h * rows))
    for i in range(cols * rows):
        fn(i)
        pic.paste(a.im, (i % cols * w, i // cols * h))
    pic.save(OUT / (n + ".png"))


r.seed(230)
crest()
sheet("heroes", 56, 56, 3, 4, face)
sheet("soldiers", 36, 34, 3, 4, lambda i: knight(i % 3, i // 3 % 2, i // 6))
sheet("dragons", 88, 64, 3, 2, lambda i: dragon([RED, BLUE, GREEN][i % 3], i // 3))
sheet("icons", 24, 24, 8, 4, icons)
