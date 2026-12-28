"""Two original looping arrangements and short, synthesized interface sounds."""

import numpy as np, soundfile as sf
from pathlib import Path

out = Path(__file__).resolve().parents[1] / "assets"
sr = 44100
rng = np.random.default_rng(911)


def start(length):
    global buf
    buf = np.zeros((int(length * sr), 2))


def note(at, dur, n, vol, inst="pluck", pan=0.0):
    t = np.arange(int(dur * sr)) / sr
    f = 440 * 2 ** ((n - 69) / 12)
    x = t * 2 * np.pi * f
    if inst == "pluck":
        s = (
            np.sin(x)
            + 0.44 * np.sin(2.002 * x) * np.exp(-t * 5)
            + 0.18 * np.sin(3.01 * x)
            + 0.13 * np.sin(5 * x) * np.exp(-t * 10)
        ) * np.exp(-3.1 * t / dur)
    if inst == "wind":
        s = (
            (
                np.sin(x + 0.33 * np.sin(31 * t))
                + 0.1 * np.sin(x * 2)
                + 0.06 * np.sin(3 * x)
            )
            * np.minimum(1, t * 6)
            * (1 - t / dur) ** 0.55
        )
    if inst == "strings":
        s = (
            sum(np.sin(k * x * 0.998) + np.sin(k * x * 1.002) for k in (1, 2, 3, 4))
            * 0.16
            * np.sin(t / dur * np.pi) ** 0.85
        )
    if inst == "drum":
        s = (
            np.sin(x * (1 + 0.7 * np.exp(-t * 28)))
            + 0.26 * rng.normal(size=len(x)) * np.exp(-t * 34)
        ) * np.exp(-t * 9)
    if inst == "metal":
        s = (
            sum(np.sin(x * k) for k in [1, 1.71, 2.92, 4.31])
            * 0.4
            * np.exp(-7 * t / dur)
        )
    i = int(at * sr)
    s *= vol * np.minimum(1, t * 180) * np.minimum(1, (dur - t) * 18)
    for j in range(2):
        u = s * (1 + pan * (2 * j - 1))
        k = min(len(t), len(buf) - i)
        buf[i : i + k, j] += u[:k]
        buf[: len(t) - k, j] += u[k:]


def save(name, delay):
    m = buf.copy()
    for i in range(1, 6):
        m += np.roll(buf[:, :: (-1) ** i], int(sr * i * delay), axis=0) * 0.31**i
    m = m / np.max(abs(m)) * 0.83
    with sf.SoundFile(out / (name + ".ogg"), "w", sr, 2, subtype="VORBIS") as file:
        for j in range(0, len(m), 4096):
            file.write(m[j : j + 4096])


def track(fight):
    beat = 0.42 if fight else 0.74
    start(beat * 4 * 16)
    harmony = [
        [50, 53, 57, 64],
        [46, 53, 57, 62],
        [48, 55, 60, 64],
        [43, 50, 58, 62],
        [46, 53, 60, 65],
        [48, 55, 60, 64],
        [45, 52, 57, 61],
        [45, 52, 55, 61],
    ]
    melody = [
        [69, 76, 77],
        [74, 72, 69],
        [67, 64, 72],
        [70, 69, 65],
        [65, 69, 72],
        [76, 79, 74],
        [73, 69, 67],
        [64, 65, 61],
    ]
    for b in range(16):
        a = harmony[b % 8]
        base = 4 * b * beat
        for j, n in enumerate(a):
            note(
                base,
                beat * 4.4,
                n - (12 if j == 0 else 0),
                0.23,
                "strings",
                -0.45 + j * 0.27,
            )
        for j, q in enumerate(
            [0, 2, 1, 3, 2, 1, 3, 2] if b % 2 == 0 else [0, 1, 2, 3, 1, 2, 0, 1]
        ):
            if fight or j != 6:
                note(
                    base + j * 0.5 * beat,
                    beat * 2,
                    a[q] + (12 if j % 3 else 0),
                    0.24 if j == 0 else 0.125,
                    "pluck",
                    (-1) ** j * 0.44,
                )
        for j, n in enumerate(melody[b % 8]):
            if b % 4 == 3 and j == 2:
                continue
            note(
                base + [0, 1.5, 2.5][j] * beat,
                beat * [1.65, 1.2, 1.6][j],
                n + (0 if b < 8 else 12),
                0.18 if b < 8 else 0.13,
                "wind" if not fight else "strings",
            )
        if fight:
            for j in [0, 1.5, 2, 3.5]:
                note(base + j * beat, 0.46, 38 if j % 2 == 0 else 48, 0.46, "drum")
                note(base + j * beat, 0.28, a[0] - 12, 0.23, "pluck")
            for j in [1, 3]:
                note(base + j * beat, 0.18, 72, 0.085, "metal", 0.36)
    save("war" if fight else "dawn", beat * 0.75)


track(False)
track(True)
for name, tones, v, inst in [
    ("click", [72, 79], 0.05, "pluck"),
    ("hit", [43, 78], 0.04, "metal"),
    ("skill", [57, 69, 76, 81], 0.055, "metal"),
    ("roar", [33, 38, 45, 50, 57], 0.083, "drum"),
    ("win", [62, 69, 74, 76, 81, 86], 0.12, "pluck"),
    ("lose", [57, 53, 50, 45], 0.19, "strings"),
    ("gift", [76, 81, 88], 0.085, "pluck"),
]:
    start(v * (len(tones) + 6))
    for j, n in enumerate(tones):
        note(v * j, 5 * v, n, 0.4, inst)
    save(name, 0.04)
